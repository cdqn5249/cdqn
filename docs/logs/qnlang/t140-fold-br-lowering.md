---
layout: page
title: QnLang T140 Q(fold) multi-block BR/JMP lowering under trip_ceiling > 1
description: Lower Q(fold) to a reducible single-header BR/JMP loop under dcc_loop_1 (ARR_LEN once pre-loop, (acc, i) carried, inclusive/exclusive limits), count literal fold ranges in Gate 14 and the SCC-additive state sum, and keep trip-1 folds bit-for-bit
nav_exclude: true
---

# T140 — `Q(fold)` multi-block `BR`/`JMP` lowering under `trip_ceiling > 1`

- Date: 2026-12-10.
- Baseline: `1098dadece74d861fcca2d4976e7c1be431f85da` (`main == origin/main`, clean; T139 sealed).
- Scope (F19 QnLang-only): `src/qnlangc/src/lower.rs`, `src/qnlangc/src/gates.rs`, new `src/qnlangc/tests/fold_lowering.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc-stage1/*` (disk-only LF normalization during the final gate, restored afterwards; Stage-1 status empty), `src/qnir*`, `docs/dcc_profile.md`, `docs/qnlang.md`, `docs/qnir*`, runbook.
- Pre-read (incl. §2 lineage lookup): `t139` receipt (join offset `jat+5+arity`, `flush_block` before backward `place_target`, `ADD` without extra rtag — all applied at first try); `t112` receipt (SCC-additive Gate 14, Cartesian enc-4 branch preserved); `docs/qnlang.md` §7.2 T99 post-mortem (the `ARR_LEN` tag-18 site — reproduced once as a bound bug, see verification); `lower.rs` Fold legacy arm + T139 Loop arm; `gates.rs` Gate 14 / `loop_state_count`; tests `fold`, `t55_fold_paths`, `loop_lowering`, `arrays`.

## Change

- `lower.rs`: new `NodeKind::Fold` arm guarded on `trip_ceiling > 1`; the legacy unrolled arm below is untouched (trip-1 profiles, Stage-1 drivers, Qchem bytes stay bit-for-bit; note the legacy arm's `lo..hi` loop ignores `Range.excl` — preserved deliberately, the BR path honors inclusive/exclusive correctly).
  - Preheader: `seq`/`init` evaluated, `ARR_LEN` emitted **once** with `bnd(cap)` (container cap, not the range limit — QnIR checks `len <= bnd` against the store, the T99 site), dynamic `lo`/`hi` evaluated here via `value()` (literals as tight `CONST`s; range `CONST` bounds cover both endpoints so empty/reversed ranges cannot fatal). Limit = `hi` for `..<`, `ADD(hi, 1)` for inclusive `..`.
  - `BR` on `CMP(i, limit)` (the T139 `(0,1)` encoding) carries `(acc, i)` into the loop block and `(acc)` into an arity-1 join. Loop block rebinds `binders` to arg sids, emits the body once with `refs`/`types` saved and restored around it (legacy per-iteration scoping; body binds are iteration-local exactly as unrolled), then `ADD(i, 1)` + `CMP` + back-edge/exit `BR`. If the body has no tail, the next acc is a single emitted `ARR_GET(arr, i)` (legacy fallback), so no wasted per-iteration `ARR_GET` when the body reads elements itself. Non-`Bind`/non-`drop` body statements diag `E_LOWERING_AMBIGUOUS` exactly as legacy.
  - Empty ranges (`lo >= hi` exclusive, `lo > hi` inclusive) exit on the preheader `BR` carrying `init` — body never executes.
- `max_path_charge` (T139 trip-aware DP) needed **no change**: fold back-edges are dominator back-edges like loop back-edges, and entry + callee interiors both matched QnIR `B_hat` in tests.
- `gates.rs`: `Facts.fold_trips` records literal fold iteration counts (`hi-lo`, `+1` inclusive, 0 when reversed) via a new `fold_iters` helper; dynamic endpoints record nothing (evaluated at runtime by the BR lowering, bounded only by the back-edge DP budget — documented static/dynamic split). Gate 14: under `trip_ceiling > 1`, literal iterations above the ceiling reject with `E_SMAX_OR_BUDGET` (both targets, mirroring the T139 loop check). `loop_state_count` gains a `count_folds` flag (set only when `trip_ceiling > 1`): a literal fold then contributes its `(iters+1)` factor exactly like a `Loop` site in the SCC-additive sum; trip-1 counting is unchanged, as is the enc-4 Cartesian product over `f.loops`.

## Tests (`src/qnlangc/tests/fold_lowering.rs`, 4 tests)

- `fold_exclusive_inclusive_and_trip8_multiblock_parity`: `[Q(0)..<Q(4)]` (=100) and `[Q(1)..Q(4)]` inclusive (=140) `ARR_GET` accumulation, ceiling-width `[Q(0)..<Q(8)]` (=36), pure arithmetic accumulator (=4), and dynamic `[lo..<hi]` endpoints (=90) — all `blocks > 1` with Rust==Python parity and `B_hat` agreement under both `qir-enc-5` and `qir-enc-4`.
- `fold_in_callee_multiblock_parity`: fold inside a pattern (array built and dropped inside the callee — containers cannot cross `OP_CALL`, T56 gate) executes with parity under both targets (=61).
- `fold_empty_range_returns_init`: `[Q(3)..<Q(3)]` init 7 and `[Q(4)..Q(2)]` init 9 return `init` cleanly under both targets.
- `fold_exceeding_trip_ceiling_rejected_no_envelope`: `[Q(0)..<Q(9)]` and `[Q(0)..Q(8)]` (9 iterations) reject at Gate 14 under `dcc_loop_1` with no `.cbor` written by the CLI; control: the same range under `d` (trip-1) is admitted on the legacy path unchanged.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| FAILURE | targeted `--test fold_lowering` try 1 | envelope `ARR_LEN(18)` fatal `EXPRESSION_TOO_COMPLEX` — bound was the range limit (4) < len (5); the T99 site | 101 | 3.77 s |
| FAILURE | targeted try 2 (ARR_LEN bound → container cap) | 3 failures: callee test shape (container param gate-rejected, T56) rewritten to allocate inside; `last_scalar` picked the trailing `CMP out=0` (fold itself computed 100 — confirmed by trace probe) fixed by ending programs with `total + Q(0)`; trip-8 test dropped its store chain | 101 | 3.87 s |
| FAILURE | targeted try 3 | empty-range `CONST` fatal: reversed-range `lo=4` exceeded its `bnd(limit=3)`; range CONST bounds widened to `max(cap, limit)`; trip-8 gates shape fixed | 101 | 2.01 s |
| SUCCESS | targeted try 4 | **4/4** | 0 | 5.64 s |
| SUCCESS | adjacent suites `--test fold --test t55_fold_paths --test loop_lowering --test arrays` | **21/21** (8+5+4+4) | 0 | not timed separately |
| SUCCESS | disk LF normalization (diff-empty) + final gate: full `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc` (750 s cap), once | **145/145** (141 + 4 new) | 0 | 452.54 s |
| SUCCESS | restore CRLF checkout form; `git status -- src/qnlangc-stage1` empty; `git diff --check` | EXIT=0; only scoped files | 0 | not timed |

Each failure was diagnosed from an exact trace/gate message before the next try. All processes awaited; exit codes captured unmasked. No `UNDECIDABLE` events.

## Frozen artifacts

Stage-1 `.qnl` contents and pins untouched (final Stage-1 git status empty, CRLF checkout form restored). `src/qnlangc` **145/145** full suite. QnIR files untouched in T140, so T137 digests stand (`E = 5a438424…15da`, trace `369ada2b…5866`, K/C/B/F27/F6; `src/qnir` 76/76, Python 84/84). QnIR `[PENDING]`, QnLang `[PENDING]`. Sealed by the T140 commit recorded in `git log` (no self-hash amend).
