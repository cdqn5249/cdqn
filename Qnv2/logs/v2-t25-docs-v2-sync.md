# V2-T25 — Docs/v2 Sync (M11-M16 Qrecord v4 receipts & QIR2_RECON_v1_1)

| Field | Value |
|---|---|
| Task | `V2-T25` |
| Status | Sealed |
| Baseline | `0be95704ecf1795e4f9f7f6428bec254edf280e5` (`HEAD == origin/main`) |
| Scope | Docs-only publication sync for `docs/v2/` to reflect M11-M16 and QIR2_RECON_v1_1; no receipt/spec/profile/runtime mutation. |
| Ledger | [`index.md`](index.md) |

## D(Session) / T260 gate (READ-ONLY)

- Preflight: `HEAD == origin/main == 0be95704ecf1795e4f9f7f6428bec254edf280e5`, clean tree before this task.
- Frozen Qnv1 baseline unchanged: `qnv1-archive` -> `8230484d1660f67b7ce52e2b840a0a47cf294325`.
- DCC/BOC gate: docs-only publication sync under `des0-ref-0`; no runtime/profile/receipt/lemma statement changed; `qnv1-archive` untouched.
- Step-0 read: `Qnv2/logs/CONTEXT_BOOT.md`, `Qnv2/logs/OPENCODE_RUNBOOK.md`, `Qnv2/logs/index.md`, `Qnv2/README.md`, `docs/v2/index.md`, `docs/v2/des0_1.md` (inspected `docs/v2/`; `docs/v2/des0.md` untouched).

## Truth-source verification (before writing)

Verified directly from `Qnv2/receipts/m11..m16 *.qrec4` and `Qnv2/logs/v2-t19..t24*.md`:
- m11 `m11-theta3-sim.qrec4` 5097 B, sha3-384 `f87bc1bb743b788980235022901c43ccf9190012610e239a27ee22f23e403e59440c727ac4b5ad6b77a30eec12197862`, schema `des0.1/theta3-v1`, 23/23.
- m12 `m12-theta2-price-tier.qrec4` 6212 B, sha3-384 `84b8150c2ce0601a8e1cc7832a4e4bcce7d1d7211274fd00abde5339707d5e5bf76bcb2714a37d42c5127b16f4626197`, schema `des0.1/theta2-v1`, 221/221.
- m13 `m13-k1-hybrid-dag.qrec4` 4384 B, sha3-384 `6449f4bbf38fcde989d87e39fd9d3ccb5754b118e266f84af8423d22ba6bfa2b1ee0a7edf1c42de62e1d2e84afad49cb`, schema `des0.1/k1-v1`, 24/24.
- m14 `m14-recon-des0-1.qrec4` 4124 B, sha3-384 `0d83be978dccc04dcfe3a7a453c8235fea5e8977e1e2e554f65d74f64037240193ac94d6fdd7c82ea23896d2e5e4e29e`, schema `des0.1/recon-v1`, 38/38.
- m15 `m15-qir2-ext-sim.qrec4` 7014 B, sha3-384 `f59b9e80e334fc9cf167bd42600cde90f21d36da64c1097986be7ec244f4a008a4acf3679f6f537995b1a1d26774cb8a`, schema `des0.1/qir2ext-v1`, 27/27.
- m16 `m16-boc-bench.qrec4` 4244 B, sha3-384 `72260cbe3bcd0850fba1fddd5b88ef23397470379123a3c91d884633659dd8f96bb5ff53c9489f9e20ccf57d7b3c190a`, schema `des0.1/bocbench-v1`, dep 12/12 audit 12/12 footprint 8/8 fail-closed 6/6.

## Changes

- `docs/v2/index.md`: refreshed quick facts/entry points to include M11-M16 qrec4 canon, QIR2_RECON_v1_1, M16 footprint summary, and obs-only/uncalibrated note.
- `docs/v2/des0_1.md`: added full L1-L6/Theta1-Theta3/K1 ladder table (all RECEIPT_VERIFIED on declared COVERED_DOMAIN with exact qualifiers), QIR2_RECON_v1_1 summary, M11-M16 summaries, active qrec4 index for m4..m16 (bytes+sha3-384+schema+status), M16 BOC_Card audit/footprint/obs-only benchmark summary, and explicit open/unresolved items.
- `Qnv2/logs/index.md`: added V2-T25 row.
- `Qnv2/logs/CONTEXT_BOOT.md`: refreshed to post-V2-T25 state.

## Checks

- F19: no new glossary slugs and no new glossary term-include tags in changed docs.
- Link check (local targets in changed docs): missing repo links = 0 for `docs/v2/index.md`, `docs/v2/des0_1.md`.
- No new `.json`/`.py`/`.c`/`.wasm` files. No receipt/spec/profile/runtime mutation.

## Scope / limits

- Docs-only sync. No global completeness claim. No general proof claim.
- `COVERED_DOMAIN`, `CONDITIONAL des0-ref-0`, `SIMEMP sufficiency only`, `uncalibrated`, `OBS-ONLY / excluded from H_pub`, and `BOC_Card TENTATIVE / UNFIXED` remain explicit.
