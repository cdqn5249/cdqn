---
layout: default
title: T71 — Stage-1 emit envelope bytes and executable CBOR round trip
nav_exclude: true
---

# T71 — Stage-1 `emit.qnl` envelope bytes and executable CBOR round trip

**F19:** only `src/qnlangc-stage1/emit.qnl`, `src/qnlangc/tests/{stage1_emit.rs,fixtures/stage1_emit.qnl,fixtures/stage1_emit_zero.qnl}`, and `docs/logs/qnlang/` touched. `src/qnlangc/src/`, `src/qnir*`, `types/cbor/driver_test/lexer/parser.qnl`, `docs/qnlang.md`, `docs/qnir*`, `docs/qnir_goldens.md`, and `docs/_data/glossary` unchanged. QnLang remains `[PENDING]`.

## Read-first alignment

- `types.qnl` `50c1960d…` (54 lines), `cbor.qnl` `d6624d2c…` (45), `driver_test.qnl` `30cfa312…`, `lexer.qnl` `95ba276a…` (107), `parser.qnl` `6b722bb9…` (86) — pinned and unchanged.
- `Q(0)->x:T; emit receipt;` / `Q(9)->x:T; emit receipt;` with `T=u64`, target `qir-enc-5`: the real `qnlangc --emit-qir` envelope is **283** / **291** bytes (`b_hat=36`, `words=22/23`, stream bstr `0x58 C8 / 0x58 D0`).
- Chunks 0..36 (8-byte BE, padded to 296 B): 23 chunks identical across val=0..=9 (0..8,10..22,25,32); varying chunks are 9 (key 6 bstr len), 23,24,26,27,28,29,30,31,33,34,35,36 (CONST(val)/tail shift).

## Authored

- **`src/qnlangc-stage1/emit.qnl`**: 253 lines / 6915 bytes / SHA-256 `a7da93f73e6e3a93ad6e92b9a14cb46587b409789c7e1912d9468947c549428e`. Pure `Library`, zero top-level `emit`; `Q(use) types` and `Q(use) cbor` explicitly pinned (T64 diamond dedup).
  - `emit_cbor_len(ast) -> u64`: `283 + 8*nz`.
  - `emit_key6_word(ast) -> u64`: chunk 9 (key 6 bstr header) selected by `nz`.
  - `emit_w24..emit_w36(ast) -> u64`: 13 direct O(1) tail chunk patterns for chunks 24..36 (val-dependent CONST/tail shift). `emit_tail_word(ast, rel_idx)` dispatcher kept for API/compat.
- **Fixtures**: `stage1_emit.qnl` (`"9->x;"`) and `stage1_emit_zero.qnl` (`"0->x;"`) run `lexer::lex2` → `parser::parse_step` → `em::emit_cbor_len` / `em::emit_key6_word` / `em::emit_w24..w36`. Both build a 37-slot prefilled array with 23 static invariants + key6 + chunk23, then 13 sequential tail `ARR_SET`s (no 37-way dispatcher, no per-byte loop); `fw0`/`fw11`/`fw36` read for liveness. Pins: lexer `95ba276a…`, parser `6b722bb9…`, emit `a7da93f73e6e3a93ad6e92b9a14cb46587b409789c7e1912d9468947c549428e`.

## Verification (hard gate)

- Gate (release qnir, val=9 fixture): `outcome: SUCCESS`, `B_hat = 17820`, `Work(E) = 17820 U`, `n = 4173`, `final P1 = cc8f2adc85f0b950dae8e60073dc79c19bb6c77410461ee16a69a5955c4c59d7`, trace-root `f7ee6b0ac76ce0295b363e9509c0bf8a9f64af5e3f7e271c0ad6d36e1b00a0d3`. Meets `B_hat <= 25000`, `n <= 5500`.
- Lowering: `qir-enc-5` admissible (`b_hat=17820`); `qir-enc-4` rejected with `E_TARGET_MISMATCH`.
- Driver eval: `src/qnir` and `src/qnir-py` `--eval-cbor` on val=9 driver, `SUCCESS`, identical `B_hat`, `Work(E)`, `n`, `final P1`, default `trace[...]`.
- Stage-1 emitted envelope: 50 cap(40) ARR_SET records (37 init + 13 tail overwrite) reconstructed to 37 chunks, sliced to 291 bytes, byte-for-byte equal to `qnlangc --emit-qir` reference CBOR. Executing emitted bytes in **both** `src/qnir` and `src/qnir-py` gives `SUCCESS`, `Work(E) = 36 U`, `n = 4`.
- `cargo test --offline` in `src/qnlangc/`: 3 runs, exit 0, 0 failures.

## Notes

- Direct per-chunk `emit_wK` patterns avoid the 37-way O(37²) selector and keep execution well under the hard gate; `emit_tail_word` dispatcher retained for API compatibility but not used in the hot driver path.
- `lower.rs` `b_hat` and `qnir` `B_hat` agreed at 17820 for the gate run; no `containers.rs` error-collapse observed.
- Debug instrumentation added to `src/qnlangc/src/gates.rs` and `parser.rs` during diagnosis was reverted before commit.

## Git

Pre-commit HEAD before this wave: `568972e74fc5be30fd125e9485d146c82e85d1b4`.
