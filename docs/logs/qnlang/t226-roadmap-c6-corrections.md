---
layout: page
title: QnLang T226 roadmap C6 corrections (C3 overclaims, Alpha gate, calibration order, error bars)
description: Docs-only corrections to the non-normative BOC-Governed U-Guided Discovery roadmap closing Deep Review v0.9 triage item C6 - C3 ImplicitDeps and M_coupling restated as gateway-enforced and counted, Alpha gate made testable (no native artifact, named-profile replay or UNRESOLVED), calibration sequenced before Step 6.3 economics, Step 6.4 durations restated as already-qualified bounds, and symmetric error bars replaced by one-sided ceiling semantics; no code, corpus, or digest change
nav_exclude: true
---

# T226 — Roadmap C6 corrections (C3, Alpha gate, Step 6.3/6.4)

- Date: 2026-12-16.
- Baseline: `3cd1d17bdb6bb310686f469dcfcb16b50066f1b4` (`main == origin/main`, clean; T225 portal sync sealed first under the standing check-last-sealing rule).
- Scope (F19 strict, roadmap only): `docs/logs/boc-u-guided-discovery-roadmap.md`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer-level lines only). Forbidden untouched: `src/*`, `src/qnlangc-stage1/*`, every specification file, `docs/index.md`, `README.md`, glossary. **Stopped uncommitted for review.**
- BOC rationale: item 2 of the ranked remainder queue in the sealed T224 audit receipt, and the last open normative-adjacent text defect from the T216 matrix. Severity is class B (proposal-document overclaims that a planner could read as established results) with zero coupling: the roadmap is explicitly non-normative (its line 21 non-promotion notice is unchanged), so ΔW is zero by construction.
- Preflight past-log check (anti-loop): C6 appears in prior logs only as the T216 triage row and carried-residual mentions in T219–T225 receipts. T210 touched the roadmap telemetry sentence in the Alpha gate cell, not the C6 cells. Complete term sweep of the roadmap (`ImplicitDeps`, `M_coupling`, `error bar`, `calibrat`, `native receipt`, `replay`) confirms the only defective sites are lines 73, 121, 122–123; lines 67 and 71 already state the correct enforced/counted framing and are unchanged. No prior task sealed any C6 sub-item.

## Items closed

| # | Site (pre-edit lines) | Correction |
|---|---|---|
| C6a | Roadmap §2 C3 row, Tier-1 cell | "`ImplicitDeps = 0` **by construction**" is replaced by gateway enforcement: shared sub-DAG commitments must be declared and checked like any other dependency, and undeclared sharing is inadmissible. Hash-consing declares sharing; it does not exempt it from the Stage-1 check stated at roadmap line 67. |
| C6b | Roadmap §2 C3 row, Tier-2 cell | "`M_coupling` **reduced by hash-consing**" is replaced by counting: `M_coupling` is counted from declared edges (hash-consed sharing is declared coupling, not eliminated coupling), and any reduction is a measured outcome recorded `QUALITATIVE`/`UNKNOWN` until counted — matching the C1 row's already-correct counted framing. |
| C6c | Roadmap §4 Alpha gate, exit cell | "Rust, Python, and **native** receipts bit-identical over the full envelope" is untestable — no third native artifact exists to receipt against. The gate now requires Rust and Python receipts bit-identical over the named seed set. |
| C6d | Roadmap §4 Alpha gate, exit cell | "`T_phys` is replayable from static tables" claimed replay with no vector. The gate now requires exact recomputation from the declared onboarding-qualified static tables of a **named profile**; with no named profile/vector there is no replay claim, only `UNRESOLVED`, never PASS. |
| C6e | Roadmap §4 Step 6.3 row, entry condition and hard dependencies | Calibration inversion repaired: onboarding-qualified `τ_U`/`τ_t` tables for every tier `Q(reuse)` economics touches are now an entry condition (and a hard dependency) of Step 6.3, ahead of its `Q(bypass)`/`Q(reuse)` economics deliverable. An unqualified tier keeps `Q(reuse)` at `QUALITATIVE`/`UNKNOWN` with direct-compute fallback, per the optimization-morphism projection paragraph. |
| C6f | Roadmap §4 Step 6.4 row, entry condition | The duration declarations ahead of fork-join are now stated to **restate bounds already qualified at onboarding in Step 6.3**, not a first calibration — calibration precedes both economics and fork-join. |
| C6g | Roadmap §4 Step 6.4 row, exit cell | "Within declared **error bars**" (symmetric framing) is replaced by ceiling semantics: the projection recomputes the onboarding bound exactly (bound-to-bound equality); realization below a ceiling is slack, never error; any realization above the bound fails. No symmetric error bar applies to an upper bound. |

The roadmap header grounding snapshot (lines 14–17: T194 baseline, SIMEMP v1.5.0, BOC v0.4.6, QnLang draft.17) is a historical grounding record and is deliberately left unchanged; it is not part of C6.

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T225 6-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard` | T225 sealed `3cd1d17bdb6bb310686f469dcfcb16b50066f1b4`; 0 paths after reset | 0 |
| SUCCESS | Preflight: T216 C6 row re-read; complete term sweep of the roadmap; lines 67/71 correct-framing sites verified | defects confined to lines 73, 121, 122–123 | 0 |
| SUCCESS | Site verification before editing (C3 row, Alpha gate, Step 6.3/6.4 rows quoted verbatim from the sealed tree) | every quoted cell matched | 0 |
| SUCCESS | Post-edit sweep: defective phrasings absent — the C3 "by construction" claim is negated in place, `reduced by hash-consing`, `native receipts`, and `declared error bars` are gone; `UNRESOLVED` replay clause and ceiling semantics present | all defective phrasings gone | 0 |
| SUCCESS | Hygiene on added lines (roadmap, receipt, index, boot): even backticks, zero tabs, zero dollar signs, no BOM, no trailing whitespace; `git diff --check` | EXIT=0 | 0 |
| SUCCESS | Scope audit `git status --short` | exactly the 4 intended paths (roadmap + receipt + qnlang index + boot); zero `src/*` edits; boot ≤ 40 lines | 0 |

No test runs: docs-only wave over a non-normative proposal, no code path touched, so the QnIR `126/126`, `src/qnlangc` `301/301`, 84/84 corpus, digests, and pins are unaffected by construction. No `FAILURE` or `UNDECIDABLE` events.

## Residuals carried

- Next ranked waves from the T224 queue: receipt backfill for the 31 receipt-less sealed tasks (GAP-6), dossier errata P1–P7 regeneration, `.gitattributes` reproducibility fix (GAP-7), the GAP-1/GAP-2/GAP-5/GAP-8 small-docs wave, the Q7 remainder at `qnlang.md:140`, and Q6a/Q6b documentation notes.
- QnIR and QnLang remain `[PENDING]`; the roadmap remains `[PROPOSAL / CANDIDATE — NON-PROMOTED]`; no promotion claim is made.
