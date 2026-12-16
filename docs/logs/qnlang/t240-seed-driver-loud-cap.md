---
layout: page
title: QnLang T240 Stage-2 seed driver loud stream cap (self-hosting scoping slice)
description: Test-harness strictness slice toward directed Alpha self-bootstrap - both Stage-2 seed drivers now assert their 14-byte stream budget loudly instead of silently truncating codes, with should_panic discriminator tests; measured seed ceilings (16-code driver, cap56/cap64 words, 54 chunks, pipeline B_hat 38572/40000, dynemit 3-stmt bound) recorded as the quantified self-hosting gap with seed-cap-raise prerequisites; no seed byte or pin changes
nav_exclude: true
---

# T240 — Stage-2 seed driver loud stream cap (self-hosting scoping slice)

- Date: 2026-12-16.
- Baseline: `6ecb6564af57fa08cc904d880d547a84eb00db2e` (`main == origin/main`, clean; T239 sealed first under the standing check-last-sealing rule; the 10-second halt after T239 elapsed with no stop received).
- Scope (F19 strict, test harnesses only): `src/qnlangc/tests/stage2_pipeline_seed.rs`, `src/qnlangc/tests/stage2_dynemit.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer lines + test-count lines). Forbidden untouched: `src/qnlangc-stage1/*` (seed bytes and pins are the constraint this task protects), `src/qnlangc/src/*`, `src/qnir*`, every specification file. **Stopped uncommitted for review** (auto-continue applies unless the user sends a stop).
- BOC rationale: the user directed Alpha self-bootstrap (seed pipeline reproducing Stage-0 bytes is the Beta gate in the roadmap §4). BOC ranking is undecidable among self-hosting slices; the SIMEMP fallback selects the closest decidable one: make the current ceiling *loud and measured* before raising it. Both Stage-2 drivers silently truncated overlong source streams to 16 codes — a harness authoring error that would present as a mysterious seed/Rust byte mismatch, the opposite of the verbal-feedback direction (T236). No seed cap is raised here because raising one is a seed-edit wave (slot caps in `pipeline.qnl`/`dynemit.qnl`, all seed pins, B_hat re-measurement), sequenced after this characterization.
- Preflight past-log check (anti-loop): seed ceilings are of record in T158–T213 receipts and the runbook §4 rows (pipeline B_hat 38572 ≤ 40000, dynemit ≤3 statements, slot-63 sentinel); no prior task asserted the driver stream budget — both harnesses truncated silently (`codes.truncate(16)`), verified by direct read at this baseline. Existing streams all fit: pipeline cases ≤14 bytes, dynemit e2e streams 8 and 11 bytes.

## Measured ceilings (the quantified self-hosting gap)

| Surface | Ceiling at baseline | Consequence |
|---|---|---|
| Driver stream (both harnesses, `cap(16)` arrays) | 16 codes incl. both terminators → 14 source bytes | Silent truncation removed at T240; assert now names the cap |
| Pipeline emit output (driver `words`) | `cap(56)`, 54 recovered chunks | Emitted envelopes bounded to the small-case shapes (283–428 B reference cases) |
| Pipeline seed budget | B_hat 38572 of 40000 honest round bound | ~2.4k U of headroom for any cap raise |
| Dynemit builder | ≤3 statements, slot-63 sentinel fail-closed | Multi-statement self-hosting shapes beyond 3 binds have no seed path yet |
| Seed input programs actually parity-proven | 5 pipeline cases (lit0/neg42/add34/add00/lit200) + dynemit cases incl. 2–3-stmt e2e | Self-hosting fixed point (seed compiling its own 750-line source) is orders of magnitude beyond every ceiling above |

## Changes

- **`stage2_pipeline_seed.rs` `driver_src`:** `codes.truncate(16)` replaced by a loud assert (`stream.len() <= 14`, message names the cap and the seed-wave remedy); padding behavior unchanged for in-budget streams.
- **`stage2_dynemit.rs` `driver_src_e2e`:** identical assert/truncate removal.
- **Tests:** `pipeline_overlong_stream_rejected_loudly` and `dynemit_overlong_stream_rejected_loudly` (`#[should_panic(expected = "seed driver stream cap")]`); existing cases re-verified green under the assert (`pipeline_lit_zero_byte_exact`, `dynemit_pipeline_e2e_lit_zero_byte_exact`).

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T239 5-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard`; literal 10 s halt observed | T239 sealed `6ecb6564af57fa08cc904d880d547a84eb00db2e`; 0 paths after reset; halt elapsed with no stop | 0 |
| SUCCESS | Preflight: both harness drivers read end-to-end (truncate sites, caps, chunk extraction); all existing stream lengths measured | silent truncation confirmed at both sites; all live streams ≤14 bytes | 0 |
| SUCCESS | `cargo test --offline -q --test stage2_pipeline_seed -- pipeline_overlong_stream_rejected_loudly` | 1 passed (should_panic matched) | 0 |
| SUCCESS | `cargo test --offline -q --test stage2_dynemit -- dynemit_overlong_stream_rejected_loudly` | 1 passed | 0 |
| SUCCESS | Existing-case regression: `pipeline_lit_zero_byte_exact` (46.03 s), `dynemit_pipeline_e2e_lit_zero_byte_exact` (62.41 s) | both passed under the assert | 0 |
| SUCCESS | Hygiene on added lines; `git diff --check`; scope audit | EXIT=0; exactly the 5 scoped paths; boot ≤ 40 lines; seed pins untouched (`git status` shows no `src/qnlangc-stage1/*` path) | 0 |

No full-suite rerun: targeted binaries cover the touched harnesses; counts move +2 tests (325 → 327 by count). No seed byte, pin, or B_hat changed. No `FAILURE` or `UNDECIDABLE` events remaining.

## Residuals carried

- Seed-cap raise (the actual self-hosting-distance work) is scoped but not started: prerequisites are (1) driver array caps (`cap(16)` streams/toks/nodes, `cap(56)`/`cap(64)` words) raised in both harnesses, (2) seed slot caps in `pipeline.qnl`/`dynemit.qnl` raised with all five seed pins re-harvested and B_hat re-measured against the 40000/60000 bounds, (3) chunk-count extraction generalized beyond 54. Each is a seed wave with its own parity gate.
- Next under the auto-continue rule (after the 10-second halt, absent a stop): seed-cap raise scoping could begin with the driver side only (harness caps without seed changes are provably inert until the seed accepts more — measured, not assumed, at that task).
- QnIR and QnLang remain `[PENDING]`; Stage-2 self-hosting remains the Beta gate; no promotion claim is made.
