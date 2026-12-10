---
layout: page
title: QnIR T151 qnir_calls draft.36.5 status sync to T149/T150 evidence
description: Additive revision record and §8.2.1/§8.7 status updates recording the rtag=2 linear container convention as implemented in candidate code (QnIR [PENDING] retained)
nav_exclude: true
---

# T151 — `qnir_calls` draft.36.5 status sync to T149/T150 evidence

- Date: 2026-12-10.
- Baseline: `5818d26f739d01025c7b7c4b898da865f3737188` (`main == origin/main`, clean; T150 sealed).
- Scope (F19 QnIR docs-only): `docs/qnir_calls.md`, this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/*`, no other spec.
- Pre-read (incl. §2 lineage lookup): `qnir_calls.md` draft.36.4 (§8.2.1, §8.7, draft.36.3/36.4 records); `t149` receipt (implementation evidence: `src/qnir` 84/84, corpus/digests bit-identical); `t150` receipt (QnLang wiring: `src/qnlangc` 157/157); qnir index + `CONTEXT_BOOT.md`.

## Change (`docs/qnir_calls.md`, draft.36.4 -> draft.36.5)

- **Revision Record (v0.3.0-draft.36.5)** appended after the draft.36.4 record; front matter bumped to `0.3.0-draft.36.5` (`updated: 2026-12-10` unchanged). All prior text preserved verbatim.
- **§8.2.1 implementation-status paragraph** appended at the subsection end: the `rtag = 2` convention is implemented identically in both QnIR artifacts (T149) and wired in QnLang (T150); the intro's specified-but-not-implemented framing and the heading's `[PENDING]` implementation note are superseded for the current context by this paragraph (baseline text stands). Promotion remains `[PENDING]` (candidate code, not canon).
- **§8.7 register:** one additive bullet recording the convention IMPLEMENTED in candidate code (T149 `84/84` + `84/84`, corpus/digests bit-identical; T150 `157/157`); the draft.36.4 QUEUED bullet is preserved as history.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | baseline verify + pre-read (§8.2.1/§8.7 current text, t149/t150 receipts) | complete | 0 | not timed |
| SUCCESS | script check: include-tag delta, `$` delta/total, backtick balance, boot lines/BOM/UTF-8 | include delta 0 (3 pre-existing committed includes unchanged), `$` 0->0, backticks even, boot 37 lines no-BOM UTF-8 | 0 | <5 s |
| SUCCESS | `git diff --check` + scope | EXIT=0; only `qnir_calls.md` + boot edited pre-seal | 0 | not timed |
| SUCCESS | commit `docs(T151): sync qnir_calls draft.36.5 status to T149/T150 evidence`, push, fetch, `diff -w` empty, `reset --hard origin/main` | `HEAD == origin/main` clean | 0 | not timed |

No `FAILURE` or `UNDECIDABLE` events. No cargo test (docs-only; no code changed).

## Frozen artifacts

No spec text beyond the additive records/status above changed; `K1`–`K6`, digests, and corpus references untouched. QnIR `[PENDING]`, QnLang `[PENDING]`. Sealed by the T151 commit recorded in `git log` (no self-hash amend).
