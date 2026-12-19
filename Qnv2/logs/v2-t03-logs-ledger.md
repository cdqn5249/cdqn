# V2-T03 — `Qnv2/logs/` Task Ledger and Log Backfill

| Field | Value |
|---|---|
| Task | `V2-T03` |
| Status | Sealed by this commit |
| Baseline | `861af62c2141847f34fc980d49665a4e164c9c3c` (`HEAD == origin/main` before task) |
| Commit subject | `docs(Qnv2): V2-T03 establish Qnv2/logs task ledger and backfill V2-T01/V2-T02 logs` |
| Scope | Docs-only task ledger; zero code, zero receipt/charter/profile edits |
| Ledger | [`index.md`](index.md) |

## Changed artifacts (5 allowlisted files)

- Created `Qnv2/logs/index.md` — chronological `Qnv2` task ledger and mandatory logging rule.
- Created `Qnv2/logs/v2-t01-des0-scaffold.md` — backfill log for `V2-T01`.
- Created `Qnv2/logs/v2-t02-des0-1-and-m1.md` — backfill log for `V2-T02`.
- Created `Qnv2/logs/v2-t03-logs-ledger.md` — this task log.
- Edited `Qnv2/README.md` — added the `Task Logs` pointer to `logs/index.md` and the mandatory per-task log rule.

No file under `src/**`, `docs/**`, `Qnv2/CHARTER_*`, `Qnv2/profiles/*`, `Qnv2/receipts/*`, or the repository root was edited. `qnv1-archive` remained at `8230484d1660f67b7ce52e2b840a0a47cf294325`.

## Established rule

Every future `Qnv2` task MUST write a task log under `Qnv2/logs/` and update `Qnv2/logs/index.md` before sealing. Logs record baseline `HEAD`, scope/allowlist, artifacts, receipt hashes and case counts, verification results, and unresolved items; they are documentation only and do not modify sealed artifacts.

## Seal checks

- `git status -s -uall` before staging listed only the 5 allowlisted files.
- `git diff --check` EXIT=0; `git diff --cached --check` EXIT=0.
- Push to `origin/main` verified; post-push comparison empty; `HEAD == origin/main`; `git status -s` empty; `qnv1-archive` unchanged at `8230484`.
