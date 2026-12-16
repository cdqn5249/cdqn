---
layout: page
title: QnLang T230 small-docs wave (GAP-1 bijections, GAP-2 stamps, GAP-5 parity, GAP-8 residual)
description: Docs-only wave discharging the four small documentation-consistency gaps from the T224 audit - boc and qs_history term bijections repaired by embedding at natural mentions (5 and 4 embeds, rendered text unchanged) and trimming unanchorable declarations (3), each under a new versioned record; qnir umbrella current-stamp cells refreshed to child versions; both area indexes brought to full parity (dead T92 link fixed, 5 qnir study artifacts registered); boot Seals completed with T158/T162/T165/T194; stale C7 residual sentence in the T223 receipt corrected in place; zero new glossary slugs
nav_exclude: true
---

# T230 — Small-docs wave (GAP-1, GAP-2, GAP-5, GAP-8)

- Date: 2026-12-16.
- Baseline: `8b2ff40bf64e46f5ed5e440dc0a8b0194e2267e8` (`main == origin/main`, clean; T229 `.gitattributes` fix sealed first under the standing check-last-sealing rule).
- Scope (F19 strict, docs consistency only): `docs/boc.md` (v0.4.8), `docs/qs_history.md` (v0.2.1), `docs/qnir.md` (stamp cells only), `docs/logs/qnlang/index.md`, `docs/logs/qnir/index.md`, `docs/logs/qnlang/t223-domain-spec-wave.md` (one residual sentence, GAP-8), this receipt, `docs/logs/CONTEXT_BOOT.md` (pointer lines + four missing seal pairs). Forbidden untouched: `src/*`, glossary data files, `docs/index.md`, `README.md`, every other specification. Zero new glossary slugs; no `src/*` or semantics change. **Stopped uncommitted for review.**
- BOC rationale: item 6 of the ranked remainder queue in the sealed T224 audit receipt, bundling its four remaining low-severity consistency gaps. All are documentation-integrity defects with zero coupling to predicates, charges, or committed bytes: ΔW is zero by construction.
- Preflight past-log check (anti-loop): GAP-1/2/5/8 are recorded only in the T224 audit (and, for GAP-8, against the T221 closure). No prior task repaired any of them; T225 deliberately preserved index bijection 53/53 without touching the two drifting documents. Every embed spot, stamp antecedent, unlisted file head, and missing seal was re-verified against the sealed tree before editing.

## Items closed

| # | Site | Correction |
|---|---|---|
| GAP-1a | `docs/boc.md` (0.4.7 → 0.4.8, Revision Record (v0.4.8)) | Five `term.html` includes embedded at first normative mentions with rendered text unchanged (`lineage` §1, `dcc-profile` §7 area, `receipt` §5 area, `simemp-gateway` fee rule, `boc-policy` §10 area) via `text=` attributes; `dependencies-determinism` declaration removed (no prose mention exists in the document to anchor an include; verified by full-text sweep). Bijection now 5 declared == 5 embedded. No normative sentence changes. |
| GAP-1b | `docs/qs_history.md` (0.2.0 → 0.2.1, Revision Record (v0.2.1)) | Four includes embedded at first prose mentions (`grounding-class` §2, `calendar-projection-contract` §4, `qs-history-library` + `historical-anchor-artifact` §5, all with rendered text unchanged, bold spans preserved); `qexpr`/`qm` declarations removed (both occur only inside link/code and preformatted-diagram forms that cannot carry an include without breaking the artefacts). Bijection now 41 declared == 41 embedded. Sealed §1–§2 and CANDIDATE §3–§8 statuses unchanged. |
| GAP-2 | `docs/qnir.md` repair-step table + structural prose | Current-stamp cells refreshed to the child files' live versions: semantics `8.5.2`→`8.5.5`, accounting `8.3.2`→`8.3.4`, containers (stamp added) `34.5`, calls `36.2`→`36.13`, bootstrap `37.1`→`37.4` (table cell and §9 structural sentence). Historical wave-record stamps (T111 record) preserved verbatim. The umbrella's own version (`draft.36.2`) is unchanged, so the navigation registry comment remains accurate; stamps describe sibling files, not the umbrella identity. |
| GAP-5a | `docs/logs/qnlang/index.md` T92 entry | Dead href `t92-dcc-profile-attenuation.html` corrected to `t92-dcc-profile-attenuation-spec.html` (the actual filename). |
| GAP-5b | `docs/logs/qnir/index.md` | Five previously unlisted study/proposal artifacts registered (F25 cload proposal, `qir-enc4-eval-cbor` runtime note, Step 6.3 bootstrap trade study, Step 6.3a artifact share, Step 6.3b saturation trade study), one entry line each. |
| GAP-5c | `docs/logs/CONTEXT_BOOT.md` Seals list | Four omitted in-window seal pairs inserted at their chronological positions: T158 `e888a18`, T162 `4b218b9`, T165 `442728d`, T194 `62180d5` (all resolved from `git log` subjects at preflight). Boot seals and receipt files are now in exact correspondence over the in-window range. |
| GAP-8 | `docs/logs/qnlang/t223-domain-spec-wave.md` line 51 | The stale residual sentence claiming `C7` remains open is corrected in place to the T221-closed reading (mirroring the adjacent `C9` clause), with an explicit "(corrected in place at T230 under GAP-8)" marker so the receipt's history is not silently rewritten. The live `dcc_profile.md` text was already correct; only this sentence was wrong. |

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T229 5-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard` | T229 sealed `8b2ff40bf64e46f5ed5e440dc0a8b0194e2267e8`; 0 paths after reset | 0 |
| SUCCESS | Preflight: glossary presence for all 12 drifting slugs; every embed spot read in context; stamp antecedents read; unlisted-file heads read; missing seal SHAs resolved from `git log` | all sites verified before editing | 0 |
| SUCCESS | Bijection recount after edits | `boc.md` 5 == 5, `qs_history.md` 41 == 41, `index.md` 53 == 53 (73 tags), `qnlang.md` 50, `qm.md` 35, `qs.md` 29, `qlog.md` 28, `qphy.md` 32 — all EQUAL | 0 |
| SUCCESS | Stamp sweep | live current-stamp cells all current; remaining old stamps only inside the historical T111 wave record (preserved verbatim) | 0 |
| SUCCESS | Area parity recount | `qnlang` 132 receipts / 132 links, 0 broken, 0 unlisted; `qnir` 65 / 65, 0 broken, 0 unlisted (a mid-edit anchor accident split the T184 index line; detected and repaired same-wave, verified by recount) | 0 |
| SUCCESS | Boot completeness recount | every receipt number 109–229 has a seal pair; every seal has a receipt (T230's own pair lands at its seal) | 0 |
| SUCCESS | Hygiene on added lines; `git diff --check`; scope audit | EXIT=0; exactly the 8 scoped paths; boot ≤ 40 lines; zero new glossary slugs (`docs/_data/glossary/*` untouched) | 0 |

No test runs: docs-only wave (front-matter declarations, include tags with unchanged rendered text, stamp cells, index lines, one receipt sentence); no code path, pin, charge, or digest touched, so the T224-verified counts (126/126, 301/301) are unaffected by construction. No `FAILURE` or `UNDECIDABLE` events; the T184 index-line split during editing is recorded above as detected-and-repaired, not concealed.

## Residuals carried

- Next ranked waves from the T224 queue: Q7 remainder at `qnlang.md:140` (stale `Q(batch)` consuming-operation listing), Q6a/Q6b documentation notes, then the genuinely open promotion blockers (Step 6.3b `P_gap = UNRESOLVED`, `Q(bypass)` sixteen-rule suite) which no docs wave can close.
- The three trimmed declarations (`dependencies-determinism` in `boc.md`; `qexpr`/`qm` in `qs_history.md`) remain available for re-declaration if a future task gives those documents embeddable prose mentions; the slugs themselves are unaffected.
- QnIR and QnLang remain `[PENDING]`; SIMEMP/Qphy remain CANDIDATE; no promotion claim is made.
