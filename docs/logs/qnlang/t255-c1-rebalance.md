---
layout: page
title: QnLang T255 C1 shard rebalance (C1a..C1g, cap24 post-T253)
description: Rebalanced Stage-2 C1 pipeline_seed shards so all multi-test sub-shards measure <=150s sequentially; isolated incomplete_bind as single-test WARN (174.4s <300s) and kept longadd as single-test (89.1s this run); 15/15 tests, 0 dropped
nav_exclude: true
---

# T255 — C1 shard rebalance (C1a..C1g)

- Date: 2026-12-17.
- Baseline: `5b0b43f3ea1aa7e555245d78de991b2379fdff28` (`main == origin/main`, clean; T254 sealed).
- Scope (F19 strict, runbook/docs only): `docs/logs/OPENCODE_RUNBOOK.md`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/*`, canonical/candidate specs, `README.md`, `docs/index.md`, glossary.
- Status: **stopped uncommitted for review** (no T255 commit).

## BOC / task

T253 cap(24) widening raised pipeline_seed per-case cost and left C1a/C1b/C1d as WARN >150s. T255 rebalances C1 by test-name filter (no test drops/renames, sequential only) so every multi-test sub-shard is <=150s.

## Measurement (sequential, CARGO_INCREMENTAL=0, pre-built)

Pre-build: `cargo test --offline -q --test stage2_pipeline_seed --no-run` EXIT=0 (0.10s wall).

| Shard | Tests | Result | Wall (s) | Exit | Note |
|---|---:|---:|---:|---:|---|
| C1a | 1 | 1 passed, 0 failed, 0 ignored, 14 filtered out | 174.4 | 0 | single-test WARN (>150s, <300s hard cap; not filter-splittable) |
| C1b | 4 | 4 passed, 0 failed, 0 ignored, 11 filtered out | 89.0 | 0 | <=150s |
| C1c | 2 | 2 passed, 0 failed, 0 ignored, 13 filtered out | 105.8 | 0 | <=150s |
| C1d | 3 | 3 passed, 0 failed, 0 ignored, 12 filtered out | 140.1 | 0 | <=150s |
| C1e | 2 | 2 passed, 0 failed, 0 ignored, 13 filtered out | 115.1 | 0 | <=150s |
| C1f | 2 | 2 passed, 0 failed, 0 ignored, 13 filtered out | 90.8 | 0 | <=150s |
| C1g | 1 | 1 passed, 0 failed, 0 ignored, 14 filtered out | 89.1 | 0 | single-test; <=150s this run (T253 measured 235.7s on same host class under load) |

- **Total:** 15 passed, 0 failed, 0 ignored, 0 dropped (sum 15).
- **All shards <300s hard cap.** Only C1a remains WARN >150s (single test, not filter-splittable). All multi-test shards <=150s.

## Partition

- C1a (1): `pipeline_incomplete_bind_streams_fail_closed`
- C1b (4): `pipeline_lit200_byte_exact pipeline_bind_then_op_nodes_fail_closed pipeline_is_pure_library_and_existing_pins_untouched pipeline_overlong_stream_rejected_loudly`
- C1c (2): `pipeline_lit_zero_byte_exact pipeline_short_valid_parse_parity`
- C1d (3): `pipeline_neg42_byte_exact pipeline_add34_byte_exact pipeline_overflow_256_fails_closed_empty`
- C1e (2): `pipeline_add00_byte_exact pipeline_short_invalid_stream_sentinel_empty_parity`
- C1f (2): `pipeline_invalid_syntax_sentinel_empty_parity pipeline_sub_emit_program_fails_closed`
- C1g (1): `pipeline_long_add34_stream_byte_exact`

## Notes

- `pipeline_incomplete_bind_streams_fail_closed` is a single test (4 cases x 2 artifacts) and measured 174.4s this run (>150s target, <300s hard cap); it cannot be split by test-name filter without changing the test. Recorded as WARN.
- `pipeline_long_add34_stream_byte_exact` measured 89.1s this run (<=150s) but measured 235.7s in T253; host-load variance is noted, not hidden.

## Hygiene

- `git diff --check` EXIT=0. Only 4 allowed paths changed. No `src/*` edits.
