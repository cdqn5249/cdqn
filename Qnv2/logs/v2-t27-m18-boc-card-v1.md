# V2-T27 — Lock BOC_Card v1 Spec & Validate Compatibility Meet (M18-BOC-CARD-V1, Qrecord v4 only)

| Field | Value |
|---|---|
| Task | `V2-T27` |
| Status | Sealed |
| Baseline | `f4e0137e97d60f42733f2638bc7a0d34a380b073` (`HEAD == origin/main`) |
| Scope | Lock canonical `BOC_Card` v1 contract (`Qnv2/BOC_Card_v1_SPEC.md`) and validate compatibility meet/matrix; Qrecord v4 only (`m18-boc-card-v1.qrec4`, schema `boccard-v1`). |
| Receipt | `Qnv2/receipts/m18-boc-card-v1.qrec4` (4741 B) |
| Ledger | [`index.md`](index.md) |

## D(Session) / T260 gate (READ-ONLY)

- Preflight: `HEAD == origin/main == f4e0137e97d60f42733f2638bc7a0d34a380b073`, clean tree before this task.
- Frozen Qnv1 baseline unchanged: `qnv1-archive` -> `8230484d1660f67b7ce52e2b840a0a47cf294325`.
- DCC/BOC gate: profile `des0-ref-0` (`uncalibrated`, `taint_strict=1`, `alg_tag=1:sha3-384`); required target-profile set `R={ELF64-x86_64, PE32+-x86_64}`; `ImplicitDeps=0`; `seal_reserve=800`; `W_gate=20`; logical epoch only.
- Step 0 read: `Qnv2/logs/CONTEXT_BOOT.md`, `Qnv2/logs/OPENCODE_RUNBOOK.md`, `Qnv2/logs/index.md`, `Qnv2/LEMMAS_DES0_1.md`, `Qnv2/Qrecord_v4_SPEC.md`; historical `m8` (`proof_card`) and `m9` (`boc_card`) read-only for lossless mapping.

## Deliverables

- `Qnv2/BOC_Card_v1_SPEC.md` (new, Axiom 13): fixed 12-column `C|` row contract; closed `mode`/`outcome` sets; monotone `dcc_req` meet with `unset` = top and conflict = `REJECTION_BY_GATEWAY`; `t_phys_proj` strictly `none`/`uncal_l1_excl` (numeric/wall-clock forbidden in `H_pub`); dependency acyclicity; fail-closed validator rules; non-mutating backwards compatibility with `m8`/`m9`.
- `Qnv2/receipts/m18-boc-card-v1.qrec4` (Qrecord v4 only, schema `boccard-v1`, 4741 B, no new JSON).

## Verdict / status lock

- `BOC_Card` v1 contract status: **`v1 LOCKED CONTRACT (M18-BOC-CARD-V1)`** for future receipts `m18+`; historical `m0..m17` receipts untouched. Bounded to `COVERED_DOMAIN` only; SIMEMP sufficiency only; no general proof; no global completeness claim. `t_phys_proj` remains `L1`-only / `uncalibrated` / excluded from `H_pub`.

## Matrix (isolated pure Python 3 stdlib in `$env:TEMP\cdqn_des0_v2t27\`; deleted after)

1. **Dependency check: 14/14 PASS** — `m4..m17` `*.qrec4` validated (P|sha3-384, zero `{ } " %`, no trailing LF, schema order/cols). `R|dep` rows only; no redundant hashes.
2. **Historical mapping: 2/2 PASS** (lossless; source files not mutated):
   - `m8` `proof_card` -> `C|check|L5|qcc_taint|alg_tag=sha3-384;calibration=uncalibrated;taint_strict=1|none|10|10|10|0|uncal_l1_excl|COVERED_DOMAIN`
   - `m9` `boc_card` -> `C|check|L6|frame_mem|alg_tag=sha3-384;calibration=uncalibrated;frame_cap_enforced=1;taint_strict=1;zero_uninit=1|none|2996|2996|598|64|uncal_l1_excl|COVERED_DOMAIN`
3. **All 4 modes: 4/4 PASS** — canonical valid `C|` rows for `build`, `check`, `find`, `compose` (12 columns each; `find` typed `UNRESOLVED`; `compose` `HOLE_FREE_CERT` on declared finite domain).
4. **Monotone `dcc_req` meet: 9/9 PASS** — idempotent, commutative, associative, `unset` top, exact `des0-ref-0` profile binding (`alg_tag=sha3-384;calibration=uncalibrated;taint_strict=1;frame_cap_enforced=1;zero_uninit=1`), conflicts (`uncalibrated` vs `calibrated`, `sha3-384` vs `sha256`, `taint_strict=1` vs `0`) fail closed as `CONFLICT`, conflict absorbing under associativity.
5. **Dependency DAG: 1/1 PASS** — `L1..L6 -> Theta1 -> K1` acyclic and fully resolved.
6. **Fail-closed gates (`REJECTION_BY_GATEWAY`): 9/9 PASS** — `G_UNKNOWN_MODE`, `G_UNKNOWN_OUTCOME`, `G_WRONG_COL_COUNT`, `G_NEGATIVE_U_BUDGET`, `G_NEGATIVE_SPACE_BYTES`, `G_CONFLICT_DCC_MEET`, `G_TPHYS_WALLCLOCK_LEAK` (`1234ns`), `G_CYCLIC_DEPS`, `G_MISSING_DEP_REF`; no binary/artifact emitted.
7. **Determinism / Qrecord v4:** receipt double-run byte-identical = 1; `TRACE_OFF == TRACE_ON` (logical epoch 0, zero wall clock in `H_pub`); UTF-8 no BOM/LF/no trailing LF/zero `{ } " %`/valid `P|sha3-384`; fail-closed validator 6/6 REJECT (`unknown_tag`, `wrong_col_count`, `out_of_order`, `trailing_lf`, `padded_whitespace`, `bad_digest`).
8. **Matrix total: 25/25 PASS, 0 fail** (dep 14/14 separate). `all_pass = 1`.

## Receipt

- File: `Qnv2/receipts/m18-boc-card-v1.qrec4`
- Bytes: `4741`
- sha3-384: `sha3-384:71da4075595cc3cc819936ec3336b082071bc555a1e0d02daee2c9f3e4628300f589f48f1953dd81d43f57c7f9e019fa`
- sha-256: `sha-256:4905b27a549dab789afbd24cb3f468d1e5ca6b7751f0e9fd14e46814c4b1eb02`

## Scope / limits

- `COVERED_DOMAIN` only; no global completeness claim; no general proof.
- `t_phys_proj` strictly `L1-only / uncalibrated / excluded from H_pub`; zero wall-clock values inside the receipt.
- Historical receipts `m0..m17`, `CHARTER_*`, `QIR2_*`, `profiles/*`, `docs/*`, `src/*`, older logs, `qnv1-archive` untouched.
