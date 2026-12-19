# V2-T09 — M6-L3 Receipt, L₃ Promotion, and Sync

| Field | Value |
|---|---|
| Task | `V2-T09` |
| Status | Sealed |
| Baseline | `4433ca19a2bc86a0dfe2399dc29f755c2ab6e765` (`HEAD == origin/main`) |
| Scope | Docs/receipts only; persist M6-L3 receipt, promote `L₃`, sync logs/boot/README/docs |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == 4433ca19a2bc86a0dfe2399dc29f755c2ab6e765`, clean tree.
- Frozen Qnv1 baseline: `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` (unchanged).
- Qnv1 parity files frozen/untouched (`src/qnir/tests/t259_dcc_profile_parity.rs`, `src/qnlangc/tests/dcc_profile.rs`).
- Upstream: `Qnv2/LEMMAS_DES0_1.md` (`L₃` statement), `Qnv2/CHARTER_DES0_1.md`, `Qnv2/QIR2_SPEC.md`, M4-L1/M5-L2 receipts, `Qnv2/profiles/des0-ref-0*.json`.
- Downstream: M6-L3 receipt + `L₃` promotion -> future `M7-L4` / `L₄..L₆` probes -> `Θ₁`.
- DCC gate: profile `des0-ref-0` (`uncalibrated`, `d(t,t,hold)=0`, asymmetric hold/read/write/sync by mode rule, `alg_tag=1:sha3-384`); checked fields `U_max/s_rem/seal_reserve/W_gate/taint/epoch/valid_until_epoch/breaker/d(t,t,hold)=0/alg_tag` recorded at profile level; Qnv1 parity untouched.

## Changed artifacts (7 allowlisted files)

- Created `Qnv2/receipts/m6-l3-move-hold.json` — canonical M6-L3 receipt (4335 bytes, no trailing newline).
- Created `Qnv2/logs/v2-t09-m6-l3-receipt.md` — this task log.
- Edited `Qnv2/LEMMAS_DES0_1.md` — promoted `L₃` to `RECEIPT_VERIFIED (M6-L3)` with covered-domain summary and `H_pub` digests.
- Edited `Qnv2/logs/index.md` — normalized V2-T08 row to sealed commit `4433ca1`; appended V2-T09 row and M6-L3 lineage line.
- Edited `Qnv2/logs/CONTEXT_BOOT.md` — refreshed baseline/status/next (`L₁,L₂,L₃` verified; next `M7-L4` / `L₄`).
- Edited `Qnv2/README.md` — linked M6-L3 receipt, added hash/status.
- Edited `docs/v2/des0_1.md` — updated lemma ladder and added M6-L3 summary/hashes.

No other files touched.

## M6-L3 result (isolated probe; persisted)

- Lemma: `L₃` (`Monotone MOVE / Hold-Zero`) — **RECEIPT_VERIFIED (M6-L3)**.
- Probe: pure Python 3 stdlib (exact `int`, zero float), isolated `$env:TEMP\cdqn_des0_l3\`, deleted after run; no `C:\cdqn` writes during probe.
- Exhaustive 6x6x4 tier/mode matrix: 144 cases (hold_ok=6, hold_cross_tier_rejected=30, cross_tier_read_write_ok=60, same_tier_read_write_rejected=12, sync_to_nvm_ok=5, invalid_sync_rejected=31, 0 failures).
- Invalid tier/unknown mode/source mismatch: 4/4 fail-closed.
- 3-hop chains: 216 chains, 1296 checks with interleaved ADD/MUL accounting (`U` never resets, `S<=tau<=U` at every step, hold adds 0), 0 failures.
- Asymmetry/budget guards: 7/7 (`read_d==write_d==158` on DRAM-profile cross-tier moves, `sync_d==2400000` on `NVM_SYNC`; `u_rem<d` / `s_rem==0` with `d>0` fail closed; hold with zero budgets allowed). Full T5 read/buffered-write/sync split tracked in M1/M2 addenda (profile matrix symmetric residual).
- Total: 1451 checks, 0 failures. Observation-only diagnostics isolated; `TRACE_OFF == TRACE_ON` canonical bytes/hash identical.

## Canonical receipt hashes (verified)

- `Qnv2/receipts/m6-l3-move-hold.json`: 4335 bytes, no trailing newline, no BOM.
- `H_pub(sha3-384) = sha3-384:0c84412b3fb2527ff82189fd79b4032c137adda19eb4895ca3f74a4e423bac9f187984ffa137e49fed6ad7c187ef8d5d`
- `H_pub(sha-256) = sha-256:44ea5d62ada630db067b0efc10fffaea1cfd2073a556e4e9de0bd7ed3776f5bc`
- `python -m json.tool` EXIT=0.

## Verification

- `python -m json.tool` EXIT=0: `Qnv2/receipts/m6-l3-move-hold.json`.
- Receipt byte/hash verification recorded above.
- `Qnv2/logs/CONTEXT_BOOT.md` line count <= 40.
- `git diff --check` EXIT=0 (pre-stage and staged).
- `git status -s -uall` shows only the 7 allowlisted files before commit.
- Post-push: `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `HEAD == origin/main`; `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` unchanged; `git status -s` empty.
