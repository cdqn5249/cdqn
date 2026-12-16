---
layout: page
title: QnLang T228 dossier errata P1-P7 (addendum to the sealed v0.9 proposal)
description: Docs-only errata addendum to the sealed AiReviewQnIRv0.9 dossier proposal discharging triage items P1-P7 - excerpt-truncation reading rule and residual pointers, supplied T194 SHA and blank-title/range corrections, Part I.2 rtag and folding-credit corrections, Part IV companion digests at the dossier baseline, roadmap snapshot attribution, the II.8/II.9 cross-reference fix, and the III.196 renderer artifact; sealed proposal file not edited
nav_exclude: true
---

# T228 — Dossier errata P1–P7 (addendum to the sealed v0.9 proposal)

- Date: 2026-12-16.
- Baseline: `ccb8bc6779217ad79925d88577505f6cb4275d97` (`main == origin/main`, clean; T227 receipt backfill sealed first under the standing check-last-sealing rule).
- Scope (F19 strict, errata only): `docs/AiReviews/AiReviewQnIRv0.9_Dossier_Errata.md` (new), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer-level lines only). Forbidden untouched: the sealed `docs/AiReviews/AiReviewQnIRv0.9_Dossier_Proposal.md` itself, `src/*`, every specification file, `docs/index.md`, `README.md`, glossary. **Stopped uncommitted for review.**
- BOC rationale: item 4 of the ranked remainder queue in the sealed T224 audit receipt, and the last open dossier-artifact group from the T216 matrix. Severity is class B (a reviewer reading only the sealed proposal would be misled on `rtag = 4`, folding credit, replay evidence, and anchors) with zero coupling: an additive errata file changes no specification, predicate, charge, or committed byte of the proposal, so ΔW is zero by construction.
- Preflight past-log check (anti-loop): P1–P7 appear in prior logs only as T216 triage rows and carried-residual mentions (T221 recorded the C8 instance of the P7 renderer mechanism; T226 corrected the roadmap cells P5 now cross-references; T227 backfilled the receipts P2 cites). No prior task discharged any P-item. Realization form: the T216 wave text calls for "proposal regeneration fixes" with the sealed file not edited in place; this task realizes the fixes as an errata addendum superseding the defective passages by reference (the Axiom 13 additive pattern), because a byte-level regeneration would manufacture a second proposal artifact whose baseline has already moved (T217–T227). A regenerated dossier remains available as a separate future proposal.

## Items closed

| # | Errata section | Correction (all verified against the sealed dossier and current sources before writing) |
|---|---|---|
| P1 | Excerpt truncation + residual pointers | 1,400-char cap and truncation markers confirmed in Part III (marker at dossier line 5124); reading rule stated (follow receipt paths). Residual sources pinned: Gate-5 row `qnlang.md:462` + T209/Q6b, `get_key` at `qnir_ref.py:3513` (drifted from 3491 at baseline), both-arms-break at `qnlang.md:140` + T211 receipt. |
| P2 | SHA parser + titles + range | T194 SHA `62180d5379317ea2746c0c380bb9ef3768d14012` supplied (generator boot-list miss); T176/T189 `???????` confirmed accurate (no commit, no receipt); blank titles for T178/T183–T186 supplied from sealed subjects (now also in T227 backfill receipts); missing T172–T175 delta rows identified with commits `e3d0656`/`48cdb62`/`6e9e9b7`/`fa4ea83`. |
| P3 | Part I.2 corrections | `rtag=4` corrected to rejected-at-every-boundary (`rtag = 3` admits; dossier Part II lines 4653/4826 already correct); folding credit corrected from T181 alone to T179/T180 (QnIR) + T181 (mirror), per dossier line 1437. |
| P4 | Companion anchors | Full-file SHA-256, line, and byte anchors computed at dossier baseline `9deae2a` for II.10–II.14 companions plus the previously unanchored `qexpr.md` (table in the errata file). |
| P5 | I.6 attribution | 16-rule `OP_BYPASS` certificate re-sourced to `qexpr.md` §4.6.1 (not the roadmap); II.9 roadmap identified as the T194/draft.17 snapshot, to be read with the T226 C6 corrections. |
| P6 | Cross-reference | Line 65 "(Part II.8/II.3)" corrected to "(Part II.8/II.9)". |
| P7 | Renderer artifact | Empty spans at dossier line 5121 identified as the include-in-backticks stripping mechanism (same as C8, closed T221); source T196 receipt is clean and cited directly. |

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T227 35-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard` | T227 sealed `ccb8bc6779217ad79925d88577505f6cb4275d97`; 0 paths after reset | 0 |
| SUCCESS | Preflight: T216 P1–P7 rows re-read; dossier probes (front matter, `???????` sites, line 61/65/77 segments, Part IV rows, III.196 excerpt, delta rows) | every P-item site confirmed in the sealed file | 0 |
| SUCCESS | Source verification: baseline digests via `git show 9deae2a:<path>` + SHA-256; `get_key` line, Gate-5 row, both-arms-break text, T196 source scope line | digests and pointers as recorded in the errata | 0 |
| SUCCESS | Sealed-file immutability: `git status` shows no modification to `AiReviewQnIRv0.9_Dossier_Proposal.md` | proposal byte-unchanged | 0 |
| SUCCESS | Hygiene on added lines (errata, receipt, index, boot): even backticks, zero tabs/dollar signs/trailing whitespace, no BOM; `git diff --check` | EXIT=0 | 0 |
| SUCCESS | Scope audit `git status --short` | exactly the 4 intended paths (errata + receipt + qnlang index + boot); zero `src/*` or specification edits; boot ≤ 40 lines | 0 |

No test runs: docs-only errata over a sealed proposal artifact; no code path touched, so QnIR `126/126`, `src/qnlangc` `301/301`, corpus, digests, and pins are unaffected by construction. No `FAILURE` or `UNDECIDABLE` events.

## Residuals carried

- Next ranked waves from the T224 queue: `.gitattributes` reproducibility fix (GAP-7), the GAP-1/GAP-2/GAP-5/GAP-8 small-docs wave, the Q7 remainder at `qnlang.md:140`, and Q6a/Q6b documentation notes.
- A regenerated v0.10 dossier, if ever wanted, is a separate proposal generation task at its own baseline; this errata does not preclude it.
- QnIR and QnLang remain `[PENDING]`; the dossier and this errata are review proposals, not canon; no promotion claim is made.
