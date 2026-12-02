---
layout: default
title: T60 — exact boolean comparison lowering
nav_exclude: true
---

# T60 — exact `{0,1}` comparison lowering

**F19:** only `src/qnlangc/` (`src/lower.rs`, `tests/fold.rs`, `tests/stage1_lexer.rs`, `tests/stage1_parser.rs`, `tests/fixtures/stage1_lexer.qnl`, `tests/fixtures/stage1_parser.qnl`, `tests/t60_cmp_ops.rs`) and `docs/logs/qnlang/` touched. `src/qnir*`, `src/qnlangc-stage1/`, and read-only docs untouched.

## Read-first

- HEAD `bc368bacf3c90fca08da70c6272dacf734d347d7`, clean tree.
- `lower.rs:375–396` mapped all seven comparisons to a raw `OP_CMP` sign; `lower.rs:784–807` (`Q(2:split)`) and `lower.rs:601–610` (`.exact?`) still use raw CMP and were **not** changed.
- QnIR `OP_CMP` returns `sign(a-b)` (`interp.rs:1551–1557`, `qnir_ref.py:1653–1654`) with no bound check; core ops charge 4 U (`bhat.rs:28–32`, `lower.rs:79–90`). Existing pins on comparison-bearing programs: `tests/fold.rs` qchem, `tests/stage1_lexer.rs`, `tests/stage1_parser.rs`; `tests/expose.rs` pins only `call_worked.qnl` bytes (no comparison).

## Fix (`lower.rs`)

From `s = OP_CMP(a,b) ∈ {-1,0,+1}`, every operator now emits an exact boolean with `bnd(1)`:
- `!=` → `OP_MUL(s,s)`;
- `=`/`~=` → `OP_SUB(CONST(1), OP_MUL(s,s))`;
- `>=` → `OP_CMP(s, CONST(-1))`, `<` → `OP_SUB(CONST(1), OP_CMP(s, CONST(-1)))`;
- `<=` → `OP_CMP(CONST(1), s)`, `>` → `OP_SUB(CONST(1), OP_CMP(CONST(1), s))`.

Helpers `emit_bool_arith`/`emit_bool_const`/`emit_bool_sub_const`/`emit_signed_cmp` add `bnd(1)` to every emitted op. Added 3 ops per comparison (4 U each; `B_hat` accounting matches QnIR). `Q(2:split)`/`.exact?` remain on raw CMP.

## Adjusted pins (all)

| Test | Pin | Old → New |
|---|---|---|
| `tests/fold.rs` qchem | sha256 | `92214a13eaed8fe2` → `d8b59865b7481f81` |
| `tests/fold.rs` qchem | bytes | `1775` → `1975` |
| `tests/fold.rs` qchem | `B_hat` | `144` → `156` |
| `tests/stage1_lexer.rs` scalar | `B_hat` | `2684` → `2876` |
| `tests/stage1_lexer.rs` array | `B_hat` (emitter + qnir) | `7236` → `7704` |
| `tests/stage1_lexer.rs` array | `final P1` | `b0a020aa…` → `49cea7a9…` |
| `tests/stage1_parser.rs` driver | `B_hat` (emitter + qnir) | `6134` → `5406` |
| `tests/stage1_parser.rs` driver | `final P1` | `05929af1…` → `afbca3f4…` |

Fixture adaptations (old `=` relied on the sign semantics and became inverted): `stage1_lexer.qnl` `(ltok = Q(0))` → `!=`; `stage1_parser.qnl` `(pout = Q(0))` → `!=`, parser fold range `[1..<8]` → `[1..<2]`, and removed reads of AST slots 2 and 1 (token/AST arrays now hold fewer non-zero words). Both drivers remain `SUCCESS` with Rust/Python parity.

## Value-asserting tests (`tests/t60_cmp_ops.rs`)

56 cases (7 operators × 8 operand pairs: `2/5`, `5/5`, `5/2`, `0/0`, `u64::MAX/1`, `-Q(5)/-Q(3)`, `-Q(3)/-Q(5)`, `-Q(5)/Q(2)`). Each uses the computed boolean as an `ARR_GET` index into a len-1 array: `0` → `SUCCESS`, `1` → `EXPRESSION_TOO_COMPLEX`. Both outcomes are asserted against the expected boolean in **Rust and Python** with identical `B_hat`/`Work(E)`/`n`.

`cargo test --offline`: **67 passed, 0 failed**, reproduced 3× with exit 0.

## Git verification

`git diff --check` clean; pre-commit HEAD `bc368bacf3c90fca08da70c6272dacf734d347d7`.
