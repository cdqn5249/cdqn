---
layout: page
title: QnLang T164 lower.rs B_hat per-site OP_CALL counting (folded interiors match QnIR)
description: Callee direct[] now records emitted OP_CALL sites (mirroring QnIR callee_calls) instead of one count per AST node; pipeline DP 16030->35956 and e2e 20784->40710 now equal QnIR; emitted bytes untouched
nav_exclude: true
---

# T164 — Per-Site `OP_CALL` Counting in `lower.rs` `B_hat`

- Date: 2026-12-12.
- Baseline: `e77a22d795a1e8e65daa337e4f56f048b24afcd0` (`main == origin/main`, clean; T163 sealed).
- Scope (F19 QnLang-only): `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/calls.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden-and-untouched: `src/qnlangc-stage1/*` (CRLF restored), `src/qnir*`, all specs.
- Pre-read (incl. §2 lineage lookup): `t158` (pipeline seed), T163 audit (exact mechanism + quantitative decomposition), `calls.rs` harness.

## Defect (T163 audit, exact)

`lower.rs` computed callee `direct[]` (for `folded_interior`) by walking the callee **AST** via `collect_calls`, pushing each syntactic call once. QnIR (`interp.rs:1319-1358`, mirrored in `qnir_ref.py`) folds per **emitted** `OP_CALL` site in decoded blocks. Under trip-1 unrolling, a call inside a `Q(fold)` body emits one site per iteration, so DP undercounted: `pipeline` lit0 DP 16030 vs QnIR 35956; `pipeline+dynemit` e2e DP 20784 vs QnIR 40710 — both gaps exactly **19926** = 14×(678−20) [lex2 sites beyond the first] + 11×(994−20) [parse_step sites], verified by envelope decomposition (`lex_all` folded 13242 = own 3372 + 15×658; `parse_all` folded 13942 = own 2254 + 12×974).

## Fix (`lower.rs`, accounting only — emitted bytes untouched)

- New `Emitter.cur_direct: Vec<u64>`; the `OP_CALL` emission arm (formerly `if !in_callee { call_targets.push }`) now also records `cur_direct.push(cid)` when `in_callee` (per emitted site, exactly QnIR's `callee_calls` source).
- Callee emission loop takes `direct.push(take(cur_direct))` after computing the interior, replacing the AST `collect_calls` walk for `direct[]`. `collect_calls` is retained for `topo_order_callables` cycle detection (still used); the two now-dead `call_names` bindings were removed.
- Entry-level `call_targets` counting was already per-emission and is unchanged.

## Regression tests (`calls.rs`, +2)

- `fold_internal_calls_count_per_site_in_b_hat`: `wrap4` callee folds over 4 elements calling `bump` (8-add helper) per iteration; asserts exact `lower b_hat == QnIR B_hat` and result 154 under **both** `qir-enc-5` and `qir-enc-4`, with Rust==Python key parity.
- `tight_budget_rejects_fold_internal_calls_at_true_b_hat`: derives the true B_hat in-process, declares `![budget(true−120 U)]` on `wrap4` (between the old AST-once count and the true multi-site count), asserts `E_SMAX_OR_BUDGET` rejection with no envelope — in-process and via the CLI (no file written).

## Pin impact

None on emitted bytes (accounting only): all envelope sha/P1 pins unchanged. DP values rise to true values only where callees call callees inside unrolled folds: `stage2_pipeline_seed` DP 16030→35956 (assert ≤40000 still passes, now exact); `stage1_parser` DP==20272 assert unaffected (entry-level sites were already per-emission; its callees are leaves); dynemit synthetic DP asserts unaffected (leaf callees, no nested sites). Declared-budget programs (§6.4 route/step) use single straight-line sites — unchanged, verified by the full suite.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | targeted `--test calls --test lower --test worked` | calls **7/7** (incl. 2 new), lower 3/3, worked 16/16 | 0 | 6.35 s |
| SUCCESS | targeted `--test calls` (after dead-binding cleanup) | 7/7, `call_names` warning gone | 0 | 4.11 s |
| SUCCESS | targeted `--test stage2_pipeline_seed` (600 s cap) | **5/5**; DP now true 35956 ≤40000 | 0 | 456.65 s |
| SUCCESS | full `CARGO_INCREMENTAL=0 cargo test --offline -q` (1500 s cap) | **169/169** under cap | 0 | 1307.35 s |
| SUCCESS | CRLF checkout restored (lexer/parser/emit diff-quiet); `git diff --check` EXIT=0; scope = exactly the 5 T164 paths | EXIT=0 | 0 | not timed |

## Frozen artifacts

All Stage-1 seed pins untouched (`lexer 9dc8d381…`, `parser d32da327…`, `emit af1df81a…`, `pipeline f334a21c…`, `dynemit 5da8bb5d…`, `types be1e5d89…`, `cbor 67e02e42…`); every emitted envelope byte-identical. `src/qnlangc` **169/169**. QnIR `[PENDING]`, QnLang `[PENDING]`. Sealed by the T164 commit recorded in `git log` (no self-hash amend).
