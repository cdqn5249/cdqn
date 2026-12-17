//! The QnIR reference interpreter — conformance §4.3/§4.5, artifact-share
//! increment 3 (R6).
//!
//! Executes the committed transition relation of §2.3 under §2.5's lifecycle
//! algebra and §3's accounting over each committed Family X Intent envelope,
//! and compares the execution against the committed golden expected outcome
//! at the five agreement points of §4.1:
//!   1. value encodings  — the store/argument components of every record's
//!      state roots carry §2.6 word encodings (suite E pins the grammar);
//!   2. record sequence  — every transition record's fourteen fields, in
//!      order, byte-compared against the committed record blocks;
//!   3. state roots      — record fields 1/7/8 (canonical configuration
//!      encodings, P2) and field 2 (program root, P3) byte-compared;
//!   4. terminal receipt — the receipt's canonical CBOR bytes (P8's closed
//!      vocabulary) byte-compared;
//!   5. reconstructed ledger — Work(E), per-class traces, the settlement
//!      trace, and the §3.3 conservation identities compared numerically.
//!
//! The interpreter reads the committed corpus and never generates or edits
//! goldens (§4.2); the transition relation it executes is the committed one,
//! with the corpus's declared artifact-wave parameters (P1–P14) and the
//! declared profile `qir-prof-golden-1` (§3.2/§3.6 — profile data, never
//! built-in constants).

use crate::bhat::{self, Profile};
use crate::cbor::{self, Cbor};
use crate::containers;
use crate::insn;
use crate::insn::{decode_envelope, op_name, token_type_name, Intent};
use crate::sha256::sha256;
use crate::value::{dec_value, enc_value, normalize_zoom, skip_value, w, words_of, Value, WordReader};
use std::borrow::Cow;
use std::collections::HashMap;
use std::rc::Rc;

// ------------------------------------------ artifact-wave parameters (P5–P8)
// Declared by the corpus preamble; §2.6's own receipt vocabulary for the
// state words, §2.5's two tiers, §2.6's closed terminal vocabulary.

const TIER_O: u64 = 1; // P6
const TIER_S: u64 = 2; // P6
const STATE_OUTSTANDING: u64 = 1; // P6
const STATE_CONSUMED: u64 = 2; // P6
const STATE_TERMINALIZED: u64 = 3; // P6

const TT_STATUS_LOOKUP_MISS: u64 = 1; // §2.5 closed vocabulary
const TT_STATUS_NEG_EVEN_ROOT: u64 = 2;
const TT_EXPRESSION_TOO_COMPLEX: u64 = 3;
const TT_STATUS_DOMAIN_ERROR: u64 = 4;

const OUTCOME_NO_SOLUTION: u64 = 2; // P8 (§2.6 closed terminal vocabulary)
const OUTCOME_EXPRESSION_TOO_COMPLEX: u64 = 3;
const OUTCOME_DOMAIN_ERROR: u64 = 4;

// P13(a) (expansion increment 3): the declared zoom ranges — the normalized
// exponent within [-4, 4], the normalized mantissa within [0, 2^64)
const ZOOM_EXP_LO: i128 = -4;
const ZOOM_EXP_HI: i128 = 4;
const ZOOM_MAN_HI: i128 = 1i128 << 64;

fn class_of(tag: u64) -> &'static str {
    match tag {
        1 => "q_const",
        2 => "q_load",
        3 => "q_tuple",
        4 => "q_field",
        5 => "q_add",
        6 => "q_sub",
        7 => "q_mul",
        8 => "q_div",
        9 => "q_mod",
        10 => "q_cmp",
        11 => "q_br",
        12 => "q_jmp",
        13 => "q_obs",
        14 => "q_promote",
        15 => "q_emit",
        16 => "q_halt",
        17 => "q_arr_new", 18 => "q_arr_len", 19 => "q_arr_get", 20 => "q_arr_set",
        21 => "q_arr_batch", 22 => "q_arr_root", 23 => "q_tbl_new", 24 => "q_tbl_len",
        25 => "q_tbl_get", 26 => "q_tbl_at", 27 => "q_tbl_set", 28 => "q_tbl_batch",
        29 => "q_tbl_root", 30 => "q_call", 31 => "q_ret",
        _ => "q_unassigned",
    }
}

pub(crate) fn outcome_name(tag: u64) -> &'static str {
    match tag {
        1 => "SUCCESS",
        2 => "NO_SOLUTION",
        3 => "EXPRESSION_TOO_COMPLEX",
        4 => "DOMAIN_ERROR",
        _ => "?",
    }
}

// ------------------------------------------------------------ exec decoding

/// One instruction of the execution decode: the committed operands, kept,
/// plus the instruction's word span in the stream (record field 5).
#[derive(Clone, Debug)]
enum Exec {
    Const { imm: Value, bound: i128 },
    Cload { addr: u64, fallback: u64, bound: i128 },
    Tuple { fields: Vec<(u64, i128)>, refs: Vec<u64> },
    Field { a: u64, idx: u64 },
    Arith { tag: u64, a: u64, b: u64, bound: i128 },
    Cmp { a: u64, b: u64 },
    Br { cc: u64, cond: u64, t: u64, t_args: Vec<u64>, f: u64, f_args: Vec<u64> },
    Jmp { target: u64, args: Vec<u64> },
    Obs { ttype: u64 },
    Promote,
    Emit { kind: u64, refs: Vec<u64> },
    Halt,
    // qir-enc-3 / qir-enc-4 container surface (§7.3.1).
    ArrNew { cap: u64, elem: u64 },
    ArrLen { a: u64, bound: i128 },
    ArrGet { a: u64, idx: u64, bound: i128 },
    ArrSet { a: u64, idx: u64, val: u64 },
    ArrBatch { a: u64, batch: u64, cnt: u64 },
    ArrRoot { a: u64 },
    TblNew { cap: u64, elem: u64 },
    TblLen { a: u64, bound: i128 },
    TblGet { a: u64, key: u64, fallback: u64, bound: i128 },
    TblAt { a: u64, rank: u64, kbound: i128, vbound: i128 },
    TblSet { a: u64, key: u64, val: u64 },
    TblBatch { a: u64, batch: u64, cnt: u64 },
    TblRoot { a: u64 },
    // qir-enc-4 call surface (§8.2–§8.4).
    Call { callee: u64, argc: u64, args: Vec<u64>, retc: u64, rets: Vec<BoundSig> },
    Ret { refs: Vec<u64> },
    // qir-enc-5 bootstrap surface (§9.2–§9.3).
    Bitwise { tag: u64, a: u64, b: u64, w: u64 },
    Hash { a: u64, b_bnd: u64 },
}

#[derive(Clone, Debug)]
struct ExecInsn {
    // T252: shared immutable op so the run loop can dispatch without cloning
    // the instruction's operand vectors every step.
    op: Rc<Exec>,
    start: usize,
    end: usize, // word span [start, end) in the stream's word list
}

#[derive(Clone, Debug)]
struct ExecBlock {
    id: u64,
    insns: Vec<ExecInsn>,
    /// T115: the declared block-argument signature `(type tag, bound)`;
    /// T149: boundary signatures may be `BoundSig::Container` at callee
    /// block 0 (`rtag = 2`, §8.2.1).
    arg_bnds: Vec<BoundSig>,
}

fn words_to_bytes(ws: &[u64]) -> Vec<u8> {
    let mut out = Vec::with_capacity(ws.len() * 8);
    for x in ws {
        out.extend_from_slice(&x.to_be_bytes());
    }
    out
}

fn value_as_i128(v: &Value, what: &str) -> Result<i128, String> {
    match v {
        Value::Int { neg, mag } => {
            if mag.len() > 2 {
                return Err(format!("{what} magnitude out of the seed's execution range"));
            }
            let mut m: u128 = 0;
            for word in mag {
                m = (m << 64) | *word as u128;
            }
            if m > i128::MAX as u128 {
                return Err(format!("{what} magnitude out of the seed's execution range"));
            }
            Ok(if *neg { -(m as i128) } else { m as i128 })
        }
        _ => Err(format!("{what} must be an integer")),
    }
}

/// The operand's normalized zoom pair under §2.3's N: a zoom-carrying value
/// is already stored normalized; an integer operand compares as the dyadic
/// (v, 0) under N.
fn zoom_pair(v: &Value) -> Result<(i128, i128), FatalErr> {
    match v {
        Value::Zoom(m, z) => Ok((*m, *z)),
        Value::Int { neg, mag } => {
            let mut m: u128 = 0;
            for word in mag {
                m = (m << 64) | *word as u128;
            }
            let v = m as i128;
            Ok(normalize_zoom(if *neg { -v } else { v }, 0))
        }
        // T91: non-dyadic (e.g. Value::Tuple) in a zoom CMP is a typed
        // fatal, not a panic.
        _ => Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX") }),
    }
}

/// The zoom-boundary comparison under N (§2.3): equal exactly when the
/// normalized pairs are equal; otherwise, for normalized (q1, z1), (q2, z2)
/// with z1 ≤ z2, the ordering is decided by comparing q1 against
/// q2·2^(z2−z1) in exact integer arithmetic — the exponent difference is
/// non-negative, so the shift is exact and the comparison never rounds.
fn cmp_under_n(a: &Value, b: &Value) -> Result<i128, FatalErr> {
    let (mut q1, mut z1) = zoom_pair(a)?;
    let (mut q2, mut z2) = zoom_pair(b)?;
    if (q1, z1) == (q2, z2) {
        return Ok(0);
    }
    let neg = if z1 > z2 {
        std::mem::swap(&mut q1, &mut q2);
        std::mem::swap(&mut z1, &mut z2);
        true
    } else {
        false
    };
    let shifted = q2 * (1i128 << (z2 - z1) as u32);
    let c = if q1 < shifted {
        -1
    } else if q1 > shifted {
        1
    } else {
        0
    };
    Ok(if neg { -c } else { c })
}

/// One §2.6 `bnd`: a type-tag word plus an INT_POS bound value.
fn dec_bnd(r: &mut WordReader) -> Result<i128, String> {
    let rt = r.next("instruction")?;
    if rt != 1 && rt != 3 && rt != 4 && rt != 5 {
        return Err("unknown result type tag".to_string());
    }
    let b = dec_value(r)?;
    value_as_i128(&b, "bound")
}

/// T149 (§8.2.1): a declared boundary bound signature. `Scalar` keeps the
/// pre-T149 `(rtag, bound)` pair; `Container` is the `rtag = 2` linear
/// container signature (subtype word, capacity, element/key/val bounds).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum BoundSig {
    Scalar { rtag: u64, bound: i128 },
    Container { subtype: u64, cap: u64, bounds: Vec<u64> },
}

fn dec_pos_u64(r: &mut WordReader) -> Result<u64, String> {
    match dec_value(r)? {
        Value::Int { neg: false, mag } => {
            let mut m: u128 = 0;
            for w in mag {
                if m > (u64::MAX as u128) >> 64 {
                    return Err("bound out of range".to_string());
                }
                m = (m << 64) | w as u128;
            }
            if m > u64::MAX as u128 {
                Err("bound out of range".to_string())
            } else {
                Ok(m as u64)
            }
        }
        _ => Err("bound must be a non-negative integer".to_string()),
    }
}

/// T149: decode one boundary `bnd` signature. `allow_container` is true
/// only at the §8.2.1 positions (key-9 arg/ret bnds, callee block-0
/// arg_bnds, `OP_CALL` ret_bnds); elsewhere rtag 2 rejects like any
/// undeclared tag. Scalar decoding is identical to `dec_bnd`.
pub(crate) fn dec_bound_sig(r: &mut WordReader, allow_container: bool) -> Result<BoundSig, String> {
    let rt = r.next("instruction")?;
    if rt == 2 {
        if !allow_container {
            return Err("unknown result type tag".to_string());
        }
        let subtype = r.next("instruction")?;
        if subtype != crate::containers::ARRAY_RRB16 && subtype != crate::containers::TABLE_MBTREE16 {
            return Err("unknown container subtype".to_string());
        }
        let cap = dec_pos_u64(r)?;
        if cap > crate::containers::MAX_CAP {
            return Err("cap_bnd exceeds max_cap".to_string());
        }
        let n = if subtype == crate::containers::ARRAY_RRB16 { 1 } else { 2 };
        let mut bounds = Vec::with_capacity(n);
        for _ in 0..n {
            bounds.push(dec_pos_u64(r)?);
        }
        return Ok(BoundSig::Container { subtype, cap, bounds });
    }
    if rt != 1 && rt != 3 && rt != 4 && rt != 5 {
        return Err("unknown result type tag".to_string());
    }
    let b = dec_value(r)?;
    Ok(BoundSig::Scalar { rtag: rt, bound: value_as_i128(&b, "bound")? })
}

/// T149: decode a whole key-9 signature byte string into boundary sigs.
pub(crate) fn dec_bound_sigs(bytes: &[u8]) -> Result<Vec<BoundSig>, String> {
    let words = words_of(bytes)?;
    let mut r = WordReader::new(&words);
    let mut out = Vec::new();
    while r.i < words.len() {
        out.push(dec_bound_sig(&mut r, true)?);
    }
    Ok(out)
}

fn dec_edge_exec(r: &mut WordReader) -> Result<(u64, Vec<u64>), String> {
    let blk = r.next("instruction")?;
    let arity = r.take_count("edge")?;
    let mut refs = Vec::with_capacity(arity as usize);
    for _ in 0..arity {
        refs.push(r.next("instruction")?);
    }
    Ok((blk, refs))
}

/// P10 dense static value ids over value-defining instructions, per stream.
/// T115: for `b > 0`, a block declaring `k = arg_bnds.len() > 0` reserves `k`
/// dense ids immediately before its instructions; block 0's arguments are
/// `0..block0_args-1` (the `OP_CALL` callee shape) or unreserved (the entry
/// stream). Returns `(instruction ids, block-argument ids)`.
fn make_sids(
    blocks: &[ExecBlock],
    initial: usize,
    block0_args: usize,
) -> (Vec<Vec<Option<u64>>>, Vec<Vec<u64>>) {
    let mut counter = initial;
    let mut out = Vec::new();
    let mut arg_out: Vec<Vec<u64>> = Vec::new();
    for (bi, b) in blocks.iter().enumerate() {
        let mut args = Vec::new();
        if bi == 0 {
            for i in 0..block0_args {
                args.push(i as u64);
            }
        } else {
            for _ in 0..b.arg_bnds.len() {
                args.push(counter as u64);
                counter += 1;
            }
        }
        arg_out.push(args);
        let mut row = Vec::new();
        for ins in &b.insns {
            let defining = matches!(
                ins.op.as_ref(),
                Exec::Const { .. } | Exec::Cload { .. } | Exec::Tuple { .. }
                    | Exec::Field { .. } | Exec::Arith { .. } | Exec::Cmp { .. }
                    | Exec::Obs { .. } | Exec::ArrNew { .. } | Exec::ArrSet { .. }
                    | Exec::ArrBatch { .. } | Exec::ArrLen { .. } | Exec::ArrGet { .. }
                    | Exec::ArrRoot { .. } | Exec::TblNew { .. } | Exec::TblSet { .. }
                    | Exec::TblBatch { .. } | Exec::TblLen { .. } | Exec::TblGet { .. }
                    | Exec::TblAt { .. } | Exec::TblRoot { .. } | Exec::Call { .. }
                    | Exec::Bitwise { .. } | Exec::Hash { .. }
            );
            if defining {
                row.push(Some(counter as u64));
                counter += 1;
            } else {
                row.push(None);
            }
        }
        out.push(row);
    }
    (out, arg_out)
}

/// T127: instruction operand uses (static value ids read by the instruction)
/// for exact backward liveness (docs/qnir_calls.md draft.36.3). Edge-argument
/// refs of `BR`/`JMP` are uses at the terminator; `CLOAD`/`TBL_GET` fallback
/// edges carry no edge arguments.
fn exec_uses(op: &Exec) -> Vec<u64> {
    match op {
        Exec::Tuple { refs, .. } | Exec::Emit { refs, .. } | Exec::Ret { refs } => refs.clone(),
        Exec::Field { a, .. } => vec![*a],
        Exec::Arith { a, b, .. } | Exec::Cmp { a, b } => vec![*a, *b],
        Exec::Br { cond, t_args, f_args, .. } => {
            let mut v = vec![*cond];
            v.extend_from_slice(t_args);
            v.extend_from_slice(f_args);
            v
        }
        Exec::Jmp { args, .. } => args.clone(),
        Exec::ArrLen { a, .. }
        | Exec::ArrRoot { a }
        | Exec::TblLen { a, .. }
        | Exec::TblRoot { a } => vec![*a],
        Exec::ArrGet { a, idx, .. } => vec![*a, *idx],
        Exec::TblAt { a, rank, .. } => vec![*a, *rank],
        Exec::ArrSet { a, idx, val } | Exec::TblSet { a, key: idx, val } => vec![*a, *idx, *val],
        Exec::ArrBatch { a, batch, .. } | Exec::TblBatch { a, batch, .. } => vec![*a, *batch],
        Exec::TblGet { a, key, .. } => vec![*a, *key],
        Exec::Call { args, .. } => args.clone(),
        Exec::Bitwise { a, b, .. } => vec![*a, *b],
        Exec::Hash { a, .. } => vec![*a],
        _ => Vec::new(),
    }
}

/// T127: exact backward-dataflow peak simultaneously live static ids over a
/// callee's CFG (docs/qnir_calls.md draft.36.3). Nodes are block entries
/// (defs = declared arg ids) and instructions (defs = `sids`, uses =
/// `exec_uses`); `live_in = uses ∪ (live_out − defs)`,
/// `live_out = ∪ live_in(successors)`; the peak is the max `|live_in|` /
/// `|live_out|` over all nodes. Dead definitions are live at no point.
/// Mirrors Python's `frame_live_values` node model exactly.
pub(crate) fn peak_live_values(
    blocks: &[ExecBlock],
    sids: &[Vec<Option<u64>>],
    arg_sids: &[Vec<u64>],
) -> u64 {
    use std::collections::HashSet;
    let mut entry_node = vec![0usize; blocks.len()];
    let mut total = 0usize;
    for (bi, b) in blocks.iter().enumerate() {
        entry_node[bi] = total;
        total += 1 + b.insns.len();
    }
    if total == 0 {
        return 0;
    }
    let mut uses: Vec<Vec<u64>> = vec![Vec::new(); total];
    let mut defs: Vec<Vec<u64>> = vec![Vec::new(); total];
    let mut succ: Vec<Vec<usize>> = vec![Vec::new(); total];
    for (bi, b) in blocks.iter().enumerate() {
        let en = entry_node[bi];
        defs[en] = arg_sids.get(bi).cloned().unwrap_or_default();
        if !b.insns.is_empty() {
            succ[en] = vec![en + 1];
        }
        for (ii, ins) in b.insns.iter().enumerate() {
            let nd = en + 1 + ii;
            uses[nd] = exec_uses(ins.op.as_ref());
            if let Some(Some(sid)) = sids.get(bi).and_then(|r| r.get(ii)) {
                defs[nd] = vec![*sid];
            }
            let next = if ii + 1 < b.insns.len() { Some(nd + 1) } else { None };
            let entry_of = |t: u64| -> Option<usize> {
                let t = t as usize;
                if t < blocks.len() { Some(entry_node[t]) } else { None }
            };
            succ[nd] = match ins.op.as_ref() {
                Exec::Br { t, f, .. } => [entry_of(*t), entry_of(*f)].into_iter().flatten().collect(),
                Exec::Jmp { target, .. } => entry_of(*target).into_iter().collect(),
                Exec::Halt | Exec::Ret { .. } => Vec::new(),
                Exec::Cload { fallback, .. } | Exec::TblGet { fallback, .. } => {
                    let mut v: Vec<usize> = next.into_iter().collect();
                    v.extend(entry_of(*fallback));
                    v
                }
                _ => next.into_iter().collect(),
            };
        }
    }
    let mut live_in: Vec<HashSet<u64>> = vec![HashSet::new(); total];
    let mut live_out: Vec<HashSet<u64>> = vec![HashSet::new(); total];
    loop {
        let mut changed = false;
        for nd in (0..total).rev() {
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
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    (0..total)
        .map(|nd| live_in[nd].len().max(live_out[nd].len()))
        .max()
        .unwrap_or(0) as u64
}

/// T127: peak simultaneously live static ids of one encoded callee stream
/// (`argc` = declared block-0 argument count). Used by the `--eval-cbor`
/// static gateway (`main.rs` via `calls::frame_peak_live`).
pub(crate) fn stream_peak_live(stream: &[u8], argc: u64, max_tag: u64) -> Result<u64, String> {
    let cb = decode_exec_stream(stream, max_tag, true)?;
    let (sids, args) = make_sids(&cb, argc as usize, argc as usize);
    Ok(peak_live_values(&cb, &sids, &args))
}

/// T115: static edge well-formedness over execution blocks (the runtime
/// half of the `insn::validate_block_edges` rule, with target range known).
fn validate_exec_edges(blocks: &[ExecBlock], n_blocks: usize) -> Result<(), String> {
    for b in blocks {
        for ins in &b.insns {
            let (targets, edge_args): (&[u64], &[Vec<u64>]) = match ins.op.as_ref() {
                Exec::Br { t, t_args, f, f_args, .. } => (
                    &[*t, *f][..],
                    &[t_args.clone(), f_args.clone()][..],
                ),
                Exec::Jmp { target, args } => (&[*target][..], &[args.clone()][..]),
                Exec::Cload { fallback, .. } => (&[*fallback][..], &[Vec::new()][..]),
                Exec::TblGet { fallback, .. } => (&[*fallback][..], &[Vec::new()][..]),
                _ => (&[][..], &[][..]),
            };
            for (ei, tgt) in targets.iter().enumerate() {
                let t = *tgt as usize;
                if t >= n_blocks {
                    return Err(format!("REJECTION_BY_GATEWAY edge target {} outside {} block(s)", tgt, n_blocks));
                }
                let arity = edge_args.get(ei).map(|a| a.len()).unwrap_or(0);
                let want = blocks[t].arg_bnds.len();
                if (t > 0 || arity > 0) && arity != want {
                    return Err(format!(
                        "REJECTION_BY_GATEWAY edge arity {} != target block {} argument arity {}",
                        arity, tgt, want
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Execution decode of the committed instruction stream: per block its id,
/// argument signature, instruction count, and instructions with every
/// operand kept (the transition relation consumes them all).
fn decode_exec_stream(stream: &[u8], max_tag: u64, _callee: bool) -> Result<Vec<ExecBlock>, String> {
    let words = words_of(stream)?;
    let mut r = WordReader::new(&words);
    let mut blocks = Vec::new();
    while r.i < words.len() {
        let id = r.next("instruction")?;
        let arity = r.take_count("block argument signature")?;
        // T149/T188: container signatures (`rtag = 2`) are admitted at
        // callee block-0 (T149) and, per §8.2.1 as amended at draft.36.8,
        // on intra-frame block arguments (blocks >= 0, entry and callee
        // streams) in extension-tier streams (`max_tag >= 29`). Other rt
        // tags keep the scalar-only path below.
        let mut arg_bnds: Vec<BoundSig> = Vec::with_capacity(arity as usize);
        for _ in 0..arity {
            if words.get(r.i).copied() == Some(2) && max_tag >= 29 {
                arg_bnds.push(dec_bound_sig(&mut r, true)?);
            } else {
                let t = r.next("instruction")?;
                if t != 1 && t != 3 {
                    return Err("unknown result type tag".to_string());
                }
                let b = dec_value(&mut r)?;
                arg_bnds.push(BoundSig::Scalar { rtag: t, bound: value_as_i128(&b, "block argument bound")? });
            }
        }
        let cnt = r.take_count("instruction count")?;
        let mut insns = Vec::with_capacity(cnt);
        for _ in 0..cnt {
            let start = r.i;
            let tag = r.next("instruction")?;
            let name = op_name(tag).ok_or_else(|| "unknown opcode tag".to_string())?;
            if tag > max_tag {
                return Err("unknown opcode tag".to_string());
            }
            let op = match tag {
                1 => {
                    let imm = dec_value(&mut r)?;
                    let rtag = r.next("instruction")?;
                    // the declared result type over the closed value forms:
                    // INT_POS, TUPLE, and — expansion increment 3 — ZOOM
                    if rtag != 1 && rtag != 3 && rtag != 4 {
                        return Err("unknown result type tag".to_string());
                    }
                    let b = dec_value(&mut r)?;
                    Exec::Const {
                        imm,
                        bound: value_as_i128(&b, "bound")?,
                    }
                }
                2 => {
                    let addr = r.next("instruction")?;
                    let fallback = r.next("instruction")?;
                    let rtag = r.next("instruction")?;
                    if rtag != 1 && rtag != 3 {
                        return Err("unknown result type tag".to_string());
                    }
                    let b = dec_value(&mut r)?;
                    Exec::Cload {
                        addr,
                        fallback,
                        bound: value_as_i128(&b, "bound")?,
                    }
                }
                3 => {
                    // cnt (k), then k field declarations (rtag word + bound
                    // value) in field order, then k component references
                    let k = r.take_count("tuple field count")?;
                    let mut fields = Vec::with_capacity(k);
                    for _ in 0..k {
                        let rtag = r.next("instruction")?;
                        if rtag != 1 && rtag != 3 && rtag != 4 {
                            return Err("unknown result type tag".to_string());
                        }
                        let b = dec_value(&mut r)?;
                        fields.push((rtag, value_as_i128(&b, "field bound")?));
                    }
                    let mut refs = Vec::with_capacity(k);
                    for _ in 0..k {
                        refs.push(r.next("instruction")?);
                    }
                    Exec::Tuple { fields, refs }
                }
                4 => {
                    let a = r.next("instruction")?;
                    let idx = r.next("instruction")?;
                    Exec::Field { a, idx }
                }
                5 | 6 | 7 | 8 | 9 => {
                    let a = r.next("instruction")?;
                    let b2 = r.next("instruction")?;
                    let rtag = r.next("instruction")?;
                    if rtag != 1 && rtag != 3 {
                        return Err("unknown result type tag".to_string());
                    }
                    let b = dec_value(&mut r)?;
                    Exec::Arith {
                        tag,
                        a,
                        b: b2,
                        bound: value_as_i128(&b, "bound")?,
                    }
                }
                10 => {
                    let a = r.next("instruction")?;
                    let b = r.next("instruction")?;
                    let lo = dec_value(&mut r)?;
                    let hi = dec_value(&mut r)?;
                    value_as_i128(&lo, "range bound")?;
                    value_as_i128(&hi, "range bound")?;
                    Exec::Cmp { a, b }
                }
                11 => {
                    let cc = r.next("instruction")?;
                    if cc > 5 {
                        return Err("unknown condition code".to_string());
                    }
                    let cond = r.next("instruction")?;
                    let (t, t_args) = dec_edge_exec(&mut r)?;
                    let (f, f_args) = dec_edge_exec(&mut r)?;
                    Exec::Br { cc, cond, t, t_args, f, f_args }
                }
                12 => {
                    let (target, args) = dec_edge_exec(&mut r)?;
                    Exec::Jmp { target, args }
                }
                13 => {
                    let ttype = r.next("instruction")?;
                    if token_type_name(ttype).is_none() {
                        return Err("unknown token type tag".to_string());
                    }
                    let lo = dec_value(&mut r)?;
                    let hi = dec_value(&mut r)?;
                    value_as_i128(&lo, "range bound")?;
                    value_as_i128(&hi, "range bound")?;
                    Exec::Obs { ttype }
                }
                14 => Exec::Promote,
                15 => {
                    // cnt (the declared kind immediate), cnt (k), then k refs
                    let kind = r.next("instruction")?;
                    let k = r.take_count("emit reference count")?;
                    let mut refs = Vec::with_capacity(k);
                    for _ in 0..k {
                        refs.push(r.next("instruction")?);
                    }
                    Exec::Emit { kind, refs }
                }
                16 => Exec::Halt,
                17 | 23 => {
                    let cap = dec_bnd(&mut r)? as u64;
                    let elem = dec_bnd(&mut r)? as u64;
                    if tag == 17 { Exec::ArrNew { cap, elem } } else { Exec::TblNew { cap, elem } }
                }
                18 | 24 => {
                    let a = r.next("instruction")?;
                    let bound = dec_bnd(&mut r)?;
                    if tag == 18 { Exec::ArrLen { a, bound } } else { Exec::TblLen { a, bound } }
                }
                19 => {
                    let a = r.next("instruction")?;
                    let idx = r.next("instruction")?;
                    let bound = dec_bnd(&mut r)?;
                    Exec::ArrGet { a, idx, bound }
                }
                20 | 27 => {
                    let a = r.next("instruction")?;
                    let b2 = r.next("instruction")?;
                    let v = r.next("instruction")?;
                    if tag == 20 { Exec::ArrSet { a, idx: b2, val: v } } else { Exec::TblSet { a, key: b2, val: v } }
                }
                21 | 28 => {
                    let a = r.next("instruction")?;
                    let batch = r.next("instruction")?;
                    let cnt = r.take_count("batch count")? as u64;
                    if tag == 21 { Exec::ArrBatch { a, batch, cnt } } else { Exec::TblBatch { a, batch, cnt } }
                }
                22 | 29 => {
                    let a = r.next("instruction")?;
                    if tag == 22 { Exec::ArrRoot { a } } else { Exec::TblRoot { a } }
                }
                25 => {
                    let a = r.next("instruction")?;
                    let key = r.next("instruction")?;
                    let fallback = r.next("instruction")?;
                    let bound = dec_bnd(&mut r)?;
                    Exec::TblGet { a, key, fallback, bound }
                }
                26 => {
                    let a = r.next("instruction")?;
                    let rank = r.next("instruction")?;
                    let kbound = dec_bnd(&mut r)?;
                    let vbound = dec_bnd(&mut r)?;
                    Exec::TblAt { a, rank, kbound, vbound }
                }
                30 => {
                    let callee = r.next("instruction")?;
                    let argc = r.take_count("call argument count")?;
                    let mut args = Vec::with_capacity(argc as usize);
                    for _ in 0..argc { args.push(r.next("instruction")?); }
                    let retc = r.take_count("call return count")?;
                    let mut rets = Vec::with_capacity(retc as usize);
                    for _ in 0..retc { rets.push(dec_bound_sig(&mut r, true)?); }
                    Exec::Call { callee, argc: argc as u64, args, retc: retc as u64, rets }
                }
                31 => {
                    let retc = r.take_count("return reference count")?;
                    let mut refs = Vec::with_capacity(retc as usize);
                    for _ in 0..retc { refs.push(r.next("instruction")?); }
                    Exec::Ret { refs }
                }
                32..=36 => {
                    // §9.2: ref, ref, bnd(w), ext.
                    let a = r.next("instruction")?;
                    let b = r.next("instruction")?;
                    let w = dec_bnd(&mut r)? as u64;
                    Exec::Bitwise { tag, a, b, w }
                }
                37 => {
                    // §9.3: ref, cnt(b_bnd), ext.
                    let a = r.next("instruction")?;
                    let b_bnd = r.next("instruction")?;
                    Exec::Hash { a, b_bnd }
                }
                _ => {
                    return Err(format!(
                        "opcode {name} has no execution rule in the committed inventory"
                    ))
                }
            };
            let _ = r.next("instruction")?; // trailing ext word
            insns.push(ExecInsn {
                op: Rc::new(op),
                start,
                end: r.i,
            });
        }
        blocks.push(ExecBlock { id, insns, arg_bnds });
    }
    if r.i != words.len() {
        return Err("trailing partial instruction".to_string());
    }
    Ok(blocks)
}

// --------------------------------------------------------------- back-edges
// §2.6's back-edge declaration over the static block graph (the same graph
// the §3.4 surrogate reads): BR both edges, JMP its edge, CLOAD its fallback
// edge; a back-edge's target dominates its source.

fn back_edge_set(blocks: &[ExecBlock]) -> std::collections::BTreeSet<(usize, usize)> {
    let n = blocks.len();
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for b in blocks {
        for ins in &b.insns {
            match ins.op.as_ref() {
                Exec::Br { t, f, .. } => {
                    edges.push((b.id as usize, *t as usize));
                    edges.push((b.id as usize, *f as usize));
                }
                Exec::Jmp { target, .. } => edges.push((b.id as usize, *target as usize)),
                Exec::Cload { fallback, .. } => {
                    edges.push((b.id as usize, *fallback as usize))
                }
                _ => {}
            }
        }
    }
    let mut dom: Vec<Vec<bool>> = (0..n)
        .map(|b| {
            if b == 0 {
                let mut v = vec![false; n];
                v[0] = true;
                v
            } else {
                vec![true; n]
            }
        })
        .collect();
    let mut changed = true;
    while changed {
        changed = false;
        for b in 1..n {
            let preds: Vec<usize> = edges
                .iter()
                .filter(|(_, d)| *d == b)
                .map(|(s, _)| *s)
                .collect();
            if preds.is_empty() {
                continue;
            }
            let mut new = vec![false; n];
            for c in 0..n {
                new[c] = preds.iter().all(|&p| dom[p][c]);
            }
            new[b] = true;
            if new != dom[b] {
                dom[b] = new;
                changed = true;
            }
        }
    }
    edges
        .into_iter()
        .filter(|(s, d)| dom[*s][*d])
        .collect::<std::collections::BTreeSet<_>>()
}

// ----------------------------------------------------------------- machine

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Acc {
    pub(crate) charged: u64,
    pub(crate) reserved: u64,
    pub(crate) refunded: u64,
}

/// The final P1 config root (SHA-256 of the terminal configuration) of a run.
pub(crate) fn final_p1_root(run: &RunOutcome) -> Vec<u8> {
    run.records.last().map(|r| r.post.clone()).unwrap_or_default()
}

#[derive(Clone, Debug)]
struct Token {
    birth: u64,
    block: u64,
    index: u64,
    serial: u64,
    ttype: u64,
    tier: u64,
    state: u64,
}

fn tid(t: &Token) -> [u64; 5] {
    [t.birth, t.block, t.index, t.serial, t.ttype]
}

fn full_id(t: &Token) -> (u64, u64, u64, u64, u64) {
    (t.birth, t.block, t.index, t.serial, t.ttype)
}

/// One transition record, structured (the fourteen fields of §2.6's F5;
/// fields 1/2/3/14 are derivable from the run and carried implicitly:
/// field 1 = the record's pre state, field 2 = the program root, field 3 =
/// the post-transition step index, field 14 = the version bindings; field 13
/// rides `receipt_ids` — expansion increment 3, P13(d): the ordinals the
/// transition emitted).
pub(crate) struct Rec {
    pub(crate) pc: (u64, u64),
    pub(crate) decoded: Vec<u8>,
    pub(crate) io_ids: Vec<Vec<u8>>,
    pub(crate) pre: Vec<u8>,
    pub(crate) post: Vec<u8>,
    pub(crate) charged: u64,
    pub(crate) refunded: u64,
    pub(crate) step: u64,
    pub(crate) clock: u64,
    pub(crate) events: Vec<(u64, [u64; 5])>,
    pub(crate) receipt_ids: Vec<u64>,
}

#[derive(Clone, Debug)]
pub(crate) struct TraceEntry {
    pub step: u64,
    pub prog: usize,
    pub pc: (u64, u64),
    pub tag: u64,
    pub io_ids: Vec<Vec<u8>>,
    pub out: String,
    pub charged: u64,
    pub refunded: u64,
    pub events: Vec<(u64, [u64; 5])>,
    pub receipt_ids: Vec<u64>,
    pub pre: Vec<u8>,
    pub post: Vec<u8>,
}

struct FatalErr {
    ttype: u64,
    reason: Cow<'static, str>,
}

pub(crate) struct RunOutcome {
    pub(crate) outcome: u64,
    pub(crate) records: Vec<Rec>,
    pub(crate) trace: Vec<TraceEntry>,
    pub(crate) cause: String,
    pub(crate) boundaries: Vec<(u64, Acc)>,
    pub(crate) per_class: Vec<(&'static str, u64, u64)>, // class, U, postings
    pub(crate) acc: Acc,
    pub(crate) receipt: Vec<u8>,
    /// None means the admission surrogate refused (no certified bound).
    pub(crate) bh: Option<u64>,
}

/// The canonical §2.6 record encoding of one transition record: the fourteen
/// `[tag, value]` pairs of the F5 list, in order — the same bytes the second
/// implementation's `rebuild_record` emits for the committed field tables,
/// and the bytes the lineage binding's evidence digest accumulates
/// (commitments §6.3). Fields 1 and 7 carry the record's pre state (the
/// committed tables render prev_root and pre_state_root from the same
/// configuration), field 2 the envelope's program root, field 14 the run's
/// declared version tuple.
pub(crate) fn encode_record(
    rec: &Rec,
    prog_root: &[u8],
    versions: [&str; 3],
) -> Vec<u8> {
    let b = |v: &[u8]| Cbor::Bytes(v.to_vec());
    let u = |v: u64| Cbor::UInt(v);
    let pair = |tag: u64, v: Cbor| Cbor::Array(vec![Cbor::UInt(tag), v]);
    cbor::encode(&Cbor::Array(vec![
        pair(1, b(&rec.pre)),
        pair(2, b(prog_root)),
        pair(3, u(rec.step)),
        pair(4, Cbor::Array(vec![u(rec.pc.0), u(rec.pc.1)])),
        pair(5, b(&rec.decoded)),
        pair(
            6,
            Cbor::Array(rec.io_ids.iter().map(|v| b(v)).collect()),
        ),
        pair(7, b(&rec.pre)),
        pair(8, b(&rec.post)),
        pair(9, u(rec.charged)),
        pair(10, u(rec.refunded)),
        pair(11, u(rec.clock)),
        pair(
            12,
            Cbor::Array(
                rec.events
                    .iter()
                    .map(|(kind, tid)| {
                        // the event pair: [kind, the token id's five
                        // components] — the committed tables render the
                        // token id nested, never flattened
                        Cbor::Array(vec![
                            u(*kind),
                            Cbor::Array(
                                tid.iter().map(|&v| u(v)).collect(),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
        pair(
            13,
            Cbor::Array(rec.receipt_ids.iter().map(|&v| u(v)).collect()),
        ),
        pair(
            14,
            Cbor::Array(
                versions
                    .iter()
                    .map(|v| Cbor::Text(v.to_string()))
                    .collect(),
            ),
        ),
    ]))
}

/// The declared full-transition trace-root construction `qir-trace-root-1`
/// (commitments §6.6): the leaf `SHA-256(0x00 || r)` over each record's
/// canonical encoding, the node `SHA-256(0x01 || x || y)`, levels formed
/// pairwise and left to right with an odd level's final value promoted
/// unchanged (never duplicated, never hashed against itself), the root the
/// single remaining value — a one-record trace's root is its leaf value —
/// and the empty trace's root the declared constant `SHA-256(0x02)`. The
/// three single-byte prefixes give leaves, nodes, and the empty constant
/// disjoint domains.
pub(crate) fn trace_root(records: &[&[u8]]) -> [u8; 32] {
    if records.is_empty() {
        return sha256(&[0x02]);
    }
    let mut lvl: Vec<[u8; 32]> = records
        .iter()
        .map(|r| {
            let mut m = Vec::with_capacity(1 + r.len());
            m.push(0x00u8);
            m.extend_from_slice(r);
            sha256(&m)
        })
        .collect();
    while lvl.len() > 1 {
        let mut nxt: Vec<[u8; 32]> = Vec::with_capacity((lvl.len() + 1) / 2);
        let mut i = 0usize;
        while i + 1 < lvl.len() {
            let mut m = [0u8; 65];
            m[0] = 0x01;
            m[1..33].copy_from_slice(&lvl[i]);
            m[33..65].copy_from_slice(&lvl[i + 1]);
            nxt.push(sha256(&m));
            i += 2;
        }
        if i < lvl.len() {
            // the odd level's final value is promoted unchanged
            nxt.push(lvl[i]);
        }
        lvl = nxt;
    }
    lvl[0]
}

enum Transfer {
    Fall,
    /// T115: a BR/JMP edge transfer carrying its edge argument refs.
    To { target: u64, args: Vec<u64> },
    Miss(Token, u64),
    Call { callee: usize, args: Vec<u64>, ret_sid: u64, ret_bound: i128 },
    Ret { val: i128 },
    /// T199 (§8.2/§8.2.1): a sole tuple return or a packed multi-return
    /// TAG_TUPLE binds unconditionally at the caller's ret_sid.
    RetValue { val: Value },
    /// T149 (§8.2.1): a container return moves its live instance back to
    /// the caller's `OP_CALL` destination sid.
    RetContainer { from_sid: u64, iid: u64 },
    Halt,
}

fn etc_err() -> FatalErr {
    FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX") }
}

/// T115: validate one transferred block-argument value against the target
/// block's declared `(type tag, bound)`. T149: a container signature here
/// is unreachable (edge-arg positions never decode `rtag = 2`) and fails
/// closed.
fn check_arg_value(v: &Value, sig: &BoundSig) -> Result<(), FatalErr> {
    let (rtag, bound) = match sig {
        BoundSig::Scalar { rtag, bound } => (*rtag, *bound),
        BoundSig::Container { .. } => return Err(etc_err()),
    };
    match (rtag, v) {
        (1, Value::Int { neg, mag }) => {
            let mut m: u128 = 0;
            for word in mag {
                m = (m << 64) | *word as u128;
                if m > i128::MAX as u128 {
                    return Err(etc_err());
                }
            }
            let val = if *neg { -(m as i128) } else { m as i128 };
            if val < 0 || val > bound { Err(etc_err()) } else { Ok(()) }
        }
        (3, Value::Tuple(fields)) => {
            // T217 (§8.2.1 as amended at draft.36.12): recursive tuple
            // validation — every member must be Int or a valid nested
            // tuple; a Zoom member at any depth rejects (no boundary
            // admits a zoom value in either direction). The scalar
            // bound word is ignored for rtag = 3 (compatibility with
            // T199 fixtures and T200 emission, which carry the declared
            // bound hi unchecked).
            fn fields_ok(fields: &[Value]) -> Result<(), FatalErr> {
                for f in fields {
                    match f {
                        Value::Int { .. } => {}
                        Value::Tuple(fs) => fields_ok(fs)?,
                        _ => return Err(etc_err()),
                    }
                }
                Ok(())
            }
            fields_ok(fields)
        }
        _ => Err(etc_err()),
    }
}

fn per_class_add(v: &mut Vec<(&'static str, u64, u64)>, cls: &'static str, amount: u64) {
    for e in v.iter_mut() {
        if e.0 == cls {
            e.1 += amount;
            e.2 += 1;
            return;
        }
    }
    v.push((cls, amount, 1));
}

struct Machine<'a> {
    blocks: Vec<ExecBlock>,
    words: Vec<u64>,
    deps: Vec<Vec<u8>>,
    d: HashMap<Vec<u8>, Vec<u8>>,
    w_budget: u64,
    profile: &'a Profile,
    bh: Option<u64>,
    versions: [String; 3],
    /// T180: per-program back-edge sets, indexed by prog (0 = entry,
    /// i+1 = callee i) — callee interior loops are ceiling-checked too.
    back_edges: Vec<std::collections::BTreeSet<(usize, usize)>>,
    store: HashMap<(u64, u64), Value>,
    current: HashMap<u64, u64>,
    pool: Vec<Token>,
    acc: Acc,
    clock: u64,
    step: u64,
    halt: (u64, u64),
    /// The receipt-order queue (P2 component 9, §2.2): the witness records
    /// in emission order, each the P13(d) entry [ordinal, kind, [the cited
    /// values' current-instance canonical encodings], [block, index]].
    receipts: Vec<Cbor>,
    /// The ordinals the transition being emitted appended (record field 13).
    step_receipt_ids: Vec<u64>,
    next_iid: u64,
    next_serial: u64,
    escrow_open: bool,
    records: Vec<Rec>,
    trace: Vec<TraceEntry>,
    fatal_reason: Option<Cow<'static, str>>,
    last_sid: u64,
    last_defining: bool,
    last_tag: u64,
    boundaries: Vec<(u64, Acc)>,
    per_class: Vec<(&'static str, u64, u64)>,
    traversals: HashMap<(usize, u64, u64, u64), u64>,
    pending_miss: Option<(Token, u64)>,
    fatal_selected: Option<[u64; 5]>,
    /// §7.2 governed container values, keyed by (static id, instance id).
    containers: HashMap<(u64, u64), containers::Container>,
    /// T166: memoized immutable per-(sid, iid) store entry encodings
    /// `(is_container, entry CBOR bytes)` for `config_p2`'s store segment.
    /// Entries are pure functions of immutable minted values (containers
    /// are clone-on-write, never mutated in place; moves re-key via the
    /// is-container flag check), so cached bytes are bit-identical to
    /// recomputation and P1 is unchanged.
    store_enc: HashMap<(u64, u64), (bool, Vec<u8>)>,
    /// T252: sorted `(sid, iid)` store keys maintained incrementally on every
    /// store insertion (mint / container bind / move re-key), mirroring the
    /// Python artifact's `_store_keys_sorted`; avoids a collect+sort per step.
    store_keys_sorted: Vec<(u64, u64)>,
    /// T252: previous store-segment length, used to preallocate the next
    /// `config_p2` store segment without changing its bytes.
    store_seg_cap: usize,
    /// T166: memoized pool row encodings keyed by the full token field
    /// tuple (state/tier transitions miss and recompute once).
    pool_enc: HashMap<(u64, u64, u64, u64, u64, u64, u64), Vec<u8>>,
    /// qir-enc-4 key-9 callee block streams (§8.2).
    callee_blocks: Vec<Vec<ExecBlock>>,
    callee_sids: Vec<Vec<Vec<Option<u64>>>>,
    /// T115: block-argument static ids per callee block.
    callee_arg_sids: Vec<Vec<Vec<u64>>>,
    /// T127: peak simultaneously live static ids per callee (exact backward
    /// liveness, draft.36.3), checked against the resolved profile's
    /// `f_max` at `OP_CALL` (§8.3 / K6c).
    callee_live: Vec<u64>,
    /// T115: block-argument static ids per entry-stream block.
    arg_sids: Vec<Vec<u64>>,
    callee_bh: Vec<u64>,
    callee_words: Vec<Vec<u64>>,
    /// T149: key-9 declared boundary signatures per callee (§8.2.1),
    /// aligned with `callee_blocks` order.
    callee_arg_sigs: Vec<Vec<BoundSig>>,
    callee_ret_sigs: Vec<Vec<BoundSig>>,
    n_callees: usize,
    /// §8.3 hash-chained frame stack and active frame state.
    stack_root: Vec<u8>,
    frames: Vec<Frame>,
    /// T115: `(static id, instance id)` of the current block instance's bound
    /// arguments, in declared order (P2 component 2's `active_args`).
    active_args: Vec<(u64, u64)>,
}

#[derive(Clone, Debug)]
struct Frame {
    callee: usize,
    ret_pc: (u64, u64),
    ret_prog: usize,
    ret_sid: u64,
    ret_bound: i128,
    reserve: u64,
    charged_at_call: u64,
    parent_root: Vec<u8>,
    /// Caller's `current` (static id -> instance id) before this call.
    saved_current: HashMap<u64, u64>,
    /// T115: caller's block-argument environment before this call.
    saved_active_args: Vec<(u64, u64)>,
}

impl<'a> Machine<'a> {
    #[allow(clippy::too_many_arguments)]
    fn new(
        _envelope: &[u8],
        intent: &Intent,
        stream_words: Vec<u64>,
        d: HashMap<Vec<u8>, Vec<u8>>,
        w_budget: u64,
        profile: &'a Profile,
        b_inject: Option<u64>,
    ) -> Result<Self, String> {
        let max_tag = match intent.enc.as_str() {
            "qir-enc-5" => 37,
            "qir-enc-4" => 31,
            "qir-enc-3" => 29,
            _ => 16,
        };
        let blocks = decode_exec_stream(&words_to_bytes(&stream_words), max_tag, false)?;
        validate_exec_edges(&blocks, blocks.len())?;
        let mut callee_blocks: Vec<Vec<ExecBlock>> = Vec::new();
        let mut callee_sids: Vec<Vec<Vec<Option<u64>>>> = Vec::new();
        let mut callee_arg_sids: Vec<Vec<Vec<u64>>> = Vec::new();
        let mut callee_live: Vec<u64> = Vec::new();
        let mut callee_bh: Vec<u64> = Vec::new();
        let mut callee_ib: Vec<Vec<crate::insn::Block>> = Vec::new();
        let mut callee_words: Vec<Vec<u64>> = Vec::new();
        let mut callee_arg_sigs: Vec<Vec<BoundSig>> = Vec::new();
        let mut callee_ret_sigs: Vec<Vec<BoundSig>> = Vec::new();
        for rec in &intent.callees {
            if let Cbor::Array(f) = rec {
                if let Cbor::Bytes(b) = &f[3] {
                    if b.is_empty() {
                        continue;
                    }
                    let cb = decode_exec_stream(b, max_tag, true)?;
                    validate_exec_edges(&cb, cb.len())?;
                    callee_words.push(words_of(b)?);
                    // T149: parse declared boundary signatures (§8.2.1);
                    // arity is the parsed signature count (container
                    // signatures are variable-length, never bytes/4).
                    let arg_sigs = match &f[1] { Cbor::Bytes(x) => dec_bound_sigs(x)?, _ => Vec::new() };
                    let ret_sigs = match &f[2] { Cbor::Bytes(x) => dec_bound_sigs(x)?, _ => Vec::new() };
                    // Signature agreement (§8.2/T149, extended at T217):
                    // container-bearing and tuple-bearing signature sets
                    // must match block-0 exactly (count and per-position
                    // signature). Pure-scalar legacy callees keep the
                    // pre-T149 tolerance (shipped fixtures declare block-0
                    // arity independently of key-9 argc).
                    if (arg_sigs.iter().any(|s| matches!(s, BoundSig::Container { .. }))
                        || arg_sigs.iter().any(|s| matches!(s, BoundSig::Scalar { rtag: 3, .. })))
                        && cb[0].arg_bnds != arg_sigs
                    {
                        return Err("callee block-0 arg_bnds mismatch (K6a)".to_string());
                    }
                    let arity = arg_sigs.len();
                    let (csids, cargs) = make_sids(&cb, arity, arity);
                    // T127/T177: peak simultaneously live static ids (exact
                    // backward liveness, draft.36.3), folded with the largest
                    // declared block arity so the OP_CALL backstop also covers
                    // non-entry blocks. Mirrors Python's `frame_live_values` /
                    // `callee_live.append`.
                    let live = peak_live_values(&cb, &csids, &cargs)
                        .max(cb.iter().map(|b| b.arg_bnds.len() as u64).max().unwrap_or(0));
                    callee_sids.push(csids);
                    callee_arg_sids.push(cargs);
                    callee_live.push(live);
                    // T118: a key-9 callee stream declares no block count in
                    // the envelope; decode every block, not just block 0.
                    // T180: callee interiors are computed bottom-up after
                    // this loop (descending cid) with in-DP folding.
                    callee_ib.push(insn::decode_stream_to_end(b, true)?);
                    callee_arg_sigs.push(arg_sigs);
                    callee_ret_sigs.push(ret_sigs);
                    callee_blocks.push(cb);
                }
            }
        }
        if blocks.len() as u64 != intent.n_blocks {
            return Err("exec decode block count disagrees with the envelope".to_string());
        }
        // T36(c): static K6a & call-graph validation (docs/qnir_calls.md §8.2).
        // Collect per-callee declared arity (block-0 argc) and ret count.
        // T149: counts come from the parsed §8.2.1 signatures (aligned with
        // `callee_blocks`), never from signature byte lengths.
        let n_cal = callee_blocks.len();
        let callee_arity: Vec<usize> = callee_arg_sigs.iter().map(|s| s.len()).collect();
        let callee_retc: Vec<usize> = callee_ret_sigs.iter().map(|s| s.len()).collect();
        // Static validation across caller + every callee.
        let mut check_calls = |blocks: &[ExecBlock], caller_callee: Option<usize>| -> Result<(), String> {
            for eb in blocks {
                for ins in &eb.insns {
                    if let Exec::Call { callee, argc, retc, .. } = ins.op.as_ref() {
                        let cid = *callee as usize;
                        if cid >= n_cal {
                            return Err(format!("unknown callee_id {} (K6a)", callee));
                        }
                        // T149: strict argc/retc-vs-signature agreement only
                        // when signatures are declared (legacy hand-built
                        // envelopes declare empty signature bytes and keep
                        // the pre-T149 integer-only behavior).
                        if (callee_arity[cid] != 0 && *argc as usize != callee_arity[cid])
                            || (callee_retc[cid] != 0 && *retc as usize != callee_retc[cid])
                        {
                            return Err(format!(
                                "K6a: callee_id {} arity mismatch (argc/retc vs declared signatures)",
                                callee
                            ));
                        }
                        if let Some(i) = caller_callee {
                            // K6a: inside callee i, OP_CALL may only target callee_id > i.
                            if cid <= i {
                                return Err(format!(
                                    "K6a: callee {} calls callee_id {} (must be > {}; no self-call/cycle)",
                                    i, cid, i
                                ));
                            }
                        }

                    }
                }
            }
            Ok(())
        };
        check_calls(&blocks, None)?;
        for (i, cb) in callee_blocks.iter().enumerate() {
            check_calls(cb, Some(i))?;
            // callee.blocks[0] block-argument arity must equal declared argc.
            // (arity recorded in callee_arity; stream already arity-bound.)
            let _ = callee_arity.get(i);
        }
        let bes: Vec<std::collections::BTreeSet<(usize, usize)>> = std::iter::once(&blocks)
            .chain(callee_blocks.iter())
            .map(|bs| back_edge_set(bs))
            .collect();
        let pool: Vec<Token> = intent
            .pool
            .iter()
            .enumerate()
            .map(|(k, &ttype)| Token {
                birth: 0,
                block: 0,
                index: 0,
                serial: k as u64, // serials allocate in declared order (§2.6)
                ttype,
                tier: TIER_S,
                state: STATE_OUTSTANDING,
            })
            .collect();
        // T180: compositional B_hat with callee interiors folded INSIDE
        // the DP at OP_CALL sites, computed bottom-up (descending cid;
        // nested targets have higher ids under K6a). `folded_vec[cid]` is
        // the callee's own DP value (gateway included), exactly the former
        // `callee_bh`: the frame reserve at OP_CALL is unchanged in form.
        // No post-DP flat summation remains; gateway B_hat and the runtime
        // reserve (`bh`) are the same computed value.
        let n_cal = callee_ib.len();
        let mut folded_vec = vec![0u64; n_cal];
        for cid in (0..n_cal).rev() {
            let fold_extra: Vec<u64> = (0..n_cal)
                .map(|j| if j > cid { folded_vec[j].saturating_sub(profile.gateway) } else { 0 })
                .collect();
            let v = if intent.enc == "qir-enc-5" {
                bhat::bhat_scc_fold(&callee_ib[cid], profile, &fold_extra)
            } else {
                bhat::b_hat_fold(&callee_ib[cid], profile, &fold_extra)
            };
            folded_vec[cid] = v.unwrap_or(0);
        }
        let callee_bh = folded_vec.clone();
        let computed_bh = b_inject.or_else(|| {
            let fold_extra: Vec<u64> = folded_vec
                .iter()
                .map(|v| v.saturating_sub(profile.gateway))
                .collect();
            // T115: `None` is an admission refusal (§3.4), never a bound of 0
            // (the pre-T115 `unwrap_or(0)` diverged from the Python artifact).
            if intent.enc == "qir-enc-5" {
                bhat::bhat_scc_fold(&intent.blocks, profile, &fold_extra)
            } else {
                bhat::b_hat_fold(&intent.blocks, profile, &fold_extra)
            }
        });
        Ok(Machine {
            blocks,
            words: stream_words,
            deps: intent.deps.clone(),
            d,
            w_budget,
            profile,
            // the admission bound: the exact surrogate (None = refusal), or
            // the declared injected bound of the F27 fixture mode (test-only
            // validator-defect injection, §4.4) — never a conformance path
            bh: computed_bh,
            versions: [
                intent.sem.clone(),
                intent.enc.clone(),
                intent.prof.clone(),
            ],
            back_edges: bes,
            store: HashMap::new(),
            current: HashMap::new(),
            pool,
            acc: Acc {
                charged: 0,
                reserved: 0,
                refunded: 0,
            },
            clock: 0,
            step: 0,
            halt: (0, 0),
            receipts: Vec::new(),
            step_receipt_ids: Vec::new(),
            next_iid: 0,
            next_serial: intent.pool.len() as u64,
            escrow_open: false,
            records: Vec::new(),
            trace: Vec::new(),
            fatal_reason: None,
            last_sid: 0,
            last_defining: false,
            last_tag: 0,
            boundaries: Vec::new(),
            per_class: Vec::new(),
            traversals: HashMap::new(),
            pending_miss: None,
            fatal_selected: None,
            containers: HashMap::new(),
            store_enc: HashMap::new(),
            store_keys_sorted: Vec::new(),
            store_seg_cap: 0,
            pool_enc: HashMap::new(),
            callee_blocks,
            callee_sids,
            callee_live,
            callee_bh,
            callee_words,
            callee_arg_sigs,
            callee_ret_sigs,
            n_callees: intent.callees.len(),
            stack_root: crate::sha256::sha256(&[0x02]).to_vec(),
            frames: Vec::new(),
            active_args: Vec::new(),
            callee_arg_sids,
            arg_sids: Vec::new(),
        })
    }

    /// The canonical configuration encoding (P2: §2.2's ten components in
    /// the table's order; a value inside CBOR rides as the byte string of
    /// its §2.6 word encoding).
    fn config_p2(&mut self, pc: (u64, u64)) -> Vec<u8> {
        // T166/T252: store/pool segments assembled from memoized per-entry
        // encodings (immutable minted values; container moves re-key and
        // are caught by the is-container flag). Byte-identical to encoding
        // the rebuilt nested Cbor lists: an array segment is its head plus
        // the concatenation of its encoded entries.
        let mut store_seg = Vec::with_capacity(self.store_seg_cap.max(9));
        let mut pool_seg = Vec::new();
        {
            let Machine {
                store_enc,
                pool_enc,
                containers,
                store,
                pool,
                store_keys_sorted,
                ..
            } = self;
            store_seg.extend_from_slice(&cbor::head(4, store_keys_sorted.len() as u64));
            for &key in store_keys_sorted.iter() {
                let (sid, iid) = key;
                let is_cont = containers.contains_key(&key);
                let e = store_enc.entry(key).or_insert_with(|| {
                    let vb = if is_cont {
                        containers[&key].canonical_bytes()
                    } else {
                        enc_value(&store[&key])
                    };
                    let ent = cbor::encode(&Cbor::Array(vec![
                        Cbor::UInt(sid),
                        Cbor::UInt(iid),
                        Cbor::Bytes(vb),
                    ]));
                    (is_cont, ent)
                });
                if e.0 != is_cont {
                    let vb = if is_cont {
                        containers[&key].canonical_bytes()
                    } else {
                        enc_value(&store[&key])
                    };
                    *e = (
                        is_cont,
                        cbor::encode(&Cbor::Array(vec![
                            Cbor::UInt(sid),
                            Cbor::UInt(iid),
                            Cbor::Bytes(vb),
                        ])),
                    );
                }
                store_seg.extend_from_slice(&e.1);
            }
            let mut pool_sorted: Vec<&Token> = pool.iter().collect();
            pool_sorted.sort_by_key(|t| full_id(t));
            pool_seg.extend_from_slice(&cbor::head(4, pool_sorted.len() as u64));
            for t in pool_sorted {
                let fld = (t.birth, t.block, t.index, t.serial, t.ttype, t.tier, t.state);
                let row = pool_enc.entry(fld).or_insert_with(|| {
                    cbor::encode(&Cbor::Array(vec![
                        Cbor::UInt(t.birth),
                        Cbor::UInt(t.block),
                        Cbor::UInt(t.index),
                        Cbor::UInt(t.serial),
                        Cbor::UInt(t.ttype),
                        Cbor::UInt(t.tier),
                        Cbor::UInt(t.state),
                    ]))
                });
                pool_seg.extend_from_slice(row);
            }
        }
        self.store_seg_cap = store_seg.len();
        // T115: component 2 carries the current block instance's bound
        // arguments as `[static id, instance id]` pairs in declared order.
        // Empty (every frozen vector) reproduces the committed bytes exactly.
        let active = Cbor::Array(
            self.active_args
                .iter()
                .map(|(s, i)| Cbor::Array(vec![Cbor::UInt(*s), Cbor::UInt(*i)]))
                .collect(),
        );
        let env_c = if self.frames.is_empty() {
            active // depth 0: canonical active_args
        } else {
            Cbor::Array(vec![
                active,                              // active_args
                Cbor::Bytes(self.stack_root.clone()), // parent_stack_root
            ])
        };
        let mut out = cbor::head(4, 10);
        out.extend_from_slice(&cbor::encode(&Cbor::Array(vec![
            Cbor::UInt(pc.0),
            Cbor::UInt(pc.1),
        ])));
        out.extend_from_slice(&cbor::encode(&env_c));
        out.extend_from_slice(&store_seg);
        out.extend_from_slice(&pool_seg);
        out.extend_from_slice(&cbor::encode(&Cbor::Array(vec![
            Cbor::UInt(self.acc.charged),
            Cbor::UInt(self.acc.reserved),
            Cbor::UInt(self.acc.refunded),
        ])));
        out.extend_from_slice(&cbor::encode(&Cbor::UInt(self.clock)));
        out.extend_from_slice(&cbor::encode(&Cbor::UInt(self.step)));
        out.extend_from_slice(&cbor::encode(&Cbor::Array(vec![
            Cbor::UInt(self.halt.0),
            Cbor::UInt(self.halt.1),
        ])));
        out.extend_from_slice(&cbor::encode(&Cbor::Array(self.receipts.clone())));
        out.extend_from_slice(&cbor::encode(&Cbor::Array(
            self.versions
                .iter()
                .map(|v| Cbor::Text(v.clone()))
                .collect(),
        )));
        out
    }

    /// The P1 state root (draft.32, F-G0-1): the SHA-256 (exact 32 bytes)
    /// of the canonical configuration encoding P2 — the P2 pre-image is
    /// retained in-memory per F15 and never substituted for the digest.
    fn state_root(&mut self, pc: (u64, u64)) -> Vec<u8> {
        sha256(&self.config_p2(pc)).to_vec()
    }

    /// Record field 5: the full canonical bytes of the executed instruction.
    fn decoded_at(&self, blk: usize, idx: usize) -> Vec<u8> {
        let ins = &self.blocks[blk].insns[idx];
        let mut out = Vec::new();
        for k in ins.start..ins.end {
            out.extend_from_slice(&w(self.words[k]));
        }
        out
    }

    fn outstanding_escrow(&self) -> u64 {
        self.acc
            .reserved
            .saturating_sub(self.acc.charged)
            .saturating_sub(self.acc.refunded)
    }

    /// T252: insert a store value and keep `store_keys_sorted` in exact
    /// ascending `(sid, iid)` order (the persistent store never removes keys;
    /// moves may re-key under a new sid while retaining the old key, mirroring
    /// the Python artifact).
    fn store_insert(&mut self, key: (u64, u64), value: Value) {
        if let Err(pos) = self.store_keys_sorted.binary_search(&key) {
            self.store_keys_sorted.insert(pos, key);
        }
        self.store.insert(key, value);
    }

    fn mint(&mut self, sid: u64, value: Value) {
        let iid = self.next_iid;
        self.next_iid += 1;
        self.store_insert((sid, iid), value);
        self.current.insert(sid, iid);
    }

    /// T115: bind an edge's argument refs at target block entry. Every source
    /// value is read before any target argument is minted, so a self-loop
    /// `b -> b` transfers simultaneously rather than clobbering its sources.
    fn bind_edge_args(&mut self, prog: usize, target: u64, args: &[u64]) -> Result<(), FatalErr> {
        // T188: snapshot governed instances BEFORE any mint (simultaneous
        // transfer for self-loops): a container source's immutable body is
        // registered under the target instance below; the source instance
        // is preserved (COW), never invalidated intra-frame.
        let mut governed: Vec<Option<containers::Container>> = Vec::with_capacity(args.len());
        for r in args {
            let iid = self.current.get(r).copied().ok_or_else(|| FatalErr {
                ttype: TT_EXPRESSION_TOO_COMPLEX,
                reason: Cow::Owned(format!("undefined sid {r}")),
            })?;
            governed.push(self.containers.get(&(*r, iid)).cloned());
        }
        let values: Vec<Value> = args
            .iter()
            .map(|r| self.read_value(*r))
            .collect::<Result<Vec<_>, _>>()?;
        let (tbnds, tsids): (Vec<BoundSig>, Vec<u64>) = if prog == 0 {
            let tb = &self.blocks[target as usize];
            (tb.arg_bnds.clone(), self.arg_sids[target as usize].clone())
        } else {
            let tb = &self.callee_blocks[prog - 1][target as usize];
            (tb.arg_bnds.clone(), self.callee_arg_sids[prog - 1][target as usize].clone())
        };
        if values.len() != tbnds.len() || tsids.len() != values.len() {
            return Err(etc_err());
        }
        // T177 runtime backstop: `active_args` must never exceed the
        // profile's `f_max`, for entry and callee blocks alike.
        if tsids.len() as u64 > self.profile.f_max {
            return Err(etc_err());
        }
        // T188: validate every argument before minting any — a container
        // target requires a governed source satisfying the signature; a
        // scalar target rejects a governed source (never passes the opaque
        // handle 0 as scalar zero).
        for ((v, c), sig) in values.iter().zip(governed.iter()).zip(tbnds.iter()) {
            match sig {
                BoundSig::Container { .. } => {
                    let c = c.as_ref().ok_or_else(etc_err)?;
                    Self::check_container_sig(c, sig)?;
                }
                BoundSig::Scalar { .. } => {
                    if c.is_some() {
                        return Err(etc_err());
                    }
                    check_arg_value(v, sig)?;
                }
            }
        }
        self.active_args.clear();
        for (i, v) in values.into_iter().enumerate() {
            let sid = tsids[i];
            self.mint(sid, v);
            let iid = self.current[&sid];
            if let Some(c) = governed[i].take() {
                self.containers.insert((sid, iid), c);
            }
            self.active_args.push((sid, iid));
        }
        Ok(())
    }

    fn read_value(&self, sid: u64) -> Result<Value, FatalErr> {
        let iid = self.current.get(&sid).copied().ok_or_else(|| FatalErr {
            ttype: TT_EXPRESSION_TOO_COMPLEX,
            reason: Cow::Owned(format!("undefined sid {sid}")),
        })?;
        self.store.get(&(sid, iid)).cloned().ok_or_else(|| FatalErr {
            ttype: TT_EXPRESSION_TOO_COMPLEX,
            reason: Cow::Owned(format!("undefined sid {sid}")),
        })
    }

    fn birth_token(&mut self, ttype: u64, pc: (u64, u64), birth_step: u64, tier: u64) -> Token {
        let t = Token {
            birth: birth_step,
            block: pc.0,
            index: pc.1,
            serial: self.next_serial,
            ttype,
            tier,
            state: STATE_OUTSTANDING,
        };
        self.next_serial += 1;
        self.pool.push(t.clone());
        t
    }

    /// Consumes the pending CLOAD-miss token when its fallback block
    /// completes (§2.5); the consuming transition's events carry the trace.
    fn consume_pending_miss(&mut self, prog: usize, blk: usize, idx: usize, events: &mut Vec<(u64, [u64; 5])>) {
        let pm = self.pending_miss.clone();
        if let Some((tok, fb)) = pm {
            // T121: resolve the fallback block's length from the active
            // frame, matching the Python run loop (`blocks` selected at
            // qnir_ref.py:1391–1394). The entry block list has a different
            // length inside a callee and must not be indexed by a callee id.
            let len = if prog == 0 {
                self.blocks[blk].insns.len()
            } else {
                self.callee_blocks[prog - 1][blk].insns.len()
            };
            if fb as usize == blk && idx == len - 1 {
                let id = full_id(&tok);
                if let Some(pt) = self.pool.iter_mut().find(|p| full_id(p) == id) {
                    pt.state = STATE_CONSUMED;
                    events.push((2, tid(pt)));
                }
                self.pending_miss = None;
            }
        }
    }

    fn run(mut self) -> Result<RunOutcome, String> {
        if self.bh.is_none() || self.w_budget < self.bh.unwrap() {
            // admission refusal (§3.4): `None` (no certified bound / pre-DP
            // gate exceeded) or budget below the bound — the single rejection
            // transition, zero postings, escrow never opened
            let pre = self.state_root((0, 0));
            let decoded = self.decoded_at(0, 0);
            self.fatal_reason = Some(Cow::Borrowed("admission refused: B_hat > W_budget"));
            let outcome = self.fatal(TT_EXPRESSION_TOO_COMPLEX, (0, 0), decoded, pre);
            return Ok(self.pack(outcome));
        }
        // static value ids are dense over the Intent's value-defining
        // instructions in block-then-index scan order (§2.6, P10)
        let (sids, arg_sids) = make_sids(&self.blocks, self.n_callees, 0);
        self.arg_sids = arg_sids;
        let mut prog: usize = 0usize;
        let mut pc: (u64, u64) = (0, 0);
        let mut pre = self.state_root(pc);
        loop {
            let blk = pc.0 as usize;
            let idx = pc.1 as usize;
            let (start, end, cur_sid, op) = if prog == 0 {
                let ins = &self.blocks[blk].insns[idx];
                (ins.start, ins.end, sids[blk][idx], Rc::clone(&ins.op))
            } else {
                let ins = &self.callee_blocks[prog - 1][blk].insns[idx];
                (ins.start, ins.end, self.callee_sids[prog - 1][blk][idx], Rc::clone(&ins.op))
            };
            let decoded = if prog == 0 {
                self.decoded_at(blk, idx)
            } else {
                words_to_bytes(&self.callee_words[prog - 1][start..end])
            };
            let tag = words_of(&decoded)?[0];
            let c = match op.as_ref() {
                Exec::Hash { b_bnd, .. } => bhat::hash_charge(*b_bnd),
                _ => bhat::charge_of(self.profile, tag),
            };
            let mut events: Vec<(u64, [u64; 5])> = Vec::new();
            let mut io_ids: Vec<Vec<u8>> = Vec::new();
            let mut gateway = 0u64;
            // T179: a trip-ceiling latch rejection is the typed cause when
            // both it and the fuel pre-check would fire on an edge
            // instruction — the maximal-prefix bound prices every preceding
            // transition, so the latch attempt is reported as
            // "trip ceiling exceeded", not fuel exhaustion.
            if self.escrow_open {
                let ceiling_hit = match op.as_ref() {
                    Exec::Jmp { target, .. } => self.check_ceiling(prog, pc, *target, 0).is_err(),
                    Exec::Br { cc, cond, t, f, .. } => {
                        match self.ref_int(*cond) {
                            Ok(r) => {
                                let take_true = match cc {
                                    0 => r == -1,
                                    1 => r <= 0,
                                    2 => r == 0,
                                    3 => r != 0,
                                    4 => r == 1,
                                    _ => r >= 0,
                                };
                                let (tgt, slot) = if take_true { (*t, 1u64) } else { (*f, 0u64) };
                                self.check_ceiling(prog, pc, tgt, slot).is_err()
                            }
                            Err(_) => false,
                        }
                    }
                    _ => false,
                };
                if ceiling_hit {
                    self.fatal_reason = Some(Cow::Borrowed("trip ceiling exceeded"));
                    let outcome = self.fatal(TT_EXPRESSION_TOO_COMPLEX, pc, decoded, pre);
                    return Ok(self.pack(outcome));
                }
            }
            if self.escrow_open && self.outstanding_escrow() < c {
                // fuel backstop (§3.4): after admission, defense in depth
                self.fatal_reason = Some(Cow::Borrowed("fuel exhausted"));
                let outcome = self.fatal(TT_EXPRESSION_TOO_COMPLEX, pc, decoded, pre);
                return Ok(self.pack(outcome));
            }
            self.last_tag = tag;
            self.last_defining = matches!(
                op.as_ref(),
                Exec::Const { .. } | Exec::Cload { .. } | Exec::Tuple { .. }
                    | Exec::Field { .. } | Exec::Arith { .. } | Exec::Cmp { .. }
                    | Exec::Obs { .. } | Exec::ArrNew { .. } | Exec::ArrSet { .. }
                    | Exec::ArrBatch { .. } | Exec::ArrLen { .. } | Exec::ArrGet { .. }
                    | Exec::ArrRoot { .. } | Exec::TblNew { .. } | Exec::TblSet { .. }
                    | Exec::TblBatch { .. } | Exec::TblLen { .. } | Exec::TblGet { .. }
                    | Exec::TblAt { .. } | Exec::TblRoot { .. } | Exec::Call { .. }
                    | Exec::Bitwise { .. } | Exec::Hash { .. }
            );
            self.last_sid = if self.last_defining {
                cur_sid.unwrap_or(0)
            } else {
                0
            };
            let transfer =
                match {
                    self.step_receipt_ids.clear();
                    self.dispatch(op.as_ref(), pc, prog, &mut events, &mut io_ids, cur_sid)
                } {
                    Ok(t) => t,
                    Err(f) => {
                        // the raised type names the declared rejection surface
                        self.fatal_reason = Some(f.reason);
                        let outcome = self.fatal(f.ttype, pc, decoded, pre);
                        return Ok(self.pack(outcome));
                    }
                };
            let out_summary = if self.last_defining {
                if self.last_tag == crate::insn::OP_CALL {
                    "call".to_string()
                } else if let Ok(c) = self.container_at(self.last_sid) {
                    format!("container(subtype={},len={},cap={})", c.subtype, c.len(), c.cap_bnd)
                } else {
                    // T197 (A4): non-int / undefined results render "none",
                    // matching Python `_out_summary`; never coerce to 0.
                    match self.ref_int(self.last_sid) {
                        Ok(v) => format!("{}", v),
                        Err(_) => "none".to_string(),
                    }
                }
            } else {
                "none".to_string()
            };
            let transfer = transfer.unwrap_or(Transfer::Fall);
            if !self.escrow_open {
                // §3.3: the reserve is opened once, by the execution's
                // first COMPLETED transition (§3.4: on a pass the
                // transition completes normally and opens the escrow) — a
                // typed rejection at the first attempted transition never
                // opens it
                self.escrow_open = true;
                self.acc.reserved += self.bh.unwrap(); // reserve B(P) in full (§3.3)
                gateway = self.profile.gateway;
            }
            let post_charge = gateway + c;
            self.acc.charged += post_charge;
            per_class_add(&mut self.per_class, class_of(tag), c);
            if gateway > 0 {
                per_class_add(&mut self.per_class, "gateway", gateway);
            }
            self.step += 1;
            self.clock += 1; // one tick per transition (§2.2)
            if matches!(transfer, Transfer::Halt) {
                // fallback-block completion consumption precedes terminalization
                self.consume_pending_miss(prog, blk, idx, &mut events);
                let outcome = self.terminalize(&mut events);
                self.halt = (1, outcome);
                let refund = self.outstanding_escrow();
                if refund > 0 {
                    self.acc.refunded += refund;
                }
                let post = self.state_root(pc);
                let rids = std::mem::take(&mut self.step_receipt_ids);
                self.records.push(Rec {
                    pc,
                    decoded,
                    io_ids: io_ids.clone(),
                    pre: pre.clone(),
                    post: post.clone(),
                    charged: post_charge,
                    refunded: refund,
                    step: self.step,
                    clock: self.clock,
                    events: events.clone(),
                    receipt_ids: rids.clone(),
                });
                self.trace.push(TraceEntry {
                    step: self.step,
                    prog,
                    pc,
                    tag: self.last_tag,
                    io_ids: io_ids.clone(),
                    out: out_summary.clone(),
                    charged: post_charge,
                    refunded: refund,
                    events: events.clone(),
                    receipt_ids: rids,
                    pre: pre.clone(),
                    post: post.clone(),
                });
                self.boundaries.push((self.step, self.acc));
                return Ok(self.pack(outcome));
            }
            // successful completion of the fallback block (its terminator fired)
            self.consume_pending_miss(prog, blk, idx, &mut events);
            let post = self.state_root(pc);
            let rids = std::mem::take(&mut self.step_receipt_ids);
            self.records.push(Rec {
                pc,
                decoded,
                io_ids: io_ids.clone(),
                pre: pre.clone(),
                post: post.clone(),
                charged: post_charge,
                refunded: 0,
                step: self.step,
                clock: self.clock,
                events: events.clone(),
                receipt_ids: rids.clone(),
            });
            self.trace.push(TraceEntry {
                step: self.step,
                prog,
                pc,
                tag: self.last_tag,
                io_ids: io_ids.clone(),
                out: out_summary.clone(),
                charged: post_charge,
                refunded: 0,
                events: events.clone(),
                receipt_ids: rids,
                pre: pre.clone(),
                post: post.clone(),
            });
            self.boundaries.push((self.step, self.acc));
            pre = post;
            match transfer {
                Transfer::Miss(tok, fb) => {
                    self.pending_miss = Some((tok, fb));
                    self.active_args.clear();
                    pc = (fb, 0);
                }
                Transfer::Call { callee, .. } => {
                    prog = callee + 1;
                    pc = (0, 0);
                }
                Transfer::Ret { val } => {
                    if let Some(f) = self.frames.pop() {
                        let used = self.acc.charged.saturating_sub(f.charged_at_call);
                        let residue = f.reserve.saturating_sub(used + 6);
                        let _ = residue; // transition-local residue, not a second escrow refund
                        self.stack_root = f.parent_root.clone();
                        // Restore the suspended caller's instance context
                        // before binding the returned value into ret_sid.
                        self.current = f.saved_current;
                        self.active_args = f.saved_active_args;
                        if val <= f.ret_bound {
                            self.mint(f.ret_sid, Value::int(val));
                        }
                        prog = f.ret_prog;
                        pc = (f.ret_pc.0, f.ret_pc.1 + 1);
                    }
                }
                Transfer::RetValue { val } => {
                    if let Some(f) = self.frames.pop() {
                        let used = self.acc.charged.saturating_sub(f.charged_at_call);
                        let residue = f.reserve.saturating_sub(used + 6);
                        let _ = residue;
                        self.stack_root = f.parent_root.clone();
                        self.current = f.saved_current;
                        self.active_args = f.saved_active_args;
                        self.mint(f.ret_sid, val);
                        prog = f.ret_prog;
                        pc = (f.ret_pc.0, f.ret_pc.1 + 1);
                    }
                }
                Transfer::RetContainer { from_sid, iid } => {
                    if let Some(f) = self.frames.pop() {
                        let used = self.acc.charged.saturating_sub(f.charged_at_call);
                        let residue = f.reserve.saturating_sub(used + 6);
                        let _ = residue;
                        self.stack_root = f.parent_root.clone();
                        self.current = f.saved_current;
                        self.active_args = f.saved_active_args;
                        // T149: move the returned instance back under the
                        // caller's destination sid (ownership transfers).
                        if let Some(c) = self.containers.remove(&(from_sid, iid)) {
                            self.containers.insert((f.ret_sid, iid), c);
                        }
                        self.store_insert((f.ret_sid, iid), Value::int(0));
                        self.current.insert(f.ret_sid, iid);
                        prog = f.ret_prog;
                        pc = (f.ret_pc.0, f.ret_pc.1 + 1);
                    }
                }
                Transfer::To { target, .. } => pc = (target, 0),
                Transfer::Fall => pc = (blk as u64, idx as u64 + 1),
                Transfer::Halt => unreachable!(),
            }
        }
    }

    /// T149 (§8.2.1): a moved container instance must satisfy its declared
    /// boundary signature: subtype equal, instance capacity within the
    /// declared cap, element bound within the declared element bound
    /// (table: value bound, plus every key within the declared key bound).
    fn check_container_sig(c: &containers::Container, sig: &BoundSig) -> Result<(), FatalErr> {
        let BoundSig::Container { subtype, cap, bounds } = sig else {
            return Err(etc_err());
        };
        if c.subtype != *subtype || c.cap_bnd > *cap {
            return Err(etc_err());
        }
        if *subtype == containers::ARRAY_RRB16 {
            if c.elem_bnd > bounds[0] {
                return Err(etc_err());
            }
        // T202: pairs are strictly ascending by construction at every
        // mutator (set_index append, set_key/batch binary insertion), so
        // the maximum key is the tail element — O(1), no extra metadata.
        } else if c.elem_bnd > bounds[1] || c.pairs().last().map(|p| p.0 > bounds[0]).unwrap_or(false) {
            return Err(etc_err());
        }
        Ok(())
    }

    fn container_at(&self, sid: u64) -> Result<&containers::Container, FatalErr> {
        let iid = self.current.get(&sid).copied().ok_or_else(|| FatalErr {
            ttype: TT_EXPRESSION_TOO_COMPLEX,
            reason: Cow::Owned(format!("undefined sid {sid}")),
        })?;
        self.containers.get(&(sid, iid)).ok_or_else(|| FatalErr {
            ttype: TT_EXPRESSION_TOO_COMPLEX,
            reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX"),
        })
    }

    /// COW: bind a new container version in the dynamic value store (§2.4).
    fn put_container(&mut self, sid: u64, c: containers::Container) {
        let iid = self.next_iid;
        self.next_iid += 1;
        self.containers.insert((sid, iid), c);
        self.store_insert((sid, iid), Value::int(0)); // opaque handle, same instance
        self.current.insert(sid, iid);
    }

    fn ref_int(&self, sid: u64) -> Result<i128, FatalErr> {
        let iid = self.current.get(&sid).copied().ok_or_else(|| FatalErr {
            ttype: TT_EXPRESSION_TOO_COMPLEX,
            reason: Cow::Owned(format!("undefined sid {sid}")),
        })?;
        let v = self.store.get(&(sid, iid)).ok_or_else(|| FatalErr {
            ttype: TT_EXPRESSION_TOO_COMPLEX,
            reason: Cow::Owned(format!("undefined sid {sid}")),
        })?;
        value_as_i128(v, "reference").map_err(|_| FatalErr {
            ttype: TT_EXPRESSION_TOO_COMPLEX,
            reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX"),
        })
    }

    fn dispatch(
        &mut self,
        op: &Exec,
        pc: (u64, u64),
        prog: usize,
        events: &mut Vec<(u64, [u64; 5])>,
        io_ids: &mut Vec<Vec<u8>>,
        cur_sid: Option<u64>,
    ) -> Result<Option<Transfer>, FatalErr> {
        let etc = || FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX") };
        match op {
            Exec::Const { imm, bound } => {
                let sid = cur_sid.unwrap();
                match value_as_i128(imm, "immediate") {
                    Ok(v) => {
                        if v > *bound {
                            return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("val > bound") });
                        }
                        self.mint(sid, Value::int(v));
                    }
                    Err(_) => {
                        // P13(c) (expansion increment 3): a zoom literal's
                        // declared INT_POS upper bound constrains the
                        // normalized exponent (the pair's range-bearing
                        // component); a tuple literal's bound word is
                        // present and vacuous (no INT_POS quantity to
                        // compare)
                        match imm {
                            Value::Zoom(_, z) => {
                                if *z > *bound {
                                    return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("val > bound") });
                                }
                            }
                            Value::Tuple(_) => {}
                            // T91: over-magnitude INT immediate -> typed fatal.
                            Value::Int { .. } => return Err(etc()),
                        }
                        self.mint(sid, imm.clone());
                    }
                }
                Ok(None)
            }
            Exec::Tuple { fields, refs } => {
                // §2.3's TUPLE row: binds the canonical tuple value over the
                // components to a fresh instance; any component exceeding its
                // declared bound fires the typed rejection before dispatch
                // (under P13(c)'s bound reading the check compares integer
                // components against their INT_POS bounds — a TUPLE-typed
                // field's bound is present and vacuous)
                let comps: Vec<Value> = refs.iter().map(|r| self.read_value(*r)).collect::<Result<Vec<_>, _>>()?;
                for ((rtag, b), v) in fields.iter().zip(comps.iter()) {
                    if *rtag == 1 {
                        if let Value::Int { neg, mag } = v {
                            let mut m: u128 = 0;
                            for word in mag {
                                m = (m << 64) | *word as u128;
                            }
                            let vi = m as i128;
                            let vi = if *neg { -vi } else { vi };
                            if vi > *b {
                                return Err(etc());
                            }
                        }
                    }
                }
                let sid = cur_sid.unwrap();
                self.mint(sid, Value::Tuple(comps));
                Ok(None)
            }
            Exec::Field { a, idx } => {
                // §2.3's FIELD row: binds the i-th component's canonical
                // value to a fresh instance; no run-time rejection —
                // postulate (v) excludes arity and type mismatches at Intent
                // formation
                let v = self.read_value(*a)?;
                // T91: OOB index / non-tuple operand -> typed fatal.
                let comp = match &v {
                    Value::Tuple(fs) => fs.get(*idx as usize).cloned().ok_or_else(|| etc())?,
                    _ => return Err(etc()),
                };
                let sid = cur_sid.unwrap();
                self.mint(sid, comp);
                Ok(None)
            }
            Exec::Cload { addr, fallback, bound } => {
                let addr_bytes = self.deps[*addr as usize].clone();
                io_ids.push(addr_bytes.clone());
                if let Some(vb) = self.d.get(&addr_bytes) {
                    let ws = words_of(vb).map_err(|_| etc())?;
                    let mut r = WordReader::new(&ws);
                    let v = dec_value(&mut r).map_err(|_| etc())?;
                    let vi = value_as_i128(&v, "dependency value").map_err(|_| etc())?;
                    if vi > *bound {
                        return Err(etc());
                    }
                    let sid = cur_sid.unwrap();
                    self.mint(sid, v);
                    Ok(None)
                } else {
                    self.check_ceiling(prog, pc, *fallback, 0)?;
                    if self.back_edges[prog].contains(&(pc.0 as usize, *fallback as usize)) {
                        *self.traversals.entry((prog, pc.0, pc.1, 0)).or_insert(0) += 1;
                    }
                    // §2.5: the miss status token; the declared Tier O rides
                    // the token's tier word (P6)
                    let tok = self.birth_token(TT_STATUS_LOOKUP_MISS, pc, self.step + 1, TIER_O);
                    events.push((1, tid(&tok)));
                    Ok(Some(Transfer::Miss(tok, *fallback)))
                }
            }
            Exec::Arith { tag, a, b, bound } => {
                let sid = cur_sid.unwrap();
                if *tag == 8 {
                    // §2.3's division rule: the zero divisor births the
                    // domain error; the quotient truncates toward zero
                    let y = self.ref_int(*b)?;
                    if y == 0 {
                        return Err(FatalErr { ttype: TT_STATUS_DOMAIN_ERROR, reason: Cow::Borrowed("DIV by zero") });
                    }
                    let x = self.ref_int(*a)?;
                    let q = x.checked_div(y).ok_or_else(|| etc())?;
                    if q > *bound {
                        return Err(etc());
                    }
                    self.mint(sid, Value::int(q));
                    return Ok(None);
                }
                if *tag == 9 {
                    // §2.3's remainder rule: the zero divisor births the
                    // domain error; the committed remainder is non-negative
                    let y = self.ref_int(*b)?;
                    if y == 0 {
                        return Err(FatalErr { ttype: TT_STATUS_DOMAIN_ERROR, reason: Cow::Borrowed("MOD by zero") });
                    }
                    let x = self.ref_int(*a)?;
                    // T91: checked_rem+checked_abs covers i128::MIN % -1.
                    let r = x.checked_rem(y).and_then(|r| r.checked_abs()).ok_or_else(|| etc())?;
                    if r > *bound {
                        return Err(etc());
                    }
                    self.mint(sid, Value::int(r));
                    return Ok(None);
                }
                let (x, y) = (self.ref_int(*a)?, self.ref_int(*b)?);
                // §2.3's arithmetic definitions: ADD sums, SUB subtracts,
                // MUL multiplies. (The seed exercises only ADD; the
                // derivation tool's SUB/MUL aliases were seed-harmless —
                // the interpreter follows the committed rule text.)
                let r = match tag {
                    5 => x.checked_add(y),
                    6 => x.checked_sub(y),
                    7 => x.checked_mul(y),
                    _ => unreachable!(),
                };
                let r = match r {
                    Some(v) => v,
                    None => return Err(etc()),
                };
                if r > *bound {
                    return Err(etc());
                }
                let sid = cur_sid.unwrap();
                self.mint(sid, Value::int(r));
                Ok(None)
            }
            Exec::Cmp { a, b } => {
                let (x, y) = (self.read_value(*a)?, self.read_value(*b)?);
                if matches!(x, Value::Zoom(_, _)) || matches!(y, Value::Zoom(_, _)) {
                    // P13(b) (expansion increment 3): the CMP row's
                    // pre-dispatch declared-range check over each
                    // zoom-carrying operand
                    for v in [&x, &y] {
                        if let Value::Zoom(m, z) = v {
                            if !(ZOOM_EXP_LO <= *z
                                && *z <= ZOOM_EXP_HI
                                && 0 <= *m
                                && *m < ZOOM_MAN_HI)
                            {
                                return Err(etc());
                            }
                        }
                    }
                    let r = cmp_under_n(&x, &y)?;
                    let sid = cur_sid.unwrap();
                    self.mint(sid, Value::int(r));
                    return Ok(None);
                }
                let (xi, yi) = (self.ref_int(*a)?, self.ref_int(*b)?);
                let r = if xi < yi {
                    -1
                } else if xi > yi {
                    1
                } else {
                    0
                };
                let sid = cur_sid.unwrap();
                self.mint(sid, Value::int(r));
                Ok(None)
            }
            Exec::Br { cc, cond, t, t_args, f, f_args } => {
                let r = self.ref_int(*cond)?;
                let take_true = match cc {
                    0 => r == -1, // LT
                    1 => r <= 0,  // LE
                    2 => r == 0,  // EQ
                    3 => r != 0,  // NE
                    4 => r == 1,  // GT
                    5 => r >= 0,  // GE
                    _ => unreachable!(),
                };
                let (tgt, args) = if take_true { (*t, t_args.clone()) } else { (*f, f_args.clone()) };
                let slot = if take_true { 1u64 } else { 0u64 };
                self.check_ceiling(prog, pc, tgt, slot)?;
                *self.traversals.entry((prog, pc.0, pc.1, slot)).or_insert(0) += 1;
                self.bind_edge_args(prog, tgt, &args)?;
                Ok(Some(Transfer::To { target: tgt, args }))
            }
            Exec::Jmp { target, args } => {
                self.check_ceiling(prog, pc, *target, 0)?;
                *self.traversals.entry((prog, pc.0, pc.1, 0)).or_insert(0) += 1;
                self.bind_edge_args(prog, *target, args)?;
                Ok(Some(Transfer::To { target: *target, args: args.clone() }))
            }
            Exec::Obs { ttype } => {
                let present = self
                    .pool
                    .iter()
                    .any(|t| t.ttype == *ttype && t.state == STATE_OUTSTANDING);
                let sid = cur_sid.unwrap();
                self.mint(sid, Value::int(if present { 1 } else { 0 }));
                Ok(None)
            }
            Exec::Promote => {
                // §2.5's consume rule: the earliest-birth outstanding NER
                let ners: Vec<(u64, u64, u64, u64, u64)> = self
                    .pool
                    .iter()
                    .filter(|t| {
                        t.ttype == TT_STATUS_NEG_EVEN_ROOT && t.state == STATE_OUTSTANDING
                    })
                    .map(full_id)
                    .collect();
                if let Some(sel) = ners.iter().copied().min() {
                    if let Some(pt) = self.pool.iter_mut().find(|t| full_id(t) == sel) {
                        pt.state = STATE_CONSUMED;
                        events.push((2, tid(pt)));
                    }
                }
                Ok(None)
            }
            Exec::Emit { kind, refs } => {
                // §2.3's EMIT row + P13(d): the witness record — (the
                // declared kind, the cited values' current-instance canonical
                // encodings, the emission position) — appends to the
                // receipt-order queue; the ordinal (P7) rides the entry and
                // field 13 cites it
                let encs: Vec<Cbor> = refs
                    .iter()
                    .map(|r| Ok(Cbor::Bytes(enc_value(&self.read_value(*r)?))))
                    .collect::<Result<Vec<_>, FatalErr>>()?;
                let ordn = self.receipts.len() as u64;
                self.receipts.push(Cbor::Array(vec![
                    Cbor::UInt(ordn),
                    Cbor::UInt(*kind),
                    Cbor::Array(encs),
                    Cbor::Array(vec![Cbor::UInt(pc.0), Cbor::UInt(pc.1)]),
                ]));
                self.step_receipt_ids.push(ordn);
                Ok(None)
            }
            Exec::ArrNew { cap, elem } => {
                let c = containers::Container::new(containers::ARRAY_RRB16, *cap, *elem)
                    .map_err(|e| FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Owned(e) })?;
                self.put_container(cur_sid.unwrap_or(0), c);
                Ok(None)
            }
            Exec::TblNew { cap, elem } => {
                let c = containers::Container::new(containers::TABLE_MBTREE16, *cap, *elem)
                    .map_err(|e| FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Owned(e) })?;
                self.put_container(cur_sid.unwrap_or(0), c);
                Ok(None)
            }
            Exec::ArrLen { a, bound } | Exec::TblLen { a, bound } => {
                let c = self.container_at(*a).cloned()?;
                if c.len() as i128 > *bound {
                    return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX") });
                }
                let sid = cur_sid.unwrap_or(0);
                self.mint(sid, Value::int(c.len() as i128));
                Ok(None)
            }
            Exec::ArrGet { a, idx, bound } => {
                let i = self.ref_int(*idx)?;
                let c = self.container_at(*a).cloned()?;
                let v = c.get_index(i).map_err(|e| FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Owned(e) })?;
                if v > *bound {
                    return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("val > bound") });
                }
                let sid = cur_sid.unwrap_or(0);
                self.mint(sid, Value::int(v));
                Ok(None)
            }
            Exec::TblAt { a, rank, kbound: _, vbound } => {
                let r = self.ref_int(*rank)?;
                let c = self.container_at(*a).cloned()?;
                let (_, v) = c.at(r).map_err(|e| FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Owned(e) })?;
                if v > *vbound {
                    return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX") });
                }
                let sid = cur_sid.unwrap_or(0);
                self.mint(sid, Value::int(v));
                Ok(None)
            }
            Exec::ArrSet { a, idx, val } | Exec::TblSet { a, key: idx, val } => {
                let i = self.ref_int(*idx)?;
                let v = self.ref_int(*val)?;
                let c = self.container_at(*a).cloned()?;
                let next = if matches!(op, Exec::ArrSet { .. }) {
                    c.set_index(i, v)
                } else {
                    c.set_key(i as u64, v)
                }
                .map_err(|e| FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Owned(e) })?;
                let sid = cur_sid.unwrap_or(0);
                self.put_container(sid, next);
                Ok(None)
            }
            Exec::TblGet { a, key, fallback, bound } => {
                let k = self.ref_int(*key)? as u64;
                let c = self.container_at(*a).cloned()?;
                if let Some(v) = c.get_key(k) {
                    if v > *bound {
                        return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX") });
                    }
                    let sid = cur_sid.unwrap_or(0);
                    self.mint(sid, Value::int(v));
                    return Ok(None);
                }
                // miss: F25 trip-ceiling site (src_blk, src_idx, 0)
                self.check_ceiling(prog, pc, *fallback, 0)?;
                let tok = self.birth_token(TT_STATUS_LOOKUP_MISS, pc, self.step + 1, TIER_O);
                events.push((1, tid(&tok)));
                _ = io_ids;
                Ok(Some(Transfer::Miss(tok, *fallback)))
            }
            Exec::ArrBatch { a, batch, cnt } | Exec::TblBatch { a, batch, cnt } => {
                let c = self.container_at(*a).cloned()?;
                let bv = self.read_value(*batch)?;
                let pairs = match &bv {
                    Value::Tuple(fs) => fs,
                    _ => return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX") }),
                };
                if pairs.len() as u64 != *cnt {
                    return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX") });
                }
                let mut items: Vec<(u64, i128)> = Vec::with_capacity(pairs.len());
                for p in pairs {
                    let kv = match p {
                        Value::Tuple(kv) if kv.len() == 2 => kv,
                        _ => return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX") }),
                    };
                    let k = value_as_i128(&kv[0], "batch key").map_err(|e| FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Owned(e) })?;
                    let v = value_as_i128(&kv[1], "batch val").map_err(|e| FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Owned(e) })?;
                    items.push((k as u64, v));
                }
                let next = c.batch(&items).map_err(|e| FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Owned(e) })?;
                let sid = cur_sid.unwrap_or(0);
                self.put_container(sid, next);
                Ok(None)
            }
            Exec::ArrRoot { a } | Exec::TblRoot { a } => {
                let c = self.container_at(*a).cloned()?;
                let d = c.root();
                let mut fields = Vec::new();
                for w in d {
                    fields.push(Value::int(w as i128));
                }
                let sid = cur_sid.unwrap_or(0);
                self.mint(sid, Value::Tuple(fields));
                Ok(None)
            }
            Exec::Call { callee, argc, args, retc: _, rets } => {
                let depth = self.frames.len() as u64;
                if depth >= 8 || *callee as usize >= self.callee_blocks.len() {
                    return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX") });
                }
                let cid = *callee as usize;
                // T127: enforce the resolved profile's declared `f_max` over
                // the callee's peak simultaneously live count (and `argc`).
                // The static `--eval-cbor` gate applies the same ceiling; this
                // is the runtime backstop for direct interpreter entry.
                if *argc > self.profile.f_max
                    || self.callee_live.get(cid).copied().unwrap_or(u64::MAX) > self.profile.f_max
                {
                    return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX") });
                }
                // T222 (§8.4 as amended at draft.36.13): the frame reserve
                // is the callee's maximal-prefix DP value V_callee(entry)
                // excluding the gateway — already inclusive of
                // charge(OP_RET) on exit-dominated prefixes and exclusive
                // of it on pruned-latch prefixes; no separate +6 adder.
                let reserve = self.callee_bh[cid].saturating_sub(self.profile.gateway);
                let parent_root = self.stack_root.clone();
                let suspended = self.config_p2(pc);
                let mut pre = vec![0x30u8];
                pre.extend_from_slice(&parent_root);
                pre.extend_from_slice(&suspended);
                self.stack_root = crate::sha256::sha256(&pre).to_vec();
                // The sub-budget is transition-local: it is not added to the
                // outer escrow; only its residue is refunded at OP_RET.
                // Read every argument from the caller's instance context
                // before replacing it; callee ids 0..argc-1 may collide with
                // live caller sids (docs/qnir_calls.md §8.2). T149: container
                // arguments move (§8.2.1) — resolve the caller's live
                // instance, check it against the declared signature, then
                // invalidate the caller sid in the suspended context so
                // post-call access (or a duplicate pass) fails.
                let arg_sigs = self.callee_arg_sigs[cid].clone();
                let mut scalar_vals: Vec<Option<Value>> = Vec::with_capacity(args.len());
                let mut moves: Vec<(u64, u64, u64)> = Vec::new(); // (caller sid, iid, callee sid)
                for (i, a) in args.iter().enumerate() {
                    match arg_sigs.get(i) {
                        Some(sig @ BoundSig::Container { .. }) => {
                            if moves.iter().any(|(cs, _, _)| cs == a) {
                                return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX") });
                            }
                            let iid = self.current.get(a).copied().ok_or_else(|| FatalErr {
                                ttype: TT_EXPRESSION_TOO_COMPLEX,
                                reason: Cow::Owned(format!("undefined sid {a}")),
                            })?;
                            let c = self.containers.get(&(*a, iid)).ok_or_else(|| FatalErr {
                                ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX"),
                            })?;
                            Self::check_container_sig(c, sig)?;
                            moves.push((*a, iid, i as u64));
                            scalar_vals.push(None);
                        }
                        // T199 (§8.2.1): rtag=3 tuple arguments bind the
                        // tuple value (validated like intra-frame edges);
                        // rtag=1 keeps the legacy ref_int discipline;
                        // any other scalar rtag (zoom=4, container-form=5)
                        // rejects at the boundary.
                        Some(sig @ BoundSig::Scalar { rtag: 3, .. }) => {
                            let v = self.read_value(*a)?;
                            check_arg_value(&v, sig)?;
                            scalar_vals.push(Some(v));
                        }
                        Some(BoundSig::Scalar { rtag: 1, .. }) | None => {
                            scalar_vals.push(Some(Value::int(self.ref_int(*a)?)));
                        }
                        Some(BoundSig::Scalar { .. }) => {
                            return Err(etc_err());
                        }
                    }
                }
                let mut saved_current = std::mem::take(&mut self.current);
                for (csid, _, _) in &moves {
                    saved_current.remove(csid);
                }
                for (i, v) in scalar_vals.into_iter().enumerate() {
                    if let Some(v) = v {
                        self.mint(i as u64, v); // callee block-argument ids 0..argc-1
                    }
                }
                for (csid, iid, callee_sid) in moves {
                    if let Some(c) = self.containers.remove(&(csid, iid)) {
                        self.containers.insert((callee_sid, iid), c);
                    }
                    self.store_insert((callee_sid, iid), Value::int(0));
                    self.current.insert(callee_sid, iid);
                }
                let ret_sid = cur_sid.unwrap_or(0);
                let ret_bound = match rets.first() {
                    Some(BoundSig::Scalar { bound, .. }) => *bound,
                    _ => 0,
                };
                self.frames.push(Frame {
                    callee: cid,
                    ret_pc: pc,
                    ret_prog: prog,
                    ret_sid,
                    ret_bound,
                    reserve,
                    charged_at_call: self.acc.charged,
                    parent_root,
                    saved_current,
                    saved_active_args: std::mem::take(&mut self.active_args),
                });
                Ok(Some(Transfer::Call {
                    callee: cid,
                    args: args.clone(),
                    ret_sid,
                    ret_bound,
                }))
            }
            Exec::Ret { refs } => {
                if self.frames.is_empty() {
                    return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX") });
                }
                // T149 (§8.2.1): a sole container return moves back after a
                // signature check; a container signature in any other
                // position (multi-return member) is not yet movable here.
                let frame_callee = self.frames.last().map(|f| f.callee).unwrap_or(usize::MAX);
                let ret_sigs = self.callee_ret_sigs.get(frame_callee).cloned().unwrap_or_default();
                if ret_sigs.len() == 1 && refs.len() == 1 {
                    if let Some(sig @ BoundSig::Container { .. }) = ret_sigs.first() {
                        let r0 = refs[0];
                        let iid = self.current.get(&r0).copied().ok_or_else(|| FatalErr {
                            ttype: TT_EXPRESSION_TOO_COMPLEX,
                            reason: Cow::Owned(format!("undefined sid {r0}")),
                        })?;
                        let c = self.containers.get(&(r0, iid)).ok_or_else(|| FatalErr {
                            ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX"),
                        })?;
                        Self::check_container_sig(c, sig)?;
                        return Ok(Some(Transfer::RetContainer { from_sid: r0, iid }));
                    }
                }
                if ret_sigs.iter().any(|s| matches!(s, BoundSig::Container { .. })) {
                    return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX") });
                }
                // T199 (§8.2/§8.2.1): retc>=2 packs validated scalar/tuple
                // members into one TAG_TUPLE (P10); a sole rtag=3 return
                // binds the tuple value; any other sole scalar rtag
                // (zoom=4, container-form=5) rejects at the boundary.
                // Sole rtag=1 keeps the legacy path below exactly.
                if refs.len() >= 2 {
                    let mut members: Vec<Value> = Vec::with_capacity(refs.len());
                    for (i, r) in refs.iter().enumerate() {
                        match ret_sigs.get(i) {
                            Some(BoundSig::Scalar { rtag: 1, bound }) => {
                                let v = self.ref_int(*r)?;
                                if v < 0 || v > *bound {
                                    return Err(etc_err());
                                }
                                members.push(Value::int(v));
                            }
                            Some(sig @ BoundSig::Scalar { rtag: 3, .. }) => {
                                let v = self.read_value(*r)?;
                                check_arg_value(&v, sig)?;
                                members.push(v);
                            }
                            Some(BoundSig::Scalar { .. }) => return Err(etc_err()),
                            Some(BoundSig::Container { .. }) => return Err(etc_err()),
                            None => members.push(self.read_value(*r)?),
                        }
                    }
                    return Ok(Some(Transfer::RetValue { val: Value::Tuple(members) }));
                }
                if ret_sigs.len() == 1 && refs.len() == 1 {
                    match &ret_sigs[0] {
                        BoundSig::Scalar { rtag: 3, .. } => {
                            let v = self.read_value(refs[0])?;
                            check_arg_value(&v, &ret_sigs[0])?;
                            return Ok(Some(Transfer::RetValue { val: v }));
                        }
                        BoundSig::Scalar { rtag: 1, .. } => {}
                        _ => return Err(etc_err()),
                    }
                }
                let val = refs.first().map(|r| self.ref_int(*r)).transpose()?.unwrap_or(0);
                Ok(Some(Transfer::Ret { val }))
            }
            Exec::Bitwise { tag, a, b, w } => {
                // §9.2: closed width set, non-negative operands < 2^w.
                if ![8u64, 16, 32, 64].contains(w) {
                    return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX") });
                }
                let x = self.ref_int(*a)?;
                let y = self.ref_int(*b)?;
                let mask = if *w == 64 { u64::MAX } else { (1u64 << *w) - 1 };
                if x < 0 || y < 0 || x as u128 > mask as u128 || y as u128 > mask as u128 {
                    return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("EXPRESSION_TOO_COMPLEX") });
                }
                let (x, y) = (x as u64, y as u64);
                let r = match *tag {
                    32 => x & y,
                    33 => x | y,
                    34 => x ^ y,
                    35 => {
                        if y >= *w { return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("BSHL shift >= w") }); }
                        x.checked_shl(y as u32).unwrap_or(0) & mask
                    }
                    36 => {
                        if y >= *w { return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("BSHR shift >= w") }); }
                        x.checked_shr(y as u32).unwrap_or(0)
                    }
                    _ => unreachable!(),
                };
                let sid = cur_sid.unwrap_or(0);
                self.mint(sid, Value::int(r as i128));
                Ok(None)
            }
            Exec::Hash { a, b_bnd } => {
                // §9.3: canonical §2.6 bytes, declared byte bound, 4-word
                // TUPLE in the §7.3.1 ARR_ROOT/TBL_ROOT layout.
                let bytes = crate::value::enc_value(&self.read_value(*a)?);
                if bytes.len() as u64 > *b_bnd || *b_bnd == 0 || *b_bnd > 65536 {
                    return Err(etc());
                }
                let d = crate::sha256::sha256(&bytes);
                let fields: Vec<Value> = d
                    .chunks_exact(8)
                    .map(|c| {
                        Value::int(u64::from_be_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]) as i128)
                    })
                    .collect();
                let sid = cur_sid.unwrap_or(0);
                self.mint(sid, Value::Tuple(fields));
                Ok(None)
            }
            Exec::Halt => Ok(Some(Transfer::Halt)),
        }
    }

    fn check_ceiling(&self, prog: usize, pc: (u64, u64), tgt: u64, slot: u64) -> Result<(), FatalErr> {
        if self.back_edges[prog].contains(&(pc.0 as usize, tgt as usize)) {
            let site = (prog, pc.0, pc.1, slot);
            let n = *self.traversals.get(&site).unwrap_or(&0);
            if n + 1 > self.profile.trip_ceiling as u64 {
                return Err(FatalErr { ttype: TT_EXPRESSION_TOO_COMPLEX, reason: Cow::Borrowed("trip ceiling exceeded") });
            }
        }
        Ok(())
    }

    /// T (§2.5): the earliest-birth outstanding Tier S token decides the
    /// outcome; every outstanding token terminalizes and is traced.
    fn terminalize(&mut self, events: &mut Vec<(u64, [u64; 5])>) -> u64 {
        let outs: Vec<(u64, u64, u64, u64, u64)> = self
            .pool
            .iter()
            .filter(|t| t.state == STATE_OUTSTANDING && t.tier == TIER_S)
            .map(full_id)
            .collect();
        let outcome = if let Some(sel) = outs.iter().min() {
            match sel.4 {
                TT_STATUS_NEG_EVEN_ROOT => OUTCOME_NO_SOLUTION,
                TT_EXPRESSION_TOO_COMPLEX => OUTCOME_EXPRESSION_TOO_COMPLEX,
                TT_STATUS_DOMAIN_ERROR => OUTCOME_DOMAIN_ERROR,
                _ => panic!("the terminal vocabulary does not cover this token type"),
            }
        } else {
            1 // SUCCESS
        };
        for t in self.pool.iter_mut() {
            if t.state == STATE_OUTSTANDING {
                t.state = STATE_TERMINALIZED;
                events.push((3, tid(t)));
            }
        }
        outcome
    }

    /// A typed rejection (§2.5): posts nothing, births the fatal token,
    /// is final; the terminal settlement posts into this record (§3.3).
    /// Loop-3 expansion increment 1 (v0.3.0-draft.14) repair, registered
    /// from the F12 combination vectors: under §2.5 T case (3) — itemization
    /// at every exit — the other outstanding tokens terminalize at this
    /// exit exactly as at a HALT exit (DR1 of the corpus), their
    /// terminalize events riding this record after the birth event in the
    /// pool's canonical identifier order; and under §2.5 T case (1) + §2.6
    /// receipt key 3 (DR2 of the corpus) the receipt's selected token for a
    /// fatal-birth DOMAIN_ERROR exit is the outcome-determining fatal token
    /// itself (recorded in `fatal_selected`).
    fn fatal(&mut self, ttype: u64, pc: (u64, u64), decoded: Vec<u8>, pre: Vec<u8>) -> u64 {
        self.step += 1;
        self.clock += 1;
        let tok = self.birth_token(ttype, pc, self.step, TIER_S);
        let id = full_id(&tok);
        if let Some(pt) = self.pool.iter_mut().find(|p| full_id(p) == id) {
            pt.state = STATE_TERMINALIZED;
        }
        let outcome = if ttype == TT_EXPRESSION_TOO_COMPLEX {
            OUTCOME_EXPRESSION_TOO_COMPLEX
        } else {
            OUTCOME_DOMAIN_ERROR
        };
        self.halt = (1, outcome);
        // DR2 (v0.3.0-draft.14): the fatal token is the outcome-determining
        // token of a terminalizing-birth exit
        self.fatal_selected = if outcome == OUTCOME_DOMAIN_ERROR {
            Some(tid(&tok))
        } else {
            None
        };
        let mut refund = 0u64;
        if self.escrow_open {
            refund = self.outstanding_escrow();
            if refund > 0 {
                self.acc.refunded += refund;
            }
        }
        // DR1 (v0.3.0-draft.14): terminalization at every exit (§2.5 T
        // case 3) — the other outstanding tokens terminalize here, their
        // events after the birth event in canonical identifier order
        let mut events = vec![(1, tid(&tok))];
        let mut others: Vec<(u64, u64, u64, u64, u64)> = self
            .pool
            .iter()
            .filter(|t| t.state == STATE_OUTSTANDING)
            .map(full_id)
            .collect();
        others.sort();
        for id5 in &others {
            let pt = self
                .pool
                .iter_mut()
                .find(|p| &full_id(p) == id5)
                .expect("an outstanding token is in the pool");
            pt.state = STATE_TERMINALIZED;
            events.push((3, tid(pt)));
        }
        let post = self.state_root(pc);
        let rids = Vec::new();
        self.records.push(Rec {
            pc,
            decoded,
            io_ids: Vec::new(),
            pre: pre.clone(),
            post: post.clone(),
            charged: 0,
            refunded: refund,
            step: self.step,
            clock: self.clock,
            events: events.clone(),
            receipt_ids: rids.clone(),
        });
        self.trace.push(TraceEntry {
            step: self.step,
            prog: 0,
            pc,
            tag: self.last_tag,
            io_ids: Vec::new(),
            out: "fatal".to_string(),
            charged: 0,
            refunded: refund,
            events: events.clone(),
            receipt_ids: rids,
            pre: pre.clone(),
            post: post.clone(),
        });
        self.boundaries.push((self.step, self.acc));
        outcome
    }

    /// The terminal receipt (P7/P8; §2.6's deterministic CBOR map, closed
    /// keys 0–4).
    fn build_receipt(&self, outcome: u64) -> Vec<u8> {
        let mut sorted: Vec<&Token> = self.pool.iter().collect();
        sorted.sort_by_key(|t| full_id(t));
        let item: Vec<Cbor> = sorted
            .iter()
            .map(|t| {
                Cbor::Array(vec![
                    Cbor::UInt(t.birth),
                    Cbor::UInt(t.block),
                    Cbor::UInt(t.index),
                    Cbor::UInt(t.serial),
                    Cbor::UInt(t.ttype),
                    Cbor::UInt(t.tier),
                    Cbor::UInt(t.state),
                ])
            })
            .collect();
        let selected: Cbor =
            if outcome == OUTCOME_NO_SOLUTION || outcome == OUTCOME_DOMAIN_ERROR {
                // DR2 (v0.3.0-draft.14): the outcome-determining token — at
                // a terminalizing-birth exit the fatal birthed token; at a
                // HALT exit the earliest-birth outstanding Tier S token
                if let Some(f) = &self.fatal_selected {
                    Cbor::Array(f.iter().map(|&v| Cbor::UInt(v)).collect())
                } else {
                    let cands: Vec<[u64; 5]> = self
                        .pool
                        .iter()
                        .filter(|t| {
                            t.state == STATE_TERMINALIZED
                                && (t.ttype == TT_STATUS_NEG_EVEN_ROOT
                                    || t.ttype == TT_STATUS_DOMAIN_ERROR)
                        })
                        .map(|t| [t.birth, t.block, t.index, t.serial, t.ttype])
                        .collect();
                    match cands.iter().copied().min() {
                        Some(tid5) => {
                            Cbor::Array(tid5.iter().map(|&v| Cbor::UInt(v)).collect())
                        }
                        None => Cbor::Null,
                    }
                }
            } else {
                Cbor::Null
            };
        cbor::encode(&Cbor::Map(vec![
            (Cbor::UInt(0), Cbor::Bytes(b"QnIR-Terminal".to_vec())),
            (Cbor::UInt(1), Cbor::UInt(outcome)),
            (Cbor::UInt(2), Cbor::Array(item)),
            (Cbor::UInt(3), selected),
            (
                Cbor::UInt(4),
                Cbor::Array(
                    self.versions
                        .iter()
                        .map(|v| Cbor::Text(v.clone()))
                        .collect(),
                ),
            ),
        ]))
    }

    fn pack(self, outcome: u64) -> RunOutcome {
        let receipt = self.build_receipt(outcome);
        RunOutcome {
            outcome,
            records: self.records,
            trace: self.trace,
            cause: self.fatal_reason.unwrap_or(Cow::Borrowed("NONE")).into_owned(),
            boundaries: self.boundaries,
            per_class: self.per_class,
            acc: self.acc,
            receipt,
            bh: self.bh,
        }
    }
}

fn envelope_stream_words(envelope: &[u8]) -> Result<Vec<u64>, String> {
    let decoded = cbor::decode(envelope).map_err(|e| e.0)?;
    match decoded {
        Cbor::Map(entries) => {
            for (k, v) in entries {
                if k == Cbor::UInt(6) {
                    return match v {
                        Cbor::Bytes(b) => words_of(&b),
                        _ => Err("the instruction stream must be a byte string".to_string()),
                    };
                }
            }
            Err("the Intent envelope has no instruction stream".to_string())
        }
        _ => Err("the Intent envelope is not a map".to_string()),
    }
}

/// Runs one execution vector from its committed envelope bytes against the
/// declared budget and the declared profile; the seed's dependency store is
/// the declared "no entries" table.
pub fn run_vector(
    envelope: &[u8],
    w_budget: u64,
    profile: &Profile,
    dep_values: &[(Vec<u8>, Vec<u8>)],
) -> Result<RunOutcome, String> {
    run_vector_with(envelope, w_budget, None, profile, dep_values)
}

/// The one run entry point; `b_inject` is the F27 fixture mode's declared
/// injected admission bound (a test-only validator-defect injection, §4.4 —
/// never a conformance path): `Some(b)` overrides the validator's computed
/// exact surrogate with the under-computed bound `b`.
pub fn run_vector_with(
    envelope: &[u8],
    w_budget: u64,
    b_inject: Option<u64>,
    profile: &Profile,
    dep_values: &[(Vec<u8>, Vec<u8>)],
) -> Result<RunOutcome, String> {
    let intent = decode_envelope(envelope)?;
    let stream_words = envelope_stream_words(envelope)?;
    // P12 (expansion increment 2): the declared dependency table — the
    // declared constant-table values behind the cited content addresses
    // (§2.1: D is declared vector input, never envelope content)
    let d: HashMap<Vec<u8>, Vec<u8>> = dep_values.iter().cloned().collect();
    let machine = Machine::new(
        envelope,
        &intent,
        stream_words,
        d,
        w_budget,
        profile,
        b_inject,
    )?;
    machine.run()
}

/// The F27 fixture run's summary: the semantic content both artifacts
/// check against the Fixture Register's declared expectation and render
/// identically in their fixture blocks.
pub(crate) struct FixtureRun {
    pub(crate) outcome: u64,
    pub(crate) n_records: usize,
    pub(crate) last_pc: (u64, u64),
    pub(crate) last_step: u64,
    pub(crate) charged: u64,
    pub(crate) reserved: u64,
    pub(crate) refunded: u64,
    /// The receipt itemization's (birth, type tag) pairs, in itemization order.
    pub(crate) item: Vec<(u64, u64)>,
    pub(crate) selected_nil: bool,
}

/// Runs one fixture execution (the F27 fault-injection mode) and summarizes
/// its semantic content; the declared expectation's checks and the
/// rendering live in the fixture suite.
pub fn run_fixture(
    envelope: &[u8],
    w_budget: u64,
    b_injected: Option<u64>,
    profile: &Profile,
) -> Result<FixtureRun, String> {
    let out = run_vector_with(envelope, w_budget, b_injected, profile, &[])?;
    let decoded = cbor::decode(&out.receipt).map_err(|e| e.0)?;
    let mut item = Vec::new();
    let mut selected_nil = false;
    if let Cbor::Map(entries) = decoded {
        for (k, v) in entries {
            match k {
                Cbor::UInt(2) => {
                    if let Cbor::Array(items) = v {
                        for it in items {
                            if let Cbor::Array(fields) = it {
                                let birth = match &fields[0] {
                                    Cbor::UInt(n) => *n,
                                    _ => return Err("receipt item birth".to_string()),
                                };
                                let ttype = match &fields[4] {
                                    Cbor::UInt(n) => *n,
                                    _ => return Err("receipt item type".to_string()),
                                };
                                item.push((birth, ttype));
                            }
                        }
                    }
                }
                Cbor::UInt(3) => selected_nil = matches!(v, Cbor::Null),
                _ => {}
            }
        }
    }
    let (last_pc, last_step) = match out.records.last() {
        Some(r) => (r.pc, r.step),
        None => return Err("a run has at least one record".to_string()),
    };
    Ok(FixtureRun {
        outcome: out.outcome,
        n_records: out.records.len(),
        last_pc,
        last_step,
        charged: out.acc.charged,
        reserved: out.acc.reserved,
        refunded: out.acc.refunded,
        item,
        selected_nil,
    })
}

// =========================================================== expected blocks
// The committed golden expected outcome of a Family X vector (§4.4): the
// ordered transition-record sequence, the terminal receipt with its token
// itemization, and the reconstructed ledger with the §3.3 conservation
// identities. These parsers read the committed text; the comparison is
// field-by-field against the executed run.

struct RecTxt {
    class: String,        // "completed" | "rejection (posts nothing)"
    fields: Vec<String>,  // the 14 field bodies, in committed order
}

fn parse_record_block(text: &str) -> RecTxt {
    let mut class = String::new();
    let mut fields: Vec<String> = Vec::new();
    for line in text.lines() {
        let lead = line.len() - line.trim_start().len();
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if class.is_empty() {
            // "record N — completed" / "record N — rejection (posts nothing)"
            class = trimmed
                .splitn(2, '\u{2014}')
                .nth(1)
                .unwrap_or("")
                .trim()
                .to_string();
            continue;
        }
        if lead >= 20 {
            // a wrapped continuation of the previous field's body
            let last = fields
                .last_mut()
                .expect("record continuation without a field");
            last.push(' ');
            last.push_str(trimmed);
        } else {
            // " N  name  body" — split off the number and name, keep the rest
            let num_end = trimmed.find(char::is_whitespace).expect("field number");
            let _num: usize = trimmed[..num_end].parse().expect("record field number");
            let rest = trimmed[num_end..].trim_start();
            let name_end = rest.find(char::is_whitespace).expect("field name");
            let _name = &rest[..name_end];
            fields.push(rest[name_end..].trim_start().to_string());
        }
    }
    assert!(
        fields.len() == 14,
        "a committed record block must carry 14 fields, got {}",
        fields.len()
    );
    RecTxt { class, fields }
}

#[derive(Clone, Debug)]
enum Iv {
    N(i128),
    A(Vec<Iv>),
}

fn parse_iv(s: &str) -> Iv {
    let s = s.trim();
    if let Some(inner) = s.strip_prefix('[') {
        let inner = inner.strip_suffix(']').expect("bracketed int array");
        let mut parts: Vec<String> = Vec::new();
        let mut depth = 0usize;
        let mut cur = String::new();
        for c in inner.chars() {
            match c {
                '[' => {
                    depth += 1;
                    cur.push(c);
                }
                ']' => {
                    depth -= 1;
                    cur.push(c);
                }
                ',' if depth == 0 => {
                    parts.push(std::mem::take(&mut cur));
                }
                _ => cur.push(c),
            }
        }
        if !cur.trim().is_empty() {
            parts.push(cur);
        }
        Iv::A(parts.iter().map(|p| parse_iv(p)).collect())
    } else {
        Iv::N(s.parse().expect("integer literal"))
    }
}

fn iv_nums(v: &Iv) -> Vec<i128> {
    match v {
        Iv::N(n) => vec![*n],
        Iv::A(items) => items.iter().flat_map(iv_nums).collect(),
    }
}

fn iv_elems(v: &Iv) -> Vec<Iv> {
    match v {
        Iv::A(items) => items.clone(),
        _ => panic!("expected an int array"),
    }
}

fn all_nums(s: &str) -> Vec<u64> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() {
            cur.push(c);
        } else if !cur.is_empty() {
            out.push(cur.parse().expect("number"));
            cur.clear();
        }
    }
    if !cur.is_empty() {
        out.push(cur.parse().expect("number"));
    }
    out
}

/// P12 (expansion increment 2): parses the vector's declared dependency
/// table (`D` = { addr i → v, … }) from the Declared parameters line and
/// resolves each cited index against the envelope's dependency list,
/// encoding each declared value per §2.6. The committed empty form
/// (`D` = no entries) yields no entries.
fn declared_dep_values(
    section: &str,
    envelope: &[u8],
) -> Result<Vec<(Vec<u8>, Vec<u8>)>, String> {
    let inner = match crate::line_starting(section, "Declared parameters:") {
        Some(pl) => match pl.split("`D` = {").nth(1) {
            Some(t) => match t.split('}').next() {
                Some(x) => x.trim().to_string(),
                None => return Ok(Vec::new()),
            },
            None => return Ok(Vec::new()),
        },
        None => return Ok(Vec::new()),
    };
    if inner.is_empty() {
        return Ok(Vec::new());
    }
    let intent = decode_envelope(envelope)?;
    let mut out = Vec::new();
    for part in inner.split(',') {
        let t = part.trim();
        if t.is_empty() {
            continue;
        }
        let nums = all_nums(t);
        if nums.len() < 2 {
            return Err(format!(
                "the declared dependency entry {t:?} is malformed"
            ));
        }
        let idx = nums[0] as usize;
        let addr = intent
            .deps
            .get(idx)
            .ok_or_else(|| {
                format!(
                    "the declared dependency index {idx} is not in the envelope's dependency list"
                )
            })?
            .clone();
        out.push((addr, enc_value(&Value::int(nums[1] as i128))));
    }
    Ok(out)
}

struct RcptTxt {
    outcome_tag: u64,
    itemization: Vec<[u64; 7]>,
    /// The table's selected-token rendering: a committed tid list, or the
    /// nil-form annotations ("nil"/"true" — the canonical bytes decide).
    selected: Option<[u64; 5]>,
    bytes: Vec<u8>,
}

fn parse_receipt_block(text: &str) -> RcptTxt {
    let mut outcome_tag = 0u64;
    let mut itemization: Vec<[u64; 7]> = Vec::new();
    let mut selected = None;
    let mut bytes = String::new();
    let mut in_bytes = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "canonical bytes:" {
            in_bytes = true;
            continue;
        }
        if in_bytes {
            bytes.push_str(trimmed);
            continue;
        }
        if trimmed.starts_with("1 ") && trimmed.contains("outcome_tag") {
            let after = trimmed.split("outcome_tag").nth(1).unwrap();
            outcome_tag = all_nums(after)[0];
        } else if trimmed.starts_with('[') {
            let nums = iv_nums(&parse_iv(trimmed.split('#').next().unwrap()));
            let a: [u64; 7] = nums
                .iter()
                .map(|&n| n as u64)
                .collect::<Vec<u64>>()
                .try_into()
                .expect("a 7-word token entry");
            itemization.push(a);
        } else if trimmed.starts_with("3 ") && trimmed.contains("selected_token") {
            let rest = trimmed
                .split("selected_token")
                .nth(1)
                .unwrap()
                .trim();
            if rest.starts_with('[') {
                let nums = iv_nums(&parse_iv(rest.split('#').next().unwrap()));
                selected = Some(
                    nums.iter()
                        .map(|&n| n as u64)
                        .collect::<Vec<u64>>()
                        .try_into()
                        .expect("a 5-word token id"),
                );
            }
            // "nil"/"true" stay None: the canonical bytes decide (see below)
        }
    }
    RcptTxt {
        outcome_tag,
        itemization,
        selected,
        bytes: crate::hex_to_bytes(&bytes),
    }
}

struct LedgerTxt {
    work_e: u64,
    per_class: Vec<(String, u64, u64)>, // class, U, postings
    settlement: Vec<(u64, u64, u64, u64)>, // step, charged, reserved, refunded
    ident1: (u64, u64, u64, u64),       // reserved = charged + refunded + outst.
    ident2: (u64, u64, u64),            // W_budget - charged = remaining
    /// Ok((B(P), charged, refund)) or the declared escrow-never-opened form.
    refund_final: Result<(u64, u64, u64), ()>,
    outstanding_final: u64,
}

fn parse_ledger_block(text: &str) -> LedgerTxt {
    let mut work_e = 0u64;
    let mut per_class = Vec::new();
    let mut settlement = Vec::new();
    let mut ident1 = (0u64, 0u64, 0u64, 0u64);
    let mut ident2 = (0u64, 0u64, 0u64);
    let mut refund_final: Result<(u64, u64, u64), ()> = Err(());
    let mut outstanding_final = 0u64;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with("Work(E)") {
            work_e = all_nums(trimmed)[0];
        } else if trimmed.starts_with("step ")
            && trimmed.contains(':')
            && trimmed.contains('/')
        {
            let n = all_nums(trimmed);
            settlement.push((n[0], n[1], n[2], n[3]));
        } else if trimmed.starts_with("reserved = charged") {
            let n = all_nums(trimmed);
            ident1 = (n[0], n[1], n[2], n[3]);
        } else if trimmed.starts_with("remaining_budget") {
            let n = all_nums(trimmed);
            ident2 = (n[0], n[1], n[2]);
        } else if trimmed.starts_with("refund_final") {
            let n = all_nums(trimmed);
            if n.len() == 3 {
                refund_final = Ok((n[0], n[1], n[2]));
            } else {
                // the declared escrow-never-opened form (admission refusal)
                refund_final = Err(());
            }
        } else if trimmed.starts_with("reserve_outstanding after") {
            outstanding_final = all_nums(trimmed)[0];
        } else {
            let first = trimmed.split_whitespace().next().unwrap_or("");
            let n = all_nums(trimmed);
            if (first.starts_with("q_") || first == "gateway") && n.len() == 2 {
                per_class.push((first.to_string(), n[0], n[1]));
            }
        }
    }
    LedgerTxt {
        work_e,
        per_class,
        settlement,
        ident1,
        ident2,
        refund_final,
        outstanding_final,
    }
}

fn between<'a>(s: &'a str, start_marker: &str, end_marker: &str) -> &'a str {
    let i = s.find(start_marker).unwrap_or_else(|| panic!("missing marker: {start_marker}"));
    let rest = &s[i..];
    match rest.find(end_marker) {
        Some(j) => &rest[..j],
        None => rest,
    }
}

fn interp_selected(receipt_bytes: &[u8]) -> Result<Option<[u64; 5]>, String> {
    match cbor::decode(receipt_bytes).map_err(|e| e.0)? {
        Cbor::Map(entries) => {
            for (k, v) in entries {
                if k == Cbor::UInt(3) {
                    return match v {
                        Cbor::Null => Ok(None),
                        Cbor::Array(items) => {
                            let mut out = [0u64; 5];
                            for (i, it) in items.iter().enumerate() {
                                match it {
                                    Cbor::UInt(n) => out[i] = *n,
                                    _ => return Err("selected token id must be words".into()),
                                }
                            }
                            Ok(Some(out))
                        }
                        _ => Err("selected token must be an array or nil".into()),
                    };
                }
            }
            Err("the receipt has no selected-token key".to_string())
        }
        _ => Err("the receipt is not a map".to_string()),
    }
}

fn interp_itemization(receipt_bytes: &[u8]) -> Result<Vec<[u64; 7]>, String> {
    match cbor::decode(receipt_bytes).map_err(|e| e.0)? {
        Cbor::Map(entries) => {
            for (k, v) in entries {
                if k == Cbor::UInt(2) {
                    return match v {
                        Cbor::Array(items) => {
                            let mut out = Vec::new();
                            for it in items {
                                if let Cbor::Array(fields) = it {
                                    let mut row = [0u64; 7];
                                    for (i, f) in fields.iter().enumerate() {
                                        match f {
                                            Cbor::UInt(n) => row[i] = *n,
                                            _ => {
                                                return Err(
                                                    "token entries must be words".into()
                                                )
                                            }
                                        }
                                    }
                                    out.push(row);
                                } else {
                                    return Err("token entries must be arrays".into());
                                }
                            }
                            Ok(out)
                        }
                        _ => Err("token itemization must be an array".into()),
                    };
                }
            }
            Err("the receipt has no itemization key".to_string())
        }
        _ => Err("the receipt is not a map".to_string()),
    }
}

/// Every maximal run of exactly 16 hex characters (an io address token).
fn hex_tokens(s: &str) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in s.chars() {
        if c.is_ascii_hexdigit() {
            cur.push(c);
        } else {
            if cur.len() == 16 {
                out.push(crate::hex_to_bytes(&cur));
            }
            cur.clear();
        }
    }
    if cur.len() == 16 {
        out.push(crate::hex_to_bytes(&cur));
    }
    out
}

fn cmp_fail(id: &str, name: &str, what: &str, rep: &mut crate::Report) -> bool {
    rep.fail(format!("{id} {name}: {what}"));
    false
}

/// Executes one vector and compares the run against its committed expected
/// outcome (the first divergence is reported; the vector then stops).
/// A complete artifact (commitments §6.7): the §6.2 identity triple — the
/// declared *summary* — together with the artifact's complete canonical
/// bytes — the artifact itself. Every committed artifact of the draft is
/// retained in this form, so no comparison is ever forced to rest on a
/// summary alone.
#[derive(Clone)]
pub(crate) struct CompleteArtifact {
    pub kind: String,
    pub version: String,
    pub digest: [u8; 32],
    pub bytes: Vec<u8>,
}

/// The collision-safe comparison `qir-artifact-cmp-1` (commitments §6.7):
/// total, deterministic, and symmetric up to the declared entry order.
/// Returns 0 = `same`, 1 = `different`, 2 = `collision` (genuine collision —
/// identity triples agree while complete bytes differ; both quarantined).
pub(crate) fn cmp_artifacts(a: &CompleteArtifact, b: &CompleteArtifact) -> u8 {
    if a.kind != b.kind || a.version != b.version {
        return 1;
    }
    if a.bytes == b.bytes {
        return 0;
    }
    if a.digest == b.digest {
        return 2;
    }
    1
}

/// The number of collision pairs among a set of retained complete artifacts.
pub(crate) fn collision_entries(arts: &[CompleteArtifact]) -> usize {
    let mut n = 0usize;
    for i in 0..arts.len() {
        for j in (i + 1)..arts.len() {
            if cmp_artifacts(&arts[i], &arts[j]) == 2 {
                n += 1;
            }
        }
    }
    n
}

fn exec_vector_check(
    id: &str,
    name: &str,
    section: &str,
    envelope: &[u8],
    params: &crate::XParams,
    profile: &Profile,
    rep: &mut crate::Report,
    ev: &mut Vec<u8>,
    all_recs: &mut Vec<Vec<u8>>,
    retained: &mut Vec<CompleteArtifact>,
    n_ev: &mut usize,
) -> (bool, Option<(usize, [u8; 32])>) {
    // ---- the vector's committed expected blocks (§4.4)
    let recs_region = between(
        section,
        "Expected transition records",
        "Expected terminal receipt:",
    );
    let header = section
        .lines()
        .find(|l| l.trim().starts_with("Expected transition records"))
        .expect("the records header line");
    let declared_count = all_nums(header.split('(').nth(1).expect("(N records"))[0] as usize;
    let rec_fences = crate::fences(recs_region);
    let receipt_fence = crate::fences(between(
        section,
        "Expected terminal receipt:",
        "Expected reconstructed ledger",
    ));
    assert!(receipt_fence.len() == 1, "one committed receipt block");
    let rcpt = parse_receipt_block(&receipt_fence[0].body);
    let ledger_fence = crate::fences(between(
        section,
        "Expected reconstructed ledger",
        "\n### ",
    ));
    assert!(ledger_fence.len() == 1, "one committed ledger block");
    let ledger = parse_ledger_block(&ledger_fence[0].body);

    // ---- run the committed transition relation over the committed envelope
    // P12 (expansion increment 2): the vector's declared dependency table,
    // resolved against the envelope's dependency list and encoded per §2.6
    let dep_values = match declared_dep_values(section, envelope) {
        Ok(v) => v,
        Err(e) => {
            return (cmp_fail(
                id,
                name,
                &format!("the declared dependency table is malformed — {e}"),
                rep,
            ), None);
        }
    };
    let prog_root = sha256(envelope).to_vec();
    let outcome = match run_vector(envelope, params.w_budget, profile, &dep_values) {
        Ok(o) => o,
        Err(e) => {
            return (cmp_fail(
                id,
                name,
                &format!("the reference interpreter rejected the run — {e}"),
                rep,
            ), None);
        }
    };
    // The lineage binding's evidence digest accumulates the run's own
    // canonical record encodings followed by the canonical receipt encoding,
    // immediately after the successful run and before any agreement check,
    // so a later failing check never changes the evidence (commitments §6.3).
    // The same record bytes, in record order, are this vector's trace: the
    // vector-scope root of `qir-trace-root-1` is computed over them
    // (commitments §6.6), and they are appended to the run scope's sequence.
    let mut recs: Vec<Vec<u8>> = Vec::with_capacity(outcome.records.len());
    let vstr = format!(
        "({}, {}, {})",
        params.sem.as_str(),
        params.enc.as_str(),
        params.prof.as_str()
    );
    for rec in &outcome.records {
        let bytes = encode_record(
            rec,
            &prog_root,
            [
                params.sem.as_str(),
                params.enc.as_str(),
                params.prof.as_str(),
            ],
        );
        ev.extend_from_slice(&bytes);
        recs.push(bytes.clone());
        all_recs.push(bytes.clone());
        retained.push(CompleteArtifact {
            kind: "record".into(),
            version: vstr.clone(),
            digest: sha256(&bytes),
            bytes: bytes.clone(),
        });
    }
    let n_vec = outcome.records.len();
    *n_ev += n_vec;
    ev.extend_from_slice(&outcome.receipt);
    retained.push(CompleteArtifact {
        kind: "receipt".into(),
        version: vstr,
        digest: sha256(&outcome.receipt),
        bytes: outcome.receipt.clone(),
    });
    let v_root = trace_root(&recs.iter().map(|b| b.as_slice()).collect::<Vec<_>>());

    // ---- agreement point: the terminal outcome
    if outcome.outcome != params.expected_outcome_tag {
        return (cmp_fail(
            id,
            name,
            &format!(
                "outcome {} (tag {}) but the committed expectation is {} (tag {})",
                outcome_name(outcome.outcome),
                outcome.outcome,
                params.expected_outcome_name,
                params.expected_outcome_tag
            ),
            rep,
        ), Some((n_vec, v_root)));
    }

    // ---- agreement points: record sequence + state roots (fields 1–14)
    if declared_count != outcome.records.len() || rec_fences.len() != outcome.records.len() {
        return (cmp_fail(
            id,
            name,
            &format!(
                "record count: run {}, committed header {}, committed blocks {}",
                outcome.records.len(),
                declared_count,
                rec_fences.len()
            ),
            rep,
        ), Some((n_vec, v_root)));
    }
    for (ri, rec) in outcome.records.iter().enumerate() {
        let parsed = parse_record_block(&rec_fences[ri].body);
        let f = &parsed.fields;
        let want_class = if rec.charged == 0 {
            // a rejection transition posts nothing (§3.1)
            "rejection (posts nothing)"
        } else {
            "completed"
        };
        if parsed.class != want_class {
            return (cmp_fail(
                id,
                name,
                &format!("record {} is a {} but committed as \"{}\"", ri + 1, want_class, parsed.class),
                rep,
            ), Some((n_vec, v_root)));
        }
        // field 1 prev_root: the record's pre state — for consecutive records
        // the previous record's post is this record's pre, and the first
        // record's prev root is the declared initial configuration (§2.6)
        // P1 (draft.32, F-G0-1): the committed state roots are 32-byte
        // digests — the raw P2 pre-image can never pass as a root.
        if rec.pre.len() != 32 || rec.post.len() != 32 {
            return (cmp_fail(
                id,
                name,
                &format!(
                    "record {} field 1/7/8 are not 32-byte P1 digests (run {}/{} bytes)",
                    ri + 1,
                    rec.pre.len(),
                    rec.post.len()
                ),
                rep,
            ), Some((n_vec, v_root)));
        }
        let checks: [(usize, String); 11] = [
            (1, format!("prev_root {:?}", crate::hex_to_bytes(&f[0]) == rec.pre)),
            (2, format!("program_root {:?}", crate::hex_to_bytes(&f[1]) == prog_root)),
            (3, format!("step_index {}", all_nums(&f[2])[0] == rec.step)),
            (4, format!("pc {:?}", iv_nums(&parse_iv(&f[3])) == vec![rec.pc.0 as i128, rec.pc.1 as i128])),
            (5, format!("decoded_word {:?}", crate::hex_to_bytes(&f[4]) == rec.decoded)),
            (6, format!("input_output_ids {:?}", hex_tokens(&f[5]) == rec.io_ids)),
            (7, format!("pre_state_root {:?}", crate::hex_to_bytes(&f[6]) == rec.pre)),
            (8, format!("post_state_root {:?}", crate::hex_to_bytes(&f[7]) == rec.post)),
            (9, format!("work_charged {}", all_nums(&f[8])[0] == rec.charged)),
            (10, format!("work_refunded {}", all_nums(&f[9])[0] == rec.refunded)),
            (11, format!("clock {}", all_nums(&f[10])[0] == rec.clock)),
        ];
        for (num, verdict) in &checks {
            if !verdict.ends_with("true") {
                return (cmp_fail(
                    id,
                    name,
                    &format!("record {} field {} diverges from the committed bytes ({})", ri + 1, num, verdict),
                    rep,
                ), Some((n_vec, v_root)));
            }
        }
        // field 12 status: the transition's birth/consume/terminalize traces
        let got_status: Vec<(u64, [u64; 5])> = iv_elems(&parse_iv(&f[11]))
            .iter()
            .map(|e| {
                let n = iv_nums(e);
                (
                    n[0] as u64,
                    [
                        n[1] as u64,
                        n[2] as u64,
                        n[3] as u64,
                        n[4] as u64,
                        n[5] as u64,
                    ],
                )
            })
            .collect();
        if got_status != rec.events {
            return (cmp_fail(
                id,
                name,
                &format!(
                    "record {} field 12 (status traces) diverges: run {:?} vs committed \"{}\"",
                    ri + 1,
                    rec.events,
                    f[11]
                ),
                rep,
            ), Some((n_vec, v_root)));
        }
        // field 13 receipt_ids (P13(d), expansion increment 3): the ordinals
        // the transition emitted — every vector committed before that
        // increment shows the empty list
        let got_ids: Vec<i128> = iv_nums(&parse_iv(&f[12]));
        let want_ids: Vec<i128> = rec.receipt_ids.iter().map(|&v| v as i128).collect();
        if got_ids != want_ids {
            return (cmp_fail(
                id,
                name,
                &format!(
                    "record {} field 13 (receipt ordinals) diverges: run {:?} vs committed \"{}\"",
                    ri + 1,
                    rec.receipt_ids,
                    f[12]
                ),
                rep,
            ), Some((n_vec, v_root)));
        }
        // field 14 versions: the vector's declared V
        let q: Vec<&str> = f[13].split('"').collect();
        let got_versions = [q[1], q[3], q[5]];
        if got_versions != [params.sem.as_str(), params.enc.as_str(), params.prof.as_str()] {
            return (cmp_fail(
                id,
                name,
                &format!("record {} field 14 (versions) diverges from the declared V", ri + 1),
                rep,
            ), Some((n_vec, v_root)));
        }
    }

    // ---- agreement point: terminal receipt (canonical bytes decide, §4.4)
    if rcpt.bytes != outcome.receipt {
        return (cmp_fail(
            id,
            name,
            &format!(
                "terminal receipt canonical bytes diverge (run {} bytes, committed {} bytes)",
                outcome.receipt.len(),
                rcpt.bytes.len()
            ),
            rep,
        ), Some((n_vec, v_root)));
    }
    if rcpt.outcome_tag != outcome.outcome {
        return (cmp_fail(id, name, "receipt outcome_tag disagrees with the run", rep), Some((n_vec, v_root)));
    }
    let got_item = interp_itemization(&outcome.receipt).expect("run receipt decodes");
    if got_item != rcpt.itemization {
        return (cmp_fail(
            id,
            name,
            "receipt token_itemization diverges from the committed table",
            rep,
        ), Some((n_vec, v_root)));
    }
    let got_sel = interp_selected(&outcome.receipt).expect("run receipt decodes");
    match (got_sel, rcpt.selected) {
        (Some(a), Some(b)) if a == b => {}
        (None, None) => {
            // both nil-form annotations over bytes already byte-compared
        }
        _ => {
            return (cmp_fail(
                id,
                name,
                "receipt selected_token diverges from the committed table",
                rep,
            ), Some((n_vec, v_root)));
        }
    }

    // ---- agreement point: reconstructed ledger (§3.1/§3.3)
    if ledger.work_e != outcome.acc.charged {
        return (cmp_fail(id, name, "Work(E) diverges from the run's charged total", rep), Some((n_vec, v_root)));
    }
    let mut committed_pc: Vec<(String, u64, u64)> = ledger.per_class.clone();
    committed_pc.sort();
    let mut run_pc: Vec<(String, u64, u64)> = outcome
        .per_class
        .iter()
        .map(|(c, u, n)| (c.to_string(), *u, *n))
        .collect();
    run_pc.sort();
    if committed_pc != run_pc {
        return (cmp_fail(
            id,
            name,
            &format!(
                "per-class traces diverge: run {:?} vs committed {:?}",
                run_pc, committed_pc
            ),
            rep,
        ), Some((n_vec, v_root)));
    }
    let run_settle: Vec<(u64, u64, u64, u64)> = outcome
        .boundaries
        .iter()
        .map(|(s, a)| (*s, a.charged, a.reserved, a.refunded))
        .collect();
    if ledger.settlement != run_settle {
        return (cmp_fail(
            id,
            name,
            "settlement trace diverges from the run's boundaries",
            rep,
        ), Some((n_vec, v_root)));
    }
    let outstanding = outcome.acc.reserved - outcome.acc.charged - outcome.acc.refunded;
    let (r1, c1, f1, o1) = ledger.ident1;
    if r1 != c1.wrapping_add(f1).wrapping_add(o1)
        || r1 != outcome.acc.reserved
        || c1 != outcome.acc.charged
        || f1 != outcome.acc.refunded
        || o1 != outstanding
    {
        return (cmp_fail(
            id,
            name,
            "conservation identity 1 (reserved = charged + refunded + reserve_outstanding) diverges",
            rep,
        ), Some((n_vec, v_root)));
    }
    let (w2, c2, r2) = ledger.ident2;
    if w2 != params.w_budget || r2 != w2 - c2 || r2 != params.w_budget - outcome.acc.charged {
        return (cmp_fail(
            id,
            name,
            "conservation identity 2 (remaining_budget = W_budget - charged) diverges",
            rep,
        ), Some((n_vec, v_root)));
    }
    match ledger.refund_final {
        Ok((b3, c3, r3)) => {
            if b3 != outcome.bh.unwrap_or(u64::MAX) || r3 != b3 - c3 || r3 != outcome.bh.unwrap_or(u64::MAX) - outcome.acc.charged {
                return (cmp_fail(
                    id,
                    name,
                    "conservation identity 3 (refund_final = B(P) - charged) diverges",
                    rep,
                ), Some((n_vec, v_root)));
            }
        }
        Err(()) => {
            if outcome.acc.charged != 0 || outcome.acc.reserved != 0 || outcome.outcome != 3 {
                return (cmp_fail(
                    id,
                    name,
                    "the committed escrow-never-opened form contradicts the run",
                    rep,
                ), Some((n_vec, v_root)));
            }
        }
    }
    if ledger.outstanding_final != 0 {
        return (cmp_fail(
            id,
            name,
            "the reserve outlives the terminal settlement in the committed ledger",
            rep,
        ), Some((n_vec, v_root)));
    }

    rep.say(format!(
        "  {id} {name}: executed — {}/{} records match (fields 1–14, state roots byte-exact); receipt bytes match ({} (tag {})); ledger holds: Work(E) = {} U; conservation {} = {} + {} + {}",
        outcome.records.len(),
        outcome.records.len(),
        outcome_name(outcome.outcome),
        outcome.outcome,
        outcome.acc.charged,
        outcome.acc.reserved,
        outcome.acc.charged,
        outcome.acc.refunded,
        outstanding
    ));
    (true, Some((n_vec, v_root)))
}

/// The suite: every committed Family X vector is executed and compared at
/// the five agreement points of §4.1.
pub fn suite_x_exec(
    md: &str,
    rep: &mut crate::Report,
) -> (
    [u8; 32],
    usize,
    (String, String, String),
    [u8; 32],
    Vec<(String, usize, [u8; 32])>,
    usize,
) {
    let vectors = crate::parse_vectors(md, "## Family X — Execution Vectors");
    let profile = bhat::golden_profile();
    let mut retained: Vec<CompleteArtifact> = Vec::new();
    // retained complete artifacts for the collision bucket (commitments §6.7)
    let corpus_version = md
        .lines()
        .find_map(|l| l.strip_prefix("version: "))
        .unwrap_or("unknown")
        .trim()
        .to_string();
    let corpus_lf = md.replace("\r\n", "\n");
    let corpus_bytes = corpus_lf.as_bytes().to_vec();
    retained.push(CompleteArtifact {
        kind: "corpus".into(),
        version: corpus_version,
        digest: sha256(&corpus_bytes),
        bytes: corpus_bytes,
    });
    let impl_bytes = crate::impl_source_bytes();
    let (impl_version, _) = crate::impl_identity();
    retained.push(CompleteArtifact {
        kind: "implementation".into(),
        version: impl_version,
        digest: sha256(&impl_bytes),
        bytes: impl_bytes,
    });
    // committed envelopes first pass (a vector may cite another's, §4.4)
    let mut committed: Vec<(String, Vec<u8>)> = Vec::new();
    for v in &vectors {
        let f = crate::fences(&v.section);
        let env = match crate::fence_after(&f, "Intent envelope") {
            Some(ef) => crate::hex_to_bytes(&ef.body),
            None => Vec::new(),
        };
        committed.push((v.id.clone(), env));
    }
    // the lineage binding's evidence: the canonical record encodings and
    // receipt encodings of every executed vector, in committed document
    // order, accumulated by exec_vector_check (commitments §6.3); E/I/R/M
    // runs contribute nothing, and neither does the fixture's injected run
    let mut ev: Vec<u8> = Vec::new();
    let mut all_recs: Vec<Vec<u8>> = Vec::new();
    let mut n_ev = 0usize;
    let mut v_tuple: Option<(String, String, String)> = None;
    let mut v_roots: Vec<(String, usize, [u8; 32])> = Vec::new();
    let mut pass = 0usize;
    for (vi, v) in vectors.iter().enumerate() {
        let params = crate::parse_x_params(&v.section);
        if v_tuple.is_none() {
            v_tuple = Some((
                params.sem.clone(),
                params.enc.clone(),
                params.prof.clone(),
            ));
        }
        let env_ref: Vec<u8> = if committed[vi].1.is_empty() {
            committed
                .iter()
                .find(|(id, _)| id == "X1")
                .map(|(_, b)| b.clone())
                .expect("the cited envelope's vector must exist")
        } else {
            committed[vi].1.clone()
        };
        if !env_ref.is_empty() {
            retained.push(CompleteArtifact {
                kind: "intent".into(),
                version: format!("({}, {}, {})", params.sem, params.enc, params.prof),
                digest: sha256(&env_ref),
                bytes: env_ref.clone(),
            });
        }
        let (ok, tail) = exec_vector_check(
            &v.id,
            &v.name,
            &v.section,
            &env_ref,
            &params,
            &profile,
            rep,
            &mut ev,
            &mut all_recs,
            &mut retained,
            &mut n_ev,
        );
        if ok {
            pass += 1;
        }
        if let Some((n_vec, v_root)) = tail {
            v_roots.push((v.id.clone(), n_vec, v_root));
        }
    }
    // the collision bucket: collision pairs among the retained complete
    // artifacts (commitments §6.7). With the committed corpus this is 0.
    let entries = collision_entries(&retained);
    rep.say(format!(
        "suite X execution (reference interpreter): {} — {}/{} committed expected outcomes reproduced at the five agreement points of §4.1",
        if pass == vectors.len() { "PASS" } else { "FAIL" },
        pass,
        vectors.len()
    ));
    // the run-scope root: every executed X-family vector's records, in
    // committed document order then record order — the sequence the evidence
    // digest accumulates minus the per-vector receipt encodings (§6.6)
    let run_root = trace_root(&all_recs.iter().map(|b| b.as_slice()).collect::<Vec<_>>());
    (
        sha256(&ev),
        n_ev,
        v_tuple.expect("the committed X family declares at least one vector"),
        run_root,
        v_roots,
        entries,
    )
}

#[cfg(test)]
mod draft32_tests {
    use super::*;

    /// P1 (draft.32, F-G0-1): the state root is the SHA-256, exactly 32
    /// bytes, of the canonical configuration encoding P2 — the P2
    /// pre-image is retained in-memory, never in place of the digest.
    #[test]
    fn state_root_is_p1_sha256_of_p2() {
        let intent = Intent {
            sem: "v0.3.0-draft.8.4".to_string(),
            enc: "qir-enc-2".to_string(),
            prof: "qir-prof-golden-2".to_string(),
            deps: Vec::new(),
            blocks: Vec::new(),
            pool: Vec::new(),
            n_blocks: 0,
            callees: Vec::new(),
        };
        let profile = bhat::golden_profile();
        let mut m = Machine::new(
            &[],
            &intent,
            Vec::new(),
            HashMap::new(),
            100,
            &profile,
            // the machine is not run in this test; the injected bound
            // skips `b_hat` (the zero-block placeholder Intent has none)
            Some(20),
        )
        .unwrap();
        let p2 = m.config_p2((0, 0));
        let root = m.state_root((0, 0));
        assert_eq!(root.len(), 32);
        assert_eq!(root, sha256(&p2));
        assert_ne!(root, p2);
    }
}