---
layout: default
title: CDQN Qnv2 — des0.1 (Direct Native L1 Candidate)
description: Publication of cdqn des0.1, the M1 canonical receipt H_pub, empirical M1 bounds, and the Qcc alg_tag split.
version: 0.1
updated: 2026-12-20
author: Christophe Duy Quang Nguyen
license: Scaling Source License (SSL) 1.0
license_file: LICENSE.md
license_location: repository root
file_repo_path: docs/v2/des0_1.md
parent_repository: https://github.com/cdqdn5249/cdqn
permalink: /v2/des0_1.html
---

# `cdqn des0.1` (`des0-math-1`) — Direct Native L1 Candidate

**Status:** `CANDIDATE` working hypothesis under **Axiom 13**, referencing `docs/simemp.md` v1.5.1 and `docs/boc.md` v0.4.8. `des0.1` supersedes [`des0` v0.1]({{ '/v2/des0.html' | relative_url }}) at the specification level while keeping `Qnv2/CHARTER_DES0.md`, `Qnv2/profiles/des0-ref-0.json`, `Qnv2/receipts/m0-des0-math-0.json`, and all Qnv1 artifacts immutable. Qnv1 remains sealed at [`qnv1-archive`](https://github.com/cdqdn5249/cdqn/tree/qnv1-archive), commit `8230484d1660f67b7ce52e2b840a0a47cf294325`.

## Locked workflow

- **Direct native L1 machine bytes:** no `Wasm`/C/Rust runtime dependency and no `QnLang` frontend syntax required yet. L2 (`QnIR` v2 ~21-op law) targets the common integer core in `PE32+`/`ELF64`, with DCC-gated SoC extensions (`AVX2`, `AES-NI`, `SHA-NI`, `CUDA`, optional CRT/Ozaki-II) and a minimal `G0` seed bootstrap path.
- **No global completeness claim:** only `HOLE_FREE_CERT` and `COVERED_DOMAIN` for a declared finite domain; `UNRESOLVED`, `INCONCLUSIVE`, `BUDGET_EXHAUSTED`, and `FALSIFIED` are permanent typed outcomes.
- **Separate sign and remainders:** `Rep(s, w)` uses explicit `Sign::{Unsigned, Signed}` (no merged range); `r_euc` (Euclidean remainder) and `r_z` (zoom residual) are distinct fields.
- **Accumulating moves:** `qn_move` adds `delta` to both `U` and `tau` and never resets either; `d(a, a) = 0`; `hold`/`read`/`write`/`sync` costs are asymmetric.
- **Structural halting:** every operation strictly decreases `(u_rem, step_rem)`; every PASS trace satisfies `S_crit <= tau <= U`.
- **Three-level `Qn` hierarchy:** genesis basis `{0, 1}` with predicate `P` → `Qn_atom` `((v,w,s),(z,r_z),T_i,(U,tau))` → composed `Qn_tensor` (`+ shape`) / `Qn_boundary` (`+ lineage`) / upper `CAE-DAG`.
- **Accounting:** `U = U_op + U_move`; `S` steps; `tau` logical critical path; exact-rational L1 physical bounds `T_phys_max` and `T_phys_min` remain profile-relative and `uncalibrated` on `des0-ref-0`. The `M1` `PASS1` `S = 158` work-step residual is closed by `M2` (`S=3`, `U=160,tau=160` preserved).

## `M3` receipt — `m3-qir2-elf64`

Artifact: [`Qnv2/receipts/m3-qir2-elf64.json`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m3-qir2-elf64.json), canonical 3630-byte UTF-8 payload with no trailing newline. All 8 cases pass (4 PASS + 4 fail-closed/runtime-trap). QIR2 is lowered directly to raw native x86-64 `ELF64` bytes (no gcc/clang/as/ld/nasm/rustc/cargo/wasmtime; WSL2 `/usr/bin/python3` stdlib used only as temporary G0 byte-packer).

```text
H_pub = sha3-384:cff0336195ed5cefbc98457ce20350023978e90dee4f3bb34d606cca955d1a651e80ca3d7a2153b9576cdf188e8fffd2
H_pub = sha-256:0df49ed57a4e965c4fabc857ba62c176a492c03c8a8d4149ae3feec0643b3b77
```

Summary (8/8, native ELF64 `312-453 B`):

- QIR2 layout: 64B header (LE, `QIR2`, version=1, `alg_tag=1 sha3-384`, budgets/flags/counts/reserved=0) + 16B instructions (`op,flags,w,dst,a,b,imm,res:u16=0`) + `i64` const pool + trailer (`alg_tag u16, digest_len u16=48, sha3-384(header||code||const_pool)`).
- `PASS1` arith+DIV_EUC witness -> ELF64 exit `34` (453B). `PASS2` bounded loop -> exit `15` (316B). `PASS3` branchless secret-tainted select (`0xAA`) -> exit `170` (312B), no `BR`.
- `PASS4` deterministic rebuild: byte-identical QIR2 and ELF64, identical SHA3-384.
- `FAIL1` bad DIV_EUC witness -> native trap exit `127` (not 0/34). `FAIL2` reserved field non-zero, `FAIL3` secret `BR`, `FAIL4` bad trailer digest -> `REJECTION_BY_GATEWAY`, no binary emitted.
- Spec: [`Qnv2/QIR2_SPEC.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/QIR2_SPEC.md) (`res:u16=0` instruction-size fix recorded; 64B header offsets normative).

## Lemma ladder (canonical) - `L1-L6`, `Theta1-Theta3`, `K1`

Canonical source: [`Qnv2/LEMMAS_DES0_1.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/LEMMAS_DES0_1.md). Future lemma-verification tasks MUST read it in Step 0 and assert the exact lemma ID/statement.

| ID | Status | Scope / qualifier | Active qrec4 receipt |
|---|---|---|---|
| `L1 Rep(s,w)` exactness/zero-overflow closure | `RECEIPT_VERIFIED (M4-L1)` | `COVERED_DOMAIN` | `m4-l1-rep-closure.qrec4` |
| `L2` witnessed `DIV_EUC` isolation | `RECEIPT_VERIFIED (M5-L2)` | `COVERED_DOMAIN` | `m5-l2-div-euc.qrec4` |
| `L3` monotone `MOVE` / hold-zero | `RECEIPT_VERIFIED (M6-L3)` | `COVERED_DOMAIN` (symmetric read/write residual recorded) | `m6-l3-move-hold.qrec4` |
| `L4` step-level work-span & strict budget decrement | `RECEIPT_VERIFIED (M7-L4)` | `COVERED_DOMAIN` | `m7-l4-work-span.qrec4` |
| `L5` `Qcc §5` constant-time taint non-leakage | `RECEIPT_VERIFIED (M8-L5)` | `COVERED_DOMAIN` | `m8-l5-qcc-taint.qrec4` |
| `L6` frame bounds & zero-uninit safety | `RECEIPT_VERIFIED (M9-L6)` | `COVERED_DOMAIN` | `m9-l6-frame-bounds.qrec4` |
| `Theta1` structural halting / `S_crit <= tau <= U` / frame+taint safety | `RECEIPT_VERIFIED (M10-THETA1; CONDITIONAL des0-ref-0; COVERED_DOMAIN)` | finite composition only; no global completeness | `m10-theta1-composition.qrec4` |
| `Theta2` asymmetric tier `Price_tier` & crossover laws | `RECEIPT_VERIFIED (M12-THETA2; CONDITIONAL des0-ref-0; COVERED_DOMAIN)` | bounded finite sweep only; no general proof | `m12-theta2-price-tier.qrec4` |
| `Theta3` finite simulation lemma (`SIMEMP` sufficiency only) | `RECEIPT_VERIFIED (M11-THETA3; SIMEMP sufficiency only; COVERED_DOMAIN)` | bounded finite simulation only; no general proof | `m11-theta3-sim.qrec4` |
| `K1` bounded hybrid AI DAG obeys `Theta1` | `RECEIPT_VERIFIED (M13-K1; CONDITIONAL des0-ref-0; COVERED_DOMAIN)` | bounded finite DAG sweep only; no general proof | `m13-k1-hybrid-dag.qrec4` |

`BOC_Card` is **`v1 LOCKED CONTRACT (M18-BOC-CARD-V1)`** for future receipts `m18+` — see [`Qnv2/BOC_Card_v1_SPEC.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/BOC_Card_v1_SPEC.md) (fixed-column `C|` row, monotone `dcc_req` meet, `t_phys_proj` excluded from `H_pub`). Pre-`m18` receipts and rows remain `TENTATIVE / UNFIXED` historical archive (not rewritten); M16 audit records honest presence tags across `m4..m15`.

### M4-M10 receipt summaries (immutable JSON archive + active qrec4 canon)

M4-L1 receipt: [`Qnv2/receipts/m4-l1-rep-closure.json`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m4-l1-rep-closure.json) (3456 B; exhaustive `w∈{1,2,4}` 1656 + boundary `w∈{8,16,32,64}` 824 + invalid-input 28 = 2508 checks, 0 failures; `TRACE_OFF == TRACE_ON`).

```text
H_pub = sha3-384:064bb003972c65496d7a2539d20ff14f5b6a101b415b163ec96b4b3de4d005a504bfeac7d7300d2966485f8174fcc318
H_pub = sha-256:103f09ed58919af8d97693b0f6f587d5246373803a40d40ac0ad168af14b1c52
```

M5-L2 receipt: [`Qnv2/receipts/m5-l2-div-euc.json`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m5-l2-div-euc.json) (5990 B; exhaustive `w∈{1,2,4}` 2660 + boundary `w∈{8,16,32,64}` 1188 + INT_MIN/-1 21 + budget 3 + trunc 2 = 3874 exercised; adversarial 3018/3018 rejected; `r_z` preserved on 725/725 OK; 0 failures; `TRACE_OFF == TRACE_ON`).

```text
H_pub = sha3-384:4616ec3dcc3c87bd5f6da21f769afddf2b3c388f7d0a0c1068f24abd47a7a4eadad9a60693650cb7f2b05fadcfb21a7d
H_pub = sha-256:c77aa5b93d174a1c5e80caf641f17444809a8c199e42fb6397e0039de5ca40bc
```

M6-L3 receipt: [`Qnv2/receipts/m6-l3-move-hold.json`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m6-l3-move-hold.json) (4335 B; 6x6x4 matrix 144 + invalid 4 + 216 3-hop chains/1296 checks + 7 asymmetry/budget = 1451 checks, 0 failures; `U/tau` monotone, hold zero-cost, invalid/budget fail-closed; `read_d==write_d==158`, `sync_d==2400000`; `TRACE_OFF == TRACE_ON`).

```text
H_pub = sha3-384:0c84412b3fb2527ff82189fd79b4032c137adda19eb4895ca3f74a4e423bac9f187984ffa137e49fed6ad7c187ef8d5d
H_pub = sha-256:44ea5d62ada630db067b0efc10fffaea1cfd2073a556e4e9de0bd7ed3776f5bc
```

M7-L4 receipt: [`Qnv2/receipts/m7-l4-work-span.json`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m7-l4-work-span.json) (5373 B; 23 single-op checks + 7056 exhaustive JOIN pairs + 250 DAG/loop traces + 57 budget-boundary cases = 7386/7386 checks, 0 failures; `ΔS<=Δτ<=Δu`, strict decrement, `S<=τ<=U` preserved; `TRACE_OFF == TRACE_ON`).

```text
H_pub = sha3-384:2baa41a0877c5eb101b33faf0a1d0ed5e955afdeec998091631b4d8b8759f22088280d4ec061ccb9740abe05f201f311
H_pub = sha-256:75649cdf147772835fcbf7fd91dd49dbc2f1b5377d82abcd1e79e445cec97b92
```

M8-L5 receipt: [`Qnv2/receipts/m8-l5-qcc-taint.json`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m8-l5-qcc-taint.json) (4370 B; 48 taint-lattice checks + 22 gateway cases/11 rejects + 512 exhaustive branchless cases with 130816 pairwise non-interference comparisons = 131398/131398 checks, 0 failures; `Public=0<Secret=1`, `t'=t_a|t_b`, secret `BR`/address/`Q(reuse)`/`Q(bypass)` refused at gateway; `TRACE_OFF == TRACE_ON`).

```text
H_pub = sha3-384:f5bdb1e776595b750ef67d4345abdd0f200f045349e0016ad37f8334f156ac62f4a8fe10ac9bdbb5250b9b31ca822b49
H_pub = sha-256:36375381f4598473725022c2dfc47c8c42263b52da9cbb10cfa160bc3d7ebdc9
```

M9-L6 receipt: [`Qnv2/receipts/m9-l6-frame-bounds.json`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m9-l6-frame-bounds.json) (5545 B; 204 exhaustive small-frame bounds incl. `u64` wraparound + 4 alloc guards + 8 ownership/taint guards + 12 budget guards = 228/228 cases, 0 failures; `E_FRAME_OOB`/`E_ALLOC_BOUNDS`/`E_FRAME_CAP_EXCEEDED`/`E_INVALID_FID`/`E_USE_AFTER_FREE`/`E_DOUBLE_FREE`/`E_TAINT_SECRET_ADDR`/`E_BUDGET_EXHAUSTED` fail closed with memory unchanged; includes tentative `boc_card`; `TRACE_OFF == TRACE_ON`).

```text
H_pub = sha3-384:7b98dbbd5d383dfbf47e6bef583102b9289e20f5e2cf582262093555d893b5efdf5ef0e535648b7231fa568c12344fb2
H_pub = sha-256:fd30e00f1a0206761538af4cd897689cca21a4b30350f5429e876332951c7e93
```

M10-THETA1 receipt: [`Qnv2/receipts/m10-theta1-composition.json`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m10-theta1-composition.json) (13158 B, schema `des0.1/m10-theta1-receipt-v1`; conditional composition of `Theta1` from `L1-L6` + tentative `BOC_Card` compatibility meet over the declared finite domain under `des0-ref-0`). 6/6 dependency receipts byte/hash exact; 8977 cases / 154189 checks, 0 failures; `TRACE_OFF == TRACE_ON`. Conditional finite-domain `COVERED_DOMAIN` only; no unconditional/global promotion.

```text
H_pub = sha3-384:dcb60806e259136aab920583f322088e2cde28418a942a5274ac5ef5f4cd18798bfea848fcb1507f03d16d9d915aad04
H_pub = sha-256:3b76235da13b39cf025ee468f6c6b3e2d088703ebd7d8df7a1266067559bfdde
```

## QIR2_RECON_v1_1 (V2-T22, Axiom 13; no mutation of QIR2_SPEC.md)

[`Qnv2/QIR2_RECON_v1_1.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/QIR2_RECON_v1_1.md) is a versioned reconciliation spec (not a mutation of `QIR2_SPEC.md`).

- Canonical closed opcode table `0..=22` (23/23 unique, zero collision): `0..=12` identical to `QIR2_SPEC.md`; `13 ALLOC_FRAME`, `14 LOAD`, `15 STORE`, `16 MOVE` (HOLD/READ/WRITE/SYNC modes), `17 JOIN`, `18 ZOOM`, `19 HASH`, `20 SEND`, `21 RECV`, `22 ASSERT_CONTRACT`. M7-L4 historical sequential drift is recorded as superseded alias note only.
- `ALLOC_FRAME`/`L1` cost binding: historical M7-L4 (`alloc=1,L1=3`, total 1/1/1) and M9-L6 (`alloc_base=8,L1=4`, total 12/12/1) both preserved as valid historical positive costs (Axiom 13). Canonical future frame-aware binding when frame allocation is modeled: `ALLOC_FRAME = alloc_base + tier_lat[tier]` (`alloc_base=8, L1=4, DRAM=158`).
- `M6-L3` symmetric `read/write=158` residual preserved (not hidden/mutated). Canonical asymmetric tier schema for future probes (profile-relative): `HOLD d(t,t)=0`, cross-tier HOLD rejected, `READ d>=1`, `WRITE d_write>=1` (may differ), `SYNC` only to `NVM_SYNC` (`d_sync=2400000` dominates DRAM). T5 split remains profile-relative residual until hardware onboarding receipt lands.

## M11-M18 receipts (Qrecord v4 only)

- **M11-THETA3** ([`m11-theta3-sim.qrec4`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m11-theta3-sim.qrec4), 5097 B, schema `des0.1/theta3-v1`, `sha3-384:f87bc1bb743b788980235022901c43ccf9190012610e239a27ee22f23e403e59440c727ac4b5ad6b77a30eec12197862`): `Theta3` finite simulation (SIMEMP sufficiency only, `COVERED_DOMAIN`). 23/23 pass (dep 7/7, positive 4/4 ops 0..12 L2==ELF64 H=0, runtime traps 3/3, budget fail-closed 2/2, validator fail-closed 14/14), qrec4 fail-closed 6/6.
- **M12-THETA2** ([`m12-theta2-price-tier.qrec4`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m12-theta2-price-tier.qrec4), 6212 B, schema `des0.1/theta2-v1`, `sha3-384:84b8150c2ce0601a8e1cc7832a4e4bcce7d1d7211274fd00abde5339707d5e5bf76bcb2714a37d42c5127b16f4626197`): `Theta2` Price_tier/crossover (CONDITIONAL des0-ref-0, `COVERED_DOMAIN`). 221/221 pass (dep 8/8, cold 8/8, crossover 147/147, taint gate 4/4, batching 7/7, codec 8/8, tier 47/47), qrec4 fail-closed 6/6.
- **M13-K1** ([`m13-k1-hybrid-dag.qrec4`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m13-k1-hybrid-dag.qrec4), 4384 B, schema `des0.1/k1-v1`, `sha3-384:6449f4bbf38fcde989d87e39fd9d3ccb5754b118e266f84af8423d22ba6bfa2b1ee0a7edf1c42de62e1d2e84afad49cb`): `K1` bounded hybrid AI DAG obeys `Theta1` (CONDITIONAL des0-ref-0, `COVERED_DOMAIN`). 24/24 pass (dep 9/9, accept 5/5, reject 19/19, invariants PASS), qrec4 fail-closed 6/6. No live LLM/network.
- **M14-RECON** ([`m14-recon-des0-1.qrec4`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m14-recon-des0-1.qrec4), 4124 B, schema `des0.1/recon-v1`, `sha3-384:0d83be978dccc04dcfe3a7a453c8235fea5e8977e1e2e554f65d74f64037240193ac94d6fdd7c82ea23896d2e5e4e29e`): versioned reconciliation receipt (COVERED_DOMAIN). 38/38 pass (dep 10/10, bijection 23/23, invariants 23/23, hist 2/2, tier 8/8, fail-closed rules 5/5), qrec4 fail-closed 6/6.
- **M15-QIR2-EXT** ([`m15-qir2-ext-sim.qrec4`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m15-qir2-ext-sim.qrec4), 7014 B, schema `des0.1/qir2ext-v1`, `sha3-384:f59b9e80e334fc9cf167bd42600cde90f21d36da64c1097986be7ec244f4a008a4acf3679f6f537995b1a1d26774cb8a`): reconciled ops `13..=22` simulation (COVERED_DOMAIN, SIMEMP sufficiency only). 27/27 pass (dep 11/11, positive 9/9, traps 10/10, budget 2/2, gates 6/6), qrec4 fail-closed 6/6. ELF64 positives 129-160 B (guest code); L2==native H=0 for ELF subset.
- **M16-BOC-BENCH** ([`m16-boc-bench.qrec4`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m16-boc-bench.qrec4), 4244 B, schema `des0.1/bocbench-v1`, `sha3-384:72260cbe3bcd0850fba1fddd5b88ef23397470379123a3c91d884633659dd8f96bb5ff53c9489f9e20ccf57d7b3c190a`): unified BOC_Card audit + exact footprint benchmark (COVERED_DOMAIN). Dep 12/12, audit 12/12, footprint 8/8, qrec4 fail-closed 6/6.
- **M17-PE32PLUS** ([`m17-pe32plus-sim.qrec4`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m17-pe32plus-sim.qrec4), 6667 B, schema `des0.1/pe32sim-v1`, `sha3-384:4ca4499f4485fe342cc6f5ff6594ceee62bca68e0537a7820749600d75cddd8bff4f1fd397df87fe230a33983c4faa5f`): second native L1 target, `PE32+` x86-64 on Windows (COVERED_DOMAIN; SIMEMP sufficiency only). 19/19 pass (dep 13/13, positive 8/8 `L2 == ELF64 == PE32+` exit parity, runtime traps 5/5 native `127`, validator gates 6/6, qrec4 fail-closed 6/6). Minimal 1024 B images, `TimeDateStamp=0`, `KERNEL32.dll!ExitProcess`.
- **M18-BOC-CARD-V1** ([`m18-boc-card-v1.qrec4`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m18-boc-card-v1.qrec4), 4741 B, schema `des0.1/boccard-v1`, `sha3-384:71da4075595cc3cc819936ec3336b082071bc555a1e0d02daee2c9f3e4628300f589f48f1953dd81d43f57c7f9e019fa`): `BOC_Card` v1 locked contract + compatibility meet (COVERED_DOMAIN). 25/25 pass (dep 14/14, historical mapping 2/2, modes 4/4, monotone meet 9/9, DAG 1/1, fail-closed gates 9/9), qrec4 fail-closed 6/6.

## Active Qrecord v4 receipt index (`m4..m18`, active canon)

`Qnv2/Qrecord_v4_SPEC.md` locks direct positional Qrecord v4 (`*.qrec4`). Zero JSON chars (`{ } " %`), no dotted-path flattening; fixed-column domain rows + `P|sha3-384` digest. `m0..m10 *.json` remain immutable archive; v3 `*.qrecord` is `REJECTED_EXPERIMENT` (kept immutable). `m11+` emit `*.qrec4` ONLY (zero new `.json` files).

| Receipt | Bytes | `sha3-384` | Schema | Status |
|---|---:|---|---|---|
| m4-l1-rep-closure.qrec4 | 1118 | `sha3-384:386ba87df3e8a8f096924d7190ce3e3fd4d25b35e4eb1bb944b97544e386ed95cde7c96b4c62a43f1256d2374c8965f3` | `des0.1/l1-v1` | L1 RECEIPT_VERIFIED |
| m5-l2-div-euc.qrec4 | 1596 | `sha3-384:9cda51a32dab57c187e821f6794ed300ac29d2ffacb8885f6c07581aabc51cf6a43c54c5737f20f8961ad4ef45932d4b` | `des0.1/l2-v1` | L2 RECEIPT_VERIFIED |
| m6-l3-move-hold.qrec4 | 1630 | `sha3-384:9fd2fbca6ae1e19add72bf0b9f2437162ffe38e1e7abef1a087cd936a963a2ea78444e173de902e2d08dc0cb20275813` | `des0.1/l3-v1` | L3 RECEIPT_VERIFIED |
| m7-l4-work-span.qrec4 | 1354 | `sha3-384:767a63f672015ae361174fe7e1e4e097821a427cd808cf6fabfea46b11013fe49f65c5235edc3614c0ddbd0bb330111c` | `des0.1/l4-v1` | L4 RECEIPT_VERIFIED |
| m8-l5-qcc-taint.qrec4 | 1316 | `sha3-384:12c4a6bc450eda717405ee040b80437fd82a35cc3d0d2585eb7728022d47201503703a6a569d0c9ff191e52ff6c37b70` | `des0.1/l5-v1` | L5 RECEIPT_VERIFIED |
| m9-l6-frame-bounds.qrec4 | 1936 | `sha3-384:9b29791658111133252d4f6010c2dae81e6318d5deba1746bf20f0be288f04deb487eb29239291fadc46d587127007b0` | `des0.1/l6-v1` | L6 RECEIPT_VERIFIED |
| m10-theta1-composition.qrec4 | 6926 | `sha3-384:8542fda9f4f763c260961b1f8e977c72e7efb53ed64a138fbe344b3da66fb8218d0012cbc78afcdb7d84a5e98c927904` | `des0.1/theta1-v1` | Theta1 RECEIPT_VERIFIED (CONDITIONAL/COVERED_DOMAIN) |
| m11-theta3-sim.qrec4 | 5097 | `sha3-384:f87bc1bb743b788980235022901c43ccf9190012610e239a27ee22f23e403e59440c727ac4b5ad6b77a30eec12197862` | `des0.1/theta3-v1` | Theta3 RECEIPT_VERIFIED (SIMEMP sufficiency only/COVERED_DOMAIN) |
| m12-theta2-price-tier.qrec4 | 6212 | `sha3-384:84b8150c2ce0601a8e1cc7832a4e4bcce7d1d7211274fd00abde5339707d5e5bf76bcb2714a37d42c5127b16f4626197` | `des0.1/theta2-v1` | Theta2 RECEIPT_VERIFIED (CONDITIONAL/COVERED_DOMAIN) |
| m13-k1-hybrid-dag.qrec4 | 4384 | `sha3-384:6449f4bbf38fcde989d87e39fd9d3ccb5754b118e266f84af8423d22ba6bfa2b1ee0a7edf1c42de62e1d2e84afad49cb` | `des0.1/k1-v1` | K1 RECEIPT_VERIFIED (CONDITIONAL/COVERED_DOMAIN) |
| m14-recon-des0-1.qrec4 | 4124 | `sha3-384:0d83be978dccc04dcfe3a7a453c8235fea5e8977e1e2e554f65d74f64037240193ac94d6fdd7c82ea23896d2e5e4e29e` | `des0.1/recon-v1` | RECON RECEIPT_VERIFIED (COVERED_DOMAIN) |
| m15-qir2-ext-sim.qrec4 | 7014 | `sha3-384:f59b9e80e334fc9cf167bd42600cde90f21d36da64c1097986be7ec244f4a008a4acf3679f6f537995b1a1d26774cb8a` | `des0.1/qir2ext-v1` | QIR2EXT RECEIPT_VERIFIED (COVERED_DOMAIN) |
| m16-boc-bench.qrec4 | 4244 | `sha3-384:72260cbe3bcd0850fba1fddd5b88ef23397470379123a3c91d884633659dd8f96bb5ff53c9489f9e20ccf57d7b3c190a` | `des0.1/bocbench-v1` | BOCBENCH RECEIPT_VERIFIED (COVERED_DOMAIN) |
| m17-pe32plus-sim.qrec4 | 6667 | `sha3-384:4ca4499f4485fe342cc6f5ff6594ceee62bca68e0537a7820749600d75cddd8bff4f1fd397df87fe230a33983c4faa5f` | `des0.1/pe32sim-v1` | PE32PLUS RECEIPT_VERIFIED (SIMEMP sufficiency only/COVERED_DOMAIN) |
| m18-boc-card-v1.qrec4 | 4741 | `sha3-384:71da4075595cc3cc819936ec3336b082071bc555a1e0d02daee2c9f3e4628300f589f48f1953dd81d43f57c7f9e019fa` | `des0.1/boccard-v1` | BOCCARD v1 LOCKED CONTRACT (M18; COVERED_DOMAIN) |

## M16-BOC-BENCH summary (V2-T24)

- Unified BOC_Card audit (`m4..m15`, honest presence tags; no fabricated fields): m4-m7 `absent` (pre-BOC_Card), m8 `embedded_proof_card`, m9 `embedded_boc_card`, m10-m15 `policy_header_only`. `BOC_Card` remains **`TENTATIVE / UNFIXED`**.
- Exact deterministic footprint totals (integers only): qrec4 `m4..m15` = **42,707 B** (341,656 bits); qrec4 `m4..m10` = 15,876 B vs JSON `m4..m10` = 42,227 B (delta **-26,351 B**, -62.40%).
- M15 ELF64 positives (guest code): 129-160 B (P_EXT_FRAME_LOAD_STORE 150 B, P_EXT_MOVE_ASSERT 129 B, P_EXT_BRANCH_ASSERT 160 B, P_EXT_ARITH_CHAIN 147 B). M11 ELF64 positives: 2688-4992 B.
- Obs-only host benchmark medians (`uncalibrated / OBS-ONLY / excluded from H_pub`; 200 iters, 40 warmup excluded; log only): qrec4 validate m4 24,600 ns / m10 108,600 ns / m15 112,100 ns; qir2+ELF emit 14,000-18,000 ns; WSL2 native exec ~170 ms median (spawn overhead dominates 129-160 B guest code); sha3-384 64B/1KB/4KB 1,200/4,400/16,300 ns (sha-256 1,300/3,500/10,600 ns).

## M17-PE32PLUS summary (V2-T26)

- Second native L1 target: `PE32+` x86-64 on Windows. Direct raw-bytes emitter creates minimal **1024 B** images (DOS/PE32+ headers, single import `KERNEL32.dll!ExitProcess`, `TimeDateStamp=0`, Subsystem CUI); no C/Rust/Wasm/linker/toolchain.
- **19/19 pass:** deps 13/13; positive **8/8** (`L2 == ELF64 (M11/M15) == PE32+ (M17)` exit parity on the covered subset; `S_crit <= tau <= U`, `seal_reserve=800`); runtime traps **5/5** native exit `127` (`T_DIV_BAD_WITNESS`, `T_DIV_ZERO`, `T_WIDTH_OVERFLOW`, `T_ASSERT_FAIL`, `T_FRAME_OOB`); validator gates **6/6** (no binary emitted); qrec4 fail-closed **6/6**. Deterministic (`TimeDateStamp=0`) and `TRACE_OFF == TRACE_ON`.
- **`P_gap: 1 -> 0`** on the **8-case subset** over `R = {ELF64-x86_64, PE32+-x86_64}` only; `ARM64`/`Mach-O`/`RV64I` remain uncovered. Not a global completeness claim.
- Obs-only Windows `PE32+` exec medians **~7.6-8.2 ms** vs WSL2 **~170 ms**; emit+validate **~18.2-18.7 us** (200 iters, 40 warmup excluded). Strictly `OBS-ONLY / UNCALIBRATED / EXCLUDED FROM H_pub`; log only.

## M18-BOC-CARD-V1 summary (V2-T27)

- `BOC_Card` promoted from `TENTATIVE / UNFIXED` to **`v1 LOCKED CONTRACT (M18-BOC-CARD-V1)`** for `m18+` receipts; pre-`m18` historical receipts remain `TENTATIVE / UNFIXED` archive (not rewritten). Canonical contract: [`Qnv2/BOC_Card_v1_SPEC.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/BOC_Card_v1_SPEC.md).
- Fixed 12-column `C|` row: `C|<mode>|<target_id>|<family>|<dcc_req_kv>|<deps_csv>|<u_budget>|<tau_span>|<steps>|<space_bytes>|<t_phys_proj>|<outcome>`; closed `mode={build,check,find,compose}` and `outcome={COVERED_DOMAIN,HOLE_FREE_CERT,UNRESOLVED,INCONCLUSIVE,BUDGET_EXHAUSTED,FALSIFIED}`.
- **25/25 pass:** deps **14/14**; historical `m8`/`m9` lossless mapping **2/2**; all 4 modes **4/4**; monotone `dcc_req` meet **9/9** (idempotent, commutative, associative, `unset` top, exact `des0-ref-0` binding, conflict cases fail closed); acyclic DAG `L1..L6 -> Theta1 -> K1` **1/1**; fail-closed `REJECTION_BY_GATEWAY` gates **9/9** (unknown mode/outcome, wrong column count, negative budgets, conflicting meet, wall-clock `t_phys_proj` leak, cyclic deps, missing dep); qrec4 fail-closed **6/6**.
- `t_phys_proj` strictly `L1-only / uncalibrated / excluded from H_pub`; numeric/wall-clock values forbidden in `H_pub`.

## Open / unresolved (explicit)

- Native targets not yet covered: `ARM64`/`Mach-O`, `RV64I` (ELF64 x86-64 WSL2 covered by M3/M11/M15 subset; `PE32+` x86-64 Windows covered by M17 subset only).
- Physical calibration remains `uncalibrated` on `des0-ref-0` (`t_phys_proj` excluded from `H_pub`).
- `T_vram` (`UNDECIDABLE (NO_CUDA_SDK)`), cold NVMe read, and `wifi_rtt_loss` remain `UNRESOLVED`.
- M6-L3 symmetric `read/write=158` residual remains recorded (not mutated); asymmetric T5 split remains profile-relative until hardware onboarding receipt lands.
- `BOC_Card` v1 is locked for `m18+` (`BOC_Card_v1_SPEC.md`); pre-`m18` cards/rows remain `TENTATIVE / UNFIXED` historical archive. `M6-L3` T5 asymmetric split remains profile-relative.
- No general proof / no global completeness claim. Typed `UNRESOLVED/INCONCLUSIVE/BUDGET_EXHAUSTED/FALSIFIED` remain.

Full charter: [`Qnv2/CHARTER_DES0_1.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/CHARTER_DES0_1.md).

---

[Back to Qnv2 hub]({{ '/v2/' | relative_url }}) · [`Qnv2/` on GitHub](https://github.com/cdqdn5249/cdqn/tree/main/Qnv2) · [`qnv1-archive`](https://github.com/cdqdn5249/cdqn/tree/qnv1-archive)
