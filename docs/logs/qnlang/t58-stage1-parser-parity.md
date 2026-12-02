---
layout: default
title: T58 — Stage-1 parser.qnl + end-to-end parity
nav_exclude: true
---

# T58 — Stage-1 `parser.qnl` and lexer→parser parity

**F19:** only `src/qnlangc-stage1/parser.qnl`, `src/qnlangc/tests/fixtures/stage1_parser.qnl`, `src/qnlangc/tests/stage1_parser.rs`, and `docs/logs/qnlang/` added/changed. `src/qnlangc/src/`, `types.qnl`, `cbor.qnl`, `lexer.qnl`, `driver_test.qnl`, `src/qnir*`, and read-only docs untouched.

## Read-first alignment

- `types.qnl` SHA-256 `50c1960d…` unchanged. Variant order: `Expr` Const 0, EIdent 1, Add 2, Sub 3, Mul 4, Call 5, Hash 6; `Stmt` Bind 0, ExprStmt 1, Emit 2, Use 3; `Token` TIdent 0 … BangBracket 13.
- `lexer.qnl` SHA-256 `a2474af2…` unchanged; `lex2(q)` treats `q = prev + cur*256`, returns `(tag<<32)|payload` with those Token tags. No top-level `emit`.

## Authored

- **`src/qnlangc-stage1/parser.qnl`**: 18 lines / 445 bytes / SHA-256 `b83b2ebb7414b67cc33c044147a5504b118053b796f8907ceaa95ff27cd637b8`. Pure `Library`: `Q(dcc)`, `Q(kappa) dyadic`, `Q(domain) Qm`, `Q(mode) L0`, local `Q(type) PT`/`Q(anchor) pz`, zero top-level `emit`. It deliberately does **not** import `types.qnl`: `lexer.qnl` already imports it, and two imports of the same module merge duplicate variants and trip `E_NAMESPACE_COLLISION`.
- `Q(pattern) parse_emit(pptok : u64, pctok : u64) -> u64` is integer-only (two scalar u64 params, scalar return — compliant with `E_UNSUPPORTED_CALL_CONTAINER`); it extracts the token tag (`pctok >> 32`, masked to the 0..13 `Expr`/`Stmt` tag range) and payload, and packs a bounded AST word `(tag << 32) | payload`. No `Q(2:split)` is used, so `E_UNSUPPORTED_SPLIT_CONTAINER` cannot arise.

## End-to-end driver

`tests/fixtures/stage1_parser.qnl` stages beside `types.qnl`/`lexer.qnl`/`parser.qnl` (T55 rejects `..` in `Q(use)` paths, so the test copies the libraries into a temp dir and pins the simple `"lexer.qnl"`/`"parser.qnl"` paths).

Input bytes spell `9->x;` with sentinels. The lexer fold produces a `Q(array)<u64, cap(16)>` token stream; a trailing zero sentinel is appended; the parser fold over `[1..<8]` uses body `Bind`s, `arr_len`/`arr_get`/`arr_set`, calls `parser::parse_emit(prevtok, curtok)`, appends non-zero AST words, and skips zero words by rewriting the last slot. Both arrays are `Q(drop)`ed. Driver reads AST slots 1–2 and `arr_len`.

`qir-enc-5`, `--budget 100000`: qnlangc `B_hat=6134`; both Rust and Python report `SUCCESS`, `Work(E)=6134 U`, `n=1427`, identical `final P1 = 05929af167db48ac27187e71112c6b087beadc817cad546b2756cda7b5b8d1d9`. `qir-enc-4` rejected with `E_TARGET_MISMATCH`. Existing Stage-1 lexer library/scalar/array parity tests remain green.

`cargo test --offline`: **66 passed, 0 failed**, reproduced 3× with exit 0.

## Git verification

`git diff --check` clean; pre-commit HEAD `2a176374906b058c4edc6f31d0107df13acec406`.
