# Qnv2 — `des0.1` Theory and Receipts (Direct Native L1)

Qnv2 begins after the frozen Qnv1 baseline. Qnv1 is sealed at annotated tag **`qnv1-archive`** on commit **`8230484d1660f67b7ce52e2b840a0a47cf294325`**; this directory is a **`CANDIDATE`** working hypothesis under **Axiom 13** and does not edit, normalize, or replace any Qnv1 file.

**Supersession under Axiom 13:** `cdqn des0.1` (`des0-math-1`, [`CHARTER_DES0_1.md`](CHARTER_DES0_1.md)) supersedes the original [`des0` v0.1](CHARTER_DES0.md) specification. The v0.1 charter, baseline profile, M0 receipt, and community receipt schema remain immutable.

**Implementation workflow: locked to direct native L1 machine bytes.** `des0.1` adds no Wasm/C/Rust runtime dependency and requires no QnLang frontend syntax yet; its L2 law targets the common integer core in native `PE32+`/`ELF64` with DCC-gated SoC extensions and a minimal `G0` seed bootstrap path. `Wasm` and `UDP`/`QUIC` remain historical candidates from `des0` v0.1.

## Contents

| Path | Purpose |
|---|---|
| [`CHARTER_DES0_1.md`](CHARTER_DES0_1.md) | `cdqn des0.1` (`des0-math-1`) charter: direct native L1 workflow, M0/M1 corrections, three-level `Qn` hierarchy, halting/timing law, proof rules, and `Qcc` + `alg_tag` split |
| [`LEMMAS_DES0_1.md`](LEMMAS_DES0_1.md) | Canonical `L1..L6` / `Θ₁..Θ₃` / `K₁` lemma source (exact IDs/statements/statuses); every future lemma-verification task MUST read it in Step 0 and assert the exact lemma ID & statement |
| [`BOC_Card_v1_SPEC.md`](BOC_Card_v1_SPEC.md) | Canonical `BOC_Card` v1 locked contract (M18, `boccard-v1`): fixed 12-column `C|` row, closed modes/outcomes, monotone `dcc_req` meet, `t_phys_proj` excluded from `H_pub`, fail-closed rules, non-mutating historical mapping |
| [`Qrecord_v4_SPEC.md`](Qrecord_v4_SPEC.md) | **ACTIVE CANON (V2-T18)** Qrecord v4 direct positional spec for `L1-L6,Theta1` (`*.qrec4`). Zero JSON chars, no dotted-path flattening, no type prefixes; H=0 vs sealed JSON; 62.40% smaller bytes / 63.02% fewer lex tokens (TOTAL). |
| [`Qrecord_v2b_SPEC.md`](Qrecord_v2b_SPEC.md) | **CANDIDATE** Qrecord v2b text grammar and scoped `des0.1/m9-l6` contract (no compression algorithm/tool); lossless decode contract for the alternative `L₆` text receipt |
| [`QIR2_SPEC.md`](QIR2_SPEC.md) | QIR2 v1 minimal binary spec (64B header, 16B instruction with `res:u16=0`, closed ops `0..=22`, SHA3-384 trailer, fail-closed rules) |
| [`receipts/m9-l6-frame-bounds.qrecord`](receipts/m9-l6-frame-bounds.qrecord) | **Current disk (V2-T16, REJECTED_EXPERIMENT v3 bytes):** 5601 bytes UTF-8, no trailing newline; full-file `sha3-384:cdf1ec7e2140bc7e599729cbbeaf6bc9704fe56487c3484cd16a34adc5b4d440766968e8199b3c3deb7e2333aa3124ee`, `sha-256:caebead78a234d2d38f8e511d34e0d94d0822d77966e5b245e1fe4ebdb7bdb8c`. Historical V2-T13 v2b-L6 bespoke (overwritten in place, Axiom-13/process defect): 1767 B, payload `sha3-384:9c110d6d...a8b01c`, full-file `sha3-384:09e681c1...c8a75d`. |
| [`receipts/m9-l6-frame-bounds.json`](receipts/m9-l6-frame-bounds.json) | Canonical M9-L6 receipt (5545 bytes UTF-8, no trailing newline); `L₆` frame bounds & zero-uninit safety verified (204 exhaustive bounds + 4 alloc guards + 8 ownership/taint guards + 12 budget guards = 228/228 cases, 0 failures; tentative `boc_card`; TRACE_OFF==TRACE_ON) |
| [`receipts/m10-theta1-composition.json`](receipts/m10-theta1-composition.json) | Canonical M10-THETA1 composition receipt (13158 bytes UTF-8, no trailing newline); `Θ₁` conditional finite-domain composition verified (6 dependency receipts + `BOC_Card` compatibility meet + 8401 serial runs + 400 fork-join pairs + 64 boundary cases + 3 witnesses + 22 fail-closed cases = 8977 cases / 154189 checks, 0 failures; TRACE_OFF==TRACE_ON) |
| [`receipts/m4-l1-rep-closure.qrec4`](receipts/m4-l1-rep-closure.qrec4) | **ACTIVE CANON (V2-T18, Qrecord v4 / l1-v1)** L1 direct positional receipt (1118 B, H=0 vs JSON; sha3-384:386ba87df3e8a8f096924d7190ce3e3fd4d25b35e4eb1bb944b97544e386ed95cde7c96b4c62a43f1256d2374c8965f3) |
| [`receipts/m5-l2-div-euc.qrec4`](receipts/m5-l2-div-euc.qrec4) | **ACTIVE CANON (V2-T18, Qrecord v4 / l2-v1)** L2 direct positional receipt (1596 B, H=0 vs JSON; sha3-384:9cda51a32dab57c187e821f6794ed300ac29d2ffacb8885f6c07581aabc51cf6a43c54c5737f20f8961ad4ef45932d4b) |
| [`receipts/m6-l3-move-hold.qrec4`](receipts/m6-l3-move-hold.qrec4) | **ACTIVE CANON (V2-T18, Qrecord v4 / l3-v1)** L3 direct positional receipt (1630 B, H=0 vs JSON; sha3-384:9fd2fbca6ae1e19add72bf0b9f2437162ffe38e1e7abef1a087cd936a963a2ea78444e173de902e2d08dc0cb20275813) |
| [`receipts/m7-l4-work-span.qrec4`](receipts/m7-l4-work-span.qrec4) | **ACTIVE CANON (V2-T18, Qrecord v4 / l4-v1)** L4 direct positional receipt (1354 B, H=0 vs JSON; sha3-384:767a63f672015ae361174fe7e1e4e097821a427cd808cf6fabfea46b11013fe49f65c5235edc3614c0ddbd0bb330111c) |
| [`receipts/m8-l5-qcc-taint.qrec4`](receipts/m8-l5-qcc-taint.qrec4) | **ACTIVE CANON (V2-T18, Qrecord v4 / l5-v1)** L5 direct positional receipt (1316 B, H=0 vs JSON; sha3-384:12c4a6bc450eda717405ee040b80437fd82a35cc3d0d2585eb7728022d47201503703a6a569d0c9ff191e52ff6c37b70) |
| [`receipts/m9-l6-frame-bounds.qrec4`](receipts/m9-l6-frame-bounds.qrec4) | **ACTIVE CANON (V2-T18, Qrecord v4 / l6-v1)** L6 direct positional receipt (1936 B, H=0 vs JSON; sha3-384:9b29791658111133252d4f6010c2dae81e6318d5deba1746bf20f0be288f04deb487eb29239291fadc46d587127007b0) |
| [`receipts/m10-theta1-composition.qrec4`](receipts/m10-theta1-composition.qrec4) | **ACTIVE CANON (V2-T18, Qrecord v4 / theta1-v1)** Theta1 direct positional receipt (6926 B, H=0 vs JSON; sha3-384:8542fda9f4f763c260961b1f8e977c72e7efb53ed64a138fbe344b3da66fb8218d0012cbc78afcdb7d84a5e98c927904) |
| [`receipts/m11-theta3-sim.qrec4`](receipts/m11-theta3-sim.qrec4) | **ACTIVE CANON (V2-T19, Qrecord v4 / theta3-v1)** Theta3 finite-simulation receipt (SIMEMP sufficiency only; 5097 B; sha3-384:f87bc1bb743b788980235022901c43ccf9190012610e239a27ee22f23e403e59440c727ac4b5ad6b77a30eec12197862; 23/23 matrix pass, COVERED_DOMAIN) |
| [`receipts/m12-theta2-price-tier.qrec4`](receipts/m12-theta2-price-tier.qrec4) | **ACTIVE CANON (V2-T20, Qrecord v4 / theta2-v1)** Theta2 Price_tier/crossover receipt (CONDITIONAL des0-ref-0; COVERED_DOMAIN; 6212 B; sha3-384:84b8150c2ce0601a8e1cc7832a4e4bcce7d1d7211274fd00abde5339707d5e5bf76bcb2714a37d42c5127b16f4626197; 221/221 matrix pass) |
| [`receipts/m13-k1-hybrid-dag.qrec4`](receipts/m13-k1-hybrid-dag.qrec4) | **ACTIVE CANON (V2-T21, Qrecord v4 / k1-v1)** K1 bounded hybrid AI DAG receipt (CONDITIONAL des0-ref-0; COVERED_DOMAIN; 4384 B; sha3-384:6449f4bbf38fcde989d87e39fd9d3ccb5754b118e266f84af8423d22ba6bfa2b1ee0a7edf1c42de62e1d2e84afad49cb; 24/24 matrix pass) |
| [`receipts/m14-recon-des0-1.qrec4`](receipts/m14-recon-des0-1.qrec4) | **ACTIVE CANON (V2-T22, Qrecord v4 / recon-v1)** Reconciliation receipt (des0.1; COVERED_DOMAIN; 4124 B; sha3-384:0d83be978dccc04dcfe3a7a453c8235fea5e8977e1e2e554f65d74f64037240193ac94d6fdd7c82ea23896d2e5e4e29e; 38/38 pass) |
| [`receipts/m15-qir2-ext-sim.qrec4`](receipts/m15-qir2-ext-sim.qrec4) | **ACTIVE CANON (V2-T23, Qrecord v4 / qir2ext-v1)** Reconciled QIR2 ops 13..=22 simulation receipt (COVERED_DOMAIN; 7014 B; sha3-384:f59b9e80e334fc9cf167bd42600cde90f21d36da64c1097986be7ec244f4a008a4acf3679f6f537995b1a1d26774cb8a; 27/27 pass) |
| [`receipts/m16-boc-bench.qrec4`](receipts/m16-boc-bench.qrec4) | **ACTIVE CANON (V2-T24, Qrecord v4 / bocbench-v1)** Unified BOC_Card audit + exact footprint benchmark (COVERED_DOMAIN; 4244 B; sha3-384:72260cbe3bcd0850fba1fddd5b88ef23397470379123a3c91d884633659dd8f96bb5ff53c9489f9e20ccf57d7b3c190a; dep 12/12, audit 12/12, footprint 8/8, fail-closed 6/6) |
| [`receipts/m17-pe32plus-sim.qrec4`](receipts/m17-pe32plus-sim.qrec4) | **ACTIVE CANON (V2-T26, Qrecord v4 / pe32sim-v1)** PE32+ x86-64 native L1 target (COVERED_DOMAIN; 6667 B; sha3-384:4ca4499f4485fe342cc6f5ff6594ceee62bca68e0537a7820749600d75cddd8bff4f1fd397df87fe230a33983c4faa5f; dep 13/13, pos 8/8, traps 5/5, gates 6/6, fc 6/6) |
| [`receipts/m18-boc-card-v1.qrec4`](receipts/m18-boc-card-v1.qrec4) | **ACTIVE CANON (V2-T27, Qrecord v4 / boccard-v1)** `BOC_Card` v1 locked contract + compatibility meet (COVERED_DOMAIN; 4741 B; sha3-384:71da4075595cc3cc819936ec3336b082071bc555a1e0d02daee2c9f3e4628300f589f48f1953dd81d43f57c7f9e019fa; dep 14/14, map 2/2, modes 4/4, meet 9/9, dag 1/1, gates 9/9, fc 6/6) |

| [`receipts/m4-l1-rep-closure.qrecord`](receipts/m4-l1-rep-closure.qrecord) ? [`receipts/m10-theta1-composition.qrecord`](receipts/m10-theta1-composition.qrecord) | **REJECTED_EXPERIMENT (V2-T16, Axiom 13 kept):** Qrecord v3 self-describing JSON-isomorphic receipts for `L1-L6,Theta1` (79 checks / 0 failures, 31.74%-42.12% token-proxy reduction) but **larger in bytes than minified JSON on 6/7 receipts** and overwritten in place over v2b filenames. See [`Qrecord_v3_SPEC.md`](Qrecord_v3_SPEC.md). |
| [`receipts/m8-l5-qcc-taint.json`](receipts/m8-l5-qcc-taint.json) | Canonical M8-L5 receipt (4370 bytes UTF-8, no trailing newline); `L₅` `Qcc` §5 constant-time taint non-leakage verified (48 lattice + 22 gateway/11 rejects + 512 branchless cases/130816 non-interference pairs = 131398/131398 checks, 0 failures; includes tentative `proof_card`; TRACE_OFF==TRACE_ON) |
| [`receipts/m7-l4-work-span.json`](receipts/m7-l4-work-span.json) | Canonical M7-L4 receipt (5373 bytes UTF-8, no trailing newline); `L₄` step-level work–span & strict budget decrement verified (23 op checks + 7056 JOIN pairs + 250 DAG/loop traces + 57 budget boundary = 7386/7386 checks, 0 failures; TRACE_OFF==TRACE_ON) |
| [`receipts/m6-l3-move-hold.json`](receipts/m6-l3-move-hold.json) | Canonical M6-L3 receipt (4335 bytes UTF-8, no trailing newline); `L₃` monotone `MOVE`/hold-zero verified (144 matrix + 4 invalid + 216 chains/1296 checks + 7 asymmetry/budget = 1451 checks, 0 failures; TRACE_OFF==TRACE_ON) |
| [`receipts/m5-l2-div-euc.json`](receipts/m5-l2-div-euc.json) | Canonical M5-L2 receipt (5990 bytes UTF-8, no trailing newline); `L₂` witnessed `DIV_EUC` isolation verified (3874 exercised: 2660 exhaustive + 1188 boundary + 21 INT_MIN/-1 + 3 budget + 2 trunc; 3018/3018 adversarial rejected; 0 failures; TRACE_OFF==TRACE_ON) |
| [`receipts/m4-l1-rep-closure.json`](receipts/m4-l1-rep-closure.json) | Canonical M4-L1 receipt (3456 bytes UTF-8, no trailing newline); `L₁` `Rep(s,w)` closure verified (1656 exhaustive + 824 boundary + 28 invalid-input, 0 failures, TRACE_OFF==TRACE_ON) |
| [`receipts/m3-qir2-elf64.json`](receipts/m3-qir2-elf64.json) | Canonical M3 receipt (3630 bytes UTF-8, no trailing newline); 8/8 cases pass, direct QIR2->x86-64 ELF64 (`312-453 B`), deterministic replay |
| [`receipts/m2-des0-1.json`](receipts/m2-des0-1.json) | Canonical M2 receipt payload (23670 bytes UTF-8, no trailing newline); 15/15 cases pass, `Θ₂` 482/482 0-counterexample sweep, deterministic replay |
| [`profiles/des0-ref-0-m2-addendum.json`](profiles/des0-ref-0-m2-addendum.json) | M2 static per-alg hash/op-cost reconciliation (`sha3-384=779, blake3=140, sha-256=1143`, `bit/cmp/br/jmp/alloc=1`, `W_gate=20`, `seal_reserve=800`, `d_hold=0`) and residual notes |
| [`receipts/m1-des0-1.json`](receipts/m1-des0-1.json) | Canonical M1 receipt payload (2470 bytes UTF-8, no trailing newline); 11/11 cases pass, deterministic replay |
| [`profiles/des0-ref-0-m1-addendum.json`](profiles/des0-ref-0-m1-addendum.json) | M1 empirical `pi_env` addendum for `des0-ref-0`: 4 KB cached read/write/`sync_all`, SHA-256/SHA3-384/BLAKE3, same-run ADD, and `T_vram` status |
| [`CHARTER_DES0.md`](CHARTER_DES0.md) | Superseded `des0` v0.1 charter (immutable): IR-as-Law, L0–L4, six post-CMOS axes, two-role hashing, `Qn` datum, ~21-op L2 law, DCC profiles, temporal patterns, SIMEMP/BOC layers, concordance |
| [`profiles/des0-ref-0.json`](profiles/des0-ref-0.json) | Measured uncalibrated reference host profile `des0-ref-0`: i7-8565U / GTX 1050 Ti Max-Q, measured median/min/max and ratios, `T_vram`/`wifi_rtt_loss` unresolved |
| [`receipts/m0-des0-math-0.json`](receipts/m0-des0-math-0.json) | Canonical M0 receipt payload (1792 bytes UTF-8, no trailing newline) |
| [`receipts/community/README.md`](receipts/community/README.md) | Language-neutral community receipt schema and falsification rule |

## Recorded public hashes

The canonical M9-L6 receipt `receipts/m9-l6-frame-bounds.json` is 5545 bytes and has:

```text
H_pub = sha3-384:7b98dbbd5d383dfbf47e6bef583102b9289e20f5e2cf582262093555d893b5efdf5ef0e535648b7231fa568c12344fb2
H_pub = sha-256:fd30e00f1a0206761538af4cd897689cca21a4b30350f5429e876332951c7e93
```

The canonical M10-THETA1 receipt `receipts/m10-theta1-composition.json` is 13158 bytes and has:

```text
H_pub = sha3-384:dcb60806e259136aab920583f322088e2cde28418a942a5274ac5ef5f4cd18798bfea848fcb1507f03d16d9d915aad04
H_pub = sha-256:3b76235da13b39cf025ee468f6c6b3e2d088703ebd7d8df7a1266067559bfdde
```

The current on-disk `receipts/m9-l6-frame-bounds.qrecord` (V2-T16 v3 bytes, **REJECTED_EXPERIMENT**; filename overwritten in place ? process defect) is 5601 bytes and has:

```text
full-file = sha3-384:cdf1ec7e2140bc7e599729cbbeaf6bc9704fe56487c3484cd16a34adc5b4d440766968e8199b3c3deb7e2333aa3124ee
full-file = sha-256:caebead78a234d2d38f8e511d34e0d94d0822d77966e5b245e1fe4ebdb7bdb8c
```

Historical V2-T13 v2b-L6 bespoke bytes (overwritten in place) were 1767 B, payload `sha3-384:9c110d6d...a8b01c`, full-file `sha3-384:09e681c1...c8a75d`, `sha-256:56a8e7c6...ea830` (see V2-T13 log).

The canonical M8-L5 receipt `receipts/m8-l5-qcc-taint.json` is 4370 bytes and has:

```text
H_pub = sha3-384:f5bdb1e776595b750ef67d4345abdd0f200f045349e0016ad37f8334f156ac62f4a8fe10ac9bdbb5250b9b31ca822b49
H_pub = sha-256:36375381f4598473725022c2dfc47c8c42263b52da9cbb10cfa160bc3d7ebdc9
```

The canonical M7-L4 receipt `receipts/m7-l4-work-span.json` is 5373 bytes and has:

```text
H_pub = sha3-384:2baa41a0877c5eb101b33faf0a1d0ed5e955afdeec998091631b4d8b8759f22088280d4ec061ccb9740abe05f201f311
H_pub = sha-256:75649cdf147772835fcbf7fd91dd49dbc2f1b5377d82abcd1e79e445cec97b92
```

The canonical M6-L3 receipt `receipts/m6-l3-move-hold.json` is 4335 bytes and has:

```text
H_pub = sha3-384:0c84412b3fb2527ff82189fd79b4032c137adda19eb4895ca3f74a4e423bac9f187984ffa137e49fed6ad7c187ef8d5d
H_pub = sha-256:44ea5d62ada630db067b0efc10fffaea1cfd2073a556e4e9de0bd7ed3776f5bc
```

The canonical M5-L2 receipt `receipts/m5-l2-div-euc.json` is 5990 bytes and has:

```text
H_pub = sha3-384:4616ec3dcc3c87bd5f6da21f769afddf2b3c388f7d0a0c1068f24abd47a7a4eadad9a60693650cb7f2b05fadcfb21a7d
H_pub = sha-256:c77aa5b93d174a1c5e80caf641f17444809a8c199e42fb6397e0039de5ca40bc
```

The canonical M4-L1 receipt `receipts/m4-l1-rep-closure.json` is 3456 bytes and has:

```text
H_pub = sha3-384:064bb003972c65496d7a2539d20ff14f5b6a101b415b163ec96b4b3de4d005a504bfeac7d7300d2966485f8174fcc318
H_pub = sha-256:103f09ed58919af8d97693b0f6f587d5246373803a40d40ac0ad168af14b1c52
```

The canonical M3 receipt `receipts/m3-qir2-elf64.json` is 3630 bytes and has:

```text
H_pub = sha3-384:cff0336195ed5cefbc98457ce20350023978e90dee4f3bb34d606cca955d1a651e80ca3d7a2153b9576cdf188e8fffd2
H_pub = sha-256:0df49ed57a4e965c4fabc857ba62c176a492c03c8a8d4149ae3feec0643b3b77
```

The canonical M2 receipt `receipts/m2-des0-1.json` is 23670 bytes and has:

```text
H_pub = sha3-384:50c791292a1aef8bc24afa817c4a5a58b653be78897f1b4f3819a0b4f7e7510e6e0f4646dfd567788cc145b96fd94812
H_pub = sha-256:a03ea95e3d737c8ccf157533fb4badadadecc682b6f04e523aa00a197b7b7c5a
```

The canonical M1 receipt `receipts/m1-des0-1.json` is 2470 bytes and has:

```text
H_pub = sha-256:4389a98cc95016759dd97872e66f6f822d77b830887321c8ac049af9b78b5224
```

The canonical M0 receipt `receipts/m0-des0-math-0.json` is 1792 bytes and has:

```text
H_pub = sha-256:efc34e6ec67424daa24a4821dba3cf27154fc3c1b45a9ad929ce6c9a0d479b43
```

`H_pub` is deterministic over the canonical payload bytes with no random seed, timestamp, wall-time field, or local hardware state. Wall timings and empirical addenda are deliberately excluded from canonical payloads; receipts are replayable.

## Status

- **Candidate, not frozen:** `des0.1` supersedes `des0` v0.1 under Axiom 13; both are CANDIDATE working hypotheses referencing `docs/simemp.md` v1.5.1 and `docs/boc.md` v0.4.8.
- **Qnv1 untouched:** `qnv1-archive` remains the final green Qnv1 baseline before Qnv2 work at `8230484d1660f67b7ce52e2b840a0a47cf294325`.
- **No code:** this directory intentionally contains no build files, source code, or runtime binaries.
- **Qrecord v2b candidate (`V2-T13`, historical v2b-L6 bytes overwritten):** V2-T13 produced an alternative `L6` text receipt 1767 B vs 5545 B M9-L6 JSON (-68.13%; 147/147 leaves byte-exact; frame round-trip 223 chunks, `H=0`), no compression. Scoped contract (2432 B) reuses; receipt+contract 4199 B (-24.27%) but spec+receipt 7570 B (+36.52%) as one-off first-read. Candidate only (Axiom 13). The v2b-L6 bytes were later overwritten in place by V2-T16 (process defect); current on-disk `.qrecord` bytes are v3/REJECTED_EXPERIMENT (see hash block above).
- **V2-T26 M17-PE32PLUS (PE32+ x86-64 second native L1 target, COVERED_DOMAIN):** `m17-pe32plus-sim.qrec4` (pe32sim-v1, 6667 B, sha3-384:4ca4499f4485fe342cc6f5ff6594ceee62bca68e0537a7820749600d75cddd8bff4f1fd397df87fe230a33983c4faa5f). Dep 13/13; pos 8/8 (L2==PE32+ H=0, cross-target parity L2==ELF64==PE32+ on covered subset); traps 5/5 (native exit 127); gates 6/6; fc 6/6. P_gap 1->0 for covered subset only. No new JSON. No global completeness.
- **V2-T27 M18-BOC-CARD-V1 (`BOC_Card` v1 locked contract + compatibility meet, COVERED_DOMAIN):** `Qnv2/BOC_Card_v1_SPEC.md`; `m18-boc-card-v1.qrec4` (boccard-v1, 4741 B, sha3-384:71da4075595cc3cc819936ec3336b082071bc555a1e0d02daee2c9f3e4628300f589f48f1953dd81d43f57c7f9e019fa). Dep 14/14; map 2/2; modes 4/4; meet 9/9; DAG 1/1; fail-closed gates 9/9; fc 6/6. `t_phys_proj` L1-only/excluded from H_pub. No new JSON. No global completeness.
- **V2-T24 M16-BOC-BENCH (unified BOC_Card audit + exact footprint/logical-duration benchmark, COVERED_DOMAIN):** `m16-boc-bench.qrec4` (bocbench-v1, 4244 B, sha3-384:72260cbe3bcd0850fba1fddd5b88ef23397470379123a3c91d884633659dd8f96bb5ff53c9489f9e20ccf57d7b3c190a). Dep 12/12; BOC_Card audit 12/12 (honest presence, TENTATIVE/UNFIXED); footprint 8/8; obs-only host perf in log only (excluded from H_pub). No new JSON. No global completeness.
- **V2-T23 M15-QIR2-EXT (reconciled QIR2 ops 13..=22 simulation, COVERED_DOMAIN):** `m15-qir2-ext-sim.qrec4` (qir2ext-v1, 7014 B, sha3-384:f59b9e80e334fc9cf167bd42600cde90f21d36da64c1097986be7ec244f4a008a4acf3679f6f537995b1a1d26774cb8a). Dep 11/11; pos 9/9; traps 10/10; budget 2/2; gates 6/6; fail-closed 6/6. No new JSON. No global completeness.
- **V2-T22 M14-RECON (versioned spec/cost reconciliation, des0.1, COVERED_DOMAIN):** `Qnv2/QIR2_RECON_v1_1.md` + `m14-recon-des0-1.qrec4` (recon-v1, 4124 B, sha3-384:0d83be978dccc04dcfe3a7a453c8235fea5e8977e1e2e554f65d74f64037240193ac94d6fdd7c82ea23896d2e5e4e29e). Canonical 0..=22 opcode table (JOIN=17, ASSERT_CONTRACT=22), ALLOC_FRAME/L1+M6 read/write residual reconciled; no mutation of QIR2_SPEC/old receipts.
- **V2-T21 M13-K1 (K1 bounded hybrid AI DAG obeys Theta1, CONDITIONAL des0-ref-0, COVERED_DOMAIN):** `m13-k1-hybrid-dag.qrec4` (k1-v1, 4384 B, sha3-384:6449f4bbf38fcde989d87e39fd9d3ccb5754b118e266f84af8423d22ba6bfa2b1ee0a7edf1c42de62e1d2e84afad49cb). Dep-check m4..m12 9/9; accept 5/5; reject 19/19; invariants PASS (S_crit<=tau<=U, seal_reserve unchanged, no partial commit, no double charge, W_gate once/op_id); fail-closed 6/6. No general proof / no global completeness.
- **V2-T20 M12-THETA2 (Theta2 Price_tier & crossover laws, CONDITIONAL des0-ref-0, COVERED_DOMAIN):** `m12-theta2-price-tier.qrec4` (theta2-v1, 6212 B, sha3-384:84b8150c2ce0601a8e1cc7832a4e4bcce7d1d7211274fd00abde5339707d5e5bf76bcb2714a37d42c5127b16f4626197). Cold Q(bypass) 8/8, crossover 147/147, taint gate 4/4, batching 7/7, codec 8/8, tier monotonicity 47/47; dep-check m4..m11 qrec4 8/8; M2 read-only cross-check (482 checks, 0 counterexamples). No general proof / no global completeness.
- **V2-T19 M11-THETA3 (Theta3 finite simulation, SIMEMP sufficiency only, COVERED_DOMAIN):** `m11-theta3-sim.qrec4` (theta3-v1, 5097 B, sha3-384:f87bc1bb743b788980235022901c43ccf9190012610e239a27ee22f23e403e59440c727ac4b5ad6b77a30eec12197862). QIR2 v1 ops 0..12 covered; L2-vs-ELF64 x86-64 (sys_exit) positive H=0 4/4, runtime traps 3/3, budget fail-closed 2/2, validator fail-closed 14/14, dep-check 7/7 m4..m10 qrec4, M3 historical cross-check 8/8 read-only. No general proof / no global completeness.
- **V2-T18 Qrecord v4 ACTIVE CANON (direct positional, L1-L6+Theta1):** `*.qrec4` (l1-v1..theta1-v1) generated with zero JSON chars / no dotted-path flattening / no type prefixes; H=0 semantic equivalence vs sealed JSON (7/7), deterministic replay 7/7, fail-closed 42/42. Size win 7/7: m4 1118 B (-67.65%), m5 1596 B (-73.36%), m6 1630 B (-62.40%), m7 1354 B (-74.80%), m8 1316 B (-69.89%), m9 1936 B (-65.09%), m10 6926 B (-47.36%); TOTAL 15876 B vs JSON 42227 B (-62.40%), lex tokens 4939 vs 13355 (-63.02%). Sealed JSON remains immutable archive; v3 qrecord remains rejected experiment.
- **V2-T16 Qrecord v3 ? `REJECTED_EXPERIMENT` (kept per Axiom 13):** self-describing JSON-isomorphic v3 was implemented for `L1-L6,Theta1` (`m4..m10`) and passed isomorphism+invariant tests (7/7, 79 checks, 0 failures; token-proxy reduction 31.74%-42.12%). **Rejected as replacement:** larger in bytes than canonical-minified JSON on 6/7 receipts (m4 +4.5%, m5 +2.7%, m6 +1.2%, m7 -0.6%, m8 +0.5%, m9 +1.0%, m10 +3.9%) and V2-T16 overwrote `.qrecord` filenames in place (Axiom-13/process defect; stale hash refs fixed by V2-T17). Sealed JSON receipts remain immutable hash artifacts.
- **V2-T15 Qrecord v2b-generic (historical, superseded):** lossless JSON-body envelope; verified but not token-efficient as a replacement. Historical hashes/sizes in V2-T15 log/index were true at `7f81b03` but the same filenames were later overwritten in place by V2-T16 (process defect).
- **Authoritative receipts:** sealed canonical JSON `m0..m10` receipts remain immutable archive. `V2-T14` `M10-THETA1` is sealed (`m10-theta1-composition.json`, 13158 B, verified). **Active canonical compact form (V2-T18):** `m4..m10` `*.qrec4` (Qrecord v4 direct positional, H=0 vs JSON). v3 `*.qrecord` is `REJECTED_EXPERIMENT` (kept immutable).
- **M10-THETA1 results (`Theta1`, conditional):**
- **M9-L6 results:** `L₆` (frame bounds & zero-uninit safety) verified on covered domain (204 exhaustive small-frame bounds incl. `u64` wraparound + 4 alloc guards + 8 ownership/taint guards + 12 budget guards = 228/228 cases, 0 failures); `ALLOC_FRAME` zero-initializes, `0<bytes<=cap`, `live_bytes+cap<=frame_cap`; `LOAD`/`STORE` require live `fid`, `Public` offset and exact bounds (`E_FRAME_OOB` fail-closed with memory unchanged); `DROP`/double-drop/use-after-free/secret-offset/budget shortfall fail closed; tentative `boc_card` included; TRACE_OFF==TRACE_ON.
- **M8-L5 results:** `L₅` (`Qcc` §5 constant-time taint non-leakage) verified on covered domain (48 lattice checks + 22 gateway cases/11 rejects + 512 exhaustive branchless cases with 130816 pairwise non-interference comparisons = 131398/131398 checks, 0 failures); taint lattice `Public=0<Secret=1` with `t'=t_a|t_b` (0 leaks), secret `BR`/address/`Q(reuse)`/`Q(bypass)` refused at gateway, branchless select value-correct and trace-identical across secret inputs; tentative `proof_card` included; TRACE_OFF==TRACE_ON.
- **M7-L4 results:** `L₄` (step-level work–span & strict budget decrement) verified on covered domain (23 single-op checks + 7056 exhaustive JOIN pairs + 250 DAG/loop traces + 57 budget-boundary cases = 7386/7386 checks, 0 failures); `ΔS<=Δτ<=Δu`, strict `(u_rem,s_rem)` decrement, `S<=τ<=U` at every transition, JOIN preserves `S<=τ<=U`, budget exhaustion fail-closed with `seal_reserve` unchanged; TRACE_OFF==TRACE_ON.
- **M6-L3 results:** `L₃` (monotone `MOVE` / hold-zero) verified on covered domain (144 tier/mode matrix + 4 invalid/mismatch + 216 3-hop chains/1296 checks + 7 asymmetry/budget = 1451 checks, 0 failures); `U/tau` monotone/accumulating, hold zero-cost, invalid moves/budgets fail closed; `read_d==write_d==158` vs `sync_d==2400000` (NVM_SYNC barrier; full T5 split tracked in M1/M2 addenda); TRACE_OFF==TRACE_ON.
- **M5-L2 results:** `L₂` (witnessed `DIV_EUC` isolation) verified on covered domain (2660 exhaustive `w∈{1,2,4}` + 1188 boundary `w∈{8,16,32,64}` + 21 INT_MIN/-1 + 3 budget + 2 trunc = 3874 exercised; 3018/3018 adversarial witnesses rejected; `r_z` preserved on 725/725 OK; 0 failures); `b==0`/bad witness/quotient overflow/budget fail closed; TRACE_OFF==TRACE_ON.
- **M4-L1 results:** `L₁` (`Rep(s,w)` closure) verified on covered domain (1656 exhaustive `w∈{1,2,4}` + 824 boundary `w∈{8,16,32,64}` + 28 invalid-input = 2508 checks, 0 failures); overflow/invalid-input fail closed with typed errors; observation-only diagnostics do not affect canonical `H_pub` (TRACE_OFF==TRACE_ON).
- **M3 results:** all 8 cases pass (4 PASS + 4 fail-closed/runtime-trap cases); direct QIR2->native x86-64 `ELF64` emission (312-453 B) with validator-gated reject/no-binary paths and deterministic rebuild.
- **M2 results:** all 15 cases pass (10 PASS + 5 typed fail-closed/gateway/budget cases, including replay); M1 `PASS1` work-step residual is closed (`S=158 -> S=3`, `U=160,tau=160` preserved). `Θ₂` sweep: 482 checks, 0 counterexamples (cold bypass, reuse/`Θ₂(2)` crossover, batching, codec).
- **M1 results:** all 11 cases pass (5 positive, 5 fail-closed, 1 deterministic replay); `PASS1_ACCUM_MOVE` confirms accumulated `U = 160`, `tau = 160`; the M1 `S = 158` residual is closed by M2.
- **`Qcc` split:** `sha3-384:` primary Outer Ring custody / root KDF; `blake3:` only non-secret node-local integrity and forbidden on secret-tainted `Q(reuse)`; `sha-256:` legacy M0/M1 floor.
- **Community receipts:** any language or host may submit according to `receipts/community/README.md`; the schema records `host_profile`, `verdict`, `semantic_check`, `cost_receipt`, and `lineage_ref`.
- **Unresolved:** cold NVMe read, `T_vram` (`UNDECIDABLE (NO_CUDA_SDK)`), `wifi_rtt_loss`, asymmetric `read/write/sync` move-cost matrix pending M3, and `PASS7 RECV ack=0` vs standalone `RECV` remain explicitly unresolved/residual.

## Task Logs

- Session/agent entrypoints: [`logs/CONTEXT_BOOT.md`](logs/CONTEXT_BOOT.md) and [`logs/OPENCODE_RUNBOOK.md`](logs/OPENCODE_RUNBOOK.md).
- Task receipts are tracked in [`logs/index.md`](logs/index.md). **Mandatory per-task log rule:** every future `Qnv2` task MUST write a log under `Qnv2/logs/` and update `Qnv2/logs/index.md` before sealing. The ledger includes backfilled logs for `V2-T01` and `V2-T02` and the establishing log for `V2-T03`. Logs are documentation only and never modify sealed charters, profiles, receipts, or Qnv1 artifacts.

GitHub Pages entry points for this material are published under [`docs/v2/`](../docs/v2/index.md).
