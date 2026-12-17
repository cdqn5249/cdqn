---
layout: page
title: QnLang T254 portal, README, navigation sync (v1.14.11)
description: Docs-only sync of docs/index.md (v1.14.11), README.md, docs/_data/navigation.yml, and CONTEXT_BOOT to sealed T253 baseline 7d132a6 (335/335 QnLang, 126/126 QnIR)
nav_exclude: true
---

# T254 — portal / README / navigation sync (v1.14.11)

- Date: 2026-12-17.
- Baseline: `7d132a6b5fcf3e9c668ce3f923e8a9b02041aec7` (`main == origin/main`, clean; T253 sealed).
- Scope (F19 strict, docs-only): `docs/index.md`, `README.md`, `docs/_data/navigation.yml`, `docs/logs/CONTEXT_BOOT.md`, this receipt, `docs/logs/qnlang/index.md`. Forbidden untouched: `src/*`, canonical/candidate specs (`docs/*.md` specs), `docs/AiReviews/*`, glossary.
- Status: **stopped uncommitted for review** (no T254 commit).

## Changes

- `docs/index.md`: bumped to v1.14.11 (2026-12-17); added additive Revision Record (v1.14.11) citing sealed T251-T253 baseline (`7d132a6`, T252 `5ed5098`); refreshed §2 / Milestone 2 evidence to QnIR 126/126 (84/84 corpus, frozen digests unchanged; T252 eval_cbor record-hashing/SHA/store_enc optimization, E/trace/fixtures unchanged) and QnLang 335/335 executed (0 ignored, 0 dropped, full §4.1 sequential at T253); recorded pipeline cap(24) 22-byte/24-code stream budget (pipeline LF `15df1108...`, B_hat 64218 <= 65000, e2e <= 74000) and test debug-symbol trim (`debug = 0`, ~3 GB reclaimed).
- `README.md`: synced QnLang evidence to 335/335 @ `7d132a6` / T253 (cap24, B_hat 64218); noted QnIR 126/126 @ `5ed5098` / T252 (lossless eval_cbor record-hashing/SHA/store_enc optimization); kept DIV seed support, key-9 emission, cap(32) Phase 2b, and Stage-2 self-hosting open; `[PENDING]` intact.
- `docs/_data/navigation.yml`: header comment only (2026-12-17 / T254 / v1.14.11); 39 slugs unchanged.
- `docs/logs/CONTEXT_BOOT.md`: refreshed to sealed T253 `7d132a6`, T254 pending review; <= 40 lines.

## Hygiene

- `docs/index.md`: terms_used 53 / distinct 53, include tags 73 / distinct 53 (bijection preserved); `$` count 50; no new glossary slugs.
- `README.md`: no BOM, `$`=0.
- `docs/_data/navigation.yml`: 39 slugs valid/unchanged.
- `CONTEXT_BOOT.md`: UTF-8, no BOM, 37 lines.
- `git diff --check` EXIT=0. No `src/*` edits. QnIR and QnLang remain `[PENDING]`.
