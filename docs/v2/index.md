---
layout: default
title: Qnv2 - des0.1 / des0 v0.1 (Candidate)
description: Qnv2 theory hub for the candidate des0.1 specification, des0 v0.1 baseline, reference profile, and M0-M18 receipts.
version: 0.1
updated: 2026-12-21
author: Christophe Duy Quang Nguyen
license: Scaling Source License (SSL) 1.0
license_file: LICENSE.md
license_location: repository root
file_repo_path: docs/v2/index.md
parent_repository: https://github.com/cdqdn5249/cdqn
permalink: /v2/
---

# Qnv2 - `des0.1` Hub

Qnv2 is the **theory and receipts phase** that follows the frozen Qnv1 baseline. `cdqn des0.1` (`des0-math-1`) is a **`CANDIDATE`** working hypothesis under **Axiom 13** that supersedes `des0` v0.1 at the specification level and references `docs/simemp.md` v1.5.1 and `docs/boc.md` v0.4.8. The original `des0` v0.1 artifacts remain immutable.

**Implementation workflow: locked to direct native L1 machine bytes.** `des0.1` requires no Wasm/C/Rust runtime dependency and no QnLang frontend syntax yet; L2 targets native `PE32+`/`ELF64` integer cores with DCC-gated SoC extensions and a minimal `G0` seed bootstrap path.

## Entry points

- [des0.1 - direct native L1 charter, lemma ladder, and M0-M16 receipts]({{ '/v2/des0_1.html' | relative_url }})
- [des0 v0.1 - superseded theory, baseline profile, and M0 receipt]({{ '/v2/des0.html' | relative_url }})
- [`Qnv2/` on GitHub](https://github.com/cdqdn5249/cdqn/tree/main/Qnv2) - `des0.1` charter, QIR2 spec/reconciliation, M0-M18 receipts, profiles, and community receipt schema
- [`QIR2_SPEC.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/QIR2_SPEC.md) - QIR2 v1 binary layout (`64B` header, `16B` instruction, SHA3-384 trailer)
- [`QIR2_RECON_v1_1.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/QIR2_RECON_v1_1.md) - versioned reconciliation (canonical closed opcodes `0..=22`, cost/tier binding; Axiom 13, does not mutate QIR2_SPEC)
- [`BOC_Card_v1_SPEC.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/BOC_Card_v1_SPEC.md) - locked `BOC_Card` v1 contract (`boccard-v1`; fixed-column `C|` row, monotone `dcc_req` meet, `t_phys_proj` excluded from `H_pub`)
- [`qnv1-archive`](https://github.com/cdqdn5249/cdqn/tree/qnv1-archive) - frozen Qnv1 baseline at commit `8230484d1660f67b7ce52e2b840a0a47cf294325`

## Quick facts

- **Lemma/theorem ladder (`COVERED_DOMAIN`):** `L1-L6` `RECEIPT_VERIFIED`; `Theta1/Theta2/K1` `RECEIPT_VERIFIED (CONDITIONAL des0-ref-0; COVERED_DOMAIN)`; `Theta3` `RECEIPT_VERIFIED (SIMEMP sufficiency only; COVERED_DOMAIN)`. No general proof, no global completeness claim.
- **Active canonical receipts (Qrecord v4, `*.qrec4` only for new):** `m4..m18` (m4-m10 L1-L6/Theta1, m11 Theta3, m12 Theta2, m13 K1, m14 RECON, m15 QIR2EXT, m16 BOCBENCH, m17 PE32PLUS, m18 BOCCARD). `m0..m10 *.json` remain immutable archive; v3 `*.qrecord` is `REJECTED_EXPERIMENT`. No new JSON receipts.
- **M16 footprint (exact, deterministic):** qrec4 `m4..m15` = 42,707 B (341,656 bits); `m4..m10` qrec4 15,876 B vs JSON 42,227 B (-62.40%). M15 ELF64 positives 129-160 B (guest code); WSL2 host exec median ~170 ms is OBS-ONLY/UNCALIBRATED and excluded from `H_pub`.
- **M17-PE32PLUS (second native L1 target):** `m17-pe32plus-sim.qrec4` (6667 B, `sha3-384:4ca4499f4485fe342cc6f5ff6594ceee62bca68e0537a7820749600d75cddd8bff4f1fd397df87fe230a33983c4faa5f`). 19/19 pass (8/8 positive `L2 == ELF64 == PE32+` exit parity, 5/5 native traps `127`, 6/6 validator gates, 13/13 deps, 6/6 qrec4 fail-closed). `P_gap: 1 -> 0` only on the 8-case subset over `R = {ELF64-x86_64, PE32+-x86_64}`; `ARM64`/`Mach-O`/`RV64I` remain uncovered. Obs-only Windows `PE32+` exec ~7.6-8.2 ms vs WSL2 ~170 ms; emit+validate ~18.2-18.7 us; `OBS-ONLY / UNCALIBRATED / EXCLUDED FROM H_pub`.
- **M18-BOC-CARD-V1 (`BOC_Card` v1 locked contract):** `BOC_Card` promoted from `TENTATIVE / UNFIXED` to **`v1 LOCKED CONTRACT (M18-BOC-CARD-V1)`** for `m18+`; historical receipts remain `TENTATIVE / UNFIXED` archive. `m18-boc-card-v1.qrec4` (4741 B, `sha3-384:71da4075595cc3cc819936ec3336b082071bc555a1e0d02daee2c9f3e4628300f589f48f1953dd81d43f57c7f9e019fa`): 25/25 pass (14/14 deps, 2/2 m8/m9 lossless mapping, 4/4 modes, 9/9 monotone `dcc_req` meet, 1/1 acyclic DAG, 9/9 fail-closed gates, 6/6 qrec4 fail-closed). `t_phys_proj` strictly `L1-only / uncalibrated / excluded from H_pub`.
- **M3 `H_pub` (sha3-384):** `sha3-384:cff0336195ed5cefbc98457ce20350023978e90dee4f3bb34d606cca955d1a651e80ca3d7a2153b9576cdf188e8fffd2` (canonical 3630-byte JSON; 8/8 pass; QIR2->x86-64 ELF64, 312-453 B).
- **M1 `H_pub`:** `sha-256:4389a98cc95016759dd97872e66f6f822d77b830887321c8ac049af9b78b5224` (canonical 2470-byte UTF-8 payload; 11/11 cases pass).
- **M0 `H_pub`:** `sha-256:efc34e6ec67424daa24a4821dba3cf27154fc3c1b45a9ad929ce6c9a0d479b43` (canonical 1792-byte UTF-8 payload).
- **`Qcc` split:** `sha3-384:` primary Outer Ring custody / root KDF; `blake3:` non-secret node-local integrity only; `sha-256:` legacy M0/M1 floor.
- **Profile:** `des0-ref-0` (`uncalibrated`); cold NVMe read, `T_vram` (`UNDECIDABLE (NO_CUDA_SDK)`), and `wifi_rtt_loss` recorded as `UNRESOLVED`. `ARM64`/`Mach-O`/`RV64I`, physical calibration, and the `M6-L3` T5 asymmetric split remain open.
- **Community receipts:** language-neutral schema and falsification rule in [`Qnv2/receipts/community/README.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/community/README.md).

Qnv2 adds no code and does not mutate Qnv1. Repository: [https://github.com/cdqdn5249/cdqn](https://github.com/cdqdn5249/cdqn).
