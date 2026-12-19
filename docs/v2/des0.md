---
layout: default
title: CDQN Qnv2 — des0 v0.1 (Language-Neutral Candidate)
description: Publication of the language-neutral cdqn des0 v0.1 candidate, des0-ref-0 baseline profile, M0 receipt H_pub, and community receipt guide.
version: 0.1
updated: 2026-12-19
author: Christophe Duy Quang Nguyen
license: Scaling Source License (SSL) 1.0
license_file: LICENSE.md
license_location: repository root
file_repo_path: docs/v2/des0.md
parent_repository: https://github.com/cdqdn5249/cdqn
permalink: /v2/des0.html
---

# `cdqn des0` v0.1 — Language-Neutral Candidate

**Status:** `CANDIDATE` working hypothesis under **Axiom 13**, referencing `docs/simemp.md` v1.5.1 and `docs/boc.md` v0.4.8. Qnv1 is frozen at annotated tag [`qnv1-archive`](https://github.com/cdqdn5249/cdqn/tree/qnv1-archive), commit `8230484d1660f67b7ce52e2b840a0a47cf294325`.

**Implementation language: `TBD / UNRESOLVED`.** `des0` does not lock the single tiny deterministic L2 verifier to Rust, Python, or any other language. `Wasm` is only the first portable target candidate, and `UDP`/`QUIC` only the candidate network semantics replacing `HTTP`/`HTTPS` semantics. This phase is theory and receipts only; `Qnv2/` contains no code or build files.

## Charter at a glance

The full language-neutral charter is [`Qnv2/CHARTER_DES0.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/CHARTER_DES0.md). Core points:

- **IR-as-Law, not IR-as-Pipeline:** five layers `L0`–`L4`; the trust anchor is a single tiny deterministic L2 verifier whose language is `TBD / UNRESOLVED`.
- **Six post-CMOS axes** with native local adaptation via `(contract_id, binding_version, tagged_ref)`: finite state `(bits, scale=(z,r))`, bounded control `(steps, halt)`, ordered tiers `T0..Tk` (software-visible transfers on opaque-cache CPUs), append-only causal frames + `fence`, bounded noisy channels, and PQC-agile `alg_tag` commitments.
- **Two-role hashing:** canonical `H_pub`/lineage is deterministic with no random seed; dynamic local `Q(reuse)` tables are hardware-seeded (`RDRAND`/`RDSEED`) and quarantined from `H_pub` and `U`. No `ETH`/`SETH` asymptotic dependence; finite bounds only.
- **`Qn` datum (`des0-math-0`):** core `(v,w), (z,r), T_i, (U,tau)` plus composed `shape` and boundary-only `lineage`; static erasure; span-vs-work split; `Q(bypass)`, handle-gated `Q(reuse)`, witness-checked `DIV_EUC`, frame/commit batching; falsifiable `Price_tier` conjecture (`U_rev`/`U_erase` deferred); Ozaki-II/CRT noted only as optional future L1 adapters (no hardcoded `FP64`).
- **Minimal L2 law (~21 ops):** `CONST, ADD, SUB, MUL, DIV_EUC, AND, OR, XOR, SHIFT, CMP`, `BR, JMP, HALT/RET`, `ALLOC_FRAME, LOAD, STORE, MOVE`, `HASH, SEND, RECV`, `ASSERT_CONTRACT`; pre-reserved receipt sealing and `op_id` idempotency.
- **Two-level DCC profiles:** monotone meet with `unset = top`.
- **Five explicit-frame logical-epoch patterns:** Circuit Breaker, Hysteresis, Bulkhead+Lease, Fallback Staircase, Shadow Switch.
- **Layered verification:** SIMEMP Tier-1 exact semantic `H_pub` channel plus BOC Tier-2 one-sided cost bounds; two-channel falsifiability. Concordance table maps finite rings/Euclidean/CRT, interval arithmetic, Hong–Kung/BSP/ATG, work–span/graded coeffects, Shannon/Merkle/PCC, and control theory into the law.

**M0 review rule (normative for future verifiers):** `qn_move` must **add** `move_delta` to the prior `u_work` and `tau_span`; it must **never reset** either accumulator.

## `des0-ref-0` measured baseline

Profile artifact: [`Qnv2/profiles/des0-ref-0.json`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/profiles/des0-ref-0.json). Calibration: `uncalibrated`.

| Property | Observed value |
|---|---|
| CPU / OS / RAM | Intel Core i7-8565U @ 1.80 GHz (8 logical cores); Windows 11 Home 10.0.26300; 15.8 GB |
| GPU / compute | NVIDIA GeForce GTX 1050 Ti with Max-Q Design, CUDA 12.2; Intel UHD Graphics 620; no NPU |
| Storage / network | NVMe `SAMSUNG MZVLB1T0HALR-00000` (953.87 GB); Wi-Fi `Intel Wireless-AC 9560` 160 MHz, 130 Mbps |
| CPU features | `AVX2=Y`, `AES-NI=Y`, `SHA-NI=N`, `AVX-512=N`, `SGX=N`, `RDRAND=Y`, `RDSEED=Y` |
| TPM 2.0 | `UNDECIDABLE (admin denied)` |
| Op costs (`U`) | add/mul/shl = 1, witness_div = 6, zoom_step = 4, hash_64b = 989 |
| Tier latencies (ns) | L1 = 3, L2 = 4, L3 = 30, DRAM = 158, UDP = 67000, NVM_SYNC = 2400000 |
| Unresolved | `T_vram: UNRESOLVED`; `wifi_rtt_loss: UNRESOLVED` |

Selected measured observations (approximate; empirical laptop timing with DVFS/OS jitter, not a formal worst-case bound): single ADD ~0.75 ns (probe2; probe1 1.47 ns); software SHA-256 of 64 B ~741.7 ns (989× ADD; SHA-NI absent); pointer chase L1/L2/L3/DRAM ~2.07 / 3.25 / 22.38 / 118.36 ns; UDP 64 B loopback ping-pong ~50.50 us median (p90 66.30 us); 4 KB buffered write ~221.5 us vs `sync_all()` ~1796.2 us per frame. Full measured median/min/max values and ratios are in the profile JSON. Host tools (`rustc` 1.100.0, `cargo` 1.100.0, `python` 3.12.10, `wasmtime` 45.0.0; z3/lean/clang/gcc absent) are recorded purely as observed environment, not dependencies.

## M0 receipt — `m0-des0-math-0`

Artifact: [`Qnv2/receipts/m0-des0-math-0.json`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/m0-des0-math-0.json). It is the canonical 1792-byte UTF-8 payload with no trailing newline. All 9 cases pass (5 positive, 4 fail-closed).

```text
H_pub = sha-256:efc34e6ec67424daa24a4821dba3cf27154fc3c1b45a9ad929ce6c9a0d479b43
```

The canonical payload excludes wall-time measurements, timestamps, and random seeds; replay from scratch produces identical bytes and the same `H_pub`.

## Community receipt guide

The language-neutral submission schema and falsification rule are documented in [`Qnv2/receipts/community/README.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/community/README.md). A submission is a JSON object with:

- `host_profile` — measured host profile (inline or reference to a profile such as `des0-ref-0`),
- `verdict` — `SUCCESS`, `FAILURE`, or `UNDECIDABLE`,
- `semantic_check` — exact canonical payload bytes/SHA-256 and case outcomes,
- `cost_receipt` — one-sided cost bounds and measured evidence (wall timings excluded from `H_pub`),
- `lineage_ref` — boundary reference to `qnv1-archive` (`8230484d1660f67b7ce52e2b840a0a47cf294325`) and the M0 `H_pub`.

A receipt is falsified by any semantic mismatch, case/tuple mismatch, contradiction of a declared one-sided cost bound, profile/method misrepresentation, wrong lineage, or failure of independent replay. Any language or host may submit; the canonical bytes and declared checks decide the outcome.

---

[Back to Qnv2 hub]({{ '/v2/' | relative_url }}) · [`Qnv2/` on GitHub](https://github.com/cdqdn5249/cdqn/tree/main/Qnv2) · [`qnv1-archive`](https://github.com/cdqdn5249/cdqn/tree/qnv1-archive)
