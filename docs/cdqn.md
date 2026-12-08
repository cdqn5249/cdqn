---
layout: default
title: cdqn — The Local Qn Node and the Distributed Conduit (Exploratory Design Specification)
description: Exploratory design of the cdqn node's inner-ring space-time model and its outer-ring attestation conduit
version: v0.1.0-draft.1
updated: 2026-12-08
author: Christophe Duy Quang Nguyen
license: Scaling Source License (SSL) 1.0
license_file: LICENSE.md
license_location: repository root
file_repo_path: docs/cdqn.md
parent_repository: https://github.com/cdqn5249/cdqn
permalink: /cdqn.html
status: Exploratory Design Specification — Not Promoted
---

# cdqn — The Local Qn Node and the Distributed Conduit

| Field | Specification |
|---|---|
| **Document Title** | cdqn — The Local Qn Node and the Distributed Conduit |
| **Version** | v0.1.0-draft.1 |
| **Last Updated** | 2026-12-08 |
| **Status** | Exploratory Design Specification — Not Promoted |

This paper is an exploratory design specification under **Axiom 14**: none of its clauses is native or canonical Qn semantics until promoted by the governing Qn policy. It **defers to every canonical and existing specification** under the precedence rule of `docs/boc.md` §1.1: where a Qn artefact already covers a concern, that artefact is authoritative, and this paper only maps the affected requirement to it. The `cdqn` node's identity, telemetry, commitments, and terminals are owned by `docs/abstractionLayers.md` §3.6/§4.4, `docs/simemp.md` §1/§4.3/§4.4, and `docs/boc.md`; the QnIR machine that executes inside the node is owned by `docs/qnir.md` and its companions. Nothing here amends them.

---

## 1. The Local Qn Node (`cdqn` Inner-Ring Space-Time Model)

A `cdqn` node is a locally finite governed universe: a physical computational engine whose artifacts are anchored to one microscopic hardware root and whose transitions commit along a logical causal order. Its three coordinates are identity, space, and time; its boundary is the gateway.

### 1.1 Identity

- The **hardware root** is `Q(0)_N` — node-local, never exported, and never equal across nodes (`Q(0)_A ≠ Q(0)_B`, `docs/q0_q1.md` §3).
- Every public commitment is computed on the **origin-quotiented projection** `Q̂(0)`: the Exposure Functor quotients out the local root before hashing, so `H_pub(S_in)` / `H_pub(S_out)` are identical for identical relative computations on distinct nodes (`docs/abstractionLayers.md` §4.4).
- The node-specific seed is bound only in the outer envelope's `Lineage` / `Security` blocks; it never enters the quotiented state digest.

### 1.2 Space

The node's state is a content-addressed `CAE-DAG` (hash-consed, immutable, no pointer identity), with persistent container retention `RRBTree-16` for `Q(array)` and `MerkleBTree-16` for `Q(table)` across the declared memory tiers `τ_reg, τ_L1, τ_L2, τ_L3, τ_DRAM, τ_storage, τ_remote`.

- Tier residency is a *realization* choice; the governed invariant is the declared worst-case bound.
- Every tier crossing is bounded by the static tables `(τ_U, τ_t)` of the DCC telemetry schema inside `Π_D(E)` (`docs/simemp.md` §4.4) and by the `QO-17` cache-tier discipline.
- No capacity constant of any tier is a validity limit of the relation (`Obj 2`): a bound is always a declared profile parameter, never a hardware accident (`docs/qnir_accounting.md` §3.5).

### 1.3 Logical Time

Time inside the node is the aperiodic `CausalArrow`: a monotone chain of events, never a wall clock.

- Each transition appends to the local causal log and commits its state root `P1 = SHA-256(P2)` together with its `Work(E)` posting (`docs/qnir_semantics.md` §2.6).
- Ordering is derived from the committed record sequence, so replay is deterministic and `H(S_t | D(S_t)) = 0`.
- Host time is a gate violation: `E_IMPLICIT_WALLCLOCK` (`docs/qnlang.md` §6.2 gate 12). A declared budget in `U` is the only admissible "duration".

### 1.4 The Node Gateway

The node boundary is the `W_gate` / `Work(E)` split of the Two-Tier Boundary (`docs/simemp.md` §6; `docs/qnir_accounting.md` §3.1):

- The outer gateway deducts the static fee `W_gate > 0` from the invoking principal before any inspection; the inner QnIR ledger opens only against `W_budget = B_principal − W_gate` and posts `Work(E)` there, so `ΔB_principal = W_gate + Work(E)`.
- Admission is governed by the DCC profile: for `Q(use)` imports the asymmetric attenuation `P_eff = P_root ◁ P_lib` applies (root `may_emit` inherited, ceilings minimized, unclosed results `E_GROUNDING_VIOLATION`), never the symmetric meet and never an escalation to the baseline (`docs/dcc_profile.md` §4).
- Exits resolve to the sealed 12-status terminal registry of `docs/abstractionLayers.md` §3.6 through the total `Φ_status` lift (`docs/qnir_semantics.md` §2.5); a rejection is itemized, never silent.

---

## 2. The Distributed `cdqn` Conduit (Outer Ring)

Across nodes there is no global root and no central authority. The Outer Ring is a conduit: it carries attestations, not state.

### 2.1 Grounding Without Custodial PKI

- Each node attests from its own `Q(0)_N` and exports only origin-quotiented commitments.
- Attestations carry the `I/P/S` grounding class of their anchor (`docs/qs_history.md` §2): **I** for deterministic re-derivable procedures, **P** for physically calibrated measurements, **S** for historical events witnessed by a quorum.
- Nodes are glued across the **Exposure Functor** over `H_pub`; there is **no central custodial PKI** and no hub holds a node's private key. A hub is a proof concentrator, not an authority (`docs/chronosa.md` §1.1).

### 2.2 Concurrency Discipline

- Mesh propagation is DAG-concurrent: independent causal chains merge by hash-consing and by monotone causal index, never by a shared clock.
- **Single-token custody** is reserved strictly for linear single-writer state transitions (the `Q(array)` / `Q(table)` ownership model, `docs/qnir_containers.md` §7): exactly one live handle advances a linear value.
- Recovery never waits on a wall clock. A stalled exchange is retried under a bounded logical `trip(K)` and resolved by `Q(anchor)` quorum receipts; exhaustion is a typed terminal, not a timeout.

### 2.3 Topology and Byzantine Bounds

For a declared quorum of `n` participants tolerating `f` Byzantine nodes: `n ≥ 3f + 1` and at least `f + 1` disjoint paths for liveness against equivocation. Both parameters are DCC-profile data (`c_max`, `f_max`, batch counts) rather than constants of the semantics; an exceeding configuration is refused at admission, never truncated.

---

## 3. Boundaries and Non-Claims

- This paper declares no new opcode, encoding, charge, or terminal; it introduces no glossary slug and no term include.
- `cdqn` remains an exploratory design: the concrete realization (hardware, networking, quorum cryptography) is candidate work under Axiom 14, measured under `docs/simemp.md` §4.4 and selected under `docs/boc.md` §7 before any promotion.
- The cryptographic surface of the conduit is specified separately in `docs/qcc.md`; the swarm-level synthesis is `docs/chronosa.md`.
