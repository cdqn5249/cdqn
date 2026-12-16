---
layout: page
title: QnLang T225 full portal and root README sync at sealed T224 baseline
description: Docs-only sync discharging T224 GAP-3 - README.md, docs/index.md (v1.14.8 additive record plus section-2 evidence refresh), and navigation.yml header refreshed to the sealed T224 baseline (src/qnir 126/126, src/qnlangc 301/301, current specification versions enumerated); QnIR and QnLang remain [PENDING]; zero src edits
nav_exclude: true
---

# T225 — full portal and root README sync at sealed T224 baseline

- Date: 2026-12-16.
- Baseline: `258c31dc9ce12af332528a1452375b470d617f13` (`main == origin/main`, clean; T224 universe consistency audit sealed first under the standing check-last-sealing rule).
- Scope (Tier-1 / F19 strict, docs-only): `README.md` (repo root), `docs/index.md` (v1.14.8), `docs/_data/navigation.yml` (header comments only), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer-level lines only). Forbidden untouched: `src/*`, `src/qnlangc-stage1/*`, `docs/simemp.md`, `docs/boc.md`, `docs/qnlang.md`, `docs/qnir*.md`, `docs/dcc_profile.md`, `docs/qphy.md`, `docs/qm.md`, `docs/qs.md`, `docs/qlog.md`, `docs/_data/glossary*`. Zero new glossary slugs or `term.html` includes; QnIR and QnLang remain `[PENDING]` everywhere. **Stopped uncommitted for review.**
- BOC rationale: GAP-3 is item 1 of the ranked remainder queue in the sealed T224 audit receipt (portal drift is the one finding a reader can act on wrongly today). Severity is medium (stale evidence numbers and 11 stale spec versions in the portal record) with zero coupling: no predicate, charge, coefficient, or committed byte changes, so ΔW is zero by construction.
- Preflight past-log check (anti-loop): the last portal sync is T214 at the T213 baseline (`5410d81`), following the T201 pattern; no sync ran over T214–T224, and the T224 audit measured the drift directly (index/README `120/120` and `290/290` vs executed `126/126` and `301/301`). No prior task discharged GAP-3; this task follows the T214 additive-record pattern without altering any prior record.

## Inventory found (pre-edit, verified by complete reads)

- **README.md:** QnIR `120/120` with highlights ending at T202; QnLang `290/290` at stale baseline `5410d817…` (T213 sealed) with highlights ending at T211. Corpus `84/84` and frozen digests were already correct.
- **docs/index.md:** front matter and Document Metadata at v1.14.7 / 2026-12-15; latest record v1.14.7 enumerates the T213-era versions (qnlang draft.31, calls draft.36.11, semantics draft.8.5.4, containers draft.34.4, simemp v1.5.0, boc v0.4.6, dcc draft.9, qphy v1.1.4, qm v1.4.4, qs v1.3.5, qlog v1.2.3); §2 evidence `120/120` and `290/290`. `[PENDING]` correctly retained throughout.
- **navigation.yml:** all 39 entries resolve; only the header date/record reference was stale. The `(currently v0.3.0-draft.36.2)` parenthetical was re-verified against the `docs/qnir.md` version field and left unchanged, as at T214.
- **Spec front-matter verified live:** qnlang draft.33, qnir_calls draft.36.13, qnir_semantics draft.8.5.5, qnir_containers draft.34.5, qnir_accounting draft.8.3.4, qnir_bootstrap draft.37.4, simemp v1.5.1, boc v0.4.7, dcc_profile draft.10, qphy v1.1.6, qm v1.4.5, qs v1.3.6, qlog v1.2.4.

## Changes

- **README.md:** QnIR bullet updated to `126/126` with T217 recursive `rtag = 3` validation and T222 folded call charge appended (corpus 84/84 and digests unchanged); QnLang bullet updated to `301/301` at sealed `258c31dc…` (T224) with T212–T213 literal/dynemit closure, T218 dynamic `Q(store)` append index, and T220 affine tail-transfer/tuple-container rules appended. Status paragraph, doc map, tree, links, Stage-1 bullet, and open-gaps lines unchanged; `[PENDING]` retained.
- **docs/index.md:** front matter and Document Metadata bumped to v1.14.8 / 2026-12-16; additive Revision Record (v1.14.8) after v1.14.7 (source baseline `258c31d`, current spec versions enumerated, change table with provenance T214–T224 seals); §2 progress paragraph refreshed in place (`126/126` incl. T217/T222 rows; `301/301` incl. T218/T220 rows; evidence tag v1.14.8). Milestone diagram, SSL/license lines, and all prior records preserved verbatim (Axiom 13).
- **navigation.yml:** header date/record lines only (`2026-12-16`, T225, v1.14.8); entries byte-identical.

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T224 3-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard` | T224 sealed `258c31dc9ce12af332528a1452375b470d617f13`; 0 paths after reset | 0 |
| SUCCESS | Preflight: T214/T201 receipts re-read; README, index front matter/metadata/v1.14.7 record/§2, navigation header complete reads; 13 spec version fields verified | counts and versions as inventoried above | 0 |
| SUCCESS | Baseline hygiene before edits: index bijection 53/53 (73 tags), dollar count 50 even, even backticks, no BOM; README no BOM, zero added-line risk (2 pre-existing odd-backtick lines untouched); navigation 39 entries | verified | 0 |
| SUCCESS | Hygiene after edits: index bijection `53/53` (73 tags) and dollar count 50 even (zero added), added lines even backticks with no tabs or dollar signs, no BOM in any scoped file; navigation header-only diff | verified | 0 |
| SUCCESS | `git diff --check`; scope audit `git status --short` | EXIT=0; exactly the 6 scoped paths (README, index, navigation, receipt, qnlang index, boot); zero `src/*` edits; boot ≤ 40 lines | 0 |

No test runs: docs-only task at the sealed T224 baseline, whose audit executed `src/qnir` 126/126 (26 binaries) and `src/qnlangc` 301/301 (41 binaries) at `862cec0`; the T224 seal itself changed no code. QnIR and QnLang remain `[PENDING]` everywhere. No `FAILURE` or `UNDECIDABLE` events.

## Frozen artifacts

All specification files, `src/*` bytes, digests, pins, and test counts unchanged; portal math content and SSL lines untouched. QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried

- Next ranked waves from the T224 queue: roadmap C6 overclaims, receipt backfill for the 31 receipt-less sealed tasks (GAP-6), dossier errata P1–P7 regeneration, `.gitattributes` reproducibility fix (GAP-7), then the GAP-1/GAP-2/GAP-5/GAP-8 small-docs wave and the Q7 remainder.
- README/index evidence will stale again as counts move; the next portal sync follows the same additive-record pattern.
