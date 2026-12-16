---
layout: page
title: BOC-Governed U-Guided Discovery — Roadmap Proposal
description: Candidate, non-promoted roadmap for turning invariant U and F_max from a passive cost meter into a governed discovery loop — equivalence witnessing, free generative search behind the SIMEMP Gateway, qualified hardware-capability projection, and a formal discovery and lower-bound horizon.
nav_exclude: true
---

# BOC-Governed U-Guided Discovery — Roadmap Proposal

| Field | Value |
|---|---|
| Status | `[PROPOSAL / CANDIDATE — NON-PROMOTED]` |
| Date | 2026-12-14 |
| Grounding baseline | `62180d5379317ea2746c0c380bb9ef3768d14012` (T194 sealed; `main == origin/main`, clean) |
| SIMEMP | v1.5.0 |
| BOC | v0.4.6 |
| QnLang | 0.1.0-draft.17 |
| Scope | Docs-only proposal. No `src/*` change, no canonical-spec promotion, no glossary slug, no `term.html` include. |
| T196 package | Two-Layer Duration Contract promoted docs-only into SIMEMP §4.3/§4.4, `dcc_profile.md`, `qphy.md` (+ BOC version sync): `U_crit` in `U`, `T_phys` in exact `s`, `L_exec = 1` at Alpha; stopped uncommitted for review. |

**Non-promotion notice.** This document is a candidate roadmap, not a specification and not a promotion. It introduces no normative rule, no glossary entry, and no schema. QnIR and QnLang remain `[PENDING]`; any item below becomes binding only through a separate reviewed task that updates the owning document. Every claim about existing behaviour is anchored to the sealed baseline or to the cited sections of SIMEMP, BOC, and QnLang.

## 1. Problem Statement and the Four Missing Pillars

### 1.1 What U and F_max already do

The Abstract Compute Unit U is a platform-invariant logical work quantum: the minimal governed transition `Q(0) → Q(1)` costs exactly 1 U, and static instruction costs, totality guarantees, and cross-node receipt verification are all expressed in U (SIMEMP §4.4). `F_max` is the exact peak frame-liveness bound used by the compiler's work accounting (T127/T192), so it bounds the live frame a candidate may demand. Together they make cost **measurable** and **bounded**.

They do not, by themselves, make discovery **possible**. U plus `F_max` is a **passive meter**: it can price a program that already exists and reject one that exceeds a declared ceiling, but it cannot propose a program, prove that a proposal means the same thing as a specification, project a logical bound onto a concrete target, or state when a search has exhausted what it can know. The four pillars below are the missing active capabilities.

### 1.2 Pillar A — Equivalence Witnessing

**Current state.** Rust and Python implementations agree over a frozen fixture corpus, and the Chronosa differential-oracle guardrail (v0.3.1) requires every native backend to reproduce the portable QnIR reference receipt bit-for-bit: `H_pub(E_native) == H_pub(E_ref)` over outcome, ledger, and trace root, checked at each phase gate, with a minimal-seed corollary so a mismatch localizes to an inspectable artefact.

**Missing.** Equivalence is established per fixed fixture, not as a replayable witness over **generated** candidates. A witness must bind the reference receipt root, the candidate receipt root, the declared dependency projection `Π_D`, the cost-model version, and the terminal status, so any peer can replay it. This pillar is the precondition for trusting any search result; without it, a faster candidate is only a faster unverified candidate. It depends on A4 QnIR TUPLE trace parity because T194 lowers variant constructors to `OP_TUPLE` (`k = 2`) and equivalence over `Q(match)` needs aligned trace rendering.

### 1.3 Pillar B — Free Generative Search behind the SIMEMP Gateway

**Current state.** The gateway accounting is specified: generation behind the stochastic boundary is free of governance metering, while every crossing into governed state is deterministic, metered, and receipted (SIMEMP §6). The outer charge `W_gate > 0` is debited from the invoking principal before any inspection and regardless of validation outcome; the inner ledger opens only against `W_budget = B_principal − W_gate`.

**Missing.** A **search controller** that actually runs the declared loop — context and DCC, probabilistic proposal, deterministic construction, metric evaluation, finite selection, verified receipt — with bounded termination. An unconstrained neural or reinforcement-learning proposer is admissible only as an *unverified candidate* source; it contributes no candidate until its output is formalized and crosses the gateway. No unanchored float weight tensor enters governed state (Chronosa §1.3), and no candidate is ranked before Tier-1 admission.

### 1.4 Pillar C — Qualified Hardware-Capability Projection

**Current state.** The Layer-0 hardware telemetry envelope declares `E_phys ≤ α_compute·U_op + β_bus·U_mem`, with two-axis per-tier lookup bounds `τ_U` (work) and `τ_t` (latency), all as declared worst-case values qualified at onboarding through Historical Calibration Benchmark receipts (SIMEMP §4.4). `Q(bypass)` is decoupled from calibration and governed solely by its `O(1)` algebraic identity preconditions (v1.4.4 amendment).

**Missing.** A per-target **projection catalog** that turns `(invariant, U, F_max, DCC)` into an admission envelope, a `ΔW_worst` bound, a `P_gap` support predicate, and a fork-join schedule for laptops, cloud nodes, SoCs, NICs, switches, routers, and SSDs. The projection must be a declared function of static, onboarding-qualified tables; runtime telemetry, profiler samples, cache residency, and thermal state never enter it, so `H(S_t | D(S_t)) = 0` is preserved by construction.

### 1.5 Pillar D — Formal Discovery and Lower-Bound Horizon

**Current state.** BOC selects among admissible candidates and reports `SELECTED`, `INCONCLUSIVE`, `NO_ADMISSIBLE_CANDIDATE`, or `BUDGET_EXHAUSTED`; bounded termination is explicit and silent tie-breaking is forbidden (BOC §3, §6).

**Missing.** A **discovery horizon record**. Absence after budget exhaustion is `BUDGET_EXHAUSTED` or `NO_ADMISSIBLE_CANDIDATE`, never a theorem of non-existence. For a problem class the record would declare a lower bound and the finite search envelope — candidate grammar, budget in U, trip ceilings, and required profile set `R`. A candidate found at the bound is an optimality witness; a run that exhausts the envelope is a bounded negative result that can be replayed and challenged.

### 1.6 The §4.4 latency asymmetry

SIMEMP §4.4 declares a two-axis envelope whose latency axis `τ_t` is defined **only for memory tiers** (`reg`, `L1`, `L2`, `L3`, `DRAM`, `storage`, `remote`). It has no compute-path latency term, no declared reference clock, and no platform-invariant reference duration. As written, a target can be qualified for memory lookup latency while the cost of the compute path itself remains unprojected. Three declarations are therefore missing from the current envelope:

- `τ_compute` — the declared worst-case compute cycles per U along the critical path, the compute-side twin of the per-tier `τ_t`;
- `f_clk_ref` — the node's declared reference clock in hertz, against which every declared cycle bound is expressed;
- a **universal logical reference duration** — a platform-invariant measure of the longest causal path, independent of any node's clock, so two nodes can compare duration without leaking wall-clock time.

The next section closes the gap as a **Two-Layer Duration Contract** and keeps it inside the same no-runtime-telemetry discipline.

## 2. Candidate Architecture: Tier-1 Admission and Tier-2 Rubric Selection

All candidate classes cross the same gateway and are judged by the same two-stage policy. Tier 1 is a hard boolean filter, `C_valid = { c ∈ C | I_Id(c) ∧ I_Met(c) ∧ I_Sec(c) = 1 }`, with each predicate recorded `PASS`, `FAIL`, or `UNRESOLVED` (BOC §7). At a sealed gateway, `ImplicitDeps(c) = 0` is enforced as a Stage-1 requirement under `I_Id` and `I_Sec`: any discoverable undeclared dependency makes a candidate inadmissible, and inadmissible candidates are never ranked (BOC §7, SIMEMP §7).

| Candidate class | Generation posture | Tier-1 admission | Tier-2 LexKey evidence | Ledger and cost | Selector role |
|---|---|---|---|---|---|
| **C1 — static heuristics** | Deterministic, enumerable rewrite and pattern catalog over the CAE-DAG. | Must pass `I_Id`, `I_Met`, `I_Sec`; `ImplicitDeps = 0` at the sealed gateway. | `ΔW_worst` `FORMALLY_DERIVED` from U and `F_max`; `M_coupling` counted from declared edges; `P_gap` from required set `R`; `QUALITATIVE` only under a versioned rubric. | Direct compute; `Q(bypass)` identity hits charge 0 U; no lookup unless `Q(reuse)` clears both margins. | Establishes the admissible baseline set. |
| **C2 — unconstrained neural / RL search** | Proposer outside governed state; emits unverified candidates that must be formalized. | Admitted only after formalization and gateway crossing; `ImplicitDeps = 0` enforced; missing evidence is `UNKNOWN`, never zero. | Mostly `QUALITATIVE` or `UNKNOWN`; comparable only under the same versioned rubric or a validated mapping; no weighted score. | Generation unmetered; every crossing debits `W_gate > 0` from the invoking principal before inspection. | Proposal source only; never the selector. |
| **C3 — hybrid CAE-DAG saturation** | Hash-consing plus `Q(bypass)` `O(1)` identity contraction plus `Q(reuse)` two-axis lookup, driven by free generative search behind the gateway. | `ImplicitDeps = 0` enforced at the sealed gateway, not by construction (shared sub-DAG commitments must be declared and checked like any other dependency; undeclared sharing is inadmissible); `I_Met` from finite `F_max` bounds; `I_Sec` from capability contracts. | `ΔW_worst` `FORMALLY_DERIVED`; `M_coupling` counted from declared edges (hash-consed sharing is declared coupling, not eliminated coupling; any reduction is a measured outcome, `QUALITATIVE`/`UNKNOWN` until counted); `P_gap` per target; residual `QUALITATIVE` handled by rubric mode. | `Q(bypass)` charges 0 U; `Q(reuse)` charges `W_net = τ_U[tier(h)] + ε_U` only when both margins clear, otherwise direct compute. | Governed search surface plus deterministic BOC selector. |

**Tier-2 rubric discipline.** Every Tier-2 value carries one evidence modality: `MEASURED`, `FORMALLY_DERIVED`, `QUALITATIVE`, or `UNKNOWN` (BOC §5.1, §8). `UNKNOWN` is never zero, optimal, or harmless; no weighted average, hidden normalization, or implicit tie-break is permitted; quantitative values are comparable only under compatible definitions, units, workload and profile context, and evaluation semantics; qualitative values require the same versioned rubric or a declared, validated mapping (BOC §8.1–§8.2). Frontier-reduction pruning applies only to candidates already dominated at an earlier component, and a decision-affecting unresolved comparison yields `INCONCLUSIVE` (BOC §8.3). A full-key tie is resolved only by recorded principal adjudication (BOC §6).

**Deterministic selector.** The selector consumes admissible C1 and C3 candidates plus formalized C2 candidates and emits exactly one BOC result. Its receipt tabulates each finalist's Tier-1 evidence state, Tier-2 trade-off vector, evidence modality, rubric version where applicable, declared priority permutation `π`, and any adjudication. C2 cannot be ranked on reputation or raw scores: an unformalized proposal contributes no candidate at all.

## 3. Deterministic Projection onto Qualified Hardware

The projection is a declared function, not a measurement:

`Project(target) : (invariant, U, F_max, DCC) → (admission envelope, ΔW_worst bound, P_gap predicate, fork-join schedule)`

For each target class an onboarding-qualified DCC table supplies `α_compute`, `β_bus`, `τ_U`, and `τ_t`; the duration contract of §3.1 adds the compute-side parameter `τ_compute`, the reference clock `f_clk_ref`, and the execution-lane factor `L_exec`. The energy axis is `E_phys ≤ α_compute·U_op + β_bus·U_mem`; the work and latency axes are the per-tier `τ_U` and `τ_t` tables (SIMEMP §4.4). All four are declared worst-case bounds qualified at Layer-0 onboarding through Historical Calibration Benchmark receipts. Runtime samples and node-local calibration measurements never feed back into logical budgets or admission predicates, so `H(S_t | D(S_t)) = 0` holds by construction.

| Target class | Declared compute and memory model | Projection of `(invariant, U, F_max)` | Onboarding tables | Fork-join posture (Step 6.4) | Evidence |
|---|---|---|---|---|---|
| **Laptop / workstation** | General CPU, DRAM plus storage, battery and thermal leash. | Envelope plus worst-case `ΔW_worst`; `F_max` must fit the declared frame budget. | `α_compute`, `β_bus`, `τ_U`, `τ_t` for reg/L1/L2/L3/DRAM/storage. | Sequential until Step 6.4; receipt order fixed. | `FORMALLY_DERIVED` from static tables. |
| **Cloud node** | General CPU, deep memory hierarchy, network tier. | Envelope plus `τ_U[remote]`/`τ_t[remote]`; horizontal fork-join candidate. | Same tables plus remote tier. | Deterministic parallel arms after Step 6.4. | `FORMALLY_DERIVED`. |
| **SoC / MCU** | Heterogeneous cores, on-chip SRAM, limited or no DRAM. | `F_max` must fit on-chip frame; tiered `τ_U` dominates. | On-chip tier tables. | Limited parallel arms; join width declared. | `FORMALLY_DERIVED`; `QUALITATIVE` for uncalibrated blocks. |
| **NIC** | Fixed-function pipeline, small SRAM, descriptor rings. | Identity-heavy; `Q(bypass)` dominant; small frame. | Pipeline and SRAM tiers. | Sequential pipeline; no general fork-join. | `QUALITATIVE` until an onboarding receipt exists. |
| **Switch** | Match-action pipeline, TCAM and SRAM. | Identity contraction and bounded table access; `Q(match)` remains source-level variant elimination, not hardware match-action. | TCAM/SRAM tier tables. | Sequential stage pipeline. | `QUALITATIVE` until qualified. |
| **Router** | Forwarding pipeline plus queues. | Envelope plus queue-depth bound; frame must fit fast memory. | Pipeline, queue, and memory tiers. | Sequential; queueing is not a logical fork. | `FORMALLY_DERIVED` or `QUALITATIVE` by block. |
| **SSD / storage** | Controller plus NAND; storage tier dominates. | `Q(reuse)` lookup economics over `τ_U[storage]`/`τ_t[storage]`; large `ΔW_compute` needed to justify a lookup. | Storage tier tables. | Sequential. | `FORMALLY_DERIVED` from onboarding receipt. |

### 3.1 The Two-Layer Duration Contract

The §4.4 asymmetry is closed by splitting duration into a universal logical layer and a node-projected physical layer. Both layers are declared, static, and replayable; neither reads a wall clock or a runtime counter.

**Layer 1 — Universal Logical Reference Duration `U_crit` (in `U`).** For a governed transition or candidate, `U_crit` is the declared critical-path work bound `U_crit = U_op_crit + Σ_tier hits_tier · τ_U[tier]`, expressed in the existing Abstract Compute Unit `U` — there is no second work quantum and no `τ_ref` unit. It is paired with the Causal Arrow coordinates `(epoch, step_n, cum_U)` that locate the path in the declared history. It is platform-invariant and carries **zero wall-clock leak**: it is a function of the declared logical DAG and cost model alone, so two nodes that agree on `Π_D` compute the same `U_crit` without exchanging time. `U_crit` is the quantity BOC can compare across targets before any physical projection; it is **not** a `LexKey` component or a receipt field at Alpha, and `U_crit <= ΔW_worst(c)` under the same cost model and workload contract. In `qnlangc` the reported compute term is `U_op_crit = B_hat − 20` (gateway) from the flat per-op charge model, so `hits_tier = 0` there until a tier table is declared in the DCC profile (T210 verbose telemetry; observation only).

**Layer 2 — Node-Projected Physical Duration `T_phys`.** A node turns `U_crit` into a declared physical upper bound through onboarding-qualified static DCC parameters:

`T_phys ≤ ( τ_compute · U_op_crit + Σ_tier hits_tier · τ_t[tier] ) / ( f_clk_ref · L_exec )`

where `τ_compute` is the declared worst-case compute cycles per U on the critical path, `τ_t[tier]` is the per-tier lookup latency in cycles, `hits_tier` is the declared worst-case number of accesses to that tier, `f_clk_ref` is the declared **minimum sustained** reference clock in hertz, and `L_exec` is the declared execution-lane **floor** (dimensionless). The numerator is a cycle bound; dividing by `f_clk_ref` yields seconds. `L_exec` is constrained to exactly `1` at Alpha: `L_exec > 1` applies only across independent fork arms at Step 6.4, never along one causal path, because dividing a critical-path bound by lanes within the path is unsound. `T_phys` is an exact rational upper bound (`num`/`den`, never a float `1 / f_clk_ref`); every term is an onboarding-qualified static bound from the Historical Calibration Benchmark receipt class, and `T_phys` is an upper bound, never a measurement.

**Why two layers.** `U_crit` is the universal invariant that survives device replacement; `T_phys` is the node-local projection that a battery or thermal leash can use. Keeping them separate preserves `H(S_t | D(S_t)) = 0`: changing `f_clk_ref` or `L_exec` changes the projection, not the logical duration, and no runtime sample can be promoted into either layer. The §4.4 envelope was therefore amended at SIMEMP v1.5.0 to declare `U_crit`, `τ_compute`, `f_clk_ref`, and `L_exec` alongside `α_compute`, `β_bus`, and `τ_t`, with `dcc_profile.md` v0.1.0-draft.8, `qphy.md` v1.1.4, and the `boc.md` v0.4.6 version sync landing as the T196 docs-only package.

**Rung-0 control versus Layer-0 HAL blankets.** `Q(2:if)`, `Q(match)`, and `Q(break)` are Rung-0 **source** constructs that lower to explicit QnIR control flow; T194 already scopes match arms per variant and T195 is the planned completion of the structured-control surface. MMIO and DMA HAL blankets are Layer-0 register and descriptor maps, declared as profile metadata: they describe **how a target executes**, not **what the source means**. A NIC, switch, or router projection may rely on a HAL blanket to reach hardware, but the blanket is a declared dependency, never an implicit one, and it does not turn a source construct into a hardware shortcut. This distinction blocks two category errors: treating a match-action table as `Q(match)` variant elimination, and treating a DMA descriptor as an affine container move.

**Optimization-morphism projection.** `Q(bypass)` is `O(1)`, register-time, and calibration-independent, so it projects onto every class. `Q(reuse)` projects only where the touched tier's static `τ_U` and `τ_t` let both declared margins clear; an uncalibrated target falls back to direct compute rather than guessing. Until Step 6.4 lands, fork-join is not assumed: receipt order stays sequential, and `F_max` is evaluated per arm plus join only once the schedule is declared.

## 4. Phased Delivery Matrix

Each gate below must be falsifiable: it names a test that can fail and a receipt that records the outcome. Promotion of QnIR, QnLang, or any schema is out of scope; QnLang remains `[PENDING]` throughout.

| Phase | Entry condition | Candidate deliverables | Exit falsifiability gate | Hard dependencies |
|---|---|---|---|---|
| **Pre-Alpha → Alpha** | T194 sealed at `62180d5`; this docs-only skeleton reviewed. | C1 catalog; equivalence-witness harness on minimal seeds; hardware projection skeleton; **immediate candidate spec-promotion package** amending SIMEMP §4.3/§4.4, `dcc_profile.md`, and `qphy.md` (plus the `boc.md` version sync) to declare `U_crit`, `τ_compute`, `f_clk_ref`, and `L_exec` alongside `α_compute`, `β_bus`, and `τ_t` (**T196**, stopped uncommitted for review). | Rust and Python receipts bit-identical over the named seed set (no third native artifact exists to receipt against); any mismatch localizes to a seed-sized artefact; the duration-contract amendment is reviewed and `T_phys` recomputes exactly from the declared onboarding-qualified static tables of a named profile — with no named profile/vector there is no replay claim, only `UNRESOLVED`, never PASS. Strict/verbose telemetry (deterministic utilization ratios plus observation-only phase walls) is persisted in task receipts under `docs/logs/` only — explicitly not a governed receipt field, CBOR field, or LexKey component. | A4 QnIR TUPLE trace parity; T195 `Q(2:if)`/`Q(match)`/`Q(break)`; B1 `key_bnd`; SIMEMP §4.4; `dcc_profile.md`; `qphy.md`. |
| **Step 6.3 (Post-Alpha)** | Alpha exit passes; Step-6.3a evidence recorded; onboarding-qualified `τ_U`/`τ_t` tables declared for every tier `Q(reuse)` economics touches (calibration precedes economics; an unqualified tier keeps `Q(reuse)` at `QUALITATIVE`/`UNKNOWN` with direct-compute fallback). | SCC-additive `bhat`, fixed-width bitwise operations, governed `Q(hash)`; C3 saturation; `Q(bypass)`/`Q(reuse)` economics; free generative search behind the gateway with `W_gate` billing. | Deterministic BOC selection over C1 and C3 under modality discipline; no runtime sample in any admission predicate; budget exhaustion receipted. | Step 6.3a/6.3b; A4; T195; onboarding-qualified tier tables. |
| **Step 6.4 (Post-Alpha)** | Step 6.3 exit; sequential receipt parity; duration-contract promotion accepted and `U_crit`, `τ_compute`, `f_clk_ref`, and `L_exec` (constrained to `1` at Alpha) declared **ahead of fork-join** — these restate bounds already qualified at onboarding in Step 6.3, not a first calibration. | Fork-join schedule; projection catalog for laptop, cloud, and SoC. | Projection recomputes the onboarding bound exactly from the static tables (bound-to-bound equality); every projected quantity is a ceiling, so realization below the bound is slack, never error, and any realization above the bound fails — no symmetric error bar applies to an upper bound; fork-join receipt order deterministic and `F_max` per-arm plus join exact. | Step 6.3; onboarding-qualified tables. |
| **Step 6.5 (Post-Alpha)** | Step 6.4 exit. | Road proofs; lower-bound horizon records; discovery horizon. | A known-optimal seed is witnessed at the bound; a budget-exhausted run is reported as `BUDGET_EXHAUSTED`, not as non-existence. | Step 6.4; formal lower-bound statements. |
| **Beta** | Step 6.5 exit; Stage-2 self-hosting. | NIC, switch, router, and SSD projections; C2 integrated as an untrusted proposer; multi-host parity. | Self-hosted `qnlangc` reproduces Stage-0 bytes; multi-host receipts bit-identical; promotion review only at this point. | Stage-2 self-hosting; Steps 6.3–6.5; A4; T195; B1. |

## 5. Risks, Non-Goals, and Review Questions

**Risks.** A4 trace parity for `OP_TUPLE` could lag and block variant equivalence; T195 control completeness and B1 `key_bnd` are upstream of any credible discovery loop; Stage-2 self-hosting is the long pole for Beta; and a C2 proposer that never formalizes would add cost without adding admissible candidates.

**Non-goals.** This roadmap does not modify `src/*`, does not promote QnIR or QnLang, does not define new glossary terms, and does not claim any measured hardware capability. It does not replace BOC adjudication, and it does not license a weighted score to stand in for the lexicographic key.

**Review questions.**

1. Is the four-pillar cut the right decomposition, or should equivalence witnessing and the discovery horizon be merged into one "trust boundary" pillar?
2. Should C2 remain permanently outside governed state, or may a distilled, formalized model enter as C1 with declared weights and declared dependencies?
3. Which target class should own the first onboarding-qualified projection table — laptop, cloud, or SoC?
4. What is the first problem class with a defensible lower bound, so the discovery horizon has a real witness rather than a placeholder?
