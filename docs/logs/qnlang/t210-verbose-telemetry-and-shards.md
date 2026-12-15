---
layout: page
title: QnLang T210 verbose deterministic telemetry, observation walls, and C1/C2 sub-shards
description: Adds --verbose strict telemetry to qnlangc - exact-integer deterministic metrics already computed by gates and lowering (b_hat, u_op_crit = b_hat - 20, budget pairs, per-callee F_max, Gate-14 S_max/C_max counts) plus observation-only host phase walls in integer ms, with default output byte-identical - and persists the runbook Duration Alarm Ladder with measured C1/C2 sub-shards all at or under 150s; qnlang draft.28; src/qnlangc 276/276 as shards
nav_exclude: true
---

# T210 — `--verbose` telemetry, observation walls, and balanced C1/C2 sub-shards

- Date: 2026-12-15.
- Baseline: `b76de49d865a0ea462025a4ad604a14eb90be4f5` (`main == origin/main`, clean; T209 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc/src/main.rs` (`--verbose` in all modes, `Instant` phase walls at main.rs boundaries only, `TELEMETRY`/`TELEMETRY_WALL` lines and additive JSON objects under `--verbose` only), `src/qnlangc/src/gates.rs` (`GateMetrics` + `check_with_target_and_metrics`; existing `check`/`check_with_target` signatures and diagnostics untouched), `src/qnlangc/src/lower.rs` (additive `LowerResult.u_op_crit` / `f_max_metrics`; zero byte/`B_hat` changes), `src/qnlangc/tests/t210_telemetry.rs` (new Shard-B suite, 6 tests), `docs/qnlang.md` (draft.28), `docs/logs/OPENCODE_RUNBOOK.md` (§4.1 sub-shards + Duration Alarm Ladder, §6 cross-reference), `docs/logs/boc-u-guided-discovery-roadmap.md` (§3.1 `u_op_crit` note, §4 persistence clause), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc/src/{parser,ast,dcc,modules,exposer}.rs`, `src/qnlangc-stage1/*` (disk-only LF normalization of lexer/parser/emit during measurement and gate, `types.qnl` kept CRLF, restored afterwards), `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary. Zero new glossary slugs or `term.html` includes (qnlang 54/50 preserved); no floats anywhere in telemetry. **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): T210 read-only `D(T210)` preflight (CLI surface and compat scan, metrics inventory, stage2 cost structure, runbook/roadmap anchors); T209 receipt timing flag queueing the sub-shard work.

## Telemetry data model

Deterministic fields (exact integers, computed from AST + resolved DCC profile alone): `profile`, `s_count`/`s_cap` (Gate-14 structural count: SCC-additive sum, uniform product, or Cartesian product exactly as gated; `u128::MAX` sentinel on overflow), `c_depth`/`c_cap`, `argc_max`/`f_max_cap`, `b_hat`, `u_op_crit` (= `b_hat − 20` gateway; the longest-causal-path compute term — the SIMEMP `U_crit` tier-hits term is 0 in this flat charge model because `DccProfile` declares no tier tables), per-declaration `budgets` entries with exact `(b_hat, declared)` pairs, and per-callee `f_max_metrics` `(callee_id, peak, arity, metric, cap)`. On the gate-dirty `--check` short-circuit the lowering fields are `null` and gate metrics are retained.

Observation fields (integer ms, `std::time::Instant` at `main.rs` phase boundaries only: load, gates, analyze, expose, commit): a separate `"observation"` JSON object and `TELEMETRY_WALL` lines, printed only under `--verbose`. Walls never enter the Exposer readback body, CBOR, budgets, gates, or any admission decision (SIMEMP never-feeds-back; `H(S_t | D(S_t)) = 0` preserved). Default output without `--verbose` is byte-identical in all three modes (asserted by the new suite).

## Measured per-function timings (single-function runs, this host class)

Stage-2 `pipeline_seed` (10 tests): pins 3.32; lit_zero 46.67; neg42 46.23; add34 47.21; add00 47.01; invalid_syntax sentinel 5.94; short_invalid sentinel 46.19; short_valid parity 28.31; incomplete_bind streams 91.80; bind_then_op nodes 5.87. Sequential sum 368.56 s.

Stage-2 `dynemit` (17 tests): pins 1.13; lit_zero 26.13; add34 25.92; neg42 26.07; add00 27.27; add04 26.62; multi2 26.66; multi3 27.92; mixed 27.64; mul34 26.51; mul00 26.63; mixed_mul 27.40; pipeline_e2e lit_zero 65.86; pipeline_e2e multi2 66.75; sentinel bind 5.62; four_binds 5.74; incomplete_bind 16.81. Sequential sum 466.68 s.

Partitions recorded in runbook §4.1 (all 27 tests retained): C1a = incomplete_bind + lit_zero + short_valid + pins + bind_then_op (176.0 s sequential); C1b = neg42 + add34 + add00 + short_invalid + invalid_syntax (192.5 s); C2a = e2e lit_zero + lit_zero + add34 + neg42 + pins (145.1 s); C2b = e2e multi2 + add00 + add04 + multi2 + sentinel (153.0 s); C2c = multi3 + mixed + mul34 + mul00 + mixed_mul + four_binds + incomplete_bind (158.5 s). Measured sub-shard walls below are all ≤150 s. Duration Alarm Ladder persisted in runbook §4.1 step 5: ≤150 s target, >150 s WARN in receipt, crossing the 240 s whole-binary rows flags a recalibration candidate at seal (never silently raised), >300 s is `UNDECIDABLE (TIMEOUT)` split further by function filter.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `b76de49` clean; pre-reads complete | complete | 0 | — |
| SUCCESS | Targeted: `--test t210_telemetry --test dcc_profile --test t203_check_parity --test expose` | `34` passed (6+20+5+3) | 0 | <10 s |
| SUCCESS | Per-function timing measurement (27 Stage-2 functions, individual runs) | all EXIT=0; table above | 0 | per row |
| SUCCESS | Shard A1: `--test stage1_lexer` (seeds LF-normalized on disk) | `4` passed | 0 | 7.10 s |
| SUCCESS | Shard A2: `--test split` | `9` passed | 0 | 2.95 s |
| SUCCESS | Shard A3: `--test stage1_parser` | `5` passed | 0 | 26.33 s |
| SUCCESS | Shard A4: `--test stage1_emit` | `15` passed | 0 | 104.93 s |
| SUCCESS | Shard B (29 binaries incl. new `t210_telemetry`) | `216` passed | 0 | 46.22 s |
| SUCCESS | Shard C1a (pipeline 5 fns by filter) | `5` passed | 0 | 113.33 s |
| SUCCESS | Shard C1b (pipeline 5 fns by filter) | `5` passed | 0 | 85.54 s |
| SUCCESS | Shard C2a (dynemit 5 fns by filter) | `5` passed | 0 | 83.05 s |
| SUCCESS | Shard C2b (dynemit 5 fns by filter) | `5` passed | 0 | 85.60 s |
| SUCCESS | Shard C2c (dynemit 7 fns by filter) | `7` passed | 0 | 58.49 s |
| SUCCESS | Restore CRLF checkout form; seed git diff empty; all 8 seed pins intact (types raw `be1e5d89`, cbor `67e02e42`, lexer `b768079d`, parser `39bb0068`, emit `af1df81a`, pipeline `ef55bf30`, dynemit `2039bca0`, driver_test `81838018`) | verified | 0 | <5 s |
| SUCCESS | Hygiene: `git diff --check`; qnlang bijection 54/50; backticks even; dollar 0 in docs; no BOM; boot ≤ 40 lines | EXIT=0 | 0 | — |

No `FAILURE` events. Full gate: `276` tests as shards (A `33` + B `216` + C1a/C1b `10` + C2a/C2b/C2c `17`), `613.54s` summed wall across gate shards (measurement runs excluded), not a single command; every shard ≤ `300s` hard ceiling and every Stage-2 sub-shard ≤ `150s`.

## Frozen artifacts

No seed byte, pin, opcode, charge, envelope, or default-output changes (byte-identical default CLI output asserted by the new suite; Exposer readback digest/body identical under `--verbose`). QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried

- **Per-function timings are host-class `MEASURED` only** (this host, this `HEAD`); partitions must be rebalanced from fresh measurements when the host class changes — the runbook rule records this, the numbers do not transfer.
- **Subprocess batching pending:** Stage-2 cases still spawn per-case QnIR/Python subprocess pairs (runbook §6.2 lever); sub-sharding is the interim sanctioned split, a persistent parity runner is the follow-up.
- **Full SIMEMP `U_crit` tier term:** `hits_tier · τ_U[tier]` remains 0 because `DccProfile` declares no tier tables; adding them is a profile-schema decision outside this task.
- G4 `PROMOTE` textual witness, G5 dead proof exemption, §3.1 `===` string-awareness, and the `Qchem` catalysis/metric_dot gaps (carried from T208/T209).
