# V2-T01 — `des0` v0.1 Scaffold and Baseline Receipts

| Field | Value |
|---|---|
| Task | `V2-T01` |
| Status | Sealed |
| Commit | `c4e675c814eb3030b5f6b3e2d7e2060a1906e556` |
| Commit subject | `docs(Qnv2): V2-T01 scaffold des0 v0.1 charter, des0-ref-0 baseline, M0 receipt, and docs/v2 portal` |
| Scope | Docs-only Qnv2 scaffold; zero Qnv1 edits |
| Ledger | [`index.md`](index.md) |

## Created artifacts (7 files)

- `Qnv2/CHARTER_DES0.md` — language-neutral `cdqn des0` v0.1 charter.
- `Qnv2/README.md` — Qnv2 contents, hashes, and status.
- `Qnv2/profiles/des0-ref-0.json` — measured uncalibrated reference host profile `des0-ref-0`.
- `Qnv2/receipts/community/README.md` — language-neutral community receipt schema and falsification rule.
- `Qnv2/receipts/m0-des0-math-0.json` — canonical M0 receipt payload.
- `docs/v2/des0.md` — GitHub Pages publication for `des0` v0.1.
- `docs/v2/index.md` — GitHub Pages Qnv2 hub.

Total: 7 files created, 482 insertions; no pre-existing Qnv1 file was edited.

## Receipt and verification facts

- M0 canonical payload: 1792 UTF-8 bytes, no trailing newline.
- `H_pub = sha-256:efc34e6ec67424daa24a4821dba3cf27154fc3c1b45a9ad929ce6c9a0d479b43`.
- M0 cases: 9/9 pass (5 positive, 4 fail-closed).
- Reference profile: `des0-ref-0` (`uncalibrated`); `T_vram` and `wifi_rtt_loss` recorded as `UNRESOLVED` at this stage.
- Frozen Qnv1 baseline remained at `qnv1-archive` = `8230484d1660f67b7ce52e2b840a0a47cf294325`.
