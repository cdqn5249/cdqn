---
layout: page
title: QnLang T182 Gate 14 alignment and affine container hardening in gates.rs
description: Uniform (trip_ceiling+1) Gate-14 back-edge pricing under trip>1 matching QnIR pre-DP; path-sensitive affine consumption (branch snapshots reconciled at joins, sequential split arms, loop-capture ban with carried-version exemption, bare-expression container drops)
nav_exclude: true
---

# T182 — Gate 14 `S_max` alignment + affine hardening (`gates.rs`)

- Date: 2026-12-13.
- Baseline: `404750e8e9269a2529c731a1ef8069aeed88b9d0` (`main == origin/main`, clean; T181 sealed).
- Scope (F19 QnLang-only): `src/qnlangc/src/gates.rs`, `src/qnlangc/tests/t182_gate14_affine.rs` (new), this receipt, qnlang index, boot. No `lower.rs`, no Stage-1 seed edits (LF-normalized on disk only for the full run, restored CRLF after; tree clean), no spec edits.
- Pre-read (incl. §2 lineage): `t112` (Gate 14 SCC sum), `t132` (scope-keyed consumed), `t140` (fold BR lowering + literal counting), `t144` (loop-carried binds), `t150` (container moves), T180 preflight (all six falsifiable shapes), T181 follow-up note.

## Change

**Gate 14** (`loop_state_count` + Cartesian branch): under `trip_ceiling > 1` every emitted back-edge — `Q(loop)` and literal **and dynamic-range** `Q(fold)` — prices at the uniform profile factor `(trip_ceiling + 1)` per SCC nesting level/product, matching QnIR's pre-DP `Σ|SCC_i|·(trip+1)^|BE_i| <= S_max`. The separate `trip(K) <= trip_ceiling` and literal `fold_iters <= trip_ceiling` checks are unchanged; `trip_ceiling == 1` behavior is unchanged.

**Affine evaluation** is now path-sensitive over collect-recorded calls annotated with path context (`CtxFrame`: match/split/load arms, loop/fold bodies with body scope + fold binders):

- Branch arms (`Q(match)`, `Q(load)...or_else`) evaluate on isolated snapshots reconciled at joins: outer containers must be consumed unanimously (all arms or none) or `E_AFFINE_MISSING_DROP` fires once at the first consuming span; mutually exclusive both-consume is admitted. Silent arms pad from branch-group metadata. `Q(2:split)` arms are **sequential**, not branches — the guarded-sum lowering executes both arms (probe-verified: both-consume double-consumes at runtime), so both-consume rejects `E_AFFINE_DOUBLE_CONSUME` and one-consume admits.
- Loop-capture ban: consuming an outer linear container (`drop`/`arr_set`/`store`/`batch`/user-call move) inside a `Q(loop)`/`Q(fold)` body rejects `E_AFFINE_DOUBLE_CONSUME` (loop-capture wording), with exemptions for loop-local containers, fold binders, and version-producing carried chains (`arr_set`/`store`/`batch` results rebound to the same name or flowing to the loop tail — the legitimate builder pattern, e.g. `loop_in_callee_multiblock_parity`).
- Bare expression statements (`pass(arr2);`, `Q(arr_new)<...>;`, version-producing builtins, container-returning calls) discarding an owned container reject `E_AFFINE_MISSING_DROP` (detected at collect time in Block statements and top-level `$stmt` bodies).

## Tests

- **New** `t182_gate14_affine.rs` (15 tests): Gate-14 nested-4 `trip(2)` loops and nested-4 dynamic folds rejected `E_SMAX_OR_BUDGET` (no envelope via `--emit-qir`), `k=3` dynamic folds admitted (`1414` exact parity, SUCCESS); match both-consume clean (`124` parity), match one-consume rejected, split both-consume rejected / one-consume clean (`124`), load `or_else`-consume rejected / consistent clean (`134`); loop- and fold-capture rejected, loop-local create+drop clean (`394`), carried-version chain clean; bare `pass(arr2);` and bare `Q(arr_new)` rejected `E_AFFINE_MISSING_DROP`.
- Existing suites unaffected: targeted 48/48 (`t56_safety_gates`, `gates_scope_collision`, `split`, `loop_lowering`, `fold_lowering`, `call_containers`, + new), full suite **201/201** with all Stage-1 pins (`20272`/`35956`/`40710`/`43672`) intact.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Baseline verify `404750e` clean + pre-reads (`gates.rs` collect/Gate14/affine, receipts t112/t132/t140/t144/t150, harnesses) | complete | 0 | <60 s |
| SUCCESS | Probe crate (T180 shapes + split/load/fold/local/k3/bare variants) | Gate-14 rejects, affine verdicts measured per shape | 0 | <60 s |
| SUCCESS | `cargo test --offline -q --test t182_gate14_affine` | **15/15** | 0 | 0.5 s |
| SUCCESS | Targeted `--test t56_safety_gates --test gates_scope_collision --test split --test loop_lowering --test fold_lowering --test call_containers --test t182_gate14_affine` (`90 s` cap) | **48/48** | 0 | 8.4 s |
| SUCCESS | Stage-1 LF-normalize on disk (except CRLF-pinned `types.qnl`); pins re-verified (`b768079d`/`bfc13d1a`/`af1df81a`) | pins match | 0 | <10 s |
| SUCCESS | Full `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnlangc`, `450 s` cap) | **201/201** | 0 | 393 s |
| SUCCESS | Restore Stage-1 CRLF in place; `git status` in `src/qnlangc-stage1`, `src/qnir*` | clean (lexer CRLF sha `4ebe4c77…`) | 0 | <10 s |
| SUCCESS | `git diff --check` / F19 scope (`git status -s`) | EXIT=0; only `src/qnlangc/src/gates.rs`, `src/qnlangc/tests/`, `docs/logs/qnlang/`, boot | 0 | — |

No `FAILURE`/`UNDECIDABLE` events. All processes awaited.

## Frozen artifacts

Emitted envelopes and Stage-1 pins unchanged; 84/84 corpus untouched (qnlangc-only gate changes); QnIR `[PENDING]`, QnLang `[PENDING]`.
