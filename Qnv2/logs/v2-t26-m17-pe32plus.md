# V2-T26 — M17-PE32PLUS Second Native L1 Target (PE32+ x86-64 Windows, Qrecord v4 only)

| Field | Value |
|---|---|
| Task | `V2-T26` |
| Status | Sealed |
| Baseline | `44cf189311152ee86aff91b2ac44c1bfcac8dedc` (`HEAD == origin/main`) |
| Scope | Verify PE32+ x86-64 as second native L1 target (M17-PE32PLUS) on covered subset; Qrecord v4 only. |
| Receipt | `Qnv2/receipts/m17-pe32plus-sim.qrec4` (schema `pe32sim-v1`) |
| Ledger | [`index.md`](index.md) |

## D(Session) / T260 gate (READ-ONLY)

- Preflight: `HEAD == origin/main == 44cf189311152ee86aff91b2ac44c1bfcac8dedc`, clean tree before this task.
- Frozen Qnv1 baseline unchanged: `qnv1-archive` -> `8230484d1660f67b7ce52e2b840a0a47cf294325`.
- DCC/BOC gate: profile `des0-ref-0` (`uncalibrated`, `taint_strict=1`, `alg_tag=1:sha3-384`); required target-profile set `R={ELF64-x86_64, PE32+-x86_64}` (non-empty); `ImplicitDeps=0`; `seal_reserve=800`; `W_gate=20`; logical epoch only. P_gap reduction measured explicitly for covered subset: 1 (ELF64-only) -> 0 (ELF64+PE32+ both verified) on 8-case subset (not a global completeness claim).

## Execution (isolated, no repo runtime/code mutation)

- Pure Python 3 stdlib QIR2 validator + direct raw-bytes PE32+ x86-64 emitter (minimal MZ/PE32+ headers, single import `KERNEL32.dll!ExitProcess`, `TimeDateStamp=0`, Subsystem CUI; no C/Rust/Wasm/linker/toolchain). Temp dir `$env:TEMP\cdqn_des0_v2t26\` deleted before finishing.
- `C:\cdqn` read-only during probes.

## Verification matrix (M17-PE32PLUS, COVERED_DOMAIN only; SIMEMP sufficiency only)

### 1) Dependency check
- 13/13 PASS: m4..m16 `*.qrec4` validated (P|sha3-384, zero forbidden chars, no trailing LF, schema/order/digest/column sanity).

### 2) Positive PE32+ native execution (H=0: L2 == PE32+ exit)
Cross-target parity: `L2 == ELF64 (M11/M15) == PE32+ (M17)` on all 8/8 covered exit codes.

| case | source | qir2_bytes | pe32_bytes | L2 exit | PE32+ exit | U | tau | S_crit | S<=tau<=U | ok |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| PASS_ARITH_DIV_EUC | M11-mirror | 244 | 1024 | 34 | 34 | 8 | 8 | 1 | 1 | 1 |
| PASS_BRANCH_LOOP | M11-mirror | 276 | 1024 | 15 | 15 | 20 | 20 | 1 | 1 | 1 |
| PASS_LOGIC_SHIFT | M11-mirror | 308 | 1024 | 202 | 202 | 6 | 6 | 1 | 1 | 1 |
| PASS_CMP_MUL | M11-mirror | 260 | 1024 | 42 | 42 | 3 | 3 | 1 | 1 | 1 |
| P_EXT_FRAME_LOAD_STORE | M15-mirror | 228 | 1024 | 47 | 47 | 15 | 15 | 1 | 1 | 1 |
| P_EXT_MOVE_ASSERT | M15-mirror | 244 | 1024 | 9 | 9 | 2400162 | 2400162 | 1 | 1 | 1 |
| P_EXT_BRANCH_ASSERT | M15-mirror | 212 | 1024 | 7 | 7 | 1 | 1 | 1 | 1 | 1 |
| P_EXT_ARITH_CHAIN | M15-mirror | 324 | 1024 | 16 | 16 | 6 | 6 | 1 | 1 | 1 |

Positive: 8/8 PASS. `seal_reserve=800` unchanged.

### 3) Runtime traps (native PE32+ exit 127, no partial state commit, seal_reserve=800)
- T_DIV_BAD_WITNESS (E_DIV_EUC_WITNESS) PASS
- T_DIV_ZERO (E_DIV_ZERO) PASS
- T_WIDTH_OVERFLOW (E_WIDTH_OVERFLOW) PASS
- T_ASSERT_FAIL (E_CONTRACT_VIOLATION) PASS
- T_FRAME_OOB (E_FRAME_OOB) PASS

Runtime traps: 5/5 PASS.

### 4) Fail-closed validator gates (NO binary emitted)
- G_OPCODE_GT_22 (E_BAD_OPCODE) PASS
- G_NONZERO_RES_U16 (E_RESERVED_INST_FLAGS) PASS
- G_BAD_TRAILER_DIGEST (E_BAD_TRAILER_DIGEST) PASS
- G_TAINT_SECRET_BR (E_TAINT_BR) PASS
- G_TAINT_SECRET_ADDR (E_TAINT_SECRET_ADDR) PASS
- G_BUDGET_UREM_SHORTFALL (E_BUDGET_EXHAUSTED) PASS

Gates: 6/6 PASS.

### 5) Determinism & qrec4 validation
- QIR2 double-run byte-identical: PASS.
- PE32+ double-run byte-identical (TimeDateStamp=0): PASS.
- Receipt double-run byte-identical: PASS.
- TRACE_OFF == TRACE_ON: PASS (logical epoch 0).
- Qrecord v4 pe32sim-v1: UTF-8 no BOM/LF/no trailing LF/zero `{ } " %`/valid P|sha3-384; H=0. Fail-closed validator 6/6.

## 6) Obs-only native Windows exec benchmark (OBS-ONLY / UNCALIBRATED / EXCLUDED FROM H_pub)

Label: OBS-ONLY / UNCALIBRATED / EXCLUDED FROM H_pub. 200 iterations, 40 warmup excluded. Not in receipt/H_pub.

| benchmark | median_ns | min_ns | max_ns |
|---|---:|---:|---:|
| pe32_emit_validate_arith_div_euc | 18700 | 18200 | 44500 |
| pe32_emit_validate_frame_load_store | 18200 | 17900 | 53800 |
| native_win_exec_arith_div_euc | 8170800 | 6796400 | 11438900 |
| native_win_exec_frame_load_store | 7574500 | 6494700 | 11024400 |

M16 WSL2 native exec reference (obs-only): ~170,000,000 ns median (spawn overhead dominates 129-160 B guest code). PE32+ native Windows exec here is ~7-8 ms median (Windows process spawn overhead dominates 1024 B PE image).

## Totals

- Dep check: 13/13 pass
- Positive: 8/8 pass
- Runtime traps: 5/5 pass
- Validator gates: 6/6 pass
- Qrec4 fail-closed validator: 6/6 reject
- Matrix total: 19/19 pass, 0 fail
- `all_pass = 1`

## Receipt

- File: `Qnv2/receipts/m17-pe32plus-sim.qrec4`
- Bytes: `6667`
- sha3-384: `sha3-384:4ca4499f4485fe342cc6f5ff6594ceee62bca68e0537a7820749600d75cddd8bff4f1fd397df87fe230a33983c4faa5f`
- sha-256: `sha-256:c10cd07fe7b6b335b62efc8cfc2804558aeb6514a36bf2c847ccbc940ca38759`

## Scope / limits

- COVERED_DOMAIN / SIMEMP sufficiency only. No general proof. No global completeness claim.
- P_gap reduced 1->0 only for this 8-case covered subset (ELF64+PE32+). ARM64/Mach-O/RV64I remain uncovered.
- M11 cases are semantic mirrors (same names/exits/op coverage) with L2 metrics from this run; cross-target parity claim is on exit-code/H=0 behavior for the covered subset.
- Wall-clock numbers are OBS-ONLY / UNCALIBRATED / EXCLUDED FROM H_pub.
