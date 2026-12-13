---
layout: page
title: QnLang T181 in-DP OP_CALL folding and maximal-prefix alignment in lower.rs
description: max_path_charge prices OP_CALL interiors per traversal (bottom-up folded extras) and maximal-prefix latch terminals, matching QnIR T179/T180 exactly; emitted bytes unchanged; falsifiable budget-threshold regression tests
nav_exclude: true
---

# T181 — In-DP `OP_CALL` folding + maximal-prefix `lower` DP

- Date: 2026-12-13.
- Baseline: `f8989a84170c03bca0d1b414f4674b226aac4de5` (`main == origin/main`, clean; T180 sealed).
- Scope (F19 QnLang-only): `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/t181_in_dp_folding.rs` (new), this receipt, qnlang index, boot. No `src/qnlangc-stage1/*` edits (LF pins normalized on disk only for the full-suite run and restored to CRLF checkout form after; `git status` clean), no emitted CBOR byte changes.
- Pre-read (incl. §2 lineage): `t164` (per-site `direct[]` flat counting), `t179` (QnIR maximal-prefix DP), `t180` (QnIR in-DP folding + per-program ceilings), T180 preflight (lower/QnIR flat-fold parity with shared false admissions), `lower.rs` DP/emission regions, `calls`/`loop_lowering`/`fold_lowering` harnesses.

## Change

`lower.rs` admission DP now computes the identical bound to QnIR (T179+T180):

- **In-DP folding**: `dp_charge(blocks, trip_ceiling, fold, logical)` prices each `OP_CALL` site at `base + fold[cid]` per DP traversal (`Emitter::block_charge` consults a new per-instruction `op_callees` record flushed into `BlockOut`). Callee interiors are computed bottom-up after emission (descending cid over stashed per-callee block lists with logical-map snapshots); entry `B_hat = 20 + dp_charge(entry, folded)` with no flat post-DP summation. `cur_direct`/`direct[]`/`call_targets` flat recording and `folded_interior` are removed; budget checks keep their form (`20 + folded[cid]`, segment = folded minus `OP_RET` charge).
- **Maximal-prefix terminals**: a refused back-edge branch contributes the priced prefix ending before the latch charge (`total - latch_charge`) instead of being dropped, mirroring QnIR `bhat.rs` block semantics. Granularity note: lower is block-level, so a pruned `CLOAD`/`TBL_GET` fallback prefix prices through the block minus its terminator rather than QnIR's instruction-level through-the-`CLOAD` cutoff; no existing or new falsifiable shape hits that delta (native loop lowering fuses header+body, where maximal ≤ exit path).
- Emitted CBOR bytes are unchanged: only charge accounting moved.

## Tests

- **New** `t181_in_dp_folding.rs` (5 tests): loop-call `trip(8)` exact parity (`B_hat = 456`, was 344 flat with fuel exhaustion), big-interior loop `trip(3)` (`1248`, was 432), budget falsification (pattern `mid` true bound `442 U`; declared `400 U` between old flat and in-DP bounds now rejects `E_SMAX_OR_BUDGET` with no envelope), match-arms max-not-sum (`124` entry bound admitted under declared `120 U` pattern budget that the old flat sum would have rejected), transitive nested loop-in-callee (`460` exact parity). All executions Rust==Python parity.
- Existing pins unchanged: `stage1_parser` `20272`-family, `stage2_pipeline_seed` `35956`, `stage2_dynemit` `40710`/`43672`, K/C/B/F27/F6 all reproduce; full suite **186/186**.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Baseline verify `f8989a8` clean + pre-reads (t179/t180/t164, `lower.rs` DP/emission, test harnesses) | complete | 0 | <60 s |
| SUCCESS | Debug build after DP refactor | clean | 0 | <60 s |
| SUCCESS | Probe crate (T180 shapes + budget thresholds) | lower == QnIR: 456/1248/564/112, budget 442 vs 400 reject, match 106 under 120 | 0 | <30 s |
| SUCCESS | `cargo test --offline -q --test t181_in_dp_folding` | **5/5** | 0 | 1.1 s |
| SUCCESS | Targeted `--test calls --test call_containers --test loop_lowering --test fold_lowering --test bootstrap --test worked` (`90 s` cap) | **51/51** | 0 | 11.1 s |
| FAILURE | Full-suite attempt 1: `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnlangc`) | 14 `stage1_emit` digest-pin failures — Stage-1 files left in CRLF checkout form (pins are LF digests), unrelated to this change | 101 | 19.8 s |
| SUCCESS | Disk form corrected per runbook §5 (LF-normalize all Stage-1 `.qnl` except CRLF-pinned `types.qnl`; pins re-verified `b768079d`/`bfc13d1a`/`af1df81a`) | pins match | 0 | <10 s |
| SUCCESS | Full-suite attempt 2 (final gate, `450 s` cap) | **186/186** | 0 | 381.3 s |
| SUCCESS | Restore Stage-1 CRLF checkout form in place; `git status` in `src/qnlangc-stage1` | clean (lexer CRLF sha `4ebe4c77…` restored) | 0 | <10 s |
| SUCCESS | `git diff --check` / F19 scope (`git status -s`) | EXIT=0; only `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/`, `docs/logs/qnlang/`, boot (`src/qnlangc-stage1`, `src/qnir*` clean) | 0 | — |

No `UNDECIDABLE` events. All processes awaited. The one `FAILURE` row is the Stage-1 CRLF/LF disk-form precondition, corrected per runbook §5 and re-verified green.

## Frozen artifacts

Emitted envelopes byte-identical (digest pins in `stage1_emit`/`stage2_*` unchanged); `B_hat` pins `20272`/`35956`/`40710`/`43672` unchanged; QnIR `[PENDING]`, QnLang `[PENDING]`.
