---
layout: page
title: QnLang T214 full portal and root README sync at sealed T213 baseline
description: Docs-only sync of README.md, docs/index.md (v1.14.7 additive record plus section-2 evidence refresh), and navigation.yml header to the sealed T213 baseline (src/qnir 120/120, src/qnlangc 290/290, 0..255 literals, telemetry and LoopExit rows); QnIR and QnLang remain [PENDING]; zero src edits
nav_exclude: true
---

# T214 — full portal and root README sync at sealed T213 baseline

- Date: 2026-12-15.
- Baseline: `5410d817fdb776f8339784ad28dfde623c17fa97` (`main == origin/main`, clean; T213 sealed).
- Scope (Tier-1 / F19 strict, docs-only): `README.md` (repo root), `docs/index.md` (v1.14.7), `docs/_data/navigation.yml` (header comments only), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/*`, `docs/simemp.md`, `docs/boc.md`, `docs/qnlang.md`, `docs/qnir*.md`, `docs/dcc_profile.md`, `docs/qphy.md`, `docs/qm.md`, `docs/qs.md`, `docs/qlog.md`, `docs/_data/glossary*`. Zero new glossary slugs or `term.html` includes; QnIR and QnLang remain `[PENDING]` everywhere. **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): D(T213) preflight inventory (README/index/navigation staleness list); T201 portal-sync pattern (v1.14.6 additive record + in-place §2 evidence refresh, navigation header date bump).

## Inventory found (pre-edit, verified by complete reads)

- **README.md:** QnIR count `84/84` Rust tests (actual 120/120; corpus 84/84 correct); QnLang `181/181` at stale baseline `b175d528…` with monolithic `384.63 s` (actual 290/290 at `5410d81`, shard-run); compiler highlights ending at T164; seed literals `0..99` / `-Q(42)`; open-gaps line still listing wider literals.
- **docs/index.md:** latest record v1.14.6 (T171–T200 baseline `631b6e5`); §2 evidence `src/qnir` 116/116, `src/qnlangc` 245/245, `0..99` literals. `[PENDING]` correctly retained throughout; document-metadata/front-matter at v1.14.6 / 2026-12-14.
- **navigation.yml:** all 39 entries resolve (no broken targets; `qnir_goldens` intentionally links the GitHub blob); only the header date/record reference was stale. The `(currently v0.3.0-draft.36.2)` parenthetical was verified still accurate against `docs/qnir.md` front matter and left unchanged.
- **Spec front-matter verified live:** simemp 1.5.0, boc 0.4.6, qphy 1.1.4, dcc_profile draft.9, qnlang draft.31, qnir_calls draft.36.11, qnir_semantics draft.8.5.4, qnir_containers draft.34.4, qm 1.4.4, qs 1.3.5, qlog 1.2.3 — all as expected.

## Changes

- **README.md:** QnIR bullet updated to `120/120` Rust tests with T188/T197/T199/T202 features (corpus 84/84 and frozen digests unchanged); QnLang bullet updated to `290/290` at sealed `5410d817…` under §4.1 balanced shards (stale monolithic figure removed) with T195–T211 highlights appended (structured control, break, tuple sigs, `--check` parity, fail-closed guards, bypass/may_emit/drop/AST gates, `--verbose` telemetry, LoopExit); Stage-1 bullet updated to `0..255` literals with `>255` sentinel and fail-closed hardening; open-gaps line updated (wider literals landed T212; key-9 seed emission and Stage-2 self-hosting remain open). Status paragraph, doc map, tree, and links unchanged; `[PENDING]` retained.
- **docs/index.md:** front matter and Document Metadata bumped to v1.14.7 / 2026-12-15; additive Revision Record (v1.14.7) after v1.14.6 (source baseline `5410d81`, spec versions enumerated, change table with provenance T201–T213 seals); §2 progress paragraph refreshed in place (`120/120` incl. T202 O(1) `key_bnd`; `290/290` incl. T203/T207–T213 rows; `0..255` literals; dynemit wide-literal closure). Milestone diagram, SSL/license lines, and all prior records preserved verbatim; zero accidental dollar-sign changes (hygiene below).
- **navigation.yml:** header date/record lines only (`2026-12-15`, T214, v1.14.7); entries byte-identical.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `5410d81` clean; complete reads (README, index, navigation, 11 spec front matters) | complete | 0 | — |
| SUCCESS | Baseline hygiene before edits: index 73 includes / 53 distinct, dollar count 50 even, even backticks, no BOM; README even backticks, no BOM/LF | verified | 0 | — |
| SUCCESS | Hygiene after edits: index bijection `53/53` (73 tags), dollar count 50 even (zero added), even backticks, no BOM; README even backticks, no BOM; navigation YAML parses, 39 entries resolve, zero broken targets | verified | 0 | — |
| SUCCESS | `git diff --check`; zero `src/*` edits (diff restricted to the 6 scoped paths); boot ≤ 40 lines | EXIT=0 | 0 | — |

No `FAILURE` events and no test runs (docs-only task; no `src/` or spec-semantics change). QnIR and QnLang remain `[PENDING]` everywhere.

## Frozen artifacts

All specification files, `src/*` bytes, digests, pins, and test counts unchanged; portal math content and SSL lines untouched. QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried

- G4 `PROMOTE` textual witness, G5 dead proof exemption, `Qchem` gaps (carried).
- README/index evidence will stale again as counts move; the next portal sync follows the same additive-record pattern.
