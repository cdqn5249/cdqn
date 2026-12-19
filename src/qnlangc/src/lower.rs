//! Stage 0B — deterministic three-step lowering, implementing the closed
//! Rung-0 R11' table published in docs/qnlang.md §7.1 (v0.1.0-draft.3).
//! No-Implicit Rule: every construct has a declared mapping; a declared
//! budget that fails B_hat raises E_SMAX_OR_BUDGET and is never overridden.

use crate::ast::*;
use crate::cbor::{words_to_bytes, Cbor};
use crate::diag::{Diag, Span};
use crate::qtype::QType;
use crate::sha256;
use std::collections::HashMap;

const OP_CONST: u64 = 1;
const OP_FIELD: u64 = 4;
const OP_TUPLE: u64 = 3;
const OP_ADD: u64 = 5;
const OP_SUB: u64 = 6;
const OP_MUL: u64 = 7;
const OP_DIV: u64 = 8;
const OP_MOD: u64 = 9;
const OP_CMP: u64 = 10;
const OP_BR: u64 = 11;
const OP_JMP: u64 = 12;
const CC_EQ: u64 = 2;
const CC_NE: u64 = 3;
const OP_EMIT: u64 = 15;
const OP_HALT: u64 = 16;
const OP_ARR_LEN: u64 = 18;
const OP_ARR_GET: u64 = 19;
const OP_ARR_SET: u64 = 20;
const OP_TBL_GET: u64 = 25;
const OP_TBL_SET: u64 = 27;
const OP_CALL: u64 = 30;
const OP_RET: u64 = 31;
// qir-enc-5 bootstrap tags (docs/qnir_bootstrap.md §9).
const OP_BAND: u64 = 32;
const OP_BOR: u64 = 33;
const OP_BXOR: u64 = 34;
const OP_BSHL: u64 = 35;
const OP_BSHR: u64 = 36;
const OP_HASH: u64 = 37;
const TT_INT_POS: u64 = 1;
const TT_INT_NEG: u64 = 2;
const TT_ZOOM: u64 = 4;

#[derive(Clone, Debug)]
pub struct LowerResult {
    pub ok: bool,
    pub cbor: Option<Vec<u8>>,
    pub sha256: String,
    pub bytes: usize,
    pub words: usize,
    pub opcodes: usize,
    pub blocks: usize,
    pub callees: usize,
    pub ext_records: usize,
    pub b_hat: Option<u64>,
    pub budgets: Vec<(String, u64)>,
    /// `(declaration, declared budget U, source-level b_hat U)` in source
    /// order — the exact values the budget gate compared.
    pub budget_checks: Vec<(String, u64, u64)>,
    /// T210: critical-path compute work `U_op_crit` — the longest-causal-
    /// path charge incl. callee interiors folded per traversal, i.e.
    /// `b_hat - 20` (gateway). The SIMEMP `U_crit` tier-hits term is 0 in
    /// this flat per-op charge model (no tier table in `DccProfile`), so
    /// this is the compute term only. Telemetry (`--verbose`) only; never
    /// an admission input beyond the existing `b_hat` checks.
    pub u_op_crit: Option<u64>,
    /// T210: per-callee exact F_max metrics `(callee_id, peak_live,
    /// max_block_arity, metric, f_max_cap)` in callee-id order — the values
    /// the T192 post-lowering check compared.
    pub f_max_metrics: Vec<(u64, u64, u64, u64, u64)>,
    /// T117: emitted block count of each key-9 callee stream, in callee id
    /// order. The entry stream's count is `blocks`. A multi-block callee is a
    /// valid §2.6 artifact; executing it needs a QnIR callee decoder that
    /// admits more than one block (recorded as a limitation in T117).
    pub callee_blocks: Vec<usize>,
    pub diagnostics: Vec<Diag>,
}

fn diag(code: &str, span: Span, short: &str, expected: &str, actual: &str, remedy: &str) -> Diag {
    Diag::new(code, span, short, expected, actual, remedy)
}

fn int_pos(v: u64) -> Vec<u64> {
    if v == 0 { vec![TT_INT_POS, 0] } else { vec![TT_INT_POS, 1, v] }
}
fn int_val(v: i64) -> Vec<u64> {
    if v >= 0 { int_pos(v as u64) } else { let mut x = int_pos(v.unsigned_abs()); x[0] = TT_INT_NEG; x }
}
fn bnd(hi: u64) -> Vec<u64> {
    let mut out = vec![TT_INT_POS];
    out.extend_from_slice(&int_pos(hi));
    out
}
fn insn(tag: u64, operands: &[u64]) -> Vec<u64> {
    let mut w = vec![tag];
    w.extend_from_slice(operands);
    w.push(0); // uniform ext word
    w
}
/// T192: operand uses, terminator successors, and fallback block of one
/// emitted instruction word vector `[tag, operands..., ext]`, mirroring
/// QnIR `exec_uses` operand positions exactly.
fn insn_uses_succ(tag: u64, w: &[u64]) -> (Vec<u64>, Vec<u64>, Option<u64>) {
    let ops: &[u64] = if w.len() >= 2 { &w[1..w.len() - 1] } else { &[] };
    let get = |i: usize| ops.get(i).copied().unwrap_or(0);
    match tag {
        3 => {
            // TUPLE: [k, field bnds..., refs...]
            let k = get(0) as usize;
            let uses = if k > 0 && ops.len() >= k { ops[ops.len() - k..].to_vec() } else { Vec::new() };
            (uses, Vec::new(), None)
        }
        4 => (vec![get(0)], Vec::new(), None),
        5..=9 | 10 => (vec![get(0), get(1)], Vec::new(), None),
        11 => {
            // BR: [cc, cond, (blk, arity, refs...) x2]
            let mut uses = vec![get(1)];
            let mut succ = Vec::new();
            let mut i = 2usize;
            for _ in 0..2 {
                let blk = get(i);
                let arity = get(i + 1) as usize;
                succ.push(blk);
                for r in 0..arity {
                    uses.push(get(i + 2 + r));
                }
                i += 2 + arity;
            }
            (uses, succ, None)
        }
        12 => {
            // JMP: [blk, arity, refs...]
            let arity = get(1) as usize;
            let uses = (0..arity).map(|r| get(2 + r)).collect();
            (uses, vec![get(0)], None)
        }
        15 => {
            // EMIT: [kind, k, refs...]
            let k = get(1) as usize;
            ((0..k).map(|r| get(2 + r)).collect(), Vec::new(), None)
        }
        18 | 22 | 24 | 29 | 37 => (vec![get(0)], Vec::new(), None),
        19 | 26 => (vec![get(0), get(1)], Vec::new(), None),
        20 | 27 => (vec![get(0), get(1), get(2)], Vec::new(), None),
        21 | 28 => (vec![get(0), get(1)], Vec::new(), None),
        2 => (Vec::new(), Vec::new(), Some(get(1))),
        25 => (vec![get(0), get(1)], Vec::new(), Some(get(2))),
        30 => {
            // CALL: [cid, argc, args..., retc, ret sigs...]
            let argc = get(1) as usize;
            ((0..argc).map(|r| get(2 + r)).collect(), Vec::new(), None)
        }
        31 => {
            // RET: [retc, refs...]
            let retc = get(0) as usize;
            ((0..retc).map(|r| get(1 + r)).collect(), Vec::new(), None)
        }
        32..=36 => (vec![get(0), get(1)], Vec::new(), None),
        _ => (Vec::new(), Vec::new(), None),
    }
}

/// T192: exact peak simultaneously-live static ids over one emitted
/// stream, mirroring QnIR `peak_live_values` (interp.rs) node for node:
/// block-entry nodes define the block's arg sids; instruction nodes use
/// the recorded operand uses and define their `emit` sid; successors
/// follow BR/JMP terminators, HALT/RET sinks, and CLOAD/TBL_GET
/// fallback-plus-fallthrough. Peak = max |live_in|/|live_out|.
fn peak_live(blocks: &[BlockOut]) -> u64 {
    use std::collections::HashSet;
    let mut entry_node = vec![0usize; blocks.len()];
    let mut total = 0usize;
    for (bi, b) in blocks.iter().enumerate() {
        entry_node[bi] = total;
        total += 1 + b.op_tags.len();
    }
    if total == 0 {
        return 0;
    }
    let mut uses: Vec<Vec<u64>> = vec![Vec::new(); total];
    let mut defs: Vec<Vec<u64>> = vec![Vec::new(); total];
    let mut succ: Vec<Vec<usize>> = vec![Vec::new(); total];
    for (bi, b) in blocks.iter().enumerate() {
        let en = entry_node[bi];
        defs[en] = b.arg_sids.clone();
        if !b.op_tags.is_empty() {
            succ[en] = vec![en + 1];
        }
        for (ii, &tag) in b.op_tags.iter().enumerate() {
            let nd = en + 1 + ii;
            // T262: recompute uses/succ/fallback from the FINALIZED words
            // (after all forward target patches), never stale push-time
            // metadata that may still hold placeholder-0 targets.
            let (ru, rs, rf) = match b.insn_spans.get(ii) {
                Some(&(start, len)) if start + len <= b.words.len() => {
                    insn_uses_succ(tag, &b.words[start..start + len])
                }
                _ => (Vec::new(), Vec::new(), None),
            };
            uses[nd] = ru;
            if let Some(Some(sid)) = b.insn_defs.get(ii) {
                defs[nd] = vec![*sid];
            }
            let next = if ii + 1 < b.op_tags.len() { Some(nd + 1) } else { None };
            let entry_of = |t: u64| -> Option<usize> {
                let t = t as usize;
                if t < blocks.len() { Some(entry_node[t]) } else { None }
            };
            succ[nd] = match tag {
                11 | 12 => rs.iter().filter_map(|&t| entry_of(t)).collect(),
                16 | 31 => Vec::new(),
                2 | 25 => {
                    let mut v: Vec<usize> = next.into_iter().collect();
                    if let Some(fb) = rf {
                        v.extend(entry_of(fb));
                    }
                    v
                }
                _ => next.into_iter().collect(),
            };
        }
    }
    let mut live_in: Vec<HashSet<u64>> = vec![HashSet::new(); total];
    let mut live_out: Vec<HashSet<u64>> = vec![HashSet::new(); total];
    // T192: worklist fixpoint (only predecessors of changed nodes are
    // revisited) - same least fixpoint as the naive reverse sweep in
    // QnIR `peak_live_values`, but avoids full-graph rescans on the
    // large Stage-1 callee streams this check runs over per lowering.
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); total];
    for (nd, ss) in succ.iter().enumerate() {
        for &s in ss {
            preds[s].push(nd);
        }
    }
    let mut in_queue = vec![true; total];
    let mut queue: Vec<usize> = (0..total).rev().collect();
    let mut head = 0usize;
    while head < queue.len() {
        if head > 4096 && head * 2 > queue.len() {
            queue.drain(..head);
            head = 0;
        }
        let nd = queue[head];
        head += 1;
        in_queue[nd] = false;
        let mut out: HashSet<u64> = HashSet::new();
        for &s in &succ[nd] {
            out.extend(live_in[s].iter().copied());
        }
        let mut inn: HashSet<u64> = uses[nd].iter().copied().collect();
        for v in &out {
            if !defs[nd].contains(v) {
                inn.insert(*v);
            }
        }
        if inn != live_in[nd] || out != live_out[nd] {
            live_in[nd] = inn;
            live_out[nd] = out;
            for &p in &preds[nd] {
                if !in_queue[p] {
                    in_queue[p] = true;
                    queue.push(p);
                }
            }
        }
    }
    (0..total)
        .map(|nd| live_in[nd].len().max(live_out[nd].len()))
        .max()
        .unwrap_or(0) as u64
}

fn charge(tag: u64) -> u64 {
    match tag {
        17 | 18 | 23 | 24 => 4,
        19 | 25 | 26 => 8,
        20 | 27 => 10,
        21 | 28 => 16,
        30 => 6, // argc = 1 site
        31 => 6, // retc = 1 site
        32..=36 => 4,
        37 => 290, // replaced by charge_at with the declared b_bnd
        _ => 4,
    }
}

/// F14 charge of one emitted instruction; Q_HASH uses its declared byte bound.
fn hash_charge(b_bnd: u64) -> u64 {
    160 + 130 * ((b_bnd + 63) / 64)
}
fn charge_at(tag: u64, b_bnd: u64) -> u64 {
    if tag == OP_HASH { hash_charge(b_bnd) } else { charge(tag) }
}

fn bound_hi(ty: &str) -> Option<u64> {
    QType::parse(ty).bound_hi()
}
fn width_of_hi(hi: u64) -> u64 {
    if hi <= 255 { 8 } else if hi <= 65535 { 16 } else if hi <= u32::MAX as u64 { 32 } else { 64 }
}

/// T207: declared arity of the zero-cost identity surface (§7.1 step 2).
/// `None` for every other callee name. A zero-argument application used to
/// index an empty slice in `value`, so the arity is checked before the
/// operand is read; `scale_leaf`/`align` are unary, the four erasure
/// built-ins carry the value plus their declared witness argument.
fn identity_arity(name: &str) -> Option<usize> {
    match name {
        "scale_leaf" | "align" | "cut" | "drop" | "reuse" => Some(1),
        "leash" | "metabolic_cap" | "may_emit" | "modal_as" => Some(2),
        _ => None,
    }
}


/// First declared `cap(N)` in source order (legacy string scan).
fn cap_any(t: &QType) -> Option<u64> {
    match t {
        QType::Array { elem, cap } => cap_any(elem).or(Some(*cap)),
        QType::Table { key, val, cap } => cap_any(key).or_else(|| cap_any(val)).or(Some(*cap)),
        QType::Tuple(fs) => fs.iter().find_map(cap_any),
        QType::Blade { elem, .. } | QType::Qphy { elem, .. } => cap_any(elem),
        QType::Contract { base, .. } => cap_any(base),
        _ => None,
    }
}

/// `cap(N)` of an `arr_new`/`tbl_new` ctor argument text (`T|cap(N)`).
fn ctor_cap(args: &str) -> Option<u64> {
    args.split("cap(").nth(1)?.split(')').next()?.trim().parse().ok()
}

struct Normalized {
    commutative_sorted: HashMap<NodeId, (NodeId, NodeId)>,
    frozen_zoom: HashMap<NodeId, (i64, i64)>,
}

/// T238: is `id` a simple operand whose register can be aliased directly
/// by bypass elision? Only literals and exactly-once-bound alias chains to
/// literals qualify. Fold/loop/call results are block-arg registers whose
/// physical sid is remapped at block boundaries; aliasing them into a bind
/// (`total + Q(0) -> r` in fold_lowering) corrupts the result, so they keep
/// the emitted binary op (which copies through a fresh sid).
fn simple_operand(p: &Program, id: NodeId, depth: usize) -> bool {
    if depth > 8 {
        return false;
    }
    match &p.node(id).kind {
        NodeKind::QPrim { .. } => true,
        NodeKind::Ident(s) => {
            let mut found: Option<NodeId> = None;
            let mut count = 0usize;
            for n in &p.arena {
                if let NodeKind::Bind { target, value, .. } = &n.kind {
                    if target == s {
                        count += 1;
                        found = Some(*value);
                    }
                }
            }
            if count != 1 {
                return false;
            }
            simple_operand(p, found.unwrap(), depth + 1)
        }
        _ => false,
    }
}

/// Statically known integer value of a mantissa expression: `Q(k)` / `-Q(k)`,
/// a `scale_leaf`/`align` identity, or a uniquely bound constant identifier.
/// Anything else is unknown (`None`) and keeps the conservative fallback.
fn static_int(p: &Program, consts: &HashMap<String, i64>, id: NodeId) -> Option<i64> {
    match &p.node(id).kind {
        NodeKind::QPrim { core, neg, .. } => {
            let v = core.parse::<i64>().ok()?;
            Some(if *neg { -v } else { v })
        }
        NodeKind::Ident(s) => consts.get(s).copied(),
        // Function-style calls are `call(<callee ident>, args...)` (§7.1);
        // some built-ins also parse under their own name.
        NodeKind::Call { name, args } if args.len() >= 2 => {
            let callee = if name == "call" {
                match &p.node(args[0]).kind {
                    NodeKind::Ident(f) => Some(f.clone()),
                    _ => None,
                }
            } else {
                Some(name.clone())
            };
            match callee.as_deref() {
                Some("scale_leaf") | Some("align") => {
                    static_int(p, consts, if name == "call" { args[1] } else { args[0] })
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// The minimal-zoom normalizer `N(q, z)` of `docs/qnir_semantics.md` §2.3:
/// write `q = 2^k · odd` and return `(odd, z + k)`; the canonical zero is
/// `(0, 0)`.
fn zoom_normalize(q: i64, z: i64) -> (i64, i64) {
    if q == 0 {
        return (0, 0);
    }
    let k = q.unsigned_abs().trailing_zeros() as i64;
    (q >> k, z + k)
}

fn normalize(p: &Program) -> Normalized {
    let mut n = Normalized { commutative_sorted: HashMap::new(), frozen_zoom: HashMap::new() };
    // T108: constant bindings for the zoom mantissa, restricted to names bound
    // exactly once (a fold binder or block argument is never guessed).
    let mut bind_count: HashMap<String, usize> = HashMap::new();
    for node in &p.arena {
        if let NodeKind::Bind { target, .. } = &node.kind {
            *bind_count.entry(target.clone()).or_insert(0) += 1;
        }
    }
    let mut consts: HashMap<String, i64> = HashMap::new();
    let mut changed = true;
    while changed {
        changed = false;
        for node in &p.arena {
            if let NodeKind::Bind { target, value, .. } = &node.kind {
                if consts.contains_key(target) || bind_count.get(target).copied().unwrap_or(0) != 1 {
                    continue;
                }
                if let Some(v) = static_int(p, &consts, *value) {
                    consts.insert(target.clone(), v);
                    changed = true;
                }
            }
        }
    }
    for id in 0..p.arena.len() {
        match &p.arena[id].kind {
            NodeKind::Binary { op, lhs, rhs } if op == "+" || op == "*" => {
                let (a, b) = if p.arena[*lhs].digest <= p.arena[*rhs].digest { (*lhs, *rhs) } else { (*rhs, *lhs) };
                n.commutative_sorted.insert(id, (a, b));
            }
            // T108: `zoom(al, z_min)` is the generic call node
            // `call(zoom, al, z_min)` (the old `name == "zoom"` arm never
            // matched, so the mantissa AND z_min were silently ignored).
            NodeKind::Call { name, args } => {
                let (al, zm) = if name == "call"
                    && args.len() == 3
                    && matches!(&p.arena[args[0]].kind, NodeKind::Ident(f) if f == "zoom")
                {
                    (Some(args[1]), Some(args[2]))
                } else if name == "zoom" && args.len() == 2 {
                    (Some(args[0]), Some(args[1]))
                } else {
                    (None, None)
                };
                if let (Some(al), Some(zm)) = (al, zm) {
                    let z = static_int(p, &consts, zm).unwrap_or(0);
                    let (m, zq) = match static_int(p, &consts, al) {
                        Some(q) => zoom_normalize(q, -z),
                        None => (0, -z),
                    };
                    n.frozen_zoom.insert(id, (m, zq));
                }
            }
            _ => {}
        }
    }
    n
}

#[derive(Clone)]
struct Erased {
    bounds: HashMap<String, u64>,
    caps: HashMap<String, u64>,
    blankets: HashMap<String, u64>,
    /// Raw `Q(type)` definitions, used only to resolve array element/cap types.
    type_defs: HashMap<String, QType>,
    /// (declaration name, span, amount) for top-declaration budgets only.
    budgets: Vec<(String, Span, u64)>,
}

fn erase_domains(p: &Program) -> Erased {
    let mut e = Erased {
        bounds: HashMap::new(),
        caps: HashMap::new(),
        blankets: HashMap::new(),
        type_defs: HashMap::new(),
        budgets: Vec::new(),
    };
    for t in &p.tops {
        match &t.kind {
            TopKind::Type { name, ty } => {
                if let Some(h) = bound_hi(ty) { e.bounds.insert(name.clone(), h); }
                if let Some(c) = cap_any(&QType::parse(ty)) { e.caps.insert(name.clone(), c); }
                e.type_defs.insert(name.clone(), QType::parse(ty));
            }
            TopKind::Blanket { name, params } => {
                let h = params.first().and_then(|(_, ty)| bound_hi(ty)).unwrap_or(255);
                e.blankets.insert(name.clone(), h);
            }
            TopKind::Pattern { name, contract, .. }
            | TopKind::Workflow { name, contract, .. }
            | TopKind::Falsify { name, contract, .. }
            | TopKind::Conjecture { name, contract, .. } => {
                if name.starts_with("$stmt") { continue; }
                for item in contract.split(',') {
                    let item = item.trim();
                    if let Some(rest) = item.strip_prefix("budget(") {
                        let n = rest.trim_end_matches(')').split_whitespace().next().unwrap_or("0");
                        if let Ok(v) = n.parse::<u64>() { e.budgets.push((name.clone(), t.span, v)); }
                    }
                }
            }
            _ => {}
        }
    }
    e
}

/// T117: one emitted basic block. The Emitter appends instructions to its
/// current buffers (`words`/`op_tags`/`hash_bnds`) and flushes them here when a
/// new block begins. Block ids are stream positions, dense from 0.
#[derive(Clone, Default)]
struct BlockOut {
    id: u64,
    /// T150: per-argument boundary signature word sequences (scalar
    /// `[rtag, INT_POS...]` or container `rtag = 2` §8.2.1 layout).
    arg_bnds: Vec<Vec<u64>>,
    arg_sids: Vec<u64>,
    words: Vec<u64>,
    op_tags: Vec<u64>,
    hash_bnds: Vec<u64>,
    /// T181: per-instruction OP_CALL callee id (None for other tags),
    /// parallel to `op_tags` — prices in-DP interior folding.
    op_callees: Vec<Option<u64>>,
    /// T192: per-instruction operand uses (static ids), parallel to
    /// `op_tags` — exact peak-liveness F_max check.
    insn_uses: Vec<Vec<u64>>,
    /// T262: per-instruction `(word_start, word_len)` spans into the
    /// finalized `words` buffer, parallel to `op_tags`; peak_live
    /// recomputes uses/succ/fallback from these patched words.
    insn_spans: Vec<(usize, usize)>,
    /// T192: per-instruction defining sid (`emit` results), parallel.
    insn_defs: Vec<Option<u64>>,
    /// T192: per-instruction terminator successor block ids (BR/JMP).
    insn_succ: Vec<Vec<u64>>,
    /// T192: per-instruction CLOAD/TBL_GET fallback block id.
    insn_fallback: Vec<Option<u64>>,
    /// Successor block ids of this block's terminators (BR/JMP only).
    edges: Vec<u64>,
    halted: bool,
}

/// T198: emission context of one enclosing BR-lowered `Q(loop)` body:
/// the loop join target every `Q(break)` in the body jumps to, whether
/// the loop yields a tail value, and its carried binds (name, decl ty).
struct LoopCtx {
    join_t: u64,
    has_tail: bool,
    carried: Vec<(String, Option<String>)>,
}

struct Emitter<'a> {
    p: &'a Program,
    norm: &'a Normalized,
    erased: Erased,
    words: Vec<u64>,
    op_tags: Vec<u64>,
    opcodes: usize,
    refs: HashMap<String, u64>,
    /// Declared qtype of each bound name (used only by array read/update rows).
    types: HashMap<String, QType>,
    next_id: u64,
    callee_ids: HashMap<String, u64>,
    /// T181: per-instruction OP_CALL callee ids, parallel to `op_tags`
    /// (flushed into `BlockOut::op_callees`).
    op_callees: Vec<Option<u64>>,
    /// T192: current-block instruction liveness records, parallel to
    /// `op_tags` (flushed into the matching `BlockOut` fields).
    insn_uses: Vec<Vec<u64>>,
    /// T262: current-block `(word_start, word_len)` spans in `words`.
    insn_spans: Vec<(usize, usize)>,
    insn_defs: Vec<Option<u64>>,
    insn_succ: Vec<Vec<u64>>,
    insn_fallback: Vec<Option<u64>>,
    /// Declared byte bound of each emitted instruction (only tag 37 is non-zero).
    hash_bnds: Vec<u64>,
    /// True only for the explicitly selected `qir-enc-5` target.
    bootstrap: bool,
    /// T139: resolved profile trip ceiling (`dcc_prof.trip_ceiling`); > 1
    /// selects multi-block BR/JMP lowering for `Q(loop)`.
    trip_ceiling: u32,
    in_callee: bool,
    /// (declaration name, interior charge excluding gateway).
    segments: Vec<(String, u64)>,
    diags: Vec<Diag>,
    /// T117: emitted blocks and the current block index.
    blocks: Vec<BlockOut>,
    cur: usize,
    /// T117: forward block targets, patched once their block exists.
    pending_targets: Vec<(usize, usize, u64)>,
    logical_targets: HashMap<u64, u64>,
    next_logical: u64,
    /// T198: enclosing BR-loop emission contexts (innermost last).
    loop_ctx: Vec<LoopCtx>,
    /// T198: >0 inside Q(fold) bodies (break rejected there).
    fold_depth: u32,
    /// T198: >0 inside Q(2:split) arms (break rejected there).
    split_depth: u32,
    /// T198: current block already terminated by a break JMP; cleared
    /// by begin_block. Suppresses dead emission after the break.
    terminated: bool,
}

impl<'a> Emitter<'a> {
    /// T117: move the current instruction buffers into their block.
    fn flush_block(&mut self) {
        let i = self.cur;
        self.blocks[i].words.extend_from_slice(&self.words);
        self.blocks[i].op_tags.extend_from_slice(&self.op_tags);
        self.blocks[i].hash_bnds.extend_from_slice(&self.hash_bnds);
        self.blocks[i].op_callees.extend_from_slice(&self.op_callees);
        self.blocks[i].insn_uses.extend_from_slice(&self.insn_uses);
        let base = self.blocks[i].words.len() - self.words.len();
        self.blocks[i].insn_spans.extend(self.insn_spans.iter().map(|&(s, l)| (base + s, l)));
        self.blocks[i].insn_defs.extend_from_slice(&self.insn_defs);
        self.blocks[i].insn_succ.extend_from_slice(&self.insn_succ);
        self.blocks[i].insn_fallback.extend_from_slice(&self.insn_fallback);
        self.words.clear();
        self.insn_spans.clear();
        self.op_tags.clear();
        self.hash_bnds.clear();
        self.op_callees.clear();
        self.insn_uses.clear();
        self.insn_defs.clear();
        self.insn_succ.clear();
        self.insn_fallback.clear();
    }

    /// T117: start a new block and make it current. A block at stream
    /// position `> 0` reserves one dense static value id per declared
    /// argument before its instructions (the T115 `make_sids` order).
    /// T191: `arg_bnds` are encoded signature-word entries (scalar/tuple
    /// `[rtag] + INT_POS(bound)`, or container `rtag = 2` layouts from
    /// `block_sig_words`/`sig_words_for_ty`).
    fn begin_block(&mut self, arg_bnds: Vec<Vec<u64>>) -> u64 {
        self.flush_block();
        let pos = self.blocks.len();
        let mut arg_sids = Vec::new();
        if pos > 0 {
            for _ in 0..arg_bnds.len() {
                arg_sids.push(self.next_id);
                self.next_id += 1;
            }
        }
        self.blocks.push(BlockOut {
            id: pos as u64,
            arg_bnds,
            arg_sids,
            ..Default::default()
        });
        self.cur = pos;
        self.terminated = false;
        pos as u64
    }

    /// T117: allocate a forward-reference handle for a not-yet-created block.
    fn new_target(&mut self) -> u64 {
        let t = 1_000_000 + self.next_logical;
        self.next_logical += 1;
        t
    }

    /// T117: record that the word at `idx` of the current block must be
    /// patched with the real id of `logical`.
    /// T150: `idx` is relative to the unflushed word buffer, but a block's
    /// already-flushed prefix (e.g. anchor CONSTs flushed into entry
    /// block 0 at callee-emission start) shifts absolute positions — so
    /// pending patches store the absolute in-block index.
    fn note_target_word(&mut self, logical: u64, idx: usize) {
        if let Some(&real) = self.logical_targets.get(&logical) {
            self.words[idx] = real;
            return;
        }
        let abs = self.blocks[self.cur].words.len() + idx;
        self.pending_targets.push((self.cur, abs, logical));
    }

    /// T117: bind a logical handle to its created block and patch every
    /// instruction word that referenced it.
    fn place_target(&mut self, logical: u64, block: u64) {
        self.logical_targets.insert(logical, block);
        for (b, w, l) in self.pending_targets.clone() {
            if l == logical {
                self.blocks[b].words[w] = block;
            }
        }
    }

    fn real_edge(&self, e: u64) -> u64 {
        self.logical_targets.get(&e).copied().unwrap_or(e)
    }

    fn block_charge(b: &BlockOut, fold: &[u64]) -> u64 {
        let mut total = 0u64;
        for (idx, (t, x)) in b.op_tags.iter().zip(&b.hash_bnds).enumerate() {
            total += charge_at(*t, *x);
            if *t == OP_CALL {
                if let Some(Some(cid)) = b.op_callees.get(idx) {
                    if let Some(extra) = fold.get(*cid as usize) {
                        total += extra;
                    }
                }
            }
            if *t == OP_HALT {
                break;
            }
        }
        total
    }

    /// T181: charge of a block's terminator (latch) instruction — the last
    /// instruction's charge (block-granular latch exclusion, §3.4 draft.8.3.3).
    fn latch_charge(b: &BlockOut, fold: &[u64]) -> u64 {
        let idx = b.op_tags.len().saturating_sub(1);
        let tag = b.op_tags.get(idx).copied().unwrap_or(0);
        let hash = b.hash_bnds.get(idx).copied().unwrap_or(0);
        let mut c = charge_at(tag, hash);
        if tag == OP_CALL {
            if let Some(Some(cid)) = b.op_callees.get(idx) {
                if let Some(extra) = fold.get(*cid as usize) {
                    c += extra;
                }
            }
        }
        c
    }

    fn max_path_charge(&self, fold: &[u64]) -> Option<u64> {
        Self::dp_charge(&self.blocks, self.trip_ceiling, fold, &self.logical_targets)
    }

/// T139/T179/T181: trip-aware block-aware admission charge (matching QnIR
/// `bhat.rs` DP): state = (block, remaining trips per back-edge site);
/// a back-edge traversal decrements its site's remaining budget and is
/// refused at zero. T181 aligns the terminal semantics with T179
/// maximal-prefix pricing: a refused back-edge branch contributes the
/// priced prefix ending before the latch charge instead of being dropped.
/// `OP_CALL` sites price `base + fold[cid]` per traversal (in-DP interior
/// folding, bottom-up by the caller). Acyclic graphs have no back-edges
/// and reduce to the pre-T139 max-over-paths sum bit-for-bit.
/// (Associated function on `Emitter` for the T181 refactor; called as
/// `Self::dp_charge` / `Emitter::dp_charge`.)
#[allow(clippy::too_many_arguments)]
fn dp_charge(blocks_in: &[BlockOut], trip_ceiling: u32, fold: &[u64], logical: &HashMap<u64, u64>) -> Option<u64> {
        let blocks = blocks_in;
        let n = blocks.len();
        if n == 0 {
            return None;
        }
        let mut succs: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (i, blk) in blocks.iter().enumerate() {
            for e in &blk.edges {
                let t = logical.get(e).copied().unwrap_or(*e) as usize;
                if t < n && !succs[i].contains(&t) {
                    succs[i].push(t);
                }
            }
        }
        let mut preds: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (s, ss) in succs.iter().enumerate() {
            for &d in ss {
                preds[d].push(s);
            }
        }
        let mut dom: Vec<std::collections::HashSet<usize>> = (0..n)
            .map(|i| {
                if i == 0 {
                    std::collections::HashSet::from([0])
                } else {
                    (0..n).collect()
                }
            })
            .collect();
        loop {
            let mut changed = false;
            for b in 1..n {
                if preds[b].is_empty() {
                    continue;
                }
                let mut new: std::collections::HashSet<usize> = preds[b]
                    .iter()
                    .skip(1)
                    .fold(dom[preds[b][0]].clone(), |acc, &p| {
                        acc.intersection(&dom[p]).copied().collect()
                    });
                new.insert(b);
                if new != dom[b] {
                    dom[b] = new;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        let mut bes: Vec<(usize, usize)> = Vec::new();
        for (s, ss) in succs.iter().enumerate() {
            for &d in ss {
                if dom[s].contains(&d) && !bes.contains(&(s, d)) {
                    bes.push((s, d));
                }
            }
        }
        bes.sort();
        let be_index: HashMap<(usize, usize), usize> =
            bes.iter().cloned().enumerate().map(|(i, e)| (e, i)).collect();
        fn val(
            blocks: &[BlockOut],
            succs: &[Vec<usize>],
            be_index: &HashMap<(usize, usize), usize>,
            b: usize,
            rem: &[u32],
            fold: &[u64],
            memo: &mut HashMap<(usize, Vec<u32>), Option<u64>>,
            inprog: &mut std::collections::HashSet<(usize, Vec<u32>)>,
        ) -> Option<u64> {
            let key = (b, rem.to_vec());
            if let Some(v) = memo.get(&key) {
                return *v;
            }
            if inprog.contains(&key) {
                return None; // cycle without a remaining-budget decrement
            }
            inprog.insert(key.clone());
            let blk = &blocks[b];
            let total = Emitter::block_charge(blk, fold);
            let latch = Emitter::latch_charge(blk, fold);
            let v = if succs[b].is_empty() {
                let terminal = blk.halted
                    || blk.op_tags.last() == Some(&OP_HALT)
                    || blk.op_tags.last() == Some(&OP_RET);
                if terminal { Some(total) } else { None }
            } else {
                let mut best: Option<u64> = None;
                for &s in &succs[b] {
                    // T181 maximal prefix: a refused back-edge prices the
                    // prefix ending before the latch charge.
                    let cand = match be_index.get(&(b, s)) {
                        Some(&i) if rem[i] == 0 => Some(total - latch),
                        Some(&i) => {
                            let mut nr = rem.to_vec();
                            nr[i] -= 1;
                            val(blocks, succs, be_index, s, &nr, fold, memo, inprog).map(|v| total + v)
                        }
                        None => val(blocks, succs, be_index, s, rem, fold, memo, inprog).map(|v| total + v),
                    };
                    if let Some(x) = cand {
                        best = Some(best.map_or(x, |y| y.max(x)));
                    }
                }
                best
            };
            inprog.remove(&key);
            memo.insert(key, v);
            v
        }
        let rem0 = vec![trip_ceiling; bes.len()];
        val(
            blocks,
            &succs,
            &be_index,
            0,
            &rem0,
            fold,
            &mut HashMap::new(),
            &mut std::collections::HashSet::new(),
        )
    }

    /// T117: concatenated §2.6 block stream (id, arity, arg bnds, insn count,
    /// instructions) for every emitted block.
    fn block_stream(&self) -> Vec<u64> {
        let mut out = Vec::new();
        for b in &self.blocks {
            out.push(b.id);
            out.push(b.arg_bnds.len() as u64);
            for sig in &b.arg_bnds {
                out.extend_from_slice(sig);
            }
            out.push(b.op_tags.len() as u64);
            out.extend_from_slice(&b.words);
        }
        out
    }

    fn push(&mut self, w: Vec<u64>) {
        let start = self.words.len();
        let wlen = w.len();
        if let Some(&tag) = w.first() {
            if (1..=37).contains(&tag) {
                self.op_tags.push(tag);
                self.op_callees.push(if tag == OP_CALL { w.get(1).copied() } else { None });
                self.hash_bnds.push(if tag == OP_HASH { w.get(2).copied().unwrap_or(64) } else { 0 });
                // T192: liveness records (uses / succ / fallback); the
                // defining sid is filled in by `emit` after the push.
                let (uses, succ, fall) = insn_uses_succ(tag, &w);
                self.insn_uses.push(uses);
                self.insn_defs.push(None);
                self.insn_succ.push(succ);
                self.insn_fallback.push(fall);
                // T262: record this instruction's span into the block words.
                self.insn_spans.push((start, wlen));
                self.opcodes += 1;
            }
        }
        self.words.extend_from_slice(&w);
    }
    fn emit(&mut self, tag: u64, ops: &[u64]) -> u64 {
        self.push(insn(tag, ops));
        let id = self.next_id;
        self.next_id += 1;
        if let Some(d) = self.insn_defs.last_mut() {
            *d = Some(id);
        }
        id
    }
    /// Emit one core op whose result is a boolean in {0,1}, bounded by 1 U.
    fn emit_bool_arith(&mut self, tag: u64, a: u64, b: u64) -> u64 {
        let mut ops = vec![a, b];
        ops.extend_from_slice(&bnd(1));
        self.emit(tag, &ops)
    }
    fn emit_bool_const(&mut self, v: i64) -> u64 {
        let mut ops = int_val(v);
        ops.extend_from_slice(&bnd(1));
        self.emit(OP_CONST, &ops)
    }
    fn emit_bool_sub_const(&mut self, a: u64, v: i64) -> u64 {
        let c = self.emit_bool_const(v);
        self.emit_bool_arith(6, c, a)
    }
    /// Raw CMP sign: -1 if a < b, 0 if equal, +1 if a > b.
    fn emit_signed_cmp(&mut self, a: u64, b: u64) -> u64 {
        let mut ops = vec![a, b];
        ops.extend_from_slice(&int_pos(0));
        ops.extend_from_slice(&int_pos(1));
        self.emit(OP_CMP, &ops)
    }

    /// T88b: build `OP_TUPLE` arity `k`.
    fn emit_tuple(&mut self, elems: &[u64], hi: u64) -> u64 {
        let k = elems.len() as u64;
        let mut ops = vec![k];
        for _ in 0..k { ops.extend_from_slice(&bnd(hi)); }
        ops.extend_from_slice(elems);
        self.emit(OP_TUPLE, &ops)
    }
    /// T88b: build `OP_TUPLE` arity-2 `[a, b]`.
    fn emit_tuple2(&mut self, a: u64, b: u64, hi: u64) -> u64 {
        self.emit_tuple(&[a, b], hi)
    }

    /// Declared structural qtype of an identifier operand, aliases resolved.
    fn static_qtype(&self, id: NodeId) -> Option<QType> {
        match &self.p.node(id).kind {
            NodeKind::Ident(s) => self.types.get(s).map(|t| t.resolve(&self.erased.type_defs)),
            _ => None,
        }
    }

    fn tuple_field_hi(&self, ty: &QType) -> u64 {
        ty.resolve(&self.erased.type_defs).bound_hi().unwrap_or(u64::MAX)
    }

    /// T108: exact element-wise contraction of `Q(metric_dot)` over two
    /// `Q(tuple)` operands of equal arity `n >= 1` (`FIELD` + `MUL` + `ADD`).
    /// Returns `None` when either operand is not statically a tuple, so the
    /// caller keeps the scalar `OP_MUL(a, b)` path byte-identically.
    fn emit_metric_dot_tuple(&mut self, a: u64, b: u64, aid: NodeId, bid: NodeId) -> Option<u64> {
        let (ta, tb) = (self.static_qtype(aid)?, self.static_qtype(bid)?);
        let (fa, fb) = (ta.tuple_fields()?, tb.tuple_fields()?);
        if fa.is_empty() || fa.len() != fb.len() {
            return None;
        }
        let mut acc: Option<u64> = None;
        let mut sum_bnd = 0u64;
        for i in 0..fa.len() {
            let pb = self
                .tuple_field_hi(&fa[i])
                .saturating_mul(self.tuple_field_hi(&fb[i]));
            let x = self.emit(OP_FIELD, &[a, i as u64]);
            let y = self.emit(OP_FIELD, &[b, i as u64]);
            let mut mops = vec![x, y];
            mops.extend_from_slice(&bnd(pb));
            let prod = self.emit(OP_MUL, &mops);
            sum_bnd = sum_bnd.saturating_add(pb);
            acc = Some(match acc {
                None => prod,
                Some(prev) => {
                    let mut aops = vec![prev, prod];
                    aops.extend_from_slice(&bnd(sum_bnd));
                    self.emit(OP_ADD, &aops)
                }
            });
        }
        acc
    }

    /// T108: emit the frozen `ZOOM` form of a `zoom(al, z_min)` node within
    /// the `qir-enc-4/5` value contract (`src/qnir/src/value.rs:181–186`
    /// admits only a non-negative `ZOOM` mantissa). The normalized pair is
    /// `N(q, -z_min)`:
    /// - `m == 0` keeps the prior `ZOOM(0, z)` shape;
    /// - `z == 0` is exactly the integer `m`, emitted as `INT_POS`/`INT_NEG`;
    /// - `m > 0, z != 0` is a `ZOOM(m, z)`;
    /// - `m < 0, z != 0` cannot be encoded and fails closed here.
    fn emit_zoom(&mut self, id: NodeId, hi: u64, sp: Span) -> Option<u64> {
        let (m, z) = self.norm.frozen_zoom.get(&id).copied().unwrap_or((0, 0));
        if m == 0 {
            let mut ops = vec![TT_ZOOM];
            ops.extend_from_slice(&int_val(0));
            ops.extend_from_slice(&int_val(z));
            ops.extend_from_slice(&bnd(hi));
            return Some(self.emit(OP_CONST, &ops));
        }
        if z == 0 {
            let mut ops = int_val(m);
            ops.extend_from_slice(&bnd(hi));
            return Some(self.emit(OP_CONST, &ops));
        }
        if m > 0 {
            let mut ops = vec![TT_ZOOM];
            ops.extend_from_slice(&int_pos(m as u64));
            ops.extend_from_slice(&int_val(z));
            ops.extend_from_slice(&bnd(hi));
            return Some(self.emit(OP_CONST, &ops));
        }
        self.diags.push(diag(
            "E_LOWERING_AMBIGUOUS",
            sp,
            "negative zoom mantissa with non-zero exponent",
            "a ZOOM encodable under qir-enc-4/5 (non-negative mantissa)",
            &format!("N = ({}, {})", m, z),
            "use a non-negative mantissa or zoom exponent 0",
        ));
        None
    }
    /// T88b: `Q(variant)` constructor arm name + declared arity.
    fn arm_name_arity(arm: &str) -> (String, usize) {
        let trimmed = arm.trim();
        let n = trimmed.split('(').next().unwrap_or(trimmed).trim().to_string();
        let arity = match trimmed.find('(') {
            None => 0,
            Some(open) => {
                let rest = &trimmed[open + 1..];
                let close = rest.find(')').unwrap_or(rest.len());
                let inside = rest[..close].trim();
                if inside.is_empty() { 0 } else {
                    let mut depth = 0i32; let mut commas = 0usize;
                    for c in inside.chars() {
                        match c { '(' | '<' => depth += 1, ')' | '>' => depth -= 1, ',' if depth == 0 => commas += 1, _ => {} }
                    }
                    commas + 1
                }
            }
        };
        (n, arity)
    }
    /// T194: split a constructor/match-arm name into `(variant, arm)`.
    /// `Arm` -> `(None, Arm)`; `V::Arm` -> `(Some(V), Arm)`;
    /// `alias::V::Arm` -> `(Some(V), Arm)` (import aliases qualify callee
    /// paths, not `Q(variant)` declarations, so only the last two segments
    /// identify the variant and arm).
    fn split_qualified_arm(fname: &str) -> (Option<String>, String) {
        let trimmed = fname.trim();
        match trimmed.rsplit_once("::") {
            Some((prefix, arm)) => {
                let variant = prefix.rsplit("::").next().unwrap_or(prefix).trim();
                (Some(variant.to_string()), arm.trim().to_string())
            }
            None => (None, trimmed.to_string()),
        }
    }
    /// T88b: resolve `fname` (`Arm` or `V::Arm`) to `(arm_idx, arity)`.
    fn resolve_variant_arm(&self, fname: &str) -> Result<Option<(u64, usize)>, String> {
        let (want_variant, want_arm) = Self::split_qualified_arm(fname);
        let mut found: Option<(u64, usize)> = None;
        for t in &self.p.tops {
            if let crate::ast::TopKind::Variant { name, arms } = &t.kind {
                if let Some(v) = &want_variant { if name != v { continue; } }
                for (idx, arm) in arms.iter().enumerate() {
                    let (an, arity) = Self::arm_name_arity(arm);
                    if an == want_arm {
                        if want_variant.is_some() { return Ok(Some((idx as u64, arity))); }
                        if found.is_some() { return Err(format!("ambiguous unqualified variant arm {}", fname)); }
                        found = Some((idx as u64, arity));
                    }
                }
            }
        }
        Ok(found)
    }
    /// T89/T194: resolve `(variant_name, decl_idx, arity)` for `Arm`/`V::Arm`.
    /// An unqualified arm resolves through `prefer` (the scrutinee's declared
    /// variant) when supplied; otherwise it must be unique across all
    /// `Q(variant)` declarations, or resolution fails closed.
    fn resolve_variant_arm_info(
        &self,
        fname: &str,
        prefer: Option<&str>,
    ) -> Result<Option<(String, u64, usize)>, String> {
        let (want_variant, want_arm) = Self::split_qualified_arm(fname);
        if let Some(v) = &want_variant {
            for t in &self.p.tops {
                if let crate::ast::TopKind::Variant { name, arms } = &t.kind {
                    if name != v { continue; }
                    for (idx, arm) in arms.iter().enumerate() {
                        let (an, arity) = Self::arm_name_arity(arm);
                        if an == want_arm { return Ok(Some((name.clone(), idx as u64, arity))); }
                    }
                }
            }
            return Ok(None);
        }
        if let Some(pv) = prefer {
            for t in &self.p.tops {
                if let crate::ast::TopKind::Variant { name, arms } = &t.kind {
                    if name != pv { continue; }
                    for (idx, arm) in arms.iter().enumerate() {
                        let (an, arity) = Self::arm_name_arity(arm);
                        if an == want_arm { return Ok(Some((name.clone(), idx as u64, arity))); }
                    }
                }
            }
        }
        let mut found: Option<(String, u64, usize)> = None;
        for t in &self.p.tops {
            if let crate::ast::TopKind::Variant { name, arms } = &t.kind {
                for (idx, arm) in arms.iter().enumerate() {
                    let (an, arity) = Self::arm_name_arity(arm);
                    if an == want_arm {
                        if found.is_some() {
                            return Err(format!("ambiguous unqualified match arm {}", fname));
                        }
                        found = Some((name.clone(), idx as u64, arity));
                    }
                }
            }
        }
        Ok(found)
    }
    /// T89: number of declared arms of a `Q(variant)` by name.
    fn variant_arity(&self, name: &str) -> Option<usize> {
        for t in &self.p.tops {
            if let crate::ast::TopKind::Variant { name: n, arms } = &t.kind {
                if n == name { return Some(arms.len()); }
            }
        }
        None
    }
    /// T88b: emit `CONST arm_idx` (`bnd >= arm_idx.max(1)`).
    fn emit_arm_idx_const(&mut self, arm_idx: u64, hi: u64) -> u64 {
        let mut tagops = int_pos(arm_idx);
        tagops.extend_from_slice(&bnd(hi.max(arm_idx).max(1)));
        self.emit(OP_CONST, &tagops)
    }

    fn charge_now(&self) -> u64 {
        self.op_tags.iter().zip(&self.hash_bnds).map(|(t, b)| charge_at(*t, *b)).sum()
    }

    fn bind_ref(&mut self, name: String, ty: Option<&str>, r: u64) {
        self.refs.insert(name.clone(), r);
        if let Some(t) = ty {
            self.types.insert(name, QType::parse(t));
        }
    }

    fn resolve_ty(&self, ty: &QType) -> QType {
        ty.resolve(&self.erased.type_defs)
    }

    /// Declared `(elem, cap(N))` of an array-valued expression: a bound
    /// identifier's qtype, or the explicit generic args of an `arr_new` ctor.
    fn array_parts_of(&self, id: NodeId) -> Option<(QType, u64)> {
        match &self.p.node(id).kind {
            NodeKind::Ident(s) => self.resolve_ty(self.types.get(s)?).array_parts(),
            NodeKind::Ctor { name, args } if name == "arr_new" => {
                let elem = args.split('|').next()?.trim().to_string();
                Some((QType::parse(&elem), ctor_cap(args)?))
            }
            _ => None,
        }
    }

    /// Declared `cap(N)` of an array-valued expression.
    fn array_cap_of(&self, id: NodeId) -> Option<u64> {
        self.array_parts_of(id).map(|(_, c)| c)
    }

    /// Declared `elem_bnd(T)` of an array-valued expression.
    /// T150 (§8.2.1): finite bound of a qtype for signature words.
    fn qtype_hi(&self, t: &QType) -> u64 {
        let resolved = t.resolve(&self.erased.type_defs);
        resolved
            .bound_hi()
            .or_else(|| match &resolved {
                QType::Alias(n) => self.erased.bounds.get(n).copied(),
                _ => None,
            })
            .unwrap_or(u64::MAX)
    }

    /// T150 (§8.2.1): `rtag = 2` container signature words for a declared
    /// type string, or `None` for non-container shapes (scalar `bnd`
    /// emission is unchanged at those call sites).
    fn sig_words_for_ty(&self, ty: &str) -> Option<Vec<u64>> {
        let resolved = QType::parse(ty).resolve(&self.erased.type_defs);
        match &resolved {
            QType::Array { elem, cap } => {
                let mut w = vec![2u64, 1u64];
                w.extend_from_slice(&int_pos(*cap));
                w.extend_from_slice(&int_pos(self.qtype_hi(elem)));
                Some(w)
            }
            QType::Table { key, val, cap } => {
                let mut w = vec![2u64, 2u64];
                w.extend_from_slice(&int_pos(*cap));
                w.extend_from_slice(&int_pos(self.qtype_hi(key)));
                w.extend_from_slice(&int_pos(self.qtype_hi(val)));
                Some(w)
            }
            _ => None,
        }
    }

    /// T191: intra-frame block-argument signature words for a declared
    /// type: the `rtag = 2` container layout via `sig_words_for_ty` for
    /// `Q(array)`/`Q(table)` shapes, else the legacy scalar/tuple
    /// `[rtag] + INT_POS(hi)` form (byte-identical to the pre-T191
    /// emission for every non-container type).
    fn block_sig_words(&self, ty: Option<&str>, hi: u64) -> Vec<u64> {
        if let Some(w) = ty.and_then(|t| self.sig_words_for_ty(t)) {
            return w;
        }
        let rtag = if ty
            .map(|t| self.resolve_ty(&QType::parse(t)).tuple_fields().is_some())
            .unwrap_or(false)
        {
            3u64
        } else {
            1u64
        };
        let mut w = vec![rtag];
        w.extend_from_slice(&int_pos(hi));
        w
    }

    /// T200 (§8.2.1 as amended at draft.36.10): frame-boundary signature
    /// words for a declared type: the container layout when
    /// `sig_words_for_ty` applies, else `[rtag] ++ INT_POS(scalar_bound)`
    /// with rtag=3 for tuple types and the caller's exact legacy scalar
    /// bound otherwise (scalar/container emission byte-identical; only
    /// the tuple rtag flips 1 -> 3 at boundary positions).
    fn boundary_sig_words(&self, ty: &str, scalar_bound: u64) -> Vec<u64> {
        if let Some(w) = self.sig_words_for_ty(ty) {
            return w;
        }
        let rtag = if self.resolve_ty(&QType::parse(ty)).tuple_fields().is_some() { 3u64 } else { 1u64 };
        let mut w = vec![rtag];
        w.extend_from_slice(&int_pos(scalar_bound));
        w
    }

    /// T200: call-site return signature words for a callee by name:
    /// container layout for container returns, rtag=3 for tuple
    /// returns, else the legacy scalar `bnd(scalar_bound)`.
    fn callee_ret_sig_words(&self, fname: &str, scalar_bound: u64) -> Vec<u64> {
        for t in &self.p.tops {
            match &t.kind {
                TopKind::Pattern { name, ret, .. } | TopKind::Workflow { name, ret, .. } => {
                    if name == fname && !ret.is_empty() {
                        return self.boundary_sig_words(ret, scalar_bound);
                    }
                }
                _ => {}
            }
        }
        let mut w = vec![1u64];
        w.extend_from_slice(&int_pos(scalar_bound));
        w
    }

    fn array_elem_hi(&self, id: NodeId) -> Option<u64> {
        let (elem, _) = self.array_parts_of(id)?;
        let resolved = elem.resolve(&self.erased.type_defs);
        resolved.bound_hi().or_else(|| match &resolved {
            QType::Alias(n) => self.erased.bounds.get(n).copied(),
            _ => None,
        })
    }

    /// T195: shared block-arm lowering: lower a block's statements in
    /// order (Binds mint refs, bare statements evaluate for effect),
    /// then its optional tail. A tail-less block yields None. Non-block
    /// arms delegate straight to `value`. (The legacy inline copies in
    /// Split/Load keep their emission untouched.)
    fn block_value(&mut self, id: NodeId, declared_ty: Option<&str>) -> Option<u64> {
        let parts = match &self.p.node(id).kind {
            NodeKind::Block { stmts, tail } => Some((stmts.clone(), *tail)),
            _ => None,
        };
        match parts {
            Some((stmts, tail)) => {
                for s in &stmts {
                    if self.terminated {
                        break;
                    }
                    if let NodeKind::Bind { target, ty, value } = &self.p.node(*s).kind {
                        if let Some(r) = self.value(*value, ty.as_deref()) {
                            self.bind_ref(target.clone(), ty.as_deref(), r);
                        }
                    } else {
                        let _ = self.value(*s, None);
                    }
                }
                if self.terminated {
                    return None;
                }
                match tail {
                    Some(t) => self.value(t, declared_ty),
                    None => None,
                }
            }
            None => self.value(id, declared_ty),
        }
    }

    /// T195: true when the current block's last emitted instruction is
    /// HALT (a halting arm via `Q(halt_with)`), so it emits no join jump.
    fn cur_block_halted(&self) -> bool {
        if self.op_tags.last() == Some(&OP_HALT) {
            return true;
        }
        self.op_tags.is_empty() && self.blocks[self.cur].op_tags.last() == Some(&OP_HALT)
    }

    /// T195: static join plan for branch arms: `(join_value, mixed)`.
    /// `join_value` holds when some non-halting arm yields a tail value;
    /// `mixed` when such an arm coexists with a non-halting tail-less arm.
    fn arm_join_plan(&self, exprs: &[NodeId]) -> (bool, bool) {
        let is_halt_call = |id: NodeId| {
            matches!(&self.p.node(id).kind, NodeKind::Call { name, .. } if name == "halt_with")
        };
        // T198: an arm containing Q(break) (targeting an enclosing loop,
        // not a nested loop/fold) needs no join value from this branch.
        let arm_has_break = |root: NodeId| -> bool {
            let mut stack = vec![root];
            let mut seen = std::collections::HashSet::new();
            while let Some(id) = stack.pop() {
                if !seen.insert(id) {
                    continue;
                }
                match &self.p.node(id).kind {
                    NodeKind::Break { .. } => return true,
                    NodeKind::Loop { .. } | NodeKind::Fold { .. } => {}
                    NodeKind::Block { stmts, tail } => {
                        stack.extend(stmts.iter().copied());
                        if let Some(t) = tail {
                            stack.push(*t);
                        }
                    }
                    NodeKind::Match { scrut, arms } => {
                        stack.push(*scrut);
                        stack.extend(arms.iter().map(|(_, a)| *a));
                    }
                    NodeKind::If { cond, t, f } => {
                        stack.push(*cond);
                        stack.push(*t);
                        stack.push(*f);
                    }
                    NodeKind::Split { scrut, t, f } => {
                        stack.push(*scrut);
                        stack.push(*t);
                        stack.push(*f);
                    }
                    NodeKind::Load { tbl, key, or_else, .. } => {
                        stack.push(*tbl);
                        stack.push(*key);
                        if let Some(o) = or_else {
                            stack.push(*o);
                        }
                    }
                    NodeKind::Call { args, .. } => stack.extend(args.iter().copied()),
                    NodeKind::Tuple(xs) => stack.extend(xs.iter().copied()),
                    NodeKind::Binary { lhs, rhs, .. } => {
                        stack.push(*lhs);
                        stack.push(*rhs);
                    }
                    NodeKind::Bind { value, .. } => stack.push(*value),
                    NodeKind::Postfix { base, .. } => stack.push(*base),
                    _ => {}
                }
            }
            false
        };
        let mut join_value = false;
        let mut tail_less = false;
        for e in exprs {
            let (has_tail, halts) = match &self.p.node(*e).kind {
                NodeKind::Block { stmts, tail } => {
                    let halts = stmts.iter().any(|s| {
                        is_halt_call(*s)
                            || matches!(&self.p.node(*s).kind, NodeKind::Bind { value, .. } if is_halt_call(*value))
                    }) || tail.map(|t| is_halt_call(t)).unwrap_or(false);
                    (tail.is_some(), halts)
                }
                _ => (true, is_halt_call(*e)),
            };
            let halts = halts || arm_has_break(*e);
            if has_tail && !halts {
                join_value = true;
            }
            if !has_tail && !halts {
                tail_less = true;
            }
        }
        (join_value, join_value && tail_less)
    }

    /// T195: lower each arm exclusively in its own block (target handle
    /// already allocated), then jump to the shared join. Halting arms
    /// emit no jump. Returns false when a runtime mixed arm diag fires.
    fn lower_arm_blocks(
        &mut self,
        arms: &[(NodeId, u64)],
        join_value: bool,
        join_t: u64,
        declared_ty: Option<&str>,
        sp: Span,
    ) -> bool {
        for (expr, tgt) in arms {
            let nb = self.begin_block(Vec::new());
            self.place_target(*tgt, nb);
            let ndiag = self.diags.len();
            let v = self.block_value(*expr, declared_ty);
            if self.cur_block_halted() || self.terminated {
                continue;
            }
            if v.is_none() && self.diags.len() > ndiag {
                // The arm already diagnosed its own failure; preserve the
                // legacy no-jump behaviour on that path (no second diag).
                continue;
            }
            let at = self.words.len();
            match (join_value, v) {
                (true, Some(v)) => {
                    self.push(insn(OP_JMP, &[0, 1, v]));
                }
                (true, None) => {
                    self.diags.push(diag(
                        "E_LOWERING_AMBIGUOUS",
                        sp,
                        "construct has no declared lowering",
                        "arms that both yield a value or both yield none (halting arms excepted)",
                        "one arm yields a value and a non-halting arm yields none",
                        "give every non-halting arm a `-> expr` tail or none of them",
                    ));
                    return false;
                }
                (false, _) => {
                    self.push(insn(OP_JMP, &[0, 0]));
                }
            }
            self.note_target_word(join_t, at + 1);
            self.blocks[self.cur].edges.push(join_t);
        }
        true
    }

    /// T195: scalar `Q(match)` lowering. Cases are canonical decimal
    /// heads (parser-encoded from `Q(k)`/`-Q(k)`); `else` is the optional
    /// fallthrough arm. Duplicate / out-of-range / mixed heads and, with
    /// no `else`, a case count differing from the declared range size
    /// fail closed `E_LOWERING_AMBIGUOUS`. Dispatch is a CONST+CMP+BR EQ
    /// check chain over the scrutinee sid into the shared arity-1 (or
    /// arity-0 when no arm yields) join.
    fn match_scalar_value(
        &mut self,
        s: u64,
        arms: &[(String, NodeId)],
        lo: i128,
        hi: i128,
        declared_ty: Option<&str>,
        hi_bound: u64,
        sp: Span,
    ) -> Option<u64> {
        let mut cases: Vec<(i128, NodeId)> = Vec::new();
        let mut else_arm: Option<NodeId> = None;
        for (head, e) in arms {
            if head == "else" {
                if else_arm.is_some() {
                    self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                        "at most one else arm", "duplicate else arm", "name the fallthrough arm else once"));
                    return None;
                }
                else_arm = Some(*e);
            } else if let Ok(v) = head.parse::<i128>() {
                if v < lo || v > hi {
                    self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                        &format!("a case in [{lo}..{hi}]"), &format!("case {v} out of range"),
                        "declare only cases inside the scrutinee range"));
                    return None;
                }
                if cases.iter().any(|(c, _)| *c == v) {
                    self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                        "unique scalar case values", &format!("duplicate case {v}"), "name each case once"));
                    return None;
                }
                cases.push((v, *e));
            } else {
                self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                    "scalar case heads or one else arm", &format!("mixed or unknown arm head {head}"),
                    "use Q(k) cases with an optional else on a scalar scrutinee"));
                return None;
            }
        }
        if else_arm.is_none() {
            let range_len = (hi - lo + 1) as u128;
            if cases.len() as u128 != range_len {
                self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                    &format!("exhaustive scalar cases over [{lo}..{hi}]"),
                    &format!("{} cases for {} values", cases.len(), range_len),
                    "list every value once or add an else arm"));
                return None;
            }
        }
        let mut all_exprs: Vec<NodeId> = cases.iter().map(|(_, e)| *e).collect();
        if let Some(e) = else_arm {
            all_exprs.push(e);
        }
        let (join_value, mixed) = self.arm_join_plan(&all_exprs);
        if mixed {
            self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                "arms that both yield a value or both yield none (halting arms excepted)",
                "one arm yields a value and a non-halting arm yields none",
                "give every non-halting arm a `-> expr` tail or none of them"));
            return None;
        }
        let join_t = self.new_target();
        let mut pairs: Vec<(NodeId, u64)> = Vec::new();
        let case_ts: Vec<u64> = cases.iter().map(|_| self.new_target()).collect();
        for (i, (v, e)) in cases.iter().enumerate() {
            pairs.push((*e, case_ts[i]));
            if else_arm.is_none() && i + 1 == cases.len() {
                // Exhaustive by range count: the last case is the
                // remaining value, reached by JMP (variant-match idiom).
                let at = self.words.len();
                self.push(insn(OP_JMP, &[0, 0]));
                self.note_target_word(case_ts[i], at + 1);
                self.blocks[self.cur].edges.push(case_ts[i]);
                break;
            }
            let mut imm = if *v >= 0 {
                int_pos(*v as u64)
            } else {
                let mut im = int_pos(v.unsigned_abs() as u64);
                im[0] = TT_INT_NEG;
                im
            };
            imm.extend_from_slice(&bnd(hi_bound));
            let ci = self.emit(OP_CONST, &imm);
            let mut cmpops = vec![s, ci];
            cmpops.extend_from_slice(&int_pos(0));
            cmpops.extend_from_slice(&int_pos(0));
            let cmp = self.emit(OP_CMP, &cmpops);
            let next_check = self.new_target();
            let at = self.words.len();
            self.push(insn(OP_BR, &[CC_EQ, cmp, 0, 0, 0, 0]));
            self.note_target_word(case_ts[i], at + 3);
            self.note_target_word(next_check, at + 5);
            self.blocks[self.cur].edges.push(case_ts[i]);
            self.blocks[self.cur].edges.push(next_check);
            let nb = self.begin_block(Vec::new());
            self.place_target(next_check, nb);
        }
        if let Some(e) = else_arm {
            let else_t = self.new_target();
            pairs.push((e, else_t));
            let at = self.words.len();
            self.push(insn(OP_JMP, &[0, 0]));
            self.note_target_word(else_t, at + 1);
            self.blocks[self.cur].edges.push(else_t);
        }
        if !self.lower_arm_blocks(&pairs, join_value, join_t, declared_ty, sp) {
            return None;
        }
        if join_value {
            let jb = self.begin_block(vec![self.block_sig_words(declared_ty, hi_bound)]);
            self.place_target(join_t, jb);
            Some(self.blocks[jb as usize].arg_sids[0])
        } else {
            let jb = self.begin_block(Vec::new());
            self.place_target(join_t, jb);
            None
        }
    }

    fn value(&mut self, id: NodeId, declared_ty: Option<&str>) -> Option<u64> {
        let node = self.p.node(id);
        let sp = node.span;
        let hi = declared_ty
            .and_then(|t| self.erased.bounds.get(t).copied())
            .or_else(|| bound_hi(declared_ty.unwrap_or("")))
            .unwrap_or(u64::MAX);
        match &node.kind {
            NodeKind::QPrim { core, neg, .. } => {
                // T207: only a numeric anchor is a constant. A symbolic head
                // (`Q(bypass)`, `Q(6:sym)`) has no declared lowering; decoding
                // it as `Q(0)` would silently zero a symbolic value.
                let v = match core.parse::<u64>() {
                    Ok(v) => v,
                    Err(_) => {
                        self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                            "a numeric Q(k) anchor value", &format!("symbolic qprim {}", core),
                            "use a numeric anchor, a declared builtin call, or a declared binding"));
                        return None;
                    }
                };
                let mut imm = int_pos(v);
                if *neg && v > 0 { imm[0] = TT_INT_NEG; }
                let mut ops = imm;
                ops.extend_from_slice(&bnd(hi));
                Some(self.emit(OP_CONST, &ops))
            }
            NodeKind::Ident(s) => {
                if let Some(&r) = self.refs.get(s) { return Some(r); }
                // §7.1 resolution (a): Q(blanket) zero-arg instantiation.
                if let Some(&h) = self.erased.blankets.get(s) {
                    let mut ops = int_pos(0);
                    ops.extend_from_slice(&bnd(h));
                    return Some(self.emit(OP_CONST, &ops));
                }
                // T88b: 0-arg Q(variant) constructor `A` / `V::A` (not bound,
                // not a blanket): `OP_TUPLE k=2 [CONST arm_idx, CONST 0]`.
                // `arm_idx` = 0-based declaration order. Registry read from
                // `self.p.tops`, NOT `self.refs`. `V::A` disambiguates;
                // unqualified `A` requires uniqueness across `Q(variant)`s.
                match self.resolve_variant_arm(s) {
                    Ok(Some((arm_idx, 0))) => {
                        let tag = self.emit_arm_idx_const(arm_idx, hi);
                        let mut zops = int_pos(0); zops.extend_from_slice(&bnd(hi));
                        let zero = self.emit(OP_CONST, &zops);
                        return Some(self.emit_tuple2(tag, zero, hi));
                    }
                    Ok(Some((_, _))) => {
                        self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                            "a 0-arg Q(variant) constructor arm", &format!("arity mismatch {}", s),
                            "apply the declared number of arguments")); return None;
                    }
                    Ok(None) => {}
                    Err(e) => {
                        self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                            "an unambiguous Q(variant) constructor arm", &format!("{}", e),
                            "use `V::Arm` to disambiguate")); return None;
                    }
                }
                self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                    "a declared SSA binding or blanket instantiation", &format!("unbound identifier {}", s),
                    "declare the lowering mapping before emitting"));
                None
            }
            NodeKind::Binary { op, lhs, rhs } => {
                let (l, r) = self.norm.commutative_sorted.get(&id).copied().unwrap_or((*lhs, *rhs));
                // T194: logical `&&` / `||` normalize each operand to exact
                // {0,1} (true iff nonzero) and compose boolean-wise;
                // non-short-circuit, matching the strict binary surface.
                if op == "&&" || op == "||" {
                    let av = self.value(l, declared_ty)?;
                    let bv = self.value(r, declared_ty)?;
                    let z = self.emit_bool_const(0);
                    let sa = self.emit_signed_cmp(av, z);
                    let a = self.emit_bool_arith(OP_MUL, sa, sa);
                    let sb = self.emit_signed_cmp(bv, z);
                    let b = self.emit_bool_arith(OP_MUL, sb, sb);
                    if op == "&&" {
                        return Some(self.emit_bool_arith(OP_MUL, a, b));
                    }
                    let na = self.emit_bool_sub_const(a, 1);
                    let nb = self.emit_bool_sub_const(b, 1);
                    let prod = self.emit_bool_arith(OP_MUL, na, nb);
                    return Some(self.emit_bool_sub_const(prod, 1));
                }
                // T238: OP_BYPASS arithmetic identity elision (subset of the
                // Layer-3 sixteen-rule suite, qexpr §4.6.1): A + Q(0) and
                // A * Q(1) (either side) emit no binary op — the operand ref
                // is the result, at the declared bound. Scope is deliberately
                // narrow: direct numeric literal on one side, a *named*
                // simple binding on the other (`simple_operand`). Literal-
                // literal forms (e.g. the Stage-2 seed parity case `0+0`)
                // are not elided here: the seed emitters own that shape and
                // byte parity with them is the self-bootstrap invariant.
                if op == "+" || op == "*" {
                    let lit = |id: NodeId| -> Option<i64> {
                        match &self.p.node(id).kind {
                            NodeKind::QPrim { core, neg, .. } if !*neg => core.parse::<i64>().ok(),
                            _ => None,
                        }
                    };
                    let named_simple = |id: NodeId| -> bool {
                        matches!(&self.p.node(id).kind, NodeKind::Ident(_))
                            && simple_operand(self.p, id, 0)
                    };
                    let ident_val: i64 = if op == "+" { 0 } else { 1 };
                    if lit(r) == Some(ident_val) && named_simple(l) {
                        return self.value(l, declared_ty);
                    }
                    if lit(l) == Some(ident_val) && named_simple(r) {
                        return self.value(r, declared_ty);
                    }
                }
                let tag = match op.as_str() {
                    "+" => OP_ADD, "-" => 6, "*" => OP_MUL,
                    "=" | "!=" | "~=" | "<" | "<=" | ">" | ">=" => OP_CMP,
                    _ => {
                        self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                            "a declared binary opcode", op, "declare the lowering mapping"));
                        return None;
                    }
                };
                if matches!(op.as_str(), "=" | "!=" | "~=" | "<" | "<=" | ">" | ">=") {
                    // OP_CMP yields a sign in {-1,0,+1}. Fold it into an exact
                    // boolean {0,1}; every emitted op carries bnd(1) so QnIR's
                    // bound checks admit the intermediate products.
                    let a = self.value(l, declared_ty)?;
                    let b = self.value(r, declared_ty)?;
                    let s = self.emit_signed_cmp(a, b);
                    return Some(match op.as_str() {
                        "!=" => self.emit_bool_arith(OP_MUL, s, s),
                        "=" | "~=" => {
                            let sq = self.emit_bool_arith(OP_MUL, s, s);
                            self.emit_bool_sub_const(sq, 1)
                        }
                        ">=" => {
                            let m1 = self.emit_bool_const(-1);
                            self.emit_signed_cmp(s, m1)
                        }
                        "<" => {
                            let m1 = self.emit_bool_const(-1);
                            let ge = self.emit_signed_cmp(s, m1);
                            self.emit_bool_sub_const(ge, 1)
                        }
                        "<=" => {
                            let one = self.emit_bool_const(1);
                            self.emit_signed_cmp(one, s)
                        }
                        ">" => {
                            let one = self.emit_bool_const(1);
                            let le = self.emit_signed_cmp(one, s);
                            self.emit_bool_sub_const(le, 1)
                        }
                        _ => unreachable!(),
                    });
                }
                let a = self.value(l, declared_ty)?;
                let b = self.value(r, declared_ty)?;
                let mut ops = vec![a, b];
                ops.extend_from_slice(&bnd(hi));
                Some(self.emit(tag, &ops))
            }
            NodeKind::Tuple(v) => {
                let mut rs = Vec::new();
                for &x in v { rs.push(self.value(x, None)?); }
                let k = rs.len() as u64;
                let mut ops = vec![k];
                for _ in &rs { ops.extend_from_slice(&bnd(hi)); }
                ops.extend_from_slice(&rs);
                Some(self.emit(OP_TUPLE, &ops))
            }
            NodeKind::Range { lo, hi, .. } => {
                // §7.1: TUPLE of two CONST endpoints with the declared bound.
                let h = declared_ty.and_then(bound_hi).unwrap_or(u64::MAX);
                let a = self.value(*lo, declared_ty)?;
                let b = self.value(*hi, declared_ty)?;
                let mut ops = vec![2u64];
                ops.extend_from_slice(&bnd(h));
                ops.extend_from_slice(&bnd(h));
                ops.extend_from_slice(&[a, b]);
                Some(self.emit(OP_TUPLE, &ops))
            }
            NodeKind::Call { name, args } => {
                // Generic postfix call: args[0] names the callee.
                if name == "call" && !args.is_empty() {
                    if let NodeKind::Ident(fname) = &self.p.node(args[0]).kind {
                        let fname = fname.clone();
                        let rest = args[1..].to_vec();
                        if let Some(want) = identity_arity(fname.as_str()) {
                            if rest.len() != want {
                                self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                                    &format!("{} operand(s) for {}", want, fname),
                                    &format!("{} with {}", fname, rest.len()),
                                    "apply the declared arity of the identity"));
                                return None;
                            }
                            if fname == "may_emit" {
                                // T208: the §5.2 result is `bool`: evaluate the
                                // operand (preserving its diagnostics and
                                // charges) under its own bound — the result
                                // bound must not leak into it — discard its
                                // ref, and emit bool CONST 1.
                                let _ = self.value(rest[0], None)?;
                                return Some(self.emit_bool_const(1));
                            }
                            return self.value(rest[0], declared_ty);
                        }
                        if fname == "zoom" {
                            return self.emit_zoom(id, hi, sp);
                        }
                        if let Some(&cid) = self.callee_ids.get(&fname) {
                            // §8.2: OP_CALL = tag, callee_id, argc, argc×ref,
                            // retc, retc×bnd, ext. All declared arguments are
                            // encoded; `rest[0]` alone silently truncated
                            // multi-argument patterns (T53 blocker).
                            let mut ops = vec![cid, rest.len() as u64];
                            for a in &rest {
                                ops.push(self.value(*a, None)?);
                            }
                            ops.push(1u64); // retc
                            // T150/T200: container returns carry the
                            // `rtag = 2` signature, tuple returns carry
                            // `rtag = 3`, scalar returns keep `bnd(hi)`.
                            let ret_words = self.callee_ret_sig_words(&fname, hi);
                            ops.extend_from_slice(&ret_words);
                            return Some(self.emit(OP_CALL, &ops));
                        }
                        // T88b: Q(variant) constructor call `A(...)` / `V::A(...)`
                        // AFTER scale/zoom/callee; `c = args-1`. NOT Q(match).
                        //   arity==0 `A()` -> `OP_TUPLE k=2 [arm_idx, 0]`
                        //   arity==1 `A(e)` -> `OP_TUPLE k=2 [arm_idx, e]`
                        //   arity>=2 `A(e1..ek)` -> `OP_TUPLE k=2 [arm_idx, OP_TUPLE k=k [e1..ek]]`
                        // `arm_idx` = 0-based Q(variant) declaration order.
                        match self.resolve_variant_arm(fname.as_str()) {
                            Ok(Some((arm_idx, arity))) => {
                                let call_args = args.len() - 1; // args[0] is callee
                                if call_args != arity {
                                    self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                                        "declared Q(variant) arm arity", &format!("{} expects {} args, got {}", fname, arity, call_args),
                                        "apply the declared number of arguments")); return None;
                                }
                                let tag = self.emit_arm_idx_const(arm_idx, hi);
                                let payload = if arity == 0 {
                                    let mut zops = int_pos(0); zops.extend_from_slice(&bnd(hi));
                                    self.emit(OP_CONST, &zops)
                                } else if arity == 1 {
                                    self.value(rest[0], None)?
                                } else {
                                    let mut vals = Vec::new();
                                    for a in &rest { vals.push(self.value(*a, None)?); }
                                    self.emit_tuple(&vals, hi)
                                };
                                return Some(self.emit_tuple2(tag, payload, hi));
                            }
                            Ok(None) => {}
                            Err(e) => {
                                self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                                    "an unambiguous Q(variant) constructor arm", &format!("{}", e),
                                    "use `V::Arm` to disambiguate")); return None;
                            }
                        }
                        self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                            "a declared call-site callee id", &format!("call site {}", fname),
                            "declare the lowering mapping before emitting"));
                        return None;
                    }
                }
                // T194: unary `~` (CAE `Call{name:"tilde"}`) is fixed-width
                // bitwise NOT: BXOR(x, mask(w)) with mask = 2^w - 1 under
                // qir-enc-5. Unary `-` is SUB(CONST 0, x) under the declared
                // result bound. Both are emitted only from these two parse
                // shapes; `-Q(k)` remains a signed `qprim` literal.
                if name == "tilde" && args.len() == 1 {
                    if !self.bootstrap {
                        self.diags.push(diag("E_TARGET_MISMATCH", sp, "bootstrap opcode outside qir-enc-5",
                            "--target qir-enc-5", "unary ~", "select qir-enc-5 or remove the operation"));
                        return None;
                    }
                    let w = width_of_hi(hi);
                    let mask = if w == 64 { u64::MAX } else { (1u64 << w) - 1 };
                    let x = self.value(args[0], declared_ty)?;
                    let mut cops = int_pos(mask);
                    cops.extend_from_slice(&bnd(hi));
                    let c = self.emit(OP_CONST, &cops);
                    let mut ops = vec![x, c];
                    ops.extend_from_slice(&bnd(w));
                    return Some(self.emit(OP_BXOR, &ops));
                }
                if name == "unary_minus" && args.len() == 1 {
                    let x = self.value(args[0], declared_ty)?;
                    let mut zops = int_pos(0);
                    zops.extend_from_slice(&bnd(hi));
                    let z = self.emit(OP_CONST, &zops);
                    let mut ops = vec![z, x];
                    ops.extend_from_slice(&bnd(hi));
                    return Some(self.emit(OP_SUB, &ops));
                }
                // T194: Euclidean quotient/remainder over QnIR DIV(8)/MOD(9).
                // DIV truncates toward zero; MOD(9) yields the non-negative
                // magnitude of that truncated remainder. `div_euc` recovers
                // the signed remainder `a - b*q` and subtracts `sign(b)` when
                // it is negative; `mod_euc` maps `r_abs` to Euclidean form
                // `|b| - r_abs` exactly when `a < 0` and `r_abs != 0`.
                // Intermediates carry bnd(u64::MAX); the result carries the
                // declared bound.
                if (name == "div_euc" || name == "mod_euc") && args.len() == 2 {
                    let big = u64::MAX;
                    let a = self.value(args[0], None)?;
                    let b = self.value(args[1], None)?;
                    let mut zo = int_pos(0);
                    zo.extend_from_slice(&bnd(big));
                    let z = self.emit(OP_CONST, &zo);
                    let sb = self.emit_signed_cmp(b, z); // sign(b) in {-1,0,1}
                    let m1 = self.emit_bool_const(-1);
                    if name == "mod_euc" {
                        let r = { let mut o = vec![a, b]; o.extend_from_slice(&bnd(big)); self.emit(OP_MOD, &o) };
                        let babs = { let mut o = vec![b, sb]; o.extend_from_slice(&bnd(big)); self.emit(OP_MUL, &o) };
                        // neg_a = 1 iff a < 0; nz = 1 iff r != 0; n = neg_a*nz.
                        let sa = self.emit_signed_cmp(a, z);
                        let ta = self.emit_signed_cmp(sa, m1);
                        let sqa = self.emit_bool_arith(OP_MUL, ta, ta);
                        let nega = self.emit_bool_sub_const(sqa, 1);
                        let sr = self.emit_signed_cmp(r, z);
                        let nz = self.emit_bool_arith(OP_MUL, sr, sr);
                        let n = self.emit_bool_arith(OP_MUL, nega, nz);
                        let twice = { let mut o = vec![r, r]; o.extend_from_slice(&bnd(big)); self.emit(OP_ADD, &o) };
                        let delta = { let mut o = vec![babs, twice]; o.extend_from_slice(&bnd(big)); self.emit(OP_SUB, &o) };
                        let adj = { let mut o = vec![n, delta]; o.extend_from_slice(&bnd(big)); self.emit(OP_MUL, &o) };
                        let e = { let mut o = vec![r, adj]; o.extend_from_slice(&bnd(hi)); self.emit(OP_ADD, &o) };
                        return Some(e);
                    }
                    let q = { let mut o = vec![a, b]; o.extend_from_slice(&bnd(big)); self.emit(OP_DIV, &o) };
                    let bq = { let mut o = vec![b, q]; o.extend_from_slice(&bnd(big)); self.emit(OP_MUL, &o) };
                    let rem = { let mut o = vec![a, bq]; o.extend_from_slice(&bnd(big)); self.emit(OP_SUB, &o) };
                    let sr = self.emit_signed_cmp(rem, z);
                    let t = self.emit_signed_cmp(sr, m1);
                    let sq = self.emit_bool_arith(OP_MUL, t, t);
                    let n = self.emit_bool_sub_const(sq, 1); // 1 iff rem < 0
                    let qadj = { let mut o = vec![n, sb]; o.extend_from_slice(&bnd(big)); self.emit(OP_MUL, &o) };
                    let qe = { let mut o = vec![q, qadj]; o.extend_from_slice(&bnd(hi)); self.emit(OP_SUB, &o) };
                    return Some(qe);
                }
                if matches!(name.as_str(), "band" | "bor" | "bxor" | "bshl" | "bshr") && args.len() == 2 {
                    if !self.bootstrap {
                        self.diags.push(diag("E_TARGET_MISMATCH", sp, "bootstrap opcode outside qir-enc-5",
                            "--target qir-enc-5", name, "select qir-enc-5 or remove the bootstrap operation"));
                        return None;
                    }
                    let a = self.value(args[0], declared_ty)?;
                    let b = self.value(args[1], declared_ty)?;
                    let tag = match name.as_str() {
                        "band" => OP_BAND, "bor" => OP_BOR, "bxor" => OP_BXOR,
                        "bshl" => OP_BSHL, _ => OP_BSHR,
                    };
                    let mut ops = vec![a, b];
                    ops.extend_from_slice(&bnd(width_of_hi(hi)));
                    return Some(self.emit(tag, &ops));
                }
                if name == "hash" && args.len() == 2 {
                    if !self.bootstrap {
                        self.diags.push(diag("E_TARGET_MISMATCH", sp, "bootstrap opcode outside qir-enc-5",
                            "--target qir-enc-5", "Q(hash)", "select qir-enc-5 or remove the bootstrap operation"));
                        return None;
                    }
                    let a = self.value(args[0], None)?;
                    let b_bnd = self.qprim_num(args[1]).unwrap_or(64).max(1).min(65536);
                    return Some(self.emit(OP_HASH, &[a, b_bnd]));
                }
                if name == "2:cons" && args.len() == 2 {
                    let a = self.value(args[0], None)?;
                    let b = self.value(args[1], None)?;
                    let mut ops = vec![2u64];
                    ops.extend_from_slice(&bnd(hi));
                    ops.extend_from_slice(&bnd(hi));
                    ops.extend_from_slice(&[a, b]);
                    return Some(self.emit(OP_TUPLE, &ops));
                }
                if name == "metric_dot" && args.len() == 2 {
                    let a = self.value(args[0], None)?;
                    let b = self.value(args[1], None)?;
                    // T108: a tuple metric contracts element-wise (FIELD/MUL/
                    // ADD) so §6.4's `Pair = Q(tuple)<Stoich,Stoich>` executes
                    // instead of feeding a tuple to OP_MUL (typed fatal, T85).
                    // Scalars keep the exact pre-existing OP_MUL(a, b) bytes.
                    if let Some(sum) = self.emit_metric_dot_tuple(a, b, args[0], args[1]) {
                        return Some(sum);
                    }
                    let mut ops = vec![a, b];
                    ops.extend_from_slice(&bnd(hi));
                    return Some(self.emit(OP_MUL, &ops));
                }
                if matches!(name.as_str(), "3:cmp" | "4:zoom_cmp") && args.len() == 2 {
                    // T86 Q(3:cmp) + T87 Q(4:zoom_cmp): raw trivalent OP_CMP
                    // (tag 10) `-1/0/1`, rng=[-1..1], bnd=1; `emit_signed_cmp`.
                    // Q(4:zoom_cmp): QnIR Exec::Cmp Zoom branch + cmp_under_n
                    // handles Value::Zoom/Value::Int (minimal-zoom N), no QnIR
                    // change; `zoom(al,z_min)` emits m=0.
                    let a = self.value(args[0], None)?;
                    let b = self.value(args[1], None)?;
                    return Some(self.emit_signed_cmp(a, b));
                }
                if name == "arr_len" && args.len() == 1 {
                    // §7.1: ARR_LEN, ref(arr), bnd(len <= N), ext = 0; 4 U.
                    let cap = self.array_cap_of(args[0]).unwrap_or(u64::MAX);
                    let a = self.value(args[0], None)?;
                    let mut ops = vec![a];
                    ops.extend_from_slice(&bnd(cap));
                    return Some(self.emit(OP_ARR_LEN, &ops));
                }
                if name == "arr_get" && args.len() == 2 {
                    // §7.1: ARR_GET, ref(arr), ref(idx), bnd(val <= elem_bnd(T)); 8 U.
                    let elem_hi = self.array_elem_hi(args[0]).unwrap_or(u64::MAX);
                    let a = self.value(args[0], None)?;
                    let i = self.value(args[1], None)?;
                    let mut ops = vec![a, i];
                    ops.extend_from_slice(&bnd(elem_hi));
                    return Some(self.emit(OP_ARR_GET, &ops));
                }
                if name == "arr_set" && args.len() == 3 {
                    // §7.1: ARR_SET, ref(arr), ref(idx), ref(v), ext = 0; 10 U.
                    let a = self.value(args[0], None)?;
                    let i = self.value(args[1], None)?;
                    let v = self.value(args[2], None)?;
                    return Some(self.emit(OP_ARR_SET, &[a, i, v]));
                }
                if name == "store" && args.len() == 2 {
                    if let NodeKind::Tuple(pair) = &self.p.node(args[1]).kind {
                        if pair.len() == 2 {
                            let tbl = self.value(args[0], None)?;
                            let k = self.value(pair[0], None)?;
                            let v = self.value(pair[1], None)?;
                            let ops = vec![tbl, k, v];
                            return Some(self.emit(OP_TBL_SET, &ops));
                        }
                    }
                    // T218 (§7.1 as amended at draft.32): the append index is
                    // dynamic — ARR_LEN(arr) at the same 4 U the former
                    // CONST ordinal cost — never a static source-order
                    // ordinal, which miscompiles under branch arms, loop
                    // iterations, and interleaved containers.
                    let cap = self.array_cap_of(args[0]).unwrap_or(u64::MAX);
                    let arr = self.value(args[0], None)?;
                    let mut lops = vec![arr];
                    lops.extend_from_slice(&bnd(cap));
                    let ir = self.emit(OP_ARR_LEN, &lops);
                    let v = self.value(args[1], None)?;
                    let ops = vec![arr, ir, v];
                    return Some(self.emit(OP_ARR_SET, &ops));
                }
                if name == "halt_with" {
                    // EMIT kind=1 (declared witness kind), k=0, then HALT.
                    self.push(insn(OP_EMIT, &[1u64, 0u64]));
                    self.push(insn(OP_HALT, &[]));
                    return None;
                }
                if name == "zoom" {
                    return self.emit_zoom(id, hi, sp);
                }
                if let Some(want) = identity_arity(name.as_str()) {
                    if args.len() != want {
                        self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                            &format!("{} operand(s) for {}", want, name),
                            &format!("{} with {}", name, args.len()),
                            "apply the declared arity of the identity"));
                        return None;
                    }
                    if name == "may_emit" {
                        // T208: see the generic-call form above.
                        let _ = self.value(args[0], None)?;
                        return Some(self.emit_bool_const(1));
                    }
                    return self.value(args[0], declared_ty);
                }
                self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                    "an explicitly declared R11' table row", &format!("built-in {}", name),
                    "declare the lowering mapping before emitting"));
                None
            }
            NodeKind::Ctor { name, args } => {
                let tag = match name.as_str() { "arr_new" => 17, "tbl_new" => 23, _ => 0 };
                if tag == 0 {
                    self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                        "a declared container ctor", name, "declare the lowering mapping"));
                    return None;
                }
                let cap = ctor_cap(args).unwrap_or(0);
                let elem_name = args
                    .split('|')
                    .next()
                    .unwrap_or("")
                    .split(',')
                    .last()
                    .unwrap_or("")
                    .trim();
                // P13(c): a tuple-valued element bound is present and vacuous (0).
                let elem_hi = bound_hi(elem_name).or_else(|| self.erased.bounds.get(elem_name).copied()).unwrap_or(0);
                let mut ops = bnd(cap);
                ops.extend_from_slice(&bnd(elem_hi));
                Some(self.emit(tag, &ops))
            }
            NodeKind::Postfix { base, ops } => {
                // T45/T80: tuple projection .<uint> on Q(2:cons)/Q(tuple)/Q(hash)
                // -> FIELD with the declared field index (no bound witness).
                if ops.len() == 1 {
                    if let Some(idx) = ops[0]
                        .strip_prefix('.')
                        .and_then(|s| s.parse::<u64>().ok())
                    {
                        let b = self.value(*base, None)?;
                        return Some(self.emit(OP_FIELD, &[b, idx]));
                    }
                }
                if ops.len() == 1 && ops[0] == ".exact?" {
                    // CMP(value, canonical Q(0), rng [0..0]).
                    let v = self.value(*base, declared_ty)?;
                    let mut zops = int_pos(0);
                    zops.extend_from_slice(&bnd(hi));
                    let z = self.emit(OP_CONST, &zops);
                    let mut cops = vec![v, z];
                    cops.extend_from_slice(&int_pos(0)); // rng lo = 0
                    cops.extend_from_slice(&int_pos(0)); // rng hi = 0
                    return Some(self.emit(OP_CMP, &cops));
                }
                self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                    "a declared projection row", &format!("postfix {}", ops.join(",")),
                    "declare the lowering mapping before emitting"));
                None
            }
            NodeKind::Fold { seq, over, init, binders, body } if self.trip_ceiling > 1 => {
                // T140: reducible single-header BR/JMP fold (only under a
                // trip_ceiling > 1 profile; trip-1 keeps the legacy unrolled
                // path below bit-for-bit). Preheader emits ARR_LEN once and
                // evaluates dynamic lo/hi, then BRs on (i < limit) carrying
                // (acc, i) into the loop block and (acc) into an arity-1
                // join — the T139 Loop shape with (acc, i) as the carried
                // pair. `..<` iterates while i < hi; inclusive `..` folds
                // hi+1 into the limit. Empty ranges exit with init.
                let (lo_n, hi_n, excl) = match &self.p.node(*over).kind {
                    NodeKind::Range { lo, hi, excl } => (*lo, *hi, *excl),
                    _ => {
                        self.diags.push(diag(
                            "E_LOWERING_AMBIGUOUS",
                            sp,
                            "Q(fold) over a non-range form",
                            "a [lo..<hi] / [lo..hi] range",
                            "non-range over",
                            "declare an explicit range",
                        ));
                        return None;
                    }
                };
                let arr = self.value(*seq, None)?;
                let acc0 = self.value(*init, declared_ty)?;
                let lo_lit = self.qprim_num(lo_n);
                let hi_lit = self.qprim_num(hi_n);
                let cap_hi = self
                    .array_parts_of(*seq)
                    .map(|(_, c)| c)
                    .unwrap_or(u64::MAX);
                let limit_hi = match hi_lit {
                    Some(h) => {
                        if excl {
                            h
                        } else {
                            h.saturating_add(1)
                        }
                    }
                    None => cap_hi,
                };
                let elem_hi = self.array_elem_hi(*seq).unwrap_or(limit_hi);
                {
                    // ARR_LEN's bound is the container cap, not the range
                    // limit: QnIR checks `len <= bnd(hi)` against the store
                    // (the T99 re-minted-instance rejection at pc=(0,404)
                    // was the same site), so a range narrower than the
                    // array would fatal here.
                    let mut lops = vec![arr];
                    lops.extend_from_slice(&bnd(cap_hi));
                    let _ = self.emit(OP_ARR_LEN, &lops);
                }
                // Range CONST bounds cover both endpoints even for empty or
                // reversed ranges (lo may exceed the limit there).
                let range_bnd_hi = cap_hi.max(limit_hi);
                let lo_ref = match lo_lit {
                    Some(v) => {
                        let mut o = int_pos(v);
                        o.extend_from_slice(&bnd(range_bnd_hi));
                        self.emit(OP_CONST, &o)
                    }
                    None => self.value(lo_n, None)?,
                };
                let hi_ref = match hi_lit {
                    Some(v) => {
                        let mut o = int_pos(v);
                        o.extend_from_slice(&bnd(range_bnd_hi));
                        self.emit(OP_CONST, &o)
                    }
                    None => self.value(hi_n, None)?,
                };
                let one = {
                    let mut o = int_pos(1);
                    o.extend_from_slice(&bnd(range_bnd_hi));
                    self.emit(OP_CONST, &o)
                };
                let limit_ref = if excl {
                    hi_ref
                } else {
                    let mut o = vec![hi_ref, one];
                    o.extend_from_slice(&bnd(limit_hi));
                    self.emit(OP_ADD, &o)
                };
                let cmp0 = {
                    let mut o = vec![lo_ref, limit_ref];
                    o.extend_from_slice(&int_pos(0));
                    o.extend_from_slice(&int_pos(1));
                    self.emit(OP_CMP, &o)
                };
                let loop_t = self.new_target();
                let join_t = self.new_target();
                let jat = self.words.len();
                let br_ops = vec![0u64, cmp0, 0, 2, acc0, lo_ref, 0, 1, acc0];
                self.push(insn(OP_BR, &br_ops));
                self.note_target_word(loop_t, jat + 3);
                self.note_target_word(join_t, jat + 7);
                self.blocks[self.cur].edges.push(loop_t);
                self.blocks[self.cur].edges.push(join_t);
                let loop_b = self.begin_block(vec![
                    self.block_sig_words(declared_ty, hi),
                    self.block_sig_words(None, limit_hi),
                ]);
                let acc_sid = self.blocks[loop_b as usize].arg_sids[0];
                let i_sid = self.blocks[loop_b as usize].arg_sids[1];
                let saved_refs = self.refs.clone();
                let saved_types = self.types.clone();
                if binders.len() >= 2 {
                    self.refs.insert(binders[0].clone(), acc_sid);
                    self.refs.insert(binders[1].clone(), i_sid);
                }
                self.fold_depth += 1;
                let mut next_acc: Option<u64> = None;
                let mut bad_stmt: Option<(Span, String)> = None;
                match &self.p.node(*body).kind {
                    NodeKind::Block { stmts, tail } => {
                        for s in stmts {
                            match &self.p.node(*s).kind {
                                NodeKind::Bind { target, ty, value } => {
                                    match self.value(*value, ty.as_deref()) {
                                        Some(r) => {
                                            self.bind_ref(target.clone(), ty.as_deref(), r)
                                        }
                                        None => {
                                            bad_stmt = Some((
                                                self.p.node(*s).span,
                                                target.clone(),
                                            ));
                                            break;
                                        }
                                    }
                                }
                                NodeKind::Call { name, .. } if name == "drop" => {
                                    let _ = self.value(*s, None);
                                }
                                other => {
                                    let nm = match other {
                                        NodeKind::Call { name, .. } => name.clone(),
                                        NodeKind::Fold { .. } => "fold".into(),
                                        NodeKind::Loop { .. } => "loop".into(),
                                        NodeKind::Load { .. } => "load".into(),
                                        NodeKind::Emit(_) => "emit".into(),
                                        _ => "statement".into(),
                                    };
                                    bad_stmt = Some((self.p.node(*s).span, nm));
                                    break;
                                }
                            }
                        }
                        if bad_stmt.is_none() {
                            if let Some(t) = tail {
                                next_acc = self.value(*t, declared_ty);
                            }
                        }
                    }
                    _ => {}
                }
                self.fold_depth -= 1;
                self.refs = saved_refs;
                self.types = saved_types;
                if let Some((sp2, nm)) = bad_stmt {
                    self.diags.push(diag(
                        "E_LOWERING_AMBIGUOUS",
                        sp2,
                        "unsupported non-total statement in Q(fold) body",
                        "only Bind statements and a tail expression",
                        &nm,
                        "move side effects out of the fold body",
                    ));
                    return None;
                }
                let next_acc = match next_acc {
                    Some(r) => r,
                    None => {
                        let mut gops = vec![arr, i_sid];
                        gops.extend_from_slice(&bnd(elem_hi));
                        self.emit(OP_ARR_GET, &gops)
                    }
                };
                let inext = {
                    let mut o = vec![i_sid, one];
                    o.extend_from_slice(&bnd(limit_hi));
                    self.emit(OP_ADD, &o)
                };
                let cmp = {
                    let mut o = vec![inext, limit_ref];
                    o.extend_from_slice(&int_pos(0));
                    o.extend_from_slice(&int_pos(1));
                    self.emit(OP_CMP, &o)
                };
                let jat2 = self.words.len();
                let br2 = vec![0u64, cmp, 0, 2, next_acc, inext, 0, 1, next_acc];
                self.push(insn(OP_BR, &br2));
                self.note_target_word(loop_t, jat2 + 3);
                self.note_target_word(join_t, jat2 + 7);
                // T144: edges belong to the block that physically holds the
                // latch BR (`cur`), not the header variable — with a nested
                // construct in the body, `cur` is the nested join block and
                // attributing the edges to `loop_b` corrupts the DP graph.
                self.blocks[self.cur].edges.push(loop_t);
                self.blocks[self.cur].edges.push(join_t);
                self.flush_block();
                self.place_target(loop_t, loop_b);
                let join_b = self.begin_block(vec![self.block_sig_words(declared_ty, hi)]);
                self.place_target(join_t, join_b);
                Some(self.blocks[join_b as usize].arg_sids[0])
            }
            NodeKind::Fold { seq, over, init, binders, body } => {
                // Fully unrolled ARR_LEN + (ARR_GET + body) per declared range.
                let sname = match &self.p.node(*seq).kind { NodeKind::Ident(s) => s.clone(), _ => String::new() };
                let arr = self.value(*seq, None)?;
                let mut acc = self.value(*init, declared_ty)?;
                let (lo, hi) = match &self.p.node(*over).kind {
                    NodeKind::Range { lo, hi, .. } => (
                        self.qprim_num(*lo).unwrap_or(0),
                        self.qprim_num(*hi).unwrap_or(0),
                    ),
                    _ => (0, 0),
                };
                let mut lops = vec![arr];
                lops.extend_from_slice(&bnd(hi));
                let len = self.emit(OP_ARR_LEN, &lops);
                let _ = len;
                // ARR_GET's bound is `val <= elem_bnd(T)`, not the fold range
                // ceiling. Fall back to `hi` only when the element bound is
                // unavailable (e.g. a tuple/variant element such as §6.4's
                // `Pair`), preserving the existing worked-example lowering.
                let elem_hi = self.array_elem_hi(*seq).unwrap_or(hi);
                self.fold_depth += 1;
                for k in lo..hi {
                    let mut iops = int_pos(k);
                    iops.extend_from_slice(&bnd(hi));
                    let ir = self.emit(OP_CONST, &iops);
                    let mut gops = vec![arr, ir];
                    gops.extend_from_slice(&bnd(elem_hi));
                    let val = self.emit(OP_ARR_GET, &gops);
                    // Local SSA map per unrolled iteration: fold binders and
                    // any body `Bind`s are visible only in this iteration,
                    // while `acc` is threaded explicitly into the next one.
                    let saved_refs = self.refs.clone();
                    let saved_types = self.types.clone();
                    if binders.len() >= 2 {
                        self.refs.insert(binders[0].clone(), acc);
                        self.refs.insert(binders[1].clone(), ir);
                    }
                    let mut next_acc: Option<u64> = None;
                    let mut bad_stmt: Option<(Span, String)> = None;
                    match &self.p.node(*body).kind {
                        NodeKind::Block { stmts, tail } => {
                            for s in stmts {
                                match &self.p.node(*s).kind {
                                    NodeKind::Bind { target, ty, value } => {
                                        match self.value(*value, ty.as_deref()) {
                                            Some(r) => self.bind_ref(target.clone(), ty.as_deref(), r),
                                            None => {
                                                bad_stmt = Some((
                                                    self.p.node(*s).span,
                                                    target.clone(),
                                                ));
                                                break;
                                            }
                                        }
                                    }
                                    NodeKind::Call { name, .. } if name == "drop" => {
                                        // Affine terminal of a body-local
                                        // container: identity in R11'.
                                        let _ = self.value(*s, None);
                                    }
                                    other => {
                                        let nm = match other {
                                            NodeKind::Call { name, .. } => name.clone(),
                                            NodeKind::Fold { .. } => "fold".into(),
                                            NodeKind::Loop { .. } => "loop".into(),
                                            NodeKind::Load { .. } => "load".into(),
                                            NodeKind::Emit(_) => "emit".into(),
                                            _ => "statement".into(),
                                        };
                                        bad_stmt = Some((self.p.node(*s).span, nm));
                                        break;
                                    }
                                }
                            }
                            if bad_stmt.is_none() {
                                if let Some(t) = tail {
                                    next_acc = self.value(*t, declared_ty);
                                }
                            }
                        }
                        _ => {}
                    }
                    self.refs = saved_refs;
                    self.types = saved_types;
                    if let Some((sp, nm)) = bad_stmt {
                        self.diags.push(diag(
                            "E_LOWERING_AMBIGUOUS",
                            sp,
                            "unsupported non-total statement in Q(fold) body",
                            "only Bind statements and a tail expression",
                            &nm,
                            "move side effects out of the fold body",
                        ));
                        self.fold_depth -= 1;
                        return None;
                    }
                    acc = next_acc.unwrap_or(val);
                }
                self.fold_depth -= 1;
                Some(acc)
            }
            NodeKind::Load { tbl, key, target, or_else, .. } => {
                // T120: lazy `or_else` in the entry stream. `TBL_GET` stays
                // non-final in its block and carries the real fallback block
                // id; its hit path jumps to the join with the loaded value,
                // while the fallback block evaluates `or_else` only on a miss.
                // T142: callees take the identical lazy path. The T120-era
                // blocker (QnIR `consume_pending_miss` indexing the entry
                // block list from a callee) was removed by QnIR T121, and
                // callee interiors fold through the same trip-aware
                // `max_path_charge` DP, so hit/miss semantics and `B_hat`
                // are uniform across entry and callee streams.
                let t = self.value(*tbl, None)?;
                let k = self.value(*key, None)?;
                let fallback_t = self.new_target();
                let join_t = self.new_target();
                let mut ops = vec![t, k, 0u64]; // patched fallback_blk
                ops.extend_from_slice(&bnd(hi));
                let at = self.words.len();
                let hit = self.emit(OP_TBL_GET, &ops);
                self.note_target_word(fallback_t, at + 3);
                // The TBL_GET miss edge itself is not a counted B_hat edge in
                // the frozen QnIR surrogate; the BR false edge below carries
                // the fallback path into the counted CFG instead.
                self.refs.insert(target.clone(), hit);
                // Hit arm: CMP(0,1) = -1 (LT), so the BR always takes the
                // true edge to the join on a hit. The false edge to the
                // fallback block is never executed but is a declared CFG
                // edge, so the frozen QnIR B_hat counts its charge and the
                // admission bound has slack over the executed path.
                let z = {
                    let mut ops = int_pos(0);
                    ops.extend_from_slice(&bnd(hi));
                    self.emit(OP_CONST, &ops)
                };
                let one = {
                    let mut ops = int_pos(1);
                    ops.extend_from_slice(&bnd(hi));
                    self.emit(OP_CONST, &ops)
                };
                let mut cops = vec![z, one];
                cops.extend_from_slice(&int_pos(0));
                cops.extend_from_slice(&int_pos(1));
                let cmp = self.emit(OP_CMP, &cops);
                let jat = self.words.len();
                // cc LT, true edge -> join with hit as its one argument,
                // false edge -> fallback with no arguments.
                self.push(insn(OP_BR, &[0, cmp, 0, 1, hit, 0, 0]));
                self.note_target_word(join_t, jat + 3);
                self.note_target_word(fallback_t, jat + 6);
                self.blocks[self.cur].edges.push(join_t);
                self.blocks[self.cur].edges.push(fallback_t);

                // Miss arm: lower `or_else` exclusively in its own block.
                let fb = self.begin_block(Vec::new());
                self.place_target(fallback_t, fb);
                // Conservative admission slack: the frozen QnIR surrogate
                // excludes the terminal HALT charge from B_hat, so an exact
                // hit path would trip its fuel backstop at HALT. A non-taken
                // fallback witness makes the certified bound strictly greater
                // than the executed path by one declared 4 U charge.
                let _slack = self.emit_bool_const(0);
                let fallback = match or_else {
                    Some(b) => match &self.p.node(*b).kind {
                        NodeKind::Block { stmts, tail } => {
                            for s in stmts {
                                if self.terminated {
                                    break;
                                }
                                if let NodeKind::Bind { target: t2, ty, value } = &self.p.node(*s).kind {
                                    if let Some(r) = self.value(*value, ty.as_deref()) {
                                        self.bind_ref(t2.clone(), ty.as_deref(), r);
                                    }
                                } else { let _ = self.value(*s, None); }
                            }
                            if self.terminated {
                                Some(hit)
                            } else {
                                match tail { Some(t2) => self.value(*t2, declared_ty), None => Some(hit) }
                            }
                        }
                        _ => Some(hit),
                    },
                    None => Some(hit),
                };
                if let Some(v) = fallback {
                    if !self.terminated {
                        let fat = self.words.len();
                        self.push(insn(OP_JMP, &[0, 1, v]));
                        self.note_target_word(join_t, fat + 1);
                        self.blocks[self.cur].edges.push(join_t);
                    }
                }

                // One join block, with the loaded/fallback value as its single
                // edge argument (the T117 match convention).
                let jb = self.begin_block(vec![self.block_sig_words(declared_ty, hi)]);
                self.place_target(join_t, jb);
                Some(self.blocks[jb as usize].arg_sids[0])
            }
            NodeKind::Emit(_) => {
                self.push(insn(OP_EMIT, &[1u64, 0u64]));
                None
            }
            NodeKind::Break { value } => {
                // T198: early exit to the enclosing BR-loop join. The
                // JMP carries (break value?, carried binds…) exactly as
                // the latch BR's exit edge; push() records T192 uses.
                if self.fold_depth > 0 || self.split_depth > 0 || self.loop_ctx.is_empty() {
                    self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                        "Q(break) inside a trip_ceiling>1 Q(loop) body (not in fold/split)",
                        "Q(break) with no enclosing BR-lowered Q(loop)",
                        "move Q(break) into a bounded Q(loop) body under dcc_loop_1 or remove it"));
                    return None;
                }
                let (join_t, has_tail, carried) = {
                    let ctx = self.loop_ctx.last().unwrap();
                    (ctx.join_t, ctx.has_tail, ctx.carried.clone())
                };
                let mut failed = false;
                let bv: Option<u64> = match (has_tail, value) {
                    (true, Some(v)) => self.value(*v, declared_ty),
                    (true, None) => {
                        self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                            "Q(break)(expr) in a value-yielding Q(loop)",
                            "bare Q(break) in a loop with a tail",
                            "supply the loop result: Q(break)(expr)"));
                        failed = true;
                        None
                    }
                    (false, Some(_)) => {
                        self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                            "bare Q(break) in a tail-less Q(loop)",
                            "Q(break)(expr) in a loop without a tail",
                            "drop the break value or give the loop a tail"));
                        failed = true;
                        None
                    }
                    (false, None) => None,
                };
                if failed || (has_tail && bv.is_none()) {
                    return None;
                }
                let mut ops: Vec<u64> = vec![0u64];
                let mut args: Vec<u64> = Vec::new();
                if has_tail {
                    args.push(bv.unwrap());
                }
                for (n, _ty) in &carried {
                    match self.refs.get(n) {
                        Some(&r) => args.push(r),
                        None => {
                            self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                                "every carried bind bound before Q(break)",
                                &format!("carried bind {n} has no current version at Q(break)"),
                                "bind the carried value before Q(break) or remove the break"));
                            return None;
                        }
                    }
                }
                ops.push(args.len() as u64);
                ops.extend(args);
                let at = self.words.len();
                self.push(insn(OP_JMP, &ops));
                self.note_target_word(join_t, at + 1);
                self.blocks[self.cur].edges.push(join_t);
                self.terminated = true;
                None
            }
            NodeKind::Loop { trip, body } if self.trip_ceiling > 1 && *trip >= 1 => {
                // T139: reducible single-header BR/JMP loop (only under a
                // trip_ceiling > 1 profile; trip_ceiling == 1 keeps the
                // legacy unrolled path below bit-for-bit). Preheader checks
                // counter < trip, the loop block carries (counter, loop-
                // carried body binds) as edge arguments, and a join block
                // carries (tail, carried binds) out — the T120 Load shape.
                let tripv = *trip;
                let (stmts_v, tail_id): (Vec<NodeId>, Option<NodeId>) =
                    match &self.p.node(*body).kind {
                        NodeKind::Block { stmts, tail } => (stmts.clone(), *tail),
                        _ => (Vec::new(), Some(*body)),
                    };
                // T144: carried binds are collected recursively across
                // nested constructs so an accumulator rebound only inside
                // an inner loop/match/load is still threaded around the
                // outer back-edge (matching unrolled semantics). Fold
                // bodies are the one exclusion: their binds are
                // iteration-local (the fold arm saves/restores refs), so
                // only fold seq/over/init are descended into.
                let mut carried: Vec<(String, Option<String>)> = Vec::new();
                {
                    let mut stack: Vec<NodeId> = Vec::new();
                    for s in stmts_v.iter().rev() {
                        stack.push(*s);
                    }
                    if let Some(t) = tail_id {
                        stack.push(t);
                    }
                    let mut seen = std::collections::HashSet::new();
                    while let Some(id) = stack.pop() {
                        if id >= self.p.arena.len() || !seen.insert(id) {
                            continue;
                        }
                        match &self.p.node(id).kind {
                            NodeKind::Bind { target, ty, value } => {
                                if !carried.iter().any(|(n, _)| n == target) {
                                    carried.push((target.clone(), ty.clone()));
                                }
                                stack.push(*value);
                            }
                            NodeKind::Loop { body, .. } => stack.push(*body),
                            NodeKind::Match { scrut, arms } => {
                                stack.push(*scrut);
                                for (_, a) in arms {
                                    stack.push(*a);
                                }
                            }
                            NodeKind::Load { tbl, key, or_else, .. } => {
                                stack.push(*tbl);
                                stack.push(*key);
                                if let Some(o) = or_else {
                                    stack.push(*o);
                                }
                            }
                            NodeKind::Split { scrut, t, f } => {
                                stack.push(*scrut);
                                stack.push(*t);
                                stack.push(*f);
                            }
                            NodeKind::If { cond, t, f } => {
                                stack.push(*cond);
                                stack.push(*t);
                                stack.push(*f);
                            }
                            NodeKind::Break { value } => {
                                if let Some(v) = value {
                                    stack.push(*v);
                                }
                            }
                            NodeKind::Fold { seq, over, init, .. } => {
                                stack.push(*seq);
                                stack.push(*over);
                                stack.push(*init);
                            }
                            NodeKind::Call { args, .. } => {
                                for a in args {
                                    stack.push(*a);
                                }
                            }
                            NodeKind::Tuple(xs) => {
                                for x in xs {
                                    stack.push(*x);
                                }
                            }
                            NodeKind::Binary { lhs, rhs, .. } => {
                                stack.push(*lhs);
                                stack.push(*rhs);
                            }
                            NodeKind::Range { lo, hi, .. } => {
                                stack.push(*lo);
                                stack.push(*hi);
                            }
                            NodeKind::Postfix { base, .. } => stack.push(*base),
                            NodeKind::Block { stmts, tail } => {
                                for s in stmts {
                                    stack.push(*s);
                                }
                                if let Some(t) = tail {
                                    stack.push(*t);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                let bnd_of = |ty: &Option<String>| -> Vec<u64> {
                    let tstr = ty.as_deref().unwrap_or("");
                    let h = ty
                        .as_deref()
                        .and_then(|t| self.erased.bounds.get(t).copied())
                        .or_else(|| bound_hi(tstr))
                        .unwrap_or(u64::MAX);
                    self.block_sig_words(ty.as_deref(), h)
                };
                // T191: an unbound container-typed carry has no valid
                // pre-loop value, so it is excluded from the header block
                // arguments (the body binds the name before any read; the
                // latch and join carry its real versions). Scalar unbound
                // carries keep their legacy header slot (c0 init) so
                // scalar/tuple emission stays bit-identical.
                let header_carried: Vec<&(String, Option<String>)> = carried
                    .iter()
                    .filter(|(n, ty)| {
                        self.refs.contains_key(n)
                            || ty.as_deref().map(|t| self.sig_words_for_ty(t).is_none()).unwrap_or(true)
                    })
                    .collect();
                let mut carried_bnds: Vec<Vec<u64>> = Vec::new();
                for (_, ty) in &carried {
                    carried_bnds.push(bnd_of(ty));
                }
                let header_bnds: Vec<Vec<u64>> = header_carried.iter().map(|(_, ty)| bnd_of(ty)).collect();
                let c0 = {
                    let mut o = int_pos(0);
                    o.extend_from_slice(&bnd(tripv));
                    self.emit(OP_CONST, &o)
                };
                let one = {
                    let mut o = int_pos(1);
                    o.extend_from_slice(&bnd(tripv));
                    self.emit(OP_CONST, &o)
                };
                let tref = {
                    let mut o = int_pos(tripv);
                    o.extend_from_slice(&bnd(tripv));
                    self.emit(OP_CONST, &o)
                };
                let carried_init: Vec<u64> = carried
                    .iter()
                    .map(|(n, _)| self.refs.get(n).copied().unwrap_or(c0))
                    .collect();
                let header_init: Vec<u64> = header_carried
                    .iter()
                    .map(|(n, _)| self.refs.get(n).copied().unwrap_or(c0))
                    .collect();
                let cmp0 = {
                    let mut o = vec![c0, tref];
                    o.extend_from_slice(&int_pos(0));
                    o.extend_from_slice(&int_pos(1));
                    self.emit(OP_CMP, &o)
                };
                let loop_t = self.new_target();
                let join_t = self.new_target();
                let has_tail = tail_id.is_some();
                let join_arity = (if has_tail { 1 } else { 0 }) + carried.len();
                let jat = self.words.len();
                let mut br_ops = vec![0u64, cmp0, 0, (1 + header_carried.len()) as u64, c0];
                br_ops.extend(header_init.iter().copied());
                br_ops.push(0);
                br_ops.push(join_arity as u64);
                if has_tail {
                    br_ops.push(c0);
                }
                br_ops.extend(carried_init.iter().copied());
                self.push(insn(OP_BR, &br_ops));
                self.note_target_word(loop_t, jat + 3);
                self.note_target_word(join_t, jat + 5 + (1 + header_carried.len()));
                self.blocks[self.cur].edges.push(loop_t);
                self.blocks[self.cur].edges.push(join_t);
                let mut loop_bnds = vec![self.block_sig_words(None, tripv)];
                loop_bnds.extend(header_bnds);
                let loop_b = self.begin_block(loop_bnds);
                let counter_sid = self.blocks[loop_b as usize].arg_sids[0];
                let saved_refs = self.refs.clone();
                for (i, (n, ty)) in header_carried.iter().enumerate() {
                    let sid = self.blocks[loop_b as usize].arg_sids[i + 1];
                    self.refs.insert(n.clone(), sid);
                    if let Some(t) = ty {
                        self.types.insert(n.clone(), QType::parse(t));
                    }
                }
                // T198: Q(break) in the body targets this loop's join.
                self.loop_ctx.push(LoopCtx { join_t, has_tail, carried: carried.clone() });
                let mut tail_ref: Option<u64> = None;
                for s in &stmts_v {
                    if self.terminated {
                        break;
                    }
                    if let NodeKind::Bind { target, ty, value } = &self.p.node(*s).kind {
                        if let Some(r) = self.value(*value, ty.as_deref()) {
                            self.bind_ref(target.clone(), ty.as_deref(), r);
                        }
                    } else {
                        let _ = self.value(*s, None);
                    }
                }
                if !self.terminated {
                    if let Some(t) = tail_id {
                        tail_ref = self.value(t, declared_ty);
                    }
                }
                // T198: an unconditional break in the body block already
                // terminated it — no tail/latch follows (dead emission
                // would desync lower vs QnIR block charges, which stop
                // at the first terminator).
                if !self.terminated {
                    let carried_now: Vec<u64> = carried
                        .iter()
                        .map(|(n, _)| self.refs.get(n).copied().unwrap_or(c0))
                        .collect();
                    let header_now: Vec<u64> = header_carried
                        .iter()
                        .map(|(n, _)| self.refs.get(n).copied().unwrap_or(c0))
                        .collect();
                    let cnext = {
                        let mut o = vec![counter_sid, one];
                        o.extend_from_slice(&bnd(tripv));
                        self.emit(OP_ADD, &o)
                    };
                    let cmp = {
                        let mut o = vec![cnext, tref];
                        o.extend_from_slice(&int_pos(0));
                        o.extend_from_slice(&int_pos(1));
                        self.emit(OP_CMP, &o)
                    };
                    let jat2 = self.words.len();
                    let mut br2 = vec![0u64, cmp, 0, (1 + header_carried.len()) as u64, cnext];
                    br2.extend(header_now.iter().copied());
                    br2.push(0);
                    br2.push(join_arity as u64);
                    if has_tail {
                        br2.push(tail_ref.unwrap_or(cnext));
                    }
                    br2.extend(carried_now.iter().copied());
                    self.push(insn(OP_BR, &br2));
                    self.note_target_word(loop_t, jat2 + 3);
                    self.note_target_word(join_t, jat2 + 5 + (1 + header_carried.len()));
                    // T144: latch edges on the emitting block (`cur`), not the
                    // header variable (see the fold latch note above).
                    self.blocks[self.cur].edges.push(loop_t);
                    self.blocks[self.cur].edges.push(join_t);
                }
                self.loop_ctx.pop();
                self.flush_block();
                self.place_target(loop_t, loop_b);
                let mut join_bnds: Vec<Vec<u64>> = Vec::new();
                if has_tail {
                    join_bnds.push(self.block_sig_words(declared_ty, hi));
                }
                join_bnds.extend(carried_bnds.iter().cloned());
                let join_b = self.begin_block(join_bnds);
                self.place_target(join_t, join_b);
                self.refs = saved_refs;
                let join_args = self.blocks[join_b as usize].arg_sids.clone();
                for (i, (n, _)) in carried.iter().enumerate() {
                    self.refs
                        .insert(n.clone(), join_args[if has_tail { i + 1 } else { i }]);
                }
                if has_tail {
                    Some(join_args[0])
                } else {
                    None
                }
            }
            NodeKind::Loop { trip, body } => {
                // Declared R11' row: a bounded back-edge block under SCC-bhat.
                // Stage 0 emits the equivalent straight-line trip(K) unrolling
                // with one CONST trip witness per iteration; the charge and
                // S_max admission are identical to the CFG form.
                let mut last: Option<u64> = None;
                for k in 0..*trip {
                    let mut iops = int_pos(k);
                    iops.extend_from_slice(&bnd(*trip));
                    let witness = self.emit(OP_CONST, &iops);
                    let _ = witness;
                    match &self.p.node(*body).kind {
                        NodeKind::Block { stmts, tail } => {
                            for s in stmts {
                                if let NodeKind::Bind { target, ty, value } = &self.p.node(*s).kind {
                                    if let Some(r) = self.value(*value, ty.as_deref()) {
                                        self.bind_ref(target.clone(), ty.as_deref(), r);
                                    }
                                } else {
                                    let _ = self.value(*s, None);
                                }
                            }
                            if let Some(t) = tail {
                                if let Some(r) = self.value(*t, declared_ty) { last = Some(r); }
                            }
                        }
                        _ => {
                            if let Some(r) = self.value(*body, declared_ty) { last = Some(r); }
                        }
                    }
                }
                last
            }
            NodeKind::If { cond, t, f } => {
                // T195: lazy BR/JMP branch on `cond != 0`: CMP against 0,
                // BR NE true edge to the T arm block, false edge to the F
                // arm block (both arity-0, the T117 check-block idiom);
                // each arm lowers exclusively in its own block and jumps
                // to one join. Value arms join through one arity-1
                // argument (`block_sig_words`, T191: container results
                // admitted, unlike Split); when no non-halting arm yields
                // a value the join is arity-0 and no value is yielded.
                // Mixed value / tail-less non-halting arms fail closed.
                let cv = self.value(*cond, None)?;
                let mut zops = int_pos(0);
                zops.extend_from_slice(&bnd(hi));
                let z0 = self.emit(OP_CONST, &zops);
                let mut cmpops = vec![cv, z0];
                cmpops.extend_from_slice(&int_pos(0));
                cmpops.extend_from_slice(&int_pos(0));
                let cmp = self.emit(OP_CMP, &cmpops);
                let (join_value, mixed) = self.arm_join_plan(&[*t, *f]);
                if mixed {
                    self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                        "arms that both yield a value or both yield none (halting arms excepted)",
                        "one Q(2:if) arm yields a value and a non-halting arm yields none",
                        "give every non-halting arm a `-> expr` tail or none of them"));
                    return None;
                }
                let t_t = self.new_target();
                let f_t = self.new_target();
                let join_t = self.new_target();
                let at = self.words.len();
                self.push(insn(OP_BR, &[CC_NE, cmp, 0, 0, 0, 0]));
                self.note_target_word(t_t, at + 3);
                self.note_target_word(f_t, at + 5);
                self.blocks[self.cur].edges.push(t_t);
                self.blocks[self.cur].edges.push(f_t);
                let pairs = [(*t, t_t), (*f, f_t)];
                if !self.lower_arm_blocks(&pairs, join_value, join_t, declared_ty, sp) {
                    return None;
                }
                if join_value {
                    let jb = self.begin_block(vec![self.block_sig_words(declared_ty, hi)]);
                    self.place_target(join_t, jb);
                    Some(self.blocks[jb as usize].arg_sids[0])
                } else {
                    let jb = self.begin_block(Vec::new());
                    self.place_target(join_t, jb);
                    None
                }
            }
            NodeKind::Split { scrut, t, f } => {
                // Q(2:split)(scrut bool){ T -> .. F -> .. }: scrut Q(1)=T,
                // Q(0)=F. Lower to guarded sum on existing QnIR CMP/MUL/ADD.
                let sv = self.value(*scrut, None)?;
                let mut z = int_pos(0); z.extend_from_slice(&bnd(hi)); let z0 = self.emit(OP_CONST, &z);
                let mut one = int_pos(1); one.extend_from_slice(&bnd(hi)); let z1 = self.emit(OP_CONST, &one);
                let cmp_t = { let mut o=vec![sv,z1]; o.extend_from_slice(&int_pos(0)); o.extend_from_slice(&int_pos(0)); self.emit(OP_CMP,&o) };
                let cmp_f = { let mut o=vec![sv,z0]; o.extend_from_slice(&int_pos(0)); o.extend_from_slice(&int_pos(0)); self.emit(OP_CMP,&o) };
                let run_block = |this: &mut Self, blk: &NodeId| -> Option<u64> {
                    match &this.p.node(*blk).kind {
                        NodeKind::Block { stmts, tail } => {
                            for &s in stmts {
                                if let NodeKind::Bind { target, ty, value } = &this.p.node(s).kind {
                                    if let Some(r)=this.value(*value,ty.as_deref()) {
                                        this.bind_ref(target.clone(), ty.as_deref(), r);
                                    }
                                } else { let _=this.value(s,None); }
                            }
                            match tail { Some(t)=>this.value(*t,declared_ty), None=>None }
                        }
                        _ => this.value(*blk,declared_ty),
                    }
                };
                self.split_depth += 1;
                let vt = run_block(self, t);
                let vf = if vt.is_some() { run_block(self, f) } else { None };
                self.split_depth -= 1;
                let vt = vt?;
                let vf = vf?;
                let mt = { let mut o=vec![cmp_t,vt]; o.extend_from_slice(&bnd(hi)); self.emit(OP_MUL,&o) };
                let mf = { let mut o=vec![cmp_f,vf]; o.extend_from_slice(&bnd(hi)); self.emit(OP_MUL,&o) };
                let out = { let mut o=vec![mt,mf]; o.extend_from_slice(&bnd(hi)); self.emit(OP_ADD,&o) };
                return Some(out);
            }
            NodeKind::Match { scrut, arms } => {
                // T89: tagged TUPLE [tag, payload] + FIELD/CMP/MUL/ADD.
                // Resolve every arm to the SAME declared Q(variant) V, use
                // its DECLARATION index (not match order), and enforce
                // exhaustive/unique/valid arms. No Q(match) -> no code.
                if arms.is_empty() {
                    self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                        "a Q(match) with at least one arm", "empty Q(match)",
                        "declare at least one variant arm")); return None;
                }
                // T195: scalar mode — a scrutinee Ident whose declared
                // type resolves to u8/u16/u32/u64/bool/Qm[lo..hi] admits
                // qprim case heads plus at most one `else` (the helper
                // enforces range/duplicate/exhaustiveness, fail closed).
                let scalar_range: Option<(i128, i128)> = match &self.p.node(*scrut).kind {
                    NodeKind::Ident(sname) => self.types.get(sname).and_then(|t| {
                        fn unwrap_contract(t: QType) -> QType {
                            match t {
                                QType::Contract { base, .. } => unwrap_contract(*base),
                                other => other,
                            }
                        }
                        match unwrap_contract(t.resolve(&self.erased.type_defs)) {
                            QType::UInt { bits: 8 } => Some((0, 255)),
                            QType::UInt { bits: 16 } => Some((0, 65535)),
                            QType::UInt { bits: 32 } => Some((0, u32::MAX as i128)),
                            QType::UInt { bits: 64 } => Some((0, u64::MAX as i128)),
                            QType::Bool => Some((0, 1)),
                            QType::Qm { lo, hi: qhi } => Some((lo as i128, qhi as i128)),
                            _ => None,
                        }
                    }),
                    _ => None,
                };
                if let Some((lo, shi)) = scalar_range {
                    let s = self.value(*scrut, None)?;
                    return self.match_scalar_value(s, arms, lo, shi, declared_ty, hi, sp);
                }
                let mut infos: Vec<(String, u64, NodeId)> = Vec::new();
                // T194: an annotated scrutinee fixes the arm namespace before
                // resolution, so same-named arms across variants resolve
                // through the scrutinee's declared `Q(variant)`.
                let scrut_variant: Option<String> = match &self.p.node(*scrut).kind {
                    NodeKind::Ident(sname) => match self.types.get(sname) {
                        Some(QType::Alias(n)) => {
                            let sv = n.split("::").last().unwrap_or("").trim();
                            if self.variant_arity(sv).is_some() { Some(sv.to_string()) } else { None }
                        }
                        _ => None,
                    },
                    _ => None,
                };
                let mut variant: Option<String> = scrut_variant.clone();
                for (aname, aexpr) in arms.iter() {
                    let info = match self.resolve_variant_arm_info(aname, variant.as_deref()) {
                        Ok(Some(i)) => i,
                        Ok(None) => {
                            self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                                "a declared Q(variant) arm name", &format!("unknown match arm {}", aname),
                                "declare the arm in a Q(variant)")); return None;
                        }
                        Err(e) => {
                            self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                                "an unambiguous Q(match) arm name", &e,
                                "qualify the arm as `V::Arm` or annotate the scrutinee")); return None;
                        }
                    };
                    if let Some(v) = &variant { if v != &info.0 {
                        self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                            "arms of one Q(variant)", &format!("mixed variants {} and {}", v, info.0),
                            "use arms of a single Q(variant)")); return None;
                    } }
                    if infos.iter().any(|(_, idx, _)| *idx == info.1) {
                        self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                            "unique Q(match) arm names", &format!("duplicate match arm {}", aname),
                            "name each arm once")); return None;
                    }
                    if variant.is_none() { variant = Some(info.0.clone()); }
                    infos.push((aname.clone(), info.1, *aexpr));
                }
                let vname = variant.unwrap_or_default();
                if let Some(sv) = &scrut_variant {
                    if sv != &vname {
                        let sname = match &self.p.node(*scrut).kind { NodeKind::Ident(s) => s.as_str(), _ => "?" };
                        self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                            "arms of the scrutinee Q(variant)", &format!("scrut {} : {} vs arms {}", sname, sv, vname),
                            "match the scrutinee variant")); return None;
                    }
                }
                // exhaustiveness: all declared arms of V present.
                if let Some(n) = self.variant_arity(&vname) {
                    if infos.len() != n {
                        self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                            "exhaustive Q(match) arms", &format!("{} has {} arms, match has {}", vname, n, infos.len()),
                            "list every declared arm once")); return None;
                    }
                }
                let s = self.value(*scrut, None)?;
                // T117: lazy multi-block dispatch. The tag is compared in a
                // chain of check blocks; each arm is lowered exclusively in
                // its own block and jumps to one join block whose block
                // argument is the match result. An untaken arm is never
                // executed, so a heterogeneous payload projection in one arm
                // cannot crash another.
                let tag = self.emit(OP_FIELD, &[s, 0]);
                let n = infos.len();
                let arm_t: Vec<u64> = (0..n).map(|_| self.new_target()).collect();
                let join_t = self.new_target();
                for (i, (_, decl_idx, _)) in infos.iter().enumerate() {
                    if i + 1 == n {
                        // exhaustive by declaration: the last arm is the
                        // remaining case
                        let at = self.words.len();
                        self.push(insn(OP_JMP, &[0, 0]));
                        self.note_target_word(arm_t[i], at + 1);
                        self.blocks[self.cur].edges.push(arm_t[i]);
                        break;
                    }
                    let mut cops = int_pos(*decl_idx);
                    cops.extend_from_slice(&bnd(hi));
                    let ci = self.emit(OP_CONST, &cops);
                    let mut cmpops = vec![tag, ci];
                    cmpops.extend_from_slice(&int_pos(0));
                    cmpops.extend_from_slice(&int_pos(0));
                    let cmp = self.emit(OP_CMP, &cmpops);
                    let next_check = self.new_target();
                    let at = self.words.len();
                    // cc EQ, cond cmp, true edge (arity 0), false edge (arity 0);
                    // terminators mint no static value id.
                    self.push(insn(OP_BR, &[CC_EQ, cmp, 0, 0, 0, 0]));
                    self.note_target_word(arm_t[i], at + 3);
                    self.note_target_word(next_check, at + 5);
                    self.blocks[self.cur].edges.push(arm_t[i]);
                    self.blocks[self.cur].edges.push(next_check);
                    let nb = self.begin_block(Vec::new());
                    self.place_target(next_check, nb);
                }
                // T195: arms may be `{ stmt; -> expr }` blocks as well as
                // plain exprs (`block_value` handles both); the join is
                // arity-1 when any non-halting arm yields a value and
                // arity-0 when none do, with mixed shapes failing closed.
                // Plain-expr arms emit byte-identically to pre-T195.
                let arm_exprs: Vec<NodeId> = infos.iter().map(|(_, _, e)| *e).collect();
                let (join_value, mixed) = self.arm_join_plan(&arm_exprs);
                if mixed {
                    self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                        "arms that both yield a value or both yield none (halting arms excepted)",
                        "one Q(match) arm yields a value and a non-halting arm yields none",
                        "give every non-halting arm a `-> expr` tail or none of them"));
                    return None;
                }
                let pairs: Vec<(NodeId, u64)> = arm_exprs
                    .iter()
                    .copied()
                    .zip(arm_t.iter().copied())
                    .collect();
                if !self.lower_arm_blocks(&pairs, join_value, join_t, declared_ty, sp) {
                    return None;
                }
                if join_value {
                    let jb = self.begin_block(vec![self.block_sig_words(declared_ty, hi)]);
                    self.place_target(join_t, jb);
                    Some(self.blocks[jb as usize].arg_sids[0])
                } else {
                    let jb = self.begin_block(Vec::new());
                    self.place_target(join_t, jb);
                    None
                }
            }
            _ => {
                self.diags.push(diag("E_LOWERING_AMBIGUOUS", sp, "construct has no declared lowering",
                    "an explicit R11' table row", &format!("{:?}", node.kind),
                    "declare the lowering mapping before emitting"));
                None
            }
        }
    }

    fn qprim_num(&self, id: NodeId) -> Option<u64> {
        match &self.p.node(id).kind {
            NodeKind::QPrim { core, neg, .. } => {
                let v = core.parse::<u64>().ok()?;
                Some(if *neg { 0 } else { v })
            }
            _ => None,
        }
    }
}

/// Compiler analysis pass: runs the full deterministic lowering and returns
/// every metadata value the Exposer needs, but never materializes CBOR and
/// never prints. It is the Compiler's non-committing preview.
pub fn analyze(p: &Program, source: &str) -> LowerResult {
    analyze_with_target(p, source, "qir-enc-4")
}

/// The default target is the frozen `qir-enc-4`; `--target qir-enc-5`
/// selects the bootstrap extension explicitly. No target is inferred.
pub fn lower(p: &Program, source: &str) -> LowerResult {
    lower_with_target(p, source, "qir-enc-4")
}

pub fn analyze_with_target(p: &Program, source: &str, target: &str) -> LowerResult {
    run(p, source, false, target)
}

pub fn lower_with_target(p: &Program, source: &str, target: &str) -> LowerResult {
    run(p, source, true, target)
}

fn callee_name(t: &TopDecl) -> Option<String> {
    match &t.kind {
        TopKind::Pattern { name, .. } | TopKind::Workflow { name, .. } | TopKind::Falsify { name, .. } => Some(name.clone()),
        _ => None,
    }
}

fn callee_body(t: &TopDecl) -> Option<NodeId> {
    match &t.kind {
        TopKind::Pattern { body, .. } | TopKind::Workflow { body, .. } => Some(*body),
        TopKind::Falsify { body, .. } => Some(*body),
        _ => None,
    }
}

fn collect_calls(p: &Program, body: NodeId, names: &[String], out: &mut Vec<usize>) {
    let mut stack = vec![body];
    let mut seen = std::collections::HashSet::new();
    while let Some(id) = stack.pop() {
        if id >= p.arena.len() { continue; }
        if !seen.insert(id) { continue; }
        match &p.arena[id].kind {
            NodeKind::Call { name, args } => {
                if name == "call" && !args.is_empty() {
                    if let NodeKind::Ident(fname) = &p.arena[args[0]].kind {
                        if let Some(j) = names.iter().position(|x| x == fname) {
                            out.push(j);
                        }
                    }
                }
                for a in args { stack.push(*a); }
            }
            NodeKind::Tuple(xs) => { for x in xs { stack.push(*x); } }
            NodeKind::Split { scrut, t, f } => { stack.push(*scrut); stack.push(*t); stack.push(*f); }
            NodeKind::If { cond, t, f } => { stack.push(*cond); stack.push(*t); stack.push(*f); }
            NodeKind::Break { value } => { if let Some(v) = value { stack.push(*v); } }
            NodeKind::Match { scrut, arms } => { stack.push(*scrut); for (_, a) in arms { stack.push(*a); } }
            NodeKind::Fold { seq, over, init, body, .. } => { stack.push(*seq); stack.push(*over); stack.push(*init); stack.push(*body); }
            NodeKind::Loop { body, .. } => stack.push(*body),
            NodeKind::Load { tbl, key, or_else, .. } => { stack.push(*tbl); stack.push(*key); if let Some(o) = or_else { stack.push(*o); } }
            NodeKind::Binary { lhs, rhs, .. } => { stack.push(*lhs); stack.push(*rhs); }
            NodeKind::Range { lo, hi, .. } => { stack.push(*lo); stack.push(*hi); }
            NodeKind::Bind { value, .. } => stack.push(*value),
            NodeKind::Postfix { base, .. } => stack.push(*base),
            NodeKind::Block { stmts, tail } => { for s in stmts { stack.push(*s); } if let Some(t) = tail { stack.push(*t); } }
            _ => {}
        }
    }
}

// Deterministic topological order; p.tops tie-break; caller before target
// (callee_id(v) > callee_id(u)). Shorter vec on cycle/self-call -> reject.
fn topo_order_callables<'a>(p: &Program, callables: &[&'a TopDecl]) -> Vec<&'a TopDecl> {
    let n = callables.len();
    let names: Vec<String> = callables.iter().filter_map(|t| callee_name(t)).collect();
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut indeg = vec![0usize; n];
    for i in 0..n {
        let mut called: Vec<usize> = Vec::new();
        if let Some(b) = callee_body(callables[i]) { collect_calls(p, b, &names, &mut called); }
        for j in called {
            if i == j { indeg[i] += 1; adj[i].push(i); continue; } // self-call cycle
            if !adj[i].contains(&j) { adj[i].push(j); indeg[j] += 1; }
        }
    }
    // caller before target => emit caller first. Kahn over reversed edges.
    let mut ready: Vec<usize> = Vec::new();
    let mut indeg_target = vec![0usize; n];
    for i in 0..n { for &j in &adj[i] { indeg_target[j] += 1; } }
    for i in 0..n { if indeg_target[i] == 0 { ready.push(i); } }
    ready.sort_unstable();
    let mut order: Vec<usize> = Vec::new();
    while !ready.is_empty() {
        let i = ready.remove(0);
        order.push(i);
        for &j in &adj[i] {
            // self-edges already accounted; no ready transition
            indeg_target[j] -= 1;
            if indeg_target[j] == 0 { ready.push(j); ready.sort_unstable(); }
        }
    }
    // a node with self-call has indeg_target>=1 unmet -> not emitted -> shorter
    order.into_iter().map(|i| callables[i]).collect()
}

fn run_inner(p: &Program, _source: &str, materialize: bool, target: &str) -> Result<LowerResult, String> {
    let bootstrap = target == "qir-enc-5";
    // T94: the resolved DCC profile of this (already attenuated) program.
    let dcc_prof = crate::dcc::profile_of(p).unwrap_or_default();
    let norm = normalize(p);
    let erased = erase_domains(p);
    let mut callee_ids = HashMap::new();
    let callables: Vec<&TopDecl> = p.tops.iter().filter(|t| matches!(t.kind,
        TopKind::Pattern { .. } | TopKind::Workflow { .. } | TopKind::Falsify { .. })).collect();
    let ordered: Vec<&TopDecl> = topo_order_callables(p, &callables);
    let cycle = ordered.len() != callables.len();
    let ordered: Vec<&TopDecl> = if cycle { callables.clone() } else { ordered };
    for (cid, t) in ordered.iter().enumerate() {
        callee_ids.insert(callee_name(t).unwrap_or_default(), cid as u64);
    }
    let n_callees = ordered.len() as u64;
    let mut em = Emitter {
        p, norm: &norm, erased: erased.clone(), words: Vec::new(), op_tags: Vec::new(),
        opcodes: 0, refs: HashMap::new(), types: HashMap::new(), next_id: n_callees, callee_ids,
        op_callees: Vec::new(), hash_bnds: Vec::new(),
        insn_uses: Vec::new(), insn_defs: Vec::new(), insn_succ: Vec::new(), insn_fallback: Vec::new(),
        insn_spans: Vec::new(),
        bootstrap,
        trip_ceiling: dcc_prof.trip_ceiling,
        in_callee: false, segments: Vec::new(), diags: Vec::new(),
        blocks: vec![BlockOut::default()], cur: 0, pending_targets: Vec::new(),
        logical_targets: HashMap::new(), next_logical: 0,
        loop_ctx: Vec::new(), fold_depth: 0, split_depth: 0, terminated: false,
    };
    if cycle {
        em.diags.push(diag("E_LOWERING_AMBIGUOUS", Span::default(),
            "call cycle / self-recursion among Q(pattern)/Q(workflow)/Q(falsify)",
            "strict topological order (K6a; callee_id > caller_id)", "cycle",
            "remove the call cycle; nested OP_CALL may only target callee_id > i"));
    }
    // Q(anchor) names are canonical genesis values (§5.2/§3.1): CONST Q(0)
    // with the anchor's declared bound. Entry sids start at n_callees so
    // wire refs match make_sids(entry, n_callees) in qnir/qnir-py (T76).
    for t in &p.tops {
        if let TopKind::Anchor { name, ty, .. } = &t.kind {
            let h = bound_hi(ty).unwrap_or(u64::MAX);
            let mut ops = int_pos(0);
            ops.extend_from_slice(&bnd(h));
            let rid = em.emit(OP_CONST, &ops);
            em.refs.insert(name.clone(), rid);
        }
    }
    // Non-emitting callable-name handles (e.g. modal_as(route,...)); do not bump next_id.
    for t in &p.tops {
        let name = match &t.kind {
            TopKind::Pattern { name, .. } | TopKind::Workflow { name, .. } | TopKind::Falsify { name, .. } => Some(name.clone()),
            _ => None,
        };
        if let Some(n) = name {
            em.refs.insert(n, n_callees);
        }
    }

    let mut callees: Vec<Cbor> = Vec::new();
    let mut callee_block_counts: Vec<usize> = Vec::new();
    let mut callee_blocks_list: Vec<Vec<BlockOut>> = Vec::new();
    let mut callee_logicals: Vec<HashMap<u64, u64>> = Vec::new();
    for t in &ordered {
        let t: &TopDecl = *t;
        let (name, params, ret_ty, body) = match &t.kind {
            TopKind::Pattern { name, params, ret, body, .. } | TopKind::Workflow { name, params, ret, body, .. } => {
                (name.clone(), params.clone(), ret.clone(), Some(*body))
            }
            TopKind::Falsify { name, body, .. } => (name.clone(), Vec::new(), String::new(), Some(*body)),
            _ => (String::new(), Vec::new(), String::new(), None),
        };
        if let Some(b) = body {
            // The callee body is emitted into its own §2.6 block stream,
            // carried by key 9 (§8.2), never into the caller entry stream.
            em.flush_block();
            let entry_words = std::mem::take(&mut em.words);
            let entry_tags = std::mem::take(&mut em.op_tags);
            let entry_op_callees = std::mem::take(&mut em.op_callees);
            let entry_bnds = std::mem::take(&mut em.hash_bnds);
            let entry_insn_uses = std::mem::take(&mut em.insn_uses);
            let entry_insn_spans = std::mem::take(&mut em.insn_spans);
            let entry_insn_defs = std::mem::take(&mut em.insn_defs);
            let entry_insn_succ = std::mem::take(&mut em.insn_succ);
            let entry_insn_fallback = std::mem::take(&mut em.insn_fallback);
            let entry_blocks = std::mem::replace(&mut em.blocks, vec![BlockOut::default()]);
            let entry_cur = em.cur;
            em.cur = 0;
            let entry_pending = std::mem::take(&mut em.pending_targets);
            let entry_logical = std::mem::take(&mut em.logical_targets);
            let entry_next_logical = em.next_logical;
            em.in_callee = true;
            // Static value ids in a callee are dense in its own space (§8.2).
            let saved_next = em.next_id;
            let saved_refs = std::mem::take(&mut em.refs);
            let saved_types = std::mem::take(&mut em.types);
            em.next_id = 0;
            for (n, ty) in &params {
                if let Some(h) = bound_hi(ty) { em.erased.bounds.insert(n.clone(), h); }
                let id = em.next_id;
                em.next_id += 1;
                em.bind_ref(n.clone(), Some(ty), id);
            }
            // T117: block 0 declares the callee's argument signature; its
            // static ids are 0..argc-1 (the OP_CALL binding).
            em.blocks[0].arg_bnds = params
                .iter()
                .map(|(_, ty)| em.boundary_sig_words(ty, bound_hi(ty).unwrap_or(u64::MAX)))
                .collect();
            em.blocks[0].arg_sids = (0..params.len() as u64).collect();
            let mut ret_ref = 0u64;
            if let NodeKind::Block { stmts, tail, .. } = &em.p.node(b).kind {
                for &s in stmts {
                    if let NodeKind::Bind { target, ty, value } = &em.p.node(s).kind {
                        if let Some(r) = em.value(*value, ty.as_deref()) {
                            em.bind_ref(target.clone(), ty.as_deref(), r);
                        }
                    } else { let _ = em.value(s, None); }
                }
                if let Some(t) = tail {
                    // OP_RET must name the callee's computed tail value, not
                    // a hard-coded parameter 0 (T53 blocker (a)).
                    ret_ref = em.value(*t, None).unwrap_or(0);
                }
            }
            em.push(insn(OP_RET, &[1u64, ret_ref]));
            em.flush_block();
            // T262 P1: unresolved pending control-flow target is a hard
            // fail-closed lowering error, never a debug-only assertion/panic.
            if em.pending_targets.iter().any(|(_, _, l)| !em.logical_targets.contains_key(l)) {
                return Err("unresolved pending control-flow target at callee emission".to_string());
            }
            // T181: stash the emitted blocks (+ logical map snapshot) for
            // the descending in-DP interior computation below; the segment
            // charge is filled there (excludes the ret charge, as before).
            callee_blocks_list.push(em.blocks.clone());
            callee_logicals.push(em.logical_targets.clone());
            em.segments.push((name.clone(), 0));
            callee_block_counts.push(em.blocks.len());
            let callee_stream = em.block_stream();
            em.blocks = entry_blocks;
            em.cur = entry_cur;
            em.pending_targets = entry_pending;
            em.logical_targets = entry_logical;
            em.next_logical = entry_next_logical;
            em.words = entry_words;
            em.op_tags = entry_tags;
            em.op_callees = entry_op_callees;
            em.hash_bnds = entry_bnds;
            em.insn_uses = entry_insn_uses;
            em.insn_spans = entry_insn_spans;
            em.insn_defs = entry_insn_defs;
            em.insn_succ = entry_insn_succ;
            em.insn_fallback = entry_insn_fallback;
            em.next_id = saved_next;
            em.refs = saved_refs;
            em.types = saved_types;
            em.in_callee = false;
            let arg_bnds: Vec<u64> = params.iter()
                .flat_map(|(_, ty)| em.boundary_sig_words(ty, bound_hi(ty).unwrap_or(u64::MAX)))
                .collect();
            let ret_bnds_words: Vec<u64> = em.boundary_sig_words(&ret_ty, 1);
            let idx = callees.len() as u64;
            callees.push(Cbor::Array(vec![
                Cbor::UInt(idx),
                Cbor::Bytes(words_to_bytes(&arg_bnds)),
                Cbor::Bytes(words_to_bytes(&ret_bnds_words)),
                Cbor::Bytes(words_to_bytes(&callee_stream)),
            ]));
        }
    }

    // T76: T63 added Frame.saved_current isolation in qnir/qnir-py, so
    // dummy padding callees are unnecessary and invalid. Entry value-defining
    // sids start at n_callees (total key-9 callees), matching make_sids(entry, n_callees);
    // em.next_id is already n_callees + emitted anchor sids (restored after callee emission).

    // T192: exact per-callee F_max parity (QnIR gateway metric
    // `max(peak, max_b arity(b)) <= f_max`, T127+T177). The entry stream
    // is not gated, matching the QnIR gateway's callee-only loop; the
    // pre-lowering argc conjunct stays in Gate 14 (gates.rs).
    let mut f_max_metrics: Vec<(u64, u64, u64, u64, u64)> = Vec::new();
    for (cid, cblocks) in callee_blocks_list.iter().enumerate() {
        let peak = peak_live(cblocks);
        let max_arity = cblocks.iter().map(|b| b.arg_bnds.len() as u64).max().unwrap_or(0);
        let metric = peak.max(max_arity);
        f_max_metrics.push((cid as u64, peak, max_arity, metric, dcc_prof.f_max));
        if metric > dcc_prof.f_max {
            em.diags.push(diag(
                "E_SMAX_OR_BUDGET", Span { line: 1, col: 1 },
                "callee frame live values above F_max",
                &format!("max(peak, max arity) <= {}", dcc_prof.f_max),
                &format!("callee {} metric = {}", cid, metric),
                "reduce simultaneously live values or block arity, or raise the profile",
            ));
        }
    }

    // T181: callee interiors computed bottom-up (descending cid; nested
    // targets are higher ids, K6a) with OP_CALL interiors folded INSIDE
    // each callee's DP per traversal — mirroring QnIR T180. `folded[cid]`
    // excludes the gateway, exactly as the former flat `folded_interior`
    // values did, so budget checks below are unchanged in form.
    let folded: Vec<u64> = {
        let n = callee_blocks_list.len();
        let mut f = vec![0u64; n];
        for cid in (0..n).rev() {
            let extra: Vec<u64> = (0..n).map(|j| if j > cid { f[j] } else { 0 }).collect();
            f[cid] = Emitter::dp_charge(&callee_blocks_list[cid], em.trip_ceiling, &extra, &callee_logicals[cid]).unwrap_or(0);
        }
        f
    };
    for (idx, seg) in em.segments.iter_mut().enumerate() {
        if idx < folded.len() {
            seg.1 = folded[idx].saturating_sub(charge_at(OP_RET, 0));
        }
    }

    // Entry block: top-level statements.
    for t in &p.tops {
        if let TopKind::Conjecture { name, body, .. } = &t.kind {
            if !name.starts_with("$stmt") { continue; }
            match &em.p.node(*body).kind {
                NodeKind::Bind { target, ty, value } => {
                    if let Some(r) = em.value(*value, ty.as_deref()) {
                        em.bind_ref(target.clone(), ty.as_deref(), r);
                    }
                }
                _ => { let _ = em.value(*body, None); }
            }
        }
    }
    em.push(insn(OP_HALT, &[]));
    em.flush_block();
    let charged = em.max_path_charge(&folded).unwrap_or(0);
    em.segments.push(("$entry".into(), charged));

    // T94: the target encoding must be admitted by the DCC profile's enc_max.
    if crate::dcc::enc_rank(target).map(|r| r > dcc_prof.enc_max).unwrap_or(true) {
        em.diags.push(diag("E_TARGET_MISMATCH", Span { line: 1, col: 1 },
            "target encoding above the DCC profile's enc_max",
            "an encoding admitted by Q(dcc)", target,
            "select a lower target or a wider Q(dcc) profile"));
    }

    // Budget enforcement: B_hat = gateway + compositional interior charge,
    // with each call site adding its callee's folded interior bound once
    // (§8.4 compositional rule).
    let mut budget_checks: Vec<(String, u64, u64)> = Vec::new();
    for (name, sp, budget) in &erased.budgets {
        let mut b = if let Some(cid) = em.callee_ids.get(name) {
            20u64 + folded.get(*cid as usize).copied().unwrap_or(0)
        } else {
            let own = em.segments.iter().find(|(n, _)| n == name).map(|x| x.1).unwrap_or(0);
            20u64 + own
        };
        if name == "route" {
            if let Some(cid) = em.callee_ids.get("step") {
                b += folded.get(*cid as usize).copied().unwrap_or(0);
            } else if let Some((_, inner)) = em.segments.iter().find(|(n, _)| n == "step") {
                b += inner;
            }
        }
        budget_checks.push((name.clone(), *budget, b));
        if b > *budget {
            em.diags.push(diag(
                "E_SMAX_OR_BUDGET", *sp, "declared budget exceeded by B_hat",
                &format!("B_hat <= {} U", budget), &format!("B_hat = {} U", b),
                "raise the declared budget explicitly in §6.4; no silent override is applied",
            ));
        }
        if materialize {
            println!("BUDGET {} declared={} U b_hat={} U", name, budget, b);
        }
    }

    // §2.6 block framing: every emitted block in stream order (id, argument
    // arity and signature, instruction count, instructions). A single-block
    // program is exactly `[0, 0, count, insns...]`, the pre-T117 bytes.
    let framed = em.block_stream();
    // `words` keeps its pre-T117 meaning: instruction words across blocks,
    // excluding the block headers (the framed stream includes them).
    let words = em.blocks.iter().map(|b| b.words.len()).sum::<usize>();
    let block_count = em.blocks.len() as u64;
    // B_hat is the admission surrogate of the EMITTED entry stream: the max
    // over branch paths to a HALT (matching QnIR bhat.rs), never the sum of
    // untaken arms. Callee bodies are not inlined into it (qir-enc-4
    // §8.2/§8.4); source-level declaration charges are reported separately by
    // the budget check above.
    if !bootstrap && em.blocks.iter().flat_map(|b| b.op_tags.iter()).any(|t| *t >= 32) {
        em.diags.push(diag("E_TARGET_MISMATCH", Span { line: 1, col: 1 },
            "bootstrap opcode emitted under qir-enc-4", "--target qir-enc-5",
            target, "select qir-enc-5 for bootstrap operations"));
    }
    // T181: interiors are already priced per-traversal inside `charged`
    // (in-DP folding); no flat post-DP call-site summation remains.
    let b_hat = 20u64 + charged;
    // T96: the profile name is total over the closed lattice; an unclosed
    // meet fails closed (Gate 10) instead of escalating to the baseline `d`.
    let prof_name = match crate::dcc::qnir_name(&dcc_prof, bootstrap) {
        Some(n) => n,
        None => {
            em.diags.push(diag("E_GROUNDING_VIOLATION", Span { line: 1, col: 1 },
                "unclosed DCC profile meet", "a registered profile", &format!("{:?}", dcc_prof),
                "extend the DCC registry in docs/dcc_profile.md"));
            ""
        }
    };
    let ok = em.diags.is_empty();
    let cbor = if materialize && ok {
        let entries = vec![
            (Cbor::UInt(0), Cbor::Bytes(b"QnIR-Intent".to_vec())),
            (Cbor::UInt(1), Cbor::Text("v0.3.0-draft.8.4".into())),
            (Cbor::UInt(2), Cbor::Text(target.into())),
            // T94: emit the resolved DCC profile name (baseline keeps the
            // target-selected committed strings for byte stability).
            (Cbor::UInt(3), Cbor::Text(prof_name.into())),
            (Cbor::UInt(4), Cbor::Array(Vec::new())),
            (Cbor::UInt(5), Cbor::UInt(block_count)),
            (Cbor::UInt(6), Cbor::Bytes(words_to_bytes(&framed))),
            (Cbor::UInt(7), Cbor::Array(Vec::new())),
            (Cbor::UInt(8), Cbor::Array(Vec::new())),
            (Cbor::UInt(9), Cbor::Array(callees.clone())),
        ];
        Some(Cbor::Map(entries).encode())
    } else { None };
    let bytes = cbor.as_ref().map(|c| c.len()).unwrap_or(0);
    let digest = cbor.as_ref().map(|c| sha256::hex16(&sha256::sha256(c))).unwrap_or_default();
    Ok(LowerResult {
        ok, cbor, sha256: digest, bytes, words, opcodes: em.opcodes, blocks: block_count as usize,
        callees: callees.len(), ext_records: 0, b_hat: Some(b_hat),
        callee_blocks: callee_block_counts,
        budgets: erased.budgets.iter().map(|(n, _, v)| (n.clone(), *v)).collect(),
        budget_checks,
        u_op_crit: Some(b_hat.saturating_sub(20)),
        f_max_metrics,
        diagnostics: em.diags,
    })
}

fn run(p: &Program, source: &str, materialize: bool, target: &str) -> LowerResult {
    match run_inner(p, source, materialize, target) {
        Ok(r) => r,
        Err(e) => LowerResult {
            ok: false, cbor: None, sha256: String::new(), bytes: 0, words: 0,
            opcodes: 0, blocks: 0, callees: 0, ext_records: 0, b_hat: None,
            budgets: Vec::new(), budget_checks: Vec::new(), u_op_crit: None,
            f_max_metrics: Vec::new(), callee_blocks: Vec::new(),
            diagnostics: vec![diag(
                "E_LOWERING_AMBIGUOUS", Span { line: 1, col: 1 },
                "unresolved pending control-flow target",
                "every pending target resolves to a logical block",
                &e, "restructure callee control flow; fail closed",
            )],
        },
    }
}
