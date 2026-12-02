---
layout: default
title: T67 — Stage-1 emit.qnl round trip
nav_exclude: true
---

# T67 — Stage-1 `emit.qnl` round trip

**F19:** only `src/qnlangc-stage1/emit.qnl`, `src/qnlangc/tests/{stage1_emit.rs,fixtures/stage1_emit.qnl}`, and `docs/logs/qnlang/` touched. `src/qnlangc/src/`, `src/qnir*`, `types/cbor/driver_test/lexer/parser.qnl`, and read-only docs unchanged.

## Read-first alignment

- `types.qnl` `50c1960d…` (54 lines), `cbor.qnl` `d6624d2c…` (45 lines), `lexer.qnl` `95ba276a…` (107 lines), `parser.qnl` `6b722bb9…` (86 lines) — all unchanged.
- `src/qnlangc/tests/stage1_parser.rs` confirms the `parse_step` packed-word layout `(expr<<16)|tg` with 32-bit state packing.

## Authored

- **`src/qnlangc-stage1/emit.qnl`**: 27 lines / 743 bytes / SHA-256 `b01e08092d32a5097139f5ec1875b679bf0d93465fd1761ff0a26e1a39d4eb1e`. Pure `Library`: headers + pinned `Q(use) types` and `Q(use) cbor` (exercising T64 diamond dedup alongside `lexer.qnl`/`parser.qnl`), local `Q(type) ET`/`Q(anchor) ez`, zero top-level `emit`.
- Four scalar `Q(pattern)`s: `emit_const(v)`, `emit_byte_header(len)`, `emit_array_header(count)`, `emit_map_header(count)` — all delegate to the corresponding `cbor::*` helpers and return u64.

## Driver & parity

`tests/fixtures/stage1_emit.qnl` runs `lexer::lex2` -> `parser::parse_step` -> `em::emit_*` on `"9->x;"` (same token/AST pipeline as T65/T58) and drops both arrays cleanly. `qir-enc-5`, `--budget 100000`: `B_hat=15704`; Rust and Python report `SUCCESS`, `Work(E)=15704 U`, `n=3738`, identical `final P1 = 405a1047f433212d30e53abc602298cc79a89cc0e94e407a34f2b83fa4f39c3f`. `qir-enc-4` rejected with `E_TARGET_MISMATCH`.

`cargo test --offline`: **75 passed, 0 failed**, reproduced 3× with exit 0.

## Git verification

`git diff --check` clean; pre-commit HEAD `80f8315133fc63ca9e3733e44158453f9e7c6415`.
