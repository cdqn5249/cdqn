---
layout: page
title: QnLang T201 dedicated portal sync (index.md v1.14.6)
description: Additive portal sync following the v1.14.3/v1.14.5 pattern - v1.14.6 Revision Record, section-2 implementation-evidence refresh to sealed T200 state (src/qnir 116/116, src/qnlangc 245/245), navigation.yml header refresh; QnIR and QnLang remain [PENDING], bijection 53/53 preserved
nav_exclude: true
---

# T201 — Dedicated portal sync (`docs/index.md` v1.14.6)

- Date: 2026-12-14.
- Baseline: `631b6e575cd06ec6e84b4c8652a25a8658444698` (`main == origin/main`, clean; T200 sealed).
- Scope (Tier-1 / F19 strict): `docs/index.md`, `docs/_data/navigation.yml` (header comments only — entries carry no version fields and coverage was already complete), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/*`, `docs/simemp.md`, `docs/boc.md`, `docs/qnlang.md`, `docs/qnir*.md`, `docs/qphy.md`, `docs/qm.md`, `docs/qs.md`, `docs/qlog.md`, `docs/dcc_profile.md` (listed: `qm`/`qs`/`qlog` read for front matter only), `docs/_data/glossary*`, `docs/index.md` governance (`[PENDING]` statuses byte-preserved). Zero new glossary slugs or term includes. **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): `docs/index.md` complete (v1.14.5 state, T141-era records v1.14.3/v1.14.4/v1.14.5 as the sync pattern), `docs/_data/navigation.yml` complete (39 slugs, coverage = every on-disk spec), front matter of all 32 referenced specs, T141 precedent as recorded in index.md v1.14.3 + CONTEXT_BOOT (no standalone t141 receipt exists; index records are the receipt of that wave).

## Changes

- **`docs/index.md` → v1.14.6** (front matter + Document Metadata bumped to 2026-12-14), following the established additive pattern exactly:
  - New **Revision Record (v1.14.6)** after v1.14.5, sourced to the T171–T200 sealed baseline at `631b6e5` with the intervening specification syncs (`qnlang` draft.20, `qnir_calls` draft.36.10, `simemp` v1.5.0, `boc` v0.4.6, `dcc_profile` draft.8, `qphy` v1.1.4 — all read live from front matter, none edited here).
  - **§2 progress paragraph refreshed in place** (the only in-place correction, per the v1.14.3–v1.14.5 pattern): Rust artifact `84/84` → `116/116` tests; QnLang `181/181` → `245/245` tests; added verified evidence clauses — exact `F_max` peak-liveness parity (T192) + maximal-prefix in-DP folding (T181/T180), intra-frame container edge transfer (T188), tuple frame-boundary binding with packed multi-returns (T199), path-sensitive affine gating (T182), `Q(2:if)`/`Q(match)` block/scalar arms (T195), `Q(break)` (T198), `rtag = 3` tuple call signatures (T200), EBNF stub repair (T194), Stage-2 fail-closed hardening (T193), exact per-callee `F_max` on the emission path (T192). Digests (`E = 5a438424…15da`, K/C/B/F27/F6) restated unchanged; lossless T166 memoization sentence kept. Milestone diagram, `[PENDING]` statuses, all prior records, and all math content preserved verbatim.
- **`docs/_data/navigation.yml`** — header comments only: Updated line refreshed to 2026-12-14 / T201 (entries unchanged: coverage audit showed all 39 slugs already cover every on-disk spec, and entries carry no version fields to sync), and the stale Wave-records pointer corrected `v0.3.0-draft.13` → `v0.3.0-draft.36.2` (live `qnir.md` front-matter version).
- **Governance untouched:** QnIR `[PENDING]` and QnLang `[PENDING]` in the Status line, Document Metadata, milestone diagram, and §2 closing sentence are byte-preserved; no promotion language added anywhere.

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Baseline verify `631b6e5` clean + front-matter inventory of all 32 referenced specs + baseline hygiene (bijection 53/53, backticks 396 even, `$` 50 even, no BOM) | complete | 0 |
| SUCCESS | Navigation coverage audit (on-disk `docs/*.md` stems vs nav slugs) | complete coverage: zero on-disk specs missing; 39 unique slugs | 0 |
| SUCCESS | Post-edit hygiene script on `docs/index.md` | bijection **53/53** (73 tags), backticks 470 even, `$` 50 even (unchanged count — additions carry no dollar signs, MathJax pairing intact), no BOM, 370 lines | 0 |
| SUCCESS | Navigation structural check (every non-comment line matches the `- key: "value"` grammar; PyYAML unavailable in this env, comment-only diff) | 0 malformed lines; 39 unique slugs | 0 |
| SUCCESS | `git diff --check` | EXIT=0 | 0 |
| SUCCESS | Scope audit (`git status --porcelain` + diff stat) | only the 5 allowed paths; forbidden set (`src/*`, spec files, glossary) diff-quiet | 0 |

No `FAILURE`/`UNDECIDABLE` events. No tests were run or needed (docs-only sync; counts restated from sealed receipts T197–T200 and CONTEXT_BOOT, cross-checked against live front matter).

## Frozen artifacts

All prior index records (v1.13.0–v1.14.5), the milestone diagram, standing-queue/adversarial sections, SSL scaling-threshold enumeration (amounts remain dollar-sign-free for the MathJax pipeline), and navigation entries are byte-preserved. `terms_used` unchanged at 53 with distinct include ids == 53. QnIR `[PENDING]`, QnLang `[PENDING]`.

## Residuals carried

- Front-matter-only sync discipline: spec *body* claims inside index.md's historical records (e.g. the v1.13.0 integration inventory quoting `simemp v1.3.0`) are preserved as history per Axiom 13, exactly as in prior sync waves; only the §2 evidence paragraph and the new record carry current state.
- Navigation entries intentionally carry no version fields (menu metadata only); version currency lives in each spec's own front matter and is now correctly mirrored in the portal §2 text.
