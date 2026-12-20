# V2-T24 — M16-BOC-BENCH Unified BOC_Card & Perf/Size Benchmark (Qrecord v4 only)

| Field | Value |
|---|---|
| Task | `V2-T24` |
| Status | Sealed |
| Baseline | `d1103a3d014b8b5930c7fbb4435d7c131c22cc53` (`HEAD == origin/main`) |
| Scope | Unified BOC_Card audit (m4..m15) + exact footprint/logical-duration benchmark + obs-only host perf; Qrecord v4 only. |
| Receipt | `Qnv2/receipts/m16-boc-bench.qrec4` (schema `bocbench-v1`) |
| Ledger | [`index.md`](index.md) |

## D(Session) / T260 gate (READ-ONLY)

- Preflight: `HEAD == origin/main == d1103a3d014b8b5930c7fbb4435d7c131c22cc53`, clean tree before this task.
- Frozen Qnv1 baseline unchanged: `qnv1-archive` -> `8230484d1660f67b7ce52e2b840a0a47cf294325`.
- DCC/BOC gate (recorded before editing): profile `des0-ref-0` (`uncalibrated`, `taint_strict=1`, `alg_tag=1:sha3-384`), `R={des0-ref-0}`, `ImplicitDeps=0`, checked `U_max/s_rem/seal_reserve=800/W_gate=20/taint/epoch(logical)/valid_until_epoch/breaker/d(t,t,hold)=0/alg_tag=1:sha3-384`.
- Step-0 read: `Qnv2/logs/CONTEXT_BOOT.md`, `Qnv2/logs/OPENCODE_RUNBOOK.md`, `Qnv2/logs/index.md`, `Qnv2/LEMMAS_DES0_1.md`, `Qnv2/Qrecord_v4_SPEC.md`.

## 1) Unified BOC_Card audit (m4..m15, exact honest presence; no fabricated fields)

| receipt | card_origin | mode | family | u_budget | tau_span | steps | space_bytes | qrec4_bytes | qrec4_bits | json_bytes | outcome |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---|
| m4 | absent | - | rep_closure | - | - | - | - | 1118 | 8944 | 3456 | COVERED_DOMAIN |
| m5 | absent | - | div_euc | - | - | - | - | 1596 | 12768 | 5990 | COVERED_DOMAIN |
| m6 | absent | - | move_hold | - | - | - | - | 1630 | 13040 | 4335 | COVERED_DOMAIN |
| m7 | absent | - | work_span | - | - | - | - | 1354 | 10832 | 5373 | COVERED_DOMAIN |
| m8 | embedded_proof_card | check | qcc_taint | 10 | 10 | 10 | 0 | 1316 | 10528 | 4370 | COVERED_DOMAIN |
| m9 | embedded_boc_card | check | frame_mem | 2996 | 2996 | 598 | 64 | 1936 | 15488 | 5545 | COVERED_DOMAIN |
| m10 | policy_header_only | composition | theta1_composition | 0 | 0 | 0 | 0 | 6926 | 55408 | 13158 | COVERED_DOMAIN |
| m11 | policy_header_only | - | simemp_sufficiency | - | - | - | - | 5097 | 40776 | - | COVERED_DOMAIN |
| m12 | policy_header_only | - | price_tier_crossover | - | - | - | - | 6212 | 49696 | - | COVERED_DOMAIN |
| m13 | policy_header_only | - | bounded_hybrid_dag | - | - | - | - | 4384 | 35072 | - | COVERED_DOMAIN |
| m14 | policy_header_only | - | qir2_recon_v1_1 | - | - | - | - | 4124 | 32992 | - | COVERED_DOMAIN |
| m15 | policy_header_only | - | qir2_ext_13_22 | - | - | - | - | 7014 | 56112 | - | COVERED_DOMAIN |

`BOC_Card` remains `TENTATIVE / UNFIXED`. No missing fields fabricated.

## 2) Exact footprint / logical-duration benchmark (deterministic integers; no wall clock)

### M11-THETA3 ELF64 positive programs (4/4)
| name | qir2_bytes | qir2_bits | elf64_bytes | elf64_bits | code_insts | U | tau | S_crit | frame_bytes | seal_reserve | S_crit<=tau<=U |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| PASS_ARITH_DIV_EUC | 244 | 1952 | 2688 | 21504 | 8 | 11 | 8 | 1 | 0 | 800 | 1 |
| PASS_BRANCH_LOOP | 308 | 2464 | 3712 | 29696 | 12 | 38 | 38 | 1 | 0 | 800 | 1 |
| PASS_LOGIC_SHIFT | 324 | 2592 | 3968 | 31744 | 13 | 13 | 13 | 1 | 0 | 800 | 1 |
| PASS_CMP_MUL | 388 | 3104 | 4992 | 39936 | 17 | 18 | 17 | 1 | 0 | 800 | 1 |

### M15-QIR2-EXT ELF64 positive programs (4/4)
| name | qir2_bytes | qir2_bits | elf64_bytes | elf64_bits | code_insts | U | tau | S_crit | frame_bytes | seal_reserve | S_crit<=tau<=U |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| P_EXT_FRAME_LOAD_STORE | 228 | 1824 | 150 | 1200 | 7 | 14 | 14 | 1 | 16 | 800 | 1 |
| P_EXT_MOVE_ASSERT | 244 | 1952 | 129 | 1032 | 8 | 2400162 | 2400162 | 1 | 0 | 800 | 1 |
| P_EXT_BRANCH_ASSERT | 212 | 1696 | 160 | 1280 | 6 | 2 | 2 | 1 | 0 | 800 | 1 |
| P_EXT_ARITH_CHAIN | 324 | 2592 | 147 | 1176 | 13 | 7 | 7 | 1 | 0 | 800 | 1 |

### Totals (exact)
- qrec4 m4..m15 total: **42707 bytes** (341656 bits), 12 receipts.
- qrec4 m4..m10 total: **15876 bytes** (127008 bits).
- JSON m4..m10 archive total (read-only): **42227 bytes** (337816 bits).
- Delta (qrec4 - json, m4..m10): **-26351 bytes** (-62.40%, integer basis points x100 = -6240).

## 3) Observation-only host perf benchmark (OBS-ONLY / UNCALIBRATED / EXCLUDED FROM H_pub)

**Label:** OBS-ONLY / UNCALIBRATED / EXCLUDED FROM H_pub. Profile `des0-ref-0` (uncalibrated). 200 iterations, 40 warmup excluded. Medians/min/max in ns. These timings are L1 telemetry only and are NOT in `m16-boc-bench.qrec4` and NOT in `H_pub`.

| benchmark | median_ns | min_ns | max_ns |
|---|---:|---:|---:|

| qrec4_validate_m4 | 24600 | 22300 | 41600 |
| qrec4_validate_m10 | 108600 | 105700 | 191100 |
| qrec4_validate_m15 | 112100 | 86700 | 320200 |
| qir2_validate_emit_arith_chain | 18000 | 17400 | 40900 |
| qir2_validate_emit_frame_load_store | 14000 | 13800 | 45700 |
| native_wsl2_exec_arith_chain | 170884300 | 154590200 | 235340800 |
| native_wsl2_exec_frame_load_store | 169949500 | 156748800 | 248045100 |
| sha3_384_64B | 1200 | 1100 | 1500 |
| sha3_384_1KB | 4400 | 4200 | 31700 |
| sha3_384_4KB | 16300 | 15300 | 36500 |
| sha256_64B | 1300 | 1200 | 17700 |
| sha256_1KB | 3500 | 3400 | 12300 |
| sha256_4KB | 10600 | 10400 | 69500 |

## 4) Determinism / qrec4 validation

- Dependency check: 12/12 PASS (m4..m15 qrec4, P|sha3-384/schema/order/digest/column).
- Receipt double-run byte-identical: PASS. TRACE_OFF == TRACE_ON.
- Qrecord v4 bocbench-v1: UTF-8 no BOM/LF/no trailing LF/zero `{ } " %`/valid P|sha3-384; H=0.
- Fail-closed validator 6/6 REJECTION_BY_GATEWAY.

## Totals

- Dep check: 12/12 pass
- BOC_Card audit rows: 12/12 pass (honest presence)
- Footprint rows: 8/8 pass
- Qrec4 fail-closed validator: 6/6 reject
- `all_pass = 1`

## Receipt

- File: `Qnv2/receipts/m16-boc-bench.qrec4`
- Bytes: `4244`
- sha3-384: `sha3-384:72260cbe3bcd0850fba1fddd5b88ef23397470379123a3c91d884633659dd8f96bb5ff53c9489f9e20ccf57d7b3c190a`
- sha-256: `sha-256:75bee1d2705221bc64350fa6d21a8b5d29808063e6d6c2a0493e382968953271`

## Scope / limits

- COVERED_DOMAIN / audit+benchmark only. No general proof. No global completeness claim.
- Wall-clock numbers are OBS-ONLY / UNCALIBRATED / EXCLUDED FROM H_pub (recorded only in this log).
- No existing receipt/spec/profile mutated (Axiom 13).
