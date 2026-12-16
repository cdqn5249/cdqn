---
layout: page
title: QnLang T234 Gate-5 dead proof exemption removal (qnlang draft.37, Q6b closed)
description: Code+spec fix closing the Q6b residual under the SIMEMP fallback - Gate 5 substring proof exemption removed from gates.rs (no proof contract item exists in the parser closed set, so it could fire only incidentally), container indices reject E_UNPROVED_INDEX unconditionally fail-closed, new t234 discriminator suite (red before the fix); qnlang draft.37
nav_exclude: true
---

# T234 — Gate-5 dead `proof` exemption removal (qnlang draft.37, Q6b closed)

- Date: 2026-12-16.
- Baseline: `dcaf5915ae5e5e5a73ddfa2a29c31fffbe808986` (`main == origin/main`, clean; T233 sealed first under the standing check-last-sealing rule; the 10-second task-end halt after T233 elapsed with no stop received, so this task proceeds under the auto-continue instruction).
- Scope (F19 strict, QnLang only): `src/qnlangc/src/gates.rs`, `src/qnlangc/tests/t234_gate5_no_proof_exemption.rs` (new), `docs/qnlang.md` (draft.37), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer lines + test-count lines). Forbidden untouched: `src/qnir*`, `src/qnlangc-stage1/*`, parser (no grammar change needed), glossary, `docs/index.md`, `README.md`. **Stopped uncommitted for review** (auto-continue applies unless the user sends a stop).
- BOC rationale: after T233, the remaining Q6b item is the code side of the draft.35/36 residual note. BOC ranking is undecidable (no proposal competes: keep a dead exemption, or remove it); SIMEMP fallback decides it — Tier-1 fail-closed determinism prefers removing an exemption that can fire only incidentally (`Qs(proof, x)` identifier choice) over retaining a substring authorization test with no designed admission path. That is the closest decidable option to the SIMEMP constraints; designing a real proof item instead would invent semantics (what a proof proves, for which indices) with no consumer.
- Preflight past-log check (anti-loop): Q6b is the T216 triage row + T209 residual + T232 §6.2 note as closed at draft.37 here; no prior task touched the G5 exemption. Index recording verified in `gates.rs`: postfix `.field` accesses on container-typed idents populate `f.indices` (the Gate-5 index loop's input), and `Q(arr_get)` dynamic indices are call-form accesses outside that collection, so the §6.2 arr_get exception is unaffected.

## Changes

- **Gates** (`gates.rs` G5): the `!contracts.any(|c| c.contains("proof"))` conjunct is removed; container indices now reject `E_UNPROVED_INDEX` unconditionally. Diagnostic expected/remedy text updated ("a sanctioned proof item (none exists yet)" / "declare an or_else fallback; no proof item exists yet"). TDD: the new suite's incidental-substring case failed against the pre-fix code (only an unrelated affine diagnostic remained, the exemption having suppressed G5) and passes after.
- **Spec** (`qnlang.md` draft.37): §6.2 Gate-5 row trigger reworded (no sanctioned proof mechanism exists); the draft.35 Q6b residual paragraph is closed in place; new additive Revision Record (draft.37) owns both. Versions bumped to draft.37.
- **Tests** (`t234_gate5_no_proof_exemption.rs`, 3 tests): container index without proof rejects (baseline pin); incidental `Qs(proof, x)` substring no longer exempts; scalar postfix control does not gate.

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T233 7-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard`; literal 10 s halt observed | T233 sealed `dcaf5915ae5e5e5a73ddfa2a29c31fffbe808986`; 0 paths after reset; halt elapsed with no stop | 0 |
| SUCCESS | TDD red: `cargo test --offline -q --test t234_gate5_no_proof_exemption` against pre-fix `gates.rs` | incidental-substring case FAILED as designed (codes `[E_AFFINE_MISSING_DROP]` only — exemption suppressed G5); other 2 passed | 101 (expected red) |
| SUCCESS | Post-fix: `--test t234_gate5_no_proof_exemption --test t233_gate4_promote_ast --test t56_safety_gates --test t182_gate14_affine` | 3 + 3 + 15 + 4 passed, 0 failed | 0 |
| SUCCESS | Bijection recount | `qnlang.md` 50 declared == 50 embedded distinct; dollar count 0 added | 0 |
| SUCCESS | Hygiene on added lines; `git diff --check`; scope audit | EXIT=0; exactly the 6 scoped paths; boot ≤ 40 lines | 0 |

No full-suite rerun: targeted binaries cover the touched G5 path plus adjacent gate suites; counts move +3 tests (304 → 307 by count). No `FAILURE` or `UNDECIDABLE` events remaining (the expected TDD red is recorded above).

## Residuals carried

- The Q6a/Q6b documentation-and-code debt is now fully closed (draft.35 notes → draft.36 T233 → draft.37 T234). Next candidates under the auto-continue rule require scoping decisions rather than mechanical waves: DCC telemetry composition implementation (spec-only since T221), both-arms-break narrowing relaxation (affine design), Step 6.3b `P_gap` (evidence-gated), and the `OP_BYPASS` sixteen-rule suite (Layer-3 owned). This chain pauses at that scoping boundary after the 10 s halt unless directed otherwise.
- QnIR and QnLang remain `[PENDING]`; no promotion claim is made.
