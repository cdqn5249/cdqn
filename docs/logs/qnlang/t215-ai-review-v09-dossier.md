---
layout: page
title: QnLang T215 AI Review v0.9 dossier proposal generation
description: Generates the v0.9 adversarial review dossier (docs/AiReviews/AiReviewQnIRv0.9_Dossier_Proposal.md) from the sealed T214 baseline by deterministic concatenation - Part I framing with T176-T214 delta table and six review requests, Part II verbatim core/domain/qnlang/proposal texts plus anchored QnIR companion excerpts, Part III condensed delta evidence with flagship excerpts, Part IV traceability matrix with SHA-256 anchors; 742409 bytes, 181160 chars/4 tokens within the 200k target; no source spec edited, no transcript fabricated
nav_exclude: true
---

# T215 — AI Review v0.9 dossier proposal generation

- Date: 2026-12-15.
- Baseline: `9deae2ac9da43c1efbc02fb192dbd9a49f6b122d` (`main == origin/main`, clean; T214 sealed).
- Scope (Tier-1 / F19 strict, docs-only): new `docs/AiReviews/AiReviewQnIRv0.9_Dossier_Proposal.md` (scripted assembly from sealed sources; assembly script ran from temp and left no repo files), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/*`, all existing `docs/AiReviews/*` files, every canonical/candidate spec, `README.md`, `docs/index.md`, glossary; no PDF generated; no DeepReview transcript fabricated (the deliverable is the request dossier only). QnIR and QnLang remain `[PENDING]` in the dossier header and throughout. **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): D(T215) preflight (AiReviews inventory + token measurements, v0.8 proposal/response templates); T214 portal-sync seal as the baseline.

## Generation method

Python assembly (temp script, deleted with its temp workspace) following the v0.8 convention exactly: Jekyll YAML front matter stripped from each reproduced text, `term.html` includes rendered to visible text, `relative_url` links rendered to their path, LF-normalized. Part II = II.1 simemp, II.2 boc, II.3 dcc_profile, II.4 qm, II.5 qs, II.6 qlog, II.7 qphy, II.8 qnlang, II.9 roadmap (Proposal), II.10 qnir_semantics (§2.2/§2.4/§2.6 excerpts), II.11 qnir_accounting (§3), II.12 qnir_containers (§7), II.13 qnir_calls (§8), II.14 qnir_bootstrap (§9) — companion excerpts by anchored heading ranges, never truncated mid-section. Part III = condensed T172–T214 entries (sealed SHA + receipt title + path) plus flagged flagship excerpts (T188, T193, T195, T196, T199, T202, T206, T209, T210, T211, T212, T213, T214) capped at 1400 chars each (no trimming iteration was needed: first assembly landed inside target). Part IV lists every excluded document with SHA-256 of file bytes at baseline, line count, and byte size (zero silent omissions).

## Token budget (measured on the generated file)

Final dossier: **742,409 bytes, 5,280 lines, 181,160 chars/4 tokens, 133,047 words×1.35 tokens** — inside the ≤200k target (chars/4) and ≤280k ceiling, and ≤200k words×1.35.

| Part | Bytes | chars/4 | words×1.35 |
|---|---:|---:|---:|
| Part I (framing + delta + requests) | 13,217 | 3,290 | 2,379 |
| Part II (verbatim + excerpts) | 704,377 | 171,707 | 127,138 |
| Part III (condensed evidence) | 22,041 | 5,470 | 3,090 |
| Part IV (traceability) | 2,347 | 586 | 369 |

Part II per-spec bytes in dossier: II.1 simemp 63,138; II.2 boc 77,681; II.3 dcc_profile 39,485; II.4 qm 77,852; II.5 qs 59,560; II.6 qlog 44,593; II.7 qphy 44,410; II.8 qnlang 115,058; II.9 roadmap 22,572; II.10 semantics excerpts 22,011; II.11 accounting §3 34,043; II.12 containers §7 33,609; II.13 calls §8 45,815; II.14 bootstrap §9 23,148. (Part-section byte sums differ from the file total by the inter-part separators and header block.)

Reference points from the preflight: the full measured corpus (27 docs incl. goldens) is 510,513 chars/4; qnir_goldens.md alone is 164,182 chars/4 and is anchor-only in Part IV. The generated dossier is a review snapshot at `9deae2a`, not a spec amendment.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `9deae2a` clean; pre-reads (v0.8 proposal Parts I/III/IV + DeepReview schema, AiReviews inventory, corpus measurements) | complete | 0 | — |
| SUCCESS | Scripted assembly (temp script, first-cap pass) | Part I–IV assembled; rendering leftovers: 0 `{%`, 2 prose mentions of `relative_url` (convention notes, not links) | 0 | <120 s |
| SUCCESS | Hygiene: UTF-8 clean, no BOM, LF-only (CR count 0 after normalization), size notice numbers verified against final file bytes/lines/tokens, `git diff --check`, boot ≤ 40 lines, zero edits outside the 4 scoped paths | EXIT=0 | 0 | — |

No `FAILURE` events and no test runs (docs-only generation; no `src/` or spec-semantics change). QnIR and QnLang remain `[PENDING]`.

## Frozen artifacts

Every source spec byte-identical (assembly reads only); existing `docs/AiReviews/*` files untouched; no PDF generated. QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried

- The v0.9 DeepReview *response* does not exist yet by design: this task delivers the request dossier only; the response artifact lands when the external review returns.
- Part III excerpts are capped (1400 chars); full receipts remain sealed at their cited paths (zero silent omissions — every T172–T214 task appears with SHA + outcome + path).
- G4 `PROMOTE` textual witness, G5 dead proof exemption, `Qchem` gaps (carried; themselves review request 6 material).
