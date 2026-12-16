---
layout: page
title: QnLang T173 trim Dossier v0.8 to ~214k tokens and strip PDF headers/footers (backfill receipt)
description: Retrospective backfill receipt (T227) for sealed T173 - commit 48cdb6249 of 2026-12-13; reconstructed from git history and CONTEXT_BOOT.md; no contemporaneous run record exists and none is claimed
nav_exclude: true
---

# T173 — trim Dossier v0.8 to ~214k tokens and strip PDF headers/footers (backfill receipt)

- Date: 2026-12-13 (sealed); backfilled 2026-12-16 by T227.
- Sealed commit: `48cdb62492acca0c8f552670fc3a09a1a192380a` — `docs(T173): trim Dossier v0.8 to ~214k tokens and strip PDF headers/footers`
- Baseline (parent): `e3d06563fd1b6ed33187845ce82c15dffcab5853`
- Diffstat: 3 files changed, 46 insertions(+), 765 deletions(-)
- Area: `docs/logs/qnlang/` (assigned at backfill by changed-path subsystem; see the T227 receipt for the rule).

## Retrospective scope note

This is a backfill receipt. The original task was sealed before the per-task receipt discipline recorded in `CONTEXT_BOOT.md` was consistently applied, and no contemporaneous receipt exists for it. This file was reconstructed at T227 from the sealed commit `git` metadata above and the boot baseline history; every path, date, and count below is taken from that commit. It claims no test run, gate event, shard timing, or verification outcome beyond what the sealed diff itself contains.

## Changed paths (from the sealed diff)

- `docs/AiReviews/AiReviewQnIRv0.8_Dossier_Proposal.md` (+45/-764)
- `docs/AiReviews/AiReviewQnIRv0.8_Dossier_Proposal.pdf` (binary)
- `docs/logs/CONTEXT_BOOT.md` (+1/-1)

## Recorded outcome

Trim Dossier v0.8 to ~214k tokens and strip PDF headers/footers. Every changed path is a documentation file (verified from the sealed diff at T227); no `src/*` path changed, so this commit changed no test count, pin, or digest by construction. Contemporaneous counts and gate outcomes for this task are not restated here, because no contemporaneous record of them exists in the log tree; current-HEAD counts were re-verified at T224 and are recorded there and in `CONTEXT_BOOT.md`.

## Non-claims

- No contemporaneous verification events are asserted for T173.
- QnIR and QnLang remain `[PENDING]`; this backfill changes no specification, source, glossary, portal, or README content.
