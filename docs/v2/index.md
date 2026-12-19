---
layout: default
title: Qnv2 — des0.1 / des0 v0.1 (Candidate)
description: Qnv2 theory hub for the candidate des0.1 specification, des0 v0.1 baseline, reference profile, M0 and M1 receipts.
version: 0.1
updated: 2026-12-19
author: Christophe Duy Quang Nguyen
license: Scaling Source License (SSL) 1.0
license_file: LICENSE.md
license_location: repository root
file_repo_path: docs/v2/index.md
parent_repository: https://github.com/cdqdn5249/cdqn
permalink: /v2/
---

# Qnv2 — `des0.1` Hub

Qnv2 is the **theory and receipts phase** that follows the frozen Qnv1 baseline. `cdqn des0.1` (`des0-math-1`) is a **`CANDIDATE`** working hypothesis under **Axiom 13** that supersedes `des0` v0.1 at the specification level and references `docs/simemp.md` v1.5.1 and `docs/boc.md` v0.4.8. The original `des0` v0.1 artifacts remain immutable.

**Implementation workflow: locked to direct native L1 machine bytes.** `des0.1` requires no Wasm/C/Rust runtime dependency and no QnLang frontend syntax yet; L2 targets native `PE32+`/`ELF64` integer cores with DCC-gated SoC extensions and a minimal `G0` seed bootstrap path.

## Entry points

- [des0.1 — direct native L1 charter and M1 receipt]({{ '/v2/des0_1.html' | relative_url }})
- [des0 v0.1 — superseded theory, baseline profile, and M0 receipt]({{ '/v2/des0.html' | relative_url }})
- [`Qnv2/` on GitHub](https://github.com/cdqdn5249/cdqn/tree/main/Qnv2) — `des0.1` charter, QIR2 spec, M3/M2/M1/M0 receipts, profiles, and community receipt schema
- [`QIR2_SPEC.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/QIR2_SPEC.md) — QIR2 v1 binary layout (`64B` header, `16B` instruction, SHA3-384 trailer)
- [`qnv1-archive`](https://github.com/cdqdn5249/cdqn/tree/qnv1-archive) — frozen Qnv1 baseline at commit `8230484d1660f67b7ce52e2b840a0a47cf294325`

## Quick facts

- **Core paradigm:** IR-as-Law, not IR-as-Pipeline; five layers `L0`–`L4`.
- **M3 `H_pub` (sha3-384):** `sha3-384:cff0336195ed5cefbc98457ce20350023978e90dee4f3bb34d606cca955d1a651e80ca3d7a2153b9576cdf188e8fffd2` (canonical 3630-byte JSON; 8/8 pass; QIR2->x86-64 ELF64, 312-453 B).
- **M2 `H_pub` (sha3-384):** `sha3-384:50c791292a1aef8bc24afa817c4a5a58b653be78897f1b4f3819a0b4f7e7510e6e0f4646dfd567788cc145b96fd94812` (canonical 23670-byte JSON; 15/15 pass, `Θ₂` 482/482 0-counterexample).
- **M1 `H_pub`:** `sha-256:4389a98cc95016759dd97872e66f6f822d77b830887321c8ac049af9b78b5224` (canonical 2470-byte UTF-8 payload; 11/11 cases pass).
- **M0 `H_pub`:** `sha-256:efc34e6ec67424daa24a4821dba3cf27154fc3c1b45a9ad929ce6c9a0d479b43` (canonical 1792-byte UTF-8 payload).
- **`Qcc` split:** `sha3-384:` primary Outer Ring custody / root KDF; `blake3:` non-secret node-local integrity only; `sha-256:` legacy M0/M1 floor.
- **Profile:** `des0-ref-0` (`uncalibrated`); cold NVMe read, `T_vram` (`UNDECIDABLE (NO_CUDA_SDK)`), and `wifi_rtt_loss` recorded as `UNRESOLVED`.
- **Community receipts:** language-neutral schema and falsification rule in [`Qnv2/receipts/community/README.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/community/README.md).

Qnv2 adds no code and does not mutate Qnv1. Repository: [https://github.com/cdqdn5249/cdqn](https://github.com/cdqdn5249/cdqn).
