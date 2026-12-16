---
layout: default
title: SIMEMP Constraints
description: Foundational physical, computational, and architectural constraints for the Qn and cdqn stack
version: 1.5.1
updated: 2026-12-16
author: "Christophe Duy Quang Nguyen via GPT-6 (OpenAI)"
license: Scaling Source License (SSL) 1.0
license_file: LICENSE.md
license_location: repository root
file_repo_path: docs/simemp.md
parent_repository: https://github.com/cdqn5249/cdqn
permalink: /simemp.html
terms_used:
  - simemp
  - qn
  - cdqn
  - qnlang
  - qnir
  - dcc-profile
  - boc-policy
  - existential-invariant
  - operational-agility
  - causal-arrow
  - scaling-threshold
  - computational-consistency
  - receipt
  - ssl
  - dependencies-determinism
  - structural-indirection
  - metric-exhaustion
  - compute-unit-u
  - no-implicit-rule
  - paternity-reference
  - open-core-invariant
  - simemp-gateway
  - payload
  - qphy
---

# SIMEMP: Thesis and Constraints for the Qn and cdqn Stack

| Field | Specification |
|---|---|
| **Document Title** | SIMEMP: Thesis and Constraints for the Qn and cdqn Stack |
| **Version** | 1.5.1 |
| **Last Updated** | 2026-12-16 |
| **Author** | Christophe Duy Quang Nguyen; GPT-6 (OpenAI), under the direction of Christophe Duy Quang Nguyen |
| **License** | [Scaling Source License (SSL) 1.0](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |
| **Status** | Canonical Constitutional Specification — Foundational Invariants |

---

## Review Integration Record (v1.2.0)

Source: [`docs/AiReviews/AiReviewQnIRv0.1.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/AiReviewQnIRv0.1.md) — transcript of the external adversarial review (Google Deep Review, October 2026) of the condensed Qn universe specification and QnIR v0.1 candidate draft. This update integrates the constitutional findings of that review: the decidability of the two-tier hierarchy and of the BOC policy (`QO-1`, Segment 1 Point 3), the decoupling of the logical compute unit from physical thermodynamics (`QO-2`, Segment 1 Point 2), the observational-determinism operationalization of the conditional-entropy postulate (Segment 1 Point 1), and the gateway billing-attribution and migration-witnessing findings (Segment 1 Point 4 — double-flagged: the same point surfaced independently in the data-loss audit as the missing free-generation / metered-crossing statement). It also executes the site-wide rendering decision recorded in the Rendering Fix Record of `docs/abstractionLayers.md` v1.8.1: all mathematical notation in this file is re-encoded into engine-independent plain text, because the site's Jekyll pipeline ships no MathJax/KaTeX engine. Under **Axiom 13**, this file is a new versioned artifact; no prior content is mutated in place. New constructions introduced below are tagged **[v1.2.0 — CANDIDATE]** pending BOC sealing; editorial corrections are applied directly and recorded here.

| Change | Section | Reviewer source | Type |
|---|---|---|---|
| **Two-stage constrained lexicographic BOC model**: Tier 1 as a hard boolean admission filter (`C_valid`, failure → `REJECTION_BY_GATEWAY`, inadmissible candidates never ranked); Tier 2 as lexicographic minimization of `LexKey(c) = ( ImplicitDeps(c), perm_π(ΔW_worst(c), M_coupling(c), P_coverage(c)) )` with the priority permutation `π ∈ S_3` declared in the calling DCC profile; **rubric mode** requiring tabulated Tier-1 pass/fail plus Tier-2 trade-off vectors wherever quantities remain qualitative; the unparameterized scalar `argmax` formulation retired | §7 (rewritten) | QO-1 / Segment 1 Point 3 | CANDIDATE |
| **Observational Determinism Invariant**: bit-identical output commitments (`H(S_t(E_1)) = H(S_t(E_2))`) and identical terminal receipt statuses for any two Layer-0 environments agreeing on the declared dependency projections (`Π_D(E_1) = Π_D(E_2)`), making the incomplete-dependency defect `D' ⊂ D` empirically falsifiable via differential execution testing; the conditional-entropy postulate is additionally annotated as a functional-purity statement | §1 | Segment 1 Point 1 | CANDIDATE |
| **Abstract Compute Unit U decoupled from physical energy**: U redefined strictly as a platform-invariant logical work quantum (normalized so Q(0) → Q(1) costs exactly 1 U); the Landauer bound retained as a theoretical floor with numeric anchor (`2.87 × 10^-21 J` per bit at T = 300 K) and the `10^7`–`10^10` CMOS scale gap acknowledged; new **Layer-0 Hardware Telemetry Envelope** (`E_phys ≤ α_compute · U_op + β_bus · U_mem`, declared error bars) bound to U exclusively via node-local Historical Calibration Benchmark receipts | §4.4 (new), §4.1 | QO-2 / Segment 1 Point 2 | CANDIDATE |
| **Receipt entropy-export reframing**: a receipt compresses epistemic/audit state for an external verifier; physically it is irreversible work that increases Layer-0 internal dissipation — the Prigogine balance is an accounting analogy, not a thermodynamic identity | §4.2 | QO-2 / Segment 1 Point 2 (validity issue 3) | CANDIDATE |
| **Gateway billing attribution**: static DCC-declared verification fee `W_gate > 0` deducted from the invoking principal's remaining work budget before any candidate inspection, charged regardless of validation outcome — closing the free-riding metric-exhaustion (denial-of-service) vector at the boundary; explicit free-generation / metered-crossing statement added | §6 | Segment 1 Point 4 (a); data-loss audit (double flag) | CANDIDATE |
| **Gateway soundness scope**: gateways enforce structural/resource compliance (contract soundness, resource bounds, float prohibition), not informal-to-formal semantic intent alignment; semantic fidelity is governed exclusively by the `docs/qs.md` §6.1 round-trip co-signing handshake | §6 | Segment 1 Point 4 (b) | CANDIDATE |
| **Migration witnessing under structural indirection**: algorithm-tagged (multihash-style) self-describing digests; migration receipts record superseded/successor algorithm identifiers; historical commitments preserved by re-witnessing (re-digest and re-seal anchored to the original commitments) | §4.3 | Segment 1 Point 4 (c) | CANDIDATE |
| **Terminal-status registry acknowledgment**: the five constitutional lifecycle terminals cross-referenced to the sealed 12-status registry of `docs/abstractionLayers.md` §3.6 as the single source of truth | §5.2 | Data-loss audit of this file | CANDIDATE |
| Prior-art positioning against resource-metered bytecodes (eBPF, deterministic Wasm), content-addressed stores (Unison, egg/egglog), zkVM receipts (RISC Zero, Cairo), and exact arithmetic (Posits, iRRAM) deferred to the QnIR v0.2 candidate and the regenerated condensed specification | — | Segment 1 Point 5 | DEFERRED |
| Rendering: all 7 display-math blocks and 5 inline math spans re-encoded to engine-independent plain text (Unicode operators; code spans for every token containing subscripts, superscripts, or pipes), matching the `docs/abstractionLayers.md` v1.8.1 convention | file-wide | Site-wide rendering finding (Rendering Fix Record, `docs/abstractionLayers.md` v1.8.1) | EDITORIAL |
| Editorial box fix: §4.3 structural-indirection diagram, middle box row 2 (`Dilithium3` instantiation) was 1 column wider than its own borders — a pre-existing canon defect of v1.1.1, same class as the fixes recorded in `docs/qexpr.md` v1.3.0 and `docs/qs.md` v1.3.0; re-padded to the 31-column interior with row text preserved byte-for-byte | §4.3 | Pre-existing editorial defect | EDITORIAL |
| Normative References: `docs/qphy.md` added for Landauer floor enforcement and telemetry anchoring; front matter `terms_used` gains `compute-unit-u`; §3.2 cross-references the mechanical BOC procedure | Normative References, front matter, §3.2 | Editorial consequence of §4.4 and §7 | EDITORIAL |

Cross-file dependencies flagged (deferred under the one-file-at-a-time discipline): QnIR v0.2 — binds `W_gate` into its budget accounting (the caller's remaining budget `W_rem`), adopts the two-stage BOC model in its design verdicts, inherits the 1 U normalization for its static cost table, and carries the deferred prior-art positioning; `docs/qphy.md` — names the Layer-0 calibration-benchmark anchors at its next versioned update (the condensed specification prototypes `Q(Zbus)` / `Q(th2)`, which are not yet canon); `docs/qs.md` — §6.1 remains the sole semantic-alignment path referenced by §6; `docs/index.md` — the SSL scaling-threshold table there quotes 3 of 5 thresholds (a touch-up may ride along a later index update); glossary — the `boc-policy` and `compute-unit-u` entries refresh at the queued glossary update.

## Review Integration Record (v1.3.0)

Source: [`docs/AiReviews/AiReviewQnIRv0.2.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/AiReviewQnIRv0.2.md) — verbatim transcript and artifact of record of the Loop-2 adversarial review by Kimi K3.1-Pro (October 27th, 2026) of the QnIR v0.2 candidate draft v0.2.2 — together with an author field report on the admission policy of the Tier-2 optimization morphisms: the single breakeven constant of the current `Q(reuse)` lookup predicate cannot be smart across heterogeneous hardware, because every machine reports different lookup timings and every lookup's cost varies with the memory tier it touches and with machine condition; reuse should therefore be admitted only when retrieval is **consequently faster** than direct compute, so that the timing of the memory-wall delay is fully exploited rather than suffered. This update integrates the constitutional half of that joint finding; the operational predicate and its margin policy land in `docs/qnPrimitive.md` at its next versioned update. It answers `QO-17` ("Time and energy require separate coefficients: a sequence that is worst in cycles need not be worst in joules") by declaring the latency twin of the §4.4 telemetry envelope, and it applies F1's declared-bound discipline ("Replace every runtime quantity by a declared immediate/header bound") to admission itself: runtime-sampled latency is inadmissible as a predicate input. Under **Axiom 13**, this file is a new versioned artifact; no prior content is mutated in place. New constructions introduced below are tagged **[v1.3.0 — CANDIDATE]** pending BOC sealing; editorial corrections are applied directly and recorded here.

| Change | Section | Reviewer source | Type |
|---|---|---|---|
| **Latency Telemetry Envelope (twin axis of §4.4)**: the Layer-0 Hardware Telemetry Envelope is declared two-axis; the latency axis carries a DCC-declared per-tier worst-case lookup bound table `τ_t = { τ_reg, τ_L1, τ_L2, τ_L3, τ_DRAM, τ_storage, τ_remote }` (cycles against the node's declared reference clock), calibrated at Layer-0 onboarding through the same **Historical Calibration Benchmark receipt** class as the energy coefficients; runtime-sampled latency is never an admissible predicate input (Observational Determinism Invariant; `H(S_t \| D(S_t)) = 0` preserved by construction); the never-feeds-back rule of the energy axis extends to the latency axis | §4.4 (new) | `QO-17` (separate time/energy coefficients); F1 declared-bound discipline; author field report (machine heterogeneity + tier-dependent lookup timing) | CANDIDATE |
| **Consequentiality constraint on optimization morphisms**: a memory-locality optimization (the `Q(reuse)`/`Q(bypass)` harvesting classes) is admissible only when its advantage is declared on both axes — recorded compute-work cost of the direct path exceeding the lookup bound by a declared margin `κ_dcc ≥ 1` (U axis) AND declared compute latency bound of the direct path exceeding the tier lookup bound by a declared margin `κ_t ≥ 1` (cycles axis); an energetically cheap but latency-slower lookup converts the memory wall from a harvestable resource into a pure stall; the margin ranges and the recommended preset are adjudicated at the primitive definition under the BOC policy | §4.4 (new) | `QO-17`; author field report ("consequently faster" / memory-wall exploitation) | CANDIDATE |
| **DCC profile telemetry schema item**: every DCC profile declares a telemetry schema binding its energy coefficients (`α_compute`, `β_bus`) and its latency tier table `τ_t` to Historical Calibration Benchmark receipt anchors; profiles without realized calibration receipts declare statically chosen conservative bounds flagged **uncalibrated** under **Axiom 14**, and an uncalibrated profile may not claim lookup-advantage admission | §4.3 | `QO-17` (calibration validates, composition proves); consequence of rows 1–2 | CANDIDATE |

Cross-file dependencies flagged (deferred under the one-file-at-a-time discipline): `docs/qnPrimitive.md` — the operational admission predicate over the two axes and the governance-bounded `κ_dcc`/`κ_t` ranges with recommended preset land in §1.15/§5.9 at its next versioned update (this file supplies only the constitutional envelope and schema; the commitment is already flagged in the v1.9.0 record of `docs/abstractionLayers.md`); until that definition lands, the single-axis predicate of `docs/qnPrimitive.md` §1.15/§5.9 remains the operative canon text and this file's consequentiality constraint binds it as a CANDIDATE obligation discharged there; `docs/qlog.md` — §5.2 predicate mirror and the §6 Memory Wall Latency Harvester coupling (declared stall-window workloads, deterministic prefetch, overlap credit against `τ_t` tiers) at its next versioned update; `docs/qm.md` — §5.6 factorial rule re-derived as a corollary with a machine-derived threshold `k*` at its next versioned update; `docs/qm_geometry.md` — §7.2 predicate wording mirror; glossary — registration of the *Latency Telemetry Envelope* and *Advantage Margin* terms at the queued glossary update (no term includes are used in this update, under the standing no-dead-entries discipline of `docs/qs_history.md` §8); front matter `terms_used` unchanged.

## Review Integration Record (v1.4.0)

This update coordinates the BOC Tier-2 metric semantics with `docs/boc.md` v0.2.0. It corrects the portability optimization direction: the former supported-profile count `P_coverage`, when minimized, rewarded reduced coverage. The current key therefore minimizes `P_gap`, the count of required target profiles not supported by the candidate. The required profile set is finite, common to all candidates in an invocation, and bound before evaluation. The update also makes the four Tier-2 metric names and their comparison contract explicit. Under **Axiom 13**, this is a new versioned artifact; historical receipts and prior document versions remain unchanged.

| Change | Section | Rationale | Type |
|---|---|---|---|
| **Portability direction corrected**: replace minimization of supported-profile count `P_coverage` with minimization of unsupported required-profile count `P_gap = \|R \ SupportedProfiles(c)\|`; bind finite required profile set `R` and profile compatibility evidence to the invocation | §7 | A minimized coverage count rewards less portability; the gap metric restores the intended direction | CANDIDATE |
| **Tier-2 metric contract aligned**: define `ImplicitDeps` as discoverable undeclared dependency count, `ΔW_worst` as a declared worst-case logical-work bound in `U`, `M_coupling` as distinct external coupling-edge count, and `P_gap` as required-profile shortfall | §7 | Establish consistent metric domains and prevent undeclared interpretation | CANDIDATE |
| **Comparison and evidence discipline**: require compatible definitions and contexts, versioned ordinal rubrics for qualitative values, explicit `UNKNOWN` handling, and strict lexicographic comparison without weighted scoring or skipping incomparable earlier components | §7 | Prevent artificial scores and favorable treatment of missing evidence | CANDIDATE |
| **BOC operational specification linked**: `docs/boc.md` defines invocation, temporal evidence applicability, metric domains, and comparison semantics subordinate to this policy | §7; Normative References | Coordinate constitutional rule and operational specification | EDITORIAL |

## Alignment Record (v1.4.1)

This additive amendment aligns the constitutional text with the committed QnIR accounting and with the retired BOC portability metric. Under **Axiom 13** this is a new versioned artifact: the `Review Integration Record (v1.2.0)` and every earlier record and table are preserved verbatim, and every change is stated here. §1 states the Observational Determinism Invariant over origin-quotiented commitments `H_pub` (`docs/abstractionLayers.md` §4.4), binds the static bound tables `(τ_U, τ_t)` inside `Π_D(E)`, and confines node-local calibration receipts to Stage 1 qualification. §6 makes the Two-Tier Boundary explicit — the outer `W_gate > 0` deduction and the inner QnIR ledger with `ΔB_principal = W_gate + Work(E)` (`docs/qnir_accounting.md` §3.1/§3.4) — and §7 continues to use `P_gap`; the `P_coverage` occurrences inside the v1.2.0 record remain historical record only and are not a current minimization component. No new term includes are introduced.

## Alignment Record (v1.4.2)

This additive amendment resolves the verified open finding of `AiReviews/AiReviewQnIRv0.6_DeepReview.md` (Section II.2, item 4) at the constitutional layer. Under **Axiom 13** this is a new versioned artifact: the `Alignment Record (v1.4.1)` and every earlier record and table are preserved verbatim. §4.4 no longer claims that `docs/qnPrimitive.md` §1.15/§5.9 holds a single-axis predicate pending a future update: the two-axis `Admit(Q(reuse))` predicate, the gateway overhead slacks `(ε_U, ε_t)`, and the advantage margins `(κ_dcc, κ_t)` with their governance range and recommended preset are declared there. The `Q(bypass)` harvesting class remains included in the memory-tier lookup statement, governed by its `O(1)` algebraic identity preconditions. No new term includes are introduced.

## Alignment Record (v1.4.3)

This additive amendment resolves the verified open findings of `AiReviews/AiReviewQnIRv0.7_DeepReview.md` at the constitutional layer. Under **Axiom 13** this is a new versioned artifact: the `Alignment Record (v1.4.2)` and every earlier record and table are preserved verbatim. Three changes are stated here. First, the `Review Integration Record (v1.4.0)` row 1's `P_gap` expression is escaped so its table no longer splits (`P_gap = \|R \ SupportedProfiles(c)\|`). Second, §4.3's Telemetry Schema and §4.4's two-axis envelope now declare `τ_U` explicitly alongside `(α_compute, β_bus)` and `τ_t` as the static per-tier lookup work bound table in `U`, and §4.4's never-feeds-back wording is refined: *runtime-sampled* latency and *node-local calibration measurements* never feed back into logical budgets or admission predicates (`H(S_t | D(S_t)) = 0`), while the profile-fixed static `(τ_U, τ_t)` tables inside `Π_D(E)` deterministically govern `Admit(Q(reuse))` and `W_net`, with node onboarding calibration serving strictly as Stage-1 qualification against those static bounds. Third, §7 mirrors `docs/boc.md` §7's sealed-gateway Stage-1 `ImplicitDeps(c) = 0` requirement versus the pre-gateway synthesis/repair profile split, keeping the parent policy and its operational specification aligned. No new term includes are introduced.

## Alignment Record (v1.4.4)

This additive amendment resolves the verified open findings of `AiReviews/AiReviewQnIRv0.8_DeepReview.md` (Part II.1) at the constitutional layer. Under **Axiom 13** this is a new versioned artifact: the `Alignment Record (v1.4.3)` and every earlier record and table are preserved verbatim. Three changes are stated here. First, §4.3–§4.4: `Q(bypass)` is decoupled from the two-axis memory-tier lookup consequentiality constraint and from the calibration bar — the `(τ_U, τ_t)` check and calibration gate govern `Q(reuse)` and memory-lookup harvesting classes only, while `Q(bypass)` is governed solely by its `O(1)` algebraic identity preconditions (amendment appended at §4.4, harmonizing sentence appended at §4.3). Second, the `(τ_U, τ_t)` tables are consistently described as profile-fixed static bounds *qualified/verified* at Layer-0 onboarding via Historical Calibration Benchmark receipts, matching the v1.4.3 refinement and superseding the earlier calibrated-at-onboarding phrasing for the current context. Third, §7 gains the missing definite article in the sentence pointing at the BOC specification. No new term includes are introduced; the `terms_used` bijection is preserved exactly.

## Alignment Record (v1.5.0)

This additive amendment promotes the **Two-Layer Duration Contract** at the constitutional layer. Under **Axiom 13** this is a new versioned artifact: the `Alignment Record (v1.4.4)` and every earlier record and table are preserved verbatim. Two changes are stated here. First, §4.3's Telemetry Schema enumeration now declares the compute-side and clock-side parameters alongside `(α_compute, β_bus)`, `τ_U`, and `τ_t`: `τ_compute` (declared worst-case compute cycles per `U` on the critical path), `f_clk_ref` (declared minimum sustained reference clock in hertz, against which every declared cycle bound is expressed), and `L_exec` (declared execution-lane floor, dimensionless, constrained to `1` in Alpha). Second, §4.4 appends the Two-Layer Duration Contract: the universal logical reference duration `U_crit` in Abstract Compute Units `U`, and the node-projected physical duration `T_phys` as an exact rational SI-seconds upper bound derived from onboarding-qualified static bounds only. The earlier proposal spelling `D_crit` expressed in reference work units `τ_ref` is superseded by `U_crit` in `U`; `τ_ref` is not introduced as a unit, so `U` remains the single platform-invariant work quantum of §4.4. The contract adds no admission predicate, no logical-budget channel, and no runtime sample. No new term includes are introduced; the `terms_used` bijection is preserved exactly (24 == 24).

## Alignment Record (v1.5.1)

This additive amendment resolves the verified Tier-1 findings C1/C2 and minors C3a/C3b of `AiReviews/AiReviewQnIRv0.9_DeepReview.md` (Part II.1) at the constitutional layer. Under **Axiom 13** this is a new versioned artifact: the `Alignment Record (v1.5.0)` and every earlier record and table are preserved verbatim. §4.4 appends Amendment [v1.5.1]: the thermal leash is redeclared against a lower duration bound (or an enforced pacing window) instead of the `T_phys` upper bound; the `U_crit`/`T_phys` projections maximize over paths separately with the `hits_tier` scope fixed to `Q(reuse)` lookups and the `U_crit ≤ ΔW_worst(c)` relation restated under that partition; the `L_exec` denominator is read as `1` along any single causal path; and the `Π_D` binding sentence is extended to `(τ_U, τ_t, τ_compute)` with the never-feeds-back scope fixed to runtime-sampled values. No admission predicate, logical budget, charge, or receipt field changes; the contract remains CANDIDATE telemetry metadata under **Axiom 14**. No new term includes are introduced; the `terms_used` bijection is preserved exactly.

## Normative References

The following documents establish the structural, mathematical, legal, and BOC operational constraints derived from this constitutional framework.

| Document | Role | Target |
|---|---|---|
| `docs/boc.md` | BOC invocation, evidence, Tier-2 metric, and comparison specification | [boc.html]({{ '/boc.html' | relative_url }}) |
| `docs/abstractionLayers.md` | Layer architecture and [SIMEMP Gateway]({{ '/glossary.html' | relative_url }}#simemp-gateway) validation | [abstractionLayers.html]({{ '/abstractionLayers.html' | relative_url }}) |
| `docs/qnPrimitive.md` | Universal Envelope, operational axioms, and optimization primitives | [qnPrimitive.html]({{ '/qnPrimitive.html' | relative_url }}) |
| `docs/q0_q1.md` | Primary genesis origin [Q(0)]({{ '/glossary.html' | relative_url }}#q0) and first unit [Q(1)]({{ '/glossary.html' | relative_url }}#q1) | [q0_q1.html]({{ '/q0_q1.html' | relative_url }}) |
| `docs/qm.md` | Constructive numeric leaf substrate and Diophantine division constraints | [qm.html]({{ '/qm.html' | relative_url }}) |
| `docs/qexpr.md` | Layer 3 Content-Addressed Expression DAG specification | [qexpr.html]({{ '/qexpr.html' | relative_url }}) |
| `docs/qm_calculus.md` | Discrete Exterior Calculus, continued fractions, and invariant dynamics | [qm_calculus.html]({{ '/qm_calculus.html' | relative_url }}) |
| `docs/qphy.md` | Physical-layer projections; Landauer floor enforcement and Layer-0 telemetry anchoring | [qphy.html]({{ '/qphy.html' | relative_url }}) |
| `docs/qs.md` | Constructive relational intent, epistemic spectrum, and human-agent alignment | [qs.html]({{ '/qs.html' | relative_url }}) |
| `LICENSE.md` | Scaling Source License 1.0 governing the [Licensed Work]({{ '/glossary.html' | relative_url }}#licensed-work) | [LICENSE.md](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |

---

## 1. The Foundational Conjecture and Dependencies Determinism

The foundational premise of this architecture addresses the formal capability of discrete number systems: *Can a discrete {% include term.html id="qn" %} number system abstract any computable phenomenon?*

Classical mathematics admits non-constructive entities: actual infinities, unmetered memory access, and continuous spaces lacking thermodynamic boundaries. Conversely, physical computational engines are strictly finite, bounded by thermodynamics, discrete memory hierarchies, and finite signal transmission speeds.

We postulate the operational conjecture:

> A number system can abstract any computable phenomenon within a computational environment if, and only if, that abstraction is strictly governed by finite physical realities and constrained by the {% include term.html id="simemp" %} framework.

This conjecture is formally rooted in {% include term.html id="dependencies-determinism" %}. In an information-theoretic sense, the state transition of any computational entity `S_t` is fully determined if, and only if, its conditional entropy given its complete set of declared causal dependencies `D(S_t)` vanishes:

`H(S_t | D(S_t)) = 0`

If any dependency is implicit, hidden, or unmeasured (violating the {% include term.html id="no-implicit-rule" %}), or attempts to cross an unverified abstraction boundary or {% include term.html id="simemp-gateway" %}, the available dependency set is incomplete (`D' ⊂ D`), yielding non-zero conditional entropy:

`H(S_t | D') > 0`

This residual entropy manifests operationally as non-deterministic state drift, runtime instability, or unmodeled attack surfaces. The SIMEMP framework ensures that every state transition's causal entropy is fully accounted for by explicit, verifiable dependencies across the {% include term.html id="cdqn" %} stack.

Within the constructive model, `H(S_t | D(S_t)) = 0` is a statement of functional purity — referential transparency over the declared dependency set — rather than a statistical measurement over an unmodeled probability distribution. Its operational content is made empirically falsifiable by the **Observational Determinism Invariant** [v1.2.0 — CANDIDATE]: for any two Layer-0 host execution environments `E_1`, `E_2` that agree on the declared dependency projections (`Π_D(E_1) = Π_D(E_2)`) and satisfy the active {% include term.html id="dcc-profile" %} hardware profile, evaluating the same governed transition must produce bit-identical **origin-quotiented** output commitments (`H_pub(S_t(E_1)) = H_pub(S_t(E_2))`, where `H_pub` is the public commitment view of `docs/abstractionLayers.md` §4.4, computed after quotienting the node-local root `Q(0)_N ↦ Q̂(0)`) and identical terminal receipt statuses. The invariant is deliberately stated over output commitments rather than raw values: commitments are what cross boundaries, so the comparison itself is verifiable at any receiving node without exposing payload content. The shared DCC profile's static bound tables `(τ_U, τ_t)` are fixed inside the declared dependency projection `Π_D(E)` and are therefore common to both environments; node-local calibration receipts qualify each node at Stage 1 and remain in that node's outer Lineage/Security blocks, so calibration differences never enter the cross-node equality.

Under this invariant, an incomplete dependency set `D' ⊂ D` is no longer merely a hidden-model assumption: it is an empirically detectable defect, exposed by differential execution testing of the same governed transition across heterogeneous environments. An implementation that silently depends on unmodeled Layer-0 physical state — microarchitectural timing, cache residency, runtime assumptions — diverges under differential testing at exactly the boundary where its declared projections fail to capture the executed environment, and is thereby discarded under the same discipline as any other Tier-1 violation.

---

## 2. Method of Verification: The Recursive Search Loop

The Qn architecture does not claim closed empirical finality. The system operates as an active, recursive research framework grounded in operational falsifiability and multi-tier constraint auditing.

### 2.1. Operational Verification and Computational Consistency

Because the system explores finite computational bounds ahead of physical hardware realization, all models are working hypotheses structured to prevent premature calcification. The development trajectory is governed by a cyclic search loop:

Proposal → Construction → Evaluation → Selection

Abstractions are verified empirically through {% include term.html id="computational-consistency" %}:

> If a proposed abstraction is internally consistent, and if computations authored in {% include term.html id="qnlang" %} and compiled to {% include term.html id="qnir" %} execute deterministically and terminate within declared finite resource envelopes, the abstraction is deemed provisionally valid within the Qn universe:

`Validity(A) ⟺ ( Consistent(A) ∧ ∀ p ∈ QnIR(A), ExecutesDeterministicallyWithinBounds(p) )`

Failure to compute within finite bounds, or divergence during execution, refutes the proposed abstraction and forces an iteration of the search loop.

### 2.2. Epistemic Demarcation: Documentary Baselines vs. Empirical Grounding

To prevent ambiguity across documentation indexes and automated repository ingestion, the architecture strictly distinguishes between **Documentary Maturity** and **Epistemic Modality**:

- **Documentary Maturity (Canonical Baseline):** Specifications designated as **Canonical** represent frozen structural contracts for the current iteration of the search loop. They provide an authoritative, immutable baseline that distinguishes validated architecture from exploratory vision proposals (`docs/chronosa.md`) or uncommitted roadmap items.
- **Epistemic Modality (Constructive Working Hypothesis):** Because the runtime has not yet been executed on physical silicon substrates (Layer 0), all canonical specifications maintain the formal epistemic status of **Constructive Working Hypotheses** pending empirical Layer 0 execution receipts.

---

## 3. The SIMEMP Constraint Architecture

The constraint architecture enforces a strict two-tier hierarchy across all abstraction boundaries.

```
                  ┌────────────────────────────────────────┐
                  │    Tier 1: Existential Invariants      │
                  │     (Identity, Metric, Security)       │
                  │          [Non-Negotiable]              │
                  └──────────────────┬─────────────────────┘
                                     │ Governs
                                     ▼
                  ┌────────────────────────────────────────┐
                  │    Tier 2: Operational Agilities       │
                  │   (Efficiency, Modularity, Portability)│
                  │          [Trade-off-able]              │
                  └────────────────────────────────────────┘
```

### 3.1. Tier 1: Existential Invariants

{% include term.html id="existential-invariant" text="Tier 1 Existential Invariants" %} represent non-negotiable requirements for any governed artifact to exist. If an abstraction violates any invariant, it is discarded:

1. **Identity:** The abstraction must be distinctly known, collision-resistant, versionable, and causally rooted.
2. **Metric:** The abstraction must carry an explicit, finite measurement envelope declaring memory, compute, precision, and uncertainty boundaries.
3. **Security:** The abstraction's state transitions, causal integrity, and execution limits must be verifiable against finite adversarial models.

### 3.2. Tier 2: Operational Agilities

{% include term.html id="operational-agility" text="Tier 2 Operational Agilities" %} represent optimization parameters. They naturally conflict with one another:

1. **Efficiency:** Algorithmic throughput and minimal resource dissipation.
2. **Modularity:** Strict isolation of concerns, boundary containment, and composability.
3. **Portability:** Substrate independence across execution targets and network architectures.

*The Golden Rule of Trade-offs:* An Operational Agility may always be sacrificed to preserve an Existential Invariant, but an Existential Invariant must never be compromised for an Agility.

The mechanical decision procedure that instantiates this hierarchy is the two-stage BOC model of §7 [v1.2.0 — CANDIDATE].

---

## 4. Environmental Realities, Thermodynamics, and the DCC Profile

Physical computation requires formalizing hardware boundaries and thermodynamic laws directly into computational metadata.

### 4.1. The Memory Wall, Semantic Gap, and Landauer's Principle

- **Landauer's Bound and Dissipation:** Any irreversible manipulation or erasure of information dissipates thermodynamic work:

`W ≥ k_B T ln 2`

At a reference ambient temperature of T = 300 K this floor evaluates to approximately `2.87 × 10^-21 J` per erased bit. It is a **theoretical scale anchor**, not a meter reading: commodity CMOS Layer-0 substrates dissipate on the order of `10^7` to `10^10` times this floor per logical operation (capacitive charging, leakage currents, interconnect overhead), regardless of the logical reversibility of the high-level symbolic operation. The constitutional consequence — the separation of the logical work quantum from the physical energy ledger — is drawn in §4.4 [v1.2.0 — CANDIDATE].

- **The Memory Wall:** Transporting data across physical memory hierarchies dissipates physical energy (`O(C·V²·f)`) and introduces transmission latency. The Metric invariant requires explicit accounting for memory bandwidth and locality rather than purely abstract asymptotic complexity.
- **The Semantic Gap:** Translation between high-level intent ({% include term.html id="qnlang" %}) and physical execution ({% include term.html id="qnir" %}) represents a primary vulnerability. The system mandates bounded, verifiable intermediate representations.

### 4.2. Open Systems, Entropy Export, and Dissipative Error Correction

A computational system is an **open thermodynamic system**. Left unconstrained, thermal noise, transmission faults, and physical substrate errors maximize internal entropy (`dS_internal > 0`).

To maintain internal structural order and deterministic reproducibility, the system operates as a **dissipative structure** (Prigogine formulation):

`dS = dS_internal + dS_exchange, where dS_exchange < 0`

Maintaining computational stability requires expending work—formally recognized as {% include term.html id="metric-exhaustion" %}—to verify state transitions and export entropy via bounded {% include term.html id="receipt" text="receipts" %}. Without reproducible, receipt-generating validation steps, a system cannot self-repair against entropy accumulation.

The entropy exported by a bounded receipt is **epistemic, not thermal** [v1.2.0 — CANDIDATE]: a receipt compresses audit state for an external verifier, reducing the verifier's information uncertainty about the transition it attests. The physical act of allocating, hashing, signing, and transmitting that receipt is itself irreversible Layer-0 work and increases internal dissipation (`dS_internal > 0`) on the emitting node. The Prigogine balance above is therefore an analogy of accounting structure — internal disorder must be compensated by bounded, verifiable export — not an identity of thermodynamic quantities; the physical energy ledger is carried separately by the Layer-0 Hardware Telemetry Envelope of §4.4.

### 4.3. The DCC Profile and Structural Indirection

To prevent rigid calcification and ensure defense against zero-day vulnerabilities, the system implements {% include term.html id="structural-indirection" %}:

```
                       ┌───────────────────────────────┐
                       │     Abstract DCC Contract     │
                       │ (Interface, Proof Requirement)│
                       └───────────────┬───────────────┘
                                       │ Implemented by
                                       ▼
                       ┌───────────────────────────────┐
                       │ Versioned Instantiation       │
                       │(e.g., Dilithium3, HashTree_v1)│
                       └───────────────┬───────────────┘
                                       │ Migrates upon fault
                                       ▼
                       ┌───────────────────────────────┐
                       │ Agile Replacement Module      │
                       │ (e.g., PQC_Patch_v2)          │
                       └───────────────────────────────┘
```

Every abstraction layer, morphism, and gateway exposes an explicit {% include term.html id="dcc-profile" %} (**Dependencies, Constraints, Capabilities**):

- **Dependencies:** Abstract capability contracts, cryptographic commitments, and environmental prerequisites. Root dependencies must be parameterized interfaces rather than hardcoded low-level implementations.
- **Constraints:** Hard ceilings on memory allocation, execution steps, recursion depth, and precision budgets.
- **Capabilities:** Permitted operations, transformation rights, and network export authorizations.

**Telemetry Schema [v1.3.0 — CANDIDATE; `τ_U` declared at v1.4.3].** Every DCC profile additionally declares a **telemetry schema** binding the node-local Layer-0 telemetry of §4.4: the per-unit energy coefficients (`α_compute`, `β_bus`), the per-tier worst-case lookup **work** bound table (`τ_U`, in Abstract Compute Units `U`), and the per-tier worst-case lookup **latency** bound table (`τ_t`, in cycles), the declared worst-case compute-side cycle bound (`τ_compute`, in cycles per `U` along the critical path), the declared minimum sustained reference clock (`f_clk_ref`, in hertz) against which every declared cycle bound is expressed, and the declared execution-lane floor (`L_exec`, dimensionless, constrained to `1` in Alpha), each anchored to a **Historical Calibration Benchmark receipt**. Until calibration receipts are physically realized on Layer 0 (§2.2), profiles declare statically chosen conservative bounds flagged **uncalibrated** under **Axiom 14**; an uncalibrated profile may not claim lookup-advantage admission under §4.4's consequentiality constraint, because a fabricated tier bound would manufacture the very advantage it claims to measure. **[v1.4.4]** The calibration wording is harmonized with §4.4: `τ_U` and `τ_t` are profile-fixed static bounds *qualified/verified* at Layer-0 onboarding via Historical Calibration Benchmark receipts (never calibrated per node), and the uncalibrated-profile bar applies only to lookup-advantage admission for `Q(reuse)` under §4.4 — it does not extend to `Q(bypass)`, which is governed solely by its `O(1)` algebraic identity preconditions (see the §4.4 amendment).

If a concrete cryptographic primitive or implementation module suffers a zero-day vulnerability, structural indirection allows the system to swap the implementation module and emit an explicit migration receipt without fracturing the abstract DCC contract or breaking causal lineage.

**Migration Witnessing [v1.2.0 — CANDIDATE].** Because node identity and causal lineage are content-addressed by cryptographic digests, swapping a compromised primitive invalidates historical hash bindings unless digests are self-describing. Every content-addressed digest therefore carries an explicit **algorithm tag** (a multihash-style prefix identifying its hash function), and every migration receipt records both the superseded and the successor algorithm identifiers. Historical commitments are preserved by **re-witnessing**: previously sealed artifacts are re-digested under the successor primitive and re-sealed with fresh signatures, each re-witness record anchoring back to the original commitment so that lineage verification remains possible across the full algorithm history. Bare un-tagged digests are not admissible across a {% include term.html id="simemp-gateway" %}.

### 4.4. The Abstract Compute Unit U and the Layer-0 Hardware Telemetry Envelope [v1.2.0 — CANDIDATE]

The {% include term.html id="compute-unit-u" text="Abstract Compute Unit U" %} is defined strictly as a **platform-invariant logical work quantum** at Layers 1–3 and in QnIR: the unique unit in which totality guarantees, static instruction costs, and cross-node receipt verification are expressed, normalized by definition so that the minimal governed state transition Q(0) → Q(1) costs exactly 1 U. U is deliberately not a physical measurement. Joule costs vary continuously with silicon process node, voltage–frequency scaling, ambient temperature, and cache residency — quantities unknowable statically at the IR level — and folding them into U would break deterministic cross-node receipt verification, violating the substrate/invariant (car-vs-road) separation. One bit of logical erasure corresponds to the theoretical Landauer floor `W ≥ k_B T ln 2` (§4.1); that floor is a scale relation anchored in {% include term.html id="qphy" text="Qphy" %}, not a per-node meter reading.

Physical energy and thermal budgets (`E_battery`, `P_thermal`, in Joules and Watts) constitute a separate **Layer-0 Hardware Telemetry Envelope**, bound to U exclusively through the node's local **Historical Calibration Benchmark receipt** — a DCC-declared mapping from logical work to a hardware-specific worst-case energy envelope with stated error bars:

`E_phys ≤ α_compute · U_op + β_bus · U_mem`

where `α_compute` and `β_bus` are the node's declared worst-case per-unit energy coefficients for the compute and memory-traffic work classes, and `U_op`, `U_mem` are the logical work executed in those classes. The coefficients are Layer-0 telemetry metadata: they gate battery and thermal leash enforcement at the node boundary and never feed back into logical budgets, so no implicit physical channel can perturb deterministic state transitions and `H(S_t | D(S_t)) = 0` is preserved by construction. Until calibration receipts are physically realized on Layer 0 (§2.2), the envelope remains a CANDIDATE metadata contract under **Axiom 14**.

The Layer-0 Hardware Telemetry Envelope is a **two-axis** contract [v1.3.0 — CANDIDATE; `τ_U` declared at v1.4.3]. Its energy axis is the `α_compute`/`β_bus` envelope above. Its **work axis** declares, per memory tier, a DCC-declared worst-case lookup work bound `τ_U = { τ_U[reg], τ_U[L1], τ_U[L2], τ_U[L3], τ_U[DRAM], τ_U[storage], τ_U[remote] }` in Abstract Compute Units `U`, and its **latency axis** declares the twin worst-case lookup latency bound `τ_t = { τ_reg, τ_L1, τ_L2, τ_L3, τ_DRAM, τ_storage, τ_remote }`, expressed in cycles against the node's declared reference clock; both tables are calibrated at Layer-0 onboarding through the same **Historical Calibration Benchmark receipt** class as the energy coefficients. A worst-case declared bound — not a runtime sample — is the only admissible form: a runtime-measured lookup latency is a function of cache residency, bus contention, thermal and power state, and co-running workloads, quantities unknowable statically at the IR level and invisible to the declared dependency set; folding any of them into an admission predicate would make admission depend on unmodeled Layer-0 state, breaking the Observational Determinism Invariant (§1) and receipt replay. **Never-feeds-back, refined [v1.4.3]:** what never feeds back into logical budgets or admission predicates is *runtime-sampled* latency and *node-local calibration measurement*; the **profile-fixed static** tables `(τ_U, τ_t)` bound inside `Π_D(E)` (and shared by both environments of the Invariant) deterministically govern `Admit(Q(reuse))` and its logical work charge `W_net = τ_U[tier(h)] + ε_U`, so `H(S_t | D(S_t)) = 0` is preserved by construction, and onboarding calibration serves strictly as Stage-1 node qualification against those static bounds.

**Consequentiality constraint [v1.3.0 — CANDIDATE].** A Tier-2 optimization morphism whose declared benefit rests on memory reuse or locality — the `Q(reuse)` and `Q(bypass)` harvesting classes — is admissible only when its advantage is declared **on both axes**: the recorded compute-work cost of the direct path must exceed the lookup bound of the touched tier by a declared advantage margin (`κ_dcc ≥ 1`, U axis), and the declared compute latency bound of the direct path must exceed that tier's `τ_t` bound by a declared advantage margin (`κ_t ≥ 1`, cycles axis). The rationale is the memory wall itself (§4.1): a lookup that is energetically cheaper but latency-slower than direct compute converts the wall from a harvestable resource into a pure stall, so admission on the work axis alone is unsound. The margin ranges, their governance bounds, and the recommended preset are adjudicated at the primitive definition (`docs/qnPrimitive.md`) under the BOC policy (§7), and are **discharged** there: `docs/qnPrimitive.md` §1.15/§5.9 declares `Admit(Q(reuse)) ⟺ (ΔW_compute > κ_dcc·(τ_U[tier(h)] + ε_U)) ∧ (Δt_compute_bound > κ_t·(τ_t[tier(h)] + ε_t))`, with the gateway overhead slacks `(ε_U, ε_t)`, `κ_dcc, κ_t ∈ [1, 64]`, and recommended preset `κ_dcc = 2`, `κ_t = 4`. This constitutional constraint is the parent statement of that primitive predicate; no forward obligation remains.

**Amendment [v1.4.4 — `Q(bypass)` decoupling and static-bound qualification; supersedes the two baseline sentences quoted here for the current context].** First, `Q(bypass)` is **decoupled** from the consequentiality constraint above and from the §4.3 calibration bar: the two-axis `(τ_U, τ_t)` consequentiality check and the calibration requirement govern `Q(reuse)` and future memory-lookup harvesting classes only. `Q(bypass)` is an `O(1)` register-time algebraic identity contraction (for example `A^0 -> Q(1)`, `0! -> Q(1)`, `A |- A`) executed before any memory-bus transfer at zero metric cost, with no touched memory tier; it is governed **solely** by its `O(1)` algebraic identity preconditions, and an uncalibrated profile does not bar it. The baseline sentences including `Q(bypass)` in the harvesting classes, and the §4.3 sentence barring uncalibrated profiles from lookup-advantage admission without scoping, are superseded accordingly. Second, the earlier phrasing that both `(τ_U, τ_t)` tables are *calibrated* at Layer-0 onboarding is harmonized with the v1.4.3 refinement: the tables are **profile-fixed static bounds qualified/verified** at Layer-0 onboarding through Historical Calibration Benchmark receipts; onboarding calibration never rewrites the bound tables and serves strictly as Stage-1 node qualification against them. No term includes are introduced.

**Amendment [v1.5.0 — Two-Layer Duration Contract].** The two-axis envelope above bounds physical *energy* (`E_phys`) and per-tier lookup *latency* (`τ_t`), but declares no compute-side time parameter, no reference clock, and therefore no duration. The envelope is extended additively with a declared duration contract in two layers; both layers are onboarding-qualified static bounds, and neither reads a wall clock or a runtime counter.

**Layer 1 — universal logical reference duration `U_crit`.** For a governed transition or candidate, the declared critical-path record is the pair `(U_op_crit, {hits_tier})`: `U_op_crit` is the declared worst-case compute-class work on the longest causal path, and `hits_tier` is the declared worst-case count of memory-tier accesses on that same path, `0` on every untouched tier, over the seven declared tiers `{reg, L1, L2, L3, DRAM, storage, remote}` only. Its logical duration is the work bound

`U_crit = U_op_crit + Σ_tier hits_tier · τ_U[tier]` (in `U`),

which is platform-invariant and replays from `Π_D` and the declared cost model alone. It carries zero wall-clock leak: changing a node's clock changes no `U_crit`, so two nodes that agree on `Π_D` compute the same `U_crit` without exchanging time.

**Layer 2 — node-projected physical duration `T_phys`.** Dividing the declared critical-path cycle bound by the declared clock and lane floors yields an exact rational physical upper bound in SI seconds:

`T_phys ≤ ( τ_compute · U_op_crit + Σ_tier hits_tier · τ_t[tier] ) / ( f_clk_ref · L_exec )` (in `s`),

where `τ_compute` is the declared worst-case compute cycles per `U` on the critical path, `τ_t[tier]` is the declared per-tier worst-case lookup latency in cycles, `f_clk_ref` is the declared minimum sustained reference clock in hertz, and `L_exec` is the declared execution-lane floor. Five binding conditions govern the contract.

1. **Single critical-path record.** `(U_op_crit, {hits_tier})` is one declared record, and `U_crit` and `T_phys` are its two projections. A duration that is not derivable from that record is undeclared; the primitive layer's No-Implicit fallback (`docs/qnPrimitive.md` §1.15) then refuses the claim rather than guessing one.
2. **Bounds direction.** `τ_compute`, `τ_t`, `hits_tier`, `α_compute`, and `β_bus` are declared **upper** bounds; `f_clk_ref` and `L_exec` are declared **lower** bounds. `L_exec` is constrained to `1` in Alpha. `L_exec > 1` is reserved strictly for the Step 6.4 fork-join schedule and applies only across independent fork arms, never along one causal path: dividing a critical-path cycle bound by lanes within a path is unsound and MUST NOT be claimed.
3. **Disjoint class partition.** `U_op_crit` counts compute-class work only, and the lookup work `Σ_tier hits_tier · τ_U[tier]` is the memory class. The two classes are disjoint, exactly as in the energy envelope's `U_op` / `U_mem` partition above.
4. **Relation to the logical budgets.** `U_crit ≤ ΔW_worst(c)` under the same cost model and workload contract, because total work bounds longest-path work. The compute-side cycle bound is exactly `Δt_compute_bound ≡ τ_compute · U_op_crit`, so this factorization introduces no new admission axis and leaves `Admit(Q(reuse))` of §4.4 above unchanged. Neither `U_crit` nor `T_phys` is a BOC comparison-key component or a receipt field in Alpha (`docs/boc.md` §7, §9.10); promoting either into the key or the receipt is a separate versioned artifact under `docs/boc.md` §14.
5. **Exactness and never-feeds-back.** `T_phys` is declared as an exact rational upper bound (`num`/`den`, the `rat`/`Qleaf` discipline of `docs/qm.md`), and the reciprocal `1 / f_clk_ref` MUST NOT be evaluated in floating point. The thermal leash is checked by cross-multiplication, `E_phys · 1 ≤ P_thermal · T_phys`, so `unit(J/s) · unit(s) = unit(J)` holds without rounding. Both layers are Layer-0 telemetry metadata: they never feed back into a logical budget or into an admission predicate, so `H(S_t | D(S_t)) = 0` is preserved by construction. Until calibration receipts are physically realized on Layer 0 (§2.2), `T_phys` remains a CANDIDATE metadata contract under **Axiom 14**, and an uncalibrated profile may not claim a `T_phys` bound.

No new term includes are introduced.

**Amendment [v1.5.1 — bound direction, projection separation, and binding scope; supersedes the clauses replaced here for the current context].** Four repairs to the Two-Layer Duration Contract above. First, the thermal leash (condition 5): checking `E_phys · 1 ≤ P_thermal · T_phys` with `T_phys` an **upper** duration bound does not bound realized average power, since `E_phys / T_phys ≤ E_phys / T_actual` fails whenever `T_actual < T_phys` (faster-than-worst-case execution raises realized power while relaxing the check). The leash is therefore redeclared against a declared **lower** duration bound `T_phys_min` — an exact rational derived from declared best-case floors (`τ_compute` minimum, per-tier `τ_t` minima, `f_clk_max`) over the least-cost path — checked by cross-multiplication as `E_phys · 1 ≤ P_thermal · T_phys_min`; or, alternatively, `T_phys` may be declared as an enforced minimum pacing window before the next governed workload starts, in which case average power over the paced interval is genuinely bounded by `E_phys / T_phys`. Absent one of these two declarations, no thermal-rate claim is admissible from the `T_phys` upper bound alone. Second, the single critical-path record (condition 1): `U_crit` and the `T_phys` cycle numerator are **separate projections maximizing over paths under different weights** (`τ_U[tier]` work weights versus `τ_compute`/`τ_t[tier]` cycle weights); no single path need maximize both, and componentwise mixing of maxima across paths is forbidden. `hits_tier` counts declared `Q(reuse)` lookup accesses only — the memory class of condition 3 — and all other work, including container opcodes, is compute-class work inside `U_op_crit`. Third, the relation (condition 4) is restated under that fixed partition: `U_crit ≤ ΔW_worst(c)` holds for the work-maximizing projection under the same cost model and partition, because that path's partitioned work is bounded by the total worst-case work; the earlier unscoped claim is superseded. The `L_exec` denominator of Layer 2 is read as `1` along any single causal path (Alpha, and every individual path thereafter); `L_exec > 1` applies only across independent fork arms combined by maximum, never by dividing one path's cycle bound. Fourth, the `Π_D` binding sentence of §4.4 above is extended: the profile-fixed static tables `(τ_U, τ_t, τ_compute)` bind inside `Π_D(E)`, and `τ_compute` feeds the cycle axis of `Admit(Q(reuse))` through `Δt_compute_bound ≡ τ_compute · U_op_crit` (condition 4). Never-feeds-back is scoped to runtime-sampled values: no measured latency, clock, or calibration sample ever enters a logical budget or admission predicate, while the profile-fixed static tables govern deterministically; the `U_crit`/`T_phys`/`T_phys_min` projections themselves remain Layer-0 telemetry metadata and are read by no admission predicate. No new term includes are introduced.

---

## 5. Existential Invariants Deep Dive

### 5.1. Identity Constraints

- **Layered Verification:** Abstractions must generate verifiable witnesses at each layer they traverse.
- **Provenance and Lineage:** Artifacts maintain a traceable derivation history. Pursuant to the {% include term.html id="ssl" %}, all runtime specifications and derivative works must embed the required {% include term.html id="paternity-reference" %}.

### 5.2. Metric Constraints

- **Finite Resource Envelopes:** Unmeasurable abstractions are physically unrealizable. Every operation must declare an explicit budget for execution, storage, and communication.
- **Totality by Budget:** Every computational transition must be total by budget, resolving to an explicit {% include term.html id="receipt" %} containing a discrete terminal state (`SUCCESS`, `FAILURE`, `TIMEOUT`, `BUDGET_EXHAUSTED`, `INCONCLUSIVE`).
- **Terminal-Status Registry [v1.2.0 — CANDIDATE]:** The five statuses above are the constitutional core lifecycle terminals. The complete closed terminal-status registry of the Qn universe — adding `NO_SOLUTION`, `QUARANTINED`, `PRECISION_INSUFFICIENT`, `EXPRESSION_TOO_COMPLEX`, `REJECTION_BY_GATEWAY`, `DIVISION_BY_ZERO_REJECTED`, and `ORDERING_INDETERMINATE_AT_ZOOM` — is canonically sealed in [`docs/abstractionLayers.md`]({{ '/abstractionLayers.html' | relative_url }}) §3.6, which remains the single source of truth for terminal-status vocabulary; this constitution references it without duplicating or amending it.

### 5.3. Security Constraints

- **Bounded Adversaries and PQC Agility:** Security models assume computationally bounded adversaries. The cryptographic substrate must maintain agility, remaining Post-Quantum Cryptography (PQC) capable without mutating underlying identity semantics.
- **Halt-by-Construction:** Computational subsystems must retain deterministic halt authority upon constraint exhaustion. Turing-unbounded execution is rejected within the governed core.
- **The Causal Arrow:** Distributed state ordering relies strictly on a persistent {% include term.html id="causal-arrow" %} (monotonic sequences and cryptographic hash chains) rather than external wall-clock synchronization.

---

## 6. Constraint on Generative and Probabilistic Workflows

Stochastic and generative artificial intelligence processes are integrated via an explicit epistemic boundary:

```
[ Context & DCC ] ──► [ Probabilistic Proposal ] ──► [ Deterministic Construction ]
                                                              │
[ Verified Receipt ] ◄── [ Finite Selection ] ◄── [ Metric Evaluation ]
```

**Boundary Billing and Soundness Scope [v1.2.0 — CANDIDATE].** Generation behind the stochastic boundary is free of governance metering; every crossing of a {% include term.html id="simemp-gateway" %} into governed state is deterministic, metered, and receipted. Parsing, measuring, and validating an unverified candidate — PQC signature checks, DCC contract checks, metric-envelope evaluation — themselves consume finite compute and memory work. Every gateway invocation therefore deducts a static, DCC-declared verification fee `W_gate > 0` from the **invoking principal's** remaining work budget **before** any candidate is inspected, charged regardless of validation outcome, so failed and adversarial candidate floods are billed to their invoker and cannot induce free-riding metric exhaustion at the boundary. Gateway checks enforce **structural and resource compliance** — formal contract soundness, resource bounds, and representation constraints (the float prohibition) — and not informal-to-formal **semantic intent alignment**: whether a formalized candidate matches the human principal's actual intent is governed exclusively by the Deterministic Canonical Round-Trip Paraphrase & Co-Signing Handshake ([`docs/qs.md`]({{ '/qs.html' | relative_url }}) §6.1), which gates the transition to `SEALED`.

**Boundary Ledger Split [v1.4.1].** The `W_gate > 0` deduction is the **outer** charge, levied on the invoking principal before any inspection and charged regardless of the validation outcome. It is not a QnIR work posting: the inner QnIR ledger opens only against the forwarded budget `W_budget = B_principal − W_gate` and posts work `Work(E)` there, so the principal's total change is `ΔB_principal = W_gate + Work(E) ≥ W_gate > 0`. This is the Two-Tier Boundary / Kernel Accounting Split fixed in `docs/qnir_accounting.md` §3.1 and §3.4: the inner escrow-opening surcharge `g(Intent)`, the reserve/charge/refund identities, and the admission bound `B(P)` belong to the inner ledger and are never a second fee at this gateway. A failed or adversarial crossing is therefore billed at least `W_gate`, closing the free-crossing vector without double metering.

1. **Context Declaration:** Establish explicit {% include term.html id="dcc-profile" text="DCC profiles" %}, objective functions, and finite budgets.
2. **Generation:** Stochastic engines propose candidate structures (classified strictly as *unverified candidates*).
3. **Construction:** Candidates are formalized into canonical representations.
4. **Evaluation:** Candidates are measured against constraints, error tolerances, and resource consumption.
5. **Selection & Sealing:** A deterministic policy validates and seals acceptable candidates, emitting a signed {% include term.html id="receipt" %}.
6. **Bounded Termination:** If no candidate meets the threshold within the declared budget, execution halts with a defined status (`NO_SOLUTION` or `BUDGET_EXHAUSTED`).

---

## 7. The BOC Policy

The {% include term.html id="boc-policy" text="Best of Choices (BOC) Policy" %} is the formal decision framework used to resolve architectural and design conflicts. Version 1.1.1 expressed it as the scalar maximization `Selection = argmax(SIMEMP Compliance(c))` over a quantity with no declared codomain, metric space, or partial order. That scalar formulation is retired. BOC is a **two-stage constrained lexicographic decision model** over declared DCC metadata, mechanically decidable wherever its inputs and evidence contracts are defined.

**Stage 1 — Tier 1 hard admission filter.** A candidate is admissible only if all three {% include term.html id="existential-invariant" text="Existential Invariants" %} hold as boolean predicates:

`C_valid = { c ∈ C | I_Id(c) ∧ I_Met(c) ∧ I_Sec(c) = 1 }`

`I_Id(c)` verifies a collision-resistant identity envelope with intact causal lineage; `I_Met(c)` verifies that every resource ceiling in the Metric envelope is finite and declared; and `I_Sec(c)` verifies that capability and PQC signature contracts validate. A candidate failing any predicate is discarded outright (terminal status `REJECTION_BY_GATEWAY`); inadmissible candidates are never ranked. Each predicate is recorded as `PASS`, `FAIL`, or `UNRESOLVED`. An unresolved predicate that could change admission prevents a definitive `NO_ADMISSIBLE_CANDIDATE` result.

**Stage 2 — Tier 2 lexicographic ordering.** Among admissible candidates, BOC minimizes:

`LexKey(c) = ( ImplicitDeps(c), perm_π(ΔW_worst(c), M_coupling(c), P_gap(c)) )`

`ImplicitDeps(c)` is the count of distinct discoverable dependencies used by the candidate but absent from its declared dependency commitment. An untraceable or unverifiable dependency is handled by the applicable Tier-1 identity/lineage predicate, not silently converted into a Tier-2 count. `ΔW_worst(c)` is the candidate's declared worst-case logical-work bound for the common workload contract, expressed in Abstract Compute Units (`U`); it is not a runtime sample or physical-energy value. `M_coupling(c)` is the count of distinct external coupling edges, comprising external dependency contracts and externally visible interface-boundary crossings under the DCC-declared graph boundary.

`P_gap(c)` is the number of required target hardware profiles not supported by the candidate. For the finite required profile set `R` bound before evaluation:

`P_gap(c) = | R \ SupportedProfiles(c) |`

A profile is supported only when it satisfies the DCC-declared compatibility predicate and has admissible evidence. BOC minimizes `P_gap`; zero means all required profiles are supported. The former `P_coverage(c)` (supported-profile count) is retired as a minimization component because minimizing it rewards reduced coverage and contradicts portability. Historical `P_coverage` values remain historical and cannot be converted to `P_gap` without the required profile identities and support evidence.

The leading component `ImplicitDeps` is the constitutional mandate to minimize implicit state and is fixed in first position. The trailing triple carries the {% include term.html id="operational-agility" text="Operational Agilities" %}, ordered by an explicit priority permutation `π ∈ S_3` declared in the calling {% include term.html id="dcc-profile" %}. The priority permutation MUST NOT move `ImplicitDeps` from first position.

**Stage-1 placement (aligned with `docs/boc.md` §7, v0.4.4).** At a sealed SIMEMP Gateway, `ImplicitDeps(c) = 0` is enforced as a **Stage-1** requirement under both `I_Id` and `I_Sec`: a candidate with any discoverable undeclared dependency is inadmissible (terminal `REJECTION_BY_GATEWAY`) and never enters Tier-2 ranking, with `LexKey(c)` retaining its four-component schema and `ImplicitDeps(c) = 0` fixed in first position for every Tier-1-admitted candidate. The value `ImplicitDeps(c) > 0` is admissible **strictly inside pre-gateway synthesis/repair BOC profiles**, where it ranks candidate repairs before they cross the gateway. This parent statement is operationalized by `docs/boc.md` §7 and its conformance surface in §12; the two documents remain aligned.

**Evidence and comparison.** Every Tier-2 value carries one evidence modality: `MEASURED`, `FORMALLY_DERIVED`, `QUALITATIVE`, or `UNKNOWN`. Quantitative values are comparable only under compatible metric definitions, units, workload/profile contexts, and evaluation semantics. Qualitative values require the same versioned ordinal rubric, or an explicit validated mapping. Qualitative and quantitative values MUST NOT be compared by assigning an arbitrary numeric score. `UNKNOWN` is never zero, optimal, or harmless. In lexicographic comparison, the next component is examined only when the preceding component is established equal; an unknown or incomparable decision-relevant component cannot be skipped. No weighted average or implicit normalization is permitted.

**Rubric mode.** Where Tier-2 quantities remain qualitative architectural judgments, BOC operates as a structured rationale rubric. Every verdict MUST tabulate each finalist's Tier-1 evidence state, Tier-2 trade-off vector, evidence modality, rubric version where applicable, and declared priority ordering. A verdict that cannot produce this tabulation is not BOC-compliant. Residual full-key ties require refinement of DCC metadata or explicit principal adjudication recorded in the decision receipt; no silent tie-breaking is permitted.

**Conditional validity and failure history.** A BOC result is a decision under a specific candidate identity, dependency lineage, DCC profile, workload, target-profile set, evidence context, and observation point. It is not an eternal property of a candidate. Historical receipts remain immutable. Evidence may be reused in a later invocation only after its applicability to the new context is checked; reuse of evidence does not reuse the previous decision. Failures require traceable justification and, where feasible, reproduction or post-mortem analysis. A non-reproducible failure is not automatically a pass. A changed dependency lineage or evaluation context triggers reassessment, not automatic exoneration or automatic rejection.

The operational requirements, result states, evidence records, metric domains, and conformance tests are specified in the [BOC specification]({{ '/boc.html' | relative_url }}). When implementation paths conflict, BOC selects the option that minimizes implicit state and preserves Tier-1 invariants, even if it requires higher operational overhead.

---

## 8. Alignment with the Scaling Source License

The architectural constraints directly enforce the legal mechanics of the {% include term.html id="ssl" %}:

- **Open Core Invariants:** Identity and security layers cryptographically preserve the {% include term.html id="open-core-invariant" text="Open Core Invariants" %} (anti-patent retaliation and non-scaling open-access clauses) across derivative lineage trees.
- **Scale Auditing:** The Metric invariant provides native, verifiable telemetry (active instances, container count, agent instances, and monthly transaction volumes) to verify whether deployment scale crosses the {% include term.html id="scaling-threshold" %}.
- **Safe Harbor Neutrality:** The technical substrate operates as a neutral conduit, preserving sovereign user content and applications as uninspected {% include term.html id="payload" text="Payloads" %}.

---

## 9. Conclusion

The SIMEMP framework is a provisional, evolutionary thesis designed to formalize physical computing limits into explicit architectural constraints. By grounding computational abstractions in non-equilibrium thermodynamics, dependencies determinism, and structural indirection, SIMEMP establishes an adaptable foundation for exploring finite, accountable, and generative computational systems across the {% include term.html id="cdqn" %} network. All subsequent primitive derivations and operational specifications remain subject to verification and revision under this framework.
