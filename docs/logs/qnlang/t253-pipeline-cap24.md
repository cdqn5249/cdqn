---
layout: page
title: QnLang T253 pipeline cap(24) stream widening (Phase 2a.1)
description: Widened pipeline.qnl lex/parse stream+toks from cap(16) to cap(24) with node-overflow guard, raised Stage-2 harness stream budget to 22 bytes / 24 codes, added valid 15-byte stream parity case, re-pinned pipeline digest, recalibrated B_hat bounds, and ran full section 4.1 gate sequentially (335/335, 0 dropped)
nav_exclude: true
---

# T253 — pipeline `cap(24)` stream widening (Phase 2a.1)

- Date: 2026-12-17.
- Baseline: `5ed509811b73954d728e4f6f90d5b88b8e398b87` (`main == origin/main`, clean before T253; T252 sealed).
- Scope (F19 strict): `src/qnlangc/Cargo.toml` (`[profile.test] debug = 0`), `src/qnlangc-stage1/pipeline.qnl`, `src/qnlangc/tests/stage2_pipeline_seed.rs`, `src/qnlangc/tests/stage2_dynemit.rs`, `docs/logs/OPENCODE_RUNBOOK.md`, `docs/qnlang.md`, `docs/logs/qnlang/t253-pipeline-cap24.md`, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc-stage1/{types,lexer,parser,emit,cbor,driver_test,dynemit}.qnl`, `src/qnlangc/src/*`, `src/qnir*`, `docs/qnir*`, `docs/index.md`, `README.md`, glossary.
- Status: **stopped uncommitted for review** (no T253 commit).

## BOC / task

Phase 2a.1 selected (T251 plan): widen pipeline stream/token surface from `cap(16)` to `cap(24)` while keeping node/output caps unchanged, add one valid >14-byte stream case, recalibrate measured B_hat caps, and run full §4.1 gate sequentially.

## Pre-step (disk cleanup, recorded)

- Before: `src/qnlangc/target` = 2,473,001,478 bytes (~2358.4 MiB), `src/qnir/target` = 770,839,540 bytes (~735.1 MiB).
- `cargo clean` in `src/qnlangc`: removed 4882 files, 2.3GiB, EXIT=0.
- `cargo clean` in `src/qnir`: removed 3843 files, 735.1MiB, EXIT=0.
- Rebuilt release QnIR: `cargo build --release --offline --manifest-path src/qnir/Cargo.toml` EXIT=0 (9.50s cargo / 9.556s wall). `src/qnir/target/release/qnir.exe` present (1,126,400 bytes).

## Changes

- `src/qnlangc/Cargo.toml`: added `[profile.test] debug = 0` (keeps T247 `opt-level = 2`).
- `pipeline.qnl` (LF digest `15df1108a153023e3b6f7d3c6efdca258c39bad02a0f8cecd859bcd49bb6e3b3`, 804 lines): `lex_all` srcb/toks `cap(24)`, fold `[Q(1)..<Q(24)]`; `parse_all` input/toks `cap(24)`, 23-block pad chain to length 23, terminator append at `tlen`, fold `[Q(1)..<Q(24)]`; node array remains `cap(16)`; node-overflow guard `hasroom=(plen<16)`, `padd=hasroom*pnz`, `pskip=1-padd`, `pidx=plen*padd+(plen-1)*pskip`, `pval=pout*padd+plast*pskip` prevents OOB on invalid-stream sentinel repeats. `emit_program` and `cap(56)` output unchanged. `lex_all` original pad chain target/condition preserved (`Q(12)-ln*`, 10 blocks).
- `stage2_pipeline_seed.rs`: driver/harness arrays widened to cap(24) stream+toks, nodes remain cap(16); harness stream budget asserted at 22 bytes / 24 codes; overlong test uses 23-byte payload; added `pipeline_long_add34_stream_byte_exact` (`3+4->x;200->y;;`, 15-byte stream, byte-exact reference + Rust==Python parity); B_hat bound recalibrated to 65000 (measured 64218).
- `stage2_dynemit.rs`: `PIN_PIPELINE_LF` updated to `15df1108...`; e2e driver arrays widened to cap(24) stream+toks, nodes remain cap(16); stream budget 22 bytes / 24 codes; overlong test uses 23-byte payload; e2e dp_cap recalibrated to 74000 (measured 73350/73550/73710).
- `docs/qnlang.md`: `0.1.0-draft.44` / `2026-12-17`, additive Revision Record (draft.44), §7.2 pipeline cap(24) widening note + new pipeline LF digest.
- `docs/logs/OPENCODE_RUNBOOK.md`: C1d partition added; T253 measured timing addendum.

## Measured B_hat / bounds

| Case | Measured B_hat | Bound |
|---|---:|---:|
| pipeline lit0/driver (cap24) | 64218 | 65000 |
| pipeline longadd (`3+4->x;200->y;;`) | 64210 | 65000 |
| dynemit e2e lit0 | 73350 | 74000 |
| dynemit e2e multi2 | 73550 | 74000 |
| dynemit e2e add34 | 73710 | 74000 |
| dynemit e2e sub94 | 73710 | 74000 |

## Verification (sequential, this host)

| Shard | Result | Wall (s) | Exit |
|---|---:|---:|---:|
| C1a (`stage2_pipeline_seed`, 5 tests) | 5 passed, 0 failed, 0 ignored | 195.8 | 0 |
| C1b (`stage2_pipeline_seed`, 5 tests) | 5 passed, 0 failed, 0 ignored | 183.8 | 0 |
| C1c (`stage2_pipeline_seed`, 4 tests) | 4 passed, 0 failed, 0 ignored | 150.9 | 0 |
| C1d (`pipeline_long_add34_stream_byte_exact`) | 1 passed, 0 failed, 0 ignored | 235.7 | 0 |
| C2a (`stage2_dynemit`, 7 tests) | 7 passed, 0 failed, 0 ignored | 81.0 | 0 |
| C2b (`stage2_dynemit`, 6 tests) | 6 passed, 0 failed, 0 ignored | 75.0 | 0 |
| C2c (`stage2_dynemit`, 14 tests) | 14 passed, 0 failed, 0 ignored | 88.1 | 0 |
| A1 (`stage1_lexer`+`split`) | 9+4 passed | 9.8 | 0 |
| A2 (`stage1_parser`) | 6 passed | 37.8 | 0 |
| A3 (`stage1_emit`) | 15 passed | 80.6 | 0 |
| B (remaining 39 bins) | 259 passed | 63.5 | 0 |

- Full §4.1 total: **335 passed, 0 failed, 0 ignored, 0 dropped** (sum of shards; sequential, never parallel).
- All shards < 300s hard cap. C1a/C1b/C1d exceeded 150s target (WARN; rebalance candidate, not raised).

## Hygiene

- `git diff --check` EXIT=0 (only LF/CRLF warnings on touched text files).
- `docs/qnlang.md` terms_used 50 / distinct include ids 50 / 54 tag occurrences; bijection preserved; dollar count 0; backticks even.
- `docs/logs/CONTEXT_BOOT.md` 38 lines, UTF-8, no BOM.
- No forbidden paths modified. No new glossary slugs or `{% include term.html %}` tags.
