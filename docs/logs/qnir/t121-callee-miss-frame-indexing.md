---
layout: page
title: QnIR T121 callee-frame miss-token consumption parity
description: Resolve consume_pending_miss against the active callee frame so multi-block callee TBL_GET misses consume exactly as in qnir_ref.py
nav_exclude: true
---

# T121 — Callee-frame miss-token consumption parity

- Date: 2026-12-09.
- Baseline: `0a0f97b118a549c6fad484bd21c54369534f86e3` (`main == origin/main`, clean; T120 sealed).
- Scope (F19 QnIR-only, explicitly unfrozen): `src/qnir/` (Rust interpreter + tests), `docs/logs/qnir/` (this receipt + `index.md`), `docs/logs/CONTEXT_BOOT.md`. No `src/qnir-py/` edit (parity target only), no `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, glossary, or `docs/index.md`. `bhat.rs` edge counting untouched. No commit or push.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, all `self.blocks[...]` references in `src/qnir/src/interp.rs`, `src/qnir-py/qnir_ref.py:1391–1450`, `src/qnir/tests/t118_multiblock_callee_parity.rs`, `docs/logs/qnir/index.md`.

## Finding and fix

`consume_pending_miss` (`src/qnir/src/interp.rs:1333`) tested `idx == self.blocks[blk].insns.len() - 1`, i.e. the **entry** block list, even when `prog > 0`. The Python run loop already resolves the active frame's blocks (`src/qnir-py/qnir_ref.py:1391–1394`) and computes `last` from that list (`:1441–1443`, a T118 fix). Audit of every `self.blocks[...]` reference in the Rust interpreter found no other mismatch: `:1252` `decoded_at` is called only when `prog == 0` (`:1379–1383`), `:1283` is the `prog == 0` arm of `bind_edge_args`, and `:1369/:1375` are the `prog == 0` arms of the run-loop selection.

Fix: `consume_pending_miss(prog, blk, idx, events)` now takes the frame id and selects `self.blocks[blk].insns.len()` for `prog == 0`, otherwise `self.callee_blocks[prog - 1][blk].insns.len()`; both call sites (halt at `:1469`, successful fallback completion at `:1509`) pass `prog`. No bhat or wire change.

## New parity tests (`src/qnir/tests/t118_multiblock_callee_parity.rs`)

Added `bnd`, `tbl_new`, `tbl_set`, `tbl_get` word helpers and a hand-built multi-block callee whose entry stream has **1 block** while the callee has **4 blocks** with different lengths. The callee stores key 1 → 7, then loads key 2 (miss) or key 1 (hit) through `TBL_GET` with fallback block 1, a hit `BR` into an arity-1 join, and an unreachable BR-false slack block counted by `B_hat` (the frozen surrogate omits the HALT charge, so exact bounds otherwise trip the fuel backstop).

- `multiblock_callee_tbl_get_miss_consumes_in_active_frame`: Rust and Python agree on every key line; the fallback value 99 is doubled to **198**, and the trace contains the consume event `events=[(2,` at the fallback block's final JMP. Under the old Rust helper this case panicked/wrongly consumed because it indexed `self.blocks[1]` with a 1-block entry stream.
- `multiblock_callee_tbl_get_hit_does_not_emit_consume`: hit value 7 doubled to **14**, with no `(2,` consume event in either artifact.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---|---|
| SUCCESS | baseline `git rev-parse` / `status` / `diff --check` at `0a0f97b` | clean | 0 | not timed |
| SUCCESS | `cargo build --offline` (`src/qnir`) | compiles | 0 | not timed |
| SUCCESS | `cargo build --release --offline -q` (`src/qnir`, no source change after fix) | current release binary | 0 | 8.1 s |
| FAILURE | first targeted `--test t118_multiblock_callee_parity` | miss case `outcome: EXPRESSION_TOO_COMPLEX`, `fuel exhausted`, `B_hat = Work(E) = 82 U` — exact bound, no slack | 101 | 1.4 s |
| SUCCESS | fix: add unreachable BR-false slack block counted by the max-path B_hat | — | 0 | not timed |
| SUCCESS | final `--test t118_multiblock_callee_parity` | **4/4**, miss 198 with consume event, hit 14 without | 0 | 1.2 s |
| SUCCESS | `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnir`, 90 s cap) | **57/57**, EXIT=0 | 0 | 6.1 s |
| SUCCESS | `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` | 84/84 PASS, EXIT=0, `E = 5a438424…15da`, trace `369ada2b…5866` | 0 | 0.5 s |
| SUCCESS | `--fixture K` / `C` / `B` / `F27` / `F6`, Rust and Python | all PASS, EXIT=0 each | 0 | not timed |
| SUCCESS | `git diff --check` | EXIT=0 | 0 | not timed |

No `UNDECIDABLE` events. All processes were awaited.

## Frozen artifacts

84/84 corpus, `E = 5a438424…15da`, trace root `369ada2b…5866`, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, F27/F6 verdicts unchanged. QnIR `[PENDING]`, QnLang `[PENDING]`.
