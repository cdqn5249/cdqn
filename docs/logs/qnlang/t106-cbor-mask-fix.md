---
layout: page
title: QnLang T106 Stage-1 cbor.qnl additional-info mask fix
description: Fix cbor_uint_head's Q(23) mask to Q(31) so CBOR additional-info 8..15 is preserved; re-sync the PIN_CBOR/PIN_EMIT digest chain; add a falsifiable 8..15 execution test.
nav_exclude: true
---

# QnLang T106 — Stage-1 `cbor.qnl` additional-info mask fix

- Date: 2026-12-07
- HEAD before work: `4b10bc778424adda4db12484ecd565037f4d210b` (`main == origin/main`, `git diff HEAD --stat` empty; verified).
- Scope (F19 strict): `src/qnlangc-stage1/cbor.qnl`; `emit.qnl` line 6 digest only; `driver_test.qnl` `Q(use) cbor` digest only; `src/qnlangc/tests/stage1_emit.rs`; `src/qnlangc/tests/fixtures/stage1_emit*.qnl` emit pins; this receipt; `docs/logs/qnlang/index.md`; `docs/logs/CONTEXT_BOOT.md`. NO `src/qnlangc/src/`, NO `src/qnlangc-stage1/{types,lexer,parser}.qnl` content, NO `src/qnir*`, NO `docs/qnir*`, NO `docs/qnir_goldens.md`, NO glossary, NO `docs/index.md`. No commit, no push.

## Root cause

`src/qnlangc-stage1/cbor.qnl:8` computed `Q(band)(v, Q(23))` in `cbor_uint_head`. `23 = 0b10111` has bit 3 (`8`) cleared, so the 5-bit CBOR additional-info field was truncated: values `8..15` mapped to `0..7` (`8 & 23 = 0` … `15 & 23 = 7`). `driver_test.qnl` invoked `cbor_uint_head` only with `Q(0)` and `Q(5)`, so the defect was unexercised.

## Change

- `cbor.qnl:8`: `Q(23)` -> `Q(31)` (`0x1f`, the 5-bit additional-info mask). `0..7` and `16..23` are unchanged (`x & 31 == x` there).
- Digest chain re-synced (LF-clean working-tree bytes):
  - `cbor.qnl` `sha-256 = 67e02e4228d062926c353bbfb44af4798b42f27417cb46cfa72669770a34e766` (`67e02e42`), pinned in `emit.qnl:6`, `driver_test.qnl:7`, `stage1_emit.rs` `PIN_CBOR`.
  - `emit.qnl` `sha-256 = 73c219722ed6ac867983628c131967834df52252d038d4917fb10b005d2cedbd` (`73c21972`), pinned in `stage1_emit.rs` `PIN_EMIT` and the four `tests/fixtures/stage1_emit*.qnl` `Q(use) em` lines.
  - `driver_test.qnl` `sha-256 = 8183801810f8fd413ec446b1b19c108072412addd80dcb038159d2c75171f0d1` (`81838018`); no test pins it.
- New test `cbor_additional_info_mask_preserves_8_to_15` in `stage1_emit.rs`: `run_cbor_probe` compiles a one-expression driver against the real `cbor.qnl` through modules + gates + `qir-enc-5` lowering, executes it in the Rust QnIR interpreter, and reads the final trace scalar. Asserts `cbor_uint_head(Q(8)) == 8`, `cbor_uint_head(Q(15)) == 15`, `cbor_array_header(Q(8)) == 136` (the buggy values would be `0`, `7`, `128`).

## Working-tree line endings (no tracked-content change)

The digest pins are over working-tree bytes. At start `types.qnl`, `cbor.qnl`, `lexer.qnl`, `parser.qnl`, `emit.qnl` were CRLF while the pins for `lexer`/`parser`/`emit` are LF (the drift recorded in T95). The LF-pinned files were restored to LF (`git diff --quiet` = 0; index blobs are LF either way), and the edited `cbor.qnl`/`emit.qnl` are left LF-clean. `types.qnl` was left untouched (its pin is over its CRLF bytes). `git status` may render an autocrlf stat-cache `M` for `lexer.qnl`/`parser.qnl`, but `git diff` reports no content change.

## Verification (all waited to completion; real exit codes)

| Command | Result | Elapsed |
|---|---|---|
| `CARGO_INCREMENTAL=0 cargo test --offline -q --test stage1_lexer` | 4/4 passed, EXIT=0 | 23.4 s |
| `CARGO_INCREMENTAL=0 cargo test --offline -q --test stage1_parser` | 3/3 passed, EXIT=0 | 102.3 s |
| `CARGO_INCREMENTAL=0 cargo test --offline -q --test stage1_emit` | 3/3 passed, EXIT=0 | 232.1 s |
| `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnlangc`, final gate 1x) | **108/108**, EXIT=0 | **376.6 s** |
| `src/qnir` `CARGO_INCREMENTAL=0 cargo test --offline -q` (read-only) | 48/48, EXIT=0 | 9.1 s |
| `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (read-only) | 84/84 PASS, EXIT=0 | ~0.6 s |
| `git diff --check` | EXIT=0 | — |

One intermediate failure was registered and fixed: the first probe driver bound its result to `v`, colliding with `cbor_uint_head`'s parameter `v` (`E_NAMESPACE_COLLISION` at the gate); renamed to `t106_probe_value` and verified via the `qnlangc` CLI before the second targeted run.

## Frozen artifacts (unchanged)

`E = 5a438424...15da`, trace root `369ada2b...5866`, `84/84` corpus, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, F27/F6 blocks. No `src/qnir*`, `docs/qnir*`, glossary, or `docs/index.md` edit.
