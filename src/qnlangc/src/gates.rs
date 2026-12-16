//! The standing namespace invariant plus all fourteen semantic gates from
//! docs/qnlang.md §6.2, operator hygiene (§3.1), built-in signatures (§5.2)
//! and affine container linearity (§2.3).

use crate::ast::*;
use crate::diag::{Diag, Span};
use crate::qtype::QType;
use std::collections::{HashMap, HashSet};

/// T182: path context recorded on every collected call — branch arms
/// (`Arm`) and loop/fold bodies (`Loop`, with the body block scope and any
/// fold binders) — driving path-sensitive affine evaluation in `check_inner`.
#[derive(Clone, PartialEq, Eq, Debug)]
enum CtxFrame {
    Arm { group: u32, arm: u32, scope: usize },
    Loop {
        id: u32,
        body_scope: usize,
        binders: Vec<String>,
        /// T182: names flowing out of the loop tail (carried versions).
        live_out: Vec<String>,
        tail_node: Option<NodeId>,
        /// T211: the body ends in an unconditional direct `Q(break)`
        /// (tail break, or last statement of a tail-less block), so the
        /// fallthrough/latch path is unreachable and per-exit
        /// reconciliation requires consumption only at break snapshots.
        tail_is_break: bool,
    },
}

#[derive(Default)]
struct Facts {
    /// (name, span, binder scope). De Bruijn binders are scope-local (§2.1).
    names: Vec<(String, Span, usize)>,
    current_scope: usize,
    next_scope: usize,
    scope_parents: Vec<Option<usize>>,
    /// T129: local types keyed by (scope, name). A bind in one top/block
    /// never overwrites an unrelated top's same-named bind; lookups walk
    /// scope -> parent -> ... -> 0 (see `type_at`).
    types: HashMap<(usize, String), QType>,
    /// Program-scope `Q(type)` aliases only (scope 0 declarations), the env
    /// chased by `QType::resolve`.
    aliases: HashMap<String, QType>,
    /// Declared unit text of a binder (`@unit:<name>`), kept separate from
    /// the structural qtype map.
    units: HashMap<String, String>,
    /// (name, span, consumed placeholder, bind scope) — T132: the bind scope
    /// isolates affine tracking per top/block (see `container_decl_scope`).
    containers: Vec<(String, Span, bool, usize)>,
    qprim_bounds: Vec<(String, Option<String>, Option<String>, Span)>, // core, target ty, unit, span
    /// (name, args, span, walk scope at the call site, path context, call node).
    calls: Vec<(String, Vec<NodeId>, Span, usize, Vec<CtxFrame>, NodeId)>,
    /// T182: walk-time path-context stack (branch arms / loop bodies).
    ctx_stack: Vec<CtxFrame>,
    next_group: u32,
    next_loop: u32,
    /// T182: spans of bare expression statements discarding a container.
    bare_drops: Vec<Span>,
    /// T198: Q(break) sites rejected at walk (outside loop / in fold /
    /// in split / trip-1 profile), merged into check_inner diags.
    break_diags: Vec<(Span, String)>,
    /// T208: Q(drop) sites in value position recorded at walk (its result
    /// is `!`, never a value), merged into check_inner diags.
    drop_value_diags: Vec<Span>,
    /// T220: tuple-construction elements statically typed as governed
    /// containers, recorded at walk (§5.2/§7.1: no container-in-tuple
    /// representation; OP_TUPLE would pack the opaque scalar handle).
    tuple_container_diags: Vec<Span>,
    /// T198: loop ids (CtxFrame::Loop id) whose body contains a
    /// Q(break) targeting them, and (id, body_scope) for every loop.
    break_loop_ids: HashSet<u32>,
    break_loop_scopes: Vec<(u32, usize)>,
    /// T198: >0 while walking Q(2:split) arms (break rejected there).
    split_depth: u32,
    /// T182: branch group id -> arm scopes by arm index (silent arms pad
    /// branch reconciliation with the untouched base state).
    branch_groups: HashMap<u32, Vec<usize>>,
    loads: Vec<(bool, Span)>,
    folds: Vec<(String, bool, Span)>,
    /// T140: statically declared literal fold iteration counts
    /// (`hi - lo`, `+1` when inclusive), for the trip>1 Gate-14 ceiling
    /// check and the SCC-additive state sum. Dynamic ranges are absent.
    fold_trips: Vec<(u64, Span)>,
    loops: Vec<(u64, Span)>,
    zoom_args: Vec<(Vec<NodeId>, Span)>,
    /// (base name, span, walk scope).
    indices: Vec<(String, Span, usize)>,
    /// (arm node, arm scope, split span) for the Q(2:split) container check.
    splits: Vec<(NodeId, usize, Span)>,
    /// (base node, static field index, span, walk scope) for projection checks.
    projections: Vec<(NodeId, usize, Span, usize)>,
    domains: Vec<String>,
    headers: HashSet<String>,
    anchors: usize,
    may_emit: usize,
    budgets: Vec<u64>,
    contracts: Vec<String>,
    /// T94: the resolved DCC profile of the program being checked.
    dcc: crate::dcc::DccProfile,
    /// T94: `emit` sites rejected when the profile forbids emission.
    emit_sites: Vec<Span>,
    /// T94: (enclosing callee, called callee) edges for the call-depth check.
    call_edges: Vec<(Option<String>, String)>,
    /// T94: the callee whose body is being walked, if any.
    current_callee: Option<String>,
}

fn num(s: &str) -> Option<i64> {
    s.trim().parse::<i64>().ok()
}

/// Follow `Q(type)` aliases to their declared qtype. Cycles are bounded and
/// never consulted by equality; this is only a static type read.
fn resolve_type(types: &HashMap<String, QType>, ty: &str) -> QType {
    QType::parse(ty).resolve(types)
}

/// T129: scope-chained local type lookup: (scope, name) walking
/// scope -> parent -> ... -> 0, then the program-scope alias map.
fn type_at<'a>(f: &'a Facts, scope: usize, name: &str) -> Option<&'a QType> {
    let mut cur = Some(scope);
    while let Some(s) = cur {
        if let Some(t) = f.types.get(&(s, name.to_string())) {
            return Some(t);
        }
        cur = f.scope_parents.get(s).copied().flatten();
    }
    f.aliases.get(name)
}

/// T132: declaring scope of a container bind named `name` as seen from
/// `from`: the first scope on the parent chain holding a containers entry
/// for it, else `from` itself (untracked receivers keep call-site scoping).
fn container_decl_scope(f: &Facts, from: usize, name: &str) -> usize {
    let mut cur = Some(from);
    while let Some(s) = cur {
        if f.containers.iter().any(|(n, _, _, bs)| n == name && *bs == s) {
            return s;
        }
        cur = f.scope_parents.get(s).copied().flatten();
    }
    from
}

/// T129: root scope of a scope id (the ancestor just below program scope 0,
/// or 0 itself) — the duplicate-bind grouping, unchanged from the pre-T129
/// per-top scope ids.
fn scope_root(f: &Facts, scope: usize) -> usize {
    let mut s = scope;
    while let Some(p) = f.scope_parents.get(s).copied().flatten() {
        if p == 0 {
            break;
        }
        s = p;
    }
    s
}

/// Split `Q(array)<T, cap(N)>` into the element qtype and declared capacity.
/// Nested `<...>` (e.g. `Q(tuple)<u64,u64>`) is balanced; only the last
/// top-level comma separates the `cap(N)` clause.

/// Depth-aware split of `Q(tuple)<T1,...,Tn>` into declared field qtypes.
/// `Q(type)` aliases are resolved first; nested tuples count as one field.

/// Statically known scalar qtypes (including `Q(type)` aliases). Arrays and
/// tables are deliberately excluded: Gate 5 owns their indexed accesses.

enum ProjShape {
    Tuple(usize, Vec<Option<QType>>),
    Scalar,
    Unknown,
}

fn shape_of_type(types: &HashMap<String, QType>, ty: &QType) -> ProjShape {
    let ty = ty.resolve(types);
    if let Some(fs) = ty.tuple_fields() {
        let n = fs.len();
        ProjShape::Tuple(n, fs.into_iter().map(Some).collect())
    } else if ty.is_known_scalar() {
        ProjShape::Scalar
    } else {
        ProjShape::Unknown
    }
}

/// Static base shape of a `.field` projection. Unknown bases are never
/// rejected; only statically known tuple arities and scalar qtypes are.
fn static_proj_base(p: &Program, f: &Facts, scope: usize, id: NodeId) -> ProjShape {
    match &p.node(id).kind {
        NodeKind::Ident(s) => type_at(f, scope, s)
            .map(|t| shape_of_type(&f.aliases, t))
            .unwrap_or(ProjShape::Unknown),
        NodeKind::Tuple(xs) => ProjShape::Tuple(xs.len(), vec![None; xs.len()]),
        NodeKind::Call { name, .. } if name == "2:cons" => {
            ProjShape::Tuple(2, vec![None, None])
        }
        NodeKind::Call { name, .. } if name == "hash" => ProjShape::Tuple(
            4,
            (0..4).map(|_| Some(QType::UInt { bits: 64 })).collect(),
        ),
        NodeKind::Postfix { base, ops } if ops.len() == 1 => {
            if let Some(idx) = ops[0]
                .strip_prefix('.')
                .and_then(|s| s.parse::<usize>().ok())
            {
                match static_proj_base(p, f, scope, *base) {
                    ProjShape::Tuple(n, fs) if idx < n => fs
                        .get(idx)
                        .and_then(|x| x.as_ref())
                        .map(|t| shape_of_type(&f.aliases, t))
                        .unwrap_or(ProjShape::Unknown),
                    _ => ProjShape::Unknown,
                }
            } else {
                ProjShape::Unknown
            }
        }
        _ => ProjShape::Unknown,
    }
}

/// Declared numeric range of a container element qtype, used only for static
/// `Q(arr_set)` value checks. `elem_bnd` is unsigned, so the lower bound is
/// always 0 even for a signed `Qm` element type.
fn type_range(types: &HashMap<String, QType>, ty: &QType) -> Option<(i128, i128)> {
    ty.resolve(types).range()
}

/// True when a declared qtype is a linear container. Resolves `Q(type)`
/// aliases so a callee signature cannot hide a container behind an alias.
fn has_container(t: &QType) -> bool {
    match t {
        QType::Array { .. } | QType::Table { .. } => true,
        QType::Tuple(fs) => fs.iter().any(has_container),
        QType::Blade { elem, .. } | QType::Qphy { elem, .. } => has_container(elem),
        QType::Contract { base, .. } => has_container(base),
        _ => false,
    }
}

fn has_cap(t: &QType) -> bool {
    match t {
        QType::Array { .. } | QType::Table { .. } => true,
        QType::Tuple(fs) => fs.iter().any(has_cap),
        QType::Blade { elem, .. } | QType::Qphy { elem, .. } => has_cap(elem),
        QType::Contract { base, .. } => has_cap(base),
        _ => false,
    }
}

fn is_container_ty(types: &HashMap<String, QType>, ty: &str) -> bool {
    has_container(&resolve_type(types, ty))
}

/// T150 (§8.2.1): a container callee signature is admissible iff it is a
/// top-level `Q(array)`/`Q(table)` with `cap(N)`, N >= 1, whose
/// element/key/value types are statically known scalars (finite bounds).
/// Nested containers and non-scalar elements stay fail-closed.
fn container_call_admissible(types: &HashMap<String, QType>, ty: &str) -> bool {
    let t = resolve_type(types, ty);
    let scalar = |x: &QType| x.resolve(types).is_known_scalar();
    match &t {
        QType::Array { elem, cap } => *cap >= 1 && scalar(elem),
        QType::Table { key, val, cap } => *cap >= 1 && scalar(key) && scalar(val),
        _ => !has_container(&t),
    }
}

/// Static type read of a split arm's tail expression: a named binding uses its
/// declared qtype, a container ctor is itself a container, and a nested block
/// is read through its tail.
fn expr_is_container(p: &Program, f: &Facts, scope: usize, id: NodeId) -> bool {
    match &p.node(id).kind {
        NodeKind::Ident(s) => type_at(f, scope, s).map(|t| has_container(t)).unwrap_or(false),
        NodeKind::Ctor { name, .. } => name == "arr_new" || name == "tbl_new",
        NodeKind::Block { tail: Some(t), .. } => expr_is_container(p, f, scope, *t),
        _ => false,
    }
}

/// T182: a bare (unbound) statement expression whose value is an owned
/// linear container — ctor, version-producing builtin, or a user call
/// returning a container — discards that container with no drop.
fn bare_container_expr(p: &Program, f: &Facts, id: NodeId) -> bool {
    match &p.node(id).kind {
        NodeKind::Ctor { name, .. } => name == "arr_new" || name == "tbl_new",
        NodeKind::Call { name, args } => {
            if matches!(name.as_str(), "arr_set" | "store" | "batch") {
                return true;
            }
            let fname = if name == "call" {
                args.first().and_then(|a| match &p.node(*a).kind {
                    NodeKind::Ident(s) => Some(s.clone()),
                    _ => None,
                })
            } else {
                Some(name.clone())
            };
            fname.map(|n| pattern_ret_has_container(p, f, &n)).unwrap_or(false)
        }
        NodeKind::Block { tail: Some(t), .. } => bare_container_expr(p, f, *t),
        _ => false,
    }
}

/// T220: a tuple element expression statically carrying a governed
/// container (named binding, container ctor, version-producing builtin,
/// or container-returning call), read through block tails.
fn expr_has_container(p: &Program, f: &Facts, scope: usize, id: NodeId) -> bool {
    match &p.node(id).kind {
        NodeKind::Ident(s) => type_at(f, scope, s).map(|t| has_container(t)).unwrap_or(false),
        NodeKind::Ctor { name, .. } => name == "arr_new" || name == "tbl_new",
        NodeKind::Call { .. } => bare_container_expr(p, f, id),
        NodeKind::Block { tail: Some(t), .. } => expr_has_container(p, f, scope, *t),
        _ => false,
    }
}

fn pattern_ret_has_container(p: &Program, f: &Facts, name: &str) -> bool {
    p.tops.iter().any(|t| match &t.kind {
        TopKind::Pattern { name: n, ret, .. } | TopKind::Workflow { name: n, ret, .. } => {
            n == name && !ret.is_empty() && has_container(&resolve_type(&f.aliases, ret))
        }
        _ => false,
    })
}

fn static_qprim(p: &Program, id: NodeId) -> Option<i128> {
    match &p.node(id).kind {
        NodeKind::QPrim { core, neg, .. } => {
            let v = core.parse::<i128>().ok()?;
            Some(if *neg { -v } else { v })
        }
        _ => None,
    }
}

fn unit_of(ty: &str) -> Option<String> {
    let marker = "unit(";
    let i = ty.find(marker)?;
    let rest = &ty[i + marker.len()..];
    let j = rest.find(')')?;
    Some(rest[..j].to_string())
}

fn push_name(f: &mut Facts, n: &str, sp: Span) {
    f.names.push((n.to_string(), sp, f.current_scope));
}

fn new_scope(f: &mut Facts) -> usize {
    let s = f.next_scope;
    f.next_scope += 1;
    f.scope_parents.push(Some(f.current_scope));
    s
}

/// T182: loop/fold body tail analysis for the carried-version exemption.
/// T237: does executing `id` necessarily exit the innermost enclosing loop
/// via `Q(break)` on every path? Direct breaks count; blocks count when any
/// statement break-exits (later statements and the tail are then
/// unreachable) or the tail does; `If`/`Match` count only when every arm
/// does. Nested `Loop`/`Fold` nodes never count — breaks inside them target
/// the inner loop, not the enclosing one — so they fall through to `false`
/// without descending.
fn node_break_exits(p: &Program, id: NodeId) -> bool {
    match &p.node(id).kind {
        NodeKind::Break { .. } => true,
        NodeKind::Block { stmts, tail } => {
            stmts.iter().any(|s| node_break_exits(p, *s))
                || tail.map(|t| node_break_exits(p, t)).unwrap_or(false)
        }
        NodeKind::If { t, f: fb, .. } => node_break_exits(p, *t) && node_break_exits(p, *fb),
        NodeKind::Match { arms, .. } => {
            !arms.is_empty() && arms.iter().all(|(_, a)| node_break_exits(p, *a))
        }
        _ => false,
    }
}

fn loop_tail_info(p: &Program, body: NodeId) -> (Vec<String>, Option<NodeId>) {
    let tail_id = match &p.node(body).kind {
        NodeKind::Block { tail, .. } => *tail,
        _ => Some(body),
    };
    match tail_id {
        Some(tid) => {
            let names = match &p.node(tid).kind {
                NodeKind::Ident(s) => vec![s.clone()],
                _ => Vec::new(),
            };
            (names, Some(tid))
        }
        None => (Vec::new(), None),
    }
}

fn walk(f: &mut Facts, p: &Program, id: NodeId, stmt: bool) {
    let node = p.node(id);
    let sp = node.span;
    match &node.kind {
        NodeKind::QPrim { core, neg, unit } => {
            f.qprim_bounds.push((
                if *neg { format!("-{}", core) } else { core.clone() },
                None,
                unit.clone(),
                sp,
            ));
        }
        NodeKind::Ident(s) => {
            if matches!(s.as_str(), "wallclock" | "now" | "clock" | "elapsed" | "time") {
                f.calls.push((format!("$wallclock:{}", s), Vec::new(), sp, f.current_scope, f.ctx_stack.clone(), id));
            }
            if f.domains.iter().any(|d| d == "Qchem")
                && (s == "Qs" || s == "Qlog" || s.starts_with("Qs") || s == "agent" || s == "Q(agent)")
            {
                f.calls.push(("$domain_leak".into(), Vec::new(), sp, f.current_scope, f.ctx_stack.clone(), id));
            }
        }
        NodeKind::Tuple(v) => {
            // T220: a governed container element has no tuple
            // representation (§7.1); OP_TUPLE would pack its opaque
            // scalar handle instead of the container body.
            for x in v {
                if expr_has_container(p, f, f.current_scope, *x) {
                    f.tuple_container_diags.push(p.node(*x).span);
                }
            }
            for x in v {
                walk(f, p, *x, false);
            }
        }
        NodeKind::Block { stmts, tail } => {
            // T129: a block is a child lexical scope (parent = enclosing
            // scope); its binds' types stay local to the block chain.
            let saved = f.current_scope;
            f.current_scope = new_scope(f);
            for &x in stmts {
                if !matches!(p.node(x).kind, NodeKind::Bind { .. })
                    && bare_container_expr(p, f, x)
                {
                    f.bare_drops.push(p.node(x).span);
                }
                walk(f, p, x, true);
            }
            if let Some(x) = tail {
                walk(f, p, *x, false);
            }
            f.current_scope = saved;
        }
        NodeKind::Call { name, args } => {
            f.calls.push((name.clone(), args.clone(), sp, f.current_scope, f.ctx_stack.clone(), id));
            // T208: Q(drop) result is `!` (§5.2): admissible only as a bare
            // statement expression (`Block.stmts` child or top-level $stmt).
            let is_drop = name == "drop"
                || (name == "call" && !args.is_empty()
                    && matches!(&p.node(args[0]).kind, NodeKind::Ident(s) if s == "drop"));
            if is_drop && !stmt {
                f.drop_value_diags.push(sp);
            }
            if name == "zoom" {
                f.zoom_args.push((args.clone(), sp));
            }
            // T220: Q(2:cons) tuple construction with a governed
            // container operand rejects like the tuple literal above.
            let cons_operands: Option<&[NodeId]> = if name == "2:cons" {
                Some(args.as_slice())
            } else if name == "call" && !args.is_empty()
                && matches!(&p.node(args[0]).kind, NodeKind::Ident(s) if s == "2:cons")
            {
                Some(&args[1..])
            } else {
                None
            };
            if let Some(ops) = cons_operands {
                for a in ops {
                    if expr_has_container(p, f, f.current_scope, *a) {
                        f.tuple_container_diags.push(p.node(*a).span);
                    }
                }
            }
            // T94: record call-graph edges for the declared depth ceiling.
            if name == "call" && !args.is_empty() {
                if let NodeKind::Ident(fname) = &p.node(args[0]).kind {
                    f.call_edges.push((f.current_callee.clone(), fname.clone()));
                }
            }
            for &a in args {
                walk(f, p, a, false);
            }
        }
        NodeKind::Ctor { .. } => {}
        NodeKind::Split { scrut, t, f: fb } => {
            walk(f, p, *scrut, false);
            // T129: record each arm with the scope its tail resolves in —
            // a Block arm's child scope id is the next id `new_scope` will
            // mint when the arm is walked immediately after.
            // T182: split arms are NOT affine branches — the guarded-sum
            // lowering evaluates both arms, so consumption is sequential.
            // T198: Q(break) inside a Split arm is rejected (split_depth).
            f.split_depth += 1;
            for arm in [*t, *fb] {
                let sc = if matches!(p.node(arm).kind, NodeKind::Block { .. }) {
                    f.next_scope
                } else {
                    f.current_scope
                };
                f.splits.push((arm, sc, sp));
                walk(f, p, arm, false);
            }
            f.split_depth -= 1;
        }
        NodeKind::If { cond, t, f: fb } => {
            // T195: `Q(2:if)` lowers to a lazy BR/JMP branch (unlike the
            // sequential guarded-sum Split): arms evaluate on isolated
            // snapshots and reconcile unanimously at the join, exactly
            // like Q(match) arms.
            walk(f, p, *cond, false);
            let gid = f.next_group;
            f.next_group += 1;
            let mut arm_scopes: Vec<usize> = Vec::new();
            for (ai, arm) in [*t, *fb].iter().enumerate() {
                let sc = if matches!(p.node(*arm).kind, NodeKind::Block { .. }) {
                    f.next_scope
                } else {
                    f.current_scope
                };
                arm_scopes.push(sc);
                f.ctx_stack.push(CtxFrame::Arm { group: gid, arm: ai as u32, scope: sc });
                walk(f, p, *arm, false);
                f.ctx_stack.pop();
            }
            f.branch_groups.insert(gid, arm_scopes);
        }
        NodeKind::Match { scrut, arms } => {
            walk(f, p, *scrut, false);
            let gid = f.next_group;
            f.next_group += 1;
            let mut arm_scopes: Vec<usize> = Vec::new();
            for (ai, (_, e)) in arms.iter().enumerate() {
                let sc = if matches!(p.node(*e).kind, NodeKind::Block { .. }) {
                    f.next_scope
                } else {
                    f.current_scope
                };
                arm_scopes.push(sc);
                f.ctx_stack.push(CtxFrame::Arm { group: gid, arm: ai as u32, scope: sc });
                walk(f, p, *e, false);
                f.ctx_stack.pop();
            }
            f.branch_groups.insert(gid, arm_scopes);
        }
        NodeKind::Fold { seq, over, init, body, binders, .. } => {
            if let Some(iters) = fold_iters(p, *over) {
                f.fold_trips.push((iters, sp));
            }
            let seq_name = match &p.node(*seq).kind {
                NodeKind::Ident(s) => s.clone(),
                _ => String::new(),
            };
            // Resolve the folded sequence through Q(type) aliases: pattern /
            // workflow parameters carry their declared qtype in `f.types`,
            // but are not NodeKind::Bind nodes in the arena (T55 blocker 5).
            let cap = type_at(f, f.current_scope, &seq_name)
                .map(|t| {
                    let rt = t.resolve(&f.aliases);
                    has_container(&rt) && has_cap(&rt)
                })
                .unwrap_or(false);
            f.folds.push((seq_name, cap, sp));
            for b in binders {
                push_name(f, b, sp);
            }
            walk(f, p, *seq, false);
            walk(f, p, *init, false);
            // T182: the body is a repeating path (loop-capture + per-arm
            // affine evaluation); binders are the fold-carried names.
            let body_scope = if matches!(p.node(*body).kind, NodeKind::Block { .. }) {
                f.next_scope
            } else {
                f.current_scope
            };
            let lid = f.next_loop;
            f.next_loop += 1;
            let (live_out, tail_node) = loop_tail_info(p, *body);
            f.ctx_stack.push(CtxFrame::Loop { id: lid, body_scope, binders: binders.clone(), live_out, tail_node, tail_is_break: false });
            walk(f, p, *body, false);
            f.ctx_stack.pop();
        }
        NodeKind::Loop { trip, body } => {
            // T94: record the declared trip count so Gate 14's per-site and
            // Cartesian-product ceilings are actually checked.
            f.loops.push((*trip, sp));
            let body_scope = if matches!(p.node(*body).kind, NodeKind::Block { .. }) {
                f.next_scope
            } else {
                f.current_scope
            };
            let lid = f.next_loop;
            f.next_loop += 1;
            let (live_out, tail_node) = loop_tail_info(p, *body);
            // T211+T237: unconditional break exit at the body tail — a direct
            // break, or a branch tail whose every arm break-exits this loop
            // (both-arms-break has no fallthrough exit; see `node_break_exits`).
            let tail_is_break = node_break_exits(p, *body);
            f.ctx_stack.push(CtxFrame::Loop { id: lid, body_scope, binders: Vec::new(), live_out, tail_node, tail_is_break });
            f.break_loop_scopes.push((lid, body_scope));
            walk(f, p, *body, false);
            f.ctx_stack.pop();
        }
        NodeKind::Break { value } => {
            // T198: Q(break) targets the innermost enclosing Q(loop)
            // (a Fold frame is distinguished by its non-empty binders).
            // Rejected: outside any loop, inside Q(fold), inside a
            // Q(2:split) arm, or under a trip_ceiling<=1 profile (the
            // BR-lowered loop path does not exist there). The break
            // value itself walks under the same Loop ctx, so loop-
            // capture rules apply to its consumption.
            let inner = f.ctx_stack.iter().rev().find_map(|fr| match fr {
                CtxFrame::Loop { id, binders, .. } => Some((*id, !binders.is_empty())),
                CtxFrame::Arm { .. } => None,
            });
            match inner {
                None => f.break_diags.push((sp, "Q(break) outside Q(loop)".to_string())),
                Some((_, true)) => {
                    f.break_diags.push((sp, "Q(break) inside Q(fold) body".to_string()))
                }
                Some((lid, false)) => {
                    if f.split_depth > 0 {
                        f.break_diags.push((sp, "Q(break) inside Q(2:split) arm".to_string()));
                    } else if crate::dcc::profile_of(p).unwrap_or_default().trip_ceiling <= 1 {
                        f.break_diags.push((
                            sp,
                            "Q(break) requires a trip_ceiling>1 profile (dcc_loop_1)".to_string(),
                        ));
                    } else {
                        f.break_loop_ids.insert(lid);
                        // T211: synthetic break event for per-exit affine
                        // reconciliation (mirrors the $wallclock synthetics).
                        f.calls.push(("$break".into(), value.iter().map(|v| *v).collect(), sp, f.current_scope, f.ctx_stack.clone(), id));
                    }
                }
            }
            if let Some(v) = value {
                walk(f, p, *v, false);
            }
        }
        NodeKind::Load { tbl, key, target, or_else, .. } => {
            f.loads.push((or_else.is_some(), sp));
            push_name(f, target, sp);
            walk(f, p, *tbl, false);
            walk(f, p, *key, false);
            if let Some(b) = or_else {
                // T182: or_else is branch arm 1 (the hit fallthrough is the
                // implicit arm 0) for path-sensitive affine evaluation.
                let gid = f.next_group;
                f.next_group += 1;
                let sc = if matches!(p.node(*b).kind, NodeKind::Block { .. }) {
                    f.next_scope
                } else {
                    f.current_scope
                };
                f.branch_groups.insert(gid, vec![usize::MAX, sc]);
                f.ctx_stack.push(CtxFrame::Arm { group: gid, arm: 1, scope: sc });
                walk(f, p, *b, false);
                f.ctx_stack.pop();
            }
        }
        NodeKind::Binary { lhs, rhs, .. } => {
            walk(f, p, *lhs, false);
            walk(f, p, *rhs, false);
        }
        NodeKind::Range { lo, hi, .. } => {
            walk(f, p, *lo, false);
            walk(f, p, *hi, false);
        }
        NodeKind::Bind { target, ty, value } => {
            push_name(f, target, sp);
            if let Some(t) = ty {
                f.types.insert((f.current_scope, target.clone()), QType::parse(t));
                if t.contains("Q(array)") || t.contains("Q(table)") {
                    f.containers.push((target.clone(), sp, false, f.current_scope));
                }
                if let Some(NodeKind::QPrim { core, neg, unit }) = Option::Some(&p.node(*value).kind) {
                    let c = if *neg { format!("-{}", core) } else { core.clone() };
                    f.qprim_bounds.push((c, Some(t.clone()), unit.clone(), sp));
                }
            }
            walk(f, p, *value, false);
        }
        NodeKind::Postfix { base, ops } => {
            let nm = match &p.node(*base).kind {
                NodeKind::Ident(s) => s.clone(),
                _ => String::new(),
            };
            for o in ops {
                if o.starts_with('.') {
                    f.indices.push((nm.clone(), sp, f.current_scope));
                }
            }
            if ops.len() == 1 {
                if let Some(idx) = ops[0]
                    .strip_prefix('.')
                    .and_then(|s| s.parse::<usize>().ok())
                {
                    f.projections.push((*base, idx, sp, f.current_scope));
                }
            }
            walk(f, p, *base, false);
        }
        NodeKind::Emit(_) => {
            // T94: recorded unconditionally; `check` rejects them when the
            // resolved DCC profile declares `may_emit = false`.
            f.emit_sites.push(sp);
        }
    }
}

fn contract_items(s: &str) -> Vec<String> {
    s.split(',').map(|x| x.trim().to_string()).collect()
}

fn collect(p: &Program) -> Facts {
    let mut f = Facts::default();
    // T129: scope 0 is program scope (parent None); real scopes start at 1.
    f.next_scope = 1;
    f.scope_parents = vec![None];
    for h in &p.headers {
        match &h.kind {
            HeaderKind::Dcc(n) => {
                f.headers.insert("dcc".into());
                push_name(&mut f, n, h.span);
            }
            HeaderKind::Kappa(n) => {
                f.headers.insert("kappa".into());
                push_name(&mut f, n, h.span);
            }
            HeaderKind::Domain(v) => {
                f.headers.insert("domain".into());
                f.domains.extend(v.clone());
            }
            HeaderKind::Mode(n) => {
                f.headers.insert("mode".into());
                push_name(&mut f, n, h.span);
            }
            HeaderKind::Use { .. } => {}
        }
    }
    for t in &p.tops {
        let is_top_stmt = matches!(&t.kind, TopKind::Conjecture { name, .. } if name.starts_with("$stmt"));
        // The declaration's own name is minted in program scope; its binders
        // and body live in their own De Bruijn scope (§2.1). Top-level
        // statements share program scope.
        f.current_scope = 0;
        match &t.kind {
            TopKind::Type { name, ty } => {
                push_name(&mut f, name, t.span);
                f.aliases.insert(name.clone(), QType::parse(ty));
                if let Some(u) = unit_of(ty) {
                    f.units.insert(format!("@unit:{}", name), u);
                }
            }
            TopKind::Anchor { name, core, ty } => {
                f.anchors += 1;
                push_name(&mut f, name, t.span);
                f.types.insert((0, name.clone()), QType::parse(ty));
                f.qprim_bounds.push((core.clone(), Some(ty.clone()), unit_of(ty), t.span));
            }
            TopKind::Metric { name, .. } => push_name(&mut f, name, t.span),
            TopKind::Blanket { name, params } => {
                push_name(&mut f, name, t.span);
                for (n, ty) in params {
                    push_name(&mut f, n, t.span);
                    f.types.insert((f.current_scope, n.clone()), QType::parse(ty));
                }
            }
            TopKind::Variant { name, arms } => {
                push_name(&mut f, name, t.span);
                // T194: arm heads are scoped to their declaring variant, not
                // merged into the top-level SSA namespace. Two `Q(variant)`s
                // may thus both declare `Hit`/`Miss`; unqualified dispatch
                // resolves through the scrutinee's declared variant and
                // qualified `V::Arm` / `alias::V::Arm` heads disambiguate.
                let _ = arms;
            }
            TopKind::Pattern { name, params, ret, contract, body }
            | TopKind::Workflow { name, params, ret, contract, body } => {
                push_name(&mut f, name, t.span);
                f.current_scope = new_scope(&mut f);
                for (n, ty) in params {
                    push_name(&mut f, n, t.span);
                    f.types.insert((f.current_scope, n.clone()), QType::parse(ty));
                    // T150: container parameters are linear owned containers
                    // in the callee scope (must be consumed or returned).
                    if is_container_ty(&f.aliases, ty) {
                        f.containers.push((n.clone(), t.span, false, f.current_scope));
                    }
                }
                if !ret.is_empty() {
                    f.types.insert((f.current_scope, name.clone()), QType::parse(ret));
                }
                scan_contract(&mut f, contract);
                f.current_callee = Some(name.clone());
                // T150: the body Block's child scope is the next minted
                // scope; resolving the tail there sees body-local binds.
                let body_scope = f.next_scope;
                walk(&mut f, p, *body, false);
                // T150: a container-typed tail return transfers ownership
                // out (synthetic __ret consumption for the affine sweep).
                if let NodeKind::Block { tail: Some(tid), .. } = &p.node(*body).kind {
                    if let NodeKind::Ident(nm) = &p.node(*tid).kind {
                        if type_at(&f, body_scope, nm).map(|qt| has_container(qt)).unwrap_or(false) {
                            f.calls.push(("__ret".to_string(), vec![*tid], t.span, body_scope, f.ctx_stack.clone(), *tid));
                        }
                    }
                }
                f.current_callee = None;
            }
            TopKind::Conjecture { name, contract, body }
            | TopKind::Falsify { name, contract, body } => {
                push_name(&mut f, name, t.span);
                // T182: top-level bare container expressions discard owned
                // containers ($stmt bodies are not Block-wrapped).
                if is_top_stmt
                    && !matches!(p.node(*body).kind, NodeKind::Bind { .. })
                    && bare_container_expr(p, &f, *body)
                {
                    f.bare_drops.push(p.node(*body).span);
                }
                f.current_scope = if is_top_stmt { 0 } else { new_scope(&mut f) };
                scan_contract(&mut f, contract);
                f.current_callee = if is_top_stmt { None } else { Some(name.clone()) };
                // T208: a top-level $stmt body is a bare statement expression.
                walk(&mut f, p, *body, is_top_stmt);
                f.current_callee = None;
            }
            TopKind::Experiment { name, for_name, contract, .. } => {
                push_name(&mut f, name, t.span);
                f.current_scope = new_scope(&mut f);
                push_name(&mut f, for_name, t.span);
                scan_contract(&mut f, contract);
            }
        }
    }
    f
}

fn scan_contract(f: &mut Facts, contract: &str) {
    f.contracts.push(contract.to_string());
    for item in contract_items(contract) {
        if item.starts_with("may_emit(") {
            f.may_emit += 1;
        }
        if let Some(rest) = item.strip_prefix("budget(") {
            let n = rest.trim_end_matches(')').split_whitespace().next().unwrap_or("0");
            if let Ok(v) = n.parse::<u64>() {
                f.budgets.push(v);
            }
        }
    }
}

const GATES: [&str; 14] = [
    "E_NO_NAKED_NUM",
    "E_BOUND_OVERFLOW",
    "E_POSSIBLE_DIV_ZERO",
    "E_UNPROMOTED_ROOT",
    "E_UNPROVED_INDEX/E_UNHANDLED_MISS",
    "E_UNBOUNDED_CONTROL",
    "E_UNCONSERVED_REMAINDER/E_UNALIGNED_ZOOM",
    "E_MODAL_OR_DOMAIN_LEAK",
    "E_UNIT_MISMATCH",
    "E_GROUNDING_VIOLATION",
    "E_LOCAL_GENESIS_HARDCODE",
    "E_IMPLICIT_WALLCLOCK",
    "E_UNDECLARED_TERMINAL_STATUS",
    "E_SMAX_OR_BUDGET",
];

pub fn gate_list() -> Vec<(usize, &'static str)> {
    GATES.iter().enumerate().map(|(i, g)| (i + 1, *g)).collect()
}

/// T239: BOC Tier-2 portability component `P_gap(c) = |R \ SupportedProfiles(c)|`
/// (`docs/boc.md` §7.4, `docs/simemp.md` §7). `required` is the finite
/// required-profile set `R` bound in the invocation context before
/// evaluation; `supported` holds only profiles with admissible
/// compatibility evidence. Both sides are treated as sets (duplicates
/// collapse; support outside `R` never counts, conformance BOC-2-T06).
/// An empty/unbound `R` is malformed for sealed-gateway invocations and
/// returns `None` — `P_gap` MUST NOT default vacuously to 0 (BOC-2-T14).
/// Dormant until a BOC invocation binds `R` and evidence: no caller in
/// `qnlangc` binds a required set today, so no verdict is fabricated.
pub fn p_gap(required: &[String], supported: &[String]) -> Option<u64> {
    if required.is_empty() {
        return None;
    }
    let req: std::collections::HashSet<&str> = required.iter().map(|s| s.as_str()).collect();
    let sup: std::collections::HashSet<&str> = supported.iter().map(|s| s.as_str()).collect();
    Some(req.difference(&sup).count() as u64)
}

/// T210: deterministic gate metrics surfaced for `--verbose` telemetry.
/// Every field is an exact integer computed from the AST and resolved DCC
/// profile alone; no wall-clock or host measurement is ever recorded here.
#[derive(Clone, Debug, Default)]
pub struct GateMetrics {
    /// Canonical resolved profile identifier.
    pub profile_ident: String,
    /// Structural loop-state count (SCC-additive sum or Cartesian/uniform
    /// product, exactly as Gate 14 computed it; `u128::MAX` on overflow).
    pub s_count: u128,
    /// Profile `s_max` ceiling.
    pub s_cap: u64,
    /// Longest OP_CALL chain depth.
    pub c_depth: u64,
    /// Profile `c_max` ceiling.
    pub c_cap: u64,
    /// Profile `f_max` ceiling (the gates-only argc conjunct cap).
    pub f_max_cap: u64,
    /// Largest declared callee parameter count.
    pub max_argc: u64,
}

/// Cartesian (`qir-enc-4`) checker. Every pre-T112 caller keeps this exact
/// behavior; the target-aware variant is [`check_with_target`].
pub fn check(p: &Program, source: &str) -> Vec<Diag> {
    check_inner(p, source, false).0
}

/// Target-aware checker. `qir-enc-5` uses the SCC-additive loop-state sum at
/// Gate 14; every other target keeps the Cartesian product.
pub fn check_with_target(p: &Program, source: &str, target: &str) -> Vec<Diag> {
    check_inner(p, source, target == "qir-enc-5").0
}

/// Target-aware checker plus the deterministic [`GateMetrics`] computed
/// along the way (T210). Diagnostics are identical to [`check_with_target`].
pub fn check_with_target_and_metrics(p: &Program, source: &str, target: &str) -> (Vec<Diag>, GateMetrics) {
    check_inner(p, source, target == "qir-enc-5")
}


/// T182: one open branch/loop frame in path-sensitive affine evaluation.
enum AffineFrame {
    Branch {
        group: u32,
        base: HashSet<(usize, String)>,
        /// End-states of completed arms (index = arm), excluding the current arm.
        arm_states: Vec<HashSet<(usize, String)>>,
        /// Arm scopes aligned with `arm_states` plus the current arm last.
        arm_scopes: Vec<usize>,
        cur_arm: u32,
        cur_scope: usize,
        /// T211: arm indices terminated by `Q(break)` — they do not flow
        /// to the branch join and are excluded from join unanimity (their
        /// consumption is reconciled per-exit at the enclosing loop).
        arm_breaks: HashSet<usize>,
    },
    Loop {
        id: u32,
        body_scope: usize,
        binders: Vec<String>,
        live_out: Vec<String>,
        tail_node: Option<NodeId>,
        base: HashSet<(usize, String)>,
        /// T211: consumed-state snapshots at each `$break` targeting this
        /// loop (per-exit reconciliation at finalize).
        break_states: Vec<HashSet<(usize, String)>>,
        /// T211: body ends in an unconditional direct break (see
        /// `CtxFrame::Loop.tail_is_break`).
        tail_is_break: bool,
    },
}

/// T182: path-sensitive affine state machine over the collect-recorded
/// calls (walk order + `CtxFrame` path per call). Branch arms evaluate on
/// isolated snapshots and reconcile at joins; loop bodies may not consume
/// outer containers (loop-capture ban, with fold-binder and loop-carried
/// rebind exemptions); the final consumed set feeds the missing-drop sweep.
struct AffineState<'a> {
    f: &'a Facts,
    consumed: HashSet<(usize, String)>,
    stack: Vec<AffineFrame>,
    first_span: HashMap<(usize, String), Span>,
    /// Keys already diagnosed inconsistent at a branch join (the final
    /// missing-drop sweep must not double-report them).
    inconsistent: HashSet<(usize, String)>,
}

impl<'a> AffineState<'a> {
    fn scope_inside(&self, decl: usize, scope: usize) -> bool {
        let mut cur = Some(decl);
        while let Some(s) = cur {
            if s == scope {
                return true;
            }
            cur = self.f.scope_parents.get(s).copied().flatten();
        }
        false
    }

    fn finalize_top(&mut self, diags: &mut Vec<Diag>) {
        match self.stack.pop().expect("finalize on nonempty stack") {
            AffineFrame::Branch { group, base, mut arm_states, mut arm_scopes, arm_breaks, .. } => {
                arm_states.push(self.consumed.clone());
                // T182: arms with no recorded calls are untouched (base);
                // metadata scopes keep relevance alignment for padded arms.
                if let Some(meta) = self.f.branch_groups.get(&group) {
                    while arm_states.len() < meta.len() {
                        arm_states.push(base.clone());
                    }
                    arm_scopes = meta.clone();
                }
                let mut keys: HashSet<(usize, String)> = base.clone();
                for s in &arm_states {
                    keys.extend(s.iter().cloned());
                }
                let mut post = base;
                for k in &keys {
                    // Arms whose subtree contains the declaration are the
                    // relevant witnesses; declarations outside the branch
                    // must agree across every arm.
                    let decl_inside = arm_scopes.iter().any(|&sc| sc != usize::MAX && self.scope_inside(k.0, sc));
                    // T211: arms terminated by Q(break) do not flow to this
                    // join and are excluded from unanimity (reconciled
                    // per-exit at the enclosing loop frame instead).
                    let mut relevant: Vec<bool> = Vec::new();
                    for (idx, (s, sc)) in arm_states.iter().zip(&arm_scopes).enumerate() {
                        if arm_breaks.contains(&idx) {
                            continue;
                        }
                        if decl_inside && !(*sc != usize::MAX && self.scope_inside(k.0, *sc)) {
                            continue;
                        }
                        relevant.push(s.contains(k));
                    }
                    if relevant.is_empty() {
                        continue;
                    }
                    let all = relevant.iter().all(|&x| x);
                    let any = relevant.iter().any(|&x| x);
                    if all {
                        post.insert(k.clone());
                    } else {
                        post.remove(k);
                        if any {
                            self.inconsistent.insert(k.clone());
                            let sp = self.first_span.get(k).copied().unwrap_or(Span { line: 1, col: 1 });
                            diags.push(Diag::new(
                                "E_AFFINE_MISSING_DROP",
                                sp,
                                "governed container consumed on only some branches",
                                "consumed on every branch or on none",
                                format!("{} outstanding on a sibling branch", k.1),
                                "consume the container in every arm or move consumption after the join",
                            ));
                        }
                    }
                }
                self.consumed = post;
            }
            AffineFrame::Loop { body_scope, base, break_states, tail_is_break, .. } => {
                // Keep loop-external state; retain consumptions of
                // containers declared inside the loop (for the sweep) and
                // captured attempts (already diagnosed; avoid a duplicate
                // missing-drop from the sweep).
                let mut post = base.clone();
                for k in self.consumed.iter() {
                    if self.scope_inside(k.0, body_scope) || !base.contains(k) {
                        post.insert(k.clone());
                    }
                }
                // T211 per-exit reconciliation: a container first declared
                // inside this body must be consumed on EVERY reachable
                // exit — each recorded $break snapshot and the
                // fallthrough/latch path (unless the body ends in an
                // unconditional direct break). This replaces the T198 v1
                // blanket ban on body-local containers in break loops.
                let mut inside_keys: HashSet<(usize, String)> = HashSet::new();
                for s in &break_states {
                    for k in s {
                        if self.scope_inside(k.0, body_scope) {
                            inside_keys.insert(k.clone());
                        }
                    }
                }
                for k in self.consumed.iter() {
                    if self.scope_inside(k.0, body_scope) {
                        inside_keys.insert(k.clone());
                    }
                }
                for (name, _, _, cscope) in &self.f.containers {
                    if self.scope_inside(*cscope, body_scope) {
                        inside_keys.insert((*cscope, name.clone()));
                    }
                }
                for k in &inside_keys {
                    let on_all_breaks = break_states.iter().all(|s| s.contains(k));
                    let ok = on_all_breaks && (tail_is_break || self.consumed.contains(k));
                    if ok {
                        post.insert(k.clone());
                    } else {
                        post.remove(k);
                        // A branch join may already have diagnosed this key
                        // as inconsistent; do not double-report.
                        if !self.inconsistent.contains(k) {
                            self.inconsistent.insert(k.clone());
                            let sp = self.first_span.get(k).copied().unwrap_or(Span { line: 1, col: 1 });
                            diags.push(Diag::new(
                                "E_AFFINE_MISSING_DROP",
                                sp,
                                "governed container consumed on only some loop exits",
                                "consumed on every loop exit (each Q(break) and the fallthrough)",
                                format!("{} outstanding on a loop exit", k.1),
                                "consume the container before Q(break) and on the latch path, or declare it outside the loop",
                            ));
                        }
                    }
                }
                self.consumed = post;
            }
        }
    }

    fn adjust(&mut self, ctx: &[CtxFrame], diags: &mut Vec<Diag>) {
        // Common prefix by frame identity (branch group / loop id).
        let mut common = 0usize;
        while common < self.stack.len() && common < ctx.len() {
            let m = matches!(
                (&self.stack[common], &ctx[common]),
                (AffineFrame::Branch { group: g1, .. }, CtxFrame::Arm { group: g2, .. }) if g1 == g2
            ) || matches!(
                (&self.stack[common], &ctx[common]),
                (AffineFrame::Loop { id: l1, .. }, CtxFrame::Loop { id: l2, .. }) if l1 == l2
            );
            if m {
                common += 1;
            } else {
                break;
            }
        }
        while self.stack.len() > common {
            self.finalize_top(diags);
        }
        // Arm transition inside a surviving branch frame.
        if common > 0 {
            if let (Some(AffineFrame::Branch { base, arm_states, arm_scopes, cur_arm, cur_scope, .. }), CtxFrame::Arm { arm, scope, .. }) =
                (self.stack.last_mut(), &ctx[common - 1])
            {
                if *arm != *cur_arm {
                    while arm_states.len() < *cur_arm as usize {
                        arm_states.push(base.clone());
                        arm_scopes.push(usize::MAX);
                    }
                    arm_states.push(self.consumed.clone());
                    self.consumed = base.clone();
                    *cur_arm = *arm;
                    *cur_scope = *scope;
                    arm_scopes.push(*scope);
                }
            }
        }
        // Push frames for the remaining ctx suffix.
        while self.stack.len() < ctx.len() {
            match &ctx[self.stack.len()] {
                CtxFrame::Arm { group, arm, scope } => {
                    let base = self.consumed.clone();
                    self.stack.push(AffineFrame::Branch {
                        group: *group,
                        arm_states: vec![base.clone(); *arm as usize],
                        arm_scopes: {
                            let mut v = vec![usize::MAX; *arm as usize];
                            v.push(*scope);
                            v
                        },
                        base,
                        cur_arm: *arm,
                        cur_scope: *scope,
                        arm_breaks: HashSet::new(),
                    });
                }
                CtxFrame::Loop { id, body_scope, binders, live_out, tail_node, tail_is_break } => {
                    self.stack.push(AffineFrame::Loop {
                        id: *id,
                        body_scope: *body_scope,
                        binders: binders.clone(),
                        live_out: live_out.clone(),
                        tail_node: *tail_node,
                        base: self.consumed.clone(),
                        break_states: Vec::new(),
                        tail_is_break: *tail_is_break,
                    });
                }
            }
        }
    }

    /// T182 loop-capture test for a consuming call under the innermost
    /// loop frame: outer containers (declared outside the innermost loop
    /// body) may not be consumed per-iteration — except fold binders and
    /// loop-carried rebinds (direct `Bind` of the same name in the body).
    fn captured(&self, key: &(usize, String), call_id: NodeId, parent: &HashMap<NodeId, NodeId>, prog: &Program, version_producing: bool) -> bool {
        let frame = self.stack.iter().rev().find_map(|fr| match fr {
            AffineFrame::Loop { body_scope, binders, live_out, tail_node, .. } => {
                Some((*body_scope, binders, live_out, *tail_node))
            }
            AffineFrame::Branch { .. } => None,
        });
        let Some((body_scope, binders, live_out, tail_node)) = frame else { return false };
        if binders.contains(&key.1) {
            return false;
        }
        if self.scope_inside(key.0, body_scope) {
            return false;
        }
        // T182 carried-version exemption (version-producing ops only):
        // `arr_set`/`store`/`batch` results flowing into the loop tail (or
        // rebound under the same name) form the legitimate builder chain;
        // drops and user-call moves never qualify.
        if version_producing {
            if tail_node == Some(call_id) {
                return false;
            }
            if let Some(&pid) = parent.get(&call_id) {
                if let NodeKind::Bind { target, value, .. } = &prog.node(pid).kind {
                    if *value == call_id && (target == &key.1 || live_out.contains(target)) {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn note_consume(&mut self, key: (usize, String), sp: Span) {
        self.first_span.entry(key.clone()).or_insert(sp);
        self.consumed.insert(key);
    }
}

/// T182: child -> parent links over the arena (canonical child fields).
fn parent_map(p: &Program) -> HashMap<NodeId, NodeId> {
    let mut m = HashMap::new();
    for (id, node) in p.arena.iter().enumerate() {
        let id = id as NodeId;
        let mut kids: Vec<NodeId> = Vec::new();
        match &node.kind {
            NodeKind::Tuple(xs) | NodeKind::Call { args: xs, .. } => kids.extend(xs.iter().copied()),
            NodeKind::Split { scrut, t, f } => kids.extend([*scrut, *t, *f]),
            NodeKind::If { cond, t, f } => kids.extend([*cond, *t, *f]),
            NodeKind::Match { scrut, arms } => {
                kids.push(*scrut);
                kids.extend(arms.iter().map(|(_, e)| *e));
            }
            NodeKind::Fold { seq, over, init, body, .. } => kids.extend([*seq, *over, *init, *body]),
            NodeKind::Loop { body, .. } => kids.push(*body),
            NodeKind::Break { value } => {
                if let Some(v) = value {
                    kids.push(*v);
                }
            }
            NodeKind::Load { tbl, key, or_else, .. } => {
                kids.push(*tbl);
                kids.push(*key);
                if let Some(b) = or_else {
                    kids.push(*b);
                }
            }
            NodeKind::Binary { lhs, rhs, .. } => kids.extend([*lhs, *rhs]),
            NodeKind::Range { lo, hi, .. } => kids.extend([*lo, *hi]),
            NodeKind::Bind { value, .. } => kids.push(*value),
            NodeKind::Postfix { base, .. } => kids.push(*base),
            NodeKind::Block { stmts, tail } => {
                kids.extend(stmts.iter().copied());
                if let Some(t) = tail {
                    kids.push(*t);
                }
            }
            _ => {}
        }
        for c in kids {
            m.insert(c, id);
        }
    }
    m
}

fn check_inner(p: &Program, source: &str, scc_additive: bool) -> (Vec<Diag>, GateMetrics) {
    let mut f = collect(p);
    // T94: resolve the closed DCC registry entry; an unregistered identifier
    // falls back to the baseline for the remaining gates (G10 reports it).
    f.dcc = crate::dcc::profile_of(p).unwrap_or_default();
    let mut d = Vec::new();
    // T210: deterministic metrics, filled as the gates compute them.
    let mut gm = GateMetrics {
        profile_ident: f.dcc.ident.clone(),
        s_count: 0,
        s_cap: f.dcc.s_max,
        c_depth: 0,
        c_cap: f.dcc.c_max,
        f_max_cap: f.dcc.f_max,
        max_argc: 0,
    };

    // §8.2 / T56 / T150: OP_CALL/OP_RET transfer integers and, since the
    // `rtag = 2` linear container convention (§8.2.1, T149), admissible
    // scalar-element containers by affine move. Inadmissible container
    // shapes (nested containers, non-scalar elements, missing cap) stay
    // fail-closed here instead of silently arriving as integer 0.
    for t in &p.tops {
        match &t.kind {
            TopKind::Pattern { name, params, ret, .. }
            | TopKind::Workflow { name, params, ret, .. } => {
                for (pn, ty) in params {
                    if is_container_ty(&f.aliases, ty) && !container_call_admissible(&f.aliases, ty) {
                        d.push(Diag::new(
                            "E_UNSUPPORTED_CALL_CONTAINER",
                            t.span,
                            "linear container as call parameter",
                            "a scalar parameter or an admissible scalar-element container",
                            format!("{} : {}", pn, ty),
                            "allocate and drop the container inside the callee, or pass scalar data",
                        ));
                    }
                }
                if !ret.is_empty() && is_container_ty(&f.aliases, ret) && !container_call_admissible(&f.aliases, ret) {
                    d.push(Diag::new(
                        "E_UNSUPPORTED_CALL_CONTAINER",
                        t.span,
                        "linear container as call return type",
                        "a scalar return type or an admissible scalar-element container",
                        ret.clone(),
                        "return scalar data; containers cannot cross OP_RET",
                    ));
                }
                let _ = name;
            }
            _ => {}
        }
    }

    // §5.2 / T56: Q(2:split) lowers both arms into a guarded CMP/MUL/ADD sum;
    // a container arm cannot be multiplied/added and must be rejected here.
    for (arm, scope, sp) in &f.splits {
        if expr_is_container(p, &f, *scope, *arm) {
            d.push(Diag::new(
                "E_UNSUPPORTED_SPLIT_CONTAINER",
                *sp,
                "linear container returned from Q(2:split) arm",
                "a scalar T/F arm result",
                "Q(array)/Q(table) arm",
                "return scalar data from both arms; keep containers in Bind statements",
            ));
        }
    }

    // Standing invariant: SSA names are never rebound.
    let mut seen: HashMap<(usize, String), Span> = HashMap::new();
    for (n, sp, scope) in &f.names {
        if n.starts_with("$stmt") {
            continue;
        }
        // T129: duplicate detection groups by root (top) scope, as before —
        // block child scopes share their top's root.
        let key = (scope_root(&f, *scope), n.clone());
        if let Some(first) = seen.get(&key) {
            d.push(Diag::new(
                "E_NAMESPACE_COLLISION",
                *sp,
                "SSA name minted twice in the same binder scope",
                &format!("fresh name (first mint at {})", first),
                n,
                "mint a fresh name; SSA names are never rebound within a scope",
            ));
        } else {
            seen.insert(key, *sp);
        }
    }

    // G1 is enforced at the parser's `primary`: a Num token there is a naked
    // literal. Valid Q(k) anchors carry a numeric core but are not G1 errors.

    // G2 — declared bounds and type declarations.
    let mut declared: HashSet<&str> = f.aliases.keys().map(|s| s.as_str()).collect();
    declared.extend(
        f.types
            .iter()
            .filter(|((sc, _), _)| *sc == 0)
            .map(|((_, n), _)| n.as_str()),
    );
    for (core, ty, _unit, sp) in &f.qprim_bounds {
        if let Some(t) = ty {
            // T112: resolve aliases inside a contract suffix before reading
            // the declared Qm interval; a `T![...]` alias is no longer erased.
            let resolved = QType::parse(t).resolve(&f.aliases);
            if let Some((lo, hi)) = declared_qm(&resolved) {
                if let Some(v) = num(core) {
                    if !(lo..=hi).contains(&v) {
                        d.push(Diag::new(
                            "E_BOUND_OVERFLOW",
                            *sp,
                            "value outside declared qtype bound",
                            &format!("{} in [{}..{}]", core, lo, hi),
                            core,
                            "widen the declared bound explicitly or use an in-range anchor",
                        ));
                    }
                }
            } else if !declared.contains(t.as_str()) && !is_builtin_qtype(t) {
                d.push(Diag::new(
                    "E_BOUND_OVERFLOW",
                    *sp,
                    "undeclared bound/type",
                    "a Q(type) name or a §4 qtype",
                    t,
                    "declare the type with Q(type) before use",
                ));
            }
        }
    }

    // G2 (T81): static tuple field projection. Reject only statically known
    // out-of-range indices and statically known non-tuple bases. Arrays/tables
    // stay with G5 (E_UNPROVED_INDEX); unknown bases stay admitted so the
    // lowering/QnIR path is unchanged for untyped expressions.
    for (base, idx, sp, scope) in &f.projections {
        match static_proj_base(p, &f, *scope, *base) {
            ProjShape::Tuple(n, _) if *idx >= n => {
                d.push(Diag::new(
                    "E_BOUND_OVERFLOW",
                    *sp,
                    "static tuple field index outside declared arity",
                    &format!("0 <= idx < {}", n),
                    idx.to_string(),
                    "use a declared tuple field or widen the declared Q(tuple)<...>",
                ));
            }
            ProjShape::Scalar => {
                d.push(Diag::new(
                    "E_BOUND_OVERFLOW",
                    *sp,
                    "tuple field projection on a statically non-tuple value",
                    "Q(tuple)<...> base",
                    "scalar qtype",
                    "project only a value with a declared tuple qtype",
                ));
            }
            _ => {}
        }
    }

    // G3 — division without a nonzero proof.
    for (name, _, sp, ..) in &f.calls {
        if name == "div_euc" || name == "mod_euc" || name == "div" {
            if !f.contracts.iter().any(|c| c.contains("nonzero")) {
                d.push(Diag::new(
                    "E_POSSIBLE_DIV_ZERO",
                    *sp,
                    "quotient without nonzero proof",
                    "an explicit nonzero proof contract",
                    name,
                    "supply a nonzero proof before the quotient",
                ));
            }
        }
    }

    // G4 — negative even root without a promote contract item (T233: AST witness;
    // a textual PROMOTE in a string literal or comment authorizes nothing).
    // Generic `call` forms carry the callee ident in args[0], so the effective
    // name is resolved exactly as T209 does for may_emit/halt_with below.
    for (name, args, sp, ..) in &f.calls {
        let eff: &str = if name == "call" {
            match args.first() {
                Some(a0) => match &p.node(*a0).kind {
                    NodeKind::Ident(s) => s.as_str(),
                    _ => name.as_str(),
                },
                None => name.as_str(),
            }
        } else {
            name.as_str()
        };
        if eff == "root" || eff == "sqrt" {
            if !f.contracts.iter().any(|c| contract_items(c).iter().any(|i| i == "promote")) {
                d.push(Diag::new(
                    "E_UNPROMOTED_ROOT",
                    *sp,
                    "negative even root at exit",
                    "a promote contract item",
                    eff,
                    "declare the promote contract item explicitly",
                ));
            }
            let _ = args;
        }
    }

    // G5 — unproved index / unhandled load miss.
    for (has_else, sp) in &f.loads {
        if !has_else {
            d.push(Diag::new("E_UNHANDLED_MISS", *sp, "Q(load) without or_else", "or_else block", "absent", "declare an or_else fallback"));
        }
    }
    // T234: the substring "proof" exemption is removed — no proof contract
    // item exists in the parser's closed set, so it could fire only
    // incidentally (e.g. Qs(proof, x)). Container indices reject fail-closed
    // until a sanctioned AST proof item is designed.
    for (nm, sp, scope) in &f.indices {
        if type_at(&f, *scope, nm).map(has_container).unwrap_or(false) {
            d.push(Diag::new("E_UNPROVED_INDEX", *sp, "indexed access without proof", "a sanctioned proof item (none exists yet)", nm, "declare an or_else fallback; no proof item exists yet"));
        }
    }

    // G6 — bounded control.
    for (seq, cap, sp) in &f.folds {
        if !cap {
            d.push(Diag::new("E_UNBOUNDED_CONTROL", *sp, "fold over container without cap(N)", "a Q(array)/Q(table) with cap(N)", seq, "declare cap(N) on the folded container"));
        }
    }
    for (trip, sp) in &f.loops {
        if *trip == 0 {
            d.push(Diag::new("E_UNBOUNDED_CONTROL", *sp, "zero trip ceiling", "trip(K) with K > 0", "0", "declare a positive trip ceiling"));
        }
    }

    // G7 — remainder/zoom conservation.
    for (args, sp) in &f.zoom_args {
        if args.len() == 2 {
            let z = &args[1];
            let ok = matches!(&p_node_kind(p, *z), NodeKind::Ident(s) if s == "z_min")
                || matches!(&p_node_kind(p, *z), NodeKind::QPrim { core, .. } if core == "0");
            if !ok {
                d.push(Diag::new("E_UNALIGNED_ZOOM", *sp, "zoom selector is not z_min", "z_min", format!("{:?}", p_node_kind(p, *z)), "zoom only at the declared minimal zoom"));
            }
        }
    }

    // T209: AST-accurate may_emit / halt_with sites by effective callee
    // name (generic `call` forms carry the callee ident in args[0]);
    // contract-tag authorizations remain counted in `f.may_emit`.
    let eff_is = |name: &str, args: &[NodeId], want: &str| -> bool {
        if name == "call" {
            if let Some(a0) = args.first() {
                if let NodeKind::Ident(s) = &p.node(*a0).kind {
                    return s == want;
                }
            }
        }
        name == want
    };
    let may_emit_expr_spans: Vec<Span> = f.calls.iter()
        .filter_map(|(name, args, sp, ..)| eff_is(name, args, "may_emit").then_some(*sp))
        .collect();
    let halt_with_spans: Vec<Span> = f.calls.iter()
        .filter_map(|(name, args, sp, ..)| eff_is(name, args, "halt_with").then_some(*sp))
        .collect();

    // G8 — modal/domain leakage.
    for (name, _, sp, ..) in &f.calls {
        if name == "$domain_leak" {
            d.push(Diag::new("E_MODAL_OR_DOMAIN_LEAK", *sp, "Qs identifier inside abiotic Qchem example", "Qchem/Qm identifiers only", "Qs name", "remove the Qs identifier from the Qchem domain"));
        }
    }
    if let Some(i) = f.domains.iter().position(|x| x == "Qs" || x == "Qlog") {
        let _ = i;
        if f.may_emit == 0 && may_emit_expr_spans.is_empty() {
            d.push(Diag::new("E_GROUNDING_VIOLATION", Span { line: 1, col: 1 }, "Qs/Qlog domain without may_emit", "may_emit(...) authorization", "absent", "authorize emission explicitly"));
        }
    }

    // G9 — unit mismatch.
    for node in &p.arena {
        if let NodeKind::Binary { op, lhs, rhs } = &node.kind {
            if op == "+" || op == "-" {
                let ln = p_node_name(p, *lhs);
                let rn = p_node_name(p, *rhs);
                if let (Some(lu), Some(ru)) = (f.units.get(&format!("@unit:{}", ln)), f.units.get(&format!("@unit:{}", rn))) {
                    if lu != ru {
                        d.push(Diag::new("E_UNIT_MISMATCH", node.span, "mixed Qphy units", lu, ru, "align units before the operation"));
                    }
                }
            }
        }
    }

    // G10 — grounding declarations.
    for h in ["dcc", "kappa", "domain", "mode"] {
        if !f.headers.contains(h) {
            d.push(Diag::new("E_GROUNDING_VIOLATION", Span { line: 1, col: 1 }, "missing grounding header", h, "absent", "declare the header explicitly"));
        }
    }
    // T94: the Q(dcc) identifier is closed over the registry (docs/dcc_profile.md §3).
    if let Some(id) = crate::dcc::dcc_ident(p) {
        if crate::dcc::for_ident(id).is_none() {
            d.push(Diag::new("E_GROUNDING_VIOLATION", Span { line: 1, col: 1 },
                "unregistered Q(dcc) identifier", "a registered DCC profile", id,
                "register the profile in docs/dcc_profile.md"));
        }
    }

    // G11 — local genesis.
    // T209: AST scan — a textual "Q(0)" (e.g. inside a Q(use) path string)
    // is not a genesis use; only a real QPrim node counts.
    if f.anchors == 0 && p.arena.iter().any(|n| matches!(&n.kind, NodeKind::QPrim { core, .. } if core == "0")) {
        d.push(Diag::new("E_LOCAL_GENESIS_HARDCODE", Span { line: 1, col: 1 }, "genesis used without Q(anchor)", "Q(anchor) declaration", "absent", "declare a local genesis anchor"));
    }

    // G12 — implicit wallclock.
    for (name, _, sp, ..) in &f.calls {
        if name.starts_with("$wallclock:") {
            d.push(Diag::new("E_IMPLICIT_WALLCLOCK", *sp, "host time reference", "an explicit declared budget", name, "remove host time and declare work units"));
        }
    }

    // G13 — terminal status authorization.
    let authorized = f.may_emit > 0 || !may_emit_expr_spans.is_empty();
    for sp in &halt_with_spans {
        if !authorized {
            d.push(Diag::new("E_UNDECLARED_TERMINAL_STATUS", *sp, "terminal exit without may_emit", "may_emit(...) authorization", "absent", "authorize the terminal receipt"));
        }
    }
    // T94: a `may_emit = false` DCC profile forbids emission outright,
    // regardless of any declared may_emit(...) tag.
    if !f.dcc.may_emit {
        for sp in &f.emit_sites {
            d.push(Diag::new("E_UNDECLARED_TERMINAL_STATUS", *sp, "emit under a may_emit=false DCC profile", "a profile permitting emission", "emit", "use a profile with may_emit"));
        }
        for sp in &halt_with_spans {
            d.push(Diag::new("E_UNDECLARED_TERMINAL_STATUS", *sp, "Q(halt_with) under a may_emit=false DCC profile", "a profile permitting emission", "halt_with", "use a profile with may_emit"));
        }
        if f.may_emit > 0 {
            d.push(Diag::new("E_UNDECLARED_TERMINAL_STATUS", Span { line: 1, col: 1 }, "may_emit(...) under a may_emit=false DCC profile", "a profile permitting emission", "may_emit(...)", "use a profile with may_emit"));
        }
        for sp in &may_emit_expr_spans {
            d.push(Diag::new("E_UNDECLARED_TERMINAL_STATUS", *sp, "may_emit(...) under a may_emit=false DCC profile", "a profile permitting emission", "may_emit(...)", "use a profile with may_emit"));
        }
    }

    // G14 — structural/budget ceiling (T112). `![budget(W U)]` is a work
    // quantity, never a state count: it is checked against the declared
    // `work_budget` only when the profile declares one. `lower.rs` remains the
    // authority for `B_hat <= declared budget`. The profile's `s_max` governs
    // the structural loop-state count below, not the work budget.
    for b in &f.budgets {
        if let Some(wb) = f.dcc.work_budget {
            if *b > wb {
                d.push(Diag::new("E_SMAX_OR_BUDGET", Span { line: 1, col: 1 }, "budget above declared work_budget", &format!("budget <= {} U", wb), format!("{} U", b), "lower the declared budget or raise the declared work_budget"));
            }
        }
    }
    for (trip, sp) in &f.loops {
        if *trip > f.dcc.s_max {
            d.push(Diag::new("E_SMAX_OR_BUDGET", *sp, "trip ceiling above S_max", &format!("trip(K) with K <= {}", f.dcc.s_max), trip.to_string(), "lower the declared trip ceiling"));
        }
        // T139: under a trip_ceiling > 1 profile, Q(loop) lowers to a real
        // BR back-edge loop whose runtime traversals are bounded by the
        // profile ceiling — a declared trip(K) above it would die mid-loop
        // at runtime, so reject statically. Trip-1 profiles keep the legacy
        // unrolled path (no back-edge exists to bound).
        if f.dcc.trip_ceiling > 1 && *trip > f.dcc.trip_ceiling as u64 {
            d.push(Diag::new("E_SMAX_OR_BUDGET", *sp, "trip(K) above profile trip_ceiling", &format!("trip(K) <= {}", f.dcc.trip_ceiling), trip.to_string(), "lower the declared trip or select a wider profile"));
        }
    }
    // T140: under a trip_ceiling > 1 profile, Q(fold) lowers to a real BR
    // back-edge loop (T139 shape), so a statically declared literal fold
    // range wider than the ceiling would die mid-loop at runtime — reject
    // statically. Dynamic ranges carry no static count (see `fold_iters`).
    // Trip-1 profiles keep the legacy unrolled fold (Stage-1 `[1..<14]`
    // and friends are untouched).
    if f.dcc.trip_ceiling > 1 {
        for (iters, sp) in &f.fold_trips {
            if *iters > f.dcc.trip_ceiling as u64 {
                d.push(Diag::new("E_SMAX_OR_BUDGET", *sp, "fold iterations above profile trip_ceiling", &format!("fold iterations <= {}", f.dcc.trip_ceiling), iters.to_string(), "narrow the declared range or select a wider profile"));
            }
        }
    }
    // T94/T112: the declared trip product (Cartesian, `qir-enc-4`) or the
    // SCC-additive sum (`qir-enc-5`) must fit the profile's structural S_max.
    if scc_additive {
        let sum = loop_state_count(p, true, f.dcc.trip_ceiling > 1, f.dcc.trip_ceiling);
        gm.s_count = sum;
        if sum > f.dcc.s_max as u128 {
            d.push(Diag::new("E_SMAX_OR_BUDGET", Span { line: 1, col: 1 }, "SCC-additive loop state sum above S_max", &format!("sum <= {} states", f.dcc.s_max), format!("{} states", sum), "reduce trip counts or nested loop sites in one SCC"));
        }
    } else if f.dcc.trip_ceiling > 1 {
        // T182: under a trip_ceiling > 1 profile every emitted back-edge
        // (loops and literal/dynamic folds) prices at the uniform profile
        // factor (trip_ceiling + 1), matching QnIR's pre-DP gate.
        let sites = (f.loops.len() as u32).saturating_add(count_fold_nodes(p) as u32);
        let factor = (f.dcc.trip_ceiling as u128) + 1;
        let product = factor.checked_pow(sites);
        gm.s_count = product.unwrap_or(u128::MAX);
        match product {
            Some(v) if v <= f.dcc.s_max as u128 => {}
            Some(v) => {
                d.push(Diag::new("E_SMAX_OR_BUDGET", Span { line: 1, col: 1 }, "loop state product above S_max", &format!("product <= {} states", f.dcc.s_max), format!("{} states", v), "reduce trip counts or nesting"));
            }
            None => {
                d.push(Diag::new("E_SMAX_OR_BUDGET", Span { line: 1, col: 1 }, "loop state product overflows S_max", &format!("product <= {} states", f.dcc.s_max), "overflow", "reduce trip counts or nesting"));
            }
        }
    } else {
        let mut product: u128 = 1;
        for (trip, _) in &f.loops {
            product = match product.checked_mul((*trip as u128) + 1) {
                Some(v) => v,
                None => {
                    d.push(Diag::new("E_SMAX_OR_BUDGET", Span { line: 1, col: 1 }, "loop state product overflows S_max", &format!("product <= {} states", f.dcc.s_max), "overflow", "reduce trip counts or nesting"));
                    u128::MAX
                }
            };
        }
        gm.s_count = product;
        if product > f.dcc.s_max as u128 {
            d.push(Diag::new("E_SMAX_OR_BUDGET", Span { line: 1, col: 1 }, "loop state product above S_max", &format!("product <= {} states", f.dcc.s_max), format!("{} states", product), "reduce trip counts or nesting"));
        }
    }
    // T94: declared call-chain depth and frame argument ceiling. Depth is the
    // longest OP_CALL chain (NOT the callee count: the Stage-1 driver declares
    // 24 callees at depth 1). Cycles are rejected by depth growth.
    {
        let callee_set: HashSet<String> = p
            .tops
            .iter()
            .filter_map(|t| match &t.kind {
                TopKind::Pattern { name, .. }
                | TopKind::Workflow { name, .. }
                | TopKind::Falsify { name, .. } => Some(name.clone()),
                _ => None,
            })
            .collect();
        let mut depth: HashMap<String, u64> = HashMap::new();
        for _ in 0..=callee_set.len() {
            let mut changed = false;
            for (caller, callee) in &f.call_edges {
                if !callee_set.contains(callee) {
                    continue;
                }
                let base = match caller {
                    None => 0,
                    Some(c) => depth.get(c).copied().unwrap_or(0),
                };
                if caller.is_none() || base > 0 {
                    let want = base + 1;
                    if depth.get(callee).copied().unwrap_or(0) < want {
                        depth.insert(callee.clone(), want);
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let max_depth = depth.values().copied().max().unwrap_or(0);
        gm.c_depth = max_depth;
        if max_depth > f.dcc.c_max {
            d.push(Diag::new("E_SMAX_OR_BUDGET", Span { line: 1, col: 1 }, "call-chain depth above C_max", &format!("depth <= {}", f.dcc.c_max), format!("depth = {}", max_depth), "flatten the call chain or raise the profile"));
        }
        let max_argc = p
            .tops
            .iter()
            .filter_map(|t| match &t.kind {
                TopKind::Pattern { params, .. } | TopKind::Workflow { params, .. } => Some(params.len() as u64),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        gm.max_argc = max_argc;
        if max_argc > f.dcc.f_max {
            d.push(Diag::new("E_SMAX_OR_BUDGET", Span { line: 1, col: 1 }, "frame arguments above F_max", &format!("argc <= {}", f.dcc.f_max), format!("argc = {}", max_argc), "reduce the callee's declared parameters"));
        }
    }

    // §5.2 built-in signature arities.
    for (name, args, sp, ..) in &f.calls {
        let expected = match name.as_str() {
            "metric_dot" | "store" | "2:cons" | "3:cmp" | "4:zoom_cmp" | "arr_get" => Some(2),
            "reuse" | "drop" | "halt_with" | "cut" | "2:chirality" | "arr_len" => Some(1),
            "band" | "bor" | "bxor" | "bshl" | "bshr" | "hash" | "div_euc" | "mod_euc" => Some(2),
            "arr_set" => Some(3),
            _ => None,
        };
        if let Some(n) = expected {
            if args.len() != n {
                d.push(Diag::new("E_BUILTIN_ARITY", *sp, "built-in signature arity mismatch", format!("{} argument(s)", n), format!("{}", args.len()), "match the §5.2 signature"));
            }
        }
    }

    // §6.2 bootstrap-profile refinements (v0.1.0-draft.4): static byte bound
    // for Q(hash) and shift-width / declared-width compatibility.
    for (name, args, sp, scope, ..) in &f.calls {
        if name == "hash" && args.len() == 2 {
            let b = match &p.node(args[1]).kind {
                NodeKind::QPrim { core, neg: false, .. } => core.parse::<u64>().ok(),
                _ => None,
            };
            match b {
                Some(v) if (1..=65536).contains(&v) => {}
                other => d.push(Diag::new(
                    "E_BOUND_OVERFLOW", *sp, "invalid Q(hash) byte bound",
                    "1 <= b_bnd <= 65536", other.map(|v| v.to_string()).unwrap_or_else(|| "non-static".into()),
                    "declare a static INT_POS byte bound Q(k)",
                )),
            }
        }
        if matches!(name.as_str(), "bshl" | "bshr") && args.len() == 2 {
            let ty = match &p.node(args[0]).kind {
                NodeKind::Ident(s) => type_at(&f, *scope, s).cloned(),
                _ => None,
            };
            let w = match ty {
                Some(QType::UInt { bits }) => Some(bits as u32),
                _ => None,
            };
            if let (Some(w), NodeKind::QPrim { core, neg: false, .. }) =
                (w, &p.node(args[1]).kind)
            {
                if let Ok(s) = core.parse::<u64>() {
                    if s >= w as u64 {
                        d.push(Diag::new(
                            "E_SMAX_OR_BUDGET", *sp, "shift amount reaches declared width",
                            format!("s < w = {}", w), s.to_string(), "declare a shift below the operand width",
                        ));
                    }
                }
            }
        }
    }

    // T194: unary `~` and unary `-` static operand gates. `~` requires a
    // declared fixed-width `u8`/`u16`/`u32`/`u64` operand (its mask is
    // `2^w - 1`); unary `-` requires a declared scalar operand.
    for (name, args, sp, scope, ..) in &f.calls {
        if !matches!(name.as_str(), "tilde" | "unary_minus") || args.len() != 1 {
            continue;
        }
        let ty = match &p.node(args[0]).kind {
            NodeKind::Ident(s) => type_at(&f, *scope, s).map(|t| t.resolve(&f.aliases)),
            NodeKind::QPrim { .. } => None,
            _ => None,
        };
        if name == "tilde" {
            // The width must come from a declared operand type: the lowering
            // masks by the enclosing declared width, so a bare literal operand
            // would otherwise be admitted here and fail the QnIR width check
            // at run time. Bind the literal first.
            let w = match &ty {
                Some(QType::UInt { bits }) => Some(*bits),
                _ => None,
            };
            if !matches!(w, Some(8) | Some(16) | Some(32) | Some(64)) {
                d.push(Diag::new(
                    "E_BOUND_OVERFLOW",
                    *sp,
                    "unary `~` requires a fixed-width unsigned operand",
                    "u8 / u16 / u32 / u64",
                    "non-fixed-width or undeclared operand",
                    "annotate the operand with a fixed-width unsigned qtype",
                ));
            }
        } else {
            let ok = match &ty {
                Some(t) => t.is_known_scalar(),
                None => matches!(&p.node(args[0]).kind, NodeKind::QPrim { .. }),
            };
            if !ok {
                d.push(Diag::new(
                    "E_BOUND_OVERFLOW",
                    *sp,
                    "unary `-` requires a scalar operand",
                    "a declared scalar qtype",
                    "container or undeclared operand",
                    "annotate the operand with a declared scalar qtype",
                ));
            }
        }
    }

    // §5.2 / §6.2 array reads and linear update: receiver must be a
    // `Q(array)<T,cap(N)>`; `idx` is `u64`; `v` is `T`; a static index is
    // checked against `N`, and a static `Q(arr_set)` value against `elem_bnd`.
    for (name, args, sp, scope, ..) in &f.calls {
        if !matches!(name.as_str(), "arr_len" | "arr_get" | "arr_set") || args.is_empty() {
            continue;
        }
        let parts = match &p.node(args[0]).kind {
            NodeKind::Ident(s) => {
                let rty = type_at(&f, *scope, s).map(|t| t.resolve(&f.aliases));
                let parts = rty.as_ref().and_then(|t| t.array_parts());
                if rty.is_some() && parts.is_none() {
                    d.push(Diag::new(
                        "E_BOUND_OVERFLOW",
                        *sp,
                        "array built-in applied to a non-array receiver",
                        "Q(array)<T, cap(N)>",
                        type_at(&f, *scope, s).map(|t| format!("{:?}", t)).unwrap_or_default(),
                        "bind the value with a declared Q(array)<T, cap(N)> type",
                    ));
                }
                parts
            }
            NodeKind::Ctor { name, args: cargs } if name == "arr_new" => {
                let elem = cargs.split('|').next().unwrap_or("").trim().to_string();
                cargs
                    .find("cap(")
                    .and_then(|i| cargs[i + 4..].split(')').next())
                    .and_then(|n| n.trim().parse::<u64>().ok())
                    .map(|c| (QType::parse(&elem), c))
            }
            _ => {
                d.push(Diag::new(
                    "E_BOUND_OVERFLOW",
                    *sp,
                    "array built-in receiver is not a Q(array)",
                    "a Q(array)<T, cap(N)> value",
                    "non-array expression",
                    "bind the container first, then read or update it",
                ));
                None
            }
        };
        let Some((elem, cap)) = parts else { continue };

        if name != "arr_len" {
            if let Some(idx) = args.get(1) {
                if let Some(t) = match &p.node(*idx).kind {
                    NodeKind::Ident(s) => type_at(&f, *scope, s),
                    _ => None,
                } {
                    if t.resolve(&f.aliases) != (QType::UInt { bits: 64 }) {
                        d.push(Diag::new(
                            "E_BOUND_OVERFLOW",
                            *sp,
                            "array index is not u64",
                            "idx : u64",
                            format!("{:?}", t),
                            "declare the index as u64",
                        ));
                    }
                }
                if let Some(v) = static_qprim(p, *idx) {
                    if v < 0 || v >= cap as i128 {
                        d.push(Diag::new(
                            "E_BOUND_OVERFLOW",
                            *sp,
                            "static array index outside declared cap(N)",
                            &format!("0 <= idx < {}", cap),
                            v.to_string(),
                            "use an in-bounds index or a dynamic index with a runtime guard",
                        ));
                    }
                }
            }
        }

        if name == "arr_set" {
            if let Some(vn) = args.get(2) {
                if let (Some(v), Some((lo, hi))) = (static_qprim(p, *vn), type_range(&f.aliases, &elem)) {
                    if v < lo || v > hi {
                        d.push(Diag::new(
                            "E_BOUND_OVERFLOW",
                            *sp,
                            "Q(arr_set) value exceeds elem_bnd",
                            &format!("{} <= v <= {}", lo, hi),
                            v.to_string(),
                            "store an in-bound element value",
                        ));
                    }
                }
            }
        }
    }

    // §2.3 affine container linearity: Q(store)/Q(arr_set)/Q(batch)/Q(drop)
    // consume, Q(fold)/Q(load)/Q(arr_len)/Q(arr_get) borrow only; every
    // governed container is consumed once and never read after consumption.
    // T132: consumption is keyed by (declaring scope, name) — resolved via
    // the scope chain from the call site — so a same-named container in a
    // sibling top/block neither triggers nor masks an affine diagnostic.
    // T182: path-sensitive affine evaluation — branch arms on isolated
    // snapshots reconciled at joins (unanimous consumption required for
    // outer containers), loop-capture ban for outer containers, and
    // bare-expression container drops below. Consuming ops and diagnostics
    // keep the pre-T182 codes/shapes (§2.3).
    let callee_names: HashSet<String> = p
        .tops
        .iter()
        .filter_map(|t| match &t.kind {
            TopKind::Pattern { name, .. } | TopKind::Workflow { name, .. } => Some(name.clone()),
            _ => None,
        })
        .collect();
    let parents = parent_map(p);
    let mut ev = AffineState {
        f: &f,
        consumed: HashSet::new(),
        stack: Vec::new(),
        first_span: HashMap::new(),
        inconsistent: HashSet::new(),
    };
    for (name, args, sp, scope, ctx, call_id) in &f.calls {
        ev.adjust(ctx, &mut d);
        if name == "$break" {
            // T211: snapshot per-exit consumption onto the innermost loop
            // frame and mark every enclosing branch arm break-terminated
            // (such arms do not flow to the branch join).
            let snapshot = ev.consumed.clone();
            for fr in ev.stack.iter_mut() {
                if let AffineFrame::Branch { arm_breaks, cur_arm, .. } = fr {
                    arm_breaks.insert(*cur_arm as usize);
                }
            }
            if let Some(frame) = ev.stack.iter_mut().rev().find_map(|fr| match fr {
                AffineFrame::Loop { .. } => Some(fr),
                _ => None,
            }) {
                if let AffineFrame::Loop { break_states, .. } = frame {
                    break_states.push(snapshot);
                }
            }
            continue;
        }
        if name == "__ret" {
            // T150: container tail return transfers ownership out.
            let target = args.first().map(|a| p_node_name(p, *a)).unwrap_or_default();
            if !target.is_empty() {
                let key = (container_decl_scope(&f, *scope, &target), target.clone());
                ev.note_consume(key, *sp);
            }
            continue;
        }
        // T150: user calls parse as name == "call" with the callee ident
        // in args[0] (mirrors the L313 call-edge recording).
        let (effective, move_args): (&str, &[NodeId]) = if name == "call" {
            match args.first() {
                Some(a0) => match &p.node(*a0).kind {
                    NodeKind::Ident(s) => (s.as_str(), &args[1..]),
                    _ => (name.as_str(), args.as_slice()),
                },
                None => (name.as_str(), args.as_slice())
            }
        } else {
            (name.as_str(), args.as_slice())
        };
        if callee_names.contains(effective) {
            // T150: each container-typed argument moves exactly once.
            for a in move_args {
                let an = p_node_name(p, *a);
                if an.is_empty() {
                    continue;
                }
                if type_at(&f, *scope, &an).map(|qt| has_container(qt)).unwrap_or(false) {
                    let key = (container_decl_scope(&f, *scope, &an), an.clone());
                    if ev.captured(&key, *call_id, &parents, p, false) {
                        d.push(Diag::new(
                            "E_AFFINE_DOUBLE_CONSUME",
                            *sp,
                            "outer container consumed inside loop body",
                            "loop-local containers only (created and consumed within the iteration)",
                            format!("{} consumed in loop body", an),
                            "move the consumption outside the loop or make the container loop-local",
                        ));
                        ev.note_consume(key, *sp);
                    } else if !ev.consumed.insert(key.clone()) {
                        d.push(Diag::new(
                            "E_AFFINE_DOUBLE_CONSUME",
                            *sp,
                            "governed container consumed twice",
                            "exactly one move/drop/store/arr_set per container",
                            format!("second consume of {}", an),
                            "pass each container once, or mint a fresh container",
                        ));
                    } else {
                        ev.first_span.entry(key).or_insert(*sp);
                    }
                }
            }
            continue;
        }
        // T208: match the effective callee name (generic `call` forms carry
        // the callee ident in args[0]); the target is the first operand
        // after it, not the callee ident itself.
        let target = move_args.first().map(|a| p_node_name(p, *a)).unwrap_or_default();
        if target.is_empty() {
            continue;
        }
        let key = (container_decl_scope(&f, *scope, &target), target.clone());
        match effective {
            "store" | "arr_set" | "batch" | "drop" => {
                if ev.captured(&key, *call_id, &parents, p, matches!(effective, "store" | "arr_set" | "batch")) {
                    d.push(Diag::new(
                        "E_AFFINE_DOUBLE_CONSUME",
                        *sp,
                        "outer container consumed inside loop body",
                        "loop-local containers only (created and consumed within the iteration)",
                        format!("{} consumed in loop body", target),
                        "move the consumption outside the loop or make the container loop-local",
                    ));
                    ev.note_consume(key, *sp);
                } else if !ev.consumed.insert(key.clone()) {
                    d.push(Diag::new(
                        "E_AFFINE_DOUBLE_CONSUME",
                        *sp,
                        "governed container consumed twice",
                        "exactly one Q(store)/Q(arr_set)/Q(batch)/Q(drop)",
                        format!("second consume of {}", target),
                        "borrow with Q(fold)/Q(load)/Q(arr_get) instead, or mint a fresh container",
                    ));
                } else {
                    ev.first_span.entry(key).or_insert(*sp);
                }
            }
            "arr_len" | "arr_get" => {
                if ev.consumed.contains(&key) {
                    d.push(Diag::new(
                        "E_AFFINE_USE_AFTER_CONSUME",
                        *sp,
                        "governed container read after linear consumption",
                        "a borrow before Q(arr_set)/Q(store)/Q(batch)/Q(drop)",
                        format!("read of consumed {}", target),
                        "read before the consuming transition, or use the returned fresh version",
                    ));
                }
            }
            _ => {}
        }
    }
    ev.adjust(&[], &mut d);
    for (n, sp, _, bs) in &f.containers {
        if !ev.consumed.contains(&(*bs, n.clone())) && !ev.inconsistent.contains(&(*bs, n.clone())) {
            d.push(Diag::new(
                "E_AFFINE_MISSING_DROP",
                *sp,
                "governed container never consumed",
                "Q(drop) terminal transition",
                format!("{} outstanding", n),
                "consume the container exactly once with Q(drop)",
            ));
        }
    }
    // T182: bare expression statements discarding an owned container.
    for sp in &f.bare_drops {
        d.push(Diag::new(
            "E_AFFINE_MISSING_DROP",
            *sp,
            "governed container never consumed",
            "Q(drop) terminal transition",
            "bare expression result outstanding",
            "bind the result and drop it, or remove the statement",
        ));
    }

    // T208: Q(drop) in value position recorded at walk.
    for sp in &f.drop_value_diags {
        d.push(Diag::new(
            "E_LOWERING_AMBIGUOUS",
            *sp,
            "construct has no declared lowering",
            "Q(drop) as a bare statement (its result is `!`, never a value)",
            "Q(drop) in value position",
            "use Q(drop)(c); as a statement; bind the container's fresh version instead",
        ));
    }
    // T220: governed containers inside tuple constructions recorded at walk.
    for sp in &f.tuple_container_diags {
        d.push(Diag::new(
            "E_UNSUPPORTED_TUPLE_CONTAINER",
            *sp,
            "governed container inside tuple construction",
            "scalar tuple elements (no container-in-tuple representation)",
            "Q(array)/Q(table) tuple element",
            "keep the container in its own binding; place scalar data in the tuple",
        ));
    }
    // T198: Q(break) placement rejections recorded at walk.
    for (sp, msg) in &f.break_diags {
        d.push(Diag::new(
            "E_LOWERING_AMBIGUOUS",
            *sp,
            "construct has no declared lowering",
            "Q(break) inside a trip_ceiling>1 Q(loop) body (not in fold/split)",
            msg,
            "move Q(break) into a bounded Q(loop) body under dcc_loop_1 or remove it",
        ));
    }
    // T211: the T198 v1 blanket ban on body-local containers in
    // Q(break) loops is superseded by per-exit reconciliation in
    // AffineFrame::Loop finalize (see $break snapshots there).

    // §3.1 operator hygiene beyond the parser: bare '/' and '==='.
    let mut in_unit = 0i32;
    for (i, line) in source.lines().enumerate() {
        let mut in_string = false;
        for (j, ch) in line.chars().enumerate() {
            if ch == '"' {
                in_string = !in_string;
                continue;
            }
            if ch == '(' && line[..j].ends_with("unit") {
                in_unit += 1;
            }
            if ch == ')' && in_unit > 0 {
                in_unit -= 1;
            }
            // `/` is legal inside a quoted Q(use) path (§4 EBNF); I_Sec
            // validation is applied to the parsed path below.
            if ch == '/' && in_unit == 0 && !in_string {
                d.push(Diag::new("E_OP_HYGIENE", Span { line: i + 1, col: j + 1 }, "bare '/' is not value division", "a declared built-in", "/", "remove the bare slash"));
            }
        }
        if line.contains("===") || line.contains('·') {
            d.push(Diag::new("E_OP_HYGIENE", Span { line: i + 1, col: 1 }, "unadmitted operator token", "= or ~=", "=== | ·", "use the declared exact operator"));
        }
    }

    // Tier-1 I_Sec: admit relative subpaths, reject traversal/absolute/drive
    // paths no matter which checker entry point was used.
    for h in &p.headers {
        if let HeaderKind::Use { path, .. } = &h.kind {
            if !crate::modules::safe_rel_path(path) {
                d.push(Diag::new(
                    "E_UNSAFE_IMPORT_PATH",
                    h.span,
                    "unsafe Q(use) path",
                    "a normalized relative path with no traversal",
                    path,
                    "use a relative path such as sub/lib.qnl",
                ));
            }
        }
    }

    (d, gm)
}

/// T112: the declared `Qm[lo..hi]` interval of a (possibly contract-wrapped,
/// alias-resolved) qtype. Other qtypes have no signed integer interval here.
fn declared_qm(t: &QType) -> Option<(i64, i64)> {
    match t {
        QType::Qm { lo, hi } => Some((*lo, *hi)),
        QType::Contract { base, .. } => declared_qm(base),
        _ => None,
    }
}

/// T140: statically declared iteration count of a literal fold range:
/// `hi - lo` for `[lo..<hi]`, `hi - lo + 1` for inclusive `[lo..hi]`
/// (0 when the range is empty/reversed). `None` for dynamic endpoints —
/// those are evaluated at runtime by the BR lowering and bounded only by
/// the back-edge DP budget, never statically counted.
fn fold_iters(p: &Program, over: NodeId) -> Option<u64> {
    fn lit(p: &Program, id: NodeId) -> Option<u64> {
        match &p.node(id).kind {
            NodeKind::QPrim { core, neg: false, .. } => core.parse::<u64>().ok(),
            _ => None,
        }
    }
    match &p.node(over).kind {
        NodeKind::Range { lo, hi, excl } => {
            let (lo, hi) = (lit(p, *lo)?, lit(p, *hi)?);
            Some(if *excl {
                hi.saturating_sub(lo)
            } else if hi >= lo {
                hi - lo + 1
            } else {
                0
            })
        }
        _ => None,
    }
}

/// T182: occurrence count of `Q(fold)` nodes (literal and dynamic alike),
/// for the Cartesian Gate-14 product under `trip_ceiling > 1`.
fn count_fold_nodes(p: &Program) -> u128 {
    fn walk(p: &Program, id: NodeId, visited: &mut HashSet<NodeId>) -> u128 {
        if !visited.insert(id) {
            return 0;
        }
        let mut n = if matches!(p.node(id).kind, NodeKind::Fold { .. }) { 1 } else { 0 };
        match &p.node(id).kind {
            NodeKind::Block { stmts, tail } => {
                for c in stmts { n += walk(p, *c, visited); }
                if let Some(c) = tail { n += walk(p, *c, visited); }
            }
            NodeKind::Tuple(xs) | NodeKind::Call { args: xs, .. } => {
                for c in xs { n += walk(p, *c, visited); }
            }
            NodeKind::Split { scrut, t, f } => {
                n += walk(p, *scrut, visited) + walk(p, *t, visited) + walk(p, *f, visited);
            }
            NodeKind::If { cond, t, f } => {
                n += walk(p, *cond, visited) + walk(p, *t, visited) + walk(p, *f, visited);
            }
            NodeKind::Match { scrut, arms } => {
                n += walk(p, *scrut, visited);
                for (_, c) in arms { n += walk(p, *c, visited); }
            }
            NodeKind::Fold { seq, over, init, body, .. } => {
                n += walk(p, *seq, visited) + walk(p, *over, visited)
                    + walk(p, *init, visited) + walk(p, *body, visited);
            }
            NodeKind::Loop { body, .. } => { n += walk(p, *body, visited); }
            NodeKind::Break { value } => {
                if let Some(c) = value {
                    n += walk(p, *c, visited);
                }
            }
            NodeKind::Load { tbl, key, or_else, .. } => {
                n += walk(p, *tbl, visited) + walk(p, *key, visited);
                if let Some(c) = or_else { n += walk(p, *c, visited); }
            }
            NodeKind::Binary { lhs, rhs, .. } | NodeKind::Range { lo: lhs, hi: rhs, .. } => {
                n += walk(p, *lhs, visited) + walk(p, *rhs, visited);
            }
            NodeKind::Bind { value, .. } | NodeKind::Postfix { base: value, .. } => {
                n += walk(p, *value, visited);
            }
            _ => {}
        }
        n
    }
    let mut total = 0u128;
    let mut visited = HashSet::new();
    for t in &p.tops {
        let body = match &t.kind {
            TopKind::Pattern { body, .. }
            | TopKind::Workflow { body, .. }
            | TopKind::Conjecture { body, .. }
            | TopKind::Falsify { body, .. } => Some(*body),
            _ => None,
        };
        if let Some(b) = body {
            total += walk(p, b, &mut visited);
        }
    }
    total
}

/// T112: structural loop-state count. Cartesian multiplies every `(trip+1)`
/// site; SCC-additive multiplies only loops nested in the same root SCC and
/// sums the disjoint root groups. A saturating product keeps overflow visible
/// as a ceiling violation instead of wrapping.
fn loop_state_count(p: &Program, scc_additive: bool, count_folds: bool, trip_ceiling: u32) -> u128 {
    fn walk(
        p: &Program,
        id: NodeId,
        visited: &mut HashSet<NodeId>,
        groups: &mut Vec<u128>,
        group: Option<usize>,
        scc_additive: bool,
        count_folds: bool,
        trip_ceiling: u32,
    ) {
        if !visited.insert(id) {
            return;
        }
        match &p.node(id).kind {
            NodeKind::Loop { trip, body } => {
                // T182: under trip_ceiling > 1 every emitted back-edge
                // prices at the uniform profile factor, not trip(K)+1.
                let factor = if count_folds {
                    (trip_ceiling as u128).saturating_add(1)
                } else {
                    (*trip as u128).saturating_add(1)
                };
                match group {
                    Some(i) => groups[i] = groups[i].saturating_mul(factor),
                    None if scc_additive => {
                        groups.push(factor);
                        walk(p, *body, visited, groups, Some(groups.len() - 1), scc_additive, count_folds, trip_ceiling);
                        return;
                    }
                    None => groups.push(factor),
                }
                walk(p, *body, visited, groups, group, scc_additive, count_folds, trip_ceiling);
            }
            NodeKind::Fold { seq, over, init, body, .. } => {
                // T140/T182: under a trip_ceiling > 1 profile a BR-lowered
                // fold is a real back-edge loop. Every fold (literal or
                // dynamic range) joins the state sum at the uniform profile
                // factor (trip_ceiling + 1), matching QnIR's pre-DP count;
                // the literal fold_iters <= trip_ceiling range check above
                // stays separate. Trip-1 profiles keep the legacy uncounted
                // walk (unrolled folds admit as before).
                let mut group = group;
                if count_folds {
                    let factor = (trip_ceiling as u128).saturating_add(1);
                    match group {
                        Some(i) => groups[i] = groups[i].saturating_mul(factor),
                        None if scc_additive => {
                            groups.push(factor);
                            group = Some(groups.len() - 1);
                        }
                        None => groups.push(factor),
                    }
                }
                for c in [*seq, *over, *init, *body] {
                    walk(p, c, visited, groups, group, scc_additive, count_folds, trip_ceiling);
                }
            }
            NodeKind::Load { tbl, key, or_else, .. } => {
                for c in [*tbl, *key] {
                    walk(p, c, visited, groups, group, scc_additive, count_folds, trip_ceiling);
                }
                if let Some(c) = or_else {
                    walk(p, *c, visited, groups, group, scc_additive, count_folds, trip_ceiling);
                }
            }
            NodeKind::Block { stmts, tail } => {
                for c in stmts {
                    walk(p, *c, visited, groups, group, scc_additive, count_folds, trip_ceiling);
                }
                if let Some(c) = tail {
                    walk(p, *c, visited, groups, group, scc_additive, count_folds, trip_ceiling);
                }
            }
            NodeKind::Bind { value, .. } | NodeKind::Postfix { base: value, .. } => {
                walk(p, *value, visited, groups, group, scc_additive, count_folds, trip_ceiling);
            }
            NodeKind::Tuple(xs) | NodeKind::Call { args: xs, .. } => {
                for c in xs {
                    walk(p, *c, visited, groups, group, scc_additive, count_folds, trip_ceiling);
                }
            }
            NodeKind::Split { scrut, t, f } => {
                for c in [*scrut, *t, *f] {
                    walk(p, c, visited, groups, group, scc_additive, count_folds, trip_ceiling);
                }
            }
            NodeKind::If { cond, t, f } => {
                for c in [*cond, *t, *f] {
                    walk(p, c, visited, groups, group, scc_additive, count_folds, trip_ceiling);
                }
            }
            NodeKind::Break { value } => {
                if let Some(c) = value {
                    walk(p, *c, visited, groups, group, scc_additive, count_folds, trip_ceiling);
                }
            }
            NodeKind::Match { scrut, arms } => {
                walk(p, *scrut, visited, groups, group, scc_additive, count_folds, trip_ceiling);
                for (_, c) in arms {
                    walk(p, *c, visited, groups, group, scc_additive, count_folds, trip_ceiling);
                }
            }
            NodeKind::Binary { lhs, rhs, .. } | NodeKind::Range { lo: lhs, hi: rhs, .. } => {
                walk(p, *lhs, visited, groups, group, scc_additive, count_folds, trip_ceiling);
                walk(p, *rhs, visited, groups, group, scc_additive, count_folds, trip_ceiling);
            }
            _ => {}
        }
    }

    let mut groups = Vec::new();
    for t in &p.tops {
        let body = match &t.kind {
            TopKind::Pattern { body, .. }
            | TopKind::Workflow { body, .. }
            | TopKind::Conjecture { body, .. }
            | TopKind::Falsify { body, .. } => Some(*body),
            _ => None,
        };
        if let Some(body) = body {
            walk(p, body, &mut HashSet::new(), &mut groups, None, scc_additive, count_folds, trip_ceiling);
        }
    }
    if scc_additive {
        groups.into_iter().fold(0u128, |sum, g| sum.saturating_add(g))
    } else {
        groups.into_iter().fold(1u128, |prod, g| prod.saturating_mul(g))
    }
}

fn is_builtin_qtype(t: &str) -> bool {
    matches!(t, "u8" | "u16" | "u32" | "u64" | "bool")
        || t.starts_with("Qm[")
        || t.starts_with("Qd[")
        || t.starts_with("rat[")
        || t.starts_with("Qleaf<")
        || t.starts_with("Q(tuple)<")
        || t.starts_with("Q(array)<")
        || t.starts_with("Q(table)<")
        || t.starts_with("Q(blade)<")
        || t.starts_with("Qphy<")
        || t.starts_with("sim<")
}

fn p_node_kind<'a>(p: &'a Program, id: NodeId) -> &'a NodeKind {
    &p.arena[id].kind
}
fn p_node_name(p: &Program, id: NodeId) -> String {
    match &p.arena[id].kind {
        NodeKind::Ident(s) => s.clone(),
        _ => String::new(),
    }
}
