---
layout: page
title: QnLang T211 per-exit LoopExit affine reconciliation
description: Supersedes the T198 v1 blanket ban on body-local containers in break-containing loops - a container first declared inside a loop body is now admitted iff consumed on every reachable exit (each break snapshot plus fallthrough, unless the body ends in an unconditional direct break), with break-terminated branch arms excluded from join unanimity and nested-loop breaks attached to their innermost loop only; qnlang draft.29; src/qnlangc 284/284 as shards
nav_exclude: true
---

# T211 — per-exit LoopExit affine reconciliation (`gates.rs`)

- Date: 2026-12-15.
- Baseline: `3cc482fbb01c5dddeb7435b03c309f72dc392b64` (`main == origin/main`, clean; T210 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc/src/gates.rs` only in `src/`, `src/qnlangc/tests/t211_loop_exit_affine.rs` (new Shard-B suite, 8 tests), `src/qnlangc/tests/t198_break_and_module_if.rs` (the one v1-ban expectation flipped to the admitted per-exit shape, executed), `docs/qnlang.md` (draft.29), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc/src/{parser,ast,lower,modules,exposer,main,dcc}.rs`, `src/qnlangc-stage1/*` (disk-only LF normalization of lexer/parser/emit during the gate, `types.qnl` kept CRLF, restored afterwards), `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary. Zero new glossary slugs or `term.html` includes (qnlang 54/50 preserved). **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): D(T211) three-track preflight (Track Z selected: gates-only, envelope-neutral); T198 receipt/affine-v1 deferral.

## Design

- **Break events:** the walk `Break` arm now records a synthetic `break-event` call (mirroring the `wallclock` synthetics) only on the admitted path (innermost loop, not fold/split, `trip_ceiling > 1`), attributed by the call's recorded `CtxFrame` path to its innermost loop.
- **Branch arms:** `AffineFrame::Branch` gains `arm_breaks`; at a `break-event`, every enclosing branch frame marks its current arm break-terminated. Branch finalize excludes break-terminated arms from join unanimity (empty-relevant guard included); their consumption is reconciled at the loop instead, so drop-in-break-arm + drop-after-join admits while break-without-drop still rejects at the loop exit.
- **Loop exits:** `AffineFrame::Loop` gains `break_states` (consumed-set snapshots at each `break-event` targeting that loop — nested loops attach only to the innermost frame) and `tail_is_break` (precomputed at walk: tail break, or last statement of a tail-less block). At finalize, every container first declared inside the body must appear in every break snapshot and in the fallthrough state (unless `tail_is_break`); otherwise `E_AFFINE_MISSING_DROP` at the first consuming span, marked inconsistent so the final sweep does not double-report (branch-diagnosed keys are not re-diagnosed). Zero-break loops and the T182 outer-container loop-capture ban are unchanged (fold frames carry empty `break_states`, reducing to the prior fallthrough rule).
- The T198 v1 ban block is deleted; `break_loop_ids`/`break_loop_scopes` remain only as walk-time admission records feeding the synthetic events.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `3cc482f` clean; pre-reads complete | complete | 0 | — |
| SUCCESS | Targeted: `--test t211_loop_exit_affine --test t198_break_and_module_if --test t182_gate14_affine --test t195_if_match_control --test loop_lowering` | `53` passed (8+10+15+12+8) | 0 | <10 s |
| SUCCESS | Shard A1: `--test stage1_lexer` (seeds LF-normalized on disk) | `4` passed | 0 | 14.02 s |
| SUCCESS | Shard A2: `--test split` | `9` passed | 0 | 4.47 s |
| SUCCESS | Shard A3: `--test stage1_parser` | `5` passed | 0 | 34.73 s |
| SUCCESS | Shard A4: `--test stage1_emit` | `15` passed | 0 | 97.92 s |
| SUCCESS | Shard B (30 binaries incl. new `t211_loop_exit_affine`) | `224` passed | 0 | 44.28 s |
| SUCCESS | Shard C1a (pipeline 5 fns by filter) | `5` passed | 0 | 109.66 s |
| SUCCESS | Shard C1b (pipeline 5 fns by filter) | `5` passed | 0 | 82.01 s |
| SUCCESS | Shard C2a (dynemit 5 fns by filter) | `5` passed | 0 | 80.85 s |
| SUCCESS | Shard C2b (dynemit 5 fns by filter) | `5` passed | 0 | 83.46 s |
| SUCCESS | Shard C2c (dynemit 7 fns by filter) | `7` passed | 0 | 55.66 s |
| SUCCESS | Restore CRLF checkout form; seed git diff empty; all 8 seed pins intact (types raw `be1e5d89`, cbor `67e02e42`, lexer `b768079d`, parser `39bb0068`, emit `af1df81a`, pipeline `ef55bf30`, dynemit `2039bca0`, driver_test `81838018`) | verified | 0 | <5 s |
| SUCCESS | Hygiene: `git diff --check`; qnlang bijection 54/50; backticks even; dollar 0 in docs; no BOM; boot ≤ 40 lines | EXIT=0 | 0 | — |

No `FAILURE` events. Full gate: `284` tests as shards (A `33` + B `224` + C1a/C1b `10` + C2a/C2b/C2c `17`), `607.06s` summed wall across gate shards, every shard ≤ `300s` hard ceiling and every Stage-2 sub-shard ≤ `150s`.

New-suite coverage: positives executed with Rust/Python parity (both-arms drop; break-arm drop + latch drop; unconditional direct break; nested inner-loop break with outer body-local container); negatives assert exact codes (break-before-drop and drop-only-on-break → `E_AFFINE_MISSING_DROP`; drop-before-if + drop-in-break-arm → `E_AFFINE_DOUBLE_CONSUME`; outer container consumed in loop → capture `E_AFFINE_DOUBLE_CONSUME` preserved).

## Frozen artifacts

No seed byte, pin, opcode, charge, or envelope changes (C1/C2 byte-exact green under the changed binary; previously admitted programs unaffected — the change only admits per-exit-consumed body-local shapes and re-diagnoses missing-consumption shapes under the loop-exit text). QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried

- **Both-arms-break joins:** a branch whose every arm breaks has no fallthrough; `tail_is_break` detection covers direct tail/statements-last breaks, but an if-both-arms-break tail is treated as having a fallthrough exit (conservative: may reject a body-local container consumed only on the break exits). Recorded as a narrowing residual.
- `break_loop_ids`/`break_loop_scopes` are now admission/walk records only; their remaining readers are the walk attribution itself.
- G4 `PROMOTE` textual witness, G5 dead proof exemption, `Qchem` gaps (carried from T208/T209).
