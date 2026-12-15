---
layout: page
title: QnLang T204 pipeline emit_program sentinel E2E coverage and A3 reachability
description: End-to-end Rust+Python parity coverage for pipeline.qnl emit_program sentinel selection (arr_len(words)==0 on a sentinel bind at its nodes-array boundary), the A3 mid-build overflow unreachability proof recorded in qnlang draft.22, and the recorded parse_all fatal boundary on invalid-transition streams; src/qnlangc 251/251
nav_exclude: true
---

# T204 — Pipeline sentinel E2E coverage (A5) + A3 reachability record

- Date: 2026-12-15.
- Baseline: `db29a6047a01a1c36c1f32f0aa786fa3faf9dbdf` (`main == origin/main`, clean; T203 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc/tests/stage2_pipeline_seed.rs` (one additive test + one `parse_bhat` helper; existing `run_case` valid-path tests and all pins untouched), `docs/qnlang.md` (draft.22 — §7.2 was stale on the A3 residual, see below), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc/src/*`, `src/qnlangc-stage1/*` (disk-only LF normalization of lexer/parser/emit during the final gate, types.qnl kept CRLF, restored afterwards), `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary. Zero new glossary slugs or term includes (qnlang 50/50 preserved). **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): T204 BOC preflight (A3/A5/Stage-2/LoopExit ranking); `stage2_pipeline_seed.rs` harness (`driver_src`, `run_case`, `setup` pin discipline); `pipeline.qnl` `emit_program` sentinel guard (seb/iserr tail-select at lines 264–278, 665–666); `dynemit.qnl` slot-63 marker logic (lines 889–914); `docs/qnlang.md` §7.2 verbatim (draft.13 boundaries paragraph + draft.16 supersession).

## Findings (probe-verified before coding)

- **A3 is unreachable for admitted inputs.** `build_words` admits at most 3 statement binds — the beyond-bind check (`eb4`, dynemit.qnl:189-203) dominates word count independent of emission size — and worst-case emission is bounded by the fixed 11-word header, at most 9 words per bind (maximum-size immediate/bound encodings), and the emit/halt tail: **≤ ~51 words measured** (largest verified admitted shape `mixedmul`, 500 B envelope) against the 63-word marker threshold and 64-word write ceiling (≥12 words of margin, at least one full extra statement). The `eovf` branch is dormant until the bind limit or statement set expands, and fails safe (slot-63 MAX → empty frame) whenever it fires. §7.2 previously framed this as a live mid-build residual without the reachability bound — corrected in draft.22 (additive paragraph; historical text preserved).
- **Invalid-transition streams cannot reach `emit_program` today.** A five-stream CLI sweep (`3++4`, `-3+4`, `3+*4`, `3+4+5`, `++3`) through `lex_all -> parse_all` fatals **inside `parse_all`** on poisoned-state slot arithmetic (identical `EXPRESSION_TOO_COMPLEX` in both artifacts, `emit_program` never entered), even though `parse_step` itself emits sentinel binds cleanly at Stage-1 (T193 tests). The `emit_program` guard is therefore exercised at its designed input boundary — a nodes array carrying a sentinel bind — and the parse_all fatal boundary is recorded as a residual (follow-up candidate, not fixed here: seed edits were out of scope).

## Changes

- **Test (`stage2_pipeline_seed.rs`):** new `pipeline_invalid_syntax_sentinel_empty_parity` — builds the 16-slot nodes array directly (slot 1 = sentinel bind word `4294967295`, exactly as parser.qnl emits it), calls `pipeline::emit_program`, and asserts `arr_len(words) == 0` with exact key-line/trace parity and lower==QnIR `B_hat` in both artifacts; plus a small `parse_bhat` helper mirroring the other harnesses. Stock `run_case` drivers are untouched (their slot-53 read cannot express the empty result).
- **Docs (`qnlang.md` draft.22):** Revision Record + §7.2 A3/A5 clarification paragraph (unreachability bound, sentinel E2E coverage, parse_all fatal boundary). No other spec text changes; bijection preserved.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `db29a60` clean + pre-reads (harness, sentinel guard sites, §7.2 verbatim) | complete | 0 | <120 s |
| SUCCESS | Five-stream CLI sweep (`3++4`, `-3+4`, `3+*4`, `3+4+5`, `++3`) through lex/parse/emit | all identical `EXPRESSION_TOO_COMPLEX` inside `parse_all`; `emit_program` never reached — design pivot to nodes-boundary driver recorded | 0 | ~5 min (background sweep) |
| FAILURE | Targeted `--test stage2_pipeline_seed pipeline_invalid_syntax_sentinel_empty_parity` try 1 | compile `E0433`: harness has no `std::fs` import (existing code qualifies inline) | 101 | 0.42 s |
| SUCCESS | `std::fs::` qualification fix + targeted single test | **1 passed** (sentinel empty parity, both artifacts) | 0 | 6.29 s wall (5.12 s test) |
| SUCCESS | `--test stage2_pipeline_seed` full file (150 s cap) | **6/6** (5 prior + sentinel) | 0 | 76.71 s test time |
| SUCCESS | Final gate: LF-normalize lexer/parser/emit only (types.qnl CRLF pin kept), `CARGO_INCREMENTAL=0 cargo test --offline -q` once (540 s cap) | **251/251** (250 prior + 1 new), 0 failed | 0 | 412.59 s wall |
| SUCCESS | Restore CRLF checkout form for lexer/parser/emit | all 8 seed digests/CRLF counts byte-identical; stage1 git-diff empty; all pins intact | 0 | <5 s |
| SUCCESS | Hygiene: `git diff --check`; qnlang bijection 50/50; backticks even; dollar 0 in docs; no BOM; boot ≤ 40 lines | EXIT=0 | 0 | — |

One `FAILURE` event: a missing-import compile error in the new test (harness convention is fully-qualified `std::fs::`), fixed in place. No `UNDECIDABLE` events. All processes awaited; exit codes captured unmasked.

## Frozen artifacts

Stage-1 seed pins intact (final stage1 git-diff empty). No `src/qnlangc/src/*` change (`--emit-qir` CLI used read-only for the sweep probe). 84/84 QnIR corpus untouched. QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried (BOC ranking from preflight, unchanged)

- **`parse_all` poisoned-state fatal** (newly recorded): invalid-transition streams die inside pipeline `parse_all` slot arithmetic before `emit_program` can select empty; making the full lex→parse→emit sentinel path clean is a seed (`pipeline.qnl`) follow-up candidate.
- **LoopExit affine reconciliation:** medium-high gates effort, no current consumer shape blocked — deferred behind A5-class closures.
- **Stage-2 expansions:** ≥100-digit operands (bind-format widening ripples all seeds; emit-driver budget at 97%) and key-9 emission (bind-format + framer callee table) remain the larger increments; runbook §6 batching controls trigger when either is selected.
