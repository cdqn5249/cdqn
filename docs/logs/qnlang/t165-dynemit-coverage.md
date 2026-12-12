---
layout: page
title: QnLang T165 stage2_dynemit coverage expansion (neg42, add00, add04, e2e pipeline->dynemit)
description: 173/173 tests pass; targeted stage2_dynemit 51.05s and full suite 256.81s post-T166 (was 1639.99s over cap on pre-T166 QnIR, EXIT=0 — root-caused to per-step store re-encoding, fixed losslessly in T166)
nav_exclude: true
---

# T165 — `stage2_dynemit` Coverage Expansion

- Date: 2026-12-12.
- Baseline: `d2ba4d407039f2e05d4b8f23aff2b18e584d6a30` (T164 sealed) for implementation; sealed on top of `497b6e577f60bb0fb14a3ce0b59b89bae9468626` (T166 QnIR store-encoding memoization) after pop + re-verification below. Original T165 attempt was left unsealed (full gate over cap on pre-T166 QnIR) and stashed intact through T166.
- Scope (F19 QnLang-only, tests & logs only): `src/qnlangc/tests/stage2_dynemit.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `dynemit.qnl`/seed/src changes.
- Pre-read (incl. §2 lineage lookup): `stage2_dynemit.rs` (T162), `stage2_pipeline_seed.rs` (T158), `t162`/`t164` receipts, T163 preflight (capability matrix + runtime estimates).

## Change

- 3 synthetic parity cases added to `stage2_dynemit.rs`: `-Q(42)` (291 B, INT_NEG imm, re-executes to -42), `Q(0)+Q(0)` (412 B, both-zero imm in ADD context, 0), `Q(0)+Q(4)` (420 B, asymmetric zero, 4) — all byte-exact vs `reference_cbor` with Rust==Python trace parity (features already probe-verified in T163 preflight; no `dynemit.qnl` change needed).
- 1 end-to-end wiring case `dynemit_pipeline_e2e_lit_zero_byte_exact`: `lex_all -> parse_all -> build_words -> frame_envelope` on `0->x; a->b;;`, asserting lower DP `B_hat` == QnIR `B_hat` (40710 post-T164 per-site counting, ≤45000), Rust driver byte-exact 283 B, emitted envelope re-executed in both artifacts (36 U, n=4, scalar 0). Full Python driver parity is deliberately split (documented in test comment): lex/parse parity is covered by `stage2_pipeline_seed`, dynemit parity by the 5 synthetic cases — an e2e Python driver eval (~275 s estimated from the T163 probe's 83.8 s Rust / n=9540) would breach the caps below.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS (pre-T166) | targeted `--test stage2_dynemit` (600 s cap) | **7/7** (library + 5 synthetic + e2e) | 0 | 144.64 s |
| UNDECIDABLE (TIMEOUT) (pre-T166) | full `CARGO_INCREMENTAL=0 cargo test --offline -q` (1500 s cap), once | **173/173 EXIT=0** but elapsed **1639.99 s > 1500 s cap** (per-binary: stage1_emit 755.70 s, stage2_pipeline_seed 477.31 s, stage2_dynemit 225.02 s in-suite vs 144.64 s standalone — sequential-load/thermal variance); not sealed per task gate, root-caused (T163 profiling) to per-step full-store re-encoding in both QnIR artifacts | 0 | 1639.99 s |
| SUCCESS (post-T166) | targeted `--test stage2_dynemit` (600 s cap) after stash pop on `497b6e5` | **7/7** | 0 | 51.05 s |
| SUCCESS (post-T166) | full `CARGO_INCREMENTAL=0 cargo test --offline -q` (1500 s cap), once | **173/173** under cap (per-binary: stage1_emit 93.97 s, stage2_pipeline_seed 69.04 s, stage2_dynemit 51.27 s) | 0 | 256.81 s |
| SUCCESS | CRLF checkout restored (lexer/parser/emit diff-quiet); `git diff --check` EXIT=0; stash popped and dropped after clean resolution | EXIT=0 | 0 | not timed |

The pre-T166 exceedance was a QnIR interpreter cost problem, not a test problem: T166 memoizes immutable store encodings losslessly (P1 bit-identical, differential-verified), cutting Python driver evals ~15x and Rust ~2.5x. Re-verified post-T166, the same T165 tests pass with large margin inside every cap (full suite 1639.99 s -> **256.81 s**), so T165 seals as-is on top of `497b6e5` with only the boot conflict resolved (T166 + T165 facts merged) and this receipt's timing record updated. No assertion was weakened at any point.
