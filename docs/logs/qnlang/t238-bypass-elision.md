---
layout: page
title: QnLang T238 bypass identity elision subset (qnlang draft.40)
description: Code+spec first slice of the Layer-3 OP_BYPASS suite in Rung-0 lowering - A+Q(0) and A*Q(1) with a direct literal and named simple-binding operand emit no binary op, with the scope restrictions (literal-literal seed parity, fold/loop/call block-arg remap) discovered by parity failures and recorded normatively; factorial/power/radical/geometric rules remain Layer-3 PENDING without surface ops; qnlang draft.40
nav_exclude: true
---

# T238 — Bypass identity elision subset (qnlang draft.40)

- Date: 2026-12-16.
- Baseline: `088e6ab82ce9e7a49c72dfb65ae7b929c1edc7dd` (`main == origin/main`, clean; T237 sealed first under the standing check-last-sealing rule; the 10-second halt after T237 elapsed with no stop received).
- Scope (F19 strict, QnLang only): `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/t238_bypass_elision.rs` (new), `docs/qnlang.md` (draft.40), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer lines + test-count lines). Forbidden untouched: `src/qnlangc-stage1/*` (seed parity is the constraint, not a bystander), `src/qnir*`, glossary, `docs/index.md`, `README.md`. **Stopped uncommitted for review** (auto-continue applies unless the user sends a stop).
- BOC rationale: the user directed that no remaining items be left behind. The `OP_BYPASS` sixteen-rule suite (`qexpr.md` §4.6.1) is the next queue item; BOC ranking is undecidable on preference, so the SIMEMP fallback selects the closest decidable slice: the two pure identity-elision rules (`A + Q(0)`, `A × Q(1)`) are implementable in existing Rung-0 binary emission with exact charge accounting, while factorial/power/radical/geometric rules have no Rung-0 surface ops and the confluence certificate remains a QnIR v0.2 prerequisite — those stay Layer-3 `[PENDING]` by spec, not by omission.
- Preflight past-log check (anti-loop): T207 recorded the suite `[PENDING]`, Layer-3 owned and unapplied, and removed the dead `Q(bypass)` normalization arm; `qnlang.md` §7.1 row for `Q(bypass)(e)` states fails-closed with no lowering (unchanged here — this task touches binary `+`/`*` emission, not the `Q(bypass)` construct forms). TDD discovered two scope restrictions empirically (below), both recorded normatively in draft.40 rather than worked around silently.

## Changes

- **Lowering** (`lower.rs` Binary arm): for `+`/`*`, when one operand is a direct numeric identity literal (`Q(0)` for `+`, `Q(1)` for `*`, non-negated) and the kept operand is a named simple binding (`simple_operand`: literal or exactly-once alias chain to a literal), emit only the kept operand at the declared bound — no `CONST` for the literal, no binary op. Restrictions discovered by parity failures during the task: (1) literal–literal forms are not elided (Stage-2 seed emitters own that shape; unrestricted elision broke `pipeline_add00_byte_exact` envelope parity — restoring it by the named-operand restriction keeps both pipeline and dynemit add00 byte-exact unmodified); (2) fold/loop/call results are not elided (their block-arg registers remap at block boundaries; unrestricted elision corrupted `fold_lowering` results — `total + Q(0)` now keeps its emitted ADD).
- **Spec** (`qnlang.md` draft.40): §7.1 gains the bypass-elision row stating both restrictions normatively; new additive Revision Record (draft.40); versions bumped. The `Q(bypass)` construct row remains `[PENDING]` fails-closed, unchanged.
- **Tests** (`t238_bypass_elision.rs`, 2 tests): all four identity shapes elide (identical committed P1, B_hat strictly below the `a - Q(0)` control, Rust/Python parity); non-identity `a + Q(1)` still emits (B_hat equal to the `a + Q(2)` shape, distinct P1).

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T237 6-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard`; literal 10 s halt observed | T237 sealed `088e6ab82ce9e7a49c72dfb65ae7b929c1edc7dd`; 0 paths after reset; halt elapsed with no stop | 0 |
| SUCCESS | TDD red: `cargo test --offline -q --test t238_bypass_elision` pre-fix | elision case FAILED (B_hat 44 == control 44, no elision); non-identity case passed | 101 (expected red) |
| SUCCESS | Post-fix targeted: `--test t238_bypass_elision --test fold_lowering --test t211_loop_exit_affine --test lower` | 2 + 6 + 8 + 7 passed (elision case executes Rust/Python parity) | 0 |
| SUCCESS | Adjacent batch: arrays, calls, call_containers, fold, loop_lowering, split, t55, t60, t74, t181, t192, worked | 79 passed, 0 failed across 12 binaries | 0 |
| SUCCESS | Seed parity: `--test stage2_pipeline_seed pipeline_add00_byte_exact`, `--test stage2_dynemit dynemit_add00_byte_exact` | both passed unmodified (48.19 s / 25.60 s) | 0 |
| SUCCESS | Bijection recount | `qnlang.md` 50 declared == 50 embedded distinct; dollar count 0 added | 0 |
| SUCCESS | Hygiene on added lines; `git diff --check`; scope audit | EXIT=0; exactly the 6 scoped paths; boot ≤ 40 lines | 0 |

No full-suite rerun: targeted binaries cover the touched emission path, its parity neighbors, and both seed-parity cases for the restricted shape; counts move +2 tests (319 → 321 by count). Two development failures (fold-result corruption and seed-parity break under unrestricted elision) are recorded above as the origin of the normative restrictions. No `FAILURE` or `UNDECIDABLE` events remaining.

## Residuals carried

- Remaining `OP_BYPASS` rules (factorial, power, radical, geometric) stay Layer-3 `[PENDING]`: they need surface ops that do not exist in Rung-0 and, for the suite as a whole, the confluence certificate (`DCC_ANCHOR_BYPASS_CONFLUENCE_v1`) before any confluent-suite claim. Literal–literal elision likewise waits on a seed-mirror implementation task.
- Next under the auto-continue rule (after the 10-second halt, absent a stop): Step 6.3b `P_gap` scoping (evidence-gated; decidable slice to be determined by the same fallback), then Stage-2 self-hosting scoping in the directed Alpha design.
- QnIR and QnLang remain `[PENDING]`; no promotion claim is made.
