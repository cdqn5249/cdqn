# Qnv2 Task Ledger

This ledger tracks `Qnv2` work by task. Each task owns one immutable log receipt under `Qnv2/logs/` and one row in the chronological table below.

## Mandatory logging rule

Every future `Qnv2` task MUST write a task log under `Qnv2/logs/` and update this index **before sealing** (commit/push). A task log records its baseline `HEAD`, scope/allowlist, created or edited artifacts, receipt hashes and test counts, verification results, and unresolved items. Sealed logs and receipts are not rewritten under Axiom 13; corrections or follow-ups are new versioned artifacts.

Logs are documentation only. They add no source code, build files, runtime binaries, glossary slugs, or `{% include term.html %}` tags, and they do not modify sealed charters, profiles, or receipts.

## Chronological index

| Task | Commit | Scope | Status | Receipt / Artifact |
|---|---|---|---|---|
| `V2-T01` | `c4e675c814eb3030b5f6b3e2d7e2060a1906e556` | Scaffold `des0` v0.1 charter, `des0-ref-0` baseline profile, M0 receipt, community receipt guide, and `docs/v2/` portal | Sealed | [`v2-t01-des0-scaffold.md`](v2-t01-des0-scaffold.md) |
| `V2-T02` | `861af62c2141847f34fc980d49665a4e164c9c3c` | Persist `des0.1` (`des0-math-1`) charter, M1 canonical receipt, M1 empirical addendum, `Qcc`/`alg_tag` split, and `docs/v2/des0_1.md` | Sealed | [`v2-t02-des0-1-and-m1.md`](v2-t02-des0-1-and-m1.md) |
| `V2-T03` | Seal commit for this ledger (baseline `861af62c2141847f34fc980d49665a4e164c9c3c`) | Create `Qnv2/logs/` ledger and backfill `V2-T01`/`V2-T02` logs; establish mandatory per-task log rule | Sealed by this commit | [`v2-t03-logs-ledger.md`](v2-t03-logs-ledger.md) |

## Lineage baseline

- Frozen Qnv1 baseline tag: `qnv1-archive` at commit `8230484d1660f67b7ce52e2b840a0a47cf294325`.
- `V2-T01` receipt: [`../receipts/m0-des0-math-0.json`](../receipts/m0-des0-math-0.json) — 1792 bytes, `sha-256:efc34e6ec67424daa24a4821dba3cf27154fc3c1b45a9ad929ce6c9a0d479b43`.
- `V2-T02` receipt: [`../receipts/m1-des0-1.json`](../receipts/m1-des0-1.json) — 2470 bytes, `sha-256:4389a98cc95016759dd97872e66f6f822d77b830887321c8ac049af9b78b5224`.
