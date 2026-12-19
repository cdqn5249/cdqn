# V2-T07 — Dedicated Qnv2 CONTEXT_BOOT and OPENCODE_RUNBOOK

| Field | Value |
|---|---|
| Task | `V2-T07` |
| Status | Sealed |
| Baseline | `02747f43c09e7a6f9f4a70cdb8e25d4d7b03f5ba` (`HEAD == origin/main`) |
| Scope | Docs/logs only; add dedicated Qnv2 session boot + runbook; update index/README |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == 02747f43c09e7a6f9f4a70cdb8e25d4d7b03f5ba`, clean tree.
- Frozen Qnv1 baseline: `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` (unchanged).
- Qnv1 parity files frozen/untouched (`src/qnir` 134/134, `src/qnlangc` 348/348 as recorded at Qnv1 freeze).
- Upstream: `Qnv2/logs/index.md`, `Qnv2/logs/v2-t06-lemmas-and-m4-l1.md`, `Qnv2/README.md`, `Qnv2/LEMMAS_DES0_1.md`, `docs/logs/CONTEXT_BOOT.md` (format reference only).
- Downstream: future Qnv2 sessions / lemma-receipt tasks (`L2..L6`) use dedicated Qnv2 boot + runbook.
- DCC gate: profile `des0-ref-0` (`uncalibrated`, `alg_tag=1:sha3-384`); Qnv1 parity untouched.

## Changed artifacts (5 allowlisted files)

- Created `Qnv2/logs/CONTEXT_BOOT.md` — Qnv2 session boot (<=40 lines, UTF-8, no BOM, LF).
- Created `Qnv2/logs/OPENCODE_RUNBOOK.md` — Qnv2 workflow/runbook (keeps `docs/logs/OPENCODE_RUNBOOK.md` frozen for Qnv1).
- Created `Qnv2/logs/v2-t07-boot-and-runbook.md` — this task log.
- Edited `Qnv2/logs/index.md` — normalized V2-T06 row to sealed commit `02747f4`; appended V2-T07 row.
- Edited `Qnv2/README.md` — linked `Qnv2/logs/CONTEXT_BOOT.md` and `Qnv2/logs/OPENCODE_RUNBOOK.md` as session/agent entrypoints.

No other files touched.

## Verification

- `Qnv2/logs/CONTEXT_BOOT.md` line count: 25 (`<= 40`).
- New/edited Qnv2 log files: UTF-8, no BOM, LF-clean (verified by Python byte check).
- `git diff --check` EXIT=0 (pre-stage and staged).
- `git status -s -uall` shows only the 5 allowlisted files before commit.
- Post-push: `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `HEAD == origin/main`; `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` unchanged; `git status -s` empty.
