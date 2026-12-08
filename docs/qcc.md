---
layout: default
title: Qcc — Quang Cryptographic Chains (Exploratory Design Specification)
description: Exploratory design of Qcc dual-ring cryptographic chains, asynchronous pre-key bricks, zero-key causal custody lineage, and constant-time DCC discipline
version: v0.1.0-draft.1
updated: 2026-12-08
author: Christophe Duy Quang Nguyen
license: Scaling Source License (SSL) 1.0
license_file: LICENSE.md
license_location: repository root
file_repo_path: docs/qcc.md
parent_repository: https://github.com/cdqn5249/cdqn
permalink: /qcc.html
status: Exploratory Design Specification — Not Promoted
---

# Qcc — Quang Cryptographic Chains

| Field | Specification |
|---|---|
| **Document Title** | Qcc — Quang Cryptographic Chains |
| **Version** | v0.1.0-draft.1 |
| **Last Updated** | 2026-12-08 |
| **Status** | Exploratory Design Specification — Not Promoted |

This paper is an exploratory design specification under **Axiom 14**, deferring to canonical specifications per `docs/boc.md` §1.1. It formalizes **`Qcc`** strictly inside the structural-indirection discipline of `docs/simemp.md` §4.3 and the commitment discipline of `docs/boc.md` §9.6.

**No unvetted cryptographic hardness claim is made.** `Qcc` wraps vetted post-quantum and symmetric suites behind declared **algorithm tags**; it never asserts a novel primitive's security. The initial interoperable floor is `sha-256:`. The upgrade path is by versioned profile and migration receipt only: `sha-384:`, `sha3-384:`, `ML-KEM`, `ML-DSA`, `SLH-DSA` are *named algorithm-tag placeholders*, not commitments of this paper. Re-witnessing (`docs/simemp.md` §4.3) preserves the original commitment and adds a linked successor commitment; a bare un-tagged digest is never admissible across a gateway.

---

## 1. Dual-Ring Security

| Ring | Custody | Key surface | Export |
|---|---|---|---|
| **Inner Ring** | Sovereign local vault of one node | Root material derived from `Q(0)_N` | **Never exported** |
| **Outer Ring** | Ephemeral transit capsules | Single-use, forward-secret session material | Public bricks and lineage records only |

The Inner Ring holds long-lived identity and pre-key material; the Outer Ring holds only what a receiver needs to verify a hop. A hub or relay is never a custodial authority: it can forward or withhold, but it cannot sign as the node (`docs/cdqn.md` §2.1).

---

## 2. Asynchronous Pre-Key Bricks ("Encrypt Now, Share Later")

A **pre-key brick** is a signed, single-use bundle published before the recipient is online:

`(NodeID_Q̂0, τ_causal, PK_pqc, ParentCommitment, Sig_pqc)`

- `NodeID_Q̂0` is the origin-quotiented public identity (`docs/abstractionLayers.md` §4.4), never `Q(0)_N`.
- `τ_causal` is the logical causal index of the brick, not a wall-clock time.
- `PK_pqc` is the tag-designated public key (initial floor: a `sha-256:` commitment over the declared suite).
- `ParentCommitment` links the brick to its predecessor, so bricks form a chain.
- `Sig_pqc` is the declared signature over the bundle under the same algorithm tag.

A sender can encrypt to an offline recipient by consuming a brick; the recipient decrypts later. **The ephemeral private key is zeroized immediately on consumption** (`SK` wiped), which is what gives strict forward secrecy: a later compromise of the long-term key cannot reopen an earlier capsule. A brick is single-use by construction; reuse is a protocol violation, not a cache hit.

---

## 3. Zero-Key Causal Custody Lineage

Each hop appends a **non-secret** custody record:

`(NodeID_Q̂0, τ_range, PublicBrickDigest, PayloadTag, ParentLineageHash, HopSig)`

- Nothing in this record is a secret key or a decryption capability.
- `ParentLineageHash` chains the records into a `CAE-DAG`, so a derivative audit can replay custody out-of-band.
- `HopSig` attests that this node handled this capsule in this logical interval; it does not attest payload content.

This is what makes audit trails possible without key escrow: an auditor verifies the chain, never the plaintext.

---

## 4. Optional Multi-Path XOR (`DCC`-Gated)

Splitting a capsule across `k` paths and XOR-recombining is **optional** and admitted only under a declared DCC profile:

- Path **disjointness** must be declared in `Π_D(E)` (physical and network separation), with `ImplicitDeps = 0`; a claimed disjointness without declared evidence is refused (`E_GROUNDING_VIOLATION` class), never assumed.
- It is **never mandatory** for resource-constrained edge nodes: a single-path capsule with a pre-key brick is the baseline.
- Recombination is a linear single-writer operation: exactly one live handle per fragment set, following the `Q(array)` custody model.

---

## 5. Mandatory Constant-Time `DCC` Profile

For any profile admitting `Qcc` operations, a constant-time discipline is mandatory:

- `Q(reuse)` cache-tier shortcuts are **forbidden** on secret-tainted data: a lookup whose residency distinguishes `τ_L1` from `τ_DRAM` leaks a timing channel.
- `Q(bypass)` and branch selection on secret-tainted values are forbidden; the operation must be data-independent in both work and latency.
- The declared two-axis bounds `(τ_U, τ_t)` remain the only metering inputs (`docs/simemp.md` §4.4): a constant-time implementation may cost more `U`, and that cost is declared, never hidden.
- Non-constant-time work is a two-axis consequentiality failure and is refused at the gateway (`REJECTION_BY_GATEWAY`), not silently accepted.

---

## 6. Use-Case Fit Matrix

| Fit | Use case | Why |
|---|---|---|
| **Strongly built for** | High-assurance custody; HNDL (harvest-now-decrypt-later) defense; audit trails | Pre-key bricks give forward secrecy; lineage records give non-secret audit; PQC-tagged suites address long-horizon adversaries. |
| **Neutral** | Enterprise zero-trust | Fits the attestation model, but key-management and policy integration are deployment work, not properties of `Qcc`. |
| **Strongly unsuited** | Anonymous Tor-style routing | Custody is non-anonymous by design: `NodeID_Q̂0` is carried on every hop and brick. |
| **Strongly unsuited** | Ultra-low-latency media / HFT | Constant-time PQC verification and pre-key handshakes add declared `U` and latency far above the media clock. |

---

## 7. Open Items

- Concrete suite selection per algorithm tag remains a BOC adjudication under measurement.
- Multi-recipient capsules and brick revocation are open.
- No implementation is claimed: this paper is a design candidate, and every numeric or algorithm-tag value above is a placeholder until a versioned profile declares it.
