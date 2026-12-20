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

## Lemma ladder (canonical) — `M4-L1`, `M5-L2`, `M6-L3`, `M7-L4`, `M8-L5`, `M9-L6`

Canonical source: [`Qnv2/LEMMAS_DES0_1.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/LEMMAS_DES0_1.md). Future lemma-verification tasks MUST read it in Step 0 and assert the exact lemma ID/statement.

- `L₁ Rep(s,w)` exactness/zero-overflow closure — **`RECEIPT_VERIFIED (M4-L1)`**.
- `L₂` witnessed `DIV_EUC` isolation — **`RECEIPT_VERIFIED (M5-L2)`**.
- `L₃` monotone `MOVE` / hold-zero — **`RECEIPT_VERIFIED (M6-L3)`**.
- `L₄` step-level work–span & strict budget decrement — **`RECEIPT_VERIFIED (M7-L4)`**.
- `L₅` `Qcc §5` constant-time taint non-leakage — **`RECEIPT_VERIFIED (M8-L5)`**.
- `L₆` frame bounds & zero-uninit safety — **`RECEIPT_VERIFIED (M9-L6)`**.
- `Θ₁` structural halting / `S_crit <= tau <= U` / frame+taint safety — **`RECEIPT_VERIFIED (M10-THETA1; CONDITIONAL des0-ref-0; COVERED_DOMAIN finite composition)`**. `Θ₂` — `0_COUNTEREXAMPLES (M2, 482 checks)`. `Θ₃` — `SKETCHED`. `K₁` — `HYPOTHESIS`.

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

M10-THETA1 receipt: [`Qnv2/receipts/m10-theta1-composition.json`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m10-theta1-composition.json) (13158 B, schema `des0.1/m10-theta1-receipt-v1`; conditional composition of `Θ₁` from `L₁–L₆` + tentative `BOC_Card` compatibility meet over the declared finite domain under `des0-ref-0`). 6/6 dependency receipts byte/hash exact; meet `{alg_tag: sha3-384, calibration: uncalibrated, taint_strict: true, frame_cap_enforced: true, zero_uninit: true}` (15 card pairs 0 conflicts; 64 finite binding vectors, 1 admissible / 63 rejected; 0 unsatisfied deps; `t_phys_proj` excluded from `H_pub`); 2801 serial traces / 8401 runs (2801 exact-budget halts; 5600 one-unit deficit runs typed `E_BUDGET_EXHAUSTED`; 13539 exact executed steps incl. 2801 `HALT`); 400 fork-join pairs preserve `S_crit <= tau <= U`; 64 atomic boundary/zero-cost cases; 3 composed witness programs (all-lemma witness `U=tau=186, S_crit=13`; branchless non-interference pair trace-identical/`Secret`; parallel join `(U,tau,S_crit)=(22,15,4)`); 22 fail-closed cases (state and `seal_reserve=800` unchanged); `TRACE_OFF == TRACE_ON`; total 8977 cases / 154189 checks, 0 failures. Recorded discrepancy: `M9-L6` `alloc_base=8, L1=4` (ALLOC cost 12) vs `M7-L4` `ALLOC_FRAME=1` / `L1=3`; invariant holds for both positive costs (not reconciled). Conditional finite-domain `COVERED_DOMAIN` only; no unconditional/global promotion.

```text
H_pub = sha3-384:dcb60806e259136aab920583f322088e2cde28418a942a5274ac5ef5f4cd18798bfea848fcb1507f03d16d9d915aad04
H_pub = sha-256:3b76235da13b39cf025ee468f6c6b3e2d088703ebd7d8df7a1266067559bfdde
```

`BOC_Card` (tentative, **`TENTATIVE / UNFIXED`**): proposed shape only — `mode ∈ {build, check, find}`, `family`, `dcc_req`, `deps`, `u_budget`/`space_bytes`/`duration`, and `L1`-only `t_phys_proj` excluded from `H_pub`. The `proof_card` inside M8-L5 and the `boc_card` inside M9-L6 are tentative `mode="check"` examples; builder/checker implementation is not chosen. `Qnv2/LEMMAS_DES0_1.md` now carries a tentative `BOC_Card` summary index across `L₁–L₆` grounded to `m4`–`m9` (the `m4`–`m7` rows summarize those immutable pre-`BOC_Card` receipts without altering their JSON files).

## Qrecord v4 active canon (V2-T18; direct positional, Axiom 13)

`Qnv2/Qrecord_v4_SPEC.md` locks direct positional Qrecord v4 (`*.qrec4`, l1-v1..theta1-v1) for `L1-L6,Theta1`. Zero JSON chars (`{ } " %`), no dotted-path flattening, no type prefixes; fixed-column domain rows + `P|sha3-384` digest. Sealed JSON `m0..m10` remains immutable archive.

Verification: 7/7 H=0 semantic equivalence vs sealed JSON (counts/bounds/totals/card metrics/error codes/ops/pcs/expected/observed/replay hashes/all_pass), 7/7 deterministic replay, 42/42 fail-closed rejections (6/6 per receipt), zero forbidden chars/BOM/CR/trailing LF.

| Receipt | JSON B | v3 B | v4 B | dB vs JSON | JSON lex | v4 lex | dTok vs JSON |
|---|---:|---:|---:|---:|---:|---:|---:|
| L1 m4 | 3456 | 3610 | 1118 | -67.65% | 1327 | 406 | -69.40% |
| L2 m5 | 5990 | 6149 | 1596 | -73.36% | 2085 | 651 | -68.78% |
| L3 m6 | 4335 | 4385 | 1630 | -62.40% | 1427 | 609 | -57.32% |
| L4 m7 | 5373 | 5342 | 1354 | -74.80% | 1874 | 544 | -70.97% |
| L5 m8 | 4370 | 4394 | 1316 | -69.89% | 1203 | 376 | -68.74% |
| L6 m9 | 5545 | 5601 | 1936 | -65.09% | 1757 | 674 | -61.64% |
| Theta1 m10 | 13158 | 13668 | 6926 | -47.36% | 3682 | 1679 | -54.40% |
| **TOTAL** | **42227** | **43149** | **15876** | **-62.40%** | **13355** | **4939** | **-63.02%** |

## Qrecord v3 check ? `REJECTED_EXPERIMENT` (V2-T16; V2-T17 audit cleanup)

`Qnv2/Qrecord_v3_SPEC.md` defines a self-describing, JSON-isomorphic Qrecord v3 candidate (no external codebook/contract mapping, no compression, no JSON-body wrapper). `L1-L6,Theta1` (`m4..m10`) `.qrecord` files were converted to v3 and verified isomorphic (7/7 equal to sealed JSON object/canonical bytes, 79 checks, 0 failures).

Token-proxy reduction vs canonical-minified JSON (regex lexical proxy): L1 36.17% (1327->847), L2 32.95% (2085->1398), L3 31.74% (1427->974), L4 35.49% (1874->1209), L5 35.58% (1203->775), L6 35.00% (1757->1142), Theta1 42.12% (3682->2131). **Rejected as replacement:** bytes were larger than canonical-minified JSON on 6/7 receipts (m4 +4.5%, m5 +2.7%, m6 +1.2%, m7 -0.6%, m8 +0.5%, m9 +1.0%, m10 +3.9%) and V2-T16 overwrote `.qrecord` filenames in place (Axiom-13/process defect; corrected by V2-T17 docs/index/boot normalization; bytes preserved).

V2-T13/V2-T15 v2b history: bespoke L6 was smaller (1767 B, -68.13%) but required a schema contract codebook; v2b-generic wrapped JSON verbatim. v2b bytes were overwritten in place by V2-T16 (historical hashes recorded in V2-T13/V2-T15 logs/index). Sealed JSON receipts remain authoritative/immutable. M10-THETA1 remains sealed/verified (`m10-theta1-composition.json`, 13158 B).

```text
L6 v3 full-file (current on-disk, rejected)      = sha3-384:cdf1ec7e2140bc7e599729cbbeaf6bc9704fe56487c3484cd16a34adc5b4d440766968e8199b3c3deb7e2333aa3124ee
Theta1 v3 full-file (current on-disk, rejected)  = sha3-384:1eea5a89450cdbb351a77075a103a1b8d353c5a6da7f1d9533b3c2686f24d013a400e018d1138b435ed084995ca22ea8
```

## `M2` receipt — `m2-des0-1`

Artifact: [`Qnv2/receipts/m2-des0-1.json`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m2-des0-1.json), canonical 23670-byte UTF-8 payload with no trailing newline. All 15 core cases pass (10 PASS + 5 typed fail-closed/gateway/budget cases, including replay); two from-scratch runs are byte-identical.

```text
H_pub = sha3-384:50c791292a1aef8bc24afa817c4a5a58b653be78897f1b4f3819a0b4f7e7510e6e0f4646dfd567788cc145b96fd94812
H_pub = sha-256:a03ea95e3d737c8ccf157533fb4badadadecc682b6f04e523aa00a197b7b7c5a
```

Summary (15/15, `Θ₂` 482/482, 0 counterexamples):

- M1 residual closed: `PASS1_ACCUM_MOVE_S3` gives `U=160, tau=160, S=3` (M1 `S=158 -> S=3`).
- `Θ₁`: `S_crit <= tau <= U` holds on passing states; budget exhaustion is fail-closed and preserves `seal_reserve=800`.
- `Qcc §5` / law checks: branchless secret-tainted select passes; secret-conditioned `BR` and secret-offset `LOAD` reject at gateway; `op_id` replay is idempotent (no double-charge); breaker/lease rejects are visible; `d(t,t,hold)=0`.
- `Θ₂` sweep (`0_COUNTEREXAMPLES`, 482 checks): cold bypass `Uf < Uf+H+L` for all `U_f>=0` (H,L>0); reuse/`Θ₂(2)` exact crossover `Uf=2*L` (handle) / `Uf=H+2*L` (hash), admission `Uf>2*L`; batching gain exact `(N-1)*F/N`; codec wins iff `U_enc+U_dec < DeltaU_move` (tie at equality).
- Residuals (recorded): hash-cost discrepancy (repo `hash_64b=989`, M1 medians `sha3-384=584/blake3=105/sha-256=857` ns, M2 static `779/140/1143`); asymmetric `read/write/sync` move matrix pending M3; cold NVMe read `UNRESOLVED`; `T_vram UNDECIDABLE`; `PASS7 RECV ack=0` vs standalone `RECV`.

## `M1` receipt — `m1-des0-1`

Artifact: [`Qnv2/receipts/m1-des0-1.json`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m1-des0-1.json), canonical 2470-byte UTF-8 payload with no trailing newline. All 11 cases pass (5 positive, 5 fail-closed, 1 replay); both from-scratch runs are byte-identical.

```text
H_pub = sha-256:4389a98cc95016759dd97872e66f6f822d77b830887321c8ac049af9b78b5224
```

Key verified states:

- `PASS1_ACCUM_MOVE`: add `1 U`, mul `1 U`, move `T3 -> T0` `158 U` accumulates to `U = 160`, `tau = 160`.
- `PASS2_SAME_TIER_HOLD`: `move(T3 -> T3)` charges `0 U`.
- `PASS3_DIV_EUC_AND_SIGNED`: unsigned `q=14, r_euc=2, r_z=0`; signed `q=-15, r_euc=5, r_z=0`.
- `PASS4_PARALLEL_AND_HALT`: fork-join verifies `S_crit = 1 <= tau = 1 < U = 2`; budgets strictly decrease to typed exhaustion.
- `PASS5_ZOOM_REUSE`: `z 0 -> 1 -> 2`, clean `(v, r_z)`, `r_euc` preserved, `U` monotone.
- `FAIL1_U8_256`: unsigned `u8` `250 + 10 = 260` rejected and signed `i8` `127 + 1 = 128` rejected; `FAIL2_BAD_WITNESS`, `FAIL3_DIV_ZERO`, `FAIL4_FREE_ZOOM`, `FAIL5_BUDGET_HALT` all fail closed.

## Empirical `M1` bounds (`des0-ref-0`)

Addendum: [`Qnv2/profiles/des0-ref-0-m1-addendum.json`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/profiles/des0-ref-0-m1-addendum.json). Values are empirical `pi_env` observations on the uncalibrated reference host (`SHA-NI=N`, `AVX2=Y`, 5 trials), not formal worst-case guarantees.

| Measurement | Median | Min–max |
|---|---:|---:|
| 4 KB warm cached read | 3254 ns | 3199–3455 ns |
| 4 KB buffered write | 3419 ns | 3348–3586 ns |
| 4 KB write + `sync_all()` | 1,442,320 ns | 1,407,260–1,518,245 ns |
| SHA-256, 64 B / 4096 B | 857 / 18,517 ns | 718–967 / 18,142–18,757 ns |
| SHA3-384, 64 B / 4096 B | 584 / 17,637 ns | 577–660 / 17,095–18,839 ns |
| BLAKE3, 64 B / 4096 B | 105 / 5,661 ns | 86–134 / 5,653–6,694 ns |

Same-run ADD baseline: 1 ns (integer-ns resolution). Cold NVMe read remains `UNRESOLVED`.

## `Qcc` + `alg_tag` split (December 2026 PQC, `M1`-backed)

| `alg_tag` | Role | Status |
|---|---|---|
| **`sha3-384:`** | Primary Outer Ring / `Qcc` custody and Inner-Ring root KDF | `FIPS 202`, 192-bit PQC collision margin, length-extension immune, 104 B/perm sponge rate; 1.47× faster than SHA-256 at 64 B on `des0-ref-0` |
| **`blake3:`** | Fast node-local non-secret `T_nvm` / local `CAE-DAG` integrity | Non-FIPS, 128-bit security target; strictly forbidden on secret-tainted `Q(reuse)` per `Qcc` §5; 8.2× faster at 64 B and 3.3× faster at 4 KB than SHA-256 |
| **`sha-256:`** | Legacy `M0`/`M1` interoperability floor | Used for M0 and M1 `H_pub`; not the future custody default |
| **`sha3-512:` / `sha-512:`** | Optional reserved tags | Speed `UNRESOLVED` on `des0-ref-0`; not selected by default |

Small `Qn_atom`s use exact canonical bytes; no unvetted cryptographic hash enters the `Qn` law. Hardware entropy (`RDRAND`/`RDSEED`) is strictly for `Qcc` ephemeral keys/nonces and non-secret local dynamic `Q(reuse)` tables (`arXiv:2612.15100`), never for `H_pub`. `T_vram` is `UNDECIDABLE (NO_CUDA_SDK)` and remains `UNRESOLVED`; nothing was installed.

## Next theoretical queue

`M10-THETA1` composed and verified `Theta_1` conditionally over the declared finite domain from verified `L₁–L₆` plus the tentative `BOC_Card` compatibility meet (`COVERED_DOMAIN` only; no unconditional/global promotion; `L₁–L₆` `RECEIPT_VERIFIED`; `Θ₁` `RECEIPT_VERIFIED (M10-THETA1; CONDITIONAL des0-ref-0)`). Next: `Theta_2` asymmetric tier `Price_tier` and `Q(reuse)`/`BLAKE3` phase transitions (M2 gives a bounded 0-counterexample sweep, not a general proof); `Theta_3` finite simulation lemma (M3 gives bounded QIR2->ELF64 evidence, not a general proof); `K₁` bounded hybrid DAG hypothesis remains `HYPOTHESIS`; small-`n` automated conjecture/counterexample loop. Candidate Qrecord v2b contract extension/amortization is a follow-up, not a locked format.

Full charter: [`Qnv2/CHARTER_DES0_1.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/CHARTER_DES0_1.md).

---

[Back to Qnv2 hub]({{ '/v2/' | relative_url }}) · [`Qnv2/` on GitHub](https://github.com/cdqdn5249/cdqn/tree/main/Qnv2) · [`qnv1-archive`](https://github.com/cdqdn5249/cdqn/tree/qnv1-archive)
