---
layout: page
title: QnLang T81 Static tuple-arity and non-tuple projection gate
description: Add a conservative Gate 2 E_BOUND_OVERFLOW check for statically known tuple field OOB and non-tuple projections, with Rust gate tests and Gate 5 preservation.
nav_exclude: true
---

# QnLang T81 — static tuple-arity / non-tuple projection gate (C2b)

- Date: 2026-12-04
- HEAD before work: `279b9b16c4528d03a354c86d85552817186df6af` (verified code baseline; `main == origin/main`, clean)
- Scope (F19): `src/qnlangc/src/gates.rs`, `src/qnlangc/tests/split.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnir*`, no `docs/qnir*`, no `docs/qnir_goldens.md`, no `docs/_data/glossary`, no `docs/index.md`, no `src/qnlangc-stage1/`, no `src/qnlangc/src/lower.rs`.

## STOP gate

No false rejections: all 84 pre-existing tests plus the new gate test pass; every valid projection in the suite (`.0/.1` on 2-tuples, `.0..3` on 4-tuples, `Q(hash)` `.0..3`, chained `outer.0.1`/`outer.1.0`, `.exact?`) remains admitted. Gate 5 array/table indexed-access behavior unchanged. No out-of-scope edit made.

## Changes

- `src/qnlangc/src/gates.rs`: added depth-aware `tuple_fields()` (resolves `Q(type)` aliases and counts only top-level `Q(tuple)<...>` fields), `is_known_scalar()` (scalars and scalar aliases; arrays/tables deliberately excluded), `ProjShape::{Tuple, Scalar, Unknown}`, `shape_of_type()`, and recursive `static_proj_base()` (Ident via `f.types`+`resolve_type`, tuple literal arity, `Q(2:cons)` arity 2, `Q(hash)` arity 4, chained `.<uint>` propagating the declared field qtype).
- In `check()` (Gate 2 block), for each `NodeKind::Postfix { base, ops }` with exactly one `.<uint>` op, emit `E_BOUND_OVERFLOW` only when the base shape is `Tuple(N)` with `idx >= N`, or the base is a statically known scalar. Unknown/untyped bases, arrays/tables, `.exact?`, non-uint idents and multi-op postfixes are left alone; `lower.rs` remains the source of `E_LOWERING_AMBIGUOUS` for the latter.
- `src/qnlangc/tests/split.rs`: kept all 8 existing tests; added `gate_rejects_static_tuple_arity_and_non_tuple_projections` covering the 11 cases below plus a Gate 5 preservation assertion.

## Verified rejection codes (Rust `gates::check`)

| case | expected | observed |
|---|---|---|
| `Q(tuple)<u64,u64>` `.2` | `E_BOUND_OVERFLOW` | `E_BOUND_OVERFLOW` |
| `Q(type) Pair : Q(tuple)<u64,u64>` `.2` | `E_BOUND_OVERFLOW` | `E_BOUND_OVERFLOW` |
| same alias `.1` | no `E_BOUND_OVERFLOW` | admitted |
| `Q(hash)(x,Q(64))->h:Q(tuple)<4>` `.4` | `E_BOUND_OVERFLOW` | `E_BOUND_OVERFLOW` |
| inline `(Q(1),Q(2)).2` | `E_BOUND_OVERFLOW` | `E_BOUND_OVERFLOW` |
| `Q(2:cons)(Q(1),Q(2)).2` | `E_BOUND_OVERFLOW` | `E_BOUND_OVERFLOW` |
| `u64` `.0`, `Qm[-255..255]` alias `.0`, `Q(type) S : u64` `.0` | `E_BOUND_OVERFLOW` | `E_BOUND_OVERFLOW` |
| chained `outer.0.2` (outer arity 2) | `E_BOUND_OVERFLOW` | `E_BOUND_OVERFLOW` |
| chained `outer.0.1` | admitted | admitted |
| `Q(array)` `.0` without proof | no Gate-2 code; `E_UNPROVED_INDEX` (Gate 5) | confirmed |

## Verification

- `src/qnlangc`: `CARGO_INCREMENTAL=0 cargo test --offline -q --test split` → **9 passed, 0 failed, EXIT=0** (1.55 s).
- `src/qnlangc`: `CARGO_INCREMENTAL=0 cargo test --offline -q` ×3 → **85/85 PASS, EXIT=0** on every run (run1 85, run2 85, run3 85; 0 failed).
- `src/qnir`: `CARGO_INCREMENTAL=0 cargo test --offline -q` → **31/31 PASS, EXIT=0** (25+2+2+2).
- `python src/qnir-py/qnir_ref.py` → usage printed, EXIT=2 (expected usage check).
- `git diff --check` → EXIT=0 (after the LF normalization noted below).

## Intermediate issues

- `git diff --check` initially reported trailing whitespace on the newly appended `split.rs` lines (CRLF on a LF-normalized working tree). Fixed by normalizing that file's line endings to LF with no semantic change; recheck EXIT=0. No gate/test failure occurred; the targeted gate suite passed on its first run.

## Deferred

- Non-tuple `x.0` on a statically known scalar is now a gate error rather than a QnIR panic; parse-only callers such as `tests/split.rs:180–185` are unaffected because they do not call `gates::check`.
- Chained projections on inline tuple literals / aliased scalars with unknown field qtypes remain admitted (shape `Unknown`) rather than guessed; a stronger field-type inference is a separate scoped task.
