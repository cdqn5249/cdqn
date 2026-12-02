---
layout: default
title: T65 — real Stage-1 parser state machine
nav_exclude: true
---

# T65 — Stage-1 `parser.qnl` state machine

**F19:** only `src/qnlangc-stage1/parser.qnl`, `src/qnlangc/tests/{stage1_parser.rs,fixtures/stage1_parser.qnl}`, and `docs/logs/qnlang/` touched. `src/qnlangc/src/`, `src/qnir*`, spec docs, and other stage-1 libraries untouched.

## Read-first

`types.qnl` tag order: `Token` 0..13, `Expr` 0 Const/1 EIdent/2 Add/3 Sub/4 Mul/5 Call/6 Hash, `Stmt` 0 Bind/1 ExprStmt/2 Emit/3 Use, `Error` 0..6. `lexer.qnl` SHA-256 `95ba276a…` unchanged. The old `parser.qnl` was a pure pass-through stub (`parse_emit` masked `pctok & 15` and ignored `pptok`).

## Implementation (`parser.qnl`)

- 86 lines / 2595 bytes / SHA-256 `6b722bb908a2a012be5311b7ad5fe783d2150731ca733221a89853669c6e695e`. Pure `Library`: headers + pinned `Q(use) types` (diamond with `lexer.qnl`, deduped by T64), local `Q(type) PT`/`Q(anchor) pz`, zero top-level `emit`.
- `Q(pattern) parse_step(st : u64, tok : u64) -> u64` is an inline integer state machine (no nested calls, T56-compliant). State packing: `st>>32` = phase (3 bits), literal value (8), expr tag (8), target ident (8); return `(new_state<<32)|emitted`. All flags are bit tests (`Q(bshr)(1<<k, idx)` + `Q(band)(…,1)`) or `=` against 0 only — no `bnd(1)` constant exceedance, no u64 overflow.
- Transitions: `Num|TIdent -> Arrow -> TIdent -> Semi` emits a packed `Expr`+`Stmt::Bind` word (`expr=(tag<<8)|value`, `stmt=target`, packed `expr<<16|stmt`); `Colon -> TIdent` is accepted before `Semi`. Zero tokens leave state unchanged and emit 0; malformed/unexpected tokens reset to phase 0 and emit 0 (no spurious Bind).

## Driver & tests

`tests/fixtures/stage1_parser.qnl` lexes `"9->x; a->b;"`, folds the token stream through `parser::parse_step` into an affine `Q(array)<u64,cap(16)>` AST stream (state kept in slot 0), asserts exact decoded AST count (`3`) and exact packed values (`3735672`, `23134306`) via `actual != expected` len-1 `ARR_GET` trap checks, and drops all arrays. `qir-enc-5`: `B_hat=15640`, `Work(E)=15640 U`, `n=3726`, `final P1=174290e8ca40165144dc4ef7d89b5265bec1df07072aadbe7f229e3550867360`; Rust==Python. `qir-enc-4` still rejects with `E_TARGET_MISMATCH`.

New negative test `malformed_token_sequence_emits_no_bind` feeds `Num, Arrow, Semi` and asserts zero AST words (`cnt==1`) with the same trap check; Rust==Python `SUCCESS`.

Pins updated: `PIN_PARSER`, fixture digest, `B_hat 5290→15640`, `P1 98db867c…→174290e8…`. Pure-library check now requires `parse_step` and the pinned `types.qnl` import.

`cargo test --offline`: **73 passed, 0 failed**, reproduced 3× with exit 0.

## Git verification

`git diff --check` clean; pre-commit HEAD `722fcd9f08332b22fa5d29fe1a695ac511ee7d22`. `types.qnl`, `cbor.qnl`, `driver_test.qnl`, `lexer.qnl` hashes unchanged.
