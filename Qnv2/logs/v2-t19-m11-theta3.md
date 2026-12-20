# V2-T19 — M11-THETA3 Finite Simulation Lemma (Theta3, SIMEMP sufficiency only)

| Field | Value |
|---|---|
| Task | `V2-T19` |
| Status | Sealed |
| Baseline | `6b5542f8fb492c7c56cdbae8d8ed7183ee5a7b3d` (`HEAD == origin/main`) |
| Scope | Verify Theta3 finite simulation lemma (M11-THETA3) as Qrecord v4 only; no new JSON. |
| Receipt | `Qnv2/receipts/m11-theta3-sim.qrec4` (schema `theta3-v1`) |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == 6b5542f8fb492c7c56cdbae8d8ed7183ee5a7b3d`, clean tree before this task.
- Frozen Qnv1 baseline unchanged: `qnv1-archive` annotated tag -> commit `8230484d1660f67b7ce52e2b840a0a47cf294325`.
- Qnv1 parity files frozen/untouched.
- DCC/BOC gate (recorded before editing):
  - profile = `des0-ref-0` (`uncalibrated`, `taint_strict=1`, `alg_tag=1:sha3-384`)
  - required target-profile set `R = {des0-ref-0}` (non-empty per `docs/boc.md` §2/§7.4)
  - `ImplicitDeps = 0` (sealed gateway Stage-1 requirement)
  - checked fields: `U_max`, `s_rem`, `seal_reserve=800` (pre-reserved per `docs/boc.md` §10.3), `W_gate=20` (outer charge per `docs/simemp.md` §6), `taint`, `epoch` (logical only), `valid_until_epoch`, `breaker`, `d(t,t,hold)=0`, `alg_tag=1:sha3-384`
- Step-0 read: `Qnv2/logs/CONTEXT_BOOT.md`, `Qnv2/logs/OPENCODE_RUNBOOK.md`, `Qnv2/logs/index.md`, `Qnv2/LEMMAS_DES0_1.md`, `Qnv2/QIR2_SPEC.md`, `Qnv2/Qrecord_v4_SPEC.md`.
- Exact Theta3 assertion (verbatim from `Qnv2/LEMMAS_DES0_1.md`): heading `### Θ₃ - Finite Simulation Lemma (`SIMEMP` sufficiency only)`; claim (sketch): `bounded finite simulation evidence (M3 QIR2->ELF64) supports sufficiency for declared cases only; no general proof and no global completeness claim.` (lemma ID/statement not renamed).
- Upstream -> downstream: sealed `m4..m10` `*.qrec4` (L1-L6,Theta1) + M3 JSON read-only historical cross-check -> M11-THETA3 Theta3 finite-simulation receipt (SIMEMP sufficiency only, COVERED_DOMAIN).

## Execution (isolated, no repo runtime/code mutation)

- Pure Python 3 stdlib probe + ELF64 x86-64 emitter/validator in `$env:TEMP\cdqn_des0_v2t19\`; native runs in WSL2 `/tmp/cdqn_des0_v2t19/` (`sys_exit(60)`).
- `C:\cdqn` read-only during probes. Both temp dirs deleted before finishing.
- No Wasm/C/Rust/QnLang-frontend dependencies. No new `.json` files.

## Verification matrix (M11-THETA3, COVERED_DOMAIN only)

### 1) Dependency check (m4..m10 qrec4 inputs only)
- 7/7 validated: `P|sha3-384`, zero forbidden chars `{ } " %`, no trailing LF, schema/order/digest/column sanity checks OK.
- `m10-theta1-composition.qrec4` sha3-384: `sha3-384:8542fda9f4f763c260961b1f8e977c72e7efb53ed64a138fbe344b3da66fb8218d0012cbc78afcdb7d84a5e98c927904`.

### 2) L2 reference interpreter vs direct L1 ELF64 x86-64 (sys_exit(60))
- Ops covered (closed v1): `0,1,2,3,4,5,6,7,8,9,10,11,12` (CONST,ADD,SUB,MUL,DIV_EUC,AND,OR,XOR,SHIFT,CMP,BR,JMP,HALT).
- Positive PASS (4/4): `PASS_ARITH_DIV_EUC` (exit 34), `PASS_BRANCH_LOOP` (bounded BR/JMP loop, exit 15), `PASS_LOGIC_SHIFT` (AND/OR/XOR/SHIFT, exit 202), `PASS_CMP_MUL` (CMP all subops + MUL, exit 42). H=0: L2 exit == native ELF64 exit (mod 256), exact `(U,tau,S_crit)` with `S_crit <= tau <= U`, `seal_reserve=800` unchanged.
- Runtime-trap / fail-closed (3/3): `FAIL_RT_BAD_WITNESS` (E_DIV_EUC_WITNESS), `FAIL_RT_DIV_ZERO` (E_DIV_ZERO), `FAIL_RT_WIDTH_OVERFLOW` (E_WIDTH_OVERFLOW) -> L2 typed trap + native non-zero exit 127; state unchanged, `seal_reserve=800` unchanged.
- Budget exhaustion fail-closed (2/2): `FAIL_RT_BUDGET_U` (E_BUDGET_EXHAUSTED_U), `FAIL_RT_BUDGET_S` (E_BUDGET_EXHAUSTED_S) -> L2 typed trap, **no binary emitted** (budget gate), state/seal unchanged.
- Validator fail-closed gate, NO binary emitted (14/14 REJECT): bad magic, bad version, bad alg_tag, nonzero reserved header field, reserved header flag bits, nonzero inst bit7, nonzero inst `res:u16`, op>22, unsupported reserved op 13, container length mismatch, bad trailer alg_tag, bad trailer digest_len, bad trailer SHA3-384 digest, taint=Secret on BR.

### 3) Determinism / replay
- QIR2 container double-run byte-identical: PASS.
- ELF64 binary double-run byte-identical: PASS.
- Receipt generation deterministic (double-build identical): PASS.
- TRACE_OFF == TRACE_ON: PASS (logical epoch only; zero wall clock in H_pub; 4 obs-only diagnostic channels isolated).

### 4) Historical M3 cross-check (read-only)
- `Qnv2/receipts/m3-qir2-elf64.json` (3630 bytes, `sha3-384:cff0336195ed5cefbc98457ce20350023978e90dee4f3bb34d606cca955d1a651e80ca3d7a2153b9576cdf188e8fffd2`): 8 cases / 8 pass / 0 fail / `all_pass=true`. Not modified, not copied.

### 5) Qrecord v4 theta3-v1 validation
- `m11-theta3-sim.qrec4`: UTF-8, no BOM, LF only, NO trailing LF, no whitespace padding around `|`, zero `{ } " %`, valid `P|sha3-384`, H=0 internal consistency.
- Fail-closed validator test (6/6 REJECTION_BY_GATEWAY): unknown tag, wrong col count, out-of-order row, trailing LF, padded whitespace, bad P digest.

## Totals

- Positive: 4/4 pass
- Runtime traps: 3/3 pass
- Budget fail-closed: 2/2 pass
- Validator fail-closed: 14/14 reject
- Dep check: 7/7 pass
- Qrec4 fail-closed validator: 6/6 reject
- Matrix total: 23/23 pass, 0 fail
- `all_pass = 1`

## Receipt

- File: `Qnv2/receipts/m11-theta3-sim.qrec4`
- Bytes: `5097`
- sha3-384: `sha3-384:f87bc1bb743b788980235022901c43ccf9190012610e239a27ee22f23e403e59440c727ac4b5ad6b77a30eec12197862`
- sha-256: `sha-256:0c2b28740376cc90b9d6c49bd7effc1b432226400ea5976cda92578d15f6d728`

## Scope / limits

- SIMEMP sufficiency only, `COVERED_DOMAIN` only. No general proof. No global completeness claim.
- Bounded QIR2 v1 closed op subset (0..12) on `des0-ref-0`; native target `ELF64 x86-64 sys_exit(60)` only.
- Budget exhaustion cases are L2 fail-closed gate (no ELF emitted) to avoid unsafe budget-uninstrumented native mismatch.
