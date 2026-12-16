---
layout: page
title: QnLang T235 DCC telemetry composition implementation (dcc_profile draft.11)
description: Code+spec implementation of the already-specified section 4 telemetry composition under the SIMEMP fallback - dcc.rs gains the telemetry_schema subset as exact rational bounds (all-unset in every registry profile), composed under meet and attenuation by max/min with unset propagation and calibrated conjunction, plus reuse/T_phys claim-bar predicates; new t235 suite; dcc_profile draft.11
nav_exclude: true
---

# T235 — DCC telemetry composition implementation (dcc_profile draft.11)

- Date: 2026-12-16.
- Baseline: `213b78fda68129bbc1ccc19584055e6d8fbcaf59` (`main == origin/main`, clean; T234 sealed first under the standing check-last-sealing rule; the 10-second task-end halt after T234 elapsed with no stop received, so this task proceeds under the auto-continue instruction).
- Scope (F19 strict, QnLang + its profile spec only): `src/qnlangc/src/dcc.rs`, `src/qnlangc/tests/t235_telemetry_composition.rs` (new), `docs/dcc_profile.md` (draft.11), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer lines + test-count lines). Forbidden untouched: `src/qnir*`, `src/qnlangc-stage1/*`, glossary, `docs/index.md`, `README.md`. **Stopped uncommitted for review** (auto-continue applies unless the user sends a stop).
- BOC rationale: telemetry composition was the last spec-only residual with fully decided semantics (T221: "aligning it with a future telemetry implementation is left to that task"). BOC ranking among the remaining items is undecidable on preference alone; the SIMEMP fallback selects this one as closest decidable option — it closes an `I_Met` soundness gap (composed profiles must not narrow bounds or default unset telemetry into a `T_phys` claim) while staying maximally fail-closed (every registry profile remains all-unset, both claim bars closed). Ranked below it and deferred: both-arms-break relaxation (loosening, affine design), the `OP_BYPASS` suite (Layer-3 owned), Step 6.3b (evidence-gated).
- Preflight past-log check (anti-loop): the composition rules are already normative in `dcc_profile.md` §4 (draft.8/draft.10 text: bounds `max`, floors `min`, unset-propagates, `calibrated` conjunction) and the schema in §2; `dcc.rs` carried no telemetry fields at baseline (verified by full read — `DccProfile` is the lowering subset: ceilings, `enc_max`, `may_emit`, `work_budget`). T221 explicitly left code alignment to this task. No prior task implemented any part of it.

## Changes

- **`src/qnlangc/src/dcc.rs`:** new `Bound` (exact rational `num/den`, `den > 0`, cross-multiplied comparison in `i128`) and `TelemetrySchema` (`calibrated`, `alpha_compute`, `beta_bus`, per-tier `tau_u`/`tau_t` over `[reg, L1, L2, L3, DRAM, storage, remote]`, `eps_u`/`eps_t`, `kappa_dcc`/`kappa_t`, `tau_compute`, `f_clk_ref`, `l_exec`; every field `Option`, `None` = unset, default all-unset/`calibrated = false`). `TelemetrySchema::compose` implements §4 fieldwise (bounds `max`, `f_clk_ref`/`l_exec` `min`, κ `max`, any unset side → unset, `calibrated` ∧) and is used by both `meet` (`⊓`) and `attenuate` (`◁`), per §4 ("under `◁` the `may_emit` rule is replaced" — telemetry rules are operator-independent). `DccProfile` gains the `telemetry` field (all five registry constructors default all-unset); claim predicates `reuse_claim_allowed` (= `calibrated`) and `t_phys_claim_allowed` (= `calibrated` ∧ `all_declared()`) added. `canonical_ident`/`qnir_name` unchanged — telemetry is not part of registry identity resolution.
- **`docs/dcc_profile.md` draft.11:** new Revision Record owning the implementation alignment; version fields bumped. No §2/§4 normative text changes (the rules implemented are the pre-existing draft.8/draft.10 text).
- **Tests** (`t235_telemetry_composition.rs`, 5 tests): registry profiles claim nothing; meet composes max/min/∧; unset propagates and bars `T_phys` while `calibrated` alone still admits the reuse bar; attenuation telemetry equals meet telemetry; fully-declared calibrated profile claims both, one unset tier bars `T_phys` only.

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T234 6-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard`; literal 10 s halt observed | T234 sealed `213b78fda68129bbc1ccc19584055e6d8fbcaf59`; 0 paths after reset; halt elapsed with no stop | 0 |
| SUCCESS | Preflight: full `dcc.rs` read (no telemetry fields at baseline); `dcc_profile.md` §2 schema and §4 composition rules read | decided semantics confirmed; scope bounded to the telemetry subset | 0 |
| SUCCESS | `cargo test --offline -q --test t235_telemetry_composition --test dcc_profile` | t235 5/5, dcc_profile 20/20 passed | 0 |
| SUCCESS | Bijection recount | `dcc_profile.md` declaration/embeddings unchanged (no include added or removed); dollar count 0 added | 0 |
| SUCCESS | Hygiene on added lines; `git diff --check`; scope audit | EXIT=0; exactly the 6 scoped paths; boot ≤ 40 lines | 0 |

No full-suite rerun: targeted binaries cover the touched module (composition) and its existing suite; counts move +5 tests (307 → 312 by count). Registry behavior is byte-identical by construction (all-unset defaults; composition of two all-unset schemas is all-unset). No `FAILURE` or `UNDECIDABLE` events remaining (one initial compile error — free-function vs associated-function call in the new test — fixed same-task).

## Residuals carried

- Claim predicates are dormant by design: no current admission path consumes `reuse_claim_allowed`/`t_phys_claim_allowed` (no `Q(reuse)` economics or `T_phys` claim is exercised — spec §5/line 204: no committed vector drives them). Wiring them to a future consumer is that consumer's task.
- Remaining queue after this wave is decision/design-gated (both-arms-break narrowing relaxation, `OP_BYPASS` sixteen-rule suite Layer-3 owned, Step 6.3b `P_gap` evidence-gated); this chain pauses at that scoping boundary after the 10 s halt unless directed otherwise.
- QnIR and QnLang remain `[PENDING]`; SIMEMP/Qphy remain CANDIDATE; no promotion claim is made.
