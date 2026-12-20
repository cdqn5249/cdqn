# V2-T12 — M9-L6 Receipt, L₆ Promotion, L₁–L₆ BOC_Card Index, and Sync

| Field | Value |
|---|---|
| Task | `V2-T12` |
| Status | Sealed |
| Baseline | `f71701dee128476ed9613a860276246e6f4b9a63` (`HEAD == origin/main`) |
| Scope | Docs/receipts only; persist M9-L6 receipt, promote `L₆`, index `L₁–L₆` `BOC_Card` metadata, sync logs/boot/README/docs |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == f71701dee128476ed9613a860276246e6f4b9a63`, clean tree.
- Frozen Qnv1 baseline: `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` (unchanged).
- Qnv1 parity files frozen/untouched (`src/qnir/tests/t259_dcc_profile_parity.rs`, `src/qnlangc/tests/dcc_profile.rs`).
- Upstream: `Qnv2/LEMMAS_DES0_1.md` (`L₆` statement), `Qnv2/CHARTER_DES0_1.md`, `Qnv2/QIR2_SPEC.md`, M4-L1..M8-L5 receipts, `Qnv2/profiles/des0-ref-0*.json`.
- Downstream: M9-L6 receipt + `boc_card` + `L₆` promotion + `L₁–L₆` `BOC_Card` index -> `M10-THETA1` (`Θ₁` composition & `BOC_Card` compatibility meet).
- DCC gate: profile `des0-ref-0` (`uncalibrated`, `frame_cap`, `taint_strict=1`, `alg_tag=1:sha3-384`); checked fields `U_max/s_rem/seal_reserve/W_gate/taint/epoch/valid_until_epoch/breaker/d(t,t,hold)=0/alg_tag` recorded at profile level; Qnv1 parity untouched.

## Changed artifacts (7 allowlisted files)

- Created `Qnv2/receipts/m9-l6-frame-bounds.json` — canonical M9-L6 receipt (5545 bytes, no trailing newline).
- Created `Qnv2/logs/v2-t12-m9-l6-receipt.md` — this task log.
- Edited `Qnv2/LEMMAS_DES0_1.md` — promoted `L₆` to `RECEIPT_VERIFIED (M9-L6)` with `228/228` summary and `H_pub` digests; added `TENTATIVE / UNFIXED` `BOC_Card` index table across `L₁–L₆` grounded to `m4`–`m9`; marked `Θ₁` ready for `M10-THETA1`.
- Edited `Qnv2/logs/index.md` — appended V2-T12 row and M9-L6 lineage line.
- Edited `Qnv2/logs/CONTEXT_BOOT.md` — refreshed baseline/status/next (`L₁–L₆ RECEIPT_VERIFIED`; next `M10-THETA1`), `<= 40` lines.
- Edited `Qnv2/README.md` — linked M9-L6 receipt and added hash/status summary.
- Edited `docs/v2/des0_1.md` — updated `L₁–L₆` all verified, added M9-L6 summary/hashes and `Θ₁` next.

No other files touched; `m0`–`m8` receipts, charters, profiles, Qnv1 files untouched.

## M9-L6 result (isolated probe; persisted)

- Lemma: `L₆` (Frame Bounds & Zero-Uninit Safety) — **RECEIPT_VERIFIED (M9-L6)**; committed statement: “frame/register/const-pool accesses are bounds-checked against declared caps; uninitialized or out-of-range access is fail-closed (reject/trap), never undefined read.”
- Probe: pure Python 3 stdlib (exact `int`, zero float), isolated `$env:TEMP\cdqn_des0_l6\`, deleted after run; no `C:\cdqn` writes during probe.
- Exhaustive small-frame bounds `len∈{1,2,4,8} × off∈[-1..9] × w∈{8,16,32,64}` + `u64` wraparound offsets: 204 cases (33 valid, 143 invalid, 28 wraparound; 342 `E_FRAME_OOB` rejects; 33 zero-uninit checks; memory unchanged on reject; 0 failures).
- Alloc guards: 4 cases (3 rejects: `E_ALLOC_BOUNDS` ×2, `E_FRAME_CAP_EXCEEDED` ×1; 1 exact-boundary OK; 0 failures).
- Ownership/taint guards: 8 cases / 8 rejects (`E_INVALID_FID` 3, `E_USE_AFTER_FREE` 2, `E_DOUBLE_FREE` 1, `E_TAINT_SECRET_ADDR` 2; 0 failures).
- Budget guards: 12 cases (8 `E_BUDGET_EXHAUSTED` rejects with memory unchanged, 4 exact-boundary OK; 0 failures).
- Total: 228/228 cases, 0 failures. Observation-only diagnostics isolated; `TRACE_OFF == TRACE_ON` canonical bytes/hash identical.
- Embedded `boc_card` (`mode="check"`, `target_id="L6"`, `family="frame_mem"`, `outcome="COVERED_DOMAIN"`): tentative schema example only.

## Cost-model discrepancy note (recorded, not reconciled)

- The isolated `M9-L6` probe used `alloc_base=8`, `L1=4` (`DRAM=158`), `LOAD=STORE=DROP=1`; `M7-L4` / `Qnv2/profiles/des0-ref-0-m2-addendum.json` record `alloc=1`, `L1=3`.
- The verified bounds/cap/zero-uninit/ownership/taint/budget invariants hold for all positive costs; sealed receipts and profiles were not altered. This discrepancy is recorded here for auditability and is not a profile change.

## BOC_Card index note (tentative)

`Qnv2/LEMMAS_DES0_1.md` adds a `BOC_Card` summary index across `L₁–L₆` grounded to sealed `m4`–`m9` receipts. `m4`–`m7` were sealed before `BOC_Card`, so their index rows summarize those immutable receipts and do not alter `m4`–`m7` JSON files (absent fields marked `—`). `L₅` grounds to the embedded `proof_card` in `m8`; `L₆` grounds to the embedded `boc_card` in `m9`. Status remains **`TENTATIVE / UNFIXED`**.

## Canonical receipt hashes (verified)

- `Qnv2/receipts/m9-l6-frame-bounds.json`: 5545 bytes, no trailing newline, no BOM.
- `H_pub(sha3-384) = sha3-384:7b98dbbd5d383dfbf47e6bef583102b9289e20f5e2cf582262093555d893b5efdf5ef0e535648b7231fa568c12344fb2`
- `H_pub(sha-256) = sha-256:fd30e00f1a0206761538af4cd897689cca21a4b30350f5429e876332951c7e93`
- `python -m json.tool` EXIT=0.

## Verification

- `python -m json.tool` EXIT=0: `Qnv2/receipts/m9-l6-frame-bounds.json`.
- Receipt byte/hash verification recorded above.
- `Qnv2/logs/CONTEXT_BOOT.md` line count <= 40.
- `git diff --check` EXIT=0 (pre-stage and staged).
- `git status -s -uall` shows only the 7 allowlisted files before commit.
- Post-push: `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `HEAD == origin/main`; `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` unchanged; `git status -s` empty.
