---
layout: default
title: Qphy — Quang Physics (Discrete Field Dynamics, Computational Thermodynamics, and Physical Entropy Accounting)
description: Computational thermodynamics, discrete exterior field mechanics, physical Q(anchors), and the world model
version: 1.1.6
updated: 2026-12-16
author: Christophe Duy Quang Nguyen
license: Scaling Source License (SSL) 1.0
license_file: LICENSE.md
license_location: repository root
file_repo_path: docs/qphy.md
parent_repository: https://github.com/cdqn5249/cdqn
permalink: /qphy.html
terms_used:
  - anchor-cut
  - axiom-6
  - boc-policy
  - complexity-degree
  - compute-unit-u
  - dependencies-determinism
  - discrete-exterior-derivative
  - historical-calibration-benchmark
  - historical-horizon
  - intent-contract
  - layer-0
  - no-implicit-rule
  - open-core-invariant
  - payload
  - q-c
  - q-event
  - q-gauge
  - q-hbar
  - q-patterns
  - q-reuse
  - q-th-2
  - q-workflows
  - q-z-bus
  - q0
  - q1
  - qlog
  - qn
  - receipt
  - simemp-gateway
  - ssl
  - structural-indirection
  - terminal-exactness
---

# Qphy — Quang Physics: Discrete Field Dynamics, Computational Thermodynamics, and Physical Entropy Accounting

| Field | Specification |
|---|---|
| **Document Title** | Qphy — Quang Physics: Discrete Field Dynamics, Computational Thermodynamics, and Physical Entropy Accounting |
| **Version** | 1.1.6 |
| **Last Updated** | 2026-12-16 |
| **Author** | Christophe Duy Quang Nguyen |
| **License** | [Scaling Source License (SSL) 1.0](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |
| **Status** | Candidate Domain Specification — Category D ({% include term.html id="complexity-degree" text="Complexity Degree 3" %}) |

---

## Normative References

The following documents establish the physical, structural, and legal constraints governing this specification. If a technical conflict arises, [`simemp.md`]({{ '/simemp.html' | relative_url }}) governs; if a structural conflict arises, [`abstractionLayers.md`]({{ '/abstractionLayers.html' | relative_url }}) governs; if a legal conflict arises, [`LICENSE.md`](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) governs. References are deliberately version-unpinned: each target document's front matter carries its own authoritative version, so this specification never duplicates drift-prone patch state.

| Document | Role | Target |
|---|---|---|
| `docs/simemp.md` | Constitutional constraints, thermodynamics, and [Dependencies Determinism]({{ '/glossary.html' | relative_url }}#dependencies-determinism) | [simemp.html]({{ '/simemp.html' | relative_url }}) |
| `docs/abstractionLayers.md` | Layer architecture and [SIMEMP Gateway]({{ '/glossary.html' | relative_url }}#simemp-gateway) validation | [abstractionLayers.html]({{ '/abstractionLayers.html' | relative_url }}) |
| `docs/qnPrimitive.md` | Universal Envelope, operational axioms, and [Optimization Morphisms]({{ '/glossary.html' | relative_url }}#q-reuse) | [qnPrimitive.html]({{ '/qnPrimitive.html' | relative_url }}) |
| `docs/q0_q1.md` | Primary genesis origin [Q(0)]({{ '/glossary.html' | relative_url }}#q0) and first unit [Q(1)]({{ '/glossary.html' | relative_url }}#q1) | [q0_q1.html]({{ '/q0_q1.html' | relative_url }}) |
| `docs/q2_q9.md` | Single-digit secondary DCC anchors and single-digit spectrum | [q2_q9.html]({{ '/q2_q9.html' | relative_url }}) |
| `docs/qm.md` | Constructive numeric leaf substrate and Diophantine division constraints | [qm.html]({{ '/qm.html' | relative_url }}) |
| `docs/qm_geometry.md` | Multi-axial frames, Clifford geometric algebra, and float-free rotations | [qm_geometry.html]({{ '/qm_geometry.html' | relative_url }}) |
| `docs/qm_calculus.md` | Discrete Exterior Calculus, continued fractions, and invariant dynamics | [qm_calculus.html]({{ '/qm_calculus.html' | relative_url }}) |
| `docs/qexpr.md` | Layer 3 Content-Addressed Expression DAG container | [qexpr.html]({{ '/qexpr.html' | relative_url }}) |
| `docs/qs.md` | Constructive relational intent and [Intent Contracts]({{ '/glossary.html' | relative_url }}#intent-contract) | [qs.html]({{ '/qs.html' | relative_url }}) |
| `docs/qlog.md` | Constructive type theory, pattern verification, and inferential modes | [qlog.html]({{ '/qlog.html' | relative_url }}) |
| `LICENSE.md` | Scaling Source License 1.0 governing the [Licensed Work]({{ '/glossary.html' | relative_url }}#licensed-work) | [LICENSE.md](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |

---

## Revision Record (v1.1.1)

Under **Axiom 13** this is a new versioned artifact; the v1.1.0 record and all prior records are preserved verbatim. This amendment resolves the verified open DeepReview v0.6 findings against `docs/simemp.md` v1.4.2, `docs/boc.md` v0.4.3, and `docs/qnPrimitive.md` v1.4.2: §7.1 corrects the graded anti-commutative sign relation to `u ∧ v = - v ∧ u` with the exact `(-1)^{p·q}` degree condition; §8.2 replaces scalar SIMEMP-compliance maximization with the two-stage BOC policy (`C_valid` then `LexKey` minimization); §5.2 binds `RECEIPT_PHYSICAL_VIOLATION` to the sealed Axiom-6 terminal `REJECTION_BY_GATEWAY`; and a Rung-0/Rung-1 demarcation note is added to §7. The sealed twelve-status registry is `docs/abstractionLayers.md` §3.6. No new term includes are introduced.

| Change | Section | Source | Type |
|---|---|---|---|
| **Wedge sign corrected** `u ∧ v = - v ∧ u` + `(-1)^{p·q}` degree parity | §7.1 | `AiReviewQnIRv0.6_DeepReview.md` Section II.6 item 3 | editorial/mathematical |
| **Two-stage BOC** replaces scalar compliance maximization | §8.2 | `docs/simemp.md` §7; `docs/boc.md` v0.4.3 | alignment |
| **`RECEIPT_PHYSICAL_VIOLATION` → `REJECTION_BY_GATEWAY`** | §5.2 | `docs/abstractionLayers.md` §3.6 | alignment |
| **Rung-0 vs Rung-1+ demarcation** (`Qphy<unit(...)>`, `leash` active; DEC/simplicial deferred) | §7 | `AiReviewQnIRv0.6_DeepReview.md` Section II.6 | clarification |

## Revision Record (v1.1.2)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v1.1.1)` and all prior records are preserved verbatim. This amendment resolves the verified open DeepReview v0.7 finding of `AiReviews/AiReviewQnIRv0.7_DeepReview.md` on §7.1: swapping two homogeneous differential forms flips the orientation `σ` if and only if both degrees `p` and `q` are odd (`(-1)^{p·q} = -1`); if either factor has even degree, they commute. No rule, anchor, or committed byte changes. No new term includes are introduced.

## Revision Record (v1.1.3)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v1.1.2)` and all prior records are preserved verbatim. This amendment resolves the verified open findings of `AiReviews/AiReviewQnIRv0.8_DeepReview.md` (Part II.3 items 6 and 8): §7.1 gains the `leash(...)` Rung-0 erasure clarification; §4.1 mirrors the epistemic entropy-export clarification of `docs/simemp.md` §4.2; §7.2 item 4's ceiling is renamed to logical-work wording; §6.2 states the telemetry-envelope coupling between the double leashes; and the §5 `Q(Z_bus)` row's "static leakage leak" typo is corrected. No new term includes are introduced; the `terms_used` bijection is preserved exactly (32 == 32).

## Revision Record (v1.1.4)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v1.1.3)` and all prior records are preserved verbatim. This amendment is the `qphy.md` leg of the coordinated **Two-Layer Duration Contract** package (`docs/simemp.md` v1.5.0 §4.3/§4.4; `docs/dcc_profile.md` v0.1.0-draft.8; `docs/boc.md` v0.4.6 version sync). Four changes are stated here. First, §4.2 states the **time dual** of the Joule-per-`U` translation: the declared compute-side cycle bound `τ_compute` and the minimum sustained reference clock `f_clk_ref`, so the device translation is the pair `(τ_compute, f_clk_ref)` alongside `(α_compute, β_bus)`. Second, §4.3 identifies the frequency symbol `f` of the bus-dissipation formula as that declared reference clock `f_clk_ref`, closing a previously dangling symbol. Third, §5.1 anchors duration bounds as `Qphy<unit(s), T>` and power bounds as `Qphy<unit(J/s), T>` — both already admissible under the `unit_atom`/`unit_expr` grammar, and distinct under Gate 9 string equality, so neither may be abbreviated to `W`. Fourth, §6.2 supplies the missing **rate** coupling `E_phys · 1 ≤ P_thermal · T_phys`, cross-multiplied in exact rational arithmetic, which makes the previously declared-but-unused `P_thermal` cap enforceable. No term includes are introduced; the `terms_used` bijection is preserved exactly (32 == 32).

## Revision Record (v1.1.5)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v1.1.4)` and all prior records are preserved verbatim. This amendment is the `qphy.md` leg of the duration-contract bound-direction repair (`docs/simemp.md` v1.5.1 §4.4, Deep Review v0.9 findings C1/D2). Two changes are stated here. First, §4.3 binds the frequency of the bus-dissipation formula at the declared **maximum** sustained clock `f_clk_max` — bus power grows with frequency, so the minimum reference clock under-bounds worst-case dissipation — while `f_clk_ref` remains the reference clock against which the cycle bounds `τ_t`/`τ_compute` are expressed for duration projection. Second, §6.2 redeclares the thermal rate check against the lower duration bound `T_phys_min` (or an enforced pacing window) of `docs/simemp.md` §4.4 v1.5.1, superseding the `T_phys` upper-bound reading of the v1.1.4 rate coupling. No anchor, unit typing, charge, or digest changes. No new term includes are introduced; the `terms_used` bijection is preserved exactly (32 == 32).

## Revision Record (v1.1.6)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v1.1.5)` and all prior records are preserved verbatim. This amendment resolves the verified open domain findings of `AiReviews/AiReviewQnIRv0.9_DeepReview.md` (triage items D1, D8, D10, D12): §6.2's coupling formula now carries the trajectory's kinetic/potential terms (`ΔE_kinetic + ΔE_potential + α_compute · U_op + β_bus · U_mem <= E_battery`), which the prose and the external-leash item already required — the earlier formula checked only converted compute energy and left the external leash outside the inequality; §4.3 term provenance restates the two-axis lookup-bound tables as profile-fixed static bounds qualified/verified at Layer-0 onboarding, matching `docs/simemp.md` §4.4 v1.4.4; §8.2 item 1's `G = 1.0` float literal is restated as the exact construct `G = 1`; and the §5 anchor table's two overlong `Q(c)` and `Q(Z_bus)` rows are reflowed to the table's 80-column width with no content removed. No anchor name, unit, coefficient, or committed byte changes; no new glossary slug and no new term include is introduced, and the `terms_used` bijection is preserved exactly (32 == 32).

## Review Integration Record (v1.1.0)

Source: [`docs/AiReviews/AiReviewQnIRv0.2.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/AiReviewQnIRv0.2.md) — verbatim transcript and artifact of record of the Loop-2 adversarial review by Kimi K3.1-Pro (October 27th, 2026) of the QnIR v0.2 candidate draft v0.2.2 — as integrated upstream by the two committed anchors this file mirrors: the constitutional two-axis Layer-0 Hardware Telemetry Envelope of `docs/simemp.md` v1.3.0 and the operational two-axis admission predicate of `docs/qnPrimitive.md` v1.4.0 (§1.15 term provenance, §5.9 margin governance and Admission Ledger). Six committed records flag this file's mirror obligation — the physical-impedance breakeven grounding of §4.3 inherits the two-axis form and the tier-table naming (`docs/qnPrimitive.md` v1.4.0 flags the tier-table naming; `docs/qlog.md` v1.2.0, `docs/qm.md` v1.4.0, `docs/qm_geometry.md` v1.3.0, `docs/qexpr.md` v1.4.0 and `docs/qstructures.md` v0.2.0 flag the two-axis form, the last naming this update the last open content mirror of the Q(reuse) re-issue wave) — discharged here. The committed `docs/simemp.md` v1.3.0 record additionally directs this file to name the Layer-0 calibration-benchmark anchors at its next versioned update (the condensed specification prototypes `Q(Zbus)` / `Q(th2)`, which are not yet canon) — discharged as the §5 canonical anchor naming. Qphy makes no new policy adjudication of its own: the margin range `[1, 64]` and the recommended preset (`κ_dcc = 2`, `κ_t = 4`) are inherited unchanged from `docs/qnPrimitive.md` §5.9. Under **Axiom 13**, this file is a new versioned artifact; no prior content is mutated in place; the withdrawn v1.0.5-era wording is preserved verbatim in this record. New constructions introduced below are tagged **[v1.1.0 — CANDIDATE]** pending BOC sealing; editorial corrections are applied directly and recorded here.

**Withdrawn wording (v1.0.5-era, preserved verbatim):** the §4.3 item-2 grounding sentence "This physical impedance formalizes the thermodynamic breakeven equation governing Q(reuse) in `docs/qlog.md` (§5.2)." with its item title "Breakeven Grounding" (the sentence's live `term.html` include is rendered as plain "Q(reuse)" here to keep the record inert). The withdrawn sentence grounds a single ("thermodynamic") breakeven equation; the committed breakeven is the Two-Axis Consequentiality Breakeven over the `docs/simemp.md` §4.4 envelope, so the single-axis grounding carries no latency-axis verdict — the QO-17 defect class.

| Change | Section | Reviewer source | Type |
|---|---|---|---|
| **Two-axis grounding re-issue**: §4.3 item 2 is re-issued as the Two-Axis Breakeven Grounding — the capacitive transport impedance of this section is grounded as the physical source of the work axis (declared per-tier lookup work bounds `τ_U[tier(h)]`, bus-dissipation term of the declared direct-path cost model) and the finite signal propagation horizon (the physical Q(c) anchor of §5.1) as the physical source of the latency axis (declared per-tier worst-case lookup latency bounds `τ_t = { τ_reg, τ_L1, τ_L2, τ_L3, τ_DRAM, τ_storage, τ_remote }`, cycles against the node's declared reference clock — the tier-table naming inherited from the `docs/simemp.md` §4.4 Latency Telemetry Envelope); admission re-pointed to the canonical predicate of `docs/qnPrimitive.md` §1.15/§5.9 (mirrored at `docs/qlog.md` §5.2) with compact term provenance (declared cost model, Layer-0 Historical Calibration Benchmark calibration, No-Implicit fallback, ties resolve to Direct Compute, Admission Ledger `W_gross_reserve`/`W_actual_charge`/`W_refund`/`W_net`); margin range `[1, 64]` with preset `κ_dcc = 2`/`κ_t = 4` inherited unchanged; the work-axis-only "thermodynamic breakeven equation" grounding is withdrawn (no latency-axis verdict — the QO-17 defect class) | §4.3 | `QO-17` (via `docs/qnPrimitive.md` v1.4.0); consequentiality constraint (`docs/simemp.md` §4.4); F1 declared-bound discipline | CANDIDATE |
| **Canonical anchor naming**: new §5 naming paragraph declares the five anchor contract designations (`DCC_ANCHOR_SECOND_LAW_v1`, `DCC_ANCHOR_CAUSAL_HORIZON_v1`, `DCC_ANCHOR_ACTION_PLANCK_v1`, `DCC_ANCHOR_MEMORY_WALL_v1`, `DCC_ANCHOR_DEC_D_v1`) as the canonical Layer-0 calibration-benchmark anchor names and maps the condensed-specification prototype spellings `Q(Zbus)` → `Q(Z_bus)` and `Q(th2)` → `Q(th_2)` so no distinct canon status is inferred for the prototypes | §5 | `docs/simemp.md` v1.3.0 cross-file dependency (Layer-0 calibration-benchmark anchor naming) | CANDIDATE |
| Version and date bumps in the front matter and Document Metadata table (1.0.5 → 1.1.0; 2026-10-19 → 2026-10-28) | front matter, metadata table | Editorial consequence of the re-issues | EDITORIAL |

Cross-file dependencies flagged (deferred under the one-file-at-a-time discipline): glossary — the `q-table` definition's "breakeven inequality" wording inherits the two-axis form at the next glossary update (registered pre-wave, it cites the committed Q(reuse) analysis; unchanged by this file); no other open content mirror remains in the Q(reuse) re-issue wave — every file that states the Q(reuse) admission shape (`docs/qnPrimitive.md`, `docs/qlog.md`, `docs/qm.md`, `docs/qm_geometry.md`, `docs/qexpr.md`, `docs/qstructures.md`, `docs/qphy.md`) now carries the two-axis form; the substantive next horizon is the QnIR v0.3 minimal executable core per the Loop-2 repair sequence. No new `term.html` includes are used in this update — the re-issued §4.3 re-uses only the `q-reuse` include that pre-dates it — under the standing no-dead-entries discipline of `docs/qs_history.md` §8; front matter `terms_used` unchanged (32 entries).

---

## 1. Epistemic Stance and Working Hypothesis Notice

### 1.1. Constructive Working Hypothesis Baseline
This specification is formulated within the Recursive Search Loop ([`docs/simemp.md`]({{ '/simemp.html' | relative_url }}) §2). It establishes **$\mathrm{Qphy}$ (Quang Physics)** as the third foundational Base Domain of the Qn universe. 

All formulations herein represent provisionally consistent hypotheses. In accordance with the Anti-Calcification Principle, permanent finality is reserved until empirical telemetry is derived across physical silicon runtimes. The architecture preserves structural elasticity through {% include term.html id="structural-indirection" %}.

### 1.2. The Physical Root of Finiteness (Layer 0 Grounding)
Classical physics often treats computation as an immaterial process operating over continuous coordinate fields ($\mathbb{R}^n$). In the {% include term.html id="qn" %} computational universe, **computation is an irreversible non-equilibrium thermodynamic process**.

$\mathrm{Qphy}$ is anchored directly to {% include term.html id="layer-0" text="Layer 0" %} (Physical Substrate: commodity silicon, parasitic wire capacitance, ring oscillator noise, and Landauer dissipation limits). A physical simulation or computation is valid if and only if its state transitions satisfy {% include term.html id="dependencies-determinism" %}:

$$H(S_t \mid \mathcal{D}(S_t)) = 0$$

<pre>
 ┌──────────────────────────────────────┬──────────────────────────────────────┐
 │ CLASSICAL CONTINUOUS PHYSICS         │ Qphy CONSTRUCTIVE COMPUTATIONAL PHYS │
 ├──────────────────────────────────────┼──────────────────────────────────────┤
 │ • Continuous spacetime manifolds R^4 │ • Discrete simplicial complexes K    │
 │   and differential field equations.  │   and multi-axial Clifford frames.   │
 │ • Permits unphysical singularities   │ • Singularity-free by construction:  │
 │   (Infinite fluid velocity / poles). │   Spatial scale quantum δ_z(d).      │
 │ • Zero-energy computation ghost      │ • Thermodynamic Double-Leash:        │
 │   (Ignores Landauer dissipation).    │   Meters simulated and real work U.  │
 │ • Unmetered real numbers and dense   │ • Discrete cochains, exact Stokes,   │
 │   floating-point tensors.            │   and float-free Cayley rotors.      │
 └──────────────────────────────────────┴──────────────────────────────────────┘
</pre>

---

## 2. Abstraction Layer Placement and Inter-Domain Coupling

### 2.1. The Base Triad Architecture (Qs ⊗ Qm ⊗ Qphy)
Conforming to `docs/qs.md` (§7), physical reality is not generated from pure mathematical logic. The computational universe is grounded upon three mutually orthogonal Base Domains:

$$\mathbf{C}_{\text{total}} = \mathbf{C}_{\mathrm{Qs}} \otimes \mathbf{C}_{\mathrm{Qm}} \otimes \mathbf{C}_{\mathrm{Qphy}}$$

- **$\mathrm{Qm}$ (Mathematics):** Supplies discrete scalar arithmetic, orthogonal Clifford frames ($\mathcal{C}\ell_{p,q}$), and discrete calculus coboundaries ($\mathbf{d}$).
- **$\mathrm{Qs}$ (Semantics):** Supplies observer framing, semantic blades, and human {% include term.html id="intent-contract" text="Intent Contracts" %}.
- **$\mathrm{Qphy}$ (Physics):** Supplies physical non-equilibrium thermodynamics, energy dissipation bounds, and physical conservation laws.

### 2.2. The Grounding Coupling with Qlog
The physical domain cannot be synthesized by squaring mathematical logic:

$$\mathbf{C}_{\text{Qphy}} \neq (\mathbf{C}_{\text{Qm}} \otimes \mathbf{C}_{\text{Qs}})^2$$

However, $\mathrm{Qphy}$ requires {% include term.html id="qlog" %} to type-check and assemble its physical trajectories:

<pre>
                         THE BASE DOMAIN COUPLING
                     Qm (Geometry)          Qs (Observer Intent)
                           │                      │
                           └──────────┬───────────┘
                                      │ Categorical Tensor Product
                                      ▼
                            Qlog (Logics & Verification)
                                      │
                                      ▼ Types & Guides
                            Qphy (Physical Reality)
                            • Anchored to Layer 0 Silicon
                            • Landauer Dissipation Quantum
                            • Discrete Simplicial Cochains
</pre>

- **Physical Laws as {% include term.html id="q-patterns" text="Q(patterns)" %}:** Every physical transition template (e.g., a discrete symplectic integration step) is an invariant `Q(pattern)`.
- **Physical Trajectories as {% include term.html id="q-workflows" text="Q(workflows)" %}:** Time evolution across intervals is an assembled `Q(workflow)` bounded by finite metric budgets.
- **Conservation Laws as Type Judgments:** Checking whether a physical state satisfies energy or charge conservation is a constructive type judgment: $\Gamma \vdash S : \mathrm{Conserved}(E_0)$.

---

## 3. Constructive Field Dynamics on Discrete Simplicial Lattices

### 3.1. Discrete Differential Forms as Cochain Fields
Classical continuous tensor fields with coordinate indices ($T^{\mu\nu}$) are replaced in $\mathrm{Qphy}$ by **cochains** evaluated over oriented simplicial complexes $K$ (`docs/qm_calculus.md`):
- **$0$-Cochains (Scalars):** Electrostatic potential, temperature, and mass densities evaluated on mesh vertices.
- **$1$-Cochains (Circulations):** Fluid velocity vectors and electric field circulations integrated along oriented edges.
- **$2$-Cochains (Fluxes):** Magnetic induction flux and fluid vorticity evaluated across oriented planar faces.

### 3.2. Singularity Immunity via Scale Lattices (δ_z)
In classical continuous mechanics, non-linear partial differential equations permit unphysical finite-time singularities (e.g., infinite velocity blowups in Navier–Stokes equations). 

$\mathrm{Qphy}$ provides structural immunity against physical singularities:
1. **Discrete Lattice Cutoff:** Physical gradients are strictly bounded by the discrete scale quantum $\delta_z(d)$ along dimensional axes (`docs/qm.md` §3.3). Spatial points cannot approach distance zero.
2. **Dissipative Viscous Sinks:** Physical fields dissipate excess energy into microscopic thermal noise, exporting operational entropy via signed receipts.
3. **Totality by Budget ({% include term.html id="axiom-6" text="Axiom 6" %}):** Simulation workflows carry an explicit work ceiling in units of $U$. Unbounded velocity divergence is physically impossible; execution halts cleanly upon budget exhaustion.

### 3.3. Exact Topological Conservation (d² ≡ Q(0))
In $\mathrm{Qphy}$, conservation laws do not rely on asymptotic floating-point limits. They are exact algebraic identities derived from the **Discrete Exterior Derivative** ({% include term.html id="discrete-exterior-derivative" text="d" %}):

$$\mathbf{d} \circ \mathbf{d} \equiv Q(0)$$

By the Poincaré lemma on discrete simplicial meshes, the boundary of a boundary is empty ($\partial \partial \equiv \emptyset$). Consequently:
- **Conservation of Magnetic Flux (Maxwell):** $\mathbf{d} F \equiv Q(0)$ holds identically with zero numerical leakage.
- **Conservation of Electric Charge:** $\mathbf{d} \star J \equiv Q(0)$ is an exact topological identity.
- **Discrete Stokes' Invariant:** Boundary flux integrals equal interior coboundary evaluations with zero remainder error.

---

## 4. Non-Equilibrium Computational Thermodynamics

### 4.1. The Open System Entropy Balance (Prigogine Formulation)
A physical computing system is an **open thermodynamic engine**. In accordance with non-equilibrium thermodynamics, internal computational stability requires expending work to export operational entropy (`docs/simemp.md` §4.2):

$$dS = dS_{\text{int}} + dS_{\text{ext}}, \quad \text{where } dS_{\text{ext}} \lt 0$$

Thermal noise, bus line jitter, and transmission faults maximize internal entropy ($dS_{\text{int}} \gt 0$). The system restores internal order by exporting entropy through immutable, signed {% include term.html id="receipt" text="Road Receipts" %} ($\mathcal{R}_{\mathrm{road}}$).

**Amendment [v1.1.3 — epistemic export mirror].** Mirroring `docs/simemp.md` §4.2: the entropy exported by a bounded receipt is **epistemic, not thermal** — a receipt compresses audit state for an external verifier, reducing the verifier's information uncertainty about the transition it attests. The physical act of allocating, hashing, signing, and transmitting that receipt is itself irreversible Layer-0 work and **increases** internal dissipation (`dS_internal > 0`) on the emitting node; the Prigogine balance above is an accounting-structure analogy, not an identity of thermodynamic quantities, and the physical energy ledger is carried separately by the Layer-0 Hardware Telemetry Envelope (§4.2, `docs/simemp.md` §4.4).

### 4.2. Physical Calibration of the Abstract Compute Unit U
The transition from local origin {% include term.html id="q0" text="Q(0)" %} to unit {% include term.html id="q1" text="Q(1)" %} defines the {% include term.html id="compute-unit-u" text="Abstract Compute Unit U" %}:
- **The Landauer Bound:** At ambient temperature ($T = 300\text{ K}$), erasing one bit of physical information dissipates minimal thermodynamic work into the environment:

$$W(U) \ge k_B T \ln 2 \approx 2.87 \times 10^{-21} \text{ J}$$

- **Platform Invariance:** In software compilation, $U$ serves as the invariant accounting quantum. Physical hardware translation layers parameterize device-specific Joule-per-$U$ conversion factors without altering high-level metric envelopes. The same translation layers parameterize a **time dual** [v1.1.4]: the declared compute-side cycle bound `τ_compute` (worst-case compute cycles per $U$ on the critical path) and the declared minimum sustained reference clock `f_clk_ref` in hertz. The energy coefficients `(α_compute, β_bus)` and the time parameters `(τ_compute, f_clk_ref)` are both Layer-0 telemetry metadata (the Two-Layer Duration Contract of `docs/simemp.md` §4.4, v1.5.0); neither alters the high-level metric envelope, and $U$ remains device-independent.

### 4.3. The Capacitive Memory Wall Transport Impedance
Moving a packet of bits across a distance $\ell$ on physical silicon requires charging the parasitic capacitance $C$ of the metal interconnect at operating voltage $V$ and clock frequency $f$:

$$P_{\mathrm{bus}} = \alpha C(\ell) V^2 f + I_{\mathrm{leak}} V$$

**Reference-clock binding [v1.1.4].** The frequency symbol `f` in this dissipation formula is the profile's declared minimum sustained reference clock `f_clk_ref` of `docs/simemp.md` §4.4 (v1.5.0): the same clock that every declared per-tier cycle bound `τ_t` and the compute-side cycle bound `τ_compute` are expressed against, and the denominator of the node-projected duration `T_phys`. Bus dissipation and duration therefore share one declared reference clock rather than two independent frequency parameters.

**Power-clock binding [v1.1.5 — supersedes the v1.1.4 binding for the dissipation formula].** Worst-case bus power grows with frequency, so the `f` of the dissipation formula above is bound at the profile's declared **maximum** sustained clock `f_clk_max`, not at the minimum reference clock: binding power at `f_clk_ref` under-bounds worst-case dissipation exactly when the bus runs faster than the reference. `f_clk_ref` remains the reference clock against which every declared cycle bound (`τ_t`, `τ_compute`) is expressed for the duration upper bound `T_phys` of `docs/simemp.md` §4.4 (v1.5.1); the two clocks carry distinct roles — cycle-bound reference for duration, ceiling clock for power — and neither role may be substituted for the other.

1. **Distance-Dependent Transport Cost:** Transporting bits across the Memory Wall incurs a strictly greater metric cost than local register operations ($W_{\mathrm{bus}} \gg W_{\mathrm{register}}$).
2. **Two-Axis Breakeven Grounding [v1.1.0 — CANDIDATE]:**  
   This physical impedance grounds the **work axis** of the Two-Axis Consequentiality Breakeven governing {% include term.html id="q-reuse" %}: the capacitive transport cost $P_{\mathrm{bus}}$ is the physical source of the declared per-tier lookup work bounds `τ_U[tier(h)]` and of the bus-dissipation term of the declared direct-path cost model, while the finite signal propagation horizon of the same interconnect — the physical Q(c) anchor of §5.1, built from local dielectric propagation delays — is the physical source of the **latency axis**: the declared per-tier worst-case lookup latency bounds `τ_t = { τ_reg, τ_L1, τ_L2, τ_L3, τ_DRAM, τ_storage, τ_remote }` (cycles against the node's declared reference clock) of the Latency Telemetry Envelope ([`docs/simemp.md`]({{ '/simemp.html' | relative_url }}) §4.4). Admission remains governed by the canonical predicate of [`docs/qnPrimitive.md`]({{ '/qnPrimitive.html' | relative_url }}) §1.15/§5.9, mirrored at `docs/qlog.md` §5.2:

`Admit(Q(reuse)) ⟺ ( ΔW_compute > κ_dcc · (τ_U[tier(h)] + ε_U) ) ∧ ( Δt_compute_bound > κ_t · (τ_t[tier(h)] + ε_t) )`

   **Term provenance [v1.1.0 — CANDIDATE].** `h` is the referenced commitment and `tier(h)` its declared memory tier; `ΔW_compute` and `Δt_compute_bound` are the DCC-declared worst-case work and latency bounds of the direct compute path under the profile's declared cost model; `τ_U[tier(h)]` and `τ_t[tier(h)]` are the declared per-tier worst-case lookup bounds of the two-axis envelope, **profile-fixed static bounds qualified/verified at Layer-0 onboarding** through the Historical Calibration Benchmark receipt class of `docs/simemp.md` §4.4 (v1.4.4); `ε_U` and `ε_t` are the declared gateway overhead slacks; `κ_dcc` and `κ_t` are the declared advantage margins within the governance-bounded range `[1, 64]` (recommended preset `κ_dcc = 2`, `κ_t = 4`, inherited unchanged from `docs/qnPrimitive.md` §5.9). All quantities are declared, never runtime-sampled; an undeclared quantity forces the safe Direct-Compute fallback, and ties resolve to Direct Compute. Every admitted reuse executes under the Admission Ledger (`W_gross_reserve`, `W_actual_charge`, `W_refund`, `W_net`) of `docs/qnPrimitive.md` §5.9. An energetically cheap but latency-slower lookup converts the Memory Wall from a harvestable resource into a pure stall: the transport impedance formalized in this section is harvested rather than suffered only under the two-axis verdict.

---

## 5. The Canonical Physical Q(anchor) Spectrum

In $\mathrm{Qphy}$, physical constants are not hardcoded static variables. They are **constructively built Qn artifacts derived from an explicit {% include term.html id="historical-calibration-benchmark" %}**, whose anchor status emerges as their topological centrality ($\chi$) expands across the causal DAG:

<pre>
                  THE 5 PHYSICAL Q(anchor) LANDMARKS IN Qphy
 ┌──────────┬─────────────────────────────┬────────────────────────────────────┐
 │ ARTIFACT │ ANCHOR CONTRACT DESIGNATION │ CONSTRUCTIVE DERIVATION SOURCE     │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(th_2)  │ DCC_ANCHOR_SECOND_LAW_v1    │ Calibrated via hardware sensor temp│
 │          │ (Entropy & Landauer Bound)  │ T, Q(1), and DCC_ANCHOR_LN2.       │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(c)     │ DCC_ANCHOR_CAUSAL_HORIZON_v1│ Calibrated via interconnect        │
 │          │ (Finite Speed of Light c)   │ dielectric velocity in the         │
 │          │                             │ Minkowski frame Cl(1,3)            │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(ℏ)     │ DCC_ANCHOR_ACTION_PLANCK_v1 │ Calibrated via Northcott height    │
 │          │ (Bekenstein-Margolus Limit) │ ceilings and discrete state quantum│
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(Z_bus) │ DCC_ANCHOR_MEMORY_WALL_v1   │ Calibrated via bus line capacitance│
 │          │ (Ohmic Line Dissipation)    │ impedance and static leakage       │
 │          │                             │ current.                           │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(gauge) │ DCC_ANCHOR_DEC_D_v1         │ Verified via discrete coboundary   │
 │          │ (Poincaré Coboundary d²≡0)  │ topological nilpotency on mesh K.  │
 └──────────┴─────────────────────────────┴────────────────────────────────────┘
</pre>

**Canonical anchor naming [v1.1.0 — CANDIDATE].** The anchor contract designations of the table above — `DCC_ANCHOR_SECOND_LAW_v1`, `DCC_ANCHOR_CAUSAL_HORIZON_v1`, `DCC_ANCHOR_ACTION_PLANCK_v1`, `DCC_ANCHOR_MEMORY_WALL_v1`, and `DCC_ANCHOR_DEC_D_v1` — are the canonical Layer-0 calibration-benchmark anchor names of this specification: they are the designations under which the physical Q(anchor) spectrum of §5 is calibrated and referenced by Layer-0 telemetry anchoring (the role `docs/simemp.md` records for this file). The prototype spellings `Q(Zbus)` and `Q(th2)` used by the condensed specification ([`docs/AiReviews/Qn-Universe_to_QnIR-v0.1_Condensed-Specification_DRAFT-v0.1.pdf`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/Qn-Universe_to_QnIR-v0.1_Condensed-Specification_DRAFT-v0.1.pdf)) are not canon artifacts of their own: `Q(Zbus)` denotes `Q(Z_bus)` (`DCC_ANCHOR_MEMORY_WALL_v1`), and `Q(th2)` denotes `Q(th_2)` (`DCC_ANCHOR_SECOND_LAW_v1`).

### 5.1. Universal Physical Anchors and Capability Contracts
- **{% include term.html id="q-th-2" text="Q(th_2)" %} (The Second Law Anchor):** Built from sampled thermal receipts and $\ln 2$ continued fraction generators. Enforces non-zero heat dissipation for bit-erasure.
- **{% include term.html id="q-c" text="Q(c)" %} (The Relativistic Causal Horizon Anchor):** Built from local dielectric propagation delays. Enforces finite signal speed ($\tau \ge \Delta x / v_{\mathrm{signal}}$). **[v1.1.4]** This anchor is where declared duration bounds are typed: a projected duration is a `Qphy<unit(s), T>` quantity and a power/rate bound is a `Qphy<unit(J/s), T>` quantity. Both spellings are admissible — `s` is a declared `unit_atom` and `J/s` a declared `unit_expr` ratio — and they are distinct strings under Gate 9 equality, so a duration MUST NOT be spelled `unit(m s)` and a rate MUST NOT be abbreviated to `unit(W)`.
- **{% include term.html id="q-hbar" text="Q(ℏ)" %} (The Quantum Action Anchor):** Built from height ceilings ($H_{\max}$) and quantum action limits. Forbids unmetered infinite information density in finite registers.
- **{% include term.html id="q-z-bus" text="Q(Z_bus)" %} (The Memory Wall Transport Anchor):** Built from parasitic wire capacitance measurements ($P = \alpha C V^2 f + I_{\mathrm{leak}} V$).
- **{% include term.html id="q-gauge" text="Q(gauge)" %} (The Topological Conservation Anchor):** Built from simplicial mesh topology. Enforces exact coboundary nilpotency ($\mathbf{d}^2 \equiv Q(0)$).

### 5.2. The Physical Inconsistency Collapse Cascade and Circuit Breakers
If an execution profile or autonomous workflow claims a trajectory that violates an emergent physical anchor:
1. **Immediate Inconsistency Cascade:** The physical anchor destabilizes, threatening to corrupt downstream causal cones $\mathcal{C}^+(\alpha)$.
2. **Gateway Circuit Breaker:** The {% include term.html id="simemp-gateway" %} intercepts the invalid transition, halting execution and emitting `RECEIPT_PHYSICAL_VIOLATION` (sealed Axiom-6 terminal status `REJECTION_BY_GATEWAY`, `docs/abstractionLayers.md` §3.6).
3. **Protection of Silicon and Lineage:** Halting at the gateway prevents physical thermal runaway on hardware chips and protects downstream causal lineage from ungrounded physics.

---

## 6. The Axiomatic Computational World Model

$\mathrm{Qphy}$ operates as an **Axiomatic, Thermodynamically Grounded Computational World Model** for autonomous systems and robotics.

<pre>
            STATISTICAL AI WORLD MODEL vs. Qphy AXIOMATIC MODEL
 ┌──────────────────────────────────────┬──────────────────────────────────────┐
 │ STATISTICAL AI WORLD MODELS (IRL)    │ Qphy AXIOMATIC WORLD MODEL (Qn)      │
 ├──────────────────────────────────────┼──────────────────────────────────────┤
 │ • Continuous latent tensors (R^d).   │ • Discrete multivector blades (Qm).  │
 │ • Statistical physics mimicry        │ • Invariant conservation laws        │
 │   (Learned from video/sensor logs).  │   (d² ≡ Q(0), Noether symmetries).   │
 │ • Compounding drift: Future rollouts │ • Terminal Exactness (r = Q(0)):     │
 │   decay into hallucinations/blur.    │   Zero metric drift across rollouts. │
 │ • Unmetered execution: Ignores the   │ • The Thermodynamic Double-Leash:    │
 │   energy cost of computing the plan. │   Meters both simulated & real work. │
 └──────────────────────────────────────┴──────────────────────────────────────┘
</pre>

### 6.1. Axiomatic Invariance vs. Statistical Latent Hallucination
Contemporary deep learning world models approximate physics through statistical correlation over continuous latent spaces. They suffer from physical hallucinations: objects morphing, phantom forces, and non-conservation of energy.  
In $\mathrm{Qphy}$, physical laws are discrete algebraic invariants. Hallucinations are prevented by construction: an unphysical state cannot compile through the gateway.

### 6.2. The Thermodynamic Double-Leash on Autonomous Agents
Autonomous agents executing in the physical world are governed by two coupled energy boundaries:
1. **The External Leash (Simulated Mechanics):** The planned trajectory must satisfy environmental energy conservation ($\Delta E_{\mathrm{kinetic}} + \Delta E_{\mathrm{potential}} \le E_{\mathrm{battery}}$).
2. **The Internal Leash (Computational Work):** The computation required to verify the trajectory must itself fit within the allocated metric budget ($W \le W_{\mathrm{budget}}$ in units of $U$).

If the computational cost of planning a path exceeds available energy budgets, execution halts, forcing lower-complexity fallback actions.

**Coupling [v1.1.3; formula corrected at v1.1.6 — D1].** The two leashes above are coupled only through the Layer-0 Hardware Telemetry Envelope of `docs/simemp.md` §4.4: the Internal Leash's logical work `U_op`/`U_mem` converts to physical energy via the declared coefficients, and the External Leash is satisfiable only if that converted energy **plus the trajectory's kinetic/potential terms** fits `E_battery` — concretely, `ΔE_kinetic + ΔE_potential + α_compute · U_op + β_bus · U_mem <= E_battery` with `ΔE_kinetic`/`ΔE_potential` the exact rational trajectory energy deltas of item 1 and `α_compute`/`β_bus` the profile-fixed worst-case coefficients. The earlier v1.1.3 formula omitted the trajectory terms while its prose and item 1 both required them, leaving the external leash outside the checked inequality. No direct identity between `U` and Joules exists; the envelope inequality is the sole coupling, and both leashes MUST be checked against it at admission.

**Rate coupling [v1.1.4].** The envelope above bounds *energy*, not *power*, so a declared thermal cap in Watts was previously unenforceable: a rate needs a duration, and the envelope declared none. The Two-Layer Duration Contract of `docs/simemp.md` §4.4 (v1.5.0) supplies the node-projected `T_phys` in exact SI seconds, and the thermal leash becomes the cross-multiplied rate inequality `E_phys · 1 <= P_thermal · T_phys` — equivalently `P_thermal >= E_phys / T_phys` — with `P_thermal` declared as `Qphy<unit(J/s), T>` so that `unit(J/s) · unit(s) = unit(J)` holds by construction. The check MUST be performed by cross-multiplication in exact rational arithmetic, never by forming `1 / T_phys` or `1 / f_clk_ref` in floating point. Both sides remain Layer-0 telemetry metadata: they gate the leash at the node boundary and never feed back into a logical budget or an admission predicate.

**Rate coupling correction [v1.1.5].** The v1.1.4 rate check against the upper duration bound `T_phys` is superseded for the current context: `E_phys / T_phys` under-bounds realized average power whenever actual duration is shorter than the worst-case bound. The thermal leash is checked by cross-multiplication against the declared lower duration bound `T_phys_min` of `docs/simemp.md` §4.4 (v1.5.1) — `E_phys · 1 <= P_thermal · T_phys_min` — or against an enforced pacing window declared in its place; the equivalence `P_thermal >= E_phys / T` holds only at that lower bound. The exact-rational, never-floating-point discipline of v1.1.4 is unchanged.

### 6.3. Symplectic Preservation and Drift-Free Trajectories
Physical dynamical trajectories are integrated using discrete symplectic morphisms:
- Phase space volume (Liouville's theorem) is conserved exactly.
- Each time step achieves {% include term.html id="terminal-exactness" %} ($r = Q(0)$) or preserves exact Diophantine residuals.
- Trajectories can execute over billions of discrete steps with zero artificial numerical dissipation.

---

## 7. Functorial Tensor Symmetries and Bounded Context Ranges

### 7.1. Permutation-Invariant vs. Permutation-Sensitive Physical Tensors
Under the {% include term.html id="no-implicit-rule" %}, every tensor interaction in $\mathrm{Qphy}$ must declare its algebraic symmetry within its DCC Profile:
- **Permutation-Invariant (`DCC_SYM_COMMUTATIVE`):** Operations where component order carries zero physical difference (e.g., thermal energy accumulation, scalar potential sums). Child hashes are sorted lexicographically, enabling $\mathcal{O}(1)$ deduplication via {% include term.html id="q-reuse" %}.
- **Permutation-Sensitive (`DCC_SYM_NON_COMMUTATIVE`):** Operations where order dictates causality or direction (e.g., sequential time steps $S_t \otimes S_{t+\Delta t}$, non-commutative rotor sandwiches $R \vec{v} R^\dagger$). Order is strictly preserved.
- **Graded Anti-Commutative (`DCC_SYM_ANTI_COMMUTATIVE`):** Outer products of differential forms ($\vec{u} \wedge \vec{v} = -\, \vec{v} \wedge \vec{u}$). Swapping two homogeneous differential forms multiplies by the degree factor $(-1)^{p \cdot q}$, so the sign parity flips ($\sigma \to \mathcal{I}(\sigma)$) **if and only if both degrees $p$ and $q$ are odd**; if either factor has even degree, the forms commute ($(-1)^{p \cdot q} = +1$).

**Rung-0 active checks [v1.1.1].** At Rung 0, `Qphy` actively checks only the declared `Qphy<unit(...)>` unit identity (Gate 9, `E_UNIT_MISMATCH`) and the `leash(...)` telemetry bound; the DEC / simplicial structures of this section (graded cochains, the exterior derivative, and their sign conditions) are Rung-1+ design targets, deferred and not executed. **[v1.1.3 clarification]** The `leash(...)` bound is **not** runtime-enforced at Rung 0: lowering treats `leash(...)` as a `0 U` pass-through/erasure identity (`docs/qnlang.md` §7.1; `docs/dcc_profile.md` §6 records it pass-through), so the only actively checked Rung-0 physical contract is unit identity; telemetry-leash enforcement is deferred with the §6.2 coupling above.

### 7.2. The Four-Axis Bounded Context Range (R_ctx)
Physical state evaluations cannot occur across unbounded continuous space. Every physical evaluation requires an explicit Context Range:
1. **Scale Range:** Discrete zoom window $[z_{\min}, z_{\max}]$ parameterizing lattice resolution $\delta_z(d)$.
2. **Causal Horizon Range:** Monotonic causal index interval $[\kappa_{\mathrm{start}}, \kappa_{\mathrm{end}}]$.
3. **Dimensional Metric Frame:** Orthogonal spacetime frame $\mathcal{D}_{\mathrm{frame}} = \{d_t, d_x, d_y, d_z\}$.
4. **Thermodynamic Budget:** Maximum permissible logical work ceiling $W \le W_{\mathrm{budget}}$.

---

## 8. Causal Trajectories: Forward Simulation vs. Inverse Empirical Science

$\mathrm{Qphy}$ accommodates both directions across the causal arrow:

<pre>
               THE DUAL CAUSAL DIRECTIONS IN Qphy
 ┌─────────────────────────────────────────────────────────────────────────────┐
 │ FORWARD SIMULATION : Teleological Mechanics (Initial State ──► Future State)│
 │ • Domain : Robotics actuation, orbital kinematics, circuit simulation.      │
 │ • Pipeline: State S_t ──► Q(workflows) ──► Verified Target State S_(t+Δt).  │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ INVERSE RECONSTRUCTION : Empirical Physics (Observed State ──► Origin)     │
 │ • Domain : Astrophysics, spectroscopy, material failure, quantum sensing.   │
 │ • Pipeline: Observed State S_obs ──► Qlog Abduction ──► Latent Hamiltonian  │
 └─────────────────────────────────────────────────────────────────────────────┘
</pre>

### 8.1. Forward Symplectic Time Evolution (Q(workflows))
In forward simulation, a system predicts future physical states:
1. Initial physical state $S_0$ is configured inside a `Qexpr` container.
2. The system executes a sequence of symplectic {% include term.html id="q-patterns" text="Q(patterns)" %} generating discrete {% include term.html id="q-event" text="Q(events)" %}.
3. Intermediate checkpoints are verified using the {% include term.html id="anchor-cut" text="Anchor-Cut Invariant" %}, allowing external auditors to verify long simulations in $\mathcal{O}(K)$ receipt validations without replaying microscopic steps.

### 8.2. Inverse Causal Reconstruction of Physical Laws
In empirical observational physics across the {% include term.html id="historical-horizon" %}, observers measure an empirical terminal physical state $S_{\mathrm{obs}}$ (anchored as `MODAL_EMPIRICAL`) while the causal origin remains latent:

$$\text{Given } S_{\mathrm{obs}} \implies \text{Find } \big\langle S_0, \, \mathcal{H}_{\mathrm{sys}} \big\rangle \quad \text{such that} \quad \mathcal{H}(S_0) \equiv S_{\mathrm{obs}}$$

1. **Receipt Anchoring:** The observed state is ingested via verified hardware sensor receipts (`MODAL_EMPIRICAL`, $G = 1$).
2. **Candidate Hypothesis Generation:** Stochastic or neural modules propose ancestral Hamiltonians ($H_1 \dots H_n$).
3. **BOC Abductive Resolution:** The {% include term.html id="boc-policy" text="BOC Policy" %} first applies Tier-1 admission (`C_valid`: `I_Id ∧ I_Met ∧ I_Sec`) and then minimizes the declared lexicographic key `LexKey(H) = ( ImplicitDeps(H), perm_π(ΔW_worst(H), M_coupling(H), P_gap(H)) )` (`docs/simemp.md` §7; `docs/boc.md` §7), selecting the physical law that minimizes unmeasured entropy ($H(S \mid \mathcal{D}) \to 0$) and Landauer dissipation as expressed through those declared metrics. Ties are adjudicated under `docs/boc.md` §6, never by a scalar compliance score.
4. **Law Sealing:** The verified physical trajectory is sealed as an emergent `Q(pattern)`, joining the empirical physical registry.

---

## 9. License and Lineage Alignment

### 9.1. Paternity Reference
All derivative physical simulation models, thermodynamic solvers, robotics world models, and intermediate execution modules derived from $\mathrm{Qphy}$ must embed the canonical attribution:

> Derived from the original work by Christophe Duy Quang Nguyen under the Scaling Source License (SSL). Parent Repository: https://github.com/cdqn5249/cdqn

### 9.2. Open Core Invariants
The core physical constants, discrete exterior calculus mechanics, and thermodynamic accounting rules remain royalty-free for academic, non-commercial, and sub-threshold deployments under the {% include term.html id="open-core-invariant" text="Open Core Invariants" %} of the {% include term.html id="ssl" %}.

### 9.3. Statutory Safe Harbor and Passive Infrastructure
$\mathrm{Qphy}$ operates as passive, neutral physical and computational modeling infrastructure. It exercises no editorial inspection over, and makes no claim upon, sovereign user content, external simulation datasets, or sovereign {% include term.html id="payload" text="Payloads" %}.
