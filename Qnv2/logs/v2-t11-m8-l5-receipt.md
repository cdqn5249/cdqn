# V2-T11 — M8-L5 Receipt, L₅ Promotion, Tentative BOC_Card, and Sync

| Field | Value |
|---|---|
| Task | `V2-T11` |
| Status | Sealed |
| Baseline | `d59451b286f56556270ff44c5445116804c21ff0` (`HEAD == origin/main`) |
| Scope | Docs/receipts only; persist M8-L5 receipt, promote `L₅`, note tentative `BOC_Card`, sync logs/boot/README/docs |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == d59451b286f56556270ff44c5445116804c21ff0`, clean tree.
- Frozen Qnv1 baseline: `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` (unchanged).
- Qnv1 parity files frozen/untouched (`src/qnir/tests/t259_dcc_profile_parity.rs`, `src/qnlangc/tests/dcc_profile.rs`).
- Upstream: `Qnv2/LEMMAS_DES0_1.md` (`L₅` statement), `Qnv2/CHARTER_DES0_1.md`, `Qnv2/QIR2_SPEC.md`, `docs/qcc.md` §5, M4-L1..M7-L4 receipts, `Qnv2/profiles/des0-ref-0*.json`.
- Downstream: M8-L5 receipt + `proof_card` + `L₅` promotion -> future `M9-L6` / `L₆` probe -> `Θ₁`.
- DCC gate: profile `des0-ref-0` (`uncalibrated`, `taint_strict=1`, `alg_tag=1:sha3-384`); checked fields `U_max/s_rem/seal_reserve/W_gate/taint/epoch/valid_until_epoch/breaker/d(t,t,hold)=0/alg_tag` recorded at profile level; Qnv1 parity untouched.

## Changed artifacts (7 allowlisted files)

- Created `Qnv2/receipts/m8-l5-qcc-taint.json` — canonical M8-L5 receipt (4370 bytes, no trailing newline).
- Created `Qnv2/logs/v2-t11-m8-l5-receipt.md` — this task log.
- Edited `Qnv2/LEMMAS_DES0_1.md` — promoted `L₅` to `RECEIPT_VERIFIED (M8-L5)`; added `TENTATIVE / UNFIXED` `BOC_Card` note.
- Edited `Qnv2/logs/index.md` — normalized V2-T10 row to sealed `d59451b`; appended V2-T11 row and M8-L5 lineage line.
- Edited `Qnv2/logs/CONTEXT_BOOT.md` — refreshed baseline/status/next (`L₁..L₅` verified; next `M9-L6` / `L₆`).
- Edited `Qnv2/README.md` — linked M8-L5 receipt, added hash/status.
- Edited `docs/v2/des0_1.md` — updated lemma ladder, added M8-L5 summary/hashes and brief `BOC_Card` tentative note.

No other files touched.

## M8-L5 result (isolated probe; persisted)

- Lemma: `L₅` (`Qcc` §5 Constant-Time Taint Non-Leakage) — **RECEIPT_VERIFIED (M8-L5)**.
- Probe: pure Python 3 stdlib (exact `int`, zero float), isolated `$env:TEMP\cdqn_des0_l5\`, deleted after run; no `C:\cdqn` writes during probe.
- Taint lattice (`Public=0 < Secret=1`, `t'=t_a|t_b`) over 12 ops × 4 taint pairs: 48 checks, 0 leaks, 0 failures.
- `Qcc` §5 gateway rejections: 22 cases / 11 rejects, 0 failures (`E_TAINT_BR` 2, `E_TAINT_SECRET_ADDR` 4, `E_TAINT_QREUSE_FORBIDDEN` 2, `E_TAINT_BYPASS_FORBIDDEN` 3); `(S,U,τ)` unchanged, no memory offset observed.
- Exhaustive branchless masked select (`w=4`, `[0..15]² × cond∈{0,1}`): 512/512 value-correct; 130816/130816 pairwise non-interference comparisons bit-identical (`pc_sequence,S,U,τ,mem_offsets,taint_out`); `taint_out=Secret`.
- Total: 131398/131398 checks, 0 failures. Observation-only diagnostics isolated; `TRACE_OFF == TRACE_ON` canonical bytes/hash identical.

## BOC_Card note (tentative)

`BOC_Card` is recorded as **`TENTATIVE / UNFIXED`** in `Qnv2/LEMMAS_DES0_1.md`: `mode ∈ {build, check, find}` with builder/checker implementation not chosen; `family`, `dcc_req`, `deps`, `u_budget`/`space_bytes`/`duration`, and `L1`-only `t_phys_proj` excluded from `H_pub`. The `proof_card` in M8-L5 is a tentative `mode="check"` example only, not a locked schema.

## Canonical receipt hashes (verified)

- `Qnv2/receipts/m8-l5-qcc-taint.json`: 4370 bytes, no trailing newline, no BOM.
- `H_pub(sha3-384) = sha3-384:f5bdb1e776595b750ef67d4345abdd0f200f045349e0016ad37f8334f156ac62f4a8fe10ac9bdbb5250b9b31ca822b49`
- `H_pub(sha-256) = sha-256:36375381f4598473725022c2dfc47c8c42263b52da9cbb10cfa160bc3d7ebdc9`
- `python -m json.tool` EXIT=0.

## Verification

- `python -m json.tool` EXIT=0: `Qnv2/receipts/m8-l5-qcc-taint.json`.
- Receipt byte/hash verification recorded above.
- `Qnv2/logs/CONTEXT_BOOT.md` line count <= 40.
- `git diff --check` EXIT=0 (pre-stage and staged).
- `git status -s -uall` shows only the 7 allowlisted files before commit.
- Post-push: `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `HEAD == origin/main`; `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` unchanged; `git status -s` empty.
