# V2-T08 — M5-L2 Receipt, L₂ Promotion, and Sync

| Field | Value |
|---|---|
| Task | `V2-T08` |
| Status | Sealed |
| Baseline | `ee574a86e80f499430cdcd1f01c9c6c23f4a9b70` (`HEAD == origin/main`) |
| Scope | Docs/receipts only; persist M5-L2 receipt, promote `L₂`, sync logs/boot/README/docs |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == ee574a86e80f499430cdcd1f01c9c6c23f4a9b70`, clean tree.
- Frozen Qnv1 baseline: `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` (unchanged).
- Qnv1 parity files frozen/untouched (`src/qnir/tests/t259_dcc_profile_parity.rs`, `src/qnlangc/tests/dcc_profile.rs`).
- Upstream: `Qnv2/LEMMAS_DES0_1.md` (`L₂` statement), `Qnv2/CHARTER_DES0_1.md`, `Qnv2/QIR2_SPEC.md`, M4-L1 receipt.
- Downstream: M5-L2 receipt + `L₂` promotion -> future `M6-L3` / `L₃..L₆` probes -> `Θ₁`.
- DCC gate: profile `des0-ref-0` (`uncalibrated`, `witness_div=6`, `alg_tag=1:sha3-384`); checked fields `U_max/s_rem/seal_reserve/W_gate/taint/epoch/valid_until_epoch/breaker/d(t,t,hold)=0/alg_tag` recorded at profile level; Qnv1 parity untouched.

## Changed artifacts (7 allowlisted files)

- Created `Qnv2/receipts/m5-l2-div-euc.json` — canonical M5-L2 receipt (5990 bytes, no trailing newline).
- Created `Qnv2/logs/v2-t08-m5-l2-receipt.md` — this task log.
- Edited `Qnv2/LEMMAS_DES0_1.md` — promoted `L₂` to `RECEIPT_VERIFIED (M5-L2)` with covered-domain summary and `H_pub` digests.
- Edited `Qnv2/logs/index.md` — normalized V2-T07 row to sealed commit `ee574a8`; appended V2-T08 row and M5-L2 lineage line.
- Edited `Qnv2/logs/CONTEXT_BOOT.md` — refreshed baseline/status/next (`L₁,L₂` verified; next `M6-L3` / `L₃`).
- Edited `Qnv2/README.md` — linked M5-L2 receipt, added hash/status.
- Edited `docs/v2/des0_1.md` — updated lemma ladder and added M5-L2 summary/hashes.

No other files touched.

## M5-L2 result (isolated probe; persisted)

- Lemma: `L₂` (`Witnessed DIV_EUC Isolation`) — **RECEIPT_VERIFIED (M5-L2)**.
- Probe: pure Python 3 stdlib (exact `int`, zero float), isolated `$env:TEMP\cdqn_des0_l2\`, deleted after run; no `C:\cdqn` writes during probe.
- Exhaustive `w∈{1,2,4}`: 2660 cases (505 OK, 2155 rejects/errors, adversarial 2102/2102 rejected, `r_z` preserved on 505/505 OK, 0 failures).
- Boundary `w∈{8,16,32,64}`: 1188 cases (220 OK, adversarial 916/916 rejected, `r_z` preserved on 220/220 OK, 0 failures).
- `INT_MIN/-1` overflow/wrapped-witness rejects: 21/21. Budget guard: 3/3. Truncated-negative example (`-7/3` Euclidean `q=-3,r=2` OK; truncated `q=-2,r=-1` rejected): 2/2.
- Total exercised: 3874; adversarial 3018/3018 rejected; `r_z` preserved on 725/725 OK; 0 failures.
- Observation-only diagnostics isolated; `TRACE_OFF == TRACE_ON` canonical bytes/hash identical.

## Canonical receipt hashes (verified)

- `Qnv2/receipts/m5-l2-div-euc.json`: 5990 bytes, no trailing newline, no BOM.
- `H_pub(sha3-384) = sha3-384:4616ec3dcc3c87bd5f6da21f769afddf2b3c388f7d0a0c1068f24abd47a7a4eadad9a60693650cb7f2b05fadcfb21a7d`
- `H_pub(sha-256) = sha-256:c77aa5b93d174a1c5e80caf641f17444809a8c199e42fb6397e0039de5ca40bc`
- `python -m json.tool` EXIT=0.

## Verification

- `python -m json.tool` EXIT=0: `Qnv2/receipts/m5-l2-div-euc.json`.
- Receipt byte/hash verification recorded above.
- `Qnv2/logs/CONTEXT_BOOT.md` line count <= 40.
- `git diff --check` EXIT=0 (pre-stage and staged).
- `git status -s -uall` shows only the 7 allowlisted files before commit.
- Post-push: `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `HEAD == origin/main`; `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` unchanged; `git status -s` empty.
