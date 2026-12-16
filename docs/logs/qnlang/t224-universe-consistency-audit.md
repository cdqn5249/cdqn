---
layout: page
title: QnLang T224 universe consistency audit (design, logs, implementation)
description: Read-only audit of the Qn documentation universe and both implementation suites - specification/version/link/glossary/bijection consistency, receipt and seal coverage, portal currency, and executed test verification, closing with a designed-versus-implemented-versus-pending matrix and a ranked remaining-work queue; no specification, source, or glossary edit is made
nav_exclude: true
---

# T224 — Universe consistency audit: design, logs, implementation

- Date: 2026-12-16.
- Baseline: `862cec079ebe5b80ff8950bd29c14bce445dfcb7` (`main == origin/main`, clean; T223 sealed first under the standing check-last-sealing rule).
- Scope: docs-only. Paths: this receipt, `docs/logs/qnlang/index.md` (one entry), `docs/logs/CONTEXT_BOOT.md` (pointer-level lines only). Forbidden untouched: `src/*`, `src/qnlangc-stage1/*`, every specification file, `docs/_data/*`, `docs/index.md`, `README.md`. **Stopped uncommitted for review.**
- BOC rationale: the request is an audit, not an implementation wave, so ΔW is zero by construction — no predicate, charge, coefficient, or committed byte is proposed. Findings are recorded with severity and a ranked queue; nothing is repaired in place, because repairing any one of them would put an unranked text edit into the audit's path set.
- Preflight past-log check (anti-loop): `docs/logs/qnlang/index.md`, `docs/logs/qnir/index.md`, and the sealed T216–T223 receipts contain no prior universe audit. T216 is a review triage (item matrix only), T219–T223 are per-group repair waves over named items, and T141/T201/T214 are portal syncs. The audit therefore duplicates no sealed task; it re-verifies their claims against the tree.

## 1. Method

| Dimension | Instrument |
|---|---|
| Front matter, version, date, metadata-table agreement | scripted parse of all 36 `docs/*.md` |
| Relative link integrity and navigation registry | scripted `.md`/`.html` target resolution; `navigation.yml` entry count |
| Glossary resolution and unused slugs | 4 `docs/_data/glossary/*.yml` files vs every `term.html include` id |
| Per-document term bijection | `terms_used` front matter vs distinct `term.html` ids, all declaring docs |
| Area-index parity | index links vs receipt files, both areas |
| Task-number continuity | filename T-numbers, duplicates, range |
| Seal truth | every `T<n>` + SHA pair in `CONTEXT_BOOT.md` resolved with `git cat-file` and subject-matched |
| Receipt baseline truth | every `Baseline:` SHA in `docs/logs/**/*.md` resolved with `git cat-file` |
| Portal currency | `docs/index.md` and `README.md` counts and version list vs the actual files |
| Umbrella stamp currency | `docs/qnir.md` repair-step table vs each file's `version:` field |
| Code hygiene | `TODO`/`FIXME`/`unimplemented!`/`todo!` scan over `src/*` |
| Suite truth | `cargo test --quiet` in `src/qnir` and `src/qnlangc`, counts from `test result:` lines |
| Reproducibility | clean-checkout suite run without the manual line-ending protocol |

## 2. Design consistency

Passing checks, all verified on the sealed tree:

- All 36 root specification files carry front matter; the `version:` field agrees with the metadata table row in every file; no receipt or document carries a future date.
- Zero broken relative `.md` links across `docs/`; `docs/_data/navigation.yml` carries 39 entries and resolves.
- 93 distinct glossary slugs across the four data files; every `term.html include` id resolves to a slug; zero unused slugs.
- 30 of the 32 documents that declare `terms_used` satisfy declared == embedded exactly, including `docs/index.md` at 53 declared / 73 includes / 53 distinct.
- No document claims promotion: QnIR and QnLang remain `[PENDING]`, SIMEMP/Qphy remain CANDIDATE, and the glossary carries no promotion language.
- No `TODO`, `FIXME`, `unimplemented!`, or `todo!` in `src/*`.

Findings, all docs-side and none safety-critical:

| # | Severity | Finding | Evidence |
|---|---|---|---|
| GAP-1 | informational | Two documents declare glossary terms they never embed, so their internal bijection fails while the enforced `docs/index.md` gate still passes: `boc.md` declares 6 (`boc-policy`, `dcc-profile`, `dependencies-determinism`, `lineage`, `receipt`, `simemp-gateway`) with 0 includes, and `qs_history.md` declares 43 but embeds 37 distinct, missing `calendar-projection-contract`, `grounding-class`, `historical-anchor-artifact`, `qexpr`, `qm`, `qs-history-library`; 16 slugs are embedded more than once. | scripted bijection over `docs/*.md` |
| GAP-2 | low | The `docs/qnir.md` repair-step table is stale against every extension file it indexes: semantics `8.5.2` vs `8.5.5`, accounting `8.3.2` vs `8.3.4`, calls `36.2` vs `36.13`, containers `33` vs `34.5`, bootstrap `37.1` vs `37.4`. The child files are correct; the umbrella index lags by many sealed waves. | `qnir.md:165-171` vs `version:` fields |
| GAP-3 | medium | Portal drift: `docs/index.md` v1.14.7 and root `README.md` both claim `src/qnir` `120/120` and `src/qnlangc` `290/290`, while the measured suites are `126/126` and `301/301`; the index "specification versions in force" sentence is stale on all 11 listed artifacts (qnlang draft.31, calls 36.11, semantics 8.5.4, containers 34.4, simemp 1.5.0, boc 0.4.6, dcc draft.9, qphy 1.1.4, qm 1.4.4, qs 1.3.5, qlog 1.2.3). T214 performed a full sync at T213 and no sync has run since, so the lag is 10 tasks, not an isolated typo. | `index.md:170`, `index.md:174`, `index.md:250`, `README.md:85`, `README.md:88` |
| GAP-4 | cosmetic | Three receipt path references point at paths that do not exist: `docs/navigation.yml` (the file is `docs/_data/navigation.yml`, cited by `t196-two-layer-duration-contract.md`) and bare `src/gates.rs` / `src/lower.rs` (qnlangc-relative paths cited by `t56`, `t54`, `t60`). | scripted existence check over backticked paths in receipts |

## 3. Logs and task records

Verified:

- At audit baseline 159 receipt files existed across the two areas (96 `qnlang`, 63 `qnir`), plus the two indexes, `CONTEXT_BOOT.md`, `OPENCODE_RUNBOOK.md`, and the roadmap. The 125 pre-audit distinct T-numbers span T33–T223 with no two receipts claiming the same number; this receipt is T224.
- All 105 `T<n>` + SHA seal pairs in `CONTEXT_BOOT.md` resolve to real commits, and every commit subject carries its own task number.
- All 79 receipts that cite a `Baseline:` SHA resolve to a real commit.
- No receipt or document carries a date after 2026-12-16.

Findings:

| # | Severity | Finding | Evidence |
|---|---|---|---|
| GAP-5 | low | Index parity is broken in three places. The `qnlang` index has 96 links for 96 receipts but the T92 entry points at `t92-dcc-profile-attenuation.html` while the file is `t92-dcc-profile-attenuation-spec.md`, so the link is dead and the receipt is unlisted. The `qnir` index has 58 links for 63 receipts and never lists `f25-cload-fallback-trip-ceiling-proposal.md`, `qir-enc4-eval-cbor-runtime.md`, `step6-3-bootstrap-trade-study.md`, `step6-3a-bootstrap-artifact-share.md`, `step6-3b-saturation-trade-study.md`. The boot Seals list omits four in-window tasks whose receipts do exist (T158, T162, T165, T194), so boot and log tree disagree in both directions. | scripted link/file set difference; seal-list set difference |
| GAP-6 | medium | 31 tasks sealed in `CONTEXT_BOOT.md` have no receipt file: T109, T110, T113, T116, T119, T122, T130, T131, T135, T136, T141, T143, T146, T152, T153, T156, T157, T159, T163, T167, T170, T171, T172, T173, T174, T175, T178, T183, T184, T185, T186. This is a receipt-document gap, not a fabrication gap: all 31 commits exist, are reachable, and carry their task number in the subject. Boot line 3 nevertheless requires a receipt log per task, and the missing receipts include the T130/T135 runbook calibrations and the T141 portal sync that later waves cite. | `git log` subject check for every seal |
| GAP-8 | low | One sealed receipt carries a stale residual against its own success: `t223` line 51 states that `C7` (DCC `calibrated = false` bypass wording) "remains", while `t221` closed `C7` in `dcc_profile.md` draft.10 and its §4 now scopes `false` to `Q(reuse)` and `T_phys` only. The live text is correct; only the residual sentence is wrong. | `t223-domain-spec-wave.md:51` vs `t221-profile-boc-text-alignment.md:26` and `dcc_profile.md:53` |

Not defects, recorded so a later reader does not re-open them: 51 receipt numbers fall outside the boot seal window, and the breakdown is benign — 46 are pre-T109 historical receipts (earliest T33) and five are in-window tasks (T158, T162, T165, T194, T223) that boot records in its prose but not in its Seals list, where only T223's pair is repaired by this receipt. The five unlisted `qnir` receipts are unnumbered study or proposal artifacts rather than task receipts, and Q1-Q4/Q6 in the index are trigger-gated governance entries awaiting their named triggers, not unfinished repairs.

## 4. Implementation verification

Both suites were executed in this audit, not inferred from receipts.

| Suite | Binaries | Result | Exit | Notes |
|---|---:|---|---:|---|
| `src/qnir` | 26 | 126 passed, 0 failed, 0 ignored | 0 | matches the sealed `126/126` claim exactly |
| `src/qnlangc` | 41 | 301 passed, 0 failed, 0 ignored | 0 | matches the claimed count; wall time 638.9 s |

The `qnlangc` figure needs one qualification. It was obtained as a single monolithic run because the audit needed one verified total, and 638.9 s is above every rung of the Duration Alarm Ladder (`150` WARN, `240` recalibration candidate, `300` UNDECIDABLE as a gate event). The pass/fail outcome is definitive (`EXIT=0`, 301 passed, 0 failed), but the run is an audit datapoint only: the §4.1-compliant gate remains the sharded runs recorded in the T206–T223 receipts, and no shard-compliant claim is made here.

Reproducibility finding:

| # | Severity | Finding | Evidence |
|---|---|---|---|
| GAP-7 | medium | A plain Windows checkout cannot pass the suite. With `core.autocrlf=true` and no `.gitattributes`, the lexer/parser/emit pins are LF digests while the checkout materializes CRLF, so 17 binaries abort at the pin assertion with `E_DIGEST_MISMATCH` (112 passed, 14 failed on the failing run, remainder of those binaries not executed). The required state is mixed by design: `lexer.qnl` `b768079d`, `parser.qnl` `98c4b622`, `emit.qnl` `c988dd14` must be LF, while `types.qnl` must keep its raw CRLF digest `be1e5d89`. `OPENCODE_RUNBOOK.md:76` documents the manual normalization-and-restore protocol, so this is an unautomated deployment step rather than an undocumented one. | clean-checkout run vs protocol run; `src/qnlangc/tests/stage1_emit.rs` pins |

Concrete remedy for a later task: add `.gitattributes` with `text eol=lf` for the three LF-pinned seeds and `text eol=crlf` for `types.qnl`. Blobs stay LF in the repository, and the checkout then materializes exactly the bytes each pin expects, removing the manual step without touching a pin.

Stage-1 handling in this audit: the three LF-pinned seeds were normalized on disk, the suite was run, and the four seeds were restored byte-exact (`4ebe4c77`, `193b62ce`, `eeec0b1c`, `be1e5d89`), leaving zero dirty paths before the receipt was written.

## 5. Designed, implemented, and checked

| Group | Design | Code | State after this audit |
|---|---|---|---|
| QnIR R1–R3/R5–R12 + recursive rtag=3 validation (T217) | sealed text | Rust + Python | verified: `src/qnir` 126/126 |
| QnIR R4 folded call charge (T222) | sealed text | both artifacts | verified: 126/126, reserve alignment in place |
| Duration contract C1/C2/C3a/C3b/D2 (T219) | SIMEMP 1.5.1, Qphy 1.1.6 | docs-only, no runtime enforcement by design | text present and self-consistent |
| Affine/tuple/grammar Q1a–Q1c/Q2/Q3 (T220) | qnlang draft.33 | gates enforce | verified: 301/301 |
| Profile/BOC text C4/C5/C7/C8/C9 (T221) | dcc draft.10, boc 0.4.7 | code already topical | closed; only GAP-8's stale residual misstates it |
| Domain wave D1/D3–D12 (T223) | qm 1.4.5, qs 1.3.6, qlog 1.2.4, qphy 1.1.6 | docs-only | closed |
| DCC telemetry composition (`max` with unset) | spec-only by decision | not implemented | open by design, conservative any-unset reading |
| Step 6.3b saturation | `P_gap = UNRESOLVED` | core enumeration only | open, the oldest live gap |
| `Q(bypass)` sixteen-rule suite | specified `[PENDING]` in `qexpr.md` | deliberately unapplied | open, Layer-3 owned |
| Roadmap C6 overclaims | proposal text | non-normative doc | open, claims C3 `ImplicitDeps = 0`, an untestable Alpha gate, and inverted Step 6.3/6.4 calibration |
| Dossier errata P1–P7 | proposal regeneration | docs-only | open; P1 includes the Python `get_key` linear scan and the Gate-5 `proof` residual |
| Q6a Gate-4 `PROMOTE` textual witness | noted | `gates.rs` substring test | open but fail-closed; prerequisite before any root lowering |
| Q6b Gate-5 dead `proof` exemption | noted | no `proof` contract item exists | open but benign; fails closed |
| Q7 stale `Q(batch)` | partly superseded at draft.32 | not applicable | narrowed, not closed: draft.33 line 140 still lists `Q(batch)` as a consuming operation although no such production exists |
| Both-arms-break narrowing | documented conservative rejection | gates | open residual, recorded behavior |
| Container inside tuple values | call-boundary rejection | opaque handle representation | open residual, gate-rejected today |
| Governance Q1–Q4/Q6 | six trigger-gated entries | not applicable | banked, not owed (Q5 discharged) |

## 6. Remaining work queue

Ranked by severity times coupling, with the audit's own findings placed against the open design items:

1. **GAP-3 portal sync** — the only finding a reader can act on wrongly today: the portal understates verified test counts by 6 and 11 and lists 11 superseded versions. Docs-only, dedicated portal-sync task per F19, with the bijection and `[PENDING]` gates preserved.
2. **C6 roadmap overclaims** — the remaining normative-adjacent text defect; non-normative but it asserts an equality (`ImplicitDeps = 0`) the receipts do not support.
3. **GAP-6 receipt backfill** — 31 sealed tasks without receipts, worst in the T130/T135/T141 cluster that later waves cite as authority.
4. **P1–P7 dossier errata regeneration** — proposal-only regeneration, no in-place edit of the sealed dossier.
5. **GAP-7 `.gitattributes` reproducibility fix** — one file plus a runbook line; removes a manual step that currently gates every fresh checkout.
6. **GAP-2, GAP-1, GAP-5, GAP-8** — umbrella stamps, two bijections, index parity, one stale residual; all small and shareable in one docs-only wave.
7. **Q7 remainder** — delete or supersede the `Q(batch)` entry at `qnlang.md:140` in the next qnlang revision.
8. **Q6a/Q6b** — record the `§6.2` note and keep both fail-closed behaviors; no code change is safe before root lowering exists.
9. **Step 6.3b `P_gap`** and the **`Q(bypass)` sixteen-rule suite** — both remain genuinely open and are the two items that block a promotion argument; neither is touched by any docs wave.

## 7. Residuals and non-claims

- No specification text, source file, glossary entry, portal, or README was edited. Every finding is reported here for a ranked wave; none is silently repaired.
- No promotion is claimed. QnIR and QnLang remain `[PENDING]`; SIMEMP and Qphy remain CANDIDATE.
- The corpus claims (`84/84`, `E = 5a438424...15da`, trace root `369ada2b...5866`) and the K/C/B/F27/F6 digests are frozen by the sealed T222 receipt and were not re-run; the `qnir` suite regenerates and checks its own fixtures.
- The 31 missing receipts are the largest gap between what the boot file asserts and what the log tree contains, and GAP-7 is the only finding that affects an external reader's ability to reproduce a green suite from a clean clone. Both are recorded as work, not as failures of any sealed result: every sealed count re-measured in this audit matched its receipt.
- Next after this audit: the GAP-3 portal sync, then C6, then the receipt backfill.
