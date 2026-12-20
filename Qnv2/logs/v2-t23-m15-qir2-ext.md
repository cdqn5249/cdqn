# V2-T23 — M15-QIR2-EXT Reconciled Ops 13..=22 Simulation (QIR2_RECON_v1_1, Qrecord v4 only)

| Field | Value |
|---|---|
| Task | `V2-T23` |
| Status | Sealed |
| Baseline | `a695328e05e8a0022eb17b968d57494f6a3de5a7` (`HEAD == origin/main`) |
| Scope | Verify reconciled QIR2 ops `13..=22` simulation (M15-QIR2-EXT) as Qrecord v4 only; no new JSON. |
| Receipt | `Qnv2/receipts/m15-qir2-ext-sim.qrec4` (schema `qir2ext-v1`) |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == a695328e05e8a0022eb17b968d57494f6a3de5a7`, clean tree before this task.
- Frozen Qnv1 baseline unchanged: `qnv1-archive` annotated tag -> commit `8230484d1660f67b7ce52e2b840a0a47cf294325`.
- Qnv1 parity files frozen/untouched.
- DCC/BOC gate (recorded before editing):
  - profile = `des0-ref-0` (`uncalibrated`, `taint_strict=1`, `alg_tag=1:sha3-384`)
  - required target-profile set `R = {des0-ref-0}`
  - `ImplicitDeps = 0` (sealed gateway Stage-1 requirement)
  - checked fields: `U_max`, `s_rem`, `seal_reserve=800` (pre-reserved per `docs/boc.md` §10.3), `W_gate=20` (outer charge per `docs/simemp.md` §6), `taint`, `epoch` (logical only), `valid_until_epoch`, `breaker`, `d(t,t,hold)=0`, `alg_tag=1:sha3-384`
- Step-0 read: `Qnv2/logs/CONTEXT_BOOT.md`, `Qnv2/logs/OPENCODE_RUNBOOK.md`, `Qnv2/logs/index.md`, `Qnv2/QIR2_RECON_v1_1.md`, `Qnv2/LEMMAS_DES0_1.md`, `Qnv2/Qrecord_v4_SPEC.md`.
- Upstream -> downstream: sealed `m4..m14` `*.qrec4` + immutable `QIR2_RECON_v1_1.md` -> M15-QIR2-EXT reconciled ops 13..=22 simulation receipt (COVERED_DOMAIN, SIMEMP sufficiency only).

## Execution (isolated, no repo runtime/code mutation)

- Pure Python 3 stdlib L2 reference interpreter + direct ELF64 x86-64 emitter/validator in `$env:TEMP\cdqn_des0_v2t23\` and WSL2 `/tmp/cdqn_des0_v2t23/` (both deleted before finishing).
- `C:\cdqn` read-only during probes. No Wasm/C/Rust/QnLang-frontend dependencies. No network calls. SEND/RECV modeled deterministically over a bounded in-memory mock channel (explicit frame/epoch, no wall clock).

## Verification matrix (M15-QIR2-EXT, COVERED_DOMAIN only)

### 1) Dependency check
- 11/11 validated: m4..m14 `*.qrec4` (`P|sha3-384`, zero forbidden chars `{ } " %`, no trailing LF, schema/order/digest/column sanity). No redundant duplicate hashes outside R|dep rows.

### 2) Reconciled ops 13..=22 simulation
- Covered: `13 ALLOC_FRAME`, `14 LOAD`, `15 STORE`, `16 MOVE` (HOLD d=0, cross-tier READ/WRITE d>=1, SYNC to NVM_SYNC d=2400000), `17 JOIN` (parallel fork-join `U=U_a+U_b`, `tau=max(tau_a,tau_b)`, `S_crit=max(S_a,S_b)` composition model), `18 ZOOM` (explicit `z -> z+1`, `r_z` isolated from `r_euc`, positive `ΔU`), `19 HASH` (`sha3-384` deterministic digest; `blake3:` non-secret local-only model), `20 SEND` / `21 RECV` (bounded deterministic channel, explicit frame/epoch, no wall clock), `22 ASSERT_CONTRACT`.
- Positive 9/9 PASS: ELF64 subset H=0 exit-value equivalence for `P_EXT_FRAME_LOAD_STORE` (13,15,14,1,0,12; exit 47), `P_EXT_MOVE_ASSERT` (16,22,0,12; exit 9), `P_EXT_BRANCH_ASSERT` (0,10,22,12; exit 7), `P_EXT_ARITH_CHAIN` (0,2,3,5,6,7,8,12; exit 16). Typed-model positives: `P_EXT_JOIN`, `P_EXT_ZOOM`, `P_EXT_HASH_SHA3`, `P_EXT_HASH_BLAKE3_PUBLIC`, `P_EXT_SEND_RECV`.
- Invariants on positive HALT cases: `S_crit <= tau <= U`, strict budget decrement, `seal_reserve=800` unchanged.

### 3) Fail-closed validator & runtime-trap gate
- Runtime traps 10/10 PASS (no partial state commit on failing op; `seal_reserve=800` unchanged): `T_ASSERT_FAIL` (E_CONTRACT_VIOLATION, native 127), `T_FRAME_OOB` (E_FRAME_OOB, native 127), `T_INVALID_FID` (E_INVALID_FID), `T_CAP_EXCEEDED` (E_FRAME_CAP_EXCEEDED), `T_TAINT_SECRET_ADDR_LOADSTORE` (E_TAINT_SECRET_ADDR), `T_TAINT_BLAKE3_HASH` (E_TAINT_QREUSE_FORBIDDEN), `T_MOVE_CROSS_TIER_HOLD` (E_MOVE_CROSS_TIER_HOLD), `T_MOVE_SAME_TIER_READ` (E_MOVE_SAME_TIER), `T_MOVE_SAME_TIER_WRITE` (E_MOVE_SAME_TIER), `T_SYNC_NON_DURABLE` (E_SYNC_NON_DURABLE).
- Budget exhaustion 2/2 PASS: `B_UREM_SHORTFALL`, `B_SREM_SHORTFALL` -> `E_BUDGET_EXHAUSTED`, no binary emitted, state/seal unchanged.
- Validator fail-closed 6/6 REJECT (no binary emitted): `G_OPCODE_GT_22` (E_BAD_OPCODE), `G_NONZERO_INST_FLAGS` (E_RESERVED_INST_FLAGS), `G_NONZERO_HEADER_FLAGS` (E_RESERVED_FLAGS), `G_BAD_TRAILER_ALG` (E_BAD_TRAILER_ALG), `G_BAD_TRAILER_DIGEST` (E_BAD_TRAILER_DIGEST), `G_BAD_TRAILER_LEN` (E_BAD_TRAILER_LEN).

### 4) Determinism / replay
- QIR2 containers double-run byte-identical: PASS.
- ELF64 binaries double-run byte-identical: PASS.
- Receipt double-run byte-identical: PASS.
- TRACE_OFF == TRACE_ON: PASS (logical epoch 0, zero wall clock in H_pub, 4 obs-only channels isolated).

### 5) Qrecord v4 qir2ext-v1 validation
- `m15-qir2-ext-sim.qrec4`: UTF-8, no BOM, LF only, NO trailing LF, no whitespace padding around `|`, zero `{ } " %`, valid `P|sha3-384`, H=0 internal consistency.
- Fail-closed validator 6/6 REJECTION_BY_GATEWAY: unknown tag, wrong col count, out-of-order, trailing LF, padded whitespace, bad P digest.

## Totals

- Dep check: 11/11 pass
- Positive: 9/9 pass
- Runtime traps: 10/10 pass
- Budget: 2/2 pass
- Validator gates: 6/6 pass
- Qrec4 fail-closed validator: 6/6 reject
- Matrix total: 27/27 pass, 0 fail
- `all_pass = 1`

## Receipt

- File: `Qnv2/receipts/m15-qir2-ext-sim.qrec4`
- Bytes: `7014`
- sha3-384: `sha3-384:f59b9e80e334fc9cf167bd42600cde90f21d36da64c1097986be7ec244f4a008a4acf3679f6f537995b1a1d26774cb8a`
- sha-256: `sha-256:17ae2da4be4215fad27a2e0d96038549ea559f76d57f611e94eaa45e26208bbd`

## Scope / limits

- COVERED_DOMAIN / SIMEMP sufficiency only. No general proof. No global completeness claim.
- ELF64 native execution is a bounded subset (compute/frame/control cases); SEND/RECV/HASH/ZOOM/JOIN are deterministic typed models in L2 (no network, no wall clock).
- QIR2_SPEC.md, QIR2_RECON_v1_1.md, old JSON/qrecord/qrec4 receipts, and profiles remain immutable (Axiom 13).
