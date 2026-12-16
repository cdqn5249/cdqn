---
layout: page
title: QnLang T246 full portal and root README sync at sealed T245 baseline
description: Docs-only sync - docs/index.md v1.14.9 additive record plus section-2 evidence refresh (src/qnir 126/126 across 26 binaries, src/qnlangc 331/331 by count with the T224 full-suite audit named, T226-T245 milestones), README.md evidence and open-gap lines, navigation.yml header, boot stale-pointer repair; records the parked-blocker disposition for DIV seed support, the 16-to-32 seed-cap raise, the elision seed-mirror, and dormant claim/P_gap wiring; QnIR and QnLang remain [PENDING]
nav_exclude: true
---

# T246 — Full portal and root README sync at sealed T245 baseline

- Date: 2026-12-16.
- Baseline: `48f00587fb3a31242b47a7831d3087b038ff1365` (`main == origin/main`, clean; T245 sealed; selected at the T246 preflight as the only decidable candidate under the BOC → SIMEMP fallback).
- Scope (Tier-1 / F19 strict, docs-only): `docs/index.md` (v1.14.9), `README.md`, `docs/_data/navigation.yml` (header comments only), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer-level lines only). Forbidden untouched: `src/*`, `src/qnlangc-stage1/*`, every specification file, roadmap, glossary. Zero new glossary slugs or `term.html` includes; QnIR and QnLang remain `[PENDING]` everywhere. **Stopped uncommitted for review.**
- BOC rationale: the T246 preflight compared four candidates. C1 (DIV seed), C2 (seed-cap 16→32), and C3 (elision seed-mirror) all fail decidability as scoped (blockers below); dormant claim/P_gap wiring has no consumer and would require fabricating a required-profile set. The portal sync passes Tier-1 trivially and discharges documented stale evidence, so the SIMEMP fallback selects it.
- Preflight past-log check (anti-loop): T225 is the prior portal-sync pattern (v1.14.8 at T224); no sync has run over T225–T245. All spec version fields re-verified live before writing (qnlang draft.41, calls 36.13, semantics 8.5.5, accounting 8.3.4, containers 34.5, bootstrap 37.4, simemp 1.5.1, boc 0.4.8, dcc draft.11, qphy 1.1.6, qm 1.4.5, qs 1.3.6, qlog 1.2.4, umbrella 36.2).

## Parked-blocker disposition (from the D(T246) preflight)

| Candidate | Disposition | Evidence |
|---|---|---|
| C1 DIV seed support | **PARKED** — not feasible without redesigning the Stage-1 parser/bind format. Division exists only as `Q(div_euc)(a,b)`/`Q(mod_euc)(a,b)` call forms (qnlang §4/§5.2; infix `/` is unit-ratio only); the parser state machine has no comma lane (lexer tokenizes comma, parser never reads it) and bind is single lhs/rhs. Recorded as open in README. |
| C2 seed-cap 16→32 | **PARKED** — 39 `cap(16)` sites in pipeline plus 28 in dynemit (with 63/191/81 at 56/64/80), folds of 15 and 12 iterations, pipeline B_hat already 40980 of 42000, e2e dynemit cap 60000. Doubling doubles the unrolled blocks: B_hat caps fail outright and measured shards (C1a 109.66 s, C2b 83.46 s at T211) approach or breach the 150 s target. Requires a dedicated wave with budget recalibration first. |
| C3 elision seed-mirror | **PARKED** — T238 elides only when the kept operand is a named binding whose alias chain resolves to a literal (exactly-once bind). The one-pass seed has no constant propagation, so it cannot decide that predicate; a weaker seed condition would elide shapes Rust does not, breaking byte parity. The elision point would also be parser bind suppression, cascading parser/pipeline pins and 13 fixture digests. |
| Dormant claim/`P_gap` wiring | **PARKED** — no consumer exists; wiring requires an invocation-bound required-profile set `R` and admissible support evidence, neither of which exists. The predicates remain dormant and tested (T235/T239). |

## Changes

- **`docs/index.md`:** front matter and Document Metadata bumped to v1.14.9 / 2026-12-16; additive Revision Record (v1.14.9) after v1.14.8 grounded at `48f0058` with the live spec versions enumerated; §2 progress paragraph refreshed in place (§2 tag v1.14.9; `src/qnlangc` count qualified as 331/331 by count with the T224 full-suite audit named; T226–T245 milestones appended). `126/126` QnIR figure, `[PENDING]` text, SSL lines, milestone diagram, and all prior records preserved.
- **`README.md`:** QnLang bullet `301/301` at `258c31dc…` → `331/331` by count at `48f00587…` (T245 sealed, T224 audit named); QnLang highlight chain extended through T245 (roadmap/GAP cleanup with `.gitattributes` pins, Gate-4/5, telemetry + guidance spans, both-arms-break, bypass elision, dormant `P_gap`, SUB seed support); Stage-1 bullet adds SUB seed support; Open Alpha gaps adds DIV seed support (no comma lane) and the 16→32 seed-cap raise, notes the dormant `P_gap` predicate, and keeps key-9 emission and Stage-2 self-hosting open. QnIR bullet (126/126) and all links/tree preserved.
- **`docs/_data/navigation.yml`:** header date/record lines only (2026-12-16, T246, v1.14.9); all 39 entries unchanged and resolving; the `draft.36.2` parenthetical re-verified against `docs/qnir.md`'s own version field.
- **`docs/logs/CONTEXT_BOOT.md`:** stale line-6 pointer repaired (`5d6f99e`/uncommitted-T245 → `48f0058` sealed T245, T246 stopped), `T245 48f0058` appended to the Seals list, `t246` added to the Latest logs line.

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Preflight: HEAD/origin/status; T225 pattern; index/README/navigation/boot reads; 14 spec version fields; baseline hygiene | baseline `48f0058` clean; index 53/53 bijection, 50 dollar signs; README 0 dollar signs, 2 pre-existing odd-backtick lines | 0 |
| SUCCESS | Post-edit hygiene: index bijection and dollar count; README backticks/dollar; navigation entry count; boot line count; `git diff --check` | index 53/53, dollar 50 (zero added); README dollar 0 (zero added); navigation 39 entries; boot ≤ 40 lines; EXIT=0 | 0 |
| SUCCESS | Scope audit `git status --short` | exactly the 6 scoped paths; zero `src/*` or specification edits | 0 |

No test runs: docs-only sync at the sealed T245 baseline; the counts written are the sealed records (126/126 executed at T224, 331/331 by count with additions targeted/shard verified). No `FAILURE` or `UNDECIDABLE` events.

## Residuals carried

- C1 DIV, C2 seed-cap raise, C3 elision mirror, and dormant claim/P_gap wiring remain parked with the dispositions above; key-9 callee emission, Stage-2 self-hosting, and Step 6.3b saturation placement remain the substantive open gaps.
- README/index evidence will stale again as counts move; the next sync follows the same additive-record pattern.
- QnIR and QnLang remain `[PENDING]`; no promotion claim is made.
