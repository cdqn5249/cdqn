---
layout: page
title: QnLang T192 exact per-callee F_max peak-liveness parity in lower.rs
description: Post-lowering exact F_max check mirroring the QnIR gateway metric max(peak, max_b arity(b)) <= f_max per callee (emission-time uses/defs recording, worklist backward-liveness fixpoint, E_SMAX_OR_BUDGET with no envelope); Gate-14 argc conjunct retained, entry stream ungated, gates-only --check residual documented; 208/208 full suite
nav_exclude: true
---

# T192 — Exact per-callee `F_max` peak-liveness parity (`lower.rs`)

- Date: 2026-12-14.
- Baseline: `7b0a5612555b24231bd788faafd1e0ea13d002e9` (`main == origin/main`, clean; T191 sealed at this task's pre-check).
- Scope (Tier-1 / F19 QnLang-only): `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/t192_fmax_peak.rs` (new), `docs/dcc_profile.md` (draft.7), `docs/qnlang.md` (draft.15), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc/src/gates.rs` (argc conjunct retained verbatim), `src/qnlangc-stage1/*` contents/pins, `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary. Zero new glossary slugs or `term.html` tags (dcc 0/0, qnlang 50/50 bijections preserved).
- Pre-read (linchpin lineage): qnir receipts `t126` (adjudication: peak-not-total definition), `t127` (exact backward liveness), `t177` (max-arity term); qnlang receipts `t94` (Gate-14 argc origin + recorded nuance), `t96`/`t98` (lattice, no f_max change), `t112` (Gate-14 ceiling separation), `t182` (uniform pricing; honest f_max residual); `docs/dcc_profile.md` §5 draft.6 amendment; `docs/qnir_calls.md` §8.2.1/draft.36.3+36.6 metric text; QnIR sources `interp.rs` (`exec_uses`, `peak_live_values`, backstops), `main.rs` gateway loop, `calls.rs` metric fns.

## Finding closed

Since T94, Gate 14 checked only declared callee `argc`; a callee whose simultaneous-liveness peak (or non-entry block arity) exceeded `f_max` passed compilation and produced an envelope the QnIR gateway then refused. The compiler now enforces the identical metric on the emission path.

## Change (`src/qnlangc/src/lower.rs` only)

1. **Emission-time recording:** `push()` records per-instruction operand uses, terminator successors (BR/JMP), and CLOAD/TBL_GET fallback block (`insn_uses_succ`, mirroring `exec_uses` operand positions) into parallel `BlockOut` fields flushed beside `op_tags`; `emit()` stamps its returned sid as the defining id. Callee swap-out/in at the `mem::take` handshake carries the four new buffers.
2. **Exact fixpoint:** `peak_live` ports QnIR `peak_live_values` node-for-node (block-entry nodes define arg sids; instruction nodes use recorded uses/defs; successors = terminator targets, HALT/RET sinks, fallback+fallthrough) via a worklist (same least fixpoint, predecessors-only revisits).
3. **Check placement:** in `run()` after callee emission, per callee `max(peak_live, max_b arity(b)) > dcc_prof.f_max` pushes `E_SMAX_OR_BUDGET` (budget-check precedent: dual-channel diag, `ok=false`, no envelope). Entry stream is not gated (QnIR gateway is callee-only); Gate 14's pre-lowering `argc` conjunct is untouched; gates-only `--check` remains argc-only (recorded residual at dcc draft.7).

## Tests (new `t192_fmax_peak.rs`, 4 tests)

- Baseline (`d`, f_max=64): callee peak 64 accepted (Rust+Python SUCCESS parity, B_hat agreement, both targets) vs peak 65 rejected (`E_SMAX_OR_BUDGET`, no envelope incl. CLI no-file).
- Strict (`dcc_strict_1`, f_max=32): peak 32 accepted vs 33 rejected.
- Non-entry arity: callee loop header arity 66 > 64 rejected.
- Negative control: entry-stream-only peak 65 compiles and executes SUCCESS in QnIR (entry ungated, parity).

`dcc_profile` suite (20) and `t182_gate14_affine` (15) pass unmodified.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | T191 seal (`7b0a561` push/reset, clean) + Step-0 reads (interp/main/calls metric sites, lower BlockOut/push/emit/flush/budget, dcc §5, calls §8.2.1/§8.3) | complete | 0 | <120 s |
| FAILURE | First compile of the patch | `E0063` missing initializer fields for the new Emitter buffers (one literal site) | 101 | <10 s |
| SUCCESS | Targeted: `--test t192_fmax_peak --test dcc_profile` | t192 4/4, dcc_profile 20/20 (boundaries exact: 64/65, 32/33) | 0 | <5 s |
| FAILURE | Full run 1 (naive reverse-sweep fixpoint, seeds LF-normalized) | tests green but **670.3 s > 450 s cap** (fixpoint rescans over Stage-1 streams) | 0* | 670.3 s |
| SUCCESS | Worklist fixpoint (same least fixpoint, predecessors only) + full re-run | **208/208** (204 prior + 4 new), 30 suites, under cap | 0 | 425.2 s |
| SUCCESS | Restore CRLF checkout form in place; `git status -- src/qnlangc-stage1` empty (disk shas back to CRLF pin forms); `git diff --check`; dcc/qnlang bijections (dollar/backtick balance clean); boot 38 lines | EXIT=0; only scoped files | 0 | — |

*Run 1 exit code was 0 for tests; recorded FAILURE for the runbook cap breach. No `UNDECIDABLE` events. All processes awaited; exit codes captured unmasked.

## Frozen artifacts

Stage-1 pins intact (full suite green on LF-normalized seeds; CRLF restored, stage1 git-diff empty; measured Stage-1 peaks 17/19/5 stay under every profile ceiling, so no emitted program changed status). `src/qnir` 106/106 and Python 84/84 untouched (release binary used read-only as the parity oracle). QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried (out of T192 scope)

- Gates-only `--check` remains argc-only (exact check lives on the emission path; recorded at dcc draft.7 / qnlang draft.15).
- `key_bnd` O(len) boundary-check cost (QnIR-side, unchanged).
- Stage-1 wider literals/operands, key-9 seed emission, Stage-2 self-hosting (open, unchanged).
