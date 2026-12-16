---
layout: page
title: QnLang T250 C1 rebalance (C1a/C1b/C1c) and portal sync v1.14.10
description: Sequential-only C1 rebalance into C1a/C1b/C1c (14/14 stage2_pipeline_seed tests, 0 dropped) with measured timings, plus portal/index/README/navigation sync to sealed T249 (ca3aef7, 334/334)
nav_exclude: true
---

# T250 — C1 rebalance and portal sync (v1.14.10)

- Date: 2026-12-16.
- Baseline: `ca3aef795cac885acec3d80a7309d8c07a0e3e17` (`main == origin/main`, clean; T249 sealed).
- Scope (F19 strict): `docs/logs/OPENCODE_RUNBOOK.md` (§4.1 C1 split + sequential/CONTENTION rule), `docs/index.md` (v1.14.10 + revision record + §2 evidence), `README.md` (334/334 at ca3aef7 / T249, draft.43, T248/T249 SUB fixes), `docs/_data/navigation.yml` (header comments only), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/*`, `docs/simemp.md`, `docs/boc.md`, `docs/qnlang.md`, `docs/qnir*`, `docs/dcc_profile.md`, `docs/qphy.md`, `docs/qm.md`, `docs/qs.md`, `docs/qlog.md`, `docs/_data/glossary*`. **Stopped uncommitted for review.**

## BOC rationale

T249 gate exposed C1 WARN/contingency: C1a 157.4s and C1b 151.7s (valid alone, >150s WARN) and a contended parallel run that pushed C1a to 304.8s (`UNDECIDABLE (CONTENTION)`, >300s hard cap). SIMEMP/BOC selects the smallest safe Tier-1 control: rebalance C1 into 3 sequential shards and codify a sequential-only rule (no seed/spec/src change). Portal count drift (README/index still 331/331 at 48f0058) bundled in the same docs-only wave.

## C1 rebalance (measured, sequential)

- Pre-build: `CARGO_INCREMENTAL=0 cargo test --offline -q --test stage2_pipeline_seed --no-run` (cached, 0.2s).
- Shards run sequentially (never parallel); no cold-link mixed into shard wall.

| Shard | Tests | Result | Wall (s) | Exit |
|---|---:|---:|---:|---:|
| C1a | 5 | 5 passed, 0 failed, 0 ignored, 9 filtered out | 120.0 | 0 |
| C1b | 5 | 5 passed, 0 failed, 0 ignored, 9 filtered out | 102.4 | 0 |
| C1c | 4 | 4 passed, 0 failed, 0 ignored, 10 filtered out | 82.0 | 0 |
| **Total** | **14** | **14/14 passed, 0 dropped** | **304.4 (sum)** | **0** |

Partition (exact):
- C1a (5): `pipeline_incomplete_bind_streams_fail_closed`, `pipeline_lit200_byte_exact`, `pipeline_bind_then_op_nodes_fail_closed`, `pipeline_is_pure_library_and_existing_pins_untouched`, `pipeline_overlong_stream_rejected_loudly`
- C1b (5): `pipeline_lit_zero_byte_exact`, `pipeline_short_valid_parse_parity`, `pipeline_neg42_byte_exact`, `pipeline_add34_byte_exact`, `pipeline_overflow_256_fails_closed_empty`
- C1c (4): `pipeline_add00_byte_exact`, `pipeline_short_invalid_stream_sentinel_empty_parity`, `pipeline_invalid_syntax_sentinel_empty_parity`, `pipeline_sub_emit_program_fails_closed`

All shards strictly < 150s target. No shard exceeded 300s.

## Runbook/doc changes

- `OPENCODE_RUNBOOK.md` §4.1: replaced C1a/C1b (6+8) with C1a/C1b/C1c (5+5+4, 14/14); added sequential-only rule and `UNDECIDABLE (CONTENTION)` rerun-alone rule; recorded T250 measured rebalance.
- `docs/index.md`: front matter/Document Metadata bumped to v1.14.10 (2026-12-16); added additive Revision Record (v1.14.10) citing 334/334 full §4.1 at ca3aef7 / T249 and T246-T250 milestones; refreshed §2 Milestone 2 evidence line to 334/334 / ca3aef7 / T249 / draft.43 / T248-T249 SUB fixes. Prior records preserved verbatim.
- `README.md`: QnLang count synced to 334/334 at ca3aef7 / T249, T248/T249 SUB fixes noted, draft.43/dynemit digest noted; DIV/16->32/key-9/Stage-2 self-hosting remain open; [PENDING] intact.
- `docs/_data/navigation.yml`: header comment refreshed to T250 / v1.14.10 (entries unchanged).

## Hygiene

- `git diff --name-only` shows only the 7 allowed files (6 modified + 1 new receipt) plus this index/boot touch.
- `git diff --check` EXIT=0.
- `docs/index.md` bijection preserved: `terms_used` 53 / distinct `term.html` ids 53 (73 raw tags), `$` count 50 unchanged, zero new glossary slugs.
- `README.md` no BOM, `$`=0. `docs/_data/navigation.yml` 39 slugs unchanged/valid. `CONTEXT_BOOT.md` <= 40 lines, UTF-8, no BOM.
- `src/*` git diff empty; no forbidden docs touched. QnIR and QnLang remain [PENDING].
