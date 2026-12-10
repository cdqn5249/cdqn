---
layout: page
title: QnLang T144 nested Q(loop)/Q(fold) latch edge attribution and recursive carried binds
description: Latch BR edges are recorded on the emitting block and carried binds are collected recursively across nested constructs, closing the nested-loop stale-sid gap and the 244-vs-692 B_hat undercount
nav_exclude: true
---

# T144 — Nested `Q(loop)`/`Q(fold)` latch edge attribution & recursive `carried` binds

- Date: 2026-12-10.
- Baseline: `71ee39cbcb07135798ab7c8b64e0e92676493937` (`main == origin/main`, clean; T143 sealed).
- Scope (F19 QnLang-only): `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/{loop_lowering,fold_lowering}.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc-stage1/*` (disk-only LF normalization during the final gate, restored afterwards), `src/qnir*`, `docs/qnlang.md`, `docs/dcc_profile.md`, `docs/qnir*`, `docs/index.md`, runbook.
- Pre-read (incl. §2 lineage lookup): `t139`/`t140` receipts; full `edges.push` audit in `lower.rs` (15 sites: Fold preheader/latch, Load BR/JMP, Loop preheader/latch, Match checks/arms — only the two latch sites attributed to a stale header id; all Match/Load/preheader sites already record on `cur`, the block holding the word buffer); `max_path_charge`; `tests/{loop,fold}_lowering.rs`. The T144-preflight probe (read-only) had demonstrated both defects: nested accumulator restarted at 1 per outer iteration, and lower `B_hat=244` vs QnIR `692` (sequential loops agreed at 508).

## Change (`src/qnlangc/src/lower.rs` only)

1. **Latch edge attribution (both latch sites).** The `Q(loop)` and `Q(fold)` latch `BR` outgoing CFG edges are now pushed to `self.blocks[self.cur]` — the block physically holding the emitted words (`flush_block` extends `blocks[cur].words`, so `cur` is the emitting block by construction) — instead of `self.blocks[loop_b]` (the header variable). With a nested construct in the body, `cur` is the nested join block; the stale attribution corrupted the DP graph and undercounted nested back-edges. Non-nested emission is unchanged (`cur == loop_b`).
2. **Recursive `carried` collection (`Q(loop)` arm).** Carried binds are now collected by a stack walk over the body descending into nested `Q(loop)` bodies, `Q(match)` arms, `Q(load)` `or_else`, `Q(2:split)` arms, calls/tuples/binary/range/postfix/block children — first-bind order preserved. The single exclusion is `Q(fold)` **bodies**: their binds are iteration-local (the fold arm saves/restores `refs`/`types`), so only fold `seq`/`over`/`init` are descended into. An accumulator rebound only inside an inner loop is now threaded around the outer back-edge exactly as unrolled. (`Q(fold)` arm needs no carried change — `(acc, i)` only — and its latch site got fix 1.)
3. Bare nested `Q(fold)`/`Q(loop)` statements inside a fold body remain rejected via the legacy `E_LOWERING_AMBIGUOUS` path (parity with the unrolled fold body rules); nesting via body `Bind` values (the tested shapes) works by recursion.

## Tests (3 new)

- `nested_loop_matches_unrolled_and_bhat` (`loop_lowering.rs`): `trip(2) ∘ trip(3)` accumulator rebound only in the inner body — result exactly **6** under `dcc_loop_1` (both targets, Rust==Python parity, `lower b_hat == 692` matching QnIR, not the pre-fix 244) and identically 6 under the trip-1 unrolled control profile `d`.
- `nested_loop_over_budget_rejected_no_envelope` (`loop_lowering.rs`): pattern-wrapped nested loop with true interior `B_hat = 742` against declared `budget(400 U)` now rejects `E_SMAX_OR_BUDGET` at lowering and the CLI writes **no** envelope.
- `nested_fold_and_mixed_loop_fold_parity` (`fold_lowering.rs`): fold-in-fold (inner fold as body `Bind` value carrying outer `acc` as init → 120), loop-in-fold (loop rebinds the fold binder, 0→3→6), and fold-in-loop (loop-carried `x` threaded through fold init → 120) — all multi-block, `B_hat`-exact, Rust==Python parity under both targets.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | pre-fix probe (T144-preflight evidence, re-verified): nested `b_hat` before fix | lower `244` vs QnIR `692`; after fix lower `692 == 692`, result `6`, both targets/interpreters | 0 | ~15 s |
| FAILURE | targeted `--test loop_lowering --test fold_lowering` try 1 | loop-in-fold sub-case: got `2` (test shape read the fold binder `acc` without accumulating — test bug, not code) | 101 | 3.27 s |
| FAILURE | targeted try 2 (shape: pre-bind `s := acc` in fold body) | `E_NAMESPACE_COLLISION` at gates (same-name rebind in nested block) | 101 | 3.12 s |
| FAILURE | targeted try 3 (`acc + s + Q(1)` threading) | `E_GRAMMAR` — chained `+` not admitted | 101 | 3.20 s |
| SUCCESS | shape fix (`acc + s -> t; t + Q(1) -> s` → binder-rebind form), targeted try 4 | **11/11** (loop 6, fold 5) | 0 | 3.8 s |
| SUCCESS | disk LF normalization (diff-empty) + final gate: full `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc` (750 s cap), once | **149/149** (146 + 3 new) | 0 | 449.36 s |
| SUCCESS | restore CRLF checkout form; `git status -- src/qnlangc-stage1` empty; `git diff --check` | EXIT=0; only scoped files | 0 | not timed |

Each failure was a test-shape defect diagnosed from the exact diagnostic (never code thrashing); the code fix itself was verified by the pre/post probe (`244 → 692`, result `6`). All processes awaited; exit codes captured unmasked. No `UNDECIDABLE` events.

## Frozen artifacts

Stage-1 `.qnl` contents and pins untouched (final Stage-1 git status empty, CRLF checkout form restored). `src/qnlangc` **149/149** full suite; all `trip_ceiling = 1` paths bit-identical (no existing pin moved). QnIR files untouched (`src/qnir` 76/76, Python 84/84, digests stand). QnIR `[PENDING]`, QnLang `[PENDING]`. Sealed by the T144 commit recorded in `git log` (no self-hash amend).
