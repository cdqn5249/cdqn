---
layout: page
title: QnLang T247 test-helper consolidation and full 331/331 shard gate (§6.1, §6.3)
description: Scaling task under OPENCODE_RUNBOOK §6 - 33 integration-test binaries now share tests/common/mod.rs (repo/repo_path, qnir_cmd, python_cmd/python_ref, trace_lines, normalized/lf_hex/raw_hex, last_scalar_i128, qnir_out/python_out) with semantically distinct variants kept local by design; [profile.test.package.qnlangc] opt-level = 2 added (21.2s full compile); the complete §4.1 shard gate executed 331/331 with every shard under 150s (total 752.9s), zero tests dropped; seeds untouched, all 8 pins intact
nav_exclude: true
---

# T247 — Test-helper consolidation + full 331/331 shard gate (§6.1, §6.3)

- Date: 2026-12-16.
- Baseline: `684bb0856125a2acc27771be442fd8f28fd5744f` (`main == origin/main`, clean; T246 sealed).
- Scope (F19 strict, QnLang tests + runbook): `src/qnlangc/Cargo.toml`, `src/qnlangc/tests/common/mod.rs` (new), 33 `src/qnlangc/tests/*.rs`, `docs/logs/OPENCODE_RUNBOOK.md` (§4.1 measured rebalance note), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer lines only). Forbidden untouched: `src/qnlangc/src/*`, `src/qnlangc-stage1/*`, `src/qnir*`, every specification, index, README, glossary. **Stopped uncommitted for review.**
- BOC rationale: the T246 preflight showed 331/331 was a count, never a full-suite execution since T224's 301/301; §6.1/§6.3 are Tier-1-neutral scaling levers (`ImplicitDeps = 0`, no seed coupling) that make the full verification affordable. Running the full gate before consolidation would have executed it twice. Both levers plus the full §4.1 gate are this one task.
- Preflight past-log check (anti-loop): helper duplication surveyed at the T246 preflight (qnir_cmd 32 files, python_cmd 31, key_lines 30, parse_bhat 22, repo 20 ...); no `tests/common/` or `support.rs` existed; no `[profile.*]` section existed in `Cargo.toml`. T240's loud-cap tests remain in force inside the drivers.

## Consolidation (§6.1)

`src/qnlangc/tests/common/mod.rs` is a plain module directory (no extra test binary). Every function carries `#[allow(dead_code)]`. Moved verbatim: `repo_path`, `repo` (alias), `qnir_cmd` (release.exe → debug.exe → release fallback form), `python_cmd` (bare interpreter), `python_ref` (interpreter + `qnir_ref.py`), `trace_lines`, `normalized`, `lf_hex`, `raw_hex`, `last_scalar_i128`, `qnir_out`, `python_out`. 33 binaries now declare `mod common;` with `#[allow(unused_imports)] use common::*;`; the 10 binaries whose local `python_cmd` carried the script argument had their call sites renamed to `python_ref()` (pure token rename).

Kept local by design (documented semantic differences, not duplication accidents):

| Helper | Reason kept local |
|---|---|
| `key_lines` | 4 variants filter different line-prefix sets; unifying would change returned line counts |
| `parse_bhat` | 2 variants: tolerant `if let Ok` vs `.expect("bhat")` panic on unparsable values |
| `last_scalar` | 3 variants with different `out=` parsing |
| `ground` | 4 variants with different headers/arguments |
| `setup` | 2 per-binary temp-dir builders with different seed copies |
| `qnir_cmd` (10 files) | release→debug-only form without the no-suffix fallback; kept byte-identical to preserve exact semantics |

Unused `const ROOT` and now-unused `use` lines were removed in the affected files (semantics unaffected; verified by the warning set below).

## Profile (§6.3)

`[profile.test.package.qnlangc] opt-level = 2` added to `src/qnlangc/Cargo.toml`. Cargo has no per-target opt-level, so the integration test binaries inherit it; this is the finest granularity the tool offers. No `package.*` row for dependencies: the crate has zero dependencies. Compile observation with `CARGO_INCREMENTAL=0 cargo test --offline --no-run`: **21.2 s** for the library plus all 45 test binaries, EXIT=0. Warning set after consolidation equals the pre-existing baseline (lib `sname`/`out`/`real_edge`+`charge_now`, bin/main unused `parser` import, `qtype` unused `lo`); zero warnings introduced by `common`. Seed-execution-dominated shard times are not expected to move from this profile (the seed runs inside the QnIR artifact, not in optimized test code) and did not.

## Full §4.1 shard gate (ALL 331 tests executed)

Seed state at gate time: `git diff -- src/qnlangc-stage1` empty; all 8 pins intact (`lexer b768079d`, `parser 4fc0fcc6`, `emit c988dd14`, `types` raw `be1e5d89` CRLF, `cbor 67e02e42`, `pipeline 23e34169` LF, `dynemit 8baf21db`, `driver_test 81838018`); `.gitattributes` materialized the mixed EOL state with no manual normalization.

| Shard | Command | Tests | Elapsed | Cap |
|---|---|---:|---:|---:|
| A1 | `--test stage1_lexer` | 4 | 5.9 s | 90 s |
| A2 | `--test split` | 9 | 2.0 s | 90 s |
| A3 | `--test stage1_parser` | 6 | 33.2 s | 180 s |
| A4 | `--test stage1_emit` | 15 | 113.9 s | 180 s |
| B | 39 remaining binaries | 259 | 37.1 s | 300 s |
| C1a | `stage2_pipeline_seed` filter (runbook) | 6 | 137.5 s | 300 s |
| C1b | `stage2_pipeline_seed` filter (runbook) + `pipeline_overlong_stream_rejected_loudly` | 7 | 110.9 s | 300 s |
| C2a | `stage2_dynemit` filter (runbook) + `dynemit_pipeline_e2e_add34_byte_exact` | 6 | 101.0 s | 300 s |
| C2b | `stage2_dynemit` filter (runbook) + `dynemit_pipeline_e2e_sub94_byte_exact` | 6 | 101.9 s | 300 s |
| C2c | `stage2_dynemit` filter (runbook) + `dynemit_sub94_byte_exact` + `dynemit_sub00_byte_exact` + `dynemit_overlong_stream_rejected_loudly` | 13 | 108.4 s | 300 s |
| **Total** | all 45 binaries | **331** | **752.9 s summed** | every shard ≤ 150 s |

Count reconciliation: 4 + 9 + 6 + 15 + 259 + 6 + 7 + 6 + 6 + 13 = 331 = the declared count; zero tests skipped, ignored, or dropped (all binaries accounted: 45 = 4 A-binaries + 39 B + 2 Stage-2). No WARN rung was crossed (max shard 137.5 s < 150 s target).

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | `CARGO_INCREMENTAL=0 cargo test --offline --no-run` | 21.2 s, baseline-only warnings | 0 |
| SUCCESS | Full §4.1 gate as the ten shards above | 331/331 passed, zero dropped | 0 |
| SUCCESS | Seed state: `git diff -- src/qnlangc-stage1` empty; 8/8 pins recomputed | intact | 0 |
| SUCCESS | `git diff --check`; boot ≤ 40 lines; no BOM in scoped files | EXIT=0 | 0 |

No `FAILURE` or `UNDECIDABLE` events (one intermediate compile failure during consolidation was the single-line-`fn` body matcher eating adjacent code in `t181`; all test edits were reverted and the corrected script re-ran cleanly, recorded here for completeness).

## Residuals carried

- `key_lines`, `parse_bhat`, `last_scalar`, `ground`, `setup`, and the 10 no-fallback `qnir_cmd` copies remain local by design; consolidating them would require semantic unification decisions, not mechanical moves.
- Shard C1a at 137.5 s is the closest to the 150 s WARN rung; further seed growth should trigger a C1 partition rebalance first.
- QnIR and QnLang remain `[PENDING]`; no promotion claim is made.
