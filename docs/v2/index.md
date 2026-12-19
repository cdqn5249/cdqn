---
layout: default
title: Qnv2 — des0 v0.1 (Candidate)
description: Qnv2 theory hub for the language-neutral des0 v0.1 candidate, reference profile, and M0 receipt.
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

# Qnv2 — `des0` v0.1 Hub

Qnv2 is the **language-neutral theory and receipts phase** that follows the frozen Qnv1 baseline. `cdqn des0` v0.1 is a **`CANDIDATE`** working hypothesis under **Axiom 13**, referencing `docs/simemp.md` v1.5.1 and `docs/boc.md` v0.4.8.

**Implementation language: `TBD / UNRESOLVED`.** No implementation language is locked. The single tiny deterministic L2 verifier is intentionally language-neutral; `Wasm` is only the first portable target candidate, and `UDP`/`QUIC` only the candidate network semantics.

## Entry points

- [des0 v0.1 — theory, baseline profile, and M0 receipt]({{ '/v2/des0.html' | relative_url }})
- [`Qnv2/` on GitHub](https://github.com/cdqdn5249/cdqn/tree/main/Qnv2) — charter, reference profile, canonical M0 receipt, and community receipt schema
- [`qnv1-archive`](https://github.com/cdqdn5249/cdqn/tree/qnv1-archive) — frozen Qnv1 baseline at commit `8230484d1660f67b7ce52e2b840a0a47cf294325`

## Quick facts

- **Core paradigm:** IR-as-Law, not IR-as-Pipeline; five layers `L0`–`L4`.
- **Minimal L2 law:** approximately 21 operations; pre-reserved receipt sealing and `op_id` idempotency.
- **M0 `H_pub`:** `sha-256:efc34e6ec67424daa24a4821dba3cf27154fc3c1b45a9ad929ce6c9a0d479b43` (canonical 1792-byte UTF-8 payload).
- **Profile:** `des0-ref-0` (`uncalibrated`), with `T_vram` and `wifi_rtt_loss` recorded as `UNRESOLVED`.
- **Community receipts:** language-neutral schema and falsification rule in [`Qnv2/receipts/community/README.md`](https://github.com/cdqdn5249/cdqn/blob/main/Qnv2/receipts/community/README.md).

Qnv2 adds no code and does not mutate Qnv1. Repository: [https://github.com/cdqdn5249/cdqn](https://github.com/cdqdn5249/cdqn).
