---
layout: page
title: QnLang T249 dynemit SUB operand-order closure (swap gate, sub49/mixed-sub parity)
description: Closed the T248 dynemit SUB operand-order residual by gating the per-slot rank-swap with the pre-slot SUB flag (sw_eff = sw * (1-issub_pre)) at all 3 slot sites in dynemit.qnl (6 SSA lines, 18 RHS substitutions, zero renumbering); 4-9 and mixed lit+SUB (2->a; 4-9->b) now byte-exact to reference (-5), ADD/MUL/lit unchanged; full §4.1 gate 334 executed, 0 ignored, 0 dropped
nav_exclude: true
---

# T249 — dynemit SUB operand-order closure (qnlang draft.43)

- Date: 2026-12-16.
- Baseline: `8f9568595a2e2ab1ef71d40e96577b56cba1cda7` (`main == origin/main`, clean; T248 sealed).
- Scope (F19 strict): `src/qnlangc-stage1/dynemit.qnl` (3 swap gates only), `src/qnlangc/tests/stage2_dynemit.rs` (un-ignore sub49 + add mixed_sub direct parity), `docs/logs/OPENCODE_RUNBOOK.md` (§4.1 C1b/C2a/C2b/C2c filter/count placement only), `docs/qnlang.md` (draft.43 + §7.2 dynemit digest + revision record), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc-stage1/{types,lexer,parser,emit,cbor,driver_test,pipeline}.qnl`, `src/qnlangc/src/*`, `src/qnir*`, `docs/qnir*`, `docs/index.md`, `README.md`, glossary. **Stopped uncommitted for review.**
- BOC/SIMEMP: T248 residual #5 (SUB rank-canonicalization emits wrong operand order). SIMEMP/BOC fallback selected the smallest Tier-1-safe fix: gate the existing swap by the pre-slot SUB flag, no renumbering/regeneration.

## Implementation

- **`dynemit.qnl`** (LF `2b94c1fdf3a44cf3ad40768fb5d819b47792925f5b0ae6f64d1fd0f3b883be36`, 2479 lines; was 2473): per slot, kept raw compare (`t392`/`t563`/`t734`) and added `t392ng=Q(1)-issub0; t392e=t392*t392ng` (slot 1, :454-469), `t563ng=Q(1)-t351s; t563e=t563*t563ng` (slot 2), `t734ng=Q(1)-t522s; t734e=t734*t734ng` (slot 3); replaced the 5 RHS swap uses in each slot's selection block with `t392e`/`t563e`/`t734e`. Carry-forward and tag selection unchanged; ADD/MUL (`issub_pre==0`) bit-identical by construction.
- **`stage2_dynemit.rs`**: un-ignored `dynemit_sub49_byte_exact` (`Q(4)-Q(9)`, parser-true binds `[3409920,3736104]`, expects -5, direct build_words+frame_envelope byte-exact). Added `dynemit_mixed_sub_byte_exact` (`Q(2)->a:T; Q(4)-Q(9)->b:T;`, parser-true binds `[3277345,3409920,3735650]`, 500/63/48/7/-5, slot-2 swap suppression).
- **`OPENCODE_RUNBOOK.md`** §4.1: updated C1b/C2a/C2b/C2c filter lists/counts to include the T248+T249 additions (C1b 8, C2a 7, C2b 6, C2c 14); replaced stale T247 rebalance line with T249 cumulative rebalance.

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Pre-read / baseline | HEAD==origin/main==8f9568595a2e2ab1ef71d40e96577b56cba1cda7, clean | 0 |
| SUCCESS | Targeted: `--test stage2_dynemit -- dynemit_sub49_byte_exact dynemit_mixed_sub_byte_exact dynemit_sub94_byte_exact dynemit_add34_byte_exact` | 4 passed, 0 failed, 0 ignored (48.27s test / 51.5s wall) | 0 |
| UNDECIDABLE (CONTENTION) | C1a parallel run (with C1b+C2a) | 6 passed but 304.8s > 300s hard cap; contention artifact | 0 (test) / TIMEOUT class |
| SUCCESS | C1a rerun alone | 6 passed (157.4s) | 0 |
| SUCCESS | C1b (contended 278.2s) rerun alone | 8 passed (151.7s) | 0 |
| SUCCESS | C2a (contended 290.2s) rerun alone | 7 passed (129.8s) | 0 |
| SUCCESS | A1 `--test stage1_lexer` | 4 passed (14.3s) | 0 |
| SUCCESS | A2 `--test split` | 9 passed (5.9s) | 0 |
| SUCCESS | A3 `--test stage1_parser` | 6 passed (61.6s) | 0 |
| SUCCESS | A4 `--test stage1_emit` | 15 passed (120.2s) | 0 |
| SUCCESS | B (39 non-stage2 binaries) | 259 passed (37.9s) | 0 |
| SUCCESS | C2b | 6 passed (114.7s) | 0 |
| SUCCESS | C2c | 14 passed (128.7s) | 0 |
| SUCCESS | Hygiene: `git diff --check` | EXIT=0 | 0 |

**Full §4.1 gate (valid uncontended reruns):** A1 4/14.3s, A2 9/5.9s, A3 6/61.6s, A4 15/120.2s, B 259/37.9s, C1a 6/157.4s, C1b 8/151.7s, C2a 7/129.8s, C2b 6/114.7s, C2c 14/128.7s. **Total 334 executed, 0 failed, 0 ignored, 0 dropped.** Wall sum 931.2s. WARN >150s (not failure): C1a 157.4s, C1b 151.7s (both under 300s hard cap; first parallel attempt was resource-contended and recorded as UNDECIDABLE/TIMEOUT-class for C1a, rerun alone authoritative).

## Hygiene / scope

- `git diff --name-only`: only the 8 allowed paths modified/created (plus this receipt/index/boot/runbook/qnlang/test/seed).
- Untouched: `src/qnlangc-stage1/{types,lexer,parser,emit,cbor,driver_test,pipeline}.qnl`, `src/qnlangc/src/*`, `src/qnir*`, `docs/qnir*`, `docs/index.md`, `README.md`, glossary.
- `git diff --check` EXIT=0. No new glossary slugs / term.html includes. QnLang/QnIR remain `[PENDING]`.
