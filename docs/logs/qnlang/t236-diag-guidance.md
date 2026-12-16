---
layout: page
title: QnLang T236 diagnostic agent-guidance completeness (qnlang draft.38)
description: Code+spec slice toward Alpha self-bootstrap directed by the user (stricter and more verbal than rustc so agents get corrective feedback for the Q(rsi) loop) - modules.rs import diagnostics now thread the real Q(use) header span instead of Span::default(), the span-less diag helper is deleted, and a runtime invariant suite proves every parser/gates/modules diagnostic carries non-empty expected/actual/remedy guidance; qnlang draft.38
nav_exclude: true
---

# T236 — Diagnostic agent-guidance completeness (qnlang draft.38)

- Date: 2026-12-16.
- Baseline: `d71780aef3291584eb8c078803ceced5cfcab9ab` (`main == origin/main`, clean; T235 sealed first under the standing check-last-sealing rule).
- Scope (F19 strict, QnLang only): `src/qnlangc/src/modules.rs`, `src/qnlangc/tests/t236_diag_guidance.rs` (new), `docs/qnlang.md` (draft.38), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer lines + test-count lines). Forbidden untouched: `src/qnir*`, `src/qnlangc-stage1/*`, glossary, `docs/index.md`, `README.md`. **Stopped uncommitted for review** (auto-continue applies unless the user sends a stop; 10-second halt observed after sealing).
- BOC rationale: the user directed the design choice — `qnlangc` Alpha should self-bootstrap and be stricter and more verbal than rustc, so an AI agent trained in QnLang gets feedback guiding it into the `Q(rsi)` generative loop. BOC ranking is undecidable among slices of that direction; the SIMEMP fallback selects the closest decidable slice: guidance completeness is Tier-1 adjacent (`I_Sec`/`I_Id` feedback determinism — a rejection an agent cannot act on is a dead-end, not a loop signal) and fully mechanical. Full Stage-2 self-hosting remains the Beta gate (roadmap §4) and is not claimed here; this task removes the location-free diagnostics that would blind a self-hosting agent's error loop.
- Preflight past-log check (anti-loop): static audit at baseline found all 70 `Diag::new` sites carry non-empty guidance literals (no `""` fields; all constructions funnel through `Diag::new` or the local `diag()`/`err()` wrappers), so field emptiness was not the gap. The real gap was spans: `modules.rs` `diag()` emitted `Span::default()` (`0:0`) for cannot-read, not-UTF-8, entry-cycle, and unclosed-meet failures — including an unclosed-meet `E_GROUNDING_VIOLATION` with no location at all. No prior task threaded spans through `load()`.

## Changes

- **`src/qnlangc/src/modules.rs`:** `load()` gains a threaded `span: Span` parameter (root load passes `Span::default()` — file-level failures name the file in `actual`; recursive import loads pass the `Q(use)` header span). Cannot-read, not-UTF-8, and entry-cycle diagnostics now use `diag_span` with that span; the unclosed-meet diagnostic uses the root `Q(dcc)` header span; the span-less `diag()` helper is deleted so no future import diagnostic can silently lose its location.
- **`docs/qnlang.md` draft.38:** §6.3 gains the agent-guidance completeness invariant (every diagnostic carries non-empty `expected`/`actual`/`remedy`; import-site diagnostics carry the declaring header span); new additive Revision Record (draft.38); versions bumped. No diagnostic code, gate predicate, grammar, or charge changes.
- **Tests** (`t236_diag_guidance.rs`, 4 tests): parser-error battery, gates battery (G4/G5/G13 programs), module battery (missing import, digest mismatch, unsafe path, self-import cycle — each asserting a real header span), and unclosed-meet (`dcc_loop_1` importing pure-1) asserting the `Q(dcc)` header line. Every diagnostic in every battery must have non-empty code/short/expected/actual/remedy/term_id/receipt_ref and a Channel-B line containing its remedy.

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T235 6-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard` | T235 sealed `d71780aef3291584eb8c078803ceced5cfcab9ab`; 0 paths after reset | 0 |
| SUCCESS | Static audit: all `Diag::new` sites and wrapper funnels enumerated; `modules.rs` span-less sites located | 70 sites, zero empty guidance literals; 4 span-less module sites are the gap | 0 |
| SUCCESS | `cargo test --offline -q --test t236_diag_guidance --test dcc_profile` | t236 4/4, dcc_profile 20/20 passed | 0 |
| SUCCESS | Bijection recount | `qnlang.md` 50 declared == 50 embedded distinct; dollar count 0 added | 0 |
| SUCCESS | Hygiene on added lines; `git diff --check`; scope audit | EXIT=0; exactly the 6 scoped paths; boot ≤ 40 lines | 0 |

No full-suite rerun: targeted binaries cover the touched module and adjacent contract/module suites; counts move +4 tests (312 → 316 by count). Two initial test failures during development (root-file `Q(use)` placement after top decls — a test-authoring grammar error, fixed by header-order placement) are recorded here for completeness; no production-code defect was involved. No `FAILURE` or `UNDECIDABLE` events remaining.

## Residuals carried

- Stage-2 self-hosting (the seed pipeline reproducing Stage-0 bytes) remains the Beta gate per the roadmap; this task advances only the strict/verbal-feedback prerequisite the user directed. Next slices in that direction (per-diagnostic remedy quality beyond non-emptiness, stricter span coverage in parser `err()` actuals) are unscoped and would be ranked under the same fallback at their own BOC draft.
- QnIR and QnLang remain `[PENDING]`; no promotion claim is made.
