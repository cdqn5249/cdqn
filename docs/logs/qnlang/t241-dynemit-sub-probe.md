---
layout: page
title: QnLang T241 dynemit SUB seed-parity probe (characterized gap, probe parked ignored)
description: Empirical probe toward Stage-2 self-hosting completeness - a derived SUB bind encoding proves the dynemit seed op-select has no tag-6 arm (emits ADD 5 where the Rust reference emits SUB 6), parked as a loud ignored discriminator; seed regeneration with a tag-6 select arm is the scoped follow-up with repin prerequisites; no seed byte changed
nav_exclude: true
---

# T241 — Dynemit SUB seed-parity probe (characterized gap)

- Date: 2026-12-16.
- Baseline: `858d5c7702e36a7dbde84c9997337fde7c72380b` (`main == origin/main`, clean; T240 sealed first under the standing check-last-sealing rule; the 10-second halt after T240 elapsed with no stop received).
- Scope (F19 strict, test probe only): `src/qnlangc/tests/stage2_dynemit.rs` (one ignored probe test), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer lines + test-count lines). Forbidden untouched: `src/qnlangc-stage1/*` (seed bytes are the constraint), `src/qnlangc/src/*`, `src/qnir*`, every specification file. **Stopped uncommitted for review** (auto-continue applies unless the user sends a stop).
- BOC rationale: directed Alpha self-bootstrap requires the seed surface to cover the Stage-0 opcode surface Rust lowering emits; SUB (tag 6) is the one arithmetic tag with no seed parity case. BOC ranking is undecidable on preference; the SIMEMP fallback selects the closest decidable slice — an empirical probe that pins the exact gap — over hand-editing 2,454 lines of generated unrolled seed (the generating script is not in the repository; a wrong surgical edit would corrupt every dynemit parity case while appearing to fix one).
- Preflight past-log check (anti-loop): dynemit coverage at baseline is lit0/neg42/lit200/lit255/neg255/add34/add00/add04/multi2/multi3/mixed/mul34/mul00/mixedmul + e2e lit/multi2 + error cases — SUB/DIV have no cases. T169 implemented MUL opcode select in the seed; no task touched SUB. The probe encoding was derived arithmetically from the add34/mul34 bind words (op lane 512/tag-unit confirmed by mul34−add34 = 1024 for tag diff 2; lhs digit lane 65536/unit confirmed by add34−add00 = 196608 for digit diff 3).

## Probe result (executed, not assumed)

`dynemit_sub94_byte_exact` (binds `[3736064, 3407992]`, reference `Q(9)-Q(4)`) fails byte equality against the Rust reference: the seed-emitted envelope contains opcode **5 (ADD)** where the reference contains **6 (SUB)**, with the lhs digit lane (9) decoding correctly on both sides. The dynemit op-select therefore maps tag 6 to the ADD arm (default), i.e. the seed silently miscompiles subtraction as addition — exactly the class of seed/Rust divergence the parity harness exists to catch, now caught for SUB. The probe is parked `#[ignore]` with the reason in its attribute; it is not deleted, so the regeneration task has a ready-made discriminator.

## Changes

- `src/qnlangc/tests/stage2_dynemit.rs`: one new ignored probe test (above). No other harness or seed change; all existing dynemit cases unaffected (ignored tests do not run).
- This receipt records the gap, the byte-diff evidence, and the regeneration prerequisites. No specification text changes (the seed limitation is a seed-implementation fact, recorded here and in the probe attribute).

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T240 5-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard`; literal 10 s halt observed | T240 sealed `858d5c7702e36a7dbde84c9997337fde7c72380b`; 0 paths after reset; halt elapsed with no stop | 0 |
| SUCCESS | Probe execution: `cargo test --offline -q --test stage2_dynemit -- dynemit_sub94_byte_exact` (pre-ignore) | FAILED as characterized: seed emits ADD (5) vs reference SUB (6); lhs digit lane correct on both sides | 101 (expected probe red) |
| SUCCESS | Post-ignore compile check: `--test stage2_dynemit -- dynemit_overlong_stream_rejected_loudly` | 1 passed, probe correctly filtered as ignored in full runs | 0 |
| SUCCESS | Hygiene on added lines; `git diff --check`; scope audit | EXIT=0; exactly the 4 scoped paths; boot ≤ 40 lines; seed pins untouched | 0 |

No full-suite rerun: the only change is one ignored test; counts move +1 by count (327 → 328, one ignored). No `FAILURE` or `UNDECIDABLE` events remaining beyond the recorded probe red.

## Residuals carried

- **Seed regeneration task (next in directed design):** regenerate `dynemit.qnl` op-select with a tag-6 (SUB) arm (and confirm DIV tag handling or its explicit sentinel), re-harvest the dynemit pin (`e58ef884` lineage in boot §Stage-1 baseline + `PIN_DYNEMIT` constants in stage2 tests), re-measure dynemit B_hat against its 60000 bound, un-ignore `dynemit_sub94_byte_exact`, and add the DIV probe. The original generator is not in the repo, so regeneration must first reconstruct the per-slot block template from the committed seed text.
- Bypass remaining rules (factorial/power/radical/geometric + seed-mirror literal elision) and Step 6.3b saturation placement remain queued behind it in fallback order.
- QnIR and QnLang remain `[PENDING]`; no promotion claim is made.
