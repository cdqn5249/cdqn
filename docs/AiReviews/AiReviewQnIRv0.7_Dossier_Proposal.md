# Loop-6 Technical Dossier & Adversarial Review Proposal (v0.7)

**Date:** 2026-12-07  
**Baseline:** `8517b8b3c26c41f77b96676691f0320e74be10b9` (`main == origin/main`, clean)  
**Status:** Review Proposal -- Not Promoted. QnIR and QnLang remain `[PENDING]`.

## Part I -- Executive Framing & Adversarial Review Requests

### I.1 System status at the review boundary

The committed baseline is `8517b8b`. `src/qnir` passes **48/48** tests; `src/qnir-py/qnir_ref.py` reproduces the frozen **84/84** golden corpus (with `E = 5a438424...15da`, trace root `369ada2b...5866`, fixture digests K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, F27 and F6 unchanged); `src/qnlangc` passes **107/107**. The documentation alignment wave T100-T103 has been sealed (`4531e6c`, `8517b8b`); no canon file was mutated by those waves. Neither QnIR nor QnLang is promoted, and the criterion of independent differential execution plus explicit proof or measurement for each retained extension remains unmet.

This dossier is a *standalone* record. Part II reproduces the governing texts verbatim after removing only Jekyll YAML front matter and duplicate trailing license boilerplate. Markdown pipe tables, ASCII diagrams, revision records, and all 105 lines of the QnLang section 4 EBNF are preserved; no table line or alternation line has been stripped. Term includes are rendered to their visible text and `relative_url` links to their path in this copy only. Part III records the T85-T103 delta, empirical summaries, and the T99 post-mortem. Part IV gives a one-row-per-spec traceability matrix and honest token measurement.

### I.2 Review request 1 -- DCC lattice, `Q(use)` asymmetry, and gateway failure closure

`docs/dcc_profile.md` v0.1.0-draft.2 and receipts T93-T98 declare a closed four-state profile lattice `{baseline, pure-1, strict-1, pure-strict-1}` under meet, with `may_emit`, `enc_max`, `s_max`, `c_max`, and `f_max` enforced by `profile_for_name` in both QnIR artifacts. T93 returns `REJECTION_BY_GATEWAY` for an unknown `V.prof`, an over-`enc_max` envelope, a forbidden `OP_EMIT`, or a call-limit violation. T96/T98 make the lattice fail closed: an unclosed meet such as `baseline ⊓ pure` yields Gate 10 `E_GROUNDING_VIOLATION`, never an escalation to `d`. The verified `Q(use)` mixed-meet asymmetry is deliberate: importing a pure library preserves the caller's `may_emit`, whereas a `dcc_pure_1` root attenuates a `dcc_strict_1` library to `dcc_pure_strict_1`. Reviewers are asked to test the composition law `P_eff = P_inner ⊓ P_ctx` against the implemented profile attenuation and to surface any case where a pure library silently widens the root's emission or encoding authority.

### I.3 Review request 2 -- Bootstrap floor, unresolved saturation, and frozen QnIR nuances

`docs/qnir_bootstrap.md` (v0.3.0-draft.37) declares `qir-enc-5`, the six closed opcodes `BAND`/`BOR`/`BXOR`/`BSHL`/`BSHR`/`Q_HASH` at tags 32-37, SCC-additive `B_hat`, and fixtures `B1`-`B6`. Step 6.3b (`OP_SATURATE`, fixed-width `SAT_*`) remains explicitly deferred with `P_gap = UNRESOLVED`: the trade study is single-host evidence only, and no required target-profile set was declared. Reviewers are asked whether the provisional bootstrap floor is sufficient, and to examine two frozen implementation nuances: Rust `Exec::Const` with an over-magnitude `i128::MIN` immediate remains an open (untested) corner, and `OP_CALL` frames bind integer values only, so container-valued calls are blocked. Both are documented, not repaired, in the current baseline.

### I.4 Review request 3 -- QnLang Rung-0, Stage 1, and the T99 revert

`docs/qnlang.md` v0.1.0-draft.7 specifies the Rung-0 grammar, 14 gates, `Q(3:cmp)`/`Q(4:zoom_cmp)` lowering, `Q(variant)` constructors, and `Q(match)` declaration-tag exhaustiveness. The Stage-1 seed in `src/qnlangc-stage1/` implements `lexer -> parser -> emit` for single-digit non-negative `Q(0)..Q(9)` envelopes under `qir-enc-5` with digest-pinned sources. Generalization (multi-digit, negation, arithmetic envelopes) and Stage 2 are open. The T99 post-mortem is central: a `-Q(k)` slice was attempted across `types -> lexer -> parser -> emit` (the lexer distinguishes a bare `-` from `->`, the parser latches a sign bit, `emit` masks it off the digit); the end-to-end negative driver failed **twice** in the unrolled fold with `ARR_LEN` (tag 18) container-liveness `EXPRESSION_TOO_COMPLEX` at `pc=(0,404)`, and all changes were reverted under the 2-try STOP gate. Reviewers are asked specifically for a cleaner Stage-1 container-liveness or IR design, or an explicit SIMEMP trade-off that would admit negation without breaking the frozen container contract.

### I.5 Review request 4 -- Constitutional and domain alignment

T100-T103 resolved the DeepReview v0.6 findings across `simemp.md`, `boc.md`, `qnPrimitive.md`, and the six domain specifications, and aligned the four QnIR companions with T85/T90/T91/T93/T95 artifact behavior (non-integer typed rejection, `i128` DIV/MOD parity, panics to typed fatal, the closed `V.prof` registry, and the pure-strict meet closure). Reviewers are asked to verify that the restored section 12 conformance table, section 5.9 circuit-breaker registry, section 2.2/2.3/2.5 QnIR tables, and the full EBNF are mutually consistent with the implemented artifacts, and that no alignment amendment changed a frozen byte.

---

## Part II -- Verbatim Core Specifications & Resumed Companions

All texts in this part are reproduced from `8517b8b`. Only YAML front matter and duplicate trailing SSL boilerplate were removed. Pipe tables, diagrams, revision records, and EBNF alternation lines are intact.

### II.1 Constitutional Constraints - SIMEMP v1.4.2

# SIMEMP: Thesis and Constraints for the Qn and cdqn Stack

| Field | Specification |
|---|---|
| **Document Title** | SIMEMP: Thesis and Constraints for the Qn and cdqn Stack |
| **Version** | 1.4.1 |
| **Last Updated** | 2026-11-18 |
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
| **Portability direction corrected**: replace minimization of supported-profile count `P_coverage` with minimization of unsupported required-profile count `P_gap = |R \ SupportedProfiles(c)|`; bind finite required profile set `R` and profile compatibility evidence to the invocation | §7 | A minimized coverage count rewards less portability; the gap metric restores the intended direction | CANDIDATE |
| **Tier-2 metric contract aligned**: define `ImplicitDeps` as discoverable undeclared dependency count, `ΔW_worst` as a declared worst-case logical-work bound in `U`, `M_coupling` as distinct external coupling-edge count, and `P_gap` as required-profile shortfall | §7 | Establish consistent metric domains and prevent undeclared interpretation | CANDIDATE |
| **Comparison and evidence discipline**: require compatible definitions and contexts, versioned ordinal rubrics for qualitative values, explicit `UNKNOWN` handling, and strict lexicographic comparison without weighted scoring or skipping incomparable earlier components | §7 | Prevent artificial scores and favorable treatment of missing evidence | CANDIDATE |
| **BOC operational specification linked**: `docs/boc.md` defines invocation, temporal evidence applicability, metric domains, and comparison semantics subordinate to this policy | §7; Normative References | Coordinate constitutional rule and operational specification | EDITORIAL |

## Alignment Record (v1.4.1)

This additive amendment aligns the constitutional text with the committed QnIR accounting and with the retired BOC portability metric. Under **Axiom 13** this is a new versioned artifact: the `Review Integration Record (v1.2.0)` and every earlier record and table are preserved verbatim, and every change is stated here. §1 states the Observational Determinism Invariant over origin-quotiented commitments `H_pub` (`docs/abstractionLayers.md` §4.4), binds the static bound tables `(τ_U, τ_t)` inside `Π_D(E)`, and confines node-local calibration receipts to Stage 1 qualification. §6 makes the Two-Tier Boundary explicit — the outer `W_gate > 0` deduction and the inner QnIR ledger with `ΔB_principal = W_gate + Work(E)` (`docs/qnir_accounting.md` §3.1/§3.4) — and §7 continues to use `P_gap`; the `P_coverage` occurrences inside the v1.2.0 record remain historical record only and are not a current minimization component. No new term includes are introduced.

## Alignment Record (v1.4.2)

This additive amendment resolves the verified open finding of `AiReviews/AiReviewQnIRv0.6_DeepReview.md` (Section II.2, item 4) at the constitutional layer. Under **Axiom 13** this is a new versioned artifact: the `Alignment Record (v1.4.1)` and every earlier record and table are preserved verbatim. §4.4 no longer claims that `docs/qnPrimitive.md` §1.15/§5.9 holds a single-axis predicate pending a future update: the two-axis `Admit(Q(reuse))` predicate, the gateway overhead slacks `(ε_U, ε_t)`, and the advantage margins `(κ_dcc, κ_t)` with their governance range and recommended preset are declared there. The `Q(bypass)` harvesting class remains included in the memory-tier lookup statement, governed by its `O(1)` algebraic identity preconditions. No new term includes are introduced.

## Normative References

The following documents establish the structural, mathematical, legal, and BOC operational constraints derived from this constitutional framework.

| Document | Role | Target |
|---|---|---|
| `docs/boc.md` | BOC invocation, evidence, Tier-2 metric, and comparison specification | [boc.html](/boc.html) |
| `docs/abstractionLayers.md` | Layer architecture and [SIMEMP Gateway](/glossary.html#simemp-gateway) validation | [abstractionLayers.html](/abstractionLayers.html) |
| `docs/qnPrimitive.md` | Universal Envelope, operational axioms, and optimization primitives | [qnPrimitive.html](/qnPrimitive.html) |
| `docs/q0_q1.md` | Primary genesis origin [Q(0)](/glossary.html#q0) and first unit [Q(1)](/glossary.html#q1) | [q0_q1.html](/q0_q1.html) |
| `docs/qm.md` | Constructive numeric leaf substrate and Diophantine division constraints | [qm.html](/qm.html) |
| `docs/qexpr.md` | Layer 3 Content-Addressed Expression DAG specification | [qexpr.html](/qexpr.html) |
| `docs/qm_calculus.md` | Discrete Exterior Calculus, continued fractions, and invariant dynamics | [qm_calculus.html](/qm_calculus.html) |
| `docs/qphy.md` | Physical-layer projections; Landauer floor enforcement and Layer-0 telemetry anchoring | [qphy.html](/qphy.html) |
| `docs/qs.md` | Constructive relational intent, epistemic spectrum, and human-agent alignment | [qs.html](/qs.html) |
| `LICENSE.md` | Scaling Source License 1.0 governing the [Licensed Work](/glossary.html#licensed-work) | [LICENSE.md](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |

---

## 1. The Foundational Conjecture and Dependencies Determinism

The foundational premise of this architecture addresses the formal capability of discrete number systems: *Can a discrete qn number system abstract any computable phenomenon?*

Classical mathematics admits non-constructive entities: actual infinities, unmetered memory access, and continuous spaces lacking thermodynamic boundaries. Conversely, physical computational engines are strictly finite, bounded by thermodynamics, discrete memory hierarchies, and finite signal transmission speeds.

We postulate the operational conjecture:

> A number system can abstract any computable phenomenon within a computational environment if, and only if, that abstraction is strictly governed by finite physical realities and constrained by the simemp framework.

This conjecture is formally rooted in dependencies-determinism. In an information-theoretic sense, the state transition of any computational entity `S_t` is fully determined if, and only if, its conditional entropy given its complete set of declared causal dependencies `D(S_t)` vanishes:

`H(S_t | D(S_t)) = 0`

If any dependency is implicit, hidden, or unmeasured (violating the no-implicit-rule), or attempts to cross an unverified abstraction boundary or simemp-gateway, the available dependency set is incomplete (`D' ⊂ D`), yielding non-zero conditional entropy:

`H(S_t | D') > 0`

This residual entropy manifests operationally as non-deterministic state drift, runtime instability, or unmodeled attack surfaces. The SIMEMP framework ensures that every state transition's causal entropy is fully accounted for by explicit, verifiable dependencies across the cdqn stack.

Within the constructive model, `H(S_t | D(S_t)) = 0` is a statement of functional purity — referential transparency over the declared dependency set — rather than a statistical measurement over an unmodeled probability distribution. Its operational content is made empirically falsifiable by the **Observational Determinism Invariant** [v1.2.0 — CANDIDATE]: for any two Layer-0 host execution environments `E_1`, `E_2` that agree on the declared dependency projections (`Π_D(E_1) = Π_D(E_2)`) and satisfy the active dcc-profile hardware profile, evaluating the same governed transition must produce bit-identical **origin-quotiented** output commitments (`H_pub(S_t(E_1)) = H_pub(S_t(E_2))`, where `H_pub` is the public commitment view of `docs/abstractionLayers.md` §4.4, computed after quotienting the node-local root `Q(0)_N ↦ Q̂(0)`) and identical terminal receipt statuses. The invariant is deliberately stated over output commitments rather than raw values: commitments are what cross boundaries, so the comparison itself is verifiable at any receiving node without exposing payload content. The shared DCC profile's static bound tables `(τ_U, τ_t)` are fixed inside the declared dependency projection `Π_D(E)` and are therefore common to both environments; node-local calibration receipts qualify each node at Stage 1 and remain in that node's outer Lineage/Security blocks, so calibration differences never enter the cross-node equality.

Under this invariant, an incomplete dependency set `D' ⊂ D` is no longer merely a hidden-model assumption: it is an empirically detectable defect, exposed by differential execution testing of the same governed transition across heterogeneous environments. An implementation that silently depends on unmodeled Layer-0 physical state — microarchitectural timing, cache residency, runtime assumptions — diverges under differential testing at exactly the boundary where its declared projections fail to capture the executed environment, and is thereby discarded under the same discipline as any other Tier-1 violation.

---

## 2. Method of Verification: The Recursive Search Loop

The Qn architecture does not claim closed empirical finality. The system operates as an active, recursive research framework grounded in operational falsifiability and multi-tier constraint auditing.

### 2.1. Operational Verification and Computational Consistency

Because the system explores finite computational bounds ahead of physical hardware realization, all models are working hypotheses structured to prevent premature calcification. The development trajectory is governed by a cyclic search loop:

Proposal → Construction → Evaluation → Selection

Abstractions are verified empirically through computational-consistency:

> If a proposed abstraction is internally consistent, and if computations authored in qnlang and compiled to qnir execute deterministically and terminate within declared finite resource envelopes, the abstraction is deemed provisionally valid within the Qn universe:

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

Tier 1 Existential Invariants represent non-negotiable requirements for any governed artifact to exist. If an abstraction violates any invariant, it is discarded:

1. **Identity:** The abstraction must be distinctly known, collision-resistant, versionable, and causally rooted.
2. **Metric:** The abstraction must carry an explicit, finite measurement envelope declaring memory, compute, precision, and uncertainty boundaries.
3. **Security:** The abstraction's state transitions, causal integrity, and execution limits must be verifiable against finite adversarial models.

### 3.2. Tier 2: Operational Agilities

Tier 2 Operational Agilities represent optimization parameters. They naturally conflict with one another:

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
- **The Semantic Gap:** Translation between high-level intent (qnlang) and physical execution (qnir) represents a primary vulnerability. The system mandates bounded, verifiable intermediate representations.

### 4.2. Open Systems, Entropy Export, and Dissipative Error Correction

A computational system is an **open thermodynamic system**. Left unconstrained, thermal noise, transmission faults, and physical substrate errors maximize internal entropy (`dS_internal > 0`).

To maintain internal structural order and deterministic reproducibility, the system operates as a **dissipative structure** (Prigogine formulation):

`dS = dS_internal + dS_exchange, where dS_exchange < 0`

Maintaining computational stability requires expending work—formally recognized as metric-exhaustion—to verify state transitions and export entropy via bounded receipts. Without reproducible, receipt-generating validation steps, a system cannot self-repair against entropy accumulation.

The entropy exported by a bounded receipt is **epistemic, not thermal** [v1.2.0 — CANDIDATE]: a receipt compresses audit state for an external verifier, reducing the verifier's information uncertainty about the transition it attests. The physical act of allocating, hashing, signing, and transmitting that receipt is itself irreversible Layer-0 work and increases internal dissipation (`dS_internal > 0`) on the emitting node. The Prigogine balance above is therefore an analogy of accounting structure — internal disorder must be compensated by bounded, verifiable export — not an identity of thermodynamic quantities; the physical energy ledger is carried separately by the Layer-0 Hardware Telemetry Envelope of §4.4.

### 4.3. The DCC Profile and Structural Indirection

To prevent rigid calcification and ensure defense against zero-day vulnerabilities, the system implements structural-indirection:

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

Every abstraction layer, morphism, and gateway exposes an explicit dcc-profile (**Dependencies, Constraints, Capabilities**):

- **Dependencies:** Abstract capability contracts, cryptographic commitments, and environmental prerequisites. Root dependencies must be parameterized interfaces rather than hardcoded low-level implementations.
- **Constraints:** Hard ceilings on memory allocation, execution steps, recursion depth, and precision budgets.
- **Capabilities:** Permitted operations, transformation rights, and network export authorizations.

**Telemetry Schema [v1.3.0 — CANDIDATE].** Every DCC profile additionally declares a **telemetry schema** binding the node-local Layer-0 telemetry of §4.4: the per-unit energy coefficients (`α_compute`, `β_bus`) and the per-tier worst-case lookup bound table (`τ_t`), each anchored to a **Historical Calibration Benchmark receipt**. Until calibration receipts are physically realized on Layer 0 (§2.2), profiles declare statically chosen conservative bounds flagged **uncalibrated** under **Axiom 14**; an uncalibrated profile may not claim lookup-advantage admission under §4.4's consequentiality constraint, because a fabricated tier bound would manufacture the very advantage it claims to measure.

If a concrete cryptographic primitive or implementation module suffers a zero-day vulnerability, structural indirection allows the system to swap the implementation module and emit an explicit migration receipt without fracturing the abstract DCC contract or breaking causal lineage.

**Migration Witnessing [v1.2.0 — CANDIDATE].** Because node identity and causal lineage are content-addressed by cryptographic digests, swapping a compromised primitive invalidates historical hash bindings unless digests are self-describing. Every content-addressed digest therefore carries an explicit **algorithm tag** (a multihash-style prefix identifying its hash function), and every migration receipt records both the superseded and the successor algorithm identifiers. Historical commitments are preserved by **re-witnessing**: previously sealed artifacts are re-digested under the successor primitive and re-sealed with fresh signatures, each re-witness record anchoring back to the original commitment so that lineage verification remains possible across the full algorithm history. Bare un-tagged digests are not admissible across a simemp-gateway.

### 4.4. The Abstract Compute Unit U and the Layer-0 Hardware Telemetry Envelope [v1.2.0 — CANDIDATE]

The Abstract Compute Unit U is defined strictly as a **platform-invariant logical work quantum** at Layers 1–3 and in QnIR: the unique unit in which totality guarantees, static instruction costs, and cross-node receipt verification are expressed, normalized by definition so that the minimal governed state transition Q(0) → Q(1) costs exactly 1 U. U is deliberately not a physical measurement. Joule costs vary continuously with silicon process node, voltage–frequency scaling, ambient temperature, and cache residency — quantities unknowable statically at the IR level — and folding them into U would break deterministic cross-node receipt verification, violating the substrate/invariant (car-vs-road) separation. One bit of logical erasure corresponds to the theoretical Landauer floor `W ≥ k_B T ln 2` (§4.1); that floor is a scale relation anchored in Qphy, not a per-node meter reading.

Physical energy and thermal budgets (`E_battery`, `P_thermal`, in Joules and Watts) constitute a separate **Layer-0 Hardware Telemetry Envelope**, bound to U exclusively through the node's local **Historical Calibration Benchmark receipt** — a DCC-declared mapping from logical work to a hardware-specific worst-case energy envelope with stated error bars:

`E_phys ≤ α_compute · U_op + β_bus · U_mem`

where `α_compute` and `β_bus` are the node's declared worst-case per-unit energy coefficients for the compute and memory-traffic work classes, and `U_op`, `U_mem` are the logical work executed in those classes. The coefficients are Layer-0 telemetry metadata: they gate battery and thermal leash enforcement at the node boundary and never feed back into logical budgets, so no implicit physical channel can perturb deterministic state transitions and `H(S_t | D(S_t)) = 0` is preserved by construction. Until calibration receipts are physically realized on Layer 0 (§2.2), the envelope remains a CANDIDATE metadata contract under **Axiom 14**.

The Layer-0 Hardware Telemetry Envelope is a **two-axis** contract [v1.3.0 — CANDIDATE]. Its energy axis is the `α_compute`/`β_bus` envelope above. Its **latency axis** declares, per memory tier, a DCC-declared worst-case lookup bound: `τ_t = { τ_reg, τ_L1, τ_L2, τ_L3, τ_DRAM, τ_storage, τ_remote }`, expressed in cycles against the node's declared reference clock and calibrated at Layer-0 onboarding through the same **Historical Calibration Benchmark receipt** class as the energy coefficients. A worst-case declared bound — not a runtime sample — is the only admissible form: a runtime-measured lookup latency is a function of cache residency, bus contention, thermal and power state, and co-running workloads, quantities unknowable statically at the IR level and invisible to the declared dependency set; folding any of them into an admission predicate would make admission depend on unmodeled Layer-0 state, breaking the Observational Determinism Invariant (§1) and receipt replay. The never-feeds-back rule of the energy axis extends unchanged to the latency axis: the `τ_t` bounds gate resource admission and receipt auditing at the node boundary and never feed back into logical budgets, so `H(S_t | D(S_t)) = 0` is preserved by construction.

**Consequentiality constraint [v1.3.0 — CANDIDATE].** A Tier-2 optimization morphism whose declared benefit rests on memory reuse or locality — the `Q(reuse)` and `Q(bypass)` harvesting classes — is admissible only when its advantage is declared **on both axes**: the recorded compute-work cost of the direct path must exceed the lookup bound of the touched tier by a declared advantage margin (`κ_dcc ≥ 1`, U axis), and the declared compute latency bound of the direct path must exceed that tier's `τ_t` bound by a declared advantage margin (`κ_t ≥ 1`, cycles axis). The rationale is the memory wall itself (§4.1): a lookup that is energetically cheaper but latency-slower than direct compute converts the wall from a harvestable resource into a pure stall, so admission on the work axis alone is unsound. The margin ranges, their governance bounds, and the recommended preset are adjudicated at the primitive definition (`docs/qnPrimitive.md`) under the BOC policy (§7), and are **discharged** there: `docs/qnPrimitive.md` §1.15/§5.9 declares `Admit(Q(reuse)) ⟺ (ΔW_compute > κ_dcc·(τ_U[tier(h)] + ε_U)) ∧ (Δt_compute_bound > κ_t·(τ_t[tier(h)] + ε_t))`, with the gateway overhead slacks `(ε_U, ε_t)`, `κ_dcc, κ_t ∈ [1, 64]`, and recommended preset `κ_dcc = 2`, `κ_t = 4`. This constitutional constraint is the parent statement of that primitive predicate; no forward obligation remains.

---

## 5. Existential Invariants Deep Dive

### 5.1. Identity Constraints

- **Layered Verification:** Abstractions must generate verifiable witnesses at each layer they traverse.
- **Provenance and Lineage:** Artifacts maintain a traceable derivation history. Pursuant to the ssl, all runtime specifications and derivative works must embed the required paternity-reference.

### 5.2. Metric Constraints

- **Finite Resource Envelopes:** Unmeasurable abstractions are physically unrealizable. Every operation must declare an explicit budget for execution, storage, and communication.
- **Totality by Budget:** Every computational transition must be total by budget, resolving to an explicit receipt containing a discrete terminal state (`SUCCESS`, `FAILURE`, `TIMEOUT`, `BUDGET_EXHAUSTED`, `INCONCLUSIVE`).
- **Terminal-Status Registry [v1.2.0 — CANDIDATE]:** The five statuses above are the constitutional core lifecycle terminals. The complete closed terminal-status registry of the Qn universe — adding `NO_SOLUTION`, `QUARANTINED`, `PRECISION_INSUFFICIENT`, `EXPRESSION_TOO_COMPLEX`, `REJECTION_BY_GATEWAY`, `DIVISION_BY_ZERO_REJECTED`, and `ORDERING_INDETERMINATE_AT_ZOOM` — is canonically sealed in [`docs/abstractionLayers.md`](/abstractionLayers.html) §3.6, which remains the single source of truth for terminal-status vocabulary; this constitution references it without duplicating or amending it.

### 5.3. Security Constraints

- **Bounded Adversaries and PQC Agility:** Security models assume computationally bounded adversaries. The cryptographic substrate must maintain agility, remaining Post-Quantum Cryptography (PQC) capable without mutating underlying identity semantics.
- **Halt-by-Construction:** Computational subsystems must retain deterministic halt authority upon constraint exhaustion. Turing-unbounded execution is rejected within the governed core.
- **The Causal Arrow:** Distributed state ordering relies strictly on a persistent causal-arrow (monotonic sequences and cryptographic hash chains) rather than external wall-clock synchronization.

---

## 6. Constraint on Generative and Probabilistic Workflows

Stochastic and generative artificial intelligence processes are integrated via an explicit epistemic boundary:

```
[ Context & DCC ] ──► [ Probabilistic Proposal ] ──► [ Deterministic Construction ]
                                                              │
[ Verified Receipt ] ◄── [ Finite Selection ] ◄── [ Metric Evaluation ]
```

**Boundary Billing and Soundness Scope [v1.2.0 — CANDIDATE].** Generation behind the stochastic boundary is free of governance metering; every crossing of a simemp-gateway into governed state is deterministic, metered, and receipted. Parsing, measuring, and validating an unverified candidate — PQC signature checks, DCC contract checks, metric-envelope evaluation — themselves consume finite compute and memory work. Every gateway invocation therefore deducts a static, DCC-declared verification fee `W_gate > 0` from the **invoking principal's** remaining work budget **before** any candidate is inspected, charged regardless of validation outcome, so failed and adversarial candidate floods are billed to their invoker and cannot induce free-riding metric exhaustion at the boundary. Gateway checks enforce **structural and resource compliance** — formal contract soundness, resource bounds, and representation constraints (the float prohibition) — and not informal-to-formal **semantic intent alignment**: whether a formalized candidate matches the human principal's actual intent is governed exclusively by the Deterministic Canonical Round-Trip Paraphrase & Co-Signing Handshake ([`docs/qs.md`](/qs.html) §6.1), which gates the transition to `SEALED`.

**Boundary Ledger Split [v1.4.1].** The `W_gate > 0` deduction is the **outer** charge, levied on the invoking principal before any inspection and charged regardless of the validation outcome. It is not a QnIR work posting: the inner QnIR ledger opens only against the forwarded budget `W_budget = B_principal − W_gate` and posts work `Work(E)` there, so the principal's total change is `ΔB_principal = W_gate + Work(E) ≥ W_gate > 0`. This is the Two-Tier Boundary / Kernel Accounting Split fixed in `docs/qnir_accounting.md` §3.1 and §3.4: the inner escrow-opening surcharge `g(Intent)`, the reserve/charge/refund identities, and the admission bound `B(P)` belong to the inner ledger and are never a second fee at this gateway. A failed or adversarial crossing is therefore billed at least `W_gate`, closing the free-crossing vector without double metering.

1. **Context Declaration:** Establish explicit DCC profiles, objective functions, and finite budgets.
2. **Generation:** Stochastic engines propose candidate structures (classified strictly as *unverified candidates*).
3. **Construction:** Candidates are formalized into canonical representations.
4. **Evaluation:** Candidates are measured against constraints, error tolerances, and resource consumption.
5. **Selection & Sealing:** A deterministic policy validates and seals acceptable candidates, emitting a signed receipt.
6. **Bounded Termination:** If no candidate meets the threshold within the declared budget, execution halts with a defined status (`NO_SOLUTION` or `BUDGET_EXHAUSTED`).

---

## 7. The BOC Policy

The Best of Choices (BOC) Policy is the formal decision framework used to resolve architectural and design conflicts. Version 1.1.1 expressed it as the scalar maximization `Selection = argmax(SIMEMP Compliance(c))` over a quantity with no declared codomain, metric space, or partial order. That scalar formulation is retired. BOC is a **two-stage constrained lexicographic decision model** over declared DCC metadata, mechanically decidable wherever its inputs and evidence contracts are defined.

**Stage 1 — Tier 1 hard admission filter.** A candidate is admissible only if all three Existential Invariants hold as boolean predicates:

`C_valid = { c ∈ C | I_Id(c) ∧ I_Met(c) ∧ I_Sec(c) = 1 }`

`I_Id(c)` verifies a collision-resistant identity envelope with intact causal lineage; `I_Met(c)` verifies that every resource ceiling in the Metric envelope is finite and declared; and `I_Sec(c)` verifies that capability and PQC signature contracts validate. A candidate failing any predicate is discarded outright (terminal status `REJECTION_BY_GATEWAY`); inadmissible candidates are never ranked. Each predicate is recorded as `PASS`, `FAIL`, or `UNRESOLVED`. An unresolved predicate that could change admission prevents a definitive `NO_ADMISSIBLE_CANDIDATE` result.

**Stage 2 — Tier 2 lexicographic ordering.** Among admissible candidates, BOC minimizes:

`LexKey(c) = ( ImplicitDeps(c), perm_π(ΔW_worst(c), M_coupling(c), P_gap(c)) )`

`ImplicitDeps(c)` is the count of distinct discoverable dependencies used by the candidate but absent from its declared dependency commitment. An untraceable or unverifiable dependency is handled by the applicable Tier-1 identity/lineage predicate, not silently converted into a Tier-2 count. `ΔW_worst(c)` is the candidate's declared worst-case logical-work bound for the common workload contract, expressed in Abstract Compute Units (`U`); it is not a runtime sample or physical-energy value. `M_coupling(c)` is the count of distinct external coupling edges, comprising external dependency contracts and externally visible interface-boundary crossings under the DCC-declared graph boundary.

`P_gap(c)` is the number of required target hardware profiles not supported by the candidate. For the finite required profile set `R` bound before evaluation:

`P_gap(c) = | R \ SupportedProfiles(c) |`

A profile is supported only when it satisfies the DCC-declared compatibility predicate and has admissible evidence. BOC minimizes `P_gap`; zero means all required profiles are supported. The former `P_coverage(c)` (supported-profile count) is retired as a minimization component because minimizing it rewards reduced coverage and contradicts portability. Historical `P_coverage` values remain historical and cannot be converted to `P_gap` without the required profile identities and support evidence.

The leading component `ImplicitDeps` is the constitutional mandate to minimize implicit state and is fixed in first position. The trailing triple carries the Operational Agilities, ordered by an explicit priority permutation `π ∈ S_3` declared in the calling dcc-profile. The priority permutation MUST NOT move `ImplicitDeps` from first position.

**Evidence and comparison.** Every Tier-2 value carries one evidence modality: `MEASURED`, `FORMALLY_DERIVED`, `QUALITATIVE`, or `UNKNOWN`. Quantitative values are comparable only under compatible metric definitions, units, workload/profile contexts, and evaluation semantics. Qualitative values require the same versioned ordinal rubric, or an explicit validated mapping. Qualitative and quantitative values MUST NOT be compared by assigning an arbitrary numeric score. `UNKNOWN` is never zero, optimal, or harmless. In lexicographic comparison, the next component is examined only when the preceding component is established equal; an unknown or incomparable decision-relevant component cannot be skipped. No weighted average or implicit normalization is permitted.

**Rubric mode.** Where Tier-2 quantities remain qualitative architectural judgments, BOC operates as a structured rationale rubric. Every verdict MUST tabulate each finalist's Tier-1 evidence state, Tier-2 trade-off vector, evidence modality, rubric version where applicable, and declared priority ordering. A verdict that cannot produce this tabulation is not BOC-compliant. Residual full-key ties require refinement of DCC metadata or explicit principal adjudication recorded in the decision receipt; no silent tie-breaking is permitted.

**Conditional validity and failure history.** A BOC result is a decision under a specific candidate identity, dependency lineage, DCC profile, workload, target-profile set, evidence context, and observation point. It is not an eternal property of a candidate. Historical receipts remain immutable. Evidence may be reused in a later invocation only after its applicability to the new context is checked; reuse of evidence does not reuse the previous decision. Failures require traceable justification and, where feasible, reproduction or post-mortem analysis. A non-reproducible failure is not automatically a pass. A changed dependency lineage or evaluation context triggers reassessment, not automatic exoneration or automatic rejection.

The operational requirements, result states, evidence records, metric domains, and conformance tests are specified in [BOC specification](/boc.html). When implementation paths conflict, BOC selects the option that minimizes implicit state and preserves Tier-1 invariants, even if it requires higher operational overhead.

---

## 8. Alignment with the Scaling Source License

The architectural constraints directly enforce the legal mechanics of the ssl:

- **Open Core Invariants:** Identity and security layers cryptographically preserve the Open Core Invariants (anti-patent retaliation and non-scaling open-access clauses) across derivative lineage trees.
- **Scale Auditing:** The Metric invariant provides native, verifiable telemetry (active instances, container count, agent instances, and monthly transaction volumes) to verify whether deployment scale crosses the scaling-threshold.
- **Safe Harbor Neutrality:** The technical substrate operates as a neutral conduit, preserving sovereign user content and applications as uninspected Payloads.

---

## 9. Conclusion

The SIMEMP framework is a provisional, evolutionary thesis designed to formalize physical computing limits into explicit architectural constraints. By grounding computational abstractions in non-equilibrium thermodynamics, dependencies determinism, and structural indirection, SIMEMP establishes an adaptable foundation for exploring finite, accountable, and generative computational systems across the cdqn network. All subsequent primitive derivations and operational specifications remain subject to verification and revision under this framework.

### II.2 Best of Choices - BOC v0.4.3 (including sections 12 and 13)

# BOC: Decision, Comparison, and Receipt Specification

| Field | Specification |
|---|---|
| **Document Title** | BOC: Decision, Comparison, and Receipt Specification |
| **Version** | 0.4.2 |
| **Last Updated** | 2026-11-18 |
| **Author** | Christophe Duy Quang Nguyen via GPT-6 (OpenAI) and Claude Sonnet 5.5 (Anthropic) |
| **Status** | Provisional implementation specification for the Qn-universe implementation; subject to replacement or binding by equivalent Qn artefacts |
| **Parent Policy** | `docs/simemp.md` §7 |
| **License** | [Scaling Source License (SSL) 1.0](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |

---

## Revision Record (v0.4.2)

Under **Axiom 13** this is a new versioned artifact; no earlier table row, the §9 canonical RFC 8785 string rule, or the Stage-1 three-valued logic is mutated. This amendment places `ImplicitDeps(c) = 0` as a Stage-1 (`I_Id`/`I_Sec`) requirement at sealed SIMEMP Gateways and confines `ImplicitDeps(c) > 0` to pre-gateway synthesis/repair profiles (§7); bounds `MEASURED` `ΔW_worst(c)` to exhaustive deterministic evaluation over a finite/singleton workload domain and fixes `MEASURED`/`FORMALLY_DERIVED` comparability (§8.1–§8.2); adds deterministic frontier-reduction pruning so `UNKNOWN` on a dominated candidate is non-decision-affecting (§8.3); and keys atomic pre-operation reservation checkpoints by `op_id = H(invocation_id || candidate_id || stage_step)` so recovery never re-debits `B` or `W_gate` (§10.8). No new term includes are introduced.

## Revision Record (v0.4.3)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v0.4.2)` and every earlier record, table, and receipt shape are preserved verbatim except the synchronized specification-version fields it explicitly owns. This amendment resolves the verified open findings of `AiReviews/AiReviewQnIRv0.6_DeepReview.md` (Section II.2, item 5, and item 2): §7 now states explicitly that at a sealed SIMEMP Gateway `LexKey(c)` retains its four-component schema with `ImplicitDeps(c) = 0` fixed in first position for every Tier-1-admitted candidate, while any candidate with `ImplicitDeps(c) > 0` is rejected at Stage 1 and never enters Tier-2 ranking (the ambiguous pronoun is removed); §10.8 now frames `op_id` with an explicit ASCII domain separator and length-prefixed components, and declares the canonical `candidate_id` sentinel `__INVOCATION__` for invocation-wide operations lacking an individual candidate (`W_gate` pre-inspection debit and final receipt sealing). The illustrative receipt and §14 are synchronized to `boc 0.4.3` / `simemp 1.4.2`. No result state, metric, receipt field other than the specification versions, conformance test, or test outcome changes. No new term includes are introduced.

## 1. Purpose and scope

The Best of Choices (BOC) policy defined in `docs/simemp.md` §7 uses two stages:

1. Tier 1 is a hard admission gate.
2. Tier 2 selects by constrained lexicographic minimization among admissible candidates.

This document defines a provisional implementation-level BOC contract: invocation domain, result states, evidence discipline, temporal applicability, lineage requirements, Tier-2 metric domains, comparison semantics, decision-receipt requirements, and operational evaluation protocol. It operationalizes the parent policy in `docs/simemp.md` §7 for current Qn-universe implementation and integration work. It is not a declaration that these structures, encodings, algorithms, or receipt forms are native or canonical Qn artefacts. The parent policy and this document MUST be kept aligned while this provisional contract is in use.

A BOC result is a justified decision under a bound conditional context. It is not an eternal property of a candidate. Historical outcomes remain immutable, while their applicability to a later invocation may change as dependencies, workload, policy, evidence, or operating conditions change.

### 1.1. Provisional status and Qn artefact precedence

All implementation-facing specifications in this document are **provisional for the Qn-universe implementation**. They provide an explicit, testable bridge while equivalent native Qn artefacts, primitives, semantic rules, accounting constructs, lineage structures, and integrity mechanisms are unavailable, incomplete, or not yet adopted for these purposes.

This document MUST NOT be interpreted as defining new foundational Qn semantics or as superseding an existing canonical Qn artefact. When an equivalent Qn artefact is identified and accepted for a given concern, that Qn artefact becomes authoritative for the corresponding implementation semantics. This document MUST then reference it, map the affected BOC requirement to it, and remove or mark as superseded any duplicate provisional mechanism. A BOC-level wrapper MAY remain where needed to express decision-policy requirements not already supplied by the Qn artefact.

Equivalence MUST be demonstrated, not inferred from similar names or data shapes. The mapping MUST identify at least: (a) the BOC requirement; (b) the Qn artefact and version; (c) the semantic coverage; (d) any uncovered or divergent behavior; and (e) the disposition of the provisional rule. Until that mapping is reviewed, the provisional rule remains an implementation proposal and MUST NOT be presented as native Qn behavior.

Where a native Qn artefact conflicts with this provisional document, do not silently adapt or reinterpret the Qn artefact. Record the conflict and resolve it through the governing Qn policy and versioning process. BOC MUST defer to established Qn semantics unless an authorized Qn-level change explicitly establishes otherwise.

The word **MUST** in this document expresses a requirement for implementations claiming conformance to this provisional BOC profile. It does not, by itself, make the requirement a foundational or universal Qn-universe rule.

## 2. Invocation domain

A BOC invocation is a finite decision instance:

`D = (C, P, W, π, B, A, T)`

| Symbol | Meaning | Requirement |
|---|---|---|
| `C` | Candidate set | Finite, non-empty, explicitly enumerated candidate identities |
| `P` | DCC decision profile | Versioned profile declaring applicable invariants, metric bounds, and evaluation rules |
| `W` | Workload contract | Declared workload or workload envelope |
| `π` | Tier-2 priority permutation | One declared permutation of the three operational-agility components |
| `B` | Evaluation budget | Finite budget available to complete the invocation |
| `A` | Adjudication authority | Principal or governance role authorized to resolve a residual full-key tie |
| `T` | Temporal/evidence context | Observation point or interval, relevant environment state, evidence provenance, and validity conditions |

These inputs MUST be bound before candidate evaluation begins and MUST remain immutable for the invocation. A change to any bound input creates a new invocation. Candidates MUST NOT be silently added, removed, or replaced after evaluation begins.

An empty candidate set is a malformed invocation. It does not produce a BOC result.

### 2.1. Candidate identity

Each candidate MUST have:

- a stable candidate identifier;
- an immutable identity commitment for the artifact or design description evaluated;
- a declared dependency-lineage commitment;
- references to its Tier-1 and Tier-2 evidence.

Different declared identities remain distinct even if their descriptions appear equivalent. BOC MUST NOT infer candidate identity from a short hash comparison alone. Any canonical equivalence rule MUST be separately specified and evidenced.

### 2.2. Identity, lineage, and applicability

BOC MUST distinguish three concepts:

- **Identity:** which exact candidate artifact or design revision is evaluated.
- **Lineage:** the candidates, dependencies, versions, and transformations from which it derives.
- **Applicability:** whether evidence from an earlier evaluation remains relevant under the current invocation context.

A candidate derived from a previously rejected candidate does not automatically inherit that rejection. Its lineage MUST preserve the relationship, including relevant historical findings and the changes made. The new candidate is evaluated under its own identity and current context.

Lineage does not establish equivalence. Shared ancestry does not make two candidates identical, and a changed dependency does not by itself establish that a prior failure has been resolved.

### 2.3. Temporal and conditional context

The result MUST be interpreted relative to `T` and the other bound invocation inputs. The receipt MUST identify the evaluation observation point, using a declared physical timestamp, logical clock, epoch, or other Qn-universe time reference. It MUST also identify relevant operating conditions and any evidence-validity interval or invalidation conditions that can be established.

A receipt records what was justified under its original context. It MUST NOT be silently rewritten when that context later changes. A later evaluation creates a new receipt linked to the earlier receipt by lineage or supersession references.

A previous result MAY be reused as evidence in a later invocation only after checking its applicability against the later candidate identity, dependency lineage, policy/profile, workload, environment, measurement method, and evidence-validity conditions. Reuse of evidence is not reuse of the old decision. The later invocation MUST independently determine whether the evidence remains applicable and whether the candidate satisfies the current gates and comparison rules.

A changed dependency lineage, workload, policy, environment, or measurement method requires reassessment of applicability; it does not automatically prove that the previous result is false or that the candidate now passes. Unchanged lineage does not guarantee that time-sensitive conditions or evidence remain valid.

### 2.4. Common evaluation context

All candidates in one invocation MUST be evaluated against the same `P`, `W`, `π`, and budget-accounting rules. Candidate-specific evidence and declared bounds may differ, but the evaluation contract MUST NOT be changed to favor a candidate.

A candidate that cannot be evaluated against the common workload contract MUST NOT be assigned a favorable metric by default. Its evidence state MUST be recorded as unresolved or failed under the applicable rule.

## 3. Result domain

The result of a BOC invocation is exactly one of:

`Result_BOC ∈ { SELECTED, INCONCLUSIVE, NO_ADMISSIBLE_CANDIDATE, BUDGET_EXHAUSTED }`

Every result MUST be accompanied by a decision receipt.

### 3.1. `SELECTED`

At least one candidate passed Tier 1, the required Tier-2 comparison was completed, and one candidate was selected by the declared lexicographic rule or by an explicitly recorded adjudication of a residual full-key tie.

The receipt MUST identify the selected candidate, Tier-1 evidence for every candidate, Tier-2 keys and evidence for every candidate admitted to Tier 2, the declared `π`, the selection basis, invocation inputs, and accounting record.

### 3.2. `INCONCLUSIVE`

The invocation cannot justify a unique selection under its declared rules and available evidence.

Examples include:

- a required Tier-1 fact is unresolved and could affect admission;
- a Tier-2 component cannot be compared and no later component resolves the comparison;
- multiple candidates have equal complete lexicographic keys and no authorized adjudication is recorded; or
- evidence is internally inconsistent and cannot be resolved within the invocation.

The receipt MUST identify the unresolved predicate or metric, affected candidate or candidates, and evidence needed to continue. An unresolved fact MUST NOT be silently converted into a Tier-1 pass, a Tier-1 failure, a zero-valued metric, or a best-case estimate.

A failure that cannot be reproduced MUST NOT automatically become a pass. Its evidential status remains unresolved until the discrepancy is explained or the governing evaluation rule determines otherwise.

### 3.3. `NO_ADMISSIBLE_CANDIDATE`

Every candidate in `C` was evaluated at Tier 1, and no candidate satisfied all Tier-1 admission predicates.

Every failure contributing to this result MUST have a traceable justification: failed predicate, applicable threshold or rule, observed or formally derived value, evidence provenance, measurement method and conditions, and candidate/dependency versions to which the finding applies.

If any candidate has unresolved Tier-1 evidence that could change the admission outcome, the invocation returns `INCONCLUSIVE`, not `NO_ADMISSIBLE_CANDIDATE`.

A candidate rejected by Tier 1 receives the existing terminal status `REJECTION_BY_GATEWAY`. This BOC result does not create or replace a Qn-universe terminal status.

### 3.4. `BUDGET_EXHAUSTED`

The declared evaluation budget was exhausted before the procedure could establish one of the other result states.

The receipt MUST record the initial budget, amount consumed, stage and operation at exhaustion, completed evaluations, and remaining unevaluated work where determinable within budget.

A partial ranking MUST NOT be promoted to `SELECTED`. A later attempt with a larger budget or revised evaluation plan is a new invocation.

The gateway fee, where applicable, remains governed by the SIMEMP gateway-accounting rule. `BUDGET_EXHAUSTED` does not refund or waive a fee already incurred.

## 4. Invocation procedure

The following order applies:

1. **Bind the invocation.** Freeze `C`, `P`, `W`, `π`, `B`, `A`, and `T`.
2. **Apply gateway accounting.** Charge the applicable declared gateway fee before candidate inspection, in accordance with the governing SIMEMP accounting rule.
3. **Evaluate Tier 1.** Evaluate every required admission predicate for each candidate, subject to budget. Record `PASS`, `FAIL`, or `UNRESOLVED`.
4. **Determine admissibility.** A candidate enters Tier 2 only if every required Tier-1 predicate is `PASS`.
5. **Resolve an empty admissible set.** If all candidates are fully evaluated and none is admissible, return `NO_ADMISSIBLE_CANDIDATE`. If unresolved evidence could change admission, return `INCONCLUSIVE`.
6. **Evaluate Tier 2.** Evaluate the declared Tier-2 key for every admissible candidate under the common workload and comparison contract.
7. **Select or report uncertainty.** Return `SELECTED` only when the declared ordering identifies a unique minimum or valid adjudication resolves a residual full-key tie. Otherwise return `INCONCLUSIVE`.
8. **Enforce budget exhaustion.** If the budget is exhausted before the applicable result is established, return `BUDGET_EXHAUSTED`.
9. **Seal the receipt.** Bind the result, evidence references, accounting, and invocation inputs into the decision receipt.

Budget exhaustion takes precedence whenever further work is required to establish a result. A result fully established before budget exhaustion remains valid.

## 5. Evidence and failure discipline

### 5.1. Tier-1 evidence states

Each required Tier-1 predicate has exactly three evidence states:

- `PASS`: evidence establishes that the predicate is satisfied.
- `FAIL`: evidence establishes that the predicate is violated.
- `UNRESOLVED`: evidence is absent, insufficient, contradictory, or unverifiable.

`UNRESOLVED` is not equivalent to `PASS` or `FAIL`. It MUST NOT be used as a favorable default or as a proven violation.

Tier-2 values MUST use the evidence modalities and comparison requirements defined in §8. Unknown values MUST NOT be replaced with zero, an assumed best value, or an unstated default.

### 5.2. Failure justification and post-mortem

For every Tier-1 `FAIL`, and every Tier-2 finding that materially excludes or disadvantages a candidate, the receipt MUST retain or reference enough information to reconstruct the finding.

The justification SHOULD include:

- exact predicate, constraint, or metric and its version;
- measured value, formally derived bound, or rubric outcome;
- units, instrument/tool version, calibration status, sampling method, and operating conditions, where applicable;
- candidate identity and dependency lineage evaluated;
- evidence provenance, observation point, and integrity commitment;
- reproduction procedure and result, where feasible;
- post-mortem classification; and
- known remediation paths or context changes that justify reevaluation.

Post-mortem classifications MAY include `CONFIRMED_REPRODUCIBLE`, `TRANSIENT`, `NON_REPRODUCIBLE`, `CONTRADICTED_BY_LATER_EVIDENCE`, or `UNRESOLVED`. These classify the evidence and diagnosis; they are not additional BOC result states.

A non-reproducible failure is not automatically a pass. It normally requires `INCONCLUSIVE` for the affected predicate until the discrepancy is resolved.

A post-mortem MAY be completed after the invocation. It MUST be recorded as a linked follow-up artifact and MUST NOT mutate the original receipt or retroactively change its result.

## 6. Adjudication boundary

Adjudication does not modify the lexicographic key and is not an implicit tie-breaker.

Where two or more candidates have equal complete keys, authority `A` MAY resolve the tie only if:

1. equality is recorded;
2. authority and scope were bound in the invocation;
3. rationale identifies the criteria used beyond the exhausted BOC key;
4. selected candidate and alternatives are recorded; and
5. adjudication is included in the receipt.

Without valid adjudication, the result is `INCONCLUSIVE`.

Adjudication MUST NOT waive a Tier-1 failure, alter `π` after evaluation, or change the candidate set retroactively.

## 7. Tier-2 metric domains

Tier 2 minimizes the following key:

`LexKey(c) = ( ImplicitDeps(c), perm_π(ΔW_worst(c), M_coupling(c), P_gap(c)) )`

`ImplicitDeps` is always the first component. The calling DCC profile declares `π`, a permutation of the three operational-agility components. Every invocation MUST also bind a finite required target-profile set `R` in its DCC decision context.

**Stage-1 placement [v0.4.2].** At a sealed SIMEMP Gateway, `ImplicitDeps(c) = 0` is enforced as a **Stage-1** requirement under both the identity predicate `I_Id` and the security predicate `I_Sec`: a candidate with any discoverable undeclared dependency is inadmissible and never reaches Tier-2 ranking. The value `ImplicitDeps(c) > 0` is admissible **strictly inside pre-gateway synthesis/repair BOC profiles**, where it ranks candidate repairs before they cross the gateway. At a sealed SIMEMP Gateway, `LexKey(c)` retains its four-component schema with `ImplicitDeps(c) = 0` fixed in first position for every Tier-1-admitted candidate, while any candidate with `ImplicitDeps(c) > 0` is rejected at Stage 1 and never enters Tier-2 ranking. This placement leaves the Stage-1 three-valued logic and the §9 receipt serialization untouched.

### 7.1. `ImplicitDeps`

`ImplicitDeps(c)` is the count of distinct dependencies used by the candidate's construction or required execution path that are absent from its declared dependency commitment but are discoverable and attributable to the candidate.

- The value is a non-negative integer count over a declared dependency graph and observation boundary.
- Each dependency is counted once by its canonical dependency identity.
- A dependency that is present but undisclosed contributes to this count.
- A dependency whose identity or causal origin cannot be verified is not merely a Tier-2 burden: it makes the relevant Tier-1 identity/lineage predicate `UNRESOLVED` or `FAIL`, according to the evidence.
- Declaring a dependency does not make it free of cost; declared external dependencies may contribute to `M_coupling`.

The dependency graph, discovery boundary, canonical identity rule, and evidence snapshot MUST be bound to the metric record. The value MUST NOT be inferred from an incomplete scan presented as exhaustive.

### 7.2. `ΔW_worst`

`ΔW_worst(c)` is the candidate's declared worst-case logical work bound for the common workload contract `W`, expressed in Abstract Compute Units (`U`). It is a static or formally derived bound, not a runtime sample and not physical energy.

The bound MUST identify:

- the workload contract and covered input domain;
- the cost model and its version;
- the derivation or measurement basis used to establish the bound;
- the declared worst-case value and unit (`U`); and
- any assumptions or preconditions required for the bound to hold.

Candidate values are comparable only when their workload domains and cost-model semantics are compatible. A candidate lacking a justified finite bound cannot receive a favorable default; if the missing bound can affect the decision, the invocation is `INCONCLUSIVE`.

### 7.3. `M_coupling`

`M_coupling(c)` is the count of distinct external coupling edges in the candidate's declared architecture graph. An edge represents either an external dependency contract or an externally visible interface boundary crossing the candidate boundary.

- The graph boundary and edge-classification rule MUST be declared by the DCC profile.
- Each canonical edge is counted once; multiple references to the same edge do not multiply the count.
- Internal edges wholly within the candidate boundary are excluded.
- A declared external dependency remains a coupling even though it is not an implicit dependency.

The metric is a non-negative integer. Candidates are comparable only when evaluated against the same graph-boundary and edge-classification rules.

### 7.4. `P_gap` — portability gap

The parent policy's former `P_coverage` count rewarded a larger supported-profile count even though the complete Tier-2 key is minimized. That direction is inconsistent with the intended portability objective. `P_coverage` is therefore retired as the optimization component and replaced by `P_gap`.

For the finite required target-profile set `R` bound by the invocation:

`P_gap(c) = | R \ SupportedProfiles(c) |`

`SupportedProfiles(c)` contains only profiles for which the candidate has admissible compatibility evidence under the DCC profile's declared compatibility predicate. `P_gap` is a non-negative integer; zero means every required profile is supported. BOC minimizes `P_gap`.

The receipt MUST identify `R`, the compatibility predicate and version, the supported subset, and evidence for each claimed supported profile. Profiles outside `R` do not affect this metric. The set `R` MUST be fixed before candidate evaluation and MUST be common to all candidates in the invocation.

`P_coverage` MAY appear in historical receipts but MUST NOT be used as a current minimization component. A migration from historical `P_coverage` values to `P_gap` requires the original required-profile set and per-profile support evidence; a scalar coverage count alone is insufficient to reconstruct `P_gap`.

## 8. Evidence modalities and comparison

Every Tier-2 metric value MUST carry one evidence modality:

- `MEASURED`: observed using a declared method, instrument/tool version, calibration state, and operating conditions;
- `FORMALLY_DERIVED`: established by a reproducible derivation, proof, or valid upper bound;
- `QUALITATIVE`: assigned through a versioned ordinal rubric with recorded rationale and evidence;
- `UNKNOWN`: insufficient, absent, contradictory, or inapplicable evidence.

`UNKNOWN` MUST NOT be converted to zero, a best-case value, or a favorable ordinal level. A metric record MUST include its definition/version, value or ordinal level, unit/domain, evidence modality, provenance, candidate/dependency identity, observation context, and validity conditions.

### 8.1. Quantitative comparability

Quantitative values are comparable only when they share compatible metric definitions, domains, units, workload/profile context, and evaluation semantics. A unit conversion is permitted only when the conversion is explicit, deterministic, and preserves the metric's meaning. Runtime observations MUST NOT replace a required worst-case declared bound.

**`MEASURED` scope and cross-modality comparability [v0.4.2].** For `ΔW_worst(c)`, the `MEASURED` modality is valid only when the value is obtained by **exhaustive deterministic evaluation of every element of a finite (including singleton) workload domain `W`** under the declared cost model; runtime sampling, profiling a subset of `W`, or extrapolating from observed executions is never a `MEASURED` worst-case bound and MUST be recorded as `UNKNOWN` or re-established as `FORMALLY_DERIVED`. A `MEASURED` value over finite `W` and a `FORMALLY_DERIVED` upper bound are comparable under this section only when both cover the same workload contract, cost model version, and unit (`U`); the declared upper bound that governs the comparison is the one valid for the whole common domain, and a finer value does not displace a coarser valid bound without a declared, independently justified mapping. Where the domains or cost-model versions differ, the values are incomparable; if the unresolved comparison is decision-affecting, §8.3 applies.

### 8.2. Qualitative rubric mode

A qualitative value MUST be assigned using the same versioned rubric for every candidate compared on that component. The rubric MUST define an ordinal ordering and the evidence required for each level. A rubric level is an ordinal judgment, not a measured quantity.

Qualitative values from different rubric versions are not comparable unless a declared, validated mapping establishes equivalence. A qualitative value MUST NOT be compared directly with a quantitative value merely by assigning it a convenient number. Mixed modalities require an explicit, versioned mapping that is justified independently of the candidate outcome; absent such a mapping, the comparison is unresolved.

### 8.3. Lexicographic comparison

Comparison follows the exact component order in `LexKey(c)`:

1. Compare `ImplicitDeps`.
2. If equal, compare the operational-agility components in the order declared by `π`.
3. Stop at the first component with a strict ordering.
4. Proceed to the next component only when the current component is established equal under compatible semantics.

If the first component needed to distinguish two candidates is unknown or incomparable, BOC MUST NOT skip it and use a later component to manufacture an ordering. If that unresolved comparison could affect the selected candidate, the result is `INCONCLUSIVE`.

**Frontier-reduction pruning [v0.4.2].** Before component `k` is evaluated, any candidate strictly dominated at an earlier component `j < k` (under the compatible semantics of §8.1) is pruned from the comparison frontier: the dominance at `j` already decides that pair, so `UNKNOWN` or incomparable evidence at `k` on a dominated candidate is **non-decision-affecting** and MUST NOT trigger a poison-pill `INCONCLUSIVE` that halts an otherwise decidable invocation. Pruning is deterministic, must be justified by the recorded value at `j`, and is traceable in the decision trace (§9.4). It never licenses skipping an unresolved earlier component for candidates that remain on the frontier, and it never converts an unresolved value at `j` into a favorable default.

No weighted sum, averaging, hidden normalization, or implicit tie-break is permitted. A complete-key tie is handled only under §6.

### 8.4. Evidence applicability

The applicability checks in §2.3 apply to each metric observation independently. Historical evidence may be reused only when its candidate identity or explicitly justified derivation mapping, dependency lineage, metric definition, workload/profile set, method, and validity conditions remain applicable. Reuse of a metric observation does not reuse a previous BOC ranking or result.

## 9. Decision receipt and evidence commitment

Every completed BOC invocation MUST produce one immutable decision receipt, regardless of whether its result is `SELECTED`, `INCONCLUSIVE`, `NO_ADMISSIBLE_CANDIDATE`, or `BUDGET_EXHAUSTED`. A malformed invocation that never begins evaluation MUST produce a validation error record, not a BOC decision receipt.

The receipt is the authoritative record of what the invocation evaluated, what evidence it relied on, how it applied the BOC rules, and why it returned its result. A digest or signature alone is not a substitute for the inspectable receipt payload or the referenced evidence.

### 9.1. Receipt requirements

A conforming receipt MUST contain the following logical fields. Implementations MAY encode these fields in a schema-specific representation, but MUST preserve their meaning and distinguish absent, unknown, not applicable, and empty values.

| Field | Required content |
|---|---|
| `receipt_schema` | Stable schema identifier and version |
| `receipt_id` | Identifier derived from the canonical receipt payload commitment |
| `invocation_id` | Unique identifier for this BOC invocation |
| `created_at` | Observation/sealing time with declared time basis; it MUST NOT be treated as a substitute for the invocation's bound logical or physical time context |
| `specification` | BOC specification version, parent SIMEMP policy version, and applicable DCC profile identifier/version |
| `invocation` | Bound `C`, `P`, `W`, `π`, `B`, `A`, and `T`, including the required target-profile set `R` |
| `candidates` | Candidate identities, artifact commitments, dependency-lineage commitments, and per-candidate evaluation records |
| `tier1` | Predicate-level `PASS`, `FAIL`, or `UNRESOLVED` states with evidence references and justifications |
| `tier2` | Metric definitions/versions, values or ordinal levels, units/domains, evidence modalities, applicability, and comparison outcomes for every admitted candidate evaluated |
| `decision_trace` | Ordered procedure steps, comparisons, first decisive component where applicable, and selection or inconclusiveness rationale |
| `result` | Exactly one member of `Result_BOC` |
| `adjudication` | Explicit `NONE` or the authority, scope, rationale, selected candidate, and supporting evidence for a permitted tie adjudication |
| `accounting` | Gateway charge, evaluation budget, consumed budget, and accounting references required by the parent policy |
| `evidence_manifest` | Evidence item identifiers, media/content types, provenance, applicability conditions, and integrity commitments |
| `history_links` | Parent, superseded, reassessment, post-mortem, or related receipt references; empty when none exist |
| `integrity` | Canonicalization identifier, hash algorithm identifier, payload commitment, and any required signature records |

A field that does not apply MUST be represented using the schema's explicit not-applicable or empty representation. Implementations MUST NOT omit a required field merely because its value is unknown. Unknown values MUST be explicit and accompanied by a reason where the schema requires one.

### 9.2. Candidate evaluation record

Each candidate record MUST include:

- stable candidate identifier and candidate revision;
- artifact identity commitment and the identity method/version;
- dependency-lineage commitment and dependency manifest reference;
- Tier-1 predicate outcomes and evidence references;
- Tier-2 metric records if and only if the candidate was admitted to Tier 2;
- candidate-level status (`ADMITTED`, `REJECTED`, or `UNRESOLVED`);
- any historical receipt references used as evidence, with an explicit applicability determination; and
- failure/post-mortem references where applicable.

A rejected or unresolved candidate MUST NOT be assigned a fabricated Tier-2 key. A candidate not admitted to Tier 2 may have diagnostic measurements recorded separately, but those measurements MUST NOT be represented as a valid Tier-2 comparison key.

### 9.3. Evidence manifest

Every evidence item relied upon to establish a Tier-1 predicate, Tier-2 value, comparison, or adjudication MUST have a manifest entry. At minimum, an entry MUST identify:

- a stable evidence-item identifier;
- evidence type and media/content type;
- producer, source, or collection process;
- source/tool/instrument version and calibration information where relevant;
- candidate and dependency context to which the evidence applies;
- observation time or interval and relevant operating conditions;
- validity interval or explicit invalidation conditions, if known;
- provenance locator or retained-content reference; and
- integrity algorithm identifier and content commitment.

A locator is not proof that evidence remains available. Evidence needed to independently verify a decision MUST be retained or made retrievable under the repository's evidence-retention policy. If evidence is unavailable at sealing time, the receipt MUST mark the affected evidence unresolved and MUST NOT claim that the corresponding predicate or metric was established by that evidence.

Evidence may be external, but the receipt MUST bind the exact version or content commitment relied upon. A mutable URL without a version, timestamped capture, or content commitment is insufficient as the sole evidence identity.

### 9.4. Decision trace

The decision trace MUST be sufficient for an independent reviewer to reconstruct the invocation's BOC procedure without relying on undocumented tie-breaking or hidden state. It MUST record:

1. the frozen invocation inputs and candidate enumeration;
2. the applicable gateway accounting event;
3. every required Tier-1 predicate outcome and the evidence that supports it;
4. the exact admissible candidate set;
5. Tier-2 metric records and their applicability/comparability determinations;
6. the effective component order, including `ImplicitDeps` first and the bound `π` thereafter;
7. the first decisive component for each comparison that determines the selected candidate, or the precise unresolved/tied component where no unique result is established;
8. any valid adjudication; and
9. the final result and budget/accounting state.

The trace MUST NOT imply that candidates were compared on a later component when an earlier component was unresolved or incomparable. It MUST NOT suppress candidates, failed predicates, or material evidence that could change the result.

### 9.5. Canonical serialization

The receipt payload MUST have a deterministic canonical byte representation before it is committed. For the initial JSON representation, implementations MUST use the JSON Canonicalization Scheme (JCS), RFC 8785, over a schema-validated JSON object encoded as UTF-8.

In addition:

- duplicate object member names MUST be rejected;
- non-finite numeric values MUST be rejected;
- values whose exactness cannot be preserved by the selected JSON number representation MUST be encoded as schema-defined decimal/integer strings or another exact typed representation;
- unordered collections MUST be sorted by a schema-defined stable key before canonicalization;
- arrays whose order is semantically significant MUST retain that order;
- timestamps MUST use the schema's single declared normalized representation and retain the source time-basis metadata where needed;
- absent, `null`, empty, unknown, and not-applicable MUST remain semantically distinct where the schema distinguishes them; and
- implementations MUST NOT canonicalize an incomplete or schema-invalid receipt as a final receipt.

If a future Qn-native canonical serialization is adopted, it MUST be introduced as a versioned canonicalization profile with deterministic test vectors and an explicit migration rule. It MUST NOT silently change the bytes or interpretation of already sealed receipts.

### 9.6. Cryptographic commitment and receipt identity

The integrity commitment MUST bind the complete canonical receipt payload, including the evidence manifest and decision trace, but excluding all derived envelope fields: `receipt_id`, `integrity.payload_commitment`, and signature bytes that sign that commitment. The receipt schema MUST define this projection precisely to avoid self-reference. The `receipt_id` is derived only after the payload commitment has been computed and is carried in the outer receipt envelope; it is not part of the committed payload.

The commitment operation is:

`payload_commitment = H(domain_separator || canonical_payload_bytes)`

where:

- `H` is the hash algorithm identified in the receipt and permitted by the applicable DCC/security profile;
- `domain_separator` is the exact ASCII byte sequence `CDQN-BOC-RECEIPT-v1` followed by one NUL byte (`0x00`); and
- `canonical_payload_bytes` are the bytes produced under §9.5 from the receipt payload projection defined above.

The initial interoperable profile MUST support SHA-256 (`sha-256`). A deployment MAY require an additional algorithm under its security profile. Algorithm identifiers MUST be explicit; implementations MUST NOT infer an algorithm from digest length. Algorithm migration MUST preserve the original commitment and add a new linked commitment rather than rewriting a historical receipt.

`receipt_id` MUST be encoded as the algorithm identifier, a colon, and the lowercase hexadecimal payload digest (for example, `sha-256:<lowercase-hex-digest>`). Because it is an envelope field derived from the commitment, it MUST NOT be included in the bytes being committed. It MUST NOT be treated as proof of semantic equality between candidates or as a substitute for comparing canonical candidate encodings. A hash match is an integrity/indexing result; where identity equality is material, the underlying canonical identity data or an explicitly defined collision-resolution procedure MUST also be checked.

### 9.7. Signatures and authority

A cryptographic signature MAY be attached to the payload commitment when required by the DCC/security profile or when an adjudication authority must attest to its action. A signature record MUST identify the signature algorithm, signer key identifier, signature bytes, key-validity context, and the role or authority scope under which it was produced.

A valid signature establishes that the corresponding key signed the commitment; it does not independently establish that the evidence is true, the candidate is safe, or the BOC reasoning is correct. Signature validation and signer authorization MUST be recorded separately. An unsigned receipt remains structurally valid unless the applicable profile requires a signature; it MUST then be marked as not satisfying that profile's sealing requirement.

### 9.8. Immutability, correction, and supersession

Once sealed, a receipt MUST be immutable. Corrections, new measurements, post-mortem findings, dependency changes, revised policies, and reassessments MUST be represented by new linked records or a new BOC invocation. They MUST NOT overwrite the original payload or commitment.

A later receipt MAY reference an earlier receipt as `REASSESSES`, `SUPERSEDES_FOR_CURRENT_CONTEXT`, `POST_MORTEM_OF`, or another explicitly defined relation. Such a relation MUST NOT imply that the earlier receipt was invalid under its original context. The new receipt MUST state what changed and which prior evidence remains applicable, is invalidated, or remains unresolved.

If a receipt is found malformed or its commitment fails verification, a separate integrity finding MUST identify the failed check. The original bytes and observed commitment SHOULD be retained for audit; a corrected receipt is a new artifact and MUST link to the affected receipt where possible.

### 9.9. Receipt verification

A verifier MUST be able to:

1. validate the receipt against its declared schema version;
2. reconstruct the canonical payload bytes;
3. recompute and compare the payload commitment;
4. validate evidence-manifest commitments for available evidence;
5. validate signatures and signer authorization when present or required;
6. reconstruct the candidate admission set and Tier-2 comparison trace; and
7. determine whether the recorded result follows from the bound rules and evidence.

A commitment match alone is not a complete BOC verification. A receipt is fully verified only to the extent that its schema, integrity, evidence availability, authorization, and decision logic have each been checked and their verification outcomes recorded separately.

### 9.10. Illustrative receipt shape

The following is an illustrative outer-envelope shape, not a complete JSON Schema. The committed payload is the projection that excludes `receipt_id`, `integrity.payload_commitment`, and signature bytes. Field names and enumerations are normative only where defined in this document; implementations MUST publish and version a machine-readable schema before claiming interoperable receipt conformance.

```json
{
  "receipt_schema": "cdqn.boc.receipt/1.0",
  "receipt_id": "sha-256:<encoded-digest>",
  "invocation_id": "<stable-invocation-id>",
  "created_at": {
    "value": "2026-11-07T00:00:00Z",
    "time_basis": "UTC"
  },
  "specification": {
    "boc": "0.4.3",
    "simemp": "1.4.2",
    "dcc_profile": {
      "id": "<profile-id>",
      "version": "<profile-version>"
    }
  },
  "invocation": {
    "candidate_set_commitment": "<commitment>",
    "workload_commitment": "<commitment>",
    "priority_permutation": ["<component-1>", "<component-2>", "<component-3>"],
    "budget": {"unit": "<declared-unit>", "limit": "<exact-value>"},
    "required_profiles": ["<profile-id>"],
    "temporal_context_commitment": "<commitment>"
  },
  "candidates": [],
  "decision_trace": [],
  "result": "INCONCLUSIVE",
  "adjudication": {"status": "NONE"},
  "accounting": {},
  "evidence_manifest": [],
  "history_links": [],
  "integrity": {
    "canonicalization": "RFC8785-JCS",
    "hash_algorithm": "sha-256",
    "payload_commitment": "<digest>"
  }
}
```

The example intentionally uses placeholders and an illustrative unresolved result. It is not a receipt for an actual evaluation and MUST NOT be committed or presented as evidence of a completed BOC invocation.

## 10. Operational evaluation protocol

This section defines a provisional execution protocol for implementations of the BOC policy. It makes evaluation ordering, budget reservation, checkpoints, interruption, and recovery explicit without claiming that the protocol is a native Qn execution primitive. An equivalent accepted Qn artefact takes precedence under §1.1.

### 10.1. Execution lifecycle

Execution lifecycle state is distinct from `Result_BOC`. A BOC invocation has one of these operational states:

- `PREPARED`: invocation inputs and the evaluation plan have been bound; evaluation has not begun.
- `RUNNING`: an evaluation operation is in progress or the next planned operation is ready.
- `PAUSED`: execution has stopped at a valid checkpoint and may be resumed.
- `COMPLETED`: one of the four BOC result states has been established and its receipt sealed.
- `ABORTED`: execution was terminated without establishing a BOC result.

`PREPARED`, `RUNNING`, `PAUSED`, and `ABORTED` are lifecycle states, not additional BOC outcomes. An invocation that reaches `COMPLETED` MUST have exactly one `Result_BOC` under §3. A paused or aborted invocation MUST NOT be represented as `SELECTED`, `NO_ADMISSIBLE_CANDIDATE`, or another completed decision result.

A `PAUSED` invocation MAY resume only from a verified checkpoint and under the same immutable invocation inputs and evaluation-plan version. If those inputs or the plan must change, the prior invocation is not resumed; a new invocation is created and linked to the prior execution record.

An `ABORTED` invocation MUST retain an execution record containing the reason, last valid checkpoint, completed operations, budget accounting, and any partial evidence. It MUST NOT be represented as a completed decision receipt. If a later invocation uses its partial evidence, the applicability checks in §2.3 and §8.4 apply.

### 10.2. Evaluation plan binding

Before the first candidate is inspected, the invocation MUST bind a versioned evaluation plan. The plan MUST declare:

- the canonical candidate ordering;
- the ordered Tier-1 predicate list and the evaluation rule for each predicate;
- the Tier-2 metric definitions and their required evidence modalities;
- the deterministic operation ordering for candidate and metric evaluation;
- the budget unit, operation-cost model, reservation rule, and settlement rule;
- the checkpoint boundaries and recoverable state;
- the implementation/tool versions that can affect evaluation; and
- any permitted concurrency and its deterministic scheduling rule.

The plan MUST be compatible with the bound DCC profile, workload, and BOC specification version. It MUST NOT be changed after evaluation begins. A plan correction or version change requires a new invocation.

Candidate order MUST be derived from a declared canonical ordering of candidate identifiers, not from insertion order, discovery order, network arrival, or evaluator preference. The ordering is procedural only and MUST NOT affect candidate identity or comparison priority.

Tier-1 predicates MUST be evaluated in the order declared by the bound plan. Tier-2 metrics MUST be evaluated in the exact component order prescribed by `LexKey` and `π`, subject to the comparison requirements in §8. A plan MAY declare a deterministic sub-operation order within a metric, but it MUST NOT reorder the BOC priority key.

### 10.3. Budget model and reservation

The invocation budget `B` MUST declare a finite non-negative limit and an explicit accounting unit. The evaluation plan MUST define how every chargeable operation consumes that unit. The budget model MUST distinguish at least:

- gateway invocation charges governed by `docs/simemp.md`;
- Tier-1 predicate evaluation;
- Tier-2 metric evaluation;
- evidence acquisition or validation when charged to the invocation; and
- receipt construction, verification, and sealing when charged to the invocation.

The plan MUST state whether a charge is a fixed amount, a measured amount, or a reserved upper bound settled against actual consumption. No charge may be introduced after the operation has begun unless the bound plan explicitly defines the measurement and settlement rule.

Before a chargeable operation starts, the evaluator MUST reserve its declared cost or upper bound. If the reservation cannot be satisfied, that operation MUST NOT begin. The invocation then returns `BUDGET_EXHAUSTED` if the unfinished operation is required to establish the BOC result. A partial evaluation MUST NOT be promoted to a winner.

Where an operation is charged by measured consumption, the measurement source and accounting granularity MUST be fixed by the plan. Where an upper bound is reserved and actual consumption is lower, the plan MUST specify whether and when the unused reservation is released. An operation that exceeds its declared upper bound is an accounting/protocol violation; the evaluator MUST stop that operation safely, record the overrun, and MUST NOT claim a conforming completed selection from the affected execution.

Gateway fees MUST be charged exactly as required by the parent SIMEMP policy. They MUST NOT be conflated with candidate execution work or silently refunded on failure, pause, abort, or budget exhaustion. A resumed invocation MUST NOT incur the same invocation gateway fee a second time unless the parent policy explicitly defines a separate charge for a distinct invocation.

### 10.4. Deterministic operation scheduling

The default provisional execution mode is sequential and deterministic. Given identical bound invocation inputs, evaluation plan, evidence snapshot, implementation/tool versions, and deterministic operation outcomes, a conforming evaluator MUST execute the same ordered operation sequence and produce the same decision trace.

Parallel evaluation MAY be used only when the bound plan defines deterministic task partitioning, budget reservation, result collection, and checkpoint semantics. Completion order, thread scheduling, or resource contention MUST NOT change candidate ordering, metric priority, budget allocation, or the final comparison rule. If deterministic parallel accounting cannot be established, the evaluator MUST use sequential mode.

An evaluator MUST NOT selectively evaluate a candidate earlier because it appears promising, nor change operation order in response to intermediate candidate scores, unless that adaptive strategy is itself explicitly specified and versioned in the bound plan and is proven not to alter the BOC decision semantics. The default profile does not permit adaptive candidate prioritization.

### 10.5. Tier-1 execution and short-circuiting

Tier-1 predicates MUST be evaluated using the bound predicate order and evidence rules. An implementation MAY stop evaluating further Tier-1 predicates for a candidate after a decisive `FAIL` only if the plan declares that short-circuit rule and the remaining predicates are recorded as `NOT_EVALUATED` rather than as `PASS`, `FAIL`, or `UNRESOLVED`.

`NOT_EVALUATED` is an execution-coverage status, not a fourth evidence state. It MUST be kept distinct from the three Tier-1 evidence states in §5.1. The receipt MUST identify the decisive failure and the unevaluated predicates.

A candidate with a decisive Tier-1 `FAIL` is rejected and MUST NOT enter Tier 2. If no candidate is admitted, BOC may return `NO_ADMISSIBLE_CANDIDATE` only when every candidate's admissibility is established. A candidate with unresolved evidence that could change the empty-admissible-set conclusion requires `INCONCLUSIVE`, as specified in §3.2 and §3.3.

### 10.6. Tier-2 execution and comparison completion

Every Tier-1-admissible candidate MUST receive the Tier-2 evidence required to establish its comparison position under the complete lexicographic key, unless budget exhaustion or an unresolved comparison prevents completion.

A metric later in `π` MAY be skipped for a candidate pair only after an earlier component has established a strict ordering for that pair. Such a skip MUST be recorded as `NOT_REQUIRED_BY_LEXICOGRAPHIC_ORDER`, not as an unknown value or an inferred metric result. If a component is unresolved or incomparable and could determine the ordering, later components MUST NOT be used to bypass it.

An implementation MAY reuse applicable metric evidence under §8.4. The receipt MUST record the evidence reference and the applicability determination. Evidence reuse does not reduce the required comparison coverage unless the plan's deterministic accounting rule explicitly assigns a lower cost to validated reuse.

### 10.7. Atomic operations and checkpoints

Each planned evaluation operation MUST have a stable operation identifier and a defined completion boundary. Its result and budget settlement MUST be committed atomically: either the operation is recorded as completed with its evidence and charge, or it remains incomplete and MUST be safely retried or abandoned under the plan.

A checkpoint MUST contain enough state to resume without changing the invocation's meaning. At minimum it MUST bind:

- invocation identifier and immutable input commitments;
- evaluation-plan identifier/version and commitment;
- last completed operation and next planned operation;
- candidate and predicate/metric progress states;
- budget consumed, reserved, and remaining;
- evidence references and their integrity/applicability status; and
- checkpoint creation time or logical observation point.

A checkpoint MUST be integrity-protected using an implementation mechanism declared by the provisional profile or its accepted Qn equivalent. A checkpoint is not a completed decision receipt and MUST NOT be treated as one.

### 10.8. Interruption, resumption, and recovery

Interruption MAY result from resource limits, process termination, infrastructure failure, or an authorized pause. An interruption MUST NOT change the bound invocation inputs or completed operation records.

On resumption, the evaluator MUST:

1. validate the checkpoint integrity and invocation/plan commitments;
2. verify that the same specification, profile, plan, and required implementation versions remain available;
3. verify that evidence required for the next operations remains accessible and applicable;
4. reconcile reserved and settled budget charges without double charging completed operations;
5. resume at the first incomplete operation; and
6. record the resumption event in the execution history.

If any required check fails, the evaluator MUST NOT continue as though the checkpoint were valid. It MUST either retain the invocation as `PAUSED` pending resolution or mark it `ABORTED` with a reason. A changed workload, candidate set, DCC profile, priority permutation, budget contract, or evaluation plan requires a new invocation.

Completed operations MUST be idempotent across recovery: replay MUST NOT duplicate their evidence records or charges. If the implementation cannot establish idempotency, it MUST stop and record an unresolved recovery condition rather than risk double accounting or altered results.

**Atomic reservation checkpoints [v0.4.2].** Every in-flight **pre-operation** budget reservation MUST be persisted atomically with the checkpoint before the operation starts, keyed by the deterministic operation identifier

`op_id = H("CDQN-BOC-OPID-v1" || 0x00 || u32_be_len(invocation_id) || invocation_id || u32_be_len(candidate_id_or_sentinel) || candidate_id_or_sentinel || u32_be_len(stage_step) || stage_step)`

where every component is its canonical UTF-8 byte string, `u32_be_len(x)` is the 4-byte big-endian length of `x`, and `candidate_id_or_sentinel` is the candidate identifier or the canonical sentinel `"__INVOCATION__"` for invocation-wide operations that lack an individual candidate (the `W_gate` pre-inspection debit and final receipt sealing). On resumption, step 4 reconciles reservations by `op_id`: a reservation already persisted for a completed or in-flight operation is recognized and settled once, never debited again. This holds for the candidate work budget `B` and for the outer gateway fee `W_gate` alike — a crash between the debit and the operation record MUST NOT cause a second charge of either. Where the checkpoint and the reservation record cannot be committed atomically, the evaluator MUST stop with an unresolved recovery condition under the rule above.

### 10.9. Budget exhaustion and incomplete execution

If the remaining budget cannot reserve the next required operation, the invocation MUST stop before that operation begins. If the missing operation could affect admission, comparison, or receipt validity, the completed BOC result is `BUDGET_EXHAUSTED`.

The receipt MUST include all completed operations, the blocked next operation, its required reservation, remaining budget, and any candidates or comparisons left incomplete. A partial ranking MUST be retained as diagnostic trace only; it MUST NOT be exposed as a selected result.

If the BOC result was already fully established and the remaining work is optional or not required by the bound plan, budget exhaustion of that optional work does not invalidate the established result. The receipt MUST distinguish required work from optional diagnostics.

### 10.10. Operational reproducibility

A decision is operationally reproducible only when an independent evaluator can recover the bound invocation, evaluation plan, evidence snapshot or equivalent immutable evidence, implementation/tool versions, operation order, and accounting semantics sufficiently to reconstruct the same decision trace.

The receipt SHOULD classify reproducibility as `REPRODUCIBLE`, `PARTIALLY_REPRODUCIBLE`, `NON_REPRODUCIBLE`, or `NOT_YET_TESTED`, with reasons and missing dependencies. This classification is metadata about the receipt and is not a BOC result state.

A later reproduction attempt MUST create a linked verification or post-mortem record. It MUST NOT overwrite the original receipt or change the original result. A discrepancy MUST be recorded and investigated; it MUST NOT silently rewrite historical evidence.

## 11. Explicit non-goals

This provisional version does not yet define a complete machine-readable JSON Schema, the exact budget schedule for each predicate or metric evaluation, or the canonical Qn-universe representations of time, epochs, lineage transitions, and evidence-validity intervals. The receipt requirements in §9 define the logical content and a provisional implementation canonicalization/commitment profile; they do not establish that RFC 8785 JCS, SHA-256, or the proposed envelope is the native Qn representation. Equivalent Qn artefacts MUST be preferred when established and mapped as specified in §1.1. Interoperable implementations still require a published schema and conformance vectors. BOC MUST NOT be claimed fully mechanically decidable where these unresolved implementation contracts are required for execution.

## 12. Conformance tests

| Test | Input condition | Required result |
|---|---|---|
| BOC-1-T01 | Candidate set is empty | Malformed invocation; no BOC result |
| BOC-1-T02 | Every candidate fully fails at least one Tier-1 predicate | `NO_ADMISSIBLE_CANDIDATE` |
| BOC-1-T03 | No candidate passes and unresolved Tier-1 evidence could affect admission | `INCONCLUSIVE` |
| BOC-1-T04 | One candidate passes Tier 1 and is uniquely minimal under the complete Tier-2 key | `SELECTED` |
| BOC-1-T05 | Candidates have equal complete keys and no adjudication | `INCONCLUSIVE` |
| BOC-1-T06 | Equal complete keys are resolved by valid adjudication | `SELECTED`, with rationale recorded |
| BOC-1-T07 | Budget is exhausted before required evaluation completes | `BUDGET_EXHAUSTED`; no partial winner |
| BOC-1-T08 | Candidate set or profile changes after evaluation begins | Original invocation invalidated; new invocation required |
| BOC-1-T09 | Unknown Tier-2 value is silently replaced with zero | Conformance failure |
| BOC-1-T10 | Tier-1 failure is overridden by Tier-2 score or adjudication | Conformance failure |
| BOC-1-T11 | Prior receipt is reused without checking context and dependency applicability | Conformance failure |
| BOC-1-T12 | Non-reproducible failure is silently converted to `PASS` | Conformance failure |
| BOC-1-T13 | Dependency change overwrites a historical receipt | Conformance failure |
| BOC-1-T14 | A failure determining rejection has no traceable justification or evidence reference | Conformance failure |
| BOC-2-T01 | Candidate has one discoverable dependency absent from its commitment | `ImplicitDeps` increases by one |
| BOC-2-T02 | Dependency identity or origin cannot be verified | Tier-1 identity/lineage is `UNRESOLVED` or `FAIL`; not a favorable Tier-2 count |
| BOC-2-T03 | Two candidates have compatible worst-case logical-work bounds | Compare `ΔW_worst` in `U` under the same workload and cost model |
| BOC-2-T04 | Candidate architecture adds one distinct external coupling edge | `M_coupling` increases by one |
| BOC-2-T05 | Required profile set has five entries and candidate supports four | `P_gap = 1` |
| BOC-2-T06 | Candidate supports more profiles outside the required set | No change to `P_gap` |
| BOC-2-T07 | A historical receipt contains only scalar `P_coverage` without profile identities | It cannot be converted to `P_gap` |
| BOC-2-T08 | Tier-2 value is `UNKNOWN` and could change the ordering | `INCONCLUSIVE`; no favorable default |
| BOC-2-T09 | Qualitative values use different rubric versions without a validated mapping | Incomparable; `INCONCLUSIVE` if decision-relevant |
| BOC-2-T10 | Earlier lexicographic component is unknown but a later component favors one candidate | Later component MUST NOT decide the comparison |
| BOC-2-T11 | `P_coverage` is minimized as the current portability component | Conformance failure |
| BOC-2-T12 | A measured runtime sample is substituted for a required worst-case bound | Conformance failure |
| BOC-3-T01 | Completed invocation has no receipt | Conformance failure |
| BOC-3-T02 | Receipt omits one required invocation input or the bound result | Conformance failure |
| BOC-3-T03 | Candidate rejected at Tier 1 is assigned a Tier-2 comparison key | Conformance failure |
| BOC-3-T04 | Decision trace skips an unresolved earlier lexicographic component | Conformance failure |
| BOC-3-T05 | Evidence used for a decision has no evidence-manifest entry | Conformance failure |
| BOC-3-T06 | Mutable evidence URL is the sole identity of decision-critical evidence | Conformance failure |
| BOC-3-T07 | Duplicate JSON member names or non-finite numbers are accepted in canonical payload | Conformance failure |
| BOC-3-T08 | Two conforming encoders produce different canonical bytes for the same receipt data | Conformance failure |
| BOC-3-T09 | Payload commitment excludes a decision-critical field or evidence-manifest entry | Conformance failure |
| BOC-3-T10 | Hash algorithm is inferred rather than declared by identifier | Conformance failure |
| BOC-3-T11 | Receipt is mutated after sealing to add a post-mortem result | Conformance failure; create a linked record |
| BOC-3-T12 | Hash equality is treated as proof of candidate semantic equality | Conformance failure |
| BOC-3-T13 | Signature validity is treated as proof that evidence is true or reasoning is correct | Conformance failure |
| BOC-3-T14 | Commitment verifies but decision logic or evidence applicability is not checked | Receipt MUST NOT be labelled fully verified |
| BOC-3-T15 | Historical receipt is replaced during algorithm migration | Conformance failure; add a linked commitment |
| BOC-4-T01 | Candidate order is supplied in a different insertion order but canonical IDs and invocation inputs are unchanged | Evaluation operation order is unchanged |
| BOC-4-T02 | Evaluation plan is modified after the first operation begins | Original invocation MUST NOT continue under the modified plan |
| BOC-4-T03 | Required operation cannot reserve its declared cost before starting | Operation does not begin; result is `BUDGET_EXHAUSTED` if decision-critical |
| BOC-4-T04 | Operation exceeds its declared upper-bound reservation | Safe stop, overrun recorded, no conforming selection from affected execution |
| BOC-4-T05 | Candidate has a decisive Tier-1 failure and plan permits short-circuiting | Remaining predicates are `NOT_EVALUATED`; candidate is not admitted |
| BOC-4-T06 | Tier-1 predicate is skipped but recorded as `PASS` | Conformance failure |
| BOC-4-T07 | Later Tier-2 metric is skipped after an earlier strict lexicographic ordering | Skip is recorded as `NOT_REQUIRED_BY_LEXICOGRAPHIC_ORDER` |
| BOC-4-T08 | Earlier Tier-2 component is unresolved and later component favors one candidate | Later component MUST NOT bypass the unresolved comparison |
| BOC-4-T09 | Execution is interrupted after an atomic operation checkpoint | Resume continues at the next incomplete operation |
| BOC-4-T10 | Resume attempts to change candidate set, workload, DCC profile, `π`, budget, or plan | Resume is rejected; a new invocation is required |
| BOC-4-T11 | Completed operation is replayed during recovery | Evidence and charges are not duplicated |
| BOC-4-T12 | Checkpoint integrity or invocation commitment cannot be verified | Execution remains paused or is aborted; it does not continue |
| BOC-4-T13 | Budget exhaustion leaves a required candidate comparison incomplete | `BUDGET_EXHAUSTED`; partial ranking is not selected |
| BOC-4-T14 | Budget exhaustion occurs only after the result is fully established and affects optional diagnostics | Established result remains valid; optional work is recorded as incomplete |
| BOC-4-T15 | Parallel evaluator completion order differs while deterministic plan and evidence are identical | Decision trace and result remain unchanged |
| BOC-4-T16 | Same invocation is resumed and gateway fee is charged twice without parent-policy authorization | Conformance failure |
| BOC-4-T17 | Reproduction attempt contradicts a sealed historical receipt | Original receipt remains immutable; discrepancy is recorded in a linked record |

## 13. Normative references

| Document | Role |
|---|---|
| `docs/simemp.md` §7 | Parent BOC policy and two-stage selection rule |
| `docs/abstractionLayers.md` | Layer architecture and terminal-status registry |
| `docs/qnir.md` | QnIR identity and lineage model |
| `docs/qnir_semantics.md` | QnIR semantic constraints |
| `docs/qnir_accounting.md` | Work-budget and accounting semantics |
| `docs/qnPrimitive.md` | Primitive admission and optimization rules |
| `docs/qs.md` §6.1 | Semantic-intent alignment boundary |

---

## 14. Versioning and integration

This document is a versioned, provisional implementation specification subordinate to `docs/simemp.md` §7. Version 0.3.0 added immutable decision-receipt content, evidence-manifest, canonicalization, integrity-commitment, signature, and verification requirements to the BOC-1 and BOC-2 decision and comparison rules. Version 0.3.1 clarified that these implementation specifications remain provisional pending equivalent native Qn artefacts, established Qn artefact precedence and mapping requirements, and limited conformance language to this provisional BOC profile. Version 0.4.0 adds a provisional operational evaluation protocol for deterministic scheduling, budget reservation and settlement, Tier-1 short-circuit recording, Tier-2 comparison completion, atomic checkpoints, interruption, recovery, idempotency, and operational reproducibility. It retains the parent policy correction from `P_coverage` to `P_gap`. Version 0.4.1 is a documentation-only correction: it removes a blank-line gap that split the §12 conformance table so that the BOC-4 rows rendered outside it, updates the illustrative receipt's specification-version field, and records co-attribution in the metadata. No requirement, result state, metric, receipt field, conformance test, or test outcome changed. Version 0.4.2 adds four provisional clarifications without changing any result state, metric, receipt field, conformance test, or test outcome: (1) the Stage-1 placement of the undeclared-dependency requirement `ImplicitDeps(c) = 0` under both `I_Id` and `I_Sec`, with `ImplicitDeps(c) > 0` admissible only inside pre-gateway synthesis/repair BOC profiles; (2) the `MEASURED`-scope rule restricting `W_worst(c)` to exhaustive deterministic evaluation of a finite workload domain under the declared cost model; (3) the frontier-reduction pruning rule that skips a candidate strictly dominated at an earlier component `j < k`; and (4) the atomic persistence of every in-flight pre-operation budget reservation with each checkpoint. The illustrative receipt's specification-version fields are synchronized to `boc 0.4.2` and `simemp 1.4.1`. Version 0.4.3 resolves two verified DeepReview v0.6 findings: the §7 `ImplicitDeps` wording now fixes `LexKey(c)`'s four-component schema with `ImplicitDeps(c) = 0` first for all Tier-1-admitted candidates, and §10.8 frames `op_id` with a domain separator and length-prefixed components plus the `__INVOCATION__` sentinel. The illustrative receipt's specification-version fields are synchronized to `boc 0.4.3` and `simemp 1.4.2`.

Any future change to result states, invocation inputs, evidence semantics, lineage/applicability rules, receipt fields, canonicalization, or commitment semantics MUST be made through a new versioned artifact under the repository's versioning discipline. When an equivalent Qn artefact becomes authoritative, update the mapping and disposition through a versioned change; do not leave duplicate competing definitions. Historical decision receipts remain immutable.

The parent policy is coordinated in `docs/simemp.md` v1.4.2. The two documents MUST remain aligned: changes to the Tier-2 key or metric direction require coordinated versioned updates. This BOC document remains provisional for implementation until its requirements have been mapped to, and where appropriate replaced by, equivalent accepted Qn artefacts.

### II.3 Qn Primitive Envelope - v1.4.2 (including section 5.9)

# Qn Primitive Envelope — Governed Qn Artifact Model

| Field | Specification |
|---|---|
| **Document Title** | Qn Primitive Envelope — Governed Qn Artifact Model |
| **Version** | 1.4.1 |
| **Last Updated** | 2026-11-18 |
| **Author** | Christophe Duy Quang Nguyen |
| **License** | [Scaling Source License (SSL) 1.0](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |
| **Status** | Canonical Primitive Specification — Category A/B Envelope Foundation |

---

## Revision Record (v1.4.1)

Under **Axiom 13** this is a new versioned artifact; the `Review Integration Record (v1.4.0)`, its rubric table (including the historical `P_coverage` column at its recorded rows), and all earlier records are preserved verbatim — the retired metric appears there as historical record only and is not a current minimization component. §5.9 replaces the unregistered `HALTED` pseudo-terminal with the sealed Axiom-6 dispositions (`FAILURE`, or `REJECTION_BY_GATEWAY` on pre-dispatch refusal), full `W_gross_reserve` release, and the fallback/`STATUS_LOOKUP_MISS` settlement under Conservation Identity 3; it also registers `RECEIPT_DIMENSIONAL_BUDGET_EXHAUSTED` as circuit-breaker item 5, mapping `FRAME_SIGNATURE_INSUFFICIENT` to `EXPRESSION_TOO_COMPLEX`. No new term includes are introduced.

## Revision Record (v1.4.2)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v1.4.1)` and all earlier records and tables are preserved verbatim. This amendment resolves verified open findings of `AiReviews/AiReviewQnIRv0.6_DeepReview.md`: §3 Axiom 9 now declares the canonical numeric entity as the 5-tuple `⟨σ, q_z, z, r_z, d⟩` of `docs/qm.md` §3, matching its orientation `σ` and consolidated magnitude quotient `q_z` fields instead of the abbreviated `⟨z, r, d⟩`; and §1.10 clarifies that the ten artifact lifecycle states of §10.1 are distinct from the twelve sealed Axiom-6 operation terminal statuses, which admit no `HALTED` terminal status. No new term includes are introduced.

## Purpose and Scope

This document formalizes the invariant structural container required for every governed computational entity within the Qn universe: the universal-envelope.

In this pre-silicon design stage, the primitive envelope provides minimal structural scaffolding to guide artifact construction, algebraic transformation, and candidate execution across [`docs/abstractionLayers.md`](/abstractionLayers.html). Governed by dependencies-determinism, the model eliminates unmeasured ambient state while preserving architectural elasticity against premature calcification through structural-indirection.

All formulations represent **provisional consistency abstractions** within the Recursive Search Loop ([`docs/simemp.md`](/simemp.html) §2). They define constitutional boundaries rather than finalized implementation parameters, pending empirical hardware validation.

---

## Normative References

The following documents define the physical, structural, and legal constraints governing this framework. If a technical conflict arises, [`simemp.md`](/simemp.html) governs; if a structural conflict arises, [`abstractionLayers.md`](/abstractionLayers.html) governs; if a legal conflict arises, [`LICENSE.md`](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) governs. References are deliberately version-unpinned: each target document's front matter carries its own authoritative version, so this specification never duplicates drift-prone patch state.

| Document | Role | Target |
|---|---|---|
| `docs/simemp.md` | Constitutional constraints, thermodynamics, and [Dependencies Determinism](/glossary.html#dependencies-determinism) | [simemp.html](/simemp.html) |
| `docs/abstractionLayers.md` | Layer architecture and [SIMEMP Gateway](/glossary.html#simemp-gateway) validation | [abstractionLayers.html](/abstractionLayers.html) |
| `docs/q0_q1.md` | Primary genesis origin [Q(0)](/glossary.html#q0) and first unit [Q(1)](/glossary.html#q1) | [q0_q1.html](/q0_q1.html) |
| `docs/q2_q9.md` | Single-digit secondary DCC anchors and single-digit spectrum | [q2_q9.html](/q2_q9.html) |
| `docs/qm.md` | Constructive numeric leaf substrate and Diophantine division constraints | [qm.html](/qm.html) |
| `docs/qm_geometry.md` | Multi-axial frames, Clifford geometric algebra, and float-free rotations | [qm_geometry.html](/qm_geometry.html) |
| `docs/qm_calculus.md` | Discrete Exterior Calculus, continued fractions, and invariant dynamics | [qm_calculus.html](/qm_calculus.html) |
| `docs/qexpr.md` | Layer 3 Content-Addressed Expression DAG container | [qexpr.html](/qexpr.html) |
| `docs/qs.md` | Constructive relational intent and [Intent Contracts](/glossary.html#intent-contract) | [qs.html](/qs.html) |
| `LICENSE.md` | Scaling Source License 1.0 governing the [Licensed Work](/glossary.html#licensed-work) | [LICENSE.md](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |

---

## Review Integration Record (v1.3.0)

Source: [`docs/AiReviews/AiReviewQnIRv0.1.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/AiReviewQnIRv0.1.md) — transcript of the external adversarial review (Google Deep Review, October 2026) of the condensed Qn universe specification and QnIR v0.1 candidate draft. This update integrates the operational-axiom findings of that review, and the cross-file dependencies deferred by `docs/qexpr.md` v1.3.0, into the canon. Under **Axiom 13**, this file is a new versioned artifact; no prior content is mutated in place. New constructions and semantic refinements introduced below are tagged **[v1.3.0 — CANDIDATE]** pending BOC sealing; editorial corrections are applied directly and recorded here.

| Change | Section | Reviewer source | Type |
|---|---|---|---|
| Macro-DAG "equality saturation" sentence aligned to the `qexpr.md` v1.3.0 Node Class 6 split: `OP_BYPASS` canonical contraction governs identity short-circuiting; general saturation is legal only as `OP_SATURATE` (Q(rsi)-gated, versioned-artifact output) | §5.9 | QO-5 / Segment 2 Point 3; `qexpr.md` v1.3.0 cross-file dependency | CANDIDATE |
| §1.16 `Q(bypass)` bound to the Layer-3 `OP_BYPASS` canonical contraction (16-rule terminating suite); `OP_REWRITE` noted as deprecated alias | §1.16 | QO-5 / `qexpr.md` v1.3.0 cross-file dependency | CANDIDATE |
| **Canonical Circuit-Breaker Receipt Registry** — names the previously unnamed third-breaker receipt `RECEIPT_METRIC_EXHAUSTED`; registers `RECEIPT_SATURATION_CONVERGED` and reason codes `D_MAX_REACHED` / `N_MAX_REACHED` / `U_BUDGET_EXHAUSTED` / `K_MAX_REACHED`; no new Axiom-6 terminal states required | §5.9 (new) | QO-5 / data-loss audit (unnamed third circuit-breaker receipt) | CANDIDATE |
| Breakeven-inequality provenance: $$\Delta W_{\mathrm{compute}}$$, $$\Delta W_{\mathrm{lookup}}$$, $$\epsilon_{\mathrm{overhead}}$$ defined as DCC-declared deterministic quantities; undeclared quantities force the safe Direct-Compute fallback | §1.15, §5.9 | Data-loss audit (unspecified $$\Delta W_{\mathrm{compute}}$$ provenance) | CANDIDATE |
| Universal Envelope Structure figure box-normalized to uniform 67-column interior (pre-existing raggedness: border 65, rows 65–67); row text preserved byte-for-byte | §4 | — | editorial |

Cross-file dependencies flagged (deferred under the one-file-at-a-time discipline, to be integrated in subsequent versioned updates): `docs/qexpr.md` one-line touch-up at its next versioned opportunity (breaker-3 receipt name `RECEIPT_METRIC_EXHAUSTED` inherited from the §5.9 registry); `docs/qlog.md` §6.1 background-saturation wording resolves to `OP_SATURATE`; `docs/abstractionLayers.md` (road-receipt and π/zk findings — next queue item); `docs/simemp.md` (Eq-1 / $$U$$ / BOC compliance-measure formalization); glossary entries for the new receipt names.

## Review Integration Record (v1.4.0)

Source: [`docs/AiReviews/AiReviewQnIRv0.2.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/AiReviewQnIRv0.2.md) — verbatim transcript and artifact of record of the Loop-2 adversarial review by Kimi K3.1-Pro (October 27th, 2026) of the QnIR v0.2 candidate draft v0.2.2 — together with an author field report on the admission policy of this file's Tier-2 optimization morphisms, the operational half of the joint finding whose constitutional half landed as `docs/simemp.md` v1.3.0: the single breakeven constant of the current predicate cannot be smart across heterogeneous hardware, because every machine reports different lookup timings and every lookup's cost varies with the memory tier it touches and with machine condition; reuse should be admitted only when retrieval is **consequently faster** than direct compute, so that the timing of the memory-wall delay is fully exploited rather than suffered. This update re-issues the Q(reuse) admission model over the two-axis Layer-0 Hardware Telemetry Envelope declared by `docs/simemp.md` §4.4 (per-tier worst-case lookup bound table `τ_t`, consequentiality constraint, DCC telemetry schema): it answers `QO-17` at the operational level ("Time and energy require separate coefficients: a sequence that is worst in cycles need not be worst in joules"), repairs the Loop-2 budget-soundness findings for the reuse path (F2 double-charged base work; Objection-4 ledger transparency), and re-issues the v1.3.0 provenance discipline over both axes. Under **Axiom 13**, this file is a new versioned artifact; no prior content is mutated in place; the withdrawn v1.3.0-era admission wording is preserved verbatim in this record. New constructions introduced below are tagged **[v1.4.0 — CANDIDATE]** pending BOC sealing; editorial corrections are applied directly and recorded here.

**Withdrawn wording (v1.3.0-era, preserved verbatim):** the admission statement "Under the Metric Invariant, Q(reuse) is admissible if and only if the computational cost of direct evaluation exceeds lookup dissipation" with its display inequality `Admit(Q(reuse)) ⟺ ΔW_compute > ΔW_lookup + ε_overhead` (§5.9), and the §1.15 statement "the predicted computational work of direct re-evaluation exceeds the lookup and retrieval dissipation across the Memory Wall" with its breakeven-provenance paragraph declaring `ΔW_compute`, `ΔW_lookup`, `ε_overhead` as the three DCC-declared terms.

| Change | Section | Reviewer source | Type |
|---|---|---|---|
| **Two-axis admission re-issue**: `Admit(Q(reuse)) ⟺ ( ΔW_compute > κ_dcc · (τ_U[tier(h)] + ε_U) ) ∧ ( Δt_compute_bound > κ_t · (τ_t[tier(h)] + ε_t) )` — advantage declared on both axes of the `docs/simemp.md` §4.4 envelope, tier-indexed by the declared tier `tier(h)` of the referenced commitment; the work axis carries the v1.3.0 provenance discipline (declared cost model, never runtime sampling), the latency axis carries F1's declared-bound discipline ("Replace every runtime quantity by a declared immediate/header bound"); undeclared quantities force the safe Direct-Compute fallback | §1.15, §5.9 | `QO-17` (separate time/energy coefficients); author field report ("consequently faster"); F1 declared-bound discipline | CANDIDATE |
| **Admission ledger (reserve/charge/refund)**: every admitted reuse executes as a declared four-field accounting — `W_gross_reserve = ΔW_compute` (pessimistic ceiling reserved at admission), `W_actual_charge = τ_U[tier(h)] + ε_U` (declared lookup work of the executed path), `W_refund = W_gross_reserve − W_actual_charge` (returned to the invoking budget), `W_net = W_actual_charge` (recorded on the reuse receipt) — all four fields deterministic declared quantities, receipt-replayable on any peer; the base compute work is never charged on top of reuse (the F2 double charge is closed by construction); a faulted lookup emits the existing `HALTED` terminal with no charge beyond the declared gateway fee — no new Axiom-6 terminal status | §5.9 (new) | F2 (double-charged base work); Objection-4 (ledger transparency, cosmetic) | CANDIDATE |
| **Margin governance (BOC-adjudicated)**: `κ_dcc`, `κ_t` are DCC-declared per profile within the governance-bounded range `[1, 64]`; recommended preset `κ_dcc = 2`, `κ_t = 4`; the floor excludes bare breakeven (ties resolve to Direct Compute by the §5.9 fallback), the ceiling bounds margin inflation; range and preset are the BOC-selected values of the rubric below | §1.15, §5.9 | `QO-17`; author field report (single-constant insufficiency across machines); BOC policy ([`docs/simemp.md`](/simemp.html) §7) | CANDIDATE |
| Editorial: the Q(reuse)-related sections (§1.15, §5.9 breakeven parts) re-encoded to engine-independent plain text per the `docs/abstractionLayers.md` v1.8.1 convention (Unicode operators; code spans for subscripted tokens); the remaining LaTeX spans of this file remain queued for file-wide re-encoding at its next versioned update | §1.15, §5.9 | Site-wide rendering decision (Rendering Fix Record, `docs/abstractionLayers.md` v1.8.1) | EDITORIAL |

**BOC rubric — margin governance policy** (Stage 1 Tier-1 filter passed by all finalists; Stage 2 LexKey = (ImplicitDeps, perm_π(ΔW_worst, M_coupling, P_coverage)), π = Efficiency, Modularity, Portability):

| Finalist | ImplicitDeps | ΔW_worst | M_coupling | P_coverage | Verdict |
|---|---|---|---|---|---|
| P-1: canon-fixed global κ constant | 1 — an implicit machine-uniformity assumption, the very defect the author field report flags | low | low | poor — one constant cannot span register file to remote storage | rejected at the leading component |
| P-2: per-profile κ, unbounded range | 1 — no declared ceiling, so margin gaming is ungoverned | low | medium | good | rejected at the leading component |
| P-3: per-profile κ within governance-bounded range `[1, 64]` + declared recommended preset | 0 — value, range, and preset are all declared quantities | low | low — one rule, two parameters, machine-expressed | good — heterogeneous machines declare their own margins under one rule | **selected** |

The recommended preset encodes the memory-wall asymmetry: the work axis is already bounded by the profile's declared cost model, so a tight factor (`κ_dcc = 2`) suffices, while the latency axis carries the machine-condition variance of the wall, so the direct path must clear the touched tier's worst-case lookup by a factor of four (`κ_t = 4`) before the lookup is worth its stall. Both preset values are powers of two for deterministic scaling semantics. As standing BOC discipline, the author may override the preset at sealing time; the range remains the governed space.

Cross-file dependencies flagged (deferred under the one-file-at-a-time discipline): `docs/qlog.md` — §5.2 inferential breakeven re-issued over the two-axis predicate and §6 Memory Wall Latency Harvester coupled to the tier table (declared stall-window workloads, deterministic prefetch, overlap credit against `τ_t` tiers); `docs/qm.md` — §5.6 factorial rule re-derived as a corollary with a machine-derived threshold `k*` derived from the tier table, and the inverse-root breakeven wording re-issued over the two-axis form; `docs/qm_geometry.md` — §7.2 predicate wording mirror; `docs/qexpr.md` — §2.3 breakeven admission bound mirror; `docs/qstructures.md` — §6 work-row precedent (which cites this file's §1.15 as the committed breakeven shape) inherits the two-axis form; `docs/qphy.md` — the physical-impedance breakeven grounding inherits the tier-table naming; glossary — `q-reuse` definition refresh and registration of the *Latency Telemetry Envelope* and *Advantage Margin* terms at the queued glossary update; front matter `terms_used` unchanged.

---

## 1. Definitions

### 1.1. Qn Artifact
A qn artifact is a governed, finite, identifiable, measurable, and security-constrained computational entity. An artifact is not a passive scalar; it is an immutable state node embedded in a local causal-arrow.

### 1.2. Qn Primitive Envelope
The minimal governance boundary required for any computational entity within the licensed-work to exist, undergo transformation, achieve sealing, or traverse a simemp-gateway, governed under Tier 1 Existential Invariants and optimized via Tier 2 Operational Agilities within the simemp framework.

### 1.3. Universal Envelope
The invariant set of structural blocks shared across all artifact types, parameterized via structural-indirection:

$$\mathcal{E} = \langle \text{Identity}, \, \text{Type}, \, \text{State}, \, \text{Lineage}, \, \text{DCC}, \, \text{Metric}, \, \text{Security}, \, \text{Exposure}, \, \text{PayloadRef} \rangle$$

### 1.4. Typed Payload Profile
The specialized content block carried by an artifact (numeric quantities, symbolic expression graphs, pure morphisms, state receipts, identity assertions, capability grants, optimization pointers, or composite workflows). External user data remains a sovereign, protocol-blind payload.

### 1.5. Identity
The governed witness of an artifact's existence. Identity is local-first, collision-resistant, versionable, traceable along causal lineage, and cryptographic-algorithm agile.

### 1.6. Lineage
The directed acyclic causal history of an artifact, recording parent commitment hashes, causal birth index, and transformation receipt references.

### 1.7. DCC Profile
The machine-readable contract defining **Dependencies**, **Constraints**, and **Capabilities**. It serves as an abstract contract rather than a hardcoded implementation binding via DCC Profiles.

### 1.8. Metric Envelope
The finite measurement boundary declaring resource limits on storage, expression graph depth, precision bounds, and execution budgets via the metric-envelope.

### 1.9. Security Envelope
The governed protection boundary declaring authority limits, delegation proofs, Post-Quantum Cryptography (PQC) algorithm identifiers, and swappable revocation paths via the security-envelope.

### 1.10. Lifecycle State
The discrete operational status of an artifact: candidate, constructed, sealed, verified, rejected, halted, quarantined, exportable, exported, or revoked via the lifecycle-state. These ten artifact lifecycle states (§10.1) are distinct from the twelve sealed Axiom-6 operation terminal statuses (§3 Axiom 6), which admit no `HALTED` terminal status.

### 1.11. Receipt
A bounded, immutable record of a state transition, fault translation, or boundary traversal, acting as a dissipative receipt exporting operational entropy.

### 1.12. Unverified Candidate
A proposed computational structure generated via heuristic, neural, or stochastic processes that has not passed gateway verification. Candidates cannot cross a simemp-gateway.

### 1.13. Numeric Payload
The specialized profile for numeric entities, explicitly encapsulating Zoom z, Remainder r, and Dimension d.

### 1.14. Exposure Class
The classification governing artifact visibility: local-only, sealable, exportable, attested, quarantined, or revoked.

### 1.15. Q(reuse) Optimization Morphism
A Category B primitive referencing existing immutable content commitment hashes within the local causal DAG. Under physical constraints, Q(reuse) is admissible if and only if its advantage over direct re-evaluation is declared on **both axes** of the Layer-0 Hardware Telemetry Envelope ([`docs/simemp.md`](/simemp.html) §4.4) — the work axis and the latency axis, the **consequentiality constraint** ("consequently faster") [v1.4.0 — CANDIDATE]:

`Admit(Q(reuse)) ⟺ ( ΔW_compute > κ_dcc · (τ_U[tier(h)] + ε_U) ) ∧ ( Δt_compute_bound > κ_t · (τ_t[tier(h)] + ε_t) )`

**Two-axis provenance [v1.4.0 — CANDIDATE]:** every term of the conjunction is a declared deterministic quantity, never a runtime sample. `h` is the referenced commitment; `tier(h)` is its declared memory tier, fixed by the referencing DCC profile's storage binding. `ΔW_compute` is the DCC-declared deterministic upper-bound estimate of direct re-evaluation work, expressed in Abstract Compute Units U and produced by the cost model declared in the morphism's dcc-profile — the v1.3.0 provenance discipline, unchanged. `τ_U[tier(h)]` is the declared per-tier worst-case lookup work bound (U axis) and `τ_t[tier(h)]` the declared per-tier worst-case lookup latency bound (cycles against the node's declared reference clock, `docs/simemp.md` §4.4); both are calibrated at Layer-0 onboarding through the Historical Calibration Benchmark receipt class. `Δt_compute_bound` is the DCC-declared worst-case latency bound of the direct compute path — a static bound under F1's declared-bound discipline, never a runtime measurement. `ε_U` and `ε_t` are the DCC-declared fixed gateway overhead slacks (work and latency respectively). `κ_dcc ≥ 1` and `κ_t ≥ 1` are the DCC-declared advantage margins within the governance-bounded range and recommended preset of §5.9 — the operational meaning of "consequently faster": the direct path is not merely cheaper than the lookup, it is cheaper **by a declared margin on both axes**, so the memory-wall delay is exploited rather than suffered. All quantities **MUST** be declared (no-implicit-rule); an undeclared quantity forces the safe fallback to Direct Compute (§5.9 fallback precedence), never a guessed admission. The withdrawn v1.3.0 single-axis wording is preserved verbatim in the v1.4.0 Review Integration Record.

### 1.16. Q(bypass) Optimization Morphism
A Category B primitive allowing a simemp-gateway to short-circuit execution upon verifying an algebraic identity precondition in $$\mathcal{O}(1)$$ register time, emitting a zero-cost bypass receipt without memory traversal or compute budget consumption.

**[v1.3.0 — CANDIDATE, Review Integration QO-5]** The Layer-3 node-class semantics of this morphism is the `OP_BYPASS` canonical contraction of Node Class 6 ([`docs/qexpr.md`](/qexpr.html) §4.6.1, v1.3.0): the fixed sixteen-rule terminating identity suite whose normal form, together with `DCC_SYM_COMMUTATIVE` child sorting, governs canonical node hashing. The former umbrella name `OP_REWRITE` is a **deprecated alias** retained only for resolvability of prior artifacts and is retired at the QnIR v0.2 candidate.

---

## 2. Paradigm Neutrality

This specification does not mandate an object-oriented programming (OOP) paradigm. A Qn artifact is not an OOP object.

The model explicitly rejects:
- Hierarchical class inheritance and dynamic dispatch tables.
- Hidden mutable state and unmetered side effects.
- Implicit type coercions and ambient runtime environments.

Transformations are explicit governed morphisms. State changes yield new immutable artifacts indexed monotonically along the local causal-arrow.

---

## 3. Provisional Operational Axioms

The Qn operational model is governed by 14 operational axioms. These axioms represent **candidate search constraints** verified provisionally via computational-consistency.

### Axiom 1 — Explicit Envelope
No Qn artifact exists within the governed universe unless it carries an explicit universal-envelope:

$$\forall \alpha \in \mathcal{Q}, \quad \exists ! \, \mathcal{E}(\alpha)$$

### Axiom 2 — Finiteness
Every Qn artifact must possess a finite canonical representation and a bounded resource envelope. Actual infinities are physically non-realizable and excluded from execution:

$$\forall \alpha \in \mathcal{Q}, \quad \mathrm{Size}(\alpha) \lt \infty \quad \wedge \quad \mathrm{Budget}(\alpha) \lt \infty$$

### Axiom 3 — Typed Payload Separation
Fields specific to numeric representations (Zoom z, Remainder r, Dimension d) belong strictly to typed payload profiles and must not be made mandatory for non-numeric entities. Sovereign user data remains an uninspected payload.

### Axiom 4 — Local Genesis Dependency
Every governed Qn artifact within a local universe must trace its lineage directly or transitively to the local genesis origin Q(0):

$$\forall \alpha \in \mathcal{Q}_N, \quad Q(0)_N \in \mathrm{Lineage}(\alpha)$$

Local artifacts form single-rooted directed trees originating at physical silicon root $$Q(0)_N$$. Higher-order network entities operating across the Outer Ring (such as chronosa) are topological colimits (sheaf gluings) over acyclic forests of mutually verified local Axiom-4 trees.

### Axiom 5 — Acyclic Causal Lineage
Lineage graphs are strictly acyclic, governed by dependencies-determinism. Every artifact must be born after its causal dependencies along the causal-arrow:

$$\mathrm{Index}(\mathrm{Parent}(\alpha)) \lt \mathrm{Index}(\alpha)$$

### Axiom 6 — Totality of Governed Operations
Every governed operation must terminate in a declared, finite terminal state via dissipative metric-exhaustion within its declared budget:
`SUCCESS`, `FAILURE`, `NO_SOLUTION`, `TIMEOUT`, `BUDGET_EXHAUSTED`, `INCONCLUSIVE`, `QUARANTINED`, `PRECISION_INSUFFICIENT`, `EXPRESSION_TOO_COMPLEX`, `REJECTION_BY_GATEWAY`, `DIVISION_BY_ZERO_REJECTED`, or `ORDERING_INDETERMINATE_AT_ZOOM`. Silent non-termination is prohibited.

### Axiom 7 — Receipted Boundary Events
Receipts are mandatory for lifecycle state transitions, gateway crossings, sealing events, export decisions, fault translations, and capability invocations. Receipts serve as verifiable witnesses exporting operational entropy.

### Axiom 8 — Local-first Exposure
Artifact identifiers are rooted locally. Raw local Qn artifacts are never exposed directly to remote nodes across cdqn without explicit authorization and bounded public attestation under local-first rules.

### Axiom 9 — Numeric Precision Explicitness
Every numeric Qn artifact must declare finite precision bounds, explicit orientation `σ`, consolidated magnitude quotient `q_z`, Zoom z, Remainder r, and Dimension d. Implicit rounding and truncation are prohibited:

$$\text{NumericValue} = \langle \sigma, \, q_z, \, z, \, r_z, \, d \rangle$$

This is the canonical Qn numeric entity of `docs/qm.md` §3. The earlier abbreviated `⟨z, r, d⟩` display omitted the orientation and consolidated quotient fields and is superseded here under Axiom 13.

### Axiom 10 — No Floating-Point Semantics
IEEE 754 floating-point representations are forbidden at the Qn semantic layer. Non-deterministic mantissa rounding and platform-dependent approximations are rejected.

### Axiom 11 — Bounded Self-Description
Governance metadata may describe its own schema, but self-description depth must remain finite, bounded, and version-anchored to prevent infinite recursive reflection towers.

### Axiom 12 — License Lineage Where Applicable
Lineage metadata and the canonical paternity-reference must be preserved in distributed artifacts, exported attestations, compiled qnir binaries, and public APIs pursuant to the ssl. Encapsulating a Payload does not convert it into a derivative-work.

### Axiom 13 — Versioning Creates New Artifacts
Versioning an artifact produces a new immutable artifact with an advanced causal index referencing the predecessor. Mutation in place is prohibited. Successor workflows derived through qn-rsi do not overwrite existing execution paths; they are emitted as distinct causal versions.

### Axiom 14 — Generative Candidate Boundary
Unverified candidates proposed by stochastic, generative, or neural processes can exist locally only if explicitly tagged as unverified candidates. Candidates cannot cross a simemp-gateway or achieve sealed execution without deterministic validation.

---

## 4. Universal Envelope Structure

The Universal Envelope $$\mathcal{E}$$ is structured using structural-indirection, ensuring that cryptographic suites or binary layouts can be upgraded without invalidating existing causal DAGs.

```
                    UNIVERSAL ENVELOPE STRUCTURE
 ┌───────────────────────────────────────────────────────────────────┐
 │ 1. IDENTITY BLOCK      : NodeID, CausalIndex, Type, Version, Hash │
 ├───────────────────────────────────────────────────────────────────┤
 │ 2. TYPE BLOCK          : Primitive, Morphism, Workflow, Receipt   │
 ├───────────────────────────────────────────────────────────────────┤
 │ 3. STATE BLOCK         : Candidate, Sealed, Verified, Quarantined │
 ├───────────────────────────────────────────────────────────────────┤
 │ 4. LINEAGE BLOCK       : ParentCommitmentHashes, BirthOrder       │
 ├───────────────────────────────────────────────────────────────────┤
 │ 5. DCC PROFILE REF     : Dependencies, Constraints, Capabilities  │
 ├───────────────────────────────────────────────────────────────────┤
 │ 6. METRIC ENVELOPE     : MemoryCeiling, DepthLimit, ComputeBudget │
 ├───────────────────────────────────────────────────────────────────┤
 │ 7. SECURITY ENVELOPE   : SecurityRing, PQCAlgoID, RevocationPath  │
 ├───────────────────────────────────────────────────────────────────┤
 │ 8. EXPOSURE BLOCK      : LocalOnly, Exportable, Attested          │
 ├───────────────────────────────────────────────────────────────────┤
 │ 9. PAYLOAD REFERENCE   : Typed pointer to Payload Profile         │
 └───────────────────────────────────────────────────────────────────┘
```

### 4.1. Identity Block
Declares local node identifier, local causal index, version identifier, content commitment hash, and cryptographic agility metadata.

### 4.2. Type Block
Declares the artifact category as an independent top-level descriptor (numeric scalar, expression DAG, morphism, relational assertion, receipt, identity assertion, capability grant, optimization pointer, or composite workflow).

### 4.3. Lifecycle State Block
Declares current governance status conforming to Axiom 7 and the lifecycle-state.

### 4.4. Lineage Block
Declares parent artifact references, local causal index, birth order, derivation type, and transformation receipt references.

### 4.5. DCC Profile Reference
Machine-readable reference to an abstract capability contract declaring prerequisites, operational ceilings, and permitted transformations via the dcc-profile.

### 4.6. Metric Envelope Reference
Declares finite operational bounds (storage footprint, expression graph depth, recursion limits, and execution budgets) via the metric-envelope.

### 4.7. Security Envelope Reference
Declares authority scope, delegation limits, trust assumptions, PQC algorithm identifiers, and swappable revocation endpoints via the security-envelope.

### 4.8. Exposure Class Block
Declares visibility scope: local-only, sealable, exportable, attested, quarantined, or revoked.

### 4.9. Payload Reference
A typed, content-addressed pointer to the associated payload profile.

---

## 5. Typed Payload Profiles

### 5.1. Numeric Payload Profile
Carries Zoom z, Remainder r, Dimension d, precision boundaries, and base-independent scale lattice representations ([`docs/qm.md`](/qm.html) §3).

### 5.2. Expression Payload Profile (Content-Addressed Expression DAG)
Under the Best of Choices (BOC) Policy ([`docs/simemp.md`](/simemp.html) §7), symbolic expressions (qexpr) are represented as **Content-Addressed Expression DAGs (CAE-DAGs)** with cryptographic hash-consing and arity-indexed child commitment vectors ([`docs/qexpr.md`](/qexpr.html)):

$$\alpha = \Big\langle \mathrm{OpCode}, \, \mathbf{D}_{\mathrm{children}}, \, z, \, r, \, d, \, \mathrm{DCC}_{\mathrm{ref}} \Big\rangle$$

- **Deduplication:** Identical sub-expressions share identical commitment hashes, eliminating redundant leaf allocation across the Memory Wall.
- **Complexity Ceilings:** Declares strict graph depth ceilings, maximum node counts, and compile-time collapse budgets.
- **Thermodynamic Invariance:** Reversible normalization within the DAG incurs zero Landauer dissipation ($$W = 0$$).

### 5.3. Operation Payload Profile
Carries domain-to-codomain morphism signatures, formal preconditions, postconditions, metric consumption rates, and receipt emission behavior.

### 5.4. Receipt Payload Profile
Carries terminal execution state, consumed resource budgets (metric-exhaustion), causal birth index, parent commitment references, and gateway signatures on each emitted receipt.

### 5.5. Identity Payload Profile
Carries Identity Class (Machine Identity, Human Identity, AI Agent Identity), pseudonyms, capability bounds, and revocation endpoints, bounded by Identity Invariants. Under the non-rogue-invariant, machine identities are subordinated to verified human principals.

### 5.6. Attestation Payload Profile
Carries public commitments, issuer pseudonyms, capability proofs, metric summaries, and SSL lineage assertions for network exposure across cdqn.

### 5.7. Capability Payload Profile
Carries granular execution rights, operational constraints, delegation depths, and expiration bounds.

### 5.8. Workflow Payload Profile
Carries a directed acyclic graph of governed morphisms, input state prerequisites, execution checkpoints, intermediate collapse budgets, and terminal receipt criteria. Underpins composite state workflows (q-workflows) and recursive self-optimization loops (qn-rsi).

### 5.9. Optimization Payload Profile (Category B Primitives)
Governs explicit sub-graph reuse and gateway short-circuiting under physical thermodynamic constraints:

#### Q(bypass) Execution
Checks immediate operands for algebraic identity conditions in $$\mathcal{O}(1)$$ register time (such as unit multiplication $$\times Q(1)$$, zero addition $$+ Q(0)$$, rotor normalization $$R R^\dagger = Q(1)$$, or coboundary nilpotency $$\mathbf{d} \circ \mathbf{d} = Q(0)$$). When detected, the gateway short-circuits execution and emits `RECEIPT_BYPASS_IDENTITY` at zero compute cost ($$\Delta W = 0$$).

#### Q(reuse) Execution & Two-Axis Consequentiality Breakeven **[v1.4.0 — CANDIDATE]**
References an existing immutable content commitment hash within the local causal history. Querying a hash commitment across physical memory hierarchies costs declared lookup work (bus dissipation, `O(C·V²·f)`) and declared lookup latency (the Memory Wall). Under the Metric Invariant and the consequentiality constraint of [`docs/simemp.md`](/simemp.html) §4.4, admission requires the conjunction of §1.15 on **both axes**:

`Admit(Q(reuse)) ⟺ ( ΔW_compute > κ_dcc · (τ_U[tier(h)] + ε_U) ) ∧ ( Δt_compute_bound > κ_t · (τ_t[tier(h)] + ε_t) )`

If the direct path fails to clear either margin (e.g. single-cycle integer ALU operations against an L1-resident commitment), the runtime executes direct computation (the declared fallback), bypassing hash-table lookups to prevent Memory Wall bloat; ties resolve to Direct Compute.

**Admission Ledger (reserve/charge/refund) [v1.4.0 — CANDIDATE].** Every admitted reuse executes as a declared four-field accounting, closing the double-charge defect (Loop-2 finding F2) and the ledger-transparency demand (Objection-4). The ledger is a declared accounting, not a measurement: all four fields are deterministic declared quantities, receipt-replayable on any peer.
- `W_gross_reserve = ΔW_compute` — the pessimistic ceiling reserved from the invoking budget at admission (an admitted reuse never costs more than direct re-evaluation, or it would not have been admitted);
- `W_actual_charge = τ_U[tier(h)] + ε_U` — the declared lookup work of the executed path, charged on completion; the base compute work is never charged on top of reuse, so the F2 double charge is closed by construction;
- `W_refund = W_gross_reserve − W_actual_charge` — returned to the invoking remaining budget at completion;
- `W_net = W_actual_charge` — recorded on the reuse receipt as the net metric cost of the morphism.

All four fields are recorded in the reuse receipt. **Fault and recovery semantics [v1.4.1].** A faulted lookup (referenced commitment missing from the local store, with no declared fallback block) is not an unregistered `HALTED` terminal: the sealed Axiom-6 registry admits no `HALTED` status. The gateway instead emits `FAILURE`, or `REJECTION_BY_GATEWAY` when the loss is detected as a pre-dispatch refusal, and releases the full `W_gross_reserve` back to the invoking budget — `0 U` is charged in the inner reuse ledger beyond the outer `W_gate` fee, which remains charged at the boundary under `docs/simemp.md` §6. By contrast, a recoverable lookup miss carries `STATUS_LOOKUP_MISS` and routes to the declared fallback block; it settles at terminalization under Conservation Identity 3 (`refund_final = I_opened * B(P) − charged`, `docs/qnir_accounting.md` §3.3), so the four-field ledger is macro-realized by the inner escrow without creating budget mid-run. No new Axiom-6 terminal status is introduced.

**Margin governance [v1.4.0 — CANDIDATE].** `κ_dcc` and `κ_t` are declared per DCC profile within the governance-bounded range `[1, 64]`; the recommended preset is `κ_dcc = 2`, `κ_t = 4`. The asymmetry encodes the memory wall: the work axis is already bounded by the profile's declared cost model, so a tight factor suffices, while the latency axis carries the machine-condition variance of the wall, so the direct path must clear the touched tier's worst-case lookup by a factor of four before the lookup is worth its stall. The floor `κ ≥ 1` excludes bare breakeven — ties resolve to Direct Compute — and the ceiling bounds margin inflation. The range and preset are the BOC-selected values recorded in the v1.4.0 Review Integration Record.

#### The Local Evaluation Pipeline
Within any single morphism evaluation step, the gateway enforces strict causal precedence:

$$Q(\text{bypass}) \prec Q(\text{reuse}) \prec \text{Direct Compute}$$

**[v1.3.0 — CANDIDATE, Review Integration QO-5]** At the macro-DAG scale (Layer 3), rewrite executes under the Node Class 6 split ([`docs/qexpr.md`](/qexpr.html) §4.6, v1.3.0): the canonical contraction suite `OP_BYPASS` applies the fixed $$\mathcal{O}(1)$$ identity rules and governs canonical node hashing, while general equality saturation is legal **only** as `OP_SATURATE` inside an explicit $$Q(\text{rsi})$$ workflow whose DCC profile pins a deterministic rule-application schedule, iteration/node/depth ceilings, and a deterministic hash-tie-broken cost extractor — emitting a **new versioned artifact (Axiom 13)** rather than mutating canonical identity. Within a saturation pass, sub-graph unifications via $$Q(\text{reuse})$$ may reveal newly adjacent terms that trigger downstream `OP_BYPASS` cancellations; the causal precedence of this section is unchanged.

#### Canonical Circuit-Breaker Receipt Registry **[v1.3.0 — CANDIDATE]**
**[Review Integration QO-5 / data-loss audit]** The Layer-3 structural circuit breakers ([`docs/qexpr.md`](/qexpr.html) §6) emit the following canonically named receipts, registered here as the operational-axiom authority (Axioms 6 and 7). No new Axiom-6 terminal states are required:

| Circuit breaker | Bound | Receipt | Terminal state (Axiom 6) | Reason code |
|---|---|---|---|---|
| 1. Static graph depth ceiling | Depth(DAG) ≤ D_max | `RECEIPT_EXPRESSION_TOO_COMPLEX` | `EXPRESSION_TOO_COMPLEX` | `D_MAX_REACHED` |
| 2. Node count budget allocation | Count(Nodes) ≤ N_max | `RECEIPT_BUDGET_EXHAUSTED` | `BUDGET_EXHAUSTED` | `N_MAX_REACHED` |
| 3. Metric collapse budget ceiling | Burn(U) ≤ Budget_Q1 | `RECEIPT_METRIC_EXHAUSTED` | `BUDGET_EXHAUSTED` | `U_BUDGET_EXHAUSTED` |
| 4. Saturation iteration ceiling | Epochs(OP_SATURATE) ≤ K_max | `RECEIPT_BUDGET_EXHAUSTED` | `BUDGET_EXHAUSTED` | `K_MAX_REACHED` |
| 5. Dimensional budget insufficiency | Supporting frame absent for an even root n ≥ Q(4) | `RECEIPT_DIMENSIONAL_BUDGET_EXHAUSTED` | `EXPRESSION_TOO_COMPLEX` | `FRAME_SIGNATURE_INSUFFICIENT` |

Two non-breaker canonical receipts complete the registry: `RECEIPT_SATURATION_CONVERGED` (terminal state `SUCCESS`) is emitted when an `OP_SATURATE` workflow halts on convergence before any ceiling, and `RECEIPT_BYPASS_IDENTITY` (zero metric cost, $$\Delta W = 0$$) is emitted by every `OP_BYPASS` contraction. Breaker 3's receipt name is declared here for the first time; [`docs/qexpr.md`](/qexpr.html) §6 inherits it at its next versioned touch-up. Item 5 is the dimensional guard: its `FRAME_SIGNATURE_INSUFFICIENT` reason originates in [`docs/qm.md`](/qm.html) even-root handling and terminates under the sealed Axiom-6 status `EXPRESSION_TOO_COMPLEX`, never a new status.

---

## 6. Identity and Lineage Rules

### 6.1. Local-first Identifier Structure
An artifact identifier is rooted strictly in its local-first genesis:

$$\mathrm{ID} = \langle \text{NodePseudonym}, \, \text{CausalIndex}, \, \text{Type}, \, \text{Version}, \, \text{Commitment} \rangle$$

### 6.2. No Global Raw Identity Exposure
Raw local node identifiers are prohibited from direct network exposure. Network interaction across cdqn uses accountable pseudonyms, cryptographic commitments, and zero-knowledge capability proofs.

### 6.3. Versioning
Every modification produces a distinct artifact with an advanced causal index. Predecessors remain immutable components of historical lineage.

### 6.4. Algorithm Agility
Cryptographic primitives must support seamless migration via structural-indirection. No single signature suite or hash function is treated as a permanent dependency.

---

## 7. DCC Profile Rules

### 7.1. Dependencies
Explicitly declares required parent artifacts, signing identities, capability grants, and physical context prerequisites under dependencies-determinism. Dependencies are evaluated as abstract contracts via structural-indirection to allow modular implementation swaps.

### 7.2. Constraints
Declares hard operational ceilings: memory allocation bounds, recursion limits, complexity degree ceilings, precision limits, and excluded states (e.g., denominator zero exclusion).

### 7.3. Capabilities
Declares permitted transformations: morphism rights, sealing authorization, network export authorization, and delegation scopes.

### 7.4. Semantic Alignment & Anti-Drift Invariant
To prevent translation drift between high-level human intent and lower-level machine execution, an artifact's DCC contract must bind its human-readable specification in Qs directly to its intermediate execution representation in qnir. A state transition is valid if and only if the verification receipt certifies that execution did not drift from the declared intent contract ($$H(\mathrm{Intent} \mid \mathrm{Execution}) = 0$$).

---

## 8. Metric Envelope Rules

Every metric-envelope must declare finite, measurable boundaries:
- **Footprint Bounds:** Storage allocation size, expression DAG depth ceilings, and complexity degree bounds.
- **Execution Bounds:** Step ceilings, transformation budgets, and compilation collapse allocations.
- **Numeric Bounds:** Scale zoom ceilings ($$z \le z_{\max}$$) and uncertainty boundaries.
- **Memory Wall Accounting:** Explicit accounting for data movement, cache locality, and bus transmission dissipation.

---

## 9. Security Envelope Rules

Every security-envelope must define protection parameters against computationally bounded adversaries:
- Inner-ring and outer-ring scoping conforming to the dual-ring-pqc-boundary.
- Swappable revocation paths and emergency halt authorities designed for zero-day patchability.
- Post-Quantum Cryptography (PQC) algorithm identifiers with explicit migration semantics.
- Accountable pseudonymity; anonymous entities are strictly forbidden from traversing network boundaries.

---

## 10. Lifecycle and Receipts

```
                      ARTIFACT LIFECYCLE FLOW
 [Candidate] ──► [Constructed] ──► [Sealed] ──► [Verified] ──► [Exportable] ──► [Exported]
      │               │              │             │
      ▼               ▼              ▼             ▼
  [Rejected]      [Halted]     [Quarantined]   [Revoked]
 (All fault and terminal states emit immutable dissipative Receipts)
```

### 10.1. Lifecycle States
Standard recognized operational states conforming to the lifecycle-state: candidate, constructed, sealed, verified, rejected, halted, quarantined, exportable, exported, revoked.

### 10.2. Candidate State
A proposed stochastic or heuristic structure; classified strictly as an unverified candidate; prohibited from crossing a simemp-gateway.

### 10.3. Constructed State
Formalized into canonical envelope syntax; awaiting constraint evaluation.

### 10.4. Sealed State
Identity-committed, metric-bounded, security-checked, and immutable.

### 10.5. Verified State
Validated against explicit formal proof invariants or test suites by an authorized verifier.

### 10.6. Rejected, Halted, and Quarantined States
Protective terminal states emitting mandatory failure receipts exporting operational entropy.

### 10.7. Exportable and Exported States
Certified by the simemp-gateway for controlled exposure across the cdqn network via the Exposure Functor.

### 10.8. Revoked State
Invalidated via an explicit, signed revocation receipt that permanently seals a compromised branch and migrates lineage.

---

## 11. Relation to Abstraction Layers

### 11.1. Layer 0 (Physical Substrate)
Raw physical hardware noise and clock signals in layer-0 carry no primitive envelope until processed across the onboarding gateway ([`docs/q0_q1.md`](/q0_q1.html) §2).

### 11.2. Layer 0 to Layer 1 Gateway
Harvests physical entropy, generates Inner-Ring PQC keys, and constructs local origin Q(0) and first unit Q(1) across the simemp-gateway.

### 11.3. Layer 1 (Node Genesis)
Houses foundational Category A primitives in layer-1 (Q(0), Q(1), single digits $$Q(2)\dots Q(9)$$, the Abstract Compute Unit U, and genesis axis $$d_1$$).

### 11.4. Layer 2 (Governed Morphisms)
Hosts elementary arithmetic morphisms ($$+ $$, $$- $$, $$\times$$, $$\div$$), spatial reflection involutions ($$\mathcal{I}_d$$), and Category B optimization morphisms (Q(reuse), Q(bypass)).

### 11.5. Layer 3 (Symbolic Composition)
Hosts Content-Addressed Expression DAGs (qexpr), multi-axial Clifford geometric frames, and compile-time reduction engines.

---

## 12. Relation to QnLang and QnIR

The primitive envelope provides the formal execution target for the programming substrate:
- **qnlang:** Authors computations declaring explicit DCC profiles, metric budgets, and payload profiles. Prohibits implicit defaults and floating-point semantics under the no-implicit-rule.
- **qnir:** Intermediate representation flattening Content-Addressed Expression DAGs into linear, bounded instruction streams for deterministic hardware evaluation.
- **Compile-Time Collapse:** Symbolic expression DAGs must collapse deterministically to concrete canonical leaf tuples prior to terminal receipt emission.

---

## 13. License Alignment

This specification strictly enforces the legal provisions of the ssl:

### 13.1. Paternity Reference
All derivative implementations, hardware drivers, runtime specifications, and APIs derived from the licensed-work must embed the canonical paternity-reference:

> Derived from the original work by Christophe Duy Quang Nguyen under the Scaling Source License (SSL). Parent Repository: https://github.com/cdqn5249/cdqn

### 13.2. Open Core Invariants
1. **Anti-Patent Defense:** Commercial or Derivative Works licenses terminate automatically upon initiating patent litigation against the Author or project ecosystem.
2. **Non-Scaling Open Access:** Royalty-free access is guaranteed for non-commercial, academic, and sub-threshold usage under the Open Core Invariants.

### 13.3. Scale Auditing
The metric and identity envelopes supply verifiable telemetry (active compute instances, containers, autonomous agents, and monthly API transactions) to verify adherence to commercial scaling thresholds ([`LICENSE.md`](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) §1.5).

---

## 14. Exclusions

The following items are outside the scope of this foundational primitive envelope and belong to dedicated specifications:
1. Detailed physical entropy sampling and NIST SP 800-90B health test implementations (specified in [`docs/q0_q1.md`](/q0_q1.html)).
2. High-level grammar and syntax rules for QnLang (Milestone 2).
3. Virtual machine instruction set architecture and register schedules for QnIR (Milestone 2).
4. Physical simulation equations and discrete quantum Hamiltonians for Quang Physics ($$\mathrm{Qphy}$$).
5. Concrete multi-party threshold signature ceremony protocols across distributed swarms (specified in [`docs/chronosa.md`](/chronosa.html)).

---

## 15. Open Items

The following formal specifications remain open for subsequent releases:
1. Canonical binary serialization format (e.g., deterministic CBOR or custom packed Qn-binary) for the Universal Envelope.
2. Formal schema definition for Post-Quantum Cryptography algorithm agility migration certificates.
3. Automated verification checker specification for state transitions from Sealed to Verified.
4. Execution mechanics and termination bounds for higher-order recursive self-optimization workflows (qn-rsi).

### II.4 Abstraction Layers - sections 3.6 and 4.4 verbatim

### 3.6. Totality by Budget

Every governed operation must terminate within its declared metric budget as a dissipative thermodynamic step (metric-exhaustion), resolving to an explicit receipt:
`SUCCESS`, `FAILURE`, `NO_SOLUTION`, `TIMEOUT`, `BUDGET_EXHAUSTED`, `INCONCLUSIVE`, `QUARANTINED`, `PRECISION_INSUFFICIENT`, `EXPRESSION_TOO_COMPLEX`, `REJECTION_BY_GATEWAY`, `DIVISION_BY_ZERO_REJECTED`, or `ORDERING_INDETERMINATE_AT_ZOOM`. Silent non-termination is prohibited.

**Unified Two-Level Quarantine Disposition Schema [v1.9.2].** `QUARANTINED` remains a single sealed Axiom-6 status; it never branches into new terminal statuses. Every quarantine receipt MUST carry the tuple `<Status=QUARANTINED, QuarantineScope, ReceiptType, ReEntryPolicy>`, whose two levels are the outer status and the scope-specific disposition triple. The scope register is closed and disjoint: (1) `SCOPE_EXECUTION_BISECTION` / `RECEIPT_ANCHOR_REVOKED` / `PERMANENT_REVOCATION` — the §4.4 Anchor-Cut challenge failure; (2) `SCOPE_COMMITMENT_COLLISION` / `RECEIPT_DIGEST_COLLISION_QUARANTINED` / `PERMANENT_CRYPTO_HOLD` — the `qir-artifact-cmp-1` collision of `docs/qnir_commitments.md` §6.7; (3) `SCOPE_INGESTION_SHEAF` / `RECEIPT_SHEAF_DISAGREEMENT_QUARANTINED` / `REENTRANT_AT_GATE_1_WITH_NEW_EVIDENCE` — the sheaf-gluing disagreement of `docs/history_library.md` §5. An entry is re-admitted only under the policy named by its own scope — only scope 3 permits re-entry, and only with new evidence at Gate 1 — and a disposition from one scope MUST NOT be used to resolve another.

### 3.7. Substrate Profile vs. Governed Invariant ("Car vs. Road" Disjunction)

To reconcile physical hardware heterogeneity with platform-invariant verification, the architecture enforces an explicit disjunction between execution telemetry and algebraic invariants:

| Context | The Substrate Envelope (The "Car") | The Governed Invariant (The "Road") |
|---|---|---|
| **Location** | Declared in Metric/Security Envelope | Declared in Abstract DCC Contract |
| **Parameters** | Node hardware architecture and clock frequency | Invariant input state commitment |
| **Thermodynamics** | Local physical thermal dissipation (`T_local`) | Invariant target state milestone |
| **Identity** | Microscopic silicon root `Q(0)_N` | Invariant Diophantine condition |
| **Security** | Local hardware trust ring and enclave | Substrate-invariant work ΔW in Q(1) |

---

## 4. Set and Category Abstraction

The structural framework is formally modeled via constructive set theory and locally finite category theory.

### 4.1. Local Qn Set

For node N, the local universe is a finite constructive set `Q_N`:
- Genesis member: `Q(0)_N ∈ Q_N`.
- Set membership requires an explicit identity, metric envelope, security envelope, lifecycle-state, and lineage witness.
- No universal global set of all Qn artifacts exists.

### 4.2. Local Qn Category

Each node defines a locally finite category `C_N`:
- **Objects:** Governed artifacts `α ∈ Q_N`.
- **Morphisms:** Governed transformations f : α → β conforming to DCC constraints.
- **Identities:** Explicit identity morphisms `id_α`.

### 4.3. Functors and Gateways

Inter-layer transitions are modeled as functors constrained by gateway validation:

`F : C(L) ⟶ C(L+1)`

A valid layer-transition functor preserves identity, metric bounds, causal lineage, and SSL metadata. Functors introducing implicit semantic interpretations are invalid.

### 4.4. cdqn as the Fractal Protocol of Governed Data Movement

cdqn operates across two structural scopes:
1. **Local Scope (Intra-Node Chaining):** Governs data movement and morphism transitions between local abstraction layers via Content-Addressed Expression DAGs (CAE-DAGs) and chained receipts.
2. **Distributed Scope (Inter-Node Attestation):** Connects autonomous local categories (`C_N`) into a distributed sheaf-like structure synthesized by chronosa via the Exposure Functor:

`E_export : C_N → Attestations_cdqn`

#### The "Road Receipt" Transmission Conduit
Nodes never broadcast internal CAE-DAGs across physical networks. Raw local graphs are non-replicable because their causal lineages terminate at node-specific silicon origins (`Q(0)_A ≠ Q(0)_B`). Instead, nodes emit **Boundary State-Transition Receipts** ("road receipts"):

`R_road = ⟨ H(S_in), M, H(S_out), ΔW, π, σ ⟩`

A receiving node ingests `H(R_road)` as an external witness, anchoring the milestone into its *own* local monoroot tree without adopting the sender's origin `Q(0)_A`, preserving **Axiom 4** and achieving O(1) bandwidth efficiency.

#### Soundness of the π Field: Execution Proofs and the Bisection Audit Right [v1.8.0 — CANDIDATE]

**Status.** Proposed extension of the road-receipt conduit above, sourced from [`docs/AiReviews/AiReviewQnIRv0.1.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/AiReviewQnIRv0.1.md) (QO-13). It carries `State: CANDIDATE` under **Axiom 14**. The receipt tuple `R_road = ⟨ H(S_in), M, H(S_out), ΔW, π, σ ⟩` is unchanged; this subsection fixes what the proof field π must contain for a road receipt to be admissible across the Outer Ring.

The review established a structural finding: **contract-verification-plus-receipt-trust is not sound on its own** against Byzantine or corrupted nodes. Because receiving nodes verify `R_road` against shared `Q(anchor)` contracts without re-executing the sender's transaction (§3.3, §8.4), a π that is merely a metadata attestation signed by σ would let a compromised node holding valid Inner/Outer-Ring PQC keys sign an arbitrary transition `H(S_in) → H(S_out)` with a fabricated work ledger ΔW — a violation of dependencies-determinism across network boundaries that no downstream contract check can detect. Admissible road receipts therefore carry **verifiable computational integrity** in π, via exactly one of two realizations:

**Realization A — Succinct Zero-Knowledge Execution Proof [v1.9.0 — CANDIDATE, conditional status].** The QnIR execution handler is designed as a small, fixed-width deterministic machine over integer arithmetic, with bounded loops and no floating point (§6.3, §13). [v1.9.0 — CANDIDATE, per the Loop-2 adversarial review ([`docs/AiReviews/AiReviewQnIRv0.2.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/AiReviewQnIRv0.2.md)) — Objection 9 grade, `QO-16` verdict, and the v0.3 promotion criterion]: no AIR for the QnIR transition relation exists yet, and the previously stated claim that the trace "arithmetizes directly" into one (v1.8.0 wording, preserved in the v1.9.0 integration record) is **withdrawn as an established statement**. The claim survives only as a hypothesis to be demonstrated: a class-specific sub-AIR construction with explicit lookup/permutation arguments (`QO-16`), published prover-cost measurements (Class D may dominate the trace), and adversarial worst-case calibration (`QO-17`) must exist before a transparent **zk-STARK proof** over that AIR (precedents: RISC Zero, Cairo receipts) may be asserted to attest that a valid local witness trace, rooted at `Q(0)_A`, transformed `H(S_in)` into `H(S_out)` under contract M within work ΔW, verifiable in `O(polylog N)` time with **zero trust in the sender** and **zero disclosure of the private local graph** — preserving **Axiom 8**. Until that demonstration, Realization A is a **profile-gated extension candidate**, the `O(polylog N)` verification statement remains conditional, and selection between Realization A and Realization B requires measured break-even parameters (trace length, field, blowup factor, query count, hash implementation, hardware) rather than asymptotic assertion.

**Realization B — Optimistic Interactive Anchor-Cut Bisection.** For deployments where full STARK generation exceeds the thermodynamic breakeven ([`docs/qnPrimitive.md`](/qnPrimitive.html) §1.15), π commits the **Merkle root of the K intermediate `OP_ANCHORCUT` witnesses** of the execution ([`docs/qm_calculus.md`](/qm_calculus.html)). Receivers hold a protocol-enforced **Interactive Bisection Challenge Right**: upon ingesting `H(R_road)`, a receiver may challenge any segment `[κ_i, κ_{i+1}]` in O(log K) rounds, descending to a single origin-quotiented QnIR instruction step replayed deterministically at O(1) local cost. Failure to respond, or a hash mismatch, quarantines the receipt: terminal status `QUARANTINED` (§3.6) with receipt `RECEIPT_ANCHOR_REVOKED` — the receipt name is deliberately inherited from the anchor-fracture containment of [`docs/qlog.md`](/qlog.html); no new terminal status is introduced.

**Origin-Quotiented Canonical Projection for Export.** Strictly local origins imply that identical deterministic computations on nodes A and B yield disjoint commitments, `H(S_out)_A ≠ H(S_out)_B`: a receiving node can neither verify a state transition nor deduplicate shared sub-expressions across peers by direct hash comparison. The Exposure Functor therefore computes public commitments only **after quotienting out the local root**, `Q(0)_A ↦ Q̂(0)`: during pure `Qm` evaluation the origin is treated as a formal canonical symbol, and the node-specific hardware seed remains bound solely in the envelope's lineage block. The public commitments `H_pub(S_in)` and `H_pub(S_out)` carried by `R_road` are computed over the quotiented projection, so any two nodes executing the same Q(pattern) over identical relative inputs produce **identical portable commitments** — making Anchor Grounding Class I transitions verifiable by forced re-derivation on any peer.

**State digests and QnIR lowering [v1.9.2].** Content-addressed DAG and QnIR state digests that cross a node boundary are likewise computed over the origin-quotiented view `Q̂(0)` — the projection underlying `H_pub` above and the equality tested by `docs/simemp.md` §1 — so equal relative computations on distinct nodes commit identically. The node-local origin `Q(0)_N` and node-specific hardware seed remain bound solely in the outer envelope's `Lineage` / `Security` blocks (§3.3), never inside the quotiented state digest. Each `OP_ANCHORCUT` witness of Realization B lowers to QnIR `EMIT` transitions whose digests are `qir-trace-root-1` leaves (`docs/qnir_commitments.md` §6.6): a challenged segment replays at `O(1)` transition steps per witness, bounded by the declared profile's state size, and the Merkleized-container optimization of the intermediate witness set remains conditional on Step 6.

---

### II.5 Qm - v1.4.2

# Qm — Quang Mathematics: Constructive Numeric and Relational Substrate

| Field | Specification |
|---|---|
| **Document Title** | Qm — Quang Mathematics: Constructive Numeric and Relational Substrate |
| **Version** | 1.4.1 |
| **Last Updated** | 2026-11-18 |
| **Author** | Christophe Duy Quang Nguyen |
| **License** | [Scaling Source License (SSL) 1.0](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |
| **Status** | Canonical Domain Specification — Category D (Local-First Base Domain) |

---

## Revision Record (v1.4.1)

Under **Axiom 13** this is a new versioned artifact; the v1.3.0 and v1.4.0 Review Integration Records and every prior table are preserved verbatim. §3.6 designates `B = Q(2)` as the unique hash-governing radix for `Cons_B` trees before Layer-3 `H`-commitment, with `B = Q(8)` and the `Q(9)` RADIX boundary as surface/display morphisms only. §4.3 adds the constructive `z_min` reduction recurrence over the declared `Dyadic`, `Decimal`, and `Factorial` schedules, reconciles `δ_z = Q(1)/κ(z)` with the QnIR binary `ZOOM=4` exponent, and fixes the exact-integer/`TUPLE` lowering of non-dyadic leaves. The even-root guard receipt `RECEIPT_DIMENSIONAL_BUDGET_EXHAUSTED` / `FRAME_SIGNATURE_INSUFFICIENT` is bound to the sealed Axiom-6 terminal `EXPRESSION_TOO_COMPLEX`. No new term includes are introduced.

## Normative References

The following documents establish the physical, structural, and legal constraints governing $$\mathrm{Qm}$$. If a technical conflict arises, [`simemp.md`](/simemp.html) governs; if a structural conflict arises, [`abstractionLayers.md`](/abstractionLayers.html) governs; if a legal conflict arises, [`LICENSE.md`](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) governs. References are deliberately version-unpinned: each target document's front matter carries its own authoritative version, so this specification never duplicates drift-prone patch state.

| Document | Role | Target |
|---|---|---|
| `docs/simemp.md` | Constitutional constraints, thermodynamics, and [Dependencies Determinism](/glossary.html#dependencies-determinism) | [simemp.html](/simemp.html) |
| `docs/abstractionLayers.md` | Layer architecture and [SIMEMP Gateway](/glossary.html#simemp-gateway) validation | [abstractionLayers.html](/abstractionLayers.html) |
| `docs/qnPrimitive.md` | Universal Envelope, operational axioms, and [Optimization Morphisms](/glossary.html#q-reuse) | [qnPrimitive.html](/qnPrimitive.html) |
| `docs/q0_q1.md` | Primary genesis origin [Q(0)](/glossary.html#q0) and first unit [Q(1)](/glossary.html#q1) | [q0_q1.html](/q0_q1.html) |

---

## Alignment Record (v1.4.2)

Under **Axiom 13** this is a new versioned artifact; the v1.4.1 record and all prior records are preserved verbatim. This amendment resolves the verified remaining DeepReview v0.6 findings against `docs/simemp.md` v1.4.2, `docs/boc.md` v0.4.3, and `docs/qnPrimitive.md` v1.4.2 **without altering core `Qm` semantics**: the already-fixed §4.3 `z_qnir = -z_min` and §6 `Rel(A,B)` endpoint rules are untouched; the informal terminal labels `SUCCESS_EXACT` (§4.2), bare `REJECTED` (§5.3) and `DISSIPATIVE_SINK` (§5.4) are mapped to the sealed Axiom-6 registry (`docs/abstractionLayers.md` §3.6); the duplicated §5.5.V sentence is removed; §5.5.I states the exponent-height bound's tightness, the `Q(1)^B = Q(1)` identity and the negative-base parity; §3.4 clarifies the Form-1 half-open cell and Form-2 expansion; and §4.2/§5.3 record the loop-stop and sign-magnitude/Euclidean orientation reading.

| Change | Section | Source | Type |
|---|---|---|---|
| `SUCCESS_EXACT` -> sealed `SUCCESS` | §4.2 | `AiReviewQnIRv0.6_DeepReview.md` Section II.3 item 3 / II.4 item 5; `docs/abstractionLayers.md` §3.6 | alignment |
| bare `REJECTED` -> sealed `REJECTION_BY_GATEWAY` | §5.3 | same | alignment |
| `DISSIPATIVE_SINK` (`RECEIPT_REMAINDER_TRUNCATION`) -> sealed `EXPRESSION_TOO_COMPLEX` | §5.4 | same | alignment |
| duplicate §5.5.V sentence removed; height bound tightened with `Q(1)^B -> Q(1)` and negative-base parity | §5.5.I, §5.5.V | DeepReview Section II.3 item 3, minor 1 | editorial/mathematical |
| Form-1 `[0, δ_z(d))`, loop-stop at `r_z = Q(0)`, Form-2 metered expansion | §3.4, §4.2 | DeepReview Section II.3 minor 2 | clarification |
| sign-magnitude (§5.1-§5.2) vs Euclidean (§5.3) remainder orientation | §5.3 | DeepReview Section II.3 item 3 | clarification |

## Review Integration Record (v1.3.0)

Source: [`docs/AiReviews/AiReviewQnIRv0.1.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/AiReviewQnIRv0.1.md) — transcript of the external adversarial review (Google Deep Review, October 2026) of the condensed Qn universe specification and QnIR v0.1 candidate draft. This update integrates the numeric-substrate findings of that review into the canon. Under **Axiom 13**, this file is a new versioned artifact; no prior content is mutated in place. New constructions and semantic refinements introduced below are tagged **[v1.3.0 — CANDIDATE]** pending BOC sealing; editorial corrections are applied directly and recorded here.

| Change | Section | Reviewer source | Type |
|---|---|---|---|
| $$\kappa(z)$$ bound per-artifact in the DCC profile; three canonical schedules declared; undeclared-$$\kappa$$ rejection | §3.3 | QO-4 / Segment 2 Point 1 (fatal) | CANDIDATE |
| Residual typing: collapsed integer vs. commitment handle to a Layer-3 generator | §3.4 | QO-3 / Segment 2 Point 2 | CANDIDATE |
| **Multi-digit natural construction** — the Radix-Anchor Morphism (cons || Q(9) gap closed) | §3.6 (new) | Objection 14 / QO-4 (fatal) | CANDIDATE |
| Incremental digits vs. consolidated quotient; zoom-alignment rule | §4.1 | Segment 2 Point 2 | CANDIDATE |
| Canonical zoom normalization before hashing (one commitment per value) | §4.3 (new) | Segment 4 Point 7 | CANDIDATE |
| Euclidean division orientation ($$\sigma_R \equiv \oplus$$ fixed); quotient-sign guard | §5.3 | Segment 2 Point 4 | CANDIDATE |
| Linear division vs. DPRM scope separation; "Decidability" renamed "Totality"; `HEIGHT_BOX_EXHAUSTED` reason code; `NO_SOLUTION` reserved | §5.3 | Segment 2 Point 4 / Objection 4 | editorial + semantic |
| Height log-origin guard $$h(u/v)$$ | §5.3 | Minor correction | editorial |
| Even-root boundary restriction ($$n \ge Q(4)$$ → spinor promotion, Degree 2) | §5.5.IV | Segment 2 Point 4 | CANDIDATE |
| Canonical negative rationals via GCD-reduced `OP_RATIO` pairs | §5.7 (new) | QO-4 part 3 | CANDIDATE |
| Sign-aware constructive enclosure intervals; undefined $$\epsilon_z$$ retired | §6 | Segment 2 Point 4 | CANDIDATE |
| "Neutralized" phrasing aligned to termination-not-decidability | §1.2 | Objection 4 (cosmetic) | editorial |

Cross-file dependencies flagged (deferred under the one-file-at-a-time discipline, to be integrated in subsequent versioned updates): `docs/q2_q9.md` §7.1 monoid scope correction ("single-digit prime anchor basis", not generator of the full positive cone) and §7.2 Collatz `MODAL_HYPOTHESIS` tagging; `docs/qexpr.md` §4.6 identity-table rule count (16 rules, including the first-root rule); glossary term additions for the new §3.6/§5.7 constructs.

---

## Review Integration Record (v1.4.0)

Source: [`docs/AiReviews/AiReviewQnIRv0.2.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/AiReviewQnIRv0.2.md) — verbatim transcript and artifact of record of the Loop-2 adversarial review by Kimi K3.1-Pro (October 27th, 2026) of the QnIR v0.2 candidate draft v0.2.2 — as integrated upstream by the two committed anchors this file mirrors: the constitutional two-axis Layer-0 Hardware Telemetry Envelope of `docs/simemp.md` v1.3.0 and the operational two-axis admission predicate of `docs/qnPrimitive.md` v1.4.0 (§1.15 term provenance, §5.9 margin governance and Admission Ledger). The `docs/qnPrimitive.md` v1.4.0 record flags this file's mirror obligation — the §5.6 factorial rule re-derived as a corollary with a machine-derived threshold `k*` derived from the tier table, and the inverse-root breakeven wording re-issued over the two-axis form — discharged here; §5.5.V (the "§V" of the upstream flags) carries the same re-issue because its chiral-duality bullets quote the withdrawn single-axis inequality. Qm makes no new policy adjudication of its own: the margin range `[1, 64]` and the recommended preset (`κ_dcc = 2`, `κ_t = 4`) are inherited unchanged from `docs/qnPrimitive.md` §5.9, and `k*` is a derived per-profile quantity, not a new canon constant. Under **Axiom 13**, this file is a new versioned artifact; no prior content is mutated in place; the withdrawn v1.3.0-era wording is preserved verbatim in this record. New constructions introduced below are tagged **[v1.4.0 — CANDIDATE]** pending BOC sealing; editorial corrections are applied directly and recorded here.

**Withdrawn wording (v1.3.0-era, preserved verbatim):** the §5.5.V clauses "Small integer powers disfavor memory lookups (ΔW_compute ≤ ΔW_lookup), executing directly on ALUs" and "require bounded Diophantine lattice searches (ΔW_compute ≫ ΔW_lookup). Roots cross the thermodynamic breakeven threshold immediately, prioritizing sub-graph reuse via Q(reuse)"; the §5.6.II prohibition justification "Initiating a 256-bit cryptographic hash lookup across the Memory Wall consumes dynamic bus power (O(C V² f)) that exceeds execution cost. Q(reuse) is strictly forbidden for n ≤ 2"; and the §5.6.II admission bullet "Admission of Q(reuse) for n ≥ 3: For k ≥ 3, factorial computation satisfies Q(k)! = Q(k) × Q(k-1)!. Because evaluating (k-1)! requires cumulative multiplications, the runtime retrieves the existing hash commitment of (k-1)! via Q(reuse), executing a single multiplication and avoiding redundant re-computation across the Memory Wall."

| Change | Section | Reviewer source | Type |
|---|---|---|---|
| **Chiral duality re-issue**: forward powers fail the two-axis margins or tie, resolving to Direct Compute (the declared fallback) rather than merely "disfavoring" lookups; inverse roots remain strong work-axis candidates under their declared cost model, but admission is decided solely by the canonical two-axis predicate — a work-axis advantage alone is inadmissible. The automatic-admission claim "roots cross the thermodynamic breakeven threshold immediately" is withdrawn: the bare inequality `ΔW_compute ≫ ΔW_lookup` carries no latency-axis verdict, which is exactly the QO-17 defect | §5.5.V | `QO-17` (via `docs/qnPrimitive.md` v1.4.0); consequentiality constraint (`docs/simemp.md` §4.4) | CANDIDATE |
| **Factorial admission re-derived as a fold-recurrence corollary**: §5.6.II now cites the canonical predicate; the blanket "admitted for n ≥ 3" is withdrawn as an implicit machine-uniformity assumption and replaced by a **machine-derived threshold** `k*` — both declared bounds of the direct path grow monotonically in `k` while the tier bounds, gateway slacks, and advantage margins are fixed declared constants, so the predicate's verdict on the recurrence is a threshold rule, derived deterministically at DCC declaration time (declared cost model + tier table + margins) and never runtime-sampled; a profile whose declared model yields `k* = 3` reproduces the historical behavior as a derived quantity, not a canon-fixed rule; the `n ≤ 2` prohibition is retained as the degenerate corollary (bypass precedence fires first per §5.6.I; the predicate rejects independently by the floor rule) | §5.6.II | Author field report (single-constant insufficiency across machines — the same defect class as the withdrawn blanket rule); F1 declared-bound discipline | CANDIDATE |
| Editorial: the §5.6.I fixed-point identity resolves in `OP_BYPASS` (canonical contraction suite); the former umbrella name `OP_REWRITE` is a deprecated alias (`docs/qnPrimitive.md` §1.16, v1.3.0) | §5.6.I | `docs/qnPrimitive.md` v1.3.0 OP_BYPASS/OP_SATURATE split | EDITORIAL |
| Editorial: the touched admission statements (§5.5.V bullet tails, §5.6.II) are re-encoded to engine-independent plain text per the `docs/abstractionLayers.md` v1.8.1 convention (Unicode operators; code spans for subscripted tokens); the remaining LaTeX spans of this file remain queued for file-wide re-encoding at its next versioned update | §5.5.V, §5.6.II | Rendering Fix Record (`docs/abstractionLayers.md` v1.8.1); `docs/qnPrimitive.md` v1.4.0 EDITORIAL precedent | EDITORIAL |

Cross-file dependencies flagged (deferred under the one-file-at-a-time discipline): `docs/qm_geometry.md` — §7.2 predicate wording mirror (next queue item); `docs/qexpr.md` — §2.3 breakeven admission bound mirror and the same zero-cost scoping for its "zero Landauer dissipation (W = 0)" normalization sentence; `docs/qstructures.md` §6 work-row precedent and `docs/qphy.md` physical-impedance grounding inherit the two-axis form at their next versioned updates; glossary — `q-reuse` definition refresh and registration of the *Latency Telemetry Envelope* and *Advantage Margin* terms at the queued glossary update. No `term.html` includes are used in this update, under the standing no-dead-entries discipline of `docs/qs_history.md` §8; front matter `terms_used` unchanged.

---

## 1. Epistemic Stance and Explicit Demarcation

In strict adherence to the no-implicit-rule ([`docs/abstractionLayers.md`](/abstractionLayers.html) §3.2) and the constitutional constraints of the simemp framework, this specification explicitly defines the boundaries of Qm (Quang Mathematics) to prevent implicit assumptions, hidden conventions, or non-deterministic state drift.

In the qn computational universe, every mathematical proposition and state transition in $$\mathrm{Qm}$$ is governed by dependencies-determinism:

$$H(S_t \mid \mathcal{D}(S_t)) = 0$$

Operational validity is verified empirically via computational-consistency. No unmeasured entity may cross an abstraction boundary or simemp-gateway.

```
                         EXPLICIT DOMAIN BOUNDARY OF Qm
 ┌──────────────────────────────────────────────────────────────────────┐
 │ WHAT Qm IS                           │ WHAT Qm IS NOT                │
 ├──────────────────────────────────────┼───────────────────────────────┤
 │ Constructive discrete arithmetic     │ Continuous floating-point     │
 │ Base-independent scale lattices (z)  │ Platform-dependent radix conv.│
 │ Conserved residual tracking (r)      │ Silent truncation / unmetered │
 │ Geometric orientation involution (σ) │ Detached ontological sign ent.│
 │ Total-by-budget morphisms (Receipts) │ Infinite non-terminating exp. │
 │ Height-bounded Diophantine relations │ Unbounded Hilbert-10 void     │
 │ Bounded folds & constrained roots    │ Continuous unmetered exponent │
 │ Positional order decidability        │ Arbitrary heuristic tie-break │
 │ Concrete numeric leaf evaluation     │ Symbolic AST container (Qexpr)│
 └──────────────────────────────────────┴───────────────────────────────┘
```

### 1.1. Explicit Inclusions: What Qm Is
- **The Constructive Numeric Leaf:** The canonical, discrete representation of fully evaluated quantities along dimensional axes encapsulated within the universal-envelope.
- **The $$\mathcal{R}$$-Algebra:** Explicit arithmetic morphisms ($$+ $$, $$- $$, $$\times$$, $$\div$$, powers, roots, and bounded factorials) preserving exact Diophantine invariants and emitting signed receipts.
- **Projective Scale Transitions:** Exact conservation of residual information ($$r_z$$) across zoom scales without numeric drift.
- **local-first Execution:** 100% intra-node computation mediated by local cdqn memory-bus data movement, requiring zero distributed consensus.
- **Total-by-Budget Morphisms:** Discrete operations bounded by finite resource consumption via metric-exhaustion.

### 1.2. Explicit Exclusions: What Qm Is Not
- **Not an IEEE 754 Floating-Point System:** Under **Axiom 10**, approximations, mantissa round-offs, subnormal representations, and $$+0.0 / -0.0$$ distinctions are prohibited.
- **Not a Non-Constructive Continuum:** $$\mathrm{Qm}$$ does not admit actual infinities ($$\aleph_0, \aleph_1$$), uncomputable real numbers (non-constructive Dedekind cuts), or undecidable Cauchy sequences.
- **Not an Unbounded Diophantine Search Oracle:** While arithmetic operations are defined through Diophantine constraints, $$\mathrm{Qm}$$ explicitly rejects unmetered infinite search spaces ($$\mathbb{Z}^n, \mathbb{Q}^n$$). Classical undecidability (Hilbert's Tenth Problem, DPRM 1970) is addressed structurally, not solved: all evaluations are constrained to finite logarithmic height bounds ($$h(x) \le H_{\mathrm{max}}$$) declared within the metric-envelope. **[v1.3.0 — editorial, per Objection 4]** Finiteness buys *guaranteed termination* under budget; it does not constitute mathematical *decidability* of Diophantine solvability. The two claims are kept strictly separate throughout this specification (cf. §5.3).
- **Not an Authoring Language:** High-level source grammar belongs to qnlang.
- **Not an Intermediate Execution Backend:** Hardware abstraction and register scheduling belong to qnir.
- **Not an Unbounded Symbolic Container:** Unevaluated expression trees belong to qexpr; $$\mathrm{Qm}$$ governs their deterministic numerical collapse.

---

## 2. Abstraction Layer Mapping and Complexity Stratification

$$\mathrm{Qm}$$ operates across the hierarchy as an orthogonal vertical projection across abstraction layers ([`docs/abstractionLayers.md`](/abstractionLayers.html) §11), rather than a static horizontal tier.

```
 ┌─────────────────────────────────────────────────────────────────────────────┐
 │ Layer 3: Symbolic Composition (Qexpr Trees, Bounded Expressions)            │
 │          Qm Degree 2: Multi-axial geometry (d_k), Polynomial Forms          │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ Layer 2: Governed Morphisms & Algebraic Interfaces                          │
 │          Qm Degree 1: Monoids, Involutions (I), Diophantine Constraints     │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ Layer 1: Node Genesis Layer                                                 │
 │          Qm Degree 0: Origin Q(0), Unit Q(1), Basis Alignment d1            │
 ├═════════════════════════════════════════════════════════════════════════════┤
 │ Layer 0: Physical Substrate (Entropy Harvesting, Landauer Work W ≥ kT ln 2) │
 └─────────────────────────────────────────────────────────────────────────────┘
```

### 2.1. Layer-by-Layer Responsibilities
- **layer-1:** Hosts genesis primitives. Origin Q(0) establishes the spatial origin; unit Q(1) establishes the baseline metric quantum; the transition $$Q(0) \to Q(1)$$ establishes the initial dimensional axis d1 and the Abstract Compute Unit U.
- **Layer 2:** Hosts elementary arithmetic morphisms ($$+ $$, $$- $$, $$\times$$, $$\div$$, exponents, roots, factorials) constrained by explicit DCC Profiles, indexed sequentially along the monotonic causal-arrow.
- **Layer 3:** Ingests symbolic qexpr trees and collapses them into canonical $$\mathrm{Qm}$$ leaf tuples within finite metric budgets.

### 2.2. Complexity Degree Stratification
- **Degree 0 (Foundational Primitives):** $$Q(0)$$, $$Q(1)$$.
- **Degree 1 (Elementary Arithmetic):** Positional tuples along axis $$d_1$$, Diophantine quotient-remainder partitions, bounded folds, and the multi-digit radix-anchor construction (§3.6). *(Normative scope of this specification.)*
- **Degree 2 (Multi-Axial & Symbolic):** Orthogonal coordinate spaces ($$d_k$$), Clifford geometric algebras ($$\mathcal{C}\ell_{p,q}$$), spinor/rotor solutions in even subalgebras, and Qexpr CAE-DAG reduction ([`docs/qm_geometry.md`](/qm_geometry.html) and [`docs/qexpr.md`](/qexpr.html)).
- **Degree 3 (Discrete Calculus & Analysis):** Discrete exterior calculus, finite-difference operators, and projective continued fractions ([`docs/qm_calculus.md`](/qm_calculus.html)).

---

## 3. Canonical Numeric Representation

Every fully evaluated numeric artifact in $$\mathrm{Qm}$$ is an immutable, discrete Qn Numeric Entity represented as a discrete leaf tuple:

$$\text{Qn Numeric Entity} \equiv \langle \sigma, \, q_z, \, z, \, r_z, \, d \rangle$$

```
                   CANONICAL Qm NUMERIC STRUCTURE
 ┌─────────────────────────────────────────────────────────────────┐
 │  σ    : Relational Orientation (⊖, ⊙, ⊕)                        │
 │  q_z  : Consolidated Metric Magnitude Quotient (q_z ∈ ℕ_≤Hmax)  │
 │  z    : Scale / Lattice Zoom Level (z ∈ ℕ)                      │
 │  r_z  : Conserved Residual (typed form, §3.4)                   │
 │  d    : Dimensional Coordinate Axis Parameter (d_k)             │
 └─────────────────────────────────────────────────────────────────┘
```

**[v1.3.0]** The magnitude field label is refined from "Discrete Metric Magnitude Quotient" to **Consolidated Metric Magnitude Quotient**: $$q_z$$ is the single self-contained quotient at zoom $$z$$ (not an incremental cascade digit); see §4.1 for the exact relation between consolidated quotients and incremental digits. Its domain $$\mathbb{N}_{\le H_{\mathrm{max}}}$$ is the bounded natural semiring **constructed** in §3.6 — it is imported from nowhere.

### 3.1. Orientation as Geometric Involution (σ)
Sign is not an independent arithmetic substance. It is an **oriented displacement** relative to local origin Q(0) along axis $$d$$:
- The base transition from $$Q(0)$$ to Q(1) along axis $$d_1$$ defines canonical positive alignment ($$\oplus$$).
- Inversion is governed by the 1D reflection functor $$\mathcal{I}_d$$, satisfying the involution property:

$$\mathcal{I}_d: \Sigma \to \Sigma, \quad \mathcal{I}_d^2 = \mathrm{id}, \quad \mathrm{where} \; \Sigma = \{ \ominus, \, \odot, \, \oplus \}$$

- **$$\odot$$ (Origin):** Coincident with local $$Q(0)$$ (zero metric displacement).
- **$$\oplus$$ (Collinear):** Parallel to the basis transition $$Q(0) \to Q(1)$$.
- **$$\ominus$$ (Anti-parallel):** Opposing the basis transition.

Under **Axiom 10**, signed zeros ($$+0.0$$, $$-0.0$$) are prohibited. If $$q_z = 0$$ and $$r_z = Q(0)$$, $$\sigma$$ collapses identically to $$\odot$$.

### 3.2. Ontological Primacy of Magnitude ($q_z$)
The discrete quotient $$q_z \in \mathbb{N}_{\le H_{\mathrm{max}}}$$ represents the unsigned metric distance along axis $$d$$ at zoom level $$z$$. In physical execution substrates, metric resources (storage footprint, clock cycles, Landauer dissipation) are strictly non-negative. Absolute magnitude $$q_z$$ is ontologically primary; signed quantities are composite pairs $$\langle \sigma, q_z \rangle$$. Every $$q_z$$ beyond the single-digit Category A spectrum is an artifact constructed by the Radix-Anchor Morphism of §3.6, carrying its own Axiom-4 causal lineage.

### 3.3. Base-Independent Scale Lattice (Zoom z)
Conforming to **Axiom 9**, scale is decoupled from arbitrary positional radices (binary, decimal, sexagesimal). A declared zoom level $$z \in \mathbb{N}$$ parameterizes a discrete rational subdivision quantum $$\delta_z(d) \in \mathbb{Q}^+$$ of the dimensional unit:

$$\delta_z(d) = \frac{Q(1)_d}{\kappa(z)}$$

where $$\kappa: \mathbb{N} \to \mathbb{N}$$ is a strictly monotonic resolution lattice function.

**[v1.3.0 — CANDIDATE, Review Integration QO-4]** The resolution function is **not fixed globally by this specification**. Leaving $$\kappa$$ unbound would make leaf tuples structurally incomparable across nodes and operations, violating dependencies-determinism. Under the no-implicit-rule, $$\kappa(z)$$ is therefore **bound per artifact inside the active DCC profile** (`DCC_ref`), which must declare exactly one canonical schedule:

| Schedule | Definition | Domain rationale |
|---|---|---|
| **Dyadic** | $$\kappa_2(z) = Q(2)^z$$ | Zoom shifts lower to exact hardware bit-shifts; default schedule for computation (`DCC_ANCHOR_Q2_PARITY_v1`) |
| **Decimal** | $$\kappa_{10}(z) = (Q(2) \times Q(5))^z$$ | Human financial and decimal contracts under the $$Q(9)$$ radix boundary (`DCC_ANCHOR_Q9_RADIX_v1`) |
| **Factorial** | $$\kappa_{\mathrm{fact}}(z) = (z+1)!$$ | Finite-zoom absorption of arbitrary small rational denominators (denominators up to $$z+1$$ terminate exactly) |

- A gateway evaluating, comparing, or hashing tuples whose DCC profile declares no $$\kappa$$ schedule rejects the transition deterministically with status `REJECTION_BY_GATEWAY` and reason code `ERR_KAPPA_UNDECLARED` — no ambient resolution lattice exists (Axiom 6 closed status set).
- Cross-node contracts (Q(anchor) schemas, §8) must declare matching $$\kappa$$ schedules; tuples under mismatched schedules are structurally incomparable and require explicit metered re-projection at a gateway before any cross-node equality claim.
- Additional schedules are admissible only through the explicit DCC contract extension discipline (deterministic, strictly monotonic, receipted); heuristic or runtime-negotiated $$\kappa$$ is prohibited.

### 3.4. Conserved Residual (Remainder r)
The residual $$r_z$$ is the exact difference between the unscaled value and its discrete quotient:

$$0 \le \lvert r_z \rvert \lt \delta_z(d)$$

The remainder is never discarded silently. It acts as the exact, causal input state for subsequent resolution expansions.

**[v1.3.0 — CANDIDATE, Review Integration QO-3]** The residual carries exactly one of two typed forms (No-Implicit Rule):

1. **Collapsed residual:** an exact integer $$0 \le r_z \lt \delta_z(d)$$ held directly in the tuple payload (the half-open cell $$[0, \delta_z(d))$$). The value is exact at zoom $$z$$ when additionally $$r_z = Q(0)$$ (Terminal Exactness, §4.2).
2. **Residual commitment handle:** a commitment hash $$\mathcal{H}(\alpha_{\mathrm{rem}})$$ referencing a Layer-3 qexpr residual generator (`OP_RATIO`, `OP_ROOT`, `OP_CF`) whose full evaluation exceeds the current zoom budget. The handle is **opaque at Layer 2**: it is resolved only by an explicit, metered `OP_ZOOM` crossing back to Layer 3 (§7). A sub-quantum product of two handles is never silently collapsed: the handles expand under the metered `OP_ZOOM` cascade of §4.1 before multiplication, and the result is re-typed to Form 1 only when it fits one zoom cell. This typing preserves the strict upward functorial hierarchy $$\mathcal{F}: \mathbf{C}(L) \to \mathbf{C}(L+1)$$ — Layer 2 never embeds live Layer-3 state, only commitments to it.

Which form is carried is declared in the tuple's type tag; mixing forms inside one tuple is unencodable.

### 3.5. Dimensional Orthogonality (Dimension d)
The axis parameter $$d_k$$ ensures that metric units remain orthogonal. Remainders along dimension $$d_i$$ cannot cancel, add to, or combine with remainders along dimension $$d_j$$ ($$i \neq j$$).

### 3.6. Multi-Digit Natural Construction: The Radix-Anchor Morphism **[v1.3.0 — CANDIDATE]**

**Status.** New canonical construction. Direct response to **QO-4 / Objection 14** of the external review (Segment 2, Point 1), which classified the missing construction of naturals beyond $$Q(9)$$ as *fatal if unresolved before QnIR v0.2 implementation*. A BOC record is included at the end of this section.

**The gap being closed.** Category A ([`docs/q2_q9.md`](/q2_q9.html)) constructs the single-digit artifacts $$Q(1) \dots Q(9)$$ and stops. Yet the leaf tuple (§3) declares $$q_z \in \mathbb{N}_{\le H_{\mathrm{max}}}$$, and every downstream layer — $$\mathrm{Qm}$$ arithmetic (§5), Qexpr node hashing, QnIR value slots — consumes magnitudes $$\ge Q(10)$$. Without a constructive bridge, numbers $$\ge 10$$ have no canonical form, no causal lineage, and no stable commitment hash, which breaks:

- **Identity (Tier-1):** hash-consing equality $$\mathcal{H}(A) = \mathcal{H}(B) \iff A \equiv B$$ is undefined for equal magnitudes $$\ge 10$$;
- **Metric (Tier-1):** logarithmic height ceilings $$h(q_z) \le H_{\mathrm{max}}$$ (§5.3) are declared over an unconstructed domain;
- **Dependencies Determinism:** cross-node reproducibility of any computation producing multi-digit output is unanchored.

Two prohibited "resolutions" frame the BOC record: importing $$\mathbb{N}$$ (and $$\mathbb{Q}$$) wholesale as unconstructed external primitives violates **Axioms 1, 2, and 4** and the no-implicit-rule; extending the unary Successor Morphism $$\mathcal{S}^{(n)}(Q(0))$$ to arbitrary $$n$$ incurs $$\mathcal{O}(q_z)$$ causal lineage depth and $$\mathcal{O}(q_z)$$ Landauer creation work — exponential blowup relative to bit length, violating Tier-2 Efficiency under any declared budget.

**Construction.** Under the q-bypass–compatible composition discipline, the bounded natural semiring $$\mathbb{N}_{\le H_{\mathrm{max}}}$$ is constructed inside the artifact model by **radix-anchor (Horner-step) composition**, anchored to `DCC_ANCHOR_Q2_PARITY_v1` (binary) or to word-aligned limbs via `DCC_ANCHOR_Q8_OCTET_v1` (octal):

$$\mathrm{Cons}_B\big(q_{\mathrm{high}}, \, d_{\mathrm{low}}\big) \;=\; \big(q_{\mathrm{high}} \times B\big) + d_{\mathrm{low}}, \qquad B \in \{Q(2), \, Q(8)\}, \quad d_{\mathrm{low}} \in \{Q(0), \dots, B - Q(1)\}$$

with explicit lineage $$\mathrm{Parent}(q) = \{B, \, q_{\mathrm{high}}, \, d_{\mathrm{low}}\}$$. Every constructed magnitude thereby traces to the local origin through the anchor contracts of Category A (**Axiom 4** satisfied). The construction is evaluated by the existing $$\mathcal{R}$$-algebra of §5 (one multiplication and one addition per step) and emits a construction receipt at each anchoring step.

**Canonical uniqueness rules.**

1. **Non-zero innermost seed:** the deepest digit of any non-zero integer is $$Q(1)$$ — leading-zero aliases are unencodable.
2. **Origin collapse:** $$\mathrm{Cons}_B(Q(0), Q(0)) \to Q(0)$$, recognized as an identity via q-bypass (the representation of zero is the origin itself, never a constructed chain).
3. **Digit range:** $$0 \le d_{\mathrm{low}} \lt B$$ and $$q_{\mathrm{high}} \neq Q(0)$$ unless $$q = Q(0)$$.

Rules 1–3 give every constructed magnitude exactly one canonical Cons-chain. Consequently hash-consing equality extends unchanged from single digits to all of $$\mathbb{N}_{\le H_{\mathrm{max}}}$$: $$\mathcal{H}(A) = \mathcal{H}(B) \iff A \equiv B$$ holds for every constructed magnitude, restoring the content-addressed identity invariant at QnIR lowering boundaries.

**Canonical radix for hashing [v1.4.1].** Among the admitted construction radices, `B = Q(2)` is the **unique hash-governing canonical radix** for `Cons_B` trees prior to Layer-3 `H`-commitment: the commitment hash is computed over the binary Cons-chain, so a magnitude has exactly one committed byte form independent of display radix. `B = Q(8)` and the `Q(9)` RADIX boundary (`DCC_ANCHOR_Q9_RADIX_v1`, §3.3) are **surface/display morphisms only** — they may re-render an already-committed value for octal or decimal contract interfaces, but never define a second hash input, never alter content identity, and never license a second canonical Cons-tree. A DCC profile that declares a display radix MUST still hash the binary canonical form; otherwise its commitments are structurally incomparable and rejected at the gateway.

**Height and work.** The chain depth is

$$h_{\mathrm{cons}}(q_z) = \lceil \log_B(q_z + 1) \rceil \le H_{\mathrm{max}}$$

so lineage depth and creation work are $$\mathcal{O}(\log_B q_z)$$ — logarithmic, not linear. Under HCA-Collapse the Cons-chain lowers isomorphically to native machine words (`UINT64` / multi-precision limbs) with zero radix-conversion overhead for dyadic and octal schedules. Exceeding $$H_{\mathrm{max}}$$ during construction halts with `RECEIPT_EXPRESSION_TOO_COMPLEX`.

**Category A anchor basis (scope correction).** 

The single-digit prime anchors $$\{Q(2), Q(3), Q(5), Q(7)\}$$ form the 

**Category A single-digit prime anchor basis**: 

They characterize the factorization structure of single-digit artifacts ([`docs/q2_q9.md`](/q2_q9.html) §7). They do **not** generate the multiplicative monoid of all constructed naturals — no free monoid over $$\{2, 3, 5, 7\}$$ contains $$11, 13$$, or any integer with a prime factor $$\ge 11$$, and the generated set is not closed under addition ($$Q(9) + Q(2) = 11$$). Multi-digit magnitudes exist by the §3.6 construction, not by prime generation. (The parallel claim in `docs/q2_q9.md` §7.1 is queued for the same scope correction in its next versioned update.)

**Decimal interface projection.** 

Radix-10 formatting via $$Q(9)$$ and $$Q(10) \equiv \mathrm{Cons}_{Q(2)}(Q(5), \, Q(0))$$ remains strictly an interface projection governed by `DCC_ANCHOR_Q9_RADIX_v1` — never the internal representation (base neutrality, §3.3, is preserved).

**Example.** 

$$11 = \mathrm{Cons}_{Q(2)}\big(\mathrm{Cons}_{Q(2)}\big(\mathrm{Cons}_{Q(2)}\big(Q(1), \, Q(0)\big), \, Q(1)\big), \, Q(1)\big)$$

— binary $$1011_2$$, chain depth 3 above the $$Q(1)$$ seed; its commitment hash is distinct from $$\mathcal{H}(Q(9))$$ and $$\mathcal{H}(Q(2))$$, and identical on every node applying the same schedule.

**BOC record.** 

(a) Import $$\mathbb{N}/\mathbb{Q}$$ wholesale — rejected: violates Axioms 1/2/4 and the No-Implicit Rule. 

(b) Unary successor extension — rejected: $$\mathcal{O}(q_z)$$ work violates Tier-2 Efficiency. 

(c) **Radix-anchor morphism, $$B \in \{Q(2), Q(8)\}$$ — selected**: 
logarithmic cost, Axiom-4 lineage, native word lowering, canonical uniqueness. 

Tier-1 admission filter: Identity (unique canonical hash) ✓; Metric (finite height $$\le H_{\mathrm{max}}$$) ✓; Security (anchor-constrained, receipted construction) ✓. Tier-2 vector: Efficiency (logarithmic) ✓; Modularity (reuses §5 morphisms unchanged) ✓; Portability (dyadic/octal anchors lower to any word-addressed substrate) ✓.

---

## 4. The Projective Scale Invariant and Terminal Exactness

The triplet $$\langle z, r_z, d \rangle$$ constitutes a projective resolution system over discrete lattices.

```
                           THE TELESCOPIC ZOOM CASCADE
  Zoom z:       X_d = ( q_z · δ_z(d) ) + r_z        (consolidated form, §4.1)
                                          │
                       ┌──────────────────┘ (r_z acts as total argument)
                       ▼
  Zoom z+1:     r_z = ( d_{z+1} · δ_{z+1}(d) ) + r_{z+1}
                                                   │
                                ┌──────────────────┘
                                ▼
  Zoom z+2:     r_{z+1} = ( d_{z+2} · δ_{z+2}(d) ) + Q(0)  ◄── [TERMINAL EXACTNESS]
                                                       │
                                                       ▼
                                            Computation Terminates (ΔH = 0)
```

### 4.1. Scale Expansion Equation
When higher precision is demanded by a downstream workflow ($$z \to z + 1$$), the input state to the resolution transition is identically $$r_z$$:

$$r_z = \Big( d_{z+1} \cdot \delta_{z+1}(d) \Big) + r_{z+1}$$

**[v1.3.0 — CANDIDATE, Review Integration Segment 2 Point 2]** Notation discipline (No-Implicit Rule). The cascade and the canonical tuple use two distinct, explicitly related quantities:

- **Incremental digits** $$d_k \in \{0, 1, \dots, \kappa(k+1)/\kappa(k) - 1\}$$ are the per-step quotients produced by the cascade, with $$d_0 \equiv q_0$$. The cascade equation above is stated over incremental digits.
- **Consolidated quotient** $$q_z$$ is the single self-contained magnitude carried by the canonical leaf tuple §3:

$$q_z \;=\; \sum_{k=0}^{z} d_k \cdot \frac{\kappa(z)}{\kappa(k)}$$

- Total metric information is conserved identically in both forms:

$$\mathcal{I}_{\mathrm{total}}(X_d) \;=\; \sum_{k=0}^{z} \Big( d_k \cdot \delta_k(d) \Big) + r_z \;=\; q_z \cdot \delta_z(d) + r_z$$

The consolidated form is the tuple payload (a leaf tuple determines its value without ancestor tuples); the telescoped form is the derivation path recorded in lineage. The earlier presentation, which used the single symbol $$q_z$$ in both roles, is corrected.

- **Zoom alignment (mixed-$$z$$ operations).** Binary operations on tuples with $$z_A \lt z_B$$ first deepen the shallower tuple to $$z_B$$ (metered; the deepening consumes $$r_{z_A}$$ per the cascade above and emits no drift). Deepening the shallower tuple is the only admissible alignment; shallowing the deeper tuple is prohibited, as it would discard residual information (dissipative truncation, §5.4).

### 4.2. Terminal Exactness Invariant

If a state evaluation yields a remainder equal to the local causal origin:

$$r_z = Q(0)$$

the representation is algebraically exact.

1. **Information Invariance:** For all subsequent scales $$k \gt 0$$, $$d_{z+k} \equiv 0$$ and $$r_{z+k} \equiv Q(0)$$.
2. **Deterministic Early Halting:** Evaluating $$z+1$$ when $$r_z = Q(0)$$ yields zero entropy reduction ($$\Delta I = 0$$); the loop stops at the first such $$r_z = Q(0)$$ and no further scale is evaluated. Under the **Metric Invariant** ([`docs/simemp.md`](/simemp.html) §3.1), spending compute budget on idempotent iterations is forbidden.
3. **Receipt Emission:** The simemp-gateway intercepts this state and emits an immutable terminal receipt:
   - **Terminal Receipt:** `RECEIPT_TERMINAL_EXACTNESS`  
     `⟨ Status: SUCCESS, Zoom: z, Remainder: Q(0), ConsumedWork: 0 ⟩` (the earlier `SUCCESS_EXACT` label is an informal exactness description, not a sealed Axiom-6 terminal status)

### 4.3. Canonical Zoom Normalization **[v1.3.0 — CANDIDATE]**

**[Review Integration Segment 4 Point 7]** Requirement-style identity — equality of values is equality of commitment hashes — holds across zoom levels only if values are hashed at a canonical zoom. Qm therefore fixes: a value that achieves exactness (collapsed residual, §3.4 form 1) is **re-expressed at its canonical minimal zoom** $$z_{\mathrm{min}}$$ — the smallest declared zoom at which the value attains Terminal Exactness — before any commitment hash is computed or compared. The re-expression is a deterministic re-canonicalization billed to the calling operation (never silent, never free-floating): two tuples denoting the same value at different zooms normalize to one commitment, so $$\mathcal{H}(A) = \mathcal{H}(B) \iff A \equiv B$$ holds zoom-invariantly. Tuples carrying unexpanded residual handles (§3.4 form 2) are never normalized across zooms; their equality claims are deferred to explicit metered zoom resolution (§6, §7).

**Constructive `z_min` reduction [v1.4.1].** For a terminal-exact tuple `(q_z, r_z, z)` with `r_z = Q(0)`, the canonical minimal zoom is computed by a deterministic recurrence over the resolution schedule `κ` declared by the active DCC profile (§3.3). Let `ρ(z) = κ(z) / κ(z-1)`: `ρ = 2` for `Dyadic` (`κ(z) = 2^z`), `ρ = 10` for `Decimal` (`κ(z) = 10^z`), and `ρ = z+1` for `Factorial` (`κ(z) = (z+1)!`). While `z > 0` and `r_z = Q(0)`, divide `q_z` by `ρ(z)` as long as the division is exact (`q_z ← q_z / ρ(z)`), then set `z ← z-1` and repeat; stop when `r_z ≠ Q(0)`, when `z = 0`, or when the division is no longer exact. The resulting `z` is `z_min`; an exact zero (`q_z = Q(0)` and `r_z = Q(0)`) collapses directly to `z_min = 0`. Every step is a deterministic re-canonicalization billed to the calling operation and changes the representation only, never the value, so the hash after reduction is the unique zoom-invariant commitment of §4.3.

**Zoom sign and QnIR lowering [v1.4.1].** The convention `δ_z = Q(1)/κ(z)` fixes `δ_z` as a **positive** scale subdivision at zoom `z`. QnIR's binary `ZOOM=4` word denotes the exact dyadic quantity `m·2^z` (`docs/qnir_semantics.md` §2.3, frozen), while at the `Dyadic` schedule `κ(z) = 2^z` so a Qm leaf is `σ · q_{z_min} · 2^{-z_min}`. The two conventions therefore differ in sign, and a Qm dyadic leaf lowers to QnIR with the **negated** exponent `z_qnir = -z_min`: encoded as an `INT_NEG` magnitude word for `z_min > 0` and as `INT_POS 0` for `z_min = 0`, with odd mantissa `σ · q_{z_min}` — never `+z_min`. Under that negation `(σ · q_{z_min}) · 2^{z_qnir} = σ · q_{z_min} · 2^{-z_min}` reproduces the leaf exactly, so the lowering is sign-correct and lossless. `Decimal` and `Factorial` schedules are not powers of two: no exponent-only `ZOOM=4` word can denote their leaves, so those leaves lower to QnIR **exact integer / `TUPLE` rationals** (numerator and denominator as exact integer words, canonicalized under §3.6's binary radix), never to dyadic `ZOOM=4` words. This keeps the zoom sign convention uniform across schedules without asserting a false binary denotation.

---

## 5. Elementary Morphisms (R-Algebra)

Arithmetic in $$\mathrm{Qm}$$ operates over discrete tuples rather than continuous fields. All magnitude arithmetic below operates over the constructed naturals of §3.6; no operation references an unconstructed domain.

### 5.1. Addition and Subtraction
Addition is exact vector concatenation along axis $$d$$. Subtraction is addition composed with geometric reflection:

$$A - B \equiv A + \mathcal{I}_d(B)$$

Given $$A = \langle \sigma_A, q_A, z, r_A, d \rangle$$ and $$B = \langle \sigma_B, q_B, z, r_B, d \rangle$$ (first aligned to a common zoom per §4.1):

Step 1: Absolute values and remainders are combined over the common quantum $$\delta_z(d)$$:

$$\mu_{\mathrm{exact}} = (\sigma_A q_A \cdot \delta_z + \sigma_A r_A) + (\sigma_B q_B \cdot \delta_z + \sigma_B r_B)$$

Step 2: The result is partitioned into discrete quotient $$q_C$$, residual remainder $$r_C$$, and orientation $$\sigma_C$$:

$$q_C = \left\lfloor \frac{\lvert \mu_{\mathrm{exact}} \rvert}{\delta_z} \right\rfloor$$

$$r_C = \lvert \mu_{\mathrm{exact}} \rvert - (q_C \cdot \delta_z)$$

$$\sigma_C = \mathrm{sgn}(\mu_{\mathrm{exact}})$$

### 5.2. Multiplication
Multiplication scales magnitude and composes orientation parity:

$$\sigma_C = \sigma_A \otimes \sigma_B$$

$$\oplus \otimes \oplus = \oplus, \quad \ominus \otimes \ominus = \oplus, \quad \ominus \otimes \oplus = \ominus, \quad \odot \otimes \sigma = \odot$$

The unscaled magnitude is calculated constructively:

$$\mu_{\mathrm{exact}} = (q_A \cdot \delta_z + r_A) \times (q_B \cdot \delta_z + r_B)$$

The resulting unscaled quantity collapses to $$\langle \sigma_C, q_C, z, r_C, d \rangle$$ via Diophantine resolution.

### 5.3. Division as a Constrained Diophantine Equation

Division in $$\mathrm{Qm}$$ is defined not as an unconstrained rational projection, but as a bounded constraint equation. For any input pair $$A$$ and $$B$$, the morphism determines quotient $$C$$ and remainder $$R$$ satisfying:

$$A = (B \times C) + R$$

**[v1.3.0 — CANDIDATE, Review Integration Segment 2 Point 4]** The bound $$0 \le \lvert R \rvert \lt \lvert B \rvert$$ constrains only magnitude; without fixing the orientation $$\sigma_R$$ of the remainder, two distinct solutions exist whenever $$B \nmid A$$ and negative orientations are involved (Euclidean floor division vs. truncation toward zero), violating dependencies-determinism. $$\mathrm{Qm}$$ therefore fixes the **Euclidean orientation** as part of the constraint system:

$$A = (B \times C) + R, \qquad B \neq Q(0), \qquad 0 \le R \lt \lvert B \rvert, \qquad \sigma_R \equiv \oplus$$

- **Remainder orientation:** $$\sigma_R \equiv \oplus$$ always. The remainder is a non-negative unsigned metric residual, matching the residual convention of §3.4 exactly — no additional orientation field is introduced on $$R$$ (minimal implicit state).
- **Quotient determination:** $$C$$ is uniquely determined by the constraint equation; $$\sigma_C = \mathrm{sgn}(C)$$, with the **signed-zero guard** $$\sigma_C \to \odot$$ whenever $$C = Q(0)$$ (which occurs exactly when $$\lvert A \rvert \lt \lvert B \rvert$$; §3.1).
- **Exact-division parity:** when $$R = Q(0)$$, the parity composition of §5.2 holds identically: $$\sigma_C = \sigma_A \otimes \sigma_B$$.
- **Uniqueness:** for every sign combination of $$\sigma_A, \sigma_B$$ there is exactly one pair $$(C, R)$$ satisfying the four conditions above. The solution space is a singleton, so the morphism is a function, not a relation.
- **Orientation closure (§5.1-§5.3):** §5.1-§5.2 state magnitude and orientation separately (sign-magnitude reading); this section's Euclidean remainder is the canonical closure, and where the two readings differ the Euclidean orientation fixed here governs.

**BOC record (division orientation).** Euclidean orientation was selected over truncated-toward-zero orientation. Both yield unique solutions; Euclidean wins under BOC because its remainder is always a non-negative unsigned residual (collapsing onto the §3.4 tuple convention with zero extra state, satisfying the Tier-1 Metric invariant), at the cost of one $$\mathrm{sgn}$$ evaluation for $$\sigma_C$$ (constant work, already inside the metered dispatch cost of the division morphism).

**Linear division vs. general Diophantine search (scope separation).** Linear Euclidean division — the constraint equation above — is polynomial-time in the bit length of $$A$$ and terminates in exact $$(C, R)$$ always. It must not be conflated with general non-linear Diophantine polynomial equations (`OP_ROOT` domains, the Hilbert's Tenth / DPRM territory), which are handled exclusively by the height-bounded search discipline below.

#### Height-Bounded Totality

Classical Diophantine equations over unmetered spaces ($$\mathbb{Z}, \mathbb{Q}$$) inherit algorithmic undecidability under Hilbert's Tenth Problem. In $$\mathrm{Qm}$$, this undecidability is addressed structurally across three physical constraints:

**Logarithmic Height Boundedness:** In arithmetic geometry, the logarithmic height measures physical bit complexity, bounded for coprime $$u, v$$ by

$$h(u/v) = \mathrm{max}\big(\mathrm{log}\,\mathrm{max}(\lvert u \rvert, \, Q(1)), \, \mathrm{log}\,\mathrm{max}(\lvert v \rvert, \, Q(1))\big) \le H_{\mathrm{max}}$$

**[v1.3.0 — editorial]** The $$\mathrm{max}(\cdot, Q(1))$$ guard removes the log-origin singularity at $$u = Q(0)$$ present in the earlier form. Under the metric-envelope, every Diophantine evaluation operates within an explicit height ceiling $$H_{\mathrm{max}}$$ and work budget $$W_{\mathrm{budget}}$$.

**Finite State Space (Northcott's Theorem):** By Northcott's theorem, the set of rational coordinates of bounded height is strictly finite:

$$\mathrm{Card}\big(\{ x \in \mathbb{Q} \colon h(x) \le H_{\mathrm{max}} \}\big) \lt \infty$$

Therefore, candidate solutions in $$\mathrm{Qm}$$ inhabit a finite discrete lattice rather than an unmetered void.

**Deterministic Totality (Termination, Not Decidability) — [v1.3.0, renamed from "Deterministic Decidability" per Segment 2 Point 4 / Objection 4]:** A height-bounded evaluation is **total by budget**: it either terminates with an exact quotient-remainder pair, reaches Terminal Exactness ($$R = Q(0)$$), or halts unconditionally upon budget exhaustion via Metric Exhaustion (Axiom 6), emitting `RECEIPT_BUDGET_EXHAUSTED`.

**[v1.3.0 — semantic refinement]** Exhausting the Northcott height box (a candidate space of cardinality $$\mathcal{O}(e^{2 H_{\mathrm{max}}})$$) **buys guaranteed termination — it does not constitute a proof of algebraic impossibility.** Accordingly:

- Bounded-search exhaustion emits `RECEIPT_BUDGET_EXHAUSTED` with reason code `HEIGHT_BOX_EXHAUSTED`;
- the terminal status `NO_SOLUTION` is **reserved for constructive impossibility proofs** (e.g., parity obstructions such as the 1D even-root argument of §5.5.IV, or the negative-factorial argument of §5.6.III), never for mere exhaustion of a declared search box.

This distinction is normative across the corpus: conflating bounded search failure with impossibility is a semantic drift and is rejected at gateways.

#### Terminal Rejection

Attempted division by origin $$Q(0)$$ violates the DCC constraint and is intercepted deterministically at the gateway, emitting the immutable receipt `RECEIPT_DIVISION_BY_ZERO_REJECTED` with sealed Axiom-6 terminal status `REJECTION_BY_GATEWAY` and code `ERR_DIV_ZERO` (the earlier bare `REJECTED` label is not a sealed status; `docs/abstractionLayers.md` §3.6).

### 5.4. Remainder Depth and Dissipative Truncation
When recursive compositions cause the symbolic tree of $$r_C$$ to exceed the Metric Envelope ceiling $$\mathrm{Depth}_{\max}$$:
1. Silent truncation is prohibited under the no-implicit-rule.
2. Execution halts or emits an explicit dissipative receipt:
   - **Dissipative Truncation Receipt:** `RECEIPT_REMAINDER_TRUNCATION`  
     `⟨ Status: EXPRESSION_TOO_COMPLEX, LostResidual: r_C, ExportedEntropy: ΔS ⟩` (sealed Axiom-6 registry; the earlier `DISSIPATIVE_SINK` label is not a sealed status, `docs/abstractionLayers.md` §3.6)

### 5.5. Exponentiation and Radical Morphisms

Exponentiation and root extraction are formalized as constrained morphisms that operate with explicit thermodynamic bounds and dimensional parity governance:

#### I. Integer Exponentiation as a Bounded Monoidal Fold
For integer exponents $$B \in \mathbb{N}_{\le H_{\mathrm{max}}}$$ (constructed per §3.6, exact at zoom $$z = 0$$), exponentiation is an iterative multiplicative fold over the positive monoid $$(\mathcal{Q}^+, \times, Q(1))$$ under Node Class 4 (`OP_FOLD`):

$$A^B = \prod_{j=1}^B A$$

Evaluated at Layer 3 under `OP_FOLD`. The memory footprint expands linearly with the exponent: $$h(A^B) = B \cdot h(A) \le H_{\max}$$, evaluated on the reduced coprime form of $$A$$. The bound is tight for $$|A| \gt Q(1)$$; the identity base $$A = Q(1)$$ satisfies $$Q(1)^B = Q(1)$$ (height $$1$$) for every exponent $$B$$, and a negative base carries the §5.5.II parity sign (odd $$B$$ flips $$\sigma$$, even $$B$$ preserves it) without changing the height. If the resulting bit size exceeds the metric envelope ceiling, compilation halts with `RECEIPT_EXPRESSION_TOO_COMPLEX`.

#### II. Negative Exponents as Rational Pairs
Negative powers do not invoke floating-point arithmetic; they map to exact rational inversion pairs under the Node Class 1 ordered call `OP_RATIO(Q(1), A^B)`:

$$A^{-B} \equiv \frac{Q(1)}{A^B}$$

Projected onto scale lattices at zoom $$z$$ with exact remainder conservation ($$r_z$$). If the base is negative ($$\ominus A$$), the resulting sign is determined by the parity of exponent $$B$$ via secondary anchor $$Q(2)$$ (`DCC_ANCHOR_Q2_PARITY_v1`):

$$\sigma_{\mathrm{result}} = \begin{cases} 
\oplus & \mathrm{if} \; B \in \mathcal{Q}_{\mathrm{even}} \\ 
\ominus & \mathrm{if} \; B \in \mathcal{Q}_{\mathrm{odd}} 
\end{cases}$$

The resulting rational is reduced to the canonical form of §5.7 before hashing.

#### III. Boundary Exponent Identities
Under the no-implicit-rule, boundary conditions are strictly evaluated:
- **Zero Exponent Identity ($$A \neq Q(0)$$):** For any non-zero base, $$A^{Q(0)}$$ represents the empty monoidal product, collapsing to the multiplicative identity $$Q(1)$$. Evaluated in $$\mathcal{O}(1)$$ via q-bypass, emitting `RECEIPT_BYPASS_IDENTITY` at zero metric cost ($$\Delta W = 0$$).
- **Indeterminate Origin Power ($$Q(0)^{Q(0)}$$):** An unparameterized $$0^0$$ evaluation is prohibited across gateways. Unless the calling profile carries an explicit contract (`DCC_ZERO_EXPONENT_v1`), execution halts with `RECEIPT_INDETERMINATE_ORIGIN_EXPONENT`.
- **Negative Origin Power ($$Q(0)^{-k}$$):** Evaluating $$Q(0)^{-k} \equiv Q(1) / Q(0)^k$$ requires division by origin $$Q(0)$$, terminating immediately with `RECEIPT_DIVISION_BY_ZERO_REJECTED`.

#### IV. Radical Morphisms and Dimensional Promotion
Roots are defined constructively as polynomial Diophantine equations under `OP_ROOT`:

$$\sqrt[n]{A} \implies \mathrm{Find} \; X \quad \mathrm{such} \; \mathrm{that} \quad X^n - A = Q(0)$$

- **Singularity of Root Zero ($$\sqrt[Q(0)]{A}$$):** Expressed as rational exponent $$A^{\frac{Q(1)}{Q(0)}}$$, extracting the $$Q(0)$$-th root requires division by origin in the exponent denominator. The gateway halts execution with `RECEIPT_DIVISION_BY_ZERO_REJECTED`.
- **Odd Roots of Negative Scalars ($$n \in \mathcal{Q}_{\mathrm{odd}}$$$):** Because an odd number of spatial reflections preserves negative orientation ($$\ominus^n = \ominus$$), odd roots of negative quantities are algebraically closed within 1D discrete space ($$\mathcal{Q}_1$$). For example, $$\sqrt[3]{\ominus 8} = \ominus 2$$ under Terminal Exactness.
- **Even Roots of Negative Scalars ($$n \in \mathcal{Q}_{\mathrm{even}}$$$):** In 1D scalar space, no orientation satisfies $$\sigma \otimes \sigma = \ominus$$. An attempt to compute $$\sqrt{\ominus A}$$ in 1D is intercepted by the gateway and promoted to Dimension 2 ($$d_2$$) as an oriented planar bivector blade in Clifford Geometric Algebra ($$\mathcal{C}\ell_{p,q}$$):

$$\sqrt{\ominus Q(1)} \implies \vec{e}_1 \wedge \vec{e}_2 \quad (\mathrm{where} \; (\vec{e}_1 \wedge \vec{e}_2)^2 = -Q(1))$$

  **[v1.3.0 — CANDIDATE, boundary restriction per Review Integration Segment 2 Point 4]** The 1D→2D bivector promotion is sound **for the square root only** ($$n = Q(2)$$) in Euclidean signature $$\mathcal{C}\ell_{2,0}$$, where $$(\vec{e}_1 \wedge \vec{e}_2)^2 = -Q(1)$$. It does **not** extend to higher even roots $$n \ge Q(4)$$: any pure bivector blade $$\beta \,(\vec{e}_1 \wedge \vec{e}_2)$$ satisfies $$\big(\beta \,(\vec{e}_1 \wedge \vec{e}_2)\big)^4 = +\,\beta^4\, Q(1) \ge Q(0)$$ — a non-negative scalar, never a negative one. Fourth and higher even roots of negative scalars are **mixed-grade rotors (spinors)** in the even subalgebra (e.g. $$\sqrt[4]{\ominus Q(1)} = \big(Q(1) \pm \vec{e}_1 \wedge \vec{e}_2\big) \times \mathrm{r}_{\sqrt{2}}$$, coupled to `DCC_ANCHOR_SQRT2_v1`), which exist only inside frames whose declared signature $$\eta$$ provides adjoining axes with $$\eta_{i,i}\,\eta_{j,j} = \oplus$$ (Lorentzian $$\mathcal{C}\ell_{1,1}$$ spacetime bivectors square to $$+Q(1)$$ and cannot serve). Such promotion crosses into Qm Degree 2 ([`docs/qm_geometry.md`](/qm_geometry.html)). At Degree 1, an even root $$n \ge Q(4)$$ of a negative scalar is intercepted deterministically: if the calling DCC profile declares a supporting frame, the gateway routes the metered promotion to Layer 3; otherwise it emits `RECEIPT_DIMENSIONAL_BUDGET_EXHAUSTED` with reason code `FRAME_SIGNATURE_INSUFFICIENT`. This receipt binds to the sealed Axiom-6 terminal status `EXPRESSION_TOO_COMPLEX` (registered as item 5 of the circuit-breaker registry in `docs/qnPrimitive.md` §5.9); it introduces no new terminal status. No heuristic fallback exists.

#### V. The Chiral Optimization Duality
Powers and roots form a **Chiral Morphism Pair** along the causal execution arrow **[v1.4.0 — CANDIDATE]**:
- Forward powers collapse geometric grades ($$I_2^2 \to -Q(1)$$) and compute in feed-forward polynomial steps. Small integer powers fall below the two-axis admission margins of §5.6.II — margin failures and ties resolve to Direct Compute, the declared fallback — executing directly on ALUs without hash-table probes.
- Inverse roots expand geometric grades ($$\sqrt{\ominus Q(1)} \to I_2$$) and require bounded Diophantine lattice searches, so the declared cost model and declared latency bound of a root evaluation grow steeply with the requested grade — roots are typically strong candidates on the work axis. Admission is nonetheless decided solely by the canonical two-axis predicate of §5.6.II: a work-axis advantage alone is inadmissible, and the Q(reuse) lookup is taken only when the latency axis clears its declared margin as well ([`docs/simemp.md`](/simemp.html) §4.4, the consequentiality constraint). No root lookup is admitted by default.

### 5.6. Discrete Factorial and Combinatorial Morphisms

The factorial operator is formalized in $$\mathrm{Qm}$$ as an iterative discrete monoidal fold over the positive integer monoid $$(\mathcal{Q}^+, \times, Q(1))$$ under Node Class 4 (`OP_FOLD`):

$$n! = \prod_{j=1}^n j$$

#### I. Boundary Identifications and $\mathcal{O}(1)$ Bypasses
The factorial morphism exhibits three canonical identity states in the range $$Q(0) \dots Q(2)$$:
- **Empty Product Identity ($$Q(0)!$$):** In monoid theory, an empty product evaluates to the multiplicative identity $$Q(1)$$. Handled in $$\mathcal{O}(1)$$ via q-bypass, emitting `RECEIPT_BYPASS_IDENTITY` at zero metric cost ($$\Delta W = 0$$).
- **Unit Invariant ($$Q(1)!$$):** Evaluates identically to $$Q(1)$$. Bypassed in $$\mathcal{O}(1)$$ via $$Q(\text{bypass})$$ ($$\Delta W = 0$$).
- **Fixed-Point Invariant ($$Q(2)!$$):** $$2$$ is the unique positive integer satisfying $$n! = n$$. Recognized as an algebraic fixed-point identity in `OP_BYPASS` (canonical contraction suite; the former umbrella name `OP_REWRITE` is a deprecated alias per `docs/qnPrimitive.md` §1.16), bypassing execution in $$\mathcal{O}(1)$$ ($$\Delta W = 0$$).

#### II. Thermodynamic Optimization Boundary
Under the **Metric Existential Invariant**, optimization morphisms adhere to the canonical two-axis admission predicate ([`docs/qnPrimitive.md`](/qnPrimitive.html) §1.15/§5.9, instantiated over the [`docs/simemp.md`](/simemp.html) §4.4 envelope) **[v1.4.0 — CANDIDATE]**:

`Admit(Q(reuse)) ⟺ ( ΔW_compute > κ_dcc · (τ_U[tier(h)] + ε_U) ) ∧ ( Δt_compute_bound > κ_t · (τ_t[tier(h)] + ε_t) )`

- **Degenerate boundary (`n ≤ 2`):** For `Q(0)`, `Q(1)`, and `Q(2)`, the identity class of §5.6.I fires first under the causal precedence `Q(bypass) ≺ Q(reuse) ≺ Direct Compute`: the bypass resolves the evaluation at zero metric cost, so `Q(reuse)` is never reached. Independently, the declared direct path costs zero, so both axis conjunctions of the predicate fail by the floor rule — admission is rejected even in the bypass's absence.
- **Fold-recurrence corollary (`k ≥ 3`):** For `k ≥ 3`, factorial computation satisfies `Q(k)! = Q(k) × Q(k-1)!`. The declared cost model prices direct evaluation of `Q(k-1)!` at (k-2) cumulative multiplications of monotonically growing height, while the reuse path executes a single multiplication plus the declared lookup charge of the Admission Ledger ([`docs/qnPrimitive.md`](/qnPrimitive.html) §5.9). Because both declared bounds of the direct path grow monotonically in `k` while `τ_U[tier(h)]`, `τ_t[tier(h)]`, the gateway slacks, and the advantage margins are fixed declared constants of the profile, the predicate's verdict on the fold recurrence is a **machine-derived threshold** `k*` **[v1.4.0 — CANDIDATE]**: for `k ≥ k*` the conjunction holds and the runtime retrieves the existing hash commitment of `Q(k-1)!`, executing a single multiplication; for `k < k*` the runtime executes direct computation. `k*` is derived deterministically at DCC declaration time from the profile's declared cost model, the touched tier's declared bounds, and the declared margins — never sampled at runtime. It is not a canon-fixed constant: a profile whose declared model yields `k* = 3` reproduces the historical blanket behavior, but as a derived per-profile quantity, not a rule of canon.

#### III. Non-Existence of Negative Factorials
The factorial recurrence relation is given by:

$$(n - 1)! = \frac{n!}{n}$$

Extending this relation to negative integers requires dividing by local genesis origin $$Q(0)$$:

$$(-1)! = \frac{0!}{0} = \frac{Q(1)}{Q(0)}$$

$$\forall k \in \mathcal{Q}^+, \quad (-k)! = \frac{Q(1)}{Q(0) \times \prod_{j=1}^{k-1} (-j)}$$

Because division by origin $$Q(0)$$ is an absolute constitutional prohibition in $$\mathrm{Qm}$$ (§5.3), and actual infinite poles are non-realizable under **Axiom 2**, the factorial of a negative integer cannot exist. Any attempt to compute $$(\ominus k)!$$ is intercepted deterministically at the SIMEMP Gateway, emitting `RECEIPT_DIVISION_BY_ZERO_REJECTED`. This is a constructive impossibility proof; per §5.3 the terminal status recorded is within the closed set (division rejection), and the argument — not a bounded-search outcome — is what licenses the impossibility claim.

### 5.7. Canonical Negative Rationals **[v1.3.0 — CANDIDATE]**

**[Review Integration QO-4, part 3]** Negative rationals require no separate ring construction. A negative rational is canonically the composition of an orientation $$\sigma \in \{\ominus, \odot, \oplus\}$$ (§3.1) with a coprime positive rational pair:

$$\langle \sigma, \, p/q \rangle \quad \mathrm{with} \quad (p, q) \in \mathbb{N}_{\le H_{\mathrm{max}}} \times \mathbb{N}_{\le H_{\mathrm{max}}}, \quad q \gt Q(0), \quad \mathrm{gcd}(p, q) = Q(1)$$

where both $$p$$ and $$q$$ are artifacts constructed per §3.6. The GCD is computed exactly by the Euclidean division of §5.3 (iterated remainder sequence), so coprimality is enforced at formation time, not asserted. Any operation producing a non-reduced pair re-canonicalizes it before hashing: one commitment exists per rational value (content-addressed identity). Signed zero is structurally unreachable: $$p = Q(0)$$ collapses the pair to the origin form $$\odot\, Q(0)$$ (§3.1). Negative rationals constructed this way complete the bridge $$\mathbb{N}_{\le H_{\mathrm{max}}} \to \mathbb{Q}$$ inside the artifact model: orientation supplies the sign, `OP_RATIO` pairs supply the magnitude, and the zoom/remainder telescope (§4) supplies the projective evaluation — no float, no imported primitive, no unbounded denominator (height ceiling $$H_{\mathrm{max}}$$ applies to the reduced pair).

---

## 6. Relational Decidability and Positional Ordering

Ordering on dimension $$d$$ is positional, evaluated over bounded constructive enclosures.

**[v1.3.0 — CANDIDATE, Review Integration Segment 2 Point 4]** The enclosure of the tuple $$\langle \sigma_A, q_A, z, r_A, d \rangle$$ at zoom $$z$$ is **sign-aware** and is determined by the **typed form of the residual** (§3.4). The earlier interval form $$I(A) = [q_A \cdot \delta_z + r_A, \, q_A \cdot \delta_z + r_A + \epsilon_z]$$ is retired: it embedded the exact conserved residual inside an enlarged uncertainty width (double-counting) and relied on an undefined symbol $$\epsilon_z$$. The corrected enclosures are:

**Collapsed residual (§3.4 form 1) — the value is exact:**

$$I_z(A) = \big[\, \sigma_A \cdot (q_A \cdot \delta_z + r_A), \; \sigma_A \cdot (q_A \cdot \delta_z + r_A) \,\big] \qquad (\text{point interval})$$

**Residual commitment handle (§3.4 form 2) — the value is enclosed within one zoom cell:**

$$I_z(A) = \begin{cases} 
\big[\, q_A \cdot \delta_z, \; (q_A + 1) \cdot \delta_z \big) & \mathrm{if} \; \sigma_A = \oplus, \; r_A \neq Q(0) \\[4pt]
\big( -(q_A + 1) \cdot \delta_z, \; -q_A \cdot \delta_z \big] & \mathrm{if} \; \sigma_A = \ominus, \; r_A \neq Q(0) \\[4pt]
\big[\, Q(0), \; Q(0) \,\big] & \mathrm{if} \; \sigma_A = \odot
\end{cases}$$

The positional order relation is then:

$$\mathrm{Rel}(A, B) = \begin{cases} 
A \lt B & \mathrm{if} \; \sup I_z(A) \lt \inf I_z(B) \;\lor\; \big(\sup I_z(A) = \inf I_z(B) \;\land\; I_z(A) \cap I_z(B) = \emptyset\big) \\
A \gt B & \mathrm{if} \; \inf I_z(A) \gt \sup I_z(B) \;\lor\; \big(\inf I_z(A) = \sup I_z(B) \;\land\; I_z(A) \cap I_z(B) = \emptyset\big) \\
A \equiv B & \mathrm{if} \; \text{both residuals collapsed and } \mathcal{H}(A) = \mathcal{H}(B) \text{ after §4.3 normalization} \\
\mathrm{Indeterminate} & \text{otherwise (the relation is total over all remaining pairs)}
\end{cases}$$

The strict-endpoint disjuncts close the shared-boundary gap: when `sup I_z(A) = inf I_z(B)` (or `inf I_z(A) = sup I_z(B)`) but the half-open/closed cells do not intersect, the ordering is decided rather than left undefined. Ordering is checked before equivalence, so an equal collapsed pair (whose point cells share their single endpoint) still reaches `A ≡ B`; the final `otherwise` branch covers every remaining pair, making `Rel` total without heuristic tie-breaking.

When intervals overlap such that inequality cannot be constructively decided at zoom $$z$$, $$\mathrm{Qm}$$ forbids heuristic tie-breaking. It emits the deterministic receipt `ORDERING_INDETERMINATE_AT_ZOOM`. To resolve ordering, the caller must allocate additional compute budget to deepen zoom resolution ($$z \to z + \Delta z$$), which expands the handle residuals (§3.4 form 2) through the metered cascade of §4.1 — narrowing the enclosures by construction, never by estimation.

---

## 7. Interaction with Qexpr and Derivation of Higher Mathematics

```
          UNEVALUATED SYMBOLIC AST (Layer 3)
    Qexpr = ⟨ ExpressionTree, z, r, d, DCC, Identity, Lineage ⟩
                               │
                               ▼
          COMPILATION / COLLAPSE ENGINE (Totality by Budget)
    Evaluated deterministically via Qm Morphisms (§5)
                               │
                               ▼
          COLLAPSED CONSTRUCTIVE LEAF (Canonical State)
    ⟨ σ, q_z, z, r_z, d ⟩  +  Signed Remainder Receipt
```

### 7.1. The Boundary Between Qexpr and Qm
- **Qexpr (Symbolic CAE-DAG):** Encapsulates unevaluated algebraic expressions, rational functions, and multi-step operator trees. It carries the symbolic structure before execution.
- **$$\mathrm{Qm}$$ (Evaluation Engine & Leaf):** Defines the concrete algebraic reduction rules that collapse Qexpr trees into discrete $$\langle \sigma, q_z, z, r_z, d \rangle$$ tuples at compilation time (qnlang $$\to$$ qnir). The residual commitment handle of §3.4 (form 2) is the sanctioned exception path by which a Layer-2 leaf references an unresolved Layer-3 generator — as a commitment, resolved only through metered `OP_ZOOM` crossings (§4.1, §6).

### 7.2. Derivability of Real-World Mathematics
All computable real-world mathematics derives systematically from this foundation:
1. **Multi-dimensional Vector Spaces:** Constructed by parameterizing orthogonal sets of axes $$\{d_1, d_2, \dots, d_n\}$$, giving rise to Clifford geometric algebras ($$\mathcal{C}\ell_{p,q}$$) without non-deterministic trigonometric float approximations ([`docs/qm_geometry.md`](/qm_geometry.html)).
2. **Calculus Without Infinities:** Replaces continuous infinitesimals ($$\epsilon \to 0$$) with discrete differences over lattice quanta $$\Delta X / \delta_z(d)$$, yielding exact discrete exterior calculus ([`docs/qm_calculus.md`](/qm_calculus.html)).
3. **Transcendental Constants ($$\pi, e$$):** Represented as symbolic Qexpr continued fraction operators ([`docs/qexpr.md`](/qexpr.html) §4.3). Evaluated at zoom $$z$$, they emit an exact rational quotient $$q_z$$ and a conserved residual $$r_z$$ satisfying exact Diophantine bounds.
4. **Arbitrary Natural and Rational Magnitudes:** Constructed inside the artifact model by the radix-anchor morphism (§3.6) and the canonical rational pairs (§5.7) — closing the single-digit ceiling of Category A without importing unconstructed primitives.

---

## 8. Structural Indirection: Q(anchor) in Qm

To prevent cascading structural collapse across dependent mathematical workflows, high-centrality mathematical primitives are formalized as Q(anchor) entities (`docs/_data/glossary/architecture.yml`):

$$\chi(\alpha) = \frac{\lvert \mathcal{C}^+(\alpha) \rvert}{\lvert \mathcal{V} \rvert} \ge \Theta_{\chi}$$

```
                         CONCRETE INSTANTIATION (Fragile)
 [ Concrete Morphism ] ══════════════════════════════► [ 10,000 Dependent Qn ]
 (Revocation/Patch = Immediate Invalidation of All Downstream Lineage)

                     STRUCTURAL INDIRECTION (Robust)
 ┌──────────────────────┐
 │ Abstract DCC Anchor  │ ───────────────────────────► [ 10,000 Dependent Qn ]
 └──────────┬───────────┘                               (Causal Cones Preserved)
            │
            ├─► Morphism Implementation v1 (Canonical)
            │
            └─► Morphism Implementation v2 (Accelerated Replacement)
```

1. **Anchored Interfaces:** Critical operations (the division constraint, sign reflection, canonical unit $$\delta_z$$, and the $$\kappa(z)$$ resolution schedule of §3.3) expose abstract DCC contracts under structural-indirection.
2. **Downstream Isolation:** Workflows in higher layers depend upon the abstract contract, not the internal execution engine.
3. **Agility Proofs:** Upgrading an arithmetic solver or patching an algorithmic vulnerability emits a signed migration receipt without invalidating the causal lineage of historical calculations.

---

## 9. License and Invariant Lineage

This domain specification enforces the legal and operational conditions of the ssl governing the licensed-work:

1. **paternity-reference:** All derivative implementations, mathematical solvers, or compiled runtime specification files derived from $$\mathrm{Qm}$$ must embed:
   > Derived from the original work by Christophe Duy Quang Nguyen under the Scaling Source License (SSL). Parent Repository: https://github.com/cdqn5249/cdqn
2. **Anti-Patent Defense:** Royalty-free rights terminate automatically if a licensee initiates patent litigation regarding $$\mathrm{Qm}$$ arithmetic methods against the Author or community.
3. **Passive Infrastructure Safe Harbor:** $$\mathrm{Qm}$$ constitutes neutral computational infrastructure. It exercises no editorial inspection over, and makes no proprietary claim upon, sovereign user content or Payloads.

### II.6 Qs - v1.3.3

# Qs — Quang Semantics: Constructive Relational Intent and Epistemic Grounding

| Field | Specification |
|---|---|
| **Document Title** | Qs — Quang Semantics: Constructive Relational Intent and Epistemic Grounding |
| **Version** | 1.3.2 |
| **Last Updated** | 2026-11-19 |
| **Author** | Christophe Duy Quang Nguyen |
| **License** | [Scaling Source License (SSL) 1.0](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |
| **Status** | Canonical Domain Specification — Category D (Local-First Base Domain) |

---

## Revision Record (v1.3.1)

Under **Axiom 13** this is a new versioned artifact; the `Review Integration Record (v1.3.0)` and all prior tables and records are preserved verbatim. §5.3 scopes the social residual to an opaque Layer-3 commitment handle `H(α_rem)` in `qir-enc-1` `EXT` key `7`, keeping the DEL reading `[CANDIDATE / NON-PROMOTING]` until finite `W_worlds_max` / `K_max` bounds are sealed and their exhaustion receipts bound. §6 fixes the pre-seal verbalizer fee `W_verbalize(|Contract|)` inside the outer `W_gate` (recorded even on §6.2 rejection) and maps principal co-signing wait latency to the `PAUSED` lifecycle state of `docs/boc.md` §10 via an atomic checkpoint receipt before `RUNNING`. No new term includes are introduced.

## Revision Record (v1.3.2)

Under **Axiom 13** this is a new versioned artifact; the v1.3.1 record and all prior records are preserved verbatim. `Q5` sealed the grounding-class vocabulary of [`docs/qs_history.md`](/qs_history.html) §1–§2, so §4.3's artifact-level source declaration now cites **sealed** I / P / S vocabulary; §4.3 itself remains `State: CANDIDATE` under Axiom 14 and amends nothing.

| Change | Section | Source | Type |
|---|---|---|---|
| **Grounding-class vocabulary sealed (`Q5`)**: §4.3's `SourceClass` field cites the sealed I / P / S vocabulary instead of the candidate vocabulary; the invariant stays `State: CANDIDATE` | §4.3 | `Q5` — [`docs/logs/qnir/qo17-part1-layer0-calibration.md`](/logs/qnir/qo17-part1-layer0-calibration.html) | cross-file coherence |

## Revision Record (v1.3.3)

Under **Axiom 13** this is a new versioned artifact; the v1.3.2 record and all prior tables and records are preserved verbatim. This amendment resolves the verified open DeepReview v0.6 findings of this specification against `docs/simemp.md` v1.4.2, `docs/boc.md` v0.4.3, and `docs/qnPrimitive.md` v1.4.2: §6 replaces the retired scalar `argmax(SIMEMP Compliance)` selection and scalar-threshold tie-break with the two-stage BOC policy (`C_valid` Tier-1 admission, `LexKey` minimization, `docs/boc.md` §6 adjudication); §2.3 replaces the legacy zero-cost `Q(reuse)` claim with the Two-Axis Consequentiality Predicate of `docs/qnPrimitive.md` §1.15/§5.9 and a non-zero net lookup ledger charge (`W_net > 0`). No new term includes are introduced.

| Change | Section | Source | Type |
|---|---|---|---|
| **Two-stage BOC selection**: `C_valid` Tier-1 admission then `LexKey` minimization replaces the scalar compliance maximization and threshold tie-break | §6 | `AiReviewQnIRv0.6_DeepReview.md` Section II.4 item 5; `docs/simemp.md` §7 v1.4.2; `docs/boc.md` v0.4.3 | alignment |
| **`Q(reuse)` two-axis admission + non-zero ledger**: replace "zero redundant bit allocation" with the declared work/latency predicate and `W_net > 0` | §2.3 | `AiReviewQnIRv0.6_DeepReview.md` Section II.4 item 5; `docs/qnPrimitive.md` §1.15/§5.9 v1.4.2 | alignment |

## Review Integration Record (v1.3.0)

Source: [`docs/AiReviews/AiReviewQnIRv0.1.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/AiReviewQnIRv0.1.md) — transcript of the external adversarial review (Google Deep Review, October 2026) of the condensed Qn universe specification and QnIR v0.1 candidate draft. This update integrates the parser-boundary findings of that review (reviewer open question `QO-11`, Segment 3 Point 2, together with the boundary-trust verdict finding on Objection 10): the epistemic ceiling for parser-derived candidates, the Deterministic Canonical Round-Trip Paraphrase & Co-Signing Handshake, and the typed parser-boundary failure receipts. Under **Axiom 13**, this file is a new versioned artifact; no prior content is mutated in place. New constructions and semantic refinements introduced below are tagged **[v1.3.0 — CANDIDATE]** pending BOC sealing; editorial corrections are applied directly and recorded here.

| Change | Section | Reviewer source | Type |
|---|---|---|---|
| **Parser-boundary modality ceiling**: a candidate DAG produced by a natural-language parser enters the pipeline typed no higher than `MODAL_HYPOTHESIS`; direct admission at `MODAL_EMPIRICAL` or `MODAL_CONSTRUCTIVE` is barred regardless of parser-attached tags | §4.4 (new) | QO-11 / Segment 3 Point 2 | CANDIDATE |
| **Deterministic Canonical Round-Trip Paraphrase & Co-Signing Handshake** — deterministic verbalizer read-back of `DCC_INTENT_CONTRACT_v1` and $$W_{\mathrm{allowed}}$$ to the principal, Inner-Ring cryptographic co-signature required prior to `SEALED` | §6.1 (new) | QO-11 / Segment 3 Point 2 | CANDIDATE |
| **Typed parser-boundary failure receipts** — closed-catalog extension with `RECEIPT_INTENT_PARSE_AMBIGUOUS`, `RECEIPT_INTENT_MODALITY_MISMATCH`, `RECEIPT_INTENT_SCHEMA_MISMATCH`, `RECEIPT_ROUNDTRIP_CONFIRMATION_REJECTED` | §6.2 (new) | QO-11 / Segment 3 Point 2 | CANDIDATE |
| **BOC degenerate-tie discipline**: an argmax tie within the compliance threshold emits `RECEIPT_INTENT_PARSE_AMBIGUOUS` instead of silently sealing an arbitrary winner | §6 | QO-11 / Segment 3 Point 2 | CANDIDATE |
| **Logical typing of $r_{\mathrm{social}}$** — candidate deontic anchoring (contrary-to-duty obligation sub-DAG) recorded without amending §5.1 or §5.2 | §5.3 (new) | QO-11 / Segment 3 Point 2 | CANDIDATE |
| **Fixed normative axes vs. open-vocabulary lexical payload**: the ≤ 16 basis dimensions are fixed thematic axes; open-vocabulary identifiers reside as content-addressed commitments inside blade coefficients | §3.4 (new) | QO-11 / Segment 3 Point 2 (gap 3) | CANDIDATE |
| Pipeline metering note: every stage (parsing, measurement, selection, verbalization, co-signature verification) consumes finite $$U$$ under Axiom 6; billing attribution deferred to `simemp.md` | §6 | Segment 1 Point 4 (noted, deferred) | CANDIDATE |
| Editorial: "An ai model" → "An AI model" | §6 | — | editorial |
| Editorial: pre-existing 1-column overflow in the §5 Intent Contract figure (Epistemic-Scope row 81 cols vs 80-col borders); row re-padded to the uniform 80-col grid, field content preserved | §5 | — | editorial |

**Receipt-naming record (BOC).** Of the reviewer's proposed alternates, `RECEIPT_INTENT_PARSE_AMBIGUOUS` is adopted over `RECEIPT_SEMANTIC_AMBIGUITY_INDETERMINATE` (the `INTENT_PARSE` stem matches the boundary it polices and the `DCC_INTENT_CONTRACT` vocabulary of §5). The reviewer's pair `RECEIPT_INTENT_MODALITY_MISMATCH` / `RECEIPT_INTENT_SCHEMA_MISMATCH` is adopted as **two distinct receipts** rather than one, because they denote disjoint failure modes: an epistemic-scope violation (the §4 spectrum versus the contract's Epistemic Scope field) and a structural contract-validation failure, respectively. All four receipts are Qs-domain parser-boundary receipts; they are distinct from the Layer-2/3 circuit-breaker receipts registered in [`docs/qnPrimitive.md`](/qnPrimitive.html) v1.3.0 §5.9, which they neither modify nor extend.

Cross-file dependencies flagged (deferred under the one-file-at-a-time discipline, to be integrated in subsequent versioned updates): glossary registration of the four new receipt names (deferred under the standing no-dead-entries discipline of [`docs/qs_history.md`](/qs_history.html) §8); `docs/simemp.md` — formal billing attribution of gateway-crossing validation work against the invoking principal's budget (Segment 1 Point 4), to be integrated at that file's next versioned update; `docs/abstractionLayers.md` — Inner-Ring co-signature mechanics (QO-13 queue item); QnIR v0.2 — the closed receipt catalog of the candidate VM must carry the four parser-boundary receipts, and design requirement R12 ($H(\text{Intent} \mid \text{Execution}) = 0$) holds **only after** the §6.1 handshake has supplied the human-anchored Intent object.

---

## Normative References

The following documents establish the physical, structural, and legal constraints governing $\mathrm{Qs}$. If a technical conflict arises, [`simemp.md`](/simemp.html) governs; if a structural conflict arises, [`abstractionLayers.md`](/abstractionLayers.html) governs; if a legal conflict arises, [`LICENSE.md`](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) governs. References are deliberately version-unpinned: each target document's front matter carries its own authoritative version, so this specification never duplicates drift-prone patch state.

| Document | Role | Target |
|---|---|---|
| `docs/simemp.md` | Constitutional constraints, thermodynamics, and [Dependencies Determinism](/glossary.html#dependencies-determinism) | [simemp.html](/simemp.html) |
| `docs/abstractionLayers.md` | Layer architecture and [Complexity Degree Stratification](/glossary.html#complexity-degree) | [abstractionLayers.html](/abstractionLayers.html) |
| `docs/qnPrimitive.md` | Universal Envelope, operational axioms, and optimization primitives | [qnPrimitive.html](/qnPrimitive.html) |
| `docs/q0_q1.md` | Primary genesis origin [Q(0)](/glossary.html#q0) and first unit [Q(1)](/glossary.html#q1) | [q0_q1.html](/q0_q1.html) |
| `docs/qm.md` | Constructive numeric leaf substrate and Diophantine division constraints | [qm.html](/qm.html) |
| `docs/qm_geometry.md` | Multi-axial frames, Clifford geometric algebra, and float-free rotations | [qm_geometry.html](/qm_geometry.html) |
| `docs/qexpr.md` | Layer 3 Content-Addressed Expression DAG specification | [qexpr.html](/qexpr.html) |
| `docs/chronosa.md` | Emergent non-local causal intelligence and human empowerment | [chronosa.html](/chronosa.html) |
| `LICENSE.md` | Scaling Source License 1.0 governing the [Licensed Work](/glossary.html#licensed-work) | [LICENSE.md](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |

---

## 1. Epistemic Stance and Constitutional Grounding

In classical artificial intelligence, natural language processing relies on statistical correlation across continuous floating-point vectors ($\mathbb{R}^d$). Transformer models predict tokens based on statistical consensus rather than physical truth or causal provenance. Consequently, classical models suffer from hallucinations, lack causal accountability, and cannot distinguish between verified empirical facts and unanchored fiction.

In the qn computational universe, **language, meaning, and intent are not ungrounded statistical approximations**. Under [`docs/simemp.md`](/simemp.html), semantic meaning must be constructed from finite, verifiable primitives governed by dependencies-determinism:

$$H(S_t \mid \mathcal{D}(S_t)) = 0$$

Qs (Quang Semantics) formalizes language, human-machine communication, and AI agent alignment as a **constructive, multi-axial relational domain**:
* **Language is not a black-box tensor:** It is a structured graph of discrete semantic blades and relational morphisms.
* **Meaning is not statistical similarity:** It is an explicit, verifiable Intent Contract bound to human authority.
* **The Non-Rogue Invariant:** Machines and AI agents cannot originate unanchored intent; they operate strictly as delegated proxies bounded by human sovereignty and thermodynamic metric budgets.

Operational validity is verified empirically via computational-consistency. No unmeasured semantic assumption may cross a simemp-gateway.

```
          STATISTICAL MIMICRY (LLMs) vs. GOVERNED MEANING (Qs)
 Classical LLM / Transformer:
   Prompt ──► [ Unmetered Continuous Latents R^(d×d) ] ──► Probabilistic Token
   • Opaque weights (Billions of unverified parameters).
   • Meaning = Statistical similarity. Hallucinations unconstrained.
   • Violates No-Implicit Rule: H(Meaning | Reality) > 0.

 Qs Constructive Semantic Framework:
   Prompt ──► [ Candidate Parser ] ──► Structured Qexpr (CAE-DAG)
                                            │
                                            ▼ Evaluated across
                ┌───────────────────────────┼───────────────────────────┐
                ▼                           ▼                           ▼
         Qs (Semantics)              Qm (Mathematics)           Qphy (Physics)
    "What intent is bound?"     "Is it non-contradictory?"   "Can energy execute?"
                │                           │                           │
                └───────────────────────────┼───────────────────────────┘
                                            ▼
                   Sealed DCC Intent Contract + Signed Receipt
```

---

## 2. Vertical Abstraction Layer Projection of Qs

Mirroring the mathematical domain ([`docs/qm.md`](/qm.html)), qs does not reside in a single, isolated tier. It is an orthogonal vertical projection crossing the execution core ([`docs/abstractionLayers.md`](/abstractionLayers.html) §2.5):

```
                  VERTICAL PROJECTION OF Qs ACROSS THE EXECUTION CORE (L1–L3)
 ┌─────────────────────────────────────────────────────────────────────────────┐
 │ CD 3+ COMPOSITION DEPTH — beyond the execution ceiling, not a layer         │
 │ Multi-party contracts, modal epistemology (Fact vs. Fiction),               │
 │ human-agent sociology, Chronosa Outer-Ring intent synthesis.                │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ LAYER 3 — EXECUTION CEILING: Symbolic Semantic Graphs (CD 2 / Qexpr CAE-DAG)│
 │ Content-Addressed Semantic DAGs: sentences, dialogues, and contexts         │
 │ structured without floating-point drift; agnostic to generating models.     │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ LAYER 2: Governed Relational Morphisms (Complexity Degree 1)                │
 │ Atomic actions, verbs, capability delegations, and legal liability          │
 │ state transitions (preserving conserved social residuals r_social).         │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ LAYER 1: Ontological Genesis Context (Complexity Degree 0)                  │
 │ Foundational distinction between Empty Context Q(0) and Unit Intent Q(1).   │
 └─────────────────────────────────────────────────────────────────────────────┘
```

* **CD vs. Layer Note:** Complexity Degree (CD) indexes structural composition depth, not layer numbers. The LAYER 1–3 bands name the execution-core strata crossed by the Qs projection; their CD 0/1/2 labels measure composition depth accumulated at each stratum, and CD 3+ marks depth accumulated above the ceiling without implying a Layer 4.

### 2.1. Layer 1 — Contextual Genesis (Complexity Degree 0)
At layer-1, $\mathrm{Qs}$ establishes the primitive origin of meaning:
* Q(0) acts as the **Empty Context** (the unwritten page, the silent void, zero unfulfilled obligation).
* Q(1) acts as the **Unit Intent Measure** along dimensional axis $d_1$, calibrating the baseline quantum of intentional focus and thermodynamic attention.

### 2.2. Layer 2 — Governed Relational Morphisms (Complexity Degree 1)
At Layer 2, $\mathrm{Qs}$ establishes atomic relational transformations:
* Verbs, capability delegations, and authorizations executed under explicit DCC Profiles.
* Every action partitions an obligation into an authorized transition and an exact **conserved social residual ($r_{\mathrm{social}}$)**, ensuring that unfulfilled liabilities are never silently discarded.

### 2.3. Layer 3 — Symbolic Composition Graphs (Complexity Degree 2)
At Layer 3, $\mathrm{Qs}$ structures compound propositions, dialogues, and multi-agent interaction histories as **Content-Addressed Expression DAGs ([`docs/qexpr.md`](/qexpr.html))**:
* Identical semantic sub-trees and legal clauses share immutable cryptographic hashes via cae-dag hash-consing.
* Shares immutable sub-trees across the Memory Wall via Q(reuse); the optimization is admitted only under the Two-Axis Consequentiality Predicate of `docs/qnPrimitive.md` §1.15/§5.9 (declared advantage on the work and latency axes against the touched tier, margins `κ_dcc`/`κ_t`, slacks `ε_U`/`ε_t`), and its net ledger charge is non-zero (`W_net > 0`) after the lookup cost is posted.

### 2.4. CD 3+ Composition Depth — Epistemic Modality and Social Systems
Above the Layer 3 execution ceiling, $\mathrm{Qs}$ accumulates Complexity Degree 3+ composition depth — emergent social capability, not additional execution layers:
* The formal separation between physical facts and sovereign fiction via epistemic-anchorage.
* Multi-party consensus synthesized by chronosa over public road receipts.

---

## 3. Words and Grammar as Multi-Axial Clifford Blades

In $\mathrm{Qs}$, vocabulary and linguistic relationships are formalized through **Clifford Geometric Algebra ($\mathcal{C}\ell_{p,q}$)** over an orthogonal frame of semantic dimensions ([`docs/qm_geometry.md`](/qm_geometry.html) §2.1):

$$\mathcal{D}_{\mathrm{semantic}} = \{ d_{\mathrm{intent}}, \, d_{\mathrm{consent}}, \, d_{\mathrm{obligation}}, \, d_{\mathrm{temporal}}, \, d_{\mathrm{agent}}, \, \dots \}$$

```
                  LINGUISTIC CLUSTER AS CLIFFORD BLADES
 Noun Blade v_noun : Grade-1 vector along basis e_k (e.g., e_device)
 Modifier Rotor R  : Rational Cayley Rotor in plane e_i ∧ e_j (e.g., "secure")
 Transitive Verb M : Bivector contraction mapping Subject to Object
                     ⟨ v_subject ∧ M_verb,  v_object ⟩ + r_social
```

### 3.1. Nouns as Graded Vector Blades
An entity or concept ("battery", "drone", "contract") is a discrete vector blade evaluated at declared Zoom z:

$$\vec{v}_{\mathrm{noun}} = \sum_{k=1}^n \langle \sigma_k, \, q_{z,k}, \, z, \, r_{z,k}, \, d_k \rangle \, \vec{e}_k$$

Nouns carry explicit identities, coordinate axes, and conserved residuals.

### 3.2. Adjectives and Modifiers as Rational Cayley Rotors
Modifiers ("cold", "verified", "urgent") do not mutate the fundamental type of a concept. A modifier is a **Rational Cayley Rotor** ([`docs/qm_geometry.md`](/qm_geometry.html) §5.2) rotating the noun blade within semantic sub-spaces:

$$\vec{v}' = R \vec{v}_{\mathrm{noun}} R^{\dagger}, \quad \text{where } R = \frac{Q(1) - B}{Q(1) + B}$$

Because $R R^{\dagger} \equiv Q(1)$, **semantic modifications preserve unitary norm by construction**: meaning transforms with zero precision drift, zero semantic degradation, and zero floating-point rounding.

### 3.3. Verbs as Conserved Relational Morphisms
A verb is not an ambiguous text string. In $\mathrm{Qs}$, a transitive verb ("Human A delegates task T to Agent B with budget W") is a governed morphism evaluated through Diophantine conservation:

$$\text{Action} = \big( \text{Delegation} \times \text{Actor} \big) + r_{\mathrm{social}}$$

If the task fails, encounters a fault, or halts, the residual $r_{\mathrm{social}}$ remains sealed in the lineage. The system holds an immutable record of unfulfilled obligations, precluding silent state abandonment.

### 3.4. Fixed Normative Axes vs. Open-Vocabulary Lexical Payloads [v1.3.0 — CANDIDATE]

The dimensional ceiling on semantic frames (

$$\mathrm{Dim}_{\max} \le 16$$

, [`docs/qm_geometry.md`](/qm_geometry.html) §5.2, since the blade count scales as $\mathcal{O}(2^n)$ ) is **not a vocabulary limit**.

The basis dimensions of 

$$\mathcal{D}_{\mathrm{semantic}}$$

are fixed **normative and thematic axes** ( $d_{\mathrm{intent}}$, $d_{\mathrm{consent}}$, $d_{\mathrm{obligation}}$, $d_{\mathrm{temporal}}$, $d_{\mathrm{agent}}$, … ), not per-word slots: allocating a distinct basis blade to every open-vocabulary noun would exhaust the ceiling after the first handful of terms, collapsing the frame algebra.

Open-vocabulary lexical identifiers ("battery", "drone", "contract", …) instead reside as **content-addressed commitments inside the blade coefficients**: a noun blade's coefficient tuples (§3.1) carry the $\mathcal{H}$-commitments of the entity's Layer-2 and numeric-leaf definitions, and two occurrences of the same term share one commitment via CAE-DAG hash-consing (§2.3). Adding a new word to the discourse therefore allocates coefficient data inside existing axes and never a new basis vector. Under the no-implicit-rule, any application that genuinely requires an additional normative axis must declare it explicitly in its frame specification and accept the $\mathcal{O}(2^n)$ blade-count consequence, rather than silently overloading an existing axis.

---

## 4. The Epistemic Anchorage Spectrum: Anti-Hallucination Firewall

To eliminate AI hallucinations, $\mathrm{Qs}$ outlaws ungrounded assertions under the no-implicit-rule. Every statement in $\mathrm{Qs}$ must declare its explicit **epistemic-anchorage**:

```
                       THE EPISTEMIC ANCHORAGE SPECTRUM
 ┌─────────────────────────────────────────────────────────────────────────────┐
 │ 1. MODAL_EMPIRICAL (Grounding G = 1.0)                                      │
 │    Anchored directly to Layer 0 physical sensor receipts (NIST entropy,     │
 │    thermocouple, camera, bus telemetry) via a SIMEMP Gateway.               │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ 2. MODAL_CONSTRUCTIVE (Grounding G = 1.0)                                   │
 │    Algebraic closure proven via Qm / DEC; remainder r = Q(0) (Terminal      │
 │    Exactness receipt). Cannot drift or hallucinate by construction.         │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ 3. MODAL_HYPOTHESIS (Grounding 0.3 < G < 1.0)                               │
 │    Explicitly bounded within the Recursive Search Loop (simemp.md §2).      │
 │    Declared as a working conjecture awaiting physical binary falsification. │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ 4. MODAL_NARRATIVE (Contextually Sealed Creative Worldbuilding)             │
 │    Internally consistent narrative anchored to author identity Q(0)_author. │
 │    True WITHIN the declared context; barred from triggering actuators.      │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ 5. MODAL_UNANCHORED (Grounding G = ∅)                                       │
 │    Claims empirical or logical truth without parent lineage receipts.       │
 │    REJECTED AT THE GATEWAY! (RECEIPT_UNANCHORED_ASSERTION_REJECTED)         │
 └─────────────────────────────────────────────────────────────────────────────┘
```

### 4.1. The Lineage Verification Mandate
Under **Axiom 4** and **Axiom 5** ([`docs/qnPrimitive.md`](/qnPrimitive.html)), a statement cannot claim empirical truth through latent probability alone.  
If an artificial agent asserts: *"The motor temperature is 450°C"*, the gateway queries its lineage:
* If the lineage contains an unbroken causal chain terminating in a verified layer-0 hardware sensor receipt, it is admitted as `MODAL_EMPIRICAL`.
* If the assertion traces only to an internal neural probability distribution without sensor receipts, the gateway intercepts it:

$$\text{Gateway Action: } \mathrm{Reject}\Big(\mathcal{H}(\mathrm{Statement})\Big) \implies \text{Emits Receipt}$$

The gateway emits the rejection receipt `RECEIPT_UNANCHORED_ASSERTION_REJECTED`; the claim is physically barred from entering the execution pipeline.

### 4.2. Contextual Isolation for Creative Fiction
$\mathrm{Qs}$ does not prohibit human imagination, creative writing, or artistic worldbuilding:
* A creative work (such as a fantasy novel or game narrative) is typed as `MODAL_NARRATIVE` anchored to the author's sovereign identity $Q(0)_{\mathrm{author}}$ and publisher receipt.
* The internal consistency of the fictional universe is preserved within its closed `Qexpr` sub-DAG.
* The gateway guarantees **contextual containment**: a fictional sub-DAG is barred from ever triggering real-world physical actuators, financial registers, or legal delegations.

### 4.3. The Source-Receipt Invariant (Proposed, CANDIDATE)

**Status.** This subsection records a proposed extension of the §4 firewall from statements to governed artifacts, sourced from [`docs/qs_history.md`](/qs_history.html) §3. It carries `State: CANDIDATE` under **Axiom 14**: it remains subject to deterministic measurement and BOC selection through the pipeline of §6, and it amends nothing in §4.1 or §4.2, which continue to apply exactly as written.

It is proposed that every governed artifact of the qn universe crossing a simemp-gateway declare an explicit pair:

**(content modality, source class)**

where the content modality is drawn from the epistemic-anchorage spectrum of §4, and the source class is a declared expression of where the artifact's asserted content ultimately anchors. Under the no-implicit-rule, the declaration makes explicit — at the level of composite artifacts and worlds — what the gateway already enforces implicitly at the level of single statements.

```
        ARTIFACT-LEVEL SOURCE DECLARATION (PROPOSED, STATE: CANDIDATE)
 ┌─────────────────────────────────────────────────────────────────────────────┐
 │ Governed Artifact  :=  ( ContentModality , SourceClass )                    │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ ContentModality : one modality of the §4 spectrum, assigned per             │
 │                   atomic claim decomposition of the artifact                │
 │ SourceClass     : declared expression of where the asserted content         │
 │                   ultimately anchors (sealed grounding-class vocabulary     │
 │                   I / P / S; Q5, docs/qs_history.md §2)                     │
 │ SourceReceipts  : unbroken chain terminating in physically receipted        │
 │                   reality events; no dangling source references             │
 └─────────────────────────────────────────────────────────────────────────────┘
```

The invariant requires that the source receipt chain terminate in physically receipted reality events, with the terminating receipt type fixed by the declared modality:

* **Empirical content** terminates in verified layer-0 sensor or artifact receipts, exactly as mandated by §4.1.
* **Constructive content** terminates in algebraic closure receipts whose remainder $r = Q(0)$ (Terminal Exactness).
* **Contextually sealed creative content** terminates in the author-identity ($Q(0)_{\mathrm{author}}$) and publisher-receipt anchoring already mandated by §4.2.

The extension therefore applies the §4.1 statement-level rejection rule to composite artifacts and worlds: no unsourceable fiction, no unsourced anchor, no history-less constant. An artifact whose source receipt chain cannot be completed is rejected at the gateway exactly as an unanchored statement is, emitting the same class of rejection receipt.

Two cautions are recorded, and they are binding on any future implementation of the invariant:

1. **Payload sovereignty is untouched.** The invariant governs artifacts that cross the gateway as governed objects of the licensed-work. Sovereign human [`Payloads`](/glossary.html#payload) remain uninspected behind the safe-harbor air gap ([`docs/abstractionLayers.md`](/abstractionLayers.html) §3.1). Where a creative work is declared as a governed `MODAL_NARRATIVE` artifact, its anchoring to author identity and publisher receipt is **declared by its author**, not extracted by inspection.
2. **Simulation modality is two-faced.** A simulation's execution is `MODAL_CONSTRUCTIVE` (deterministic algebraic closure), while its claims *about reality* are `MODAL_HYPOTHESIS` until physically falsified. The pair declaration makes this two-faced split explicit rather than leaving it implicit, in accordance with the no-implicit-rule.

The proposed Anchor Grounding Classes of [`docs/qs_history.md`](/qs_history.html) §2 (Classes I / P / S) supply the candidate vocabulary for the source-class field. Glossary registration of the newly named concepts — and the final sealing of this invariant itself — remain deferred to the integration queue of that document (§8), preserving its discipline against dead glossary entries for unmeasured concepts.

### 4.4. The Parser-Boundary Modality Ceiling [v1.3.0 — CANDIDATE]

The §4 firewall inspects statements and artifacts that are already formalized. The remaining trust gap lies **upstream of formalization**: translating a natural-language utterance into a structured CAE-DAG and a `DCC_INTENT_CONTRACT_v1` relies on a statistical or neural **candidate parser** (§6, step 1) crossing the **Axiom 14** boundary. 

No statistical parser guarantees 

$$H(\text{Intent}_{\mathrm{human}} \mid \text{Utterance}) = 0$$

— dependencies-determinism governs the formalized state, not the pre-formalization act of interpretation. 
If the parser hallucinates or inverts the human's actual intent while attaching a valid human origin signature 
$Q(0)_{\mathrm{author}}$ and well-formed `MODAL_EMPIRICAL` or `MODAL_CONSTRUCTIVE` tags, then every downstream check — the SIMEMP gateways, the Triadic Grounding of §7 (

$$\mathbf{C}_{\mathrm{Qs}} \otimes \mathbf{C}_{\mathrm{Qm}} \otimes \mathbf{C}_{\mathrm{Qphy}}$$

), and the QnIR anti-drift invariant 

$$H(\text{Intent} \mid \text{Execution}) = 0$$

— will validate the *wrong* intent with perfect rigor, because the error occurred prior to formalization.

**Parser-boundary modality ceiling (rule).** 

Any candidate DAG produced by a natural-language parser enters the generative pipeline of §6 typed **no higher than `MODAL_HYPOTHESIS`**. Direct admission at `MODAL_EMPIRICAL` or `MODAL_CONSTRUCTIVE` is barred — including when the parser itself attaches those tags — until the candidate passes the Deterministic Canonical Round-Trip Paraphrase & Co-Signing Handshake of §6.1.

* A parsed intent is, epistemically, a **hypothesis about what the principal meant**; `MODAL_HYPOTHESIS` is its correct home in the §4 spectrum — a working conjecture whose only competent falsifier is the principal's own confirmation. Parser confidence scores are not epistemic-anchorage: under the no-implicit-rule they confer no grounding value and must not be mapped onto $G$.
* The upgrade path is exactly one: §6.1, where the sole authority over the intent's meaning — the human principal — supplies the anchorage that the parser cannot.
* `MODAL_NARRATIVE` (§4.2) is unaffected: creative content remains author-declared and contextually contained. `MODAL_UNANCHORED` claims remain rejected at the gateway (§4, class 5), and the §4.3 artifact-level invariant continues to apply exactly as written.

---

## 5. Human-Agent Alignment: The Intent Contract in DCC Profiles

In the Qn universe, alignment between humans and artificial agents is not achieved by fine-tuning neural weights (RLHF). It is enforced through **Structural Intent Contracts** embedded inside the dcc-profile:

```
                     ANATOMY OF AN INTENT CONTRACT
 ┌─────────────────────────────────────────────────────────────────────────────┐
 │ DCC_INTENT_CONTRACT_v1                                                      │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ • Sovereign Anchor : Hash(pk_human_principal) [Human Identity Q(0)_H]       │
 │ • Agent Proxy      : Hash(pk_agent) [Identity Class: AI_AGENT_IDENTITY]     │
 │ • Permitted Domain : Multi-axial frame D_allowed (Spatial / Financial / Act)│
 │ • Metric Budget    : Max Work Allocation W_allowed in Q(1) units            │
│ • Epistemic Scope  : Allowed Modalities {MODAL_EMPIRICAL, MODAL_HYPOTHESIS}  │
 │ • Revocation Path  : Immediate un-delegation on human signature             │
 └─────────────────────────────────────────────────────────────────────────────┘
```

### 5.1. Subordination of Machine Agency
Under the identity-class rules ([`docs/abstractionLayers.md`](/abstractionLayers.html) §8.1):
1. An AI agent possesses **zero independent root sovereignty**. It cannot instantiate an unanchored genesis origin $Q(0)_{\mathrm{agent}}$.
2. An agent executes strictly as an authorized proxy under an unbroken delegation chain originating from a human principal (Q(0)_H).
3. If the human principal revokes the capability token, the agent's execution authority terminates instantly.

### 5.2. The Thermodynamic Leash
Autonomous agents cannot self-replicate or consume unmetered resources. Under **Axiom 6** (Totality of Governed Operations), every agentic workflow is bounded by a finite work budget in units of U via metric-exhaustion. When the allocated budget reaches zero, the agent physically halts, emitting a signed termination receipt.

### 5.3. Logical Typing of the Social Residual (Proposed, CANDIDATE) [v1.3.0 — CANDIDATE]

**Status.**

This subsection records a candidate logical anchoring for the conserved social residual $r_{\mathrm{social}}$ of §2.2 and §3.3. It carries `State: CANDIDATE` under **Axiom 14**: it remains subject to deterministic measurement and BOC selection through the pipeline of §6, and it amends nothing in §5.1 or §5.2, which continue to apply exactly as written.

Sections §5.2 and §3.3 conserve $r_{\mathrm{social}}$ but leave its logical type unspecified: representing $\text{Action} = (\text{Delegation} \times \text{Actor}) + r_{\mathrm{social}}$ as a Diophantine conservation constraint does not by itself say how multi-clause legal or safety obligations, deadline expirations, or secondary reparations are encoded into the residual once a primary obligation is only partially violated. The reviewer proposal recorded here anchors the semantics of `DCC_INTENT_CONTRACT_v1` in **resource-bounded dyadic deontic logic with contrary-to-duty (CTD) obligations**, composed with **dynamic epistemic logic (DEL)** for multi-agent state updates.

Under this candidate reading:

* Primary obligations

  $$\mathcal{O}_{\mathrm{actor}}(\alpha \mid W_{\mathrm{allowed}})$$

  , permissions $P(\alpha)$, and prohibitions $F(\alpha)$ carry explicit work budgets drawn from the contract's Metric Budget field.
* When a primary obligation goes unfulfilled, a **reparational secondary obligation** $\mathcal{O}(\beta \mid \neg\alpha)$ takes effect by construction — the contrary-to-duty structure.
* This gives $r_{\mathrm{social}} \neq Q(0)$ a rigorous logical type: a **persistent CTD obligation sub-DAG** that remains in the lineage until discharged by a matching receipt. Multi-clause obligations, deadline expirations, and secondary reparations then encode as additional CTD structure on the residual instead of silently vanishing at partial violation, which is exactly the anti-abandonment property §3.3 mandates.

The full formal calculus — sequent presentation, discharge rules, and the interaction of CTD structure with the **Axiom 6** terminal states — is deferred to a dedicated versioned update. This subsection records the candidate anchoring only, so that downstream files do not hard-code an untyped reading of $r_{\mathrm{social}}$ in the interim.

**Committed form and finite bounds [v1.3.1].** Until that update, $r_{\mathrm{social}}$ is scoped strictly as an **opaque Layer-3 commitment handle** `H(α_rem)` carried in `qir-enc-1` `EXT` key `7`; no consumer may interpret its bytes or infer CTD structure from the handle itself. This subsection remains gated `[CANDIDATE / NON-PROMOTING]` until finite DEL bounds are sealed: `W_worlds_max` on the possible-worlds enumeration and `K_max` on modal update depth, with exhaustion emitting `RECEIPT_BUDGET_EXHAUSTED` and `RECEIPT_EXPRESSION_TOO_COMPLEX` respectively. The handle commits to a residual sub-DAG; it is not a new epistemic credential, and §5.1/§5.2 continue to apply unchanged.

---

## 6. The Generative Candidate Pipeline (Q(rsi) Integration)

$\mathrm{Qs}$ is completely paradigm-agnostic: it does not reject generative AI models (transformers, diffusion, active inference). It incorporates them into the **Recursive Search Loop** ([`docs/simemp.md`](/simemp.html) §2, §6):

```
                     THE GENERATIVE Q(rsi) RECURSIVE LOOP
                      ┌───────────────────────────────┐
                      │ PRIOR STATE / CONTEXT S_k     │
                      └───────────────┬───────────────┘
                                      │
                                      ▼
                      ┌───────────────────────────────┐
                      │ GENERATIVE EXPLORATION STEP   │
                      │ (Neural / Stochastic Engine)  │
                      │ Proposes Candidate C_1 ... C_n│
                      └───────────────┬───────────────┘
                                      │
                                      ▼
                      ┌───────────────────────────────┐
                      │ SIMEMP MEASUREMENT & AUDIT    │
                      │ • Check Depth & Node Ceilings │
                      │ • Verify Intent Constraints   │
                      │ • Measure Metric Burn (W)     │
                      └───────────────┬───────────────┘
                                      │
                                      ▼
                      ┌───────────────────────────────┐
                      │ BOC SELECTION (simemp.md §7)  │
                      │ BOC: C_valid, min LexKey      │
                      └───────────────┬───────────────┘
                                      │
                                      ▼
                      ┌───────────────────────────────┐
                      │ SEALS SUCCESSOR ARTIFACT      │
                      │ State S_(k+1) via Q(rsi)      │
                      │ • Advances Causal Index κ     │
                      │ • Emits Verification Receipt  │
                      └───────────────┬───────────────┘
                                      │
                                      └───────► (Feeds next generation loop)
```

1. **Agnostic Generation:** An AI model (e.g., an LLM or multi-agent swarm) parses messy natural human speech and proposes a candidate semantic graph. Under **Axiom 14**, this graph is tagged as `State: CANDIDATE`; and as a parser-derived artifact it is admitted **typed no higher than `MODAL_HYPOTHESIS`** (§4.4). A failure at the parse boundary itself — ambiguity, modality conflict, or schema violation — emits a typed receipt (§6.2) rather than an untyped rejection.
2. **Deterministic Measurement:** The candidate is translated into a Content-Addressed Expression DAG ([`Qexpr`](/qexpr.html)) and audited against the declared Intent Contract, checking depth ceilings, metric budgets, and geometric consistency.
3. **Selection via BOC Policy:** The candidate set is first filtered by Tier-1 admission and then ordered lexicographically under the boc-policy:

$$C_{\text{valid}} = \{\, c \in \{C_1, \dots, C_n\} \mid I_{Id}(c) \wedge I_{Met}(c) \wedge I_{Sec}(c) = 1 \,\}, \qquad \text{Selection} = \arg\min_{c \in C_{\text{valid}}} \text{LexKey}(c)$$

with `LexKey(c) = ( ImplicitDeps(c), perm_π(ΔW_worst(c), M_coupling(c), P_gap(c)) )` (`docs/simemp.md` §7; `docs/boc.md` §7). A candidate failing any Tier-1 predicate is discarded with `REJECTION_BY_GATEWAY` and never ranked; `ImplicitDeps = 0` is fixed in first position at a sealed gateway.

If the lexicographic comparison is **degenerate** — a tie between non-isomorphic candidate DAGs with equal keys and unresolved three-valued evidence (`PASS`/`FAIL`/`UNRESOLVED`) — the pipeline does not silently seal an arbitrary winner. It is adjudicated under `docs/boc.md` §6 (comparison semantics and `INCONCLUSIVE`), emits `RECEIPT_INTENT_PARSE_AMBIGUOUS` (§6.2) where the ambiguity is at the parser boundary, surfaces the ambiguity to the principal, and defers to the §6.1 handshake before any sealing decision. This is the intent-level analogue of the numeric indeterminacy discipline of [`docs/qm.md`](/qm.html): an unresolved tie is a measured outcome, not a hidden coin flip.

4. **Sealing via Q(rsi):** The selected candidate is sealed into `State: SEALED` as successor artifact $S_{k+1}$, advancing the monotonic causal index along the causal-arrow. For parser-derived candidates carrying a `DCC_INTENT_CONTRACT_v1`, sealing additionally requires that the §6.1 handshake has returned a principal co-signature; without it, the candidate remains `MODAL_HYPOTHESIS` and is never sealed. Sub-optimal candidates emit negative receipts, ensuring the system never repeats failed paths.

**Metering.** Every stage of the pipeline — parsing, deterministic measurement, BOC selection, verbalization, and co-signature verification — consumes finite compute and memory work and is metered under **Axiom 6**. Generation behind the stochastic boundary remains free; the attribution of gateway-crossing validation work to the invoking principal's remaining budget is a [`docs/simemp.md`](/simemp.html) concern and is deferred to that document's next versioned update.

**Verbalization fee [v1.3.1].** Deterministic verbalization (`qir-verbalizer-1`, step 1 above) is a **pre-seal boundary transform**: it runs before the co-signature decision and is billed as a static, size-linear fee `W_verbalize(|Contract|)` inside the outer gateway fee `W_gate` fixed in `docs/simemp.md` §6 — not as an inner QnIR work posting. The charge is recorded regardless of the §6.2 outcome, including `RECEIPT_ROUNDTRIP_CONFIRMATION_REJECTED`, because the canonical read-back was produced in full before the principal could reject it.

**Human wait latency [v1.3.1].** The interval between presentation of the read-back and the principal's co-signature is not unmetered ambient time: the invocation enters the `PAUSED` lifecycle state of `docs/boc.md` §10 at an **atomic checkpoint receipt**, established before the transition to `RUNNING` on co-signature. `PAUSED` is a lifecycle state and not a BOC outcome; on rejection the invocation is `ABORTED` with its checkpoint preserved, and no sealing decision is manufactured from the wait.

### 6.1. The Deterministic Canonical Round-Trip Paraphrase & Co-Signing Handshake [v1.3.0 — CANDIDATE]

The deterministic pipeline of steps 1–4 closes every gap *inside* the formalized universe, but it cannot close the one gap that arises *before* formalization: whether the formal object matches what the human actually meant (§4.4). The handshake closes that gap by returning the formal object to its author for confirmation, before the universe treats it as intent.

**Protocol.**

1. **Verbalization.** A **deterministic verbalizer** $\mathcal{V}$ renders the formal `DCC_INTENT_CONTRACT_v1` — including its Permitted Domain, Metric Budget $W_{\mathrm{allowed}}$, and Epistemic Scope — back into an unambiguous **controlled natural language template** $\mathcal{T}$, the *canonical read-back*. $\mathcal{V}$ is a pure function of the formal contract, $H(\mathcal{T} \mid \text{Contract}) = 0$: no neural or stochastic component participates in the read-back path, per the no-implicit-rule.
2. **Presentation.** $\mathcal{T}$ is presented to the human principal $Q(0)_{\mathrm{H}}$ inside the **Inner Ring** ([`docs/abstractionLayers.md`](/abstractionLayers.html) §3.3), alongside the candidate DAG it was verbalized from.
3. **Co-signature.** The principal either co-signs the pair $(\text{Contract}, \mathcal{T})$ cryptographically, or rejects it. Silence and absence of signature are not consent: without a co-signature the candidate remains `MODAL_HYPOTHESIS` and is **never sealed** (§6, step 4).
4. **Outcome.** On co-signature, the human-anchored intent is established: the co-signed contract becomes the parent lineage receipt that §4.1 chains previously lacked, downstream statements are typed per §4 exactly as any governed statement, and sealing proceeds under Q(rsi). On rejection, `RECEIPT_ROUNDTRIP_CONFIRMATION_REJECTED` (§6.2) is emitted, the candidate is discarded, and the negative receipt is sealed in the lineage so the failed parse is never silently retried.

**Why a round trip.** The direction of the check matters. Re-asking the parser "did I understand you right?" would only measure the parser's agreement with itself. Rendering the *formal* contract back into language and requiring the principal's signature instead tests the one thing the parser cannot self-certify: that the formalization and the intent coincide. The handshake is mandatory for parser-derived candidates carrying a `DCC_INTENT_CONTRACT_v1`; candidates formalized directly by the principal, with no parser step, are unaffected.

### 6.2. Typed Parser-Boundary Failure Receipts [v1.3.0 — CANDIDATE]

The receipt catalog of the Qn universe is closed but extensible by versioned updates. This update extends it with four Qs-domain parser-boundary receipts (naming record in the Review Integration Record):

| Receipt | Trigger | Disposition |
|---|---|---|
| `RECEIPT_INTENT_PARSE_AMBIGUOUS` | Multiple non-isomorphic candidate DAGs fit the prompt within the BOC compliance threshold (§6, step 3) — the intent-level analogue of `ORDERING_INDETERMINATE_AT_ZOOM` ([`docs/qm.md`](/qm.html)) | No seal. The ambiguity is surfaced to the principal; the §6.1 handshake runs on the disambiguated set, or a fresh utterance is requested |
| `RECEIPT_INTENT_MODALITY_MISMATCH` | The candidate's declared epistemic modality conflicts with the Epistemic Scope of `DCC_INTENT_CONTRACT_v1` or with the §4.4 ceiling | The candidate is rejected at the boundary and re-typed no higher than `MODAL_HYPOTHESIS`, or re-proposed |
| `RECEIPT_INTENT_SCHEMA_MISMATCH` | The candidate fails structural validation against the `DCC_INTENT_CONTRACT_v1` schema (missing or ill-typed contract fields) | The candidate is rejected at the boundary; no contractual obligations attach to it |
| `RECEIPT_ROUNDTRIP_CONFIRMATION_REJECTED` | The principal rejects the canonical read-back in §6.1 | The candidate is discarded; a negative receipt is sealed in the lineage, and the failed parse path is recorded |

These receipts make parser failures first-class, auditable lineage events. Under the **Non-Rogue Invariant**, an agent that repeatedly fails at the parse boundary is visible in the very lineage it emits; and the negative receipts of §6, step 4 gain the typed granularity needed to distinguish "the parser was ambiguous" from "the principal said no" — two failure modes that demand different remediation, and that an untyped rejection would conflate.

---

## 7. Triadic Intent Synthesis (Qs ⊗ Qm ⊗ Qphy)

True communication between humans and computational tools requires simultaneous verification across the foundational triad:

$$\mathbf{C}_{\text{Intent}} = \mathbf{C}_{\mathrm{Qs}} \otimes \mathbf{C}_{\mathrm{Qm}} \otimes \mathbf{C}_{\mathrm{Qphy}}$$

```
                         THE TRIADIC GROUNDING OF A COMMAND
 Proposed Command: "Accelerate the drone to 120 km/h across sector 4"
                                       │
            ┌──────────────────────────┼──────────────────────────┐
            ▼                          ▼                          ▼
     Qs (Semantics)              Qm (Mathematics)           Qphy (Physics)
 ┌──────────────────────┐   ┌──────────────────────┐   ┌──────────────────────┐
 │ Human Intent Contract│   │ Formal Decidability  │   │ Thermodynamic Work   │
 │ • Is User Q(0)_H     │   │ Is rotor trajectory  │   │ Does battery have    │
 │   authorized to fly? │   │   algebraically exact│   │   sufficient Q(1)    │
 │ • DCC capability     │   │   without division by│   │   metric budget?     │
 │   token verified.    │   │   zero?              │   │ • Landauer heat safe.│
 └──────────┬───────────┘   └───────────┬──────────┘   └───────────┬──────────┘
            └──────────────────────────┼──────────────────────────┘
                                       ▼
                       GATEWAY DETERMINISTIC CONSENSUS
      [ Valid: Executes Action ]  OR  [ Invalid: Emits Rejection Receipt ]
```

When an intent command crosses a gateway:
1. **qs validates intent:** Verifies the human authority chain, the declared modal grounding, and the contractual goal.
2. **qm validates decidability:** Proves that the spatial rotors and coordinate trajectories contain no singularities, division-by-zero, or precision drift.
3. **$\mathrm{Qphy}$ validates realizability:** Proves that the command fits within the physical battery energy and Landauer dissipation budgets ($\Delta S \le \mathrm{Budget}(Q(1))$).

If all three domains verify the transition, the command executes. If any domain fails, execution halts cleanly. The tool cannot decouple from the human because the mathematical definition of an executable action is structurally bound to human intent — and, since v1.3.0, the intent object itself is anchored at its source: it is either formalized directly by the principal, or parser-derived, held at `MODAL_HYPOTHESIS` (§4.4), and confirmed through the §6.1 co-signature before any triadic verification can execute it.

---

## 8. License and Invariant Lineage

This domain specification enforces the legal and operational conditions of the ssl governing the licensed-work across the cdqn network:

1. **paternity-reference:** All semantic parsing engines, intent contract compilers, and human-agent alignment modules derived from this document must embed:
   > Derived from the original work by Christophe Duy Quang Nguyen under the Scaling Source License (SSL). Parent Repository: https://github.com/cdqn5249/cdqn
2. **Anti-Patent Defense:** Royalty-free rights terminate automatically if a licensee initiates patent litigation regarding $\mathrm{Qs}$ semantic methods, intent contracts, or alignment mechanisms against the Author or community under the Open Core Invariants.
3. **Statutory Safe Harbor:** $\mathrm{Qs}$ operates as passive, neutral semantic infrastructure. It exercises no editorial inspection over, and makes no claim upon, sovereign human creative works, natural speech, or external [`Payloads`](/glossary.html#payload).

### II.7 Qlog - v1.2.1

# Qlog — Quang Logics: Constructive Type Theory, Pattern Verification, and Epistemic Deduction

| Field | Specification |
|---|---|
| **Document Title** | Qlog — Quang Logics: Constructive Type Theory, Pattern Verification, and Epistemic Deduction |
| **Version** | 1.2.0 |
| **Last Updated** | 2026-10-27 (Bao Loc, Vietnam) |
| **Author** | Christophe Duy Quang Nguyen |
| **License** | [Scaling Source License (SSL) 1.0](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |
| **Status** | Candidate Domain Specification — Category D (Complexity Degree 3) |

---

## Normative References

The following documents establish the physical, structural, and legal constraints governing this specification. If a technical conflict arises, [`simemp.md`](/simemp.html) governs; if a structural conflict arises, [`abstractionLayers.md`](/abstractionLayers.html) governs; if a legal conflict arises, [`LICENSE.md`](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) governs. References are deliberately version-unpinned: each target document's front matter carries its own authoritative version, so this specification never duplicates drift-prone patch state.

| Document | Role | Target |
|---|---|---|
| `docs/simemp.md` | Constitutional constraints, thermodynamics, and [Dependencies Determinism](/glossary.html#dependencies-determinism) | [simemp.html](/simemp.html) |
| `docs/abstractionLayers.md` | Layer architecture and [SIMEMP Gateway](/glossary.html#simemp-gateway) validation | [abstractionLayers.html](/abstractionLayers.html) |
| `docs/qnPrimitive.md` | Universal Envelope, operational axioms, and [Optimization Morphisms](/glossary.html#q-reuse) | [qnPrimitive.html](/qnPrimitive.html) |
| `docs/q0_q1.md` | Primary genesis origin [Q(0)](/glossary.html#q0) and first unit [Q(1)](/glossary.html#q1) | [q0_q1.html](/q0_q1.html) |
| `docs/q2_q9.md` | Single-digit secondary DCC anchors and single-digit spectrum | [q2_q9.html](/q2_q9.html) |
| `docs/qm.md` | Constructive numeric leaf substrate and Diophantine division constraints | [qm.html](/qm.html) |
| `docs/qm_geometry.md` | Multi-axial frames, Clifford geometric algebra, and float-free rotations | [qm_geometry.html](/qm_geometry.html) |
| `docs/qm_calculus.md` | Discrete Exterior Calculus, continued fractions, and invariant dynamics | [qm_calculus.html](/qm_calculus.html) |
| `docs/qexpr.md` | Layer 3 Content-Addressed Expression DAG container | [qexpr.html](/qexpr.html) |
| `docs/qs.md` | Constructive relational intent and [Intent Contracts](/glossary.html#intent-contract) | [qs.html](/qs.html) |
| `LICENSE.md` | Scaling Source License 1.0 governing the [Licensed Work](/glossary.html#licensed-work) | [LICENSE.md](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |

---

## Revision Record (v1.2.1)

Under **Axiom 13** this is a new versioned artifact; the v1.2.0 record and all prior records are preserved verbatim. This amendment resolves the verified open DeepReview v0.6 findings against `docs/simemp.md` v1.4.2, `docs/boc.md` v0.4.3, and `docs/qnPrimitive.md` v1.4.2: §2.1 maps the informal `SUCCESS_EXACT` label to the sealed Axiom-6 `SUCCESS`; §4.3 maps the bare `REJECTED` terminal to the sealed `REJECTION_BY_GATEWAY`; and §7.2 replaces the retired scalar `argmax(SIMEMP Compliance)` with the two-stage BOC policy (`C_valid` Tier-1 admission then `LexKey` minimization). The sealed twelve-status registry is `docs/abstractionLayers.md` §3.6. No new term includes are introduced.

| Change | Section | Source | Type |
|---|---|---|---|
| **`SUCCESS_EXACT` → `SUCCESS`**: informal exactness label mapped to the sealed Axiom-6 terminal status | §2.1 | `AiReviewQnIRv0.6_DeepReview.md` Section II.4 item 5; `docs/abstractionLayers.md` §3.6 | alignment |
| **`REJECTED` → `REJECTION_BY_GATEWAY`**: bare terminal mapped to the sealed status | §4.3 | same | alignment |
| **Two-stage BOC**: `C_valid` + `LexKey` minimization replaces scalar compliance argmax | §7.2 | `docs/simemp.md` §7; `docs/boc.md` v0.4.3 | alignment |

## Review Integration Record (v1.2.0)

Source: [`docs/AiReviews/AiReviewQnIRv0.2.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/AiReviewQnIRv0.2.md) — verbatim transcript and artifact of record of the Loop-2 adversarial review by Kimi K3.1-Pro (October 27th, 2026) of the QnIR v0.2 candidate draft v0.2.2 — as integrated upstream by the two committed anchors this file mirrors: the constitutional two-axis Layer-0 Hardware Telemetry Envelope of `docs/simemp.md` v1.3.0 (per-tier worst-case lookup bound table `τ_t`, consequentiality constraint, DCC telemetry schema) and the operational two-axis admission predicate of `docs/qnPrimitive.md` v1.4.0 (§1.15 term provenance, §5.9 margin governance and Admission Ledger). Both upstream records flag this file's §5.2 predicate mirror and §6 Memory Wall Latency Harvester coupling (declared stall-window workloads, deterministic prefetch, overlap credit against `τ_t` tiers) as deferred cross-file dependencies, discharged here. Qlog makes no new policy adjudication of its own: the advantage-margin range `[1, 64]` and the recommended preset (`κ_dcc = 2`, `κ_t = 4`) were BOC-adjudicated at `docs/qnPrimitive.md` §5.9 and are inherited unchanged. Under **Axiom 13**, this file is a new versioned artifact; no prior content is mutated in place; the withdrawn v1.1.1-era wording is preserved verbatim in this record. New constructions introduced below are tagged **[v1.2.0 — CANDIDATE]** pending BOC sealing; editorial corrections are applied directly and recorded here.

**Withdrawn wording (v1.1.1-era, preserved verbatim):** the §5.2 bullet "The Inferential Breakeven Equation: Hash retrieval across the Memory Wall is admitted if and only if the computational work avoided exceeds retrieval dissipation" with its display inequality `Admit(Q(reuse)) ⟺ ΔW_search > ΔW_lookup + ε_overhead` and its closing claim "Combinatorially deep derivations utilize Q(reuse), achieving zero marginal Landauer dissipation (W = 0) for recurring sub-graphs"; the §4.2 clause "to ensure the macro-step is referenced at zero marginal Landauer cost (ΔW = 0)"; the §6 preamble figure "stalls processor execution for hundreds of clock cycles (≈ 50–100 ns)".

| Change | Section | Reviewer source | Type |
|---|---|---|---|
| **Two-axis predicate mirror**: the Inferential Breakeven is re-issued as the Two-Axis Inferential Breakeven Predicate over the canonical tokens of `docs/qnPrimitive.md` §1.15 — `Admit(Q(reuse)) ⟺ ( ΔW_compute > κ_dcc · (τ_U[tier(h)] + ε_U) ) ∧ ( Δt_compute_bound > κ_t · (τ_t[tier(h)] + ε_t) )` — with term-by-term provenance (declared cost model, declared static latency bound, Layer-0 Historical Calibration Benchmark calibration, No-Implicit fallback to direct inferential compute, ties resolve to Direct Inferential Compute); the Qlog-lexicon name `ΔW_search` for direct inferential re-derivation work is declared a prose alias of the canonical `ΔW_compute` so that admission decisions replay identically across files; §5.2 points to the Admission Ledger (`W_gross_reserve`, `W_actual_charge`, `W_refund`, `W_net`) of `docs/qnPrimitive.md` §5.9 instead of duplicating it | §5.2 | `QO-17` (via `docs/qnPrimitive.md` v1.4.0); F1 declared-bound discipline; consequentiality constraint (`docs/simemp.md` §4.4) | CANDIDATE |
| **Harvester coupling to the tier table**: the stall window is declared as `Δt_stall ≤ τ_t[tier(h)]` against the touched tier instead of the withdrawn approximation; new §6.3 declares (i) **Deterministic Tier Prefetch** — read-ahead restricted to commitments whose admission is already declared by the §5.2 predicate along the sealed Chained Receipt Vector of the active Q(workflow), under a DCC-pinned deterministic schedule, scoped as a scheduled bus action that never blocks O(1) preemption; (ii) **Overlap Credit** — stall-window harvester completions recorded as declared overlap telemetry on the node-boundary receipt, feeding the Historical Calibration Benchmark class (e.g. validating the preset `κ_t` against the realized machine) and never an admission input or logical budget (the never-feeds-back rule of `docs/simemp.md` §4.4 extends to overlap telemetry, preserving `H(S_t \| D(S_t)) = 0` and receipt replay); (iii) the consequentiality reading — an admitted lookup's `κ_t` margin is headroom the harvester converts into useful work, so the wall is harvested rather than suffered, and a lookup failing the latency margin cannot be repaired by harvesting (admission is prior, declared, and final for the invocation) | §6, §6.3 (new) | `docs/simemp.md` v1.3.0 + `docs/qnPrimitive.md` v1.4.0 cross-file commitments; author field report ("consequently faster", memory-wall exploitation) | CANDIDATE |
| Editorial: the zero-cost claims are scoped to re-derivation — §4.2's macro-step reference and §5.2's closing claim now state that the deduplicated body is never re-executed while the reference itself pays the declared lookup charge of the §5.2 predicate and Admission Ledger (the unqualified "zero marginal Landauer cost (ΔW = 0)" reading would contradict the two-axis predicate in the same file — the same defect class as Loop-2 finding F2) | §4.2, §5.2 | Internal consistency with rows 1–2 | EDITORIAL |
| Editorial: the touched Q(reuse)-coupled statements (§5.2 predicate and provenance, §6.3 declarations) are re-encoded to engine-independent plain text per the `docs/abstractionLayers.md` v1.8.1 convention (Unicode operators; code spans for subscripted tokens); the remaining LaTeX spans of this file remain queued for file-wide re-encoding at its next versioned update | §5.2, §6.3 | Rendering Fix Record (`docs/abstractionLayers.md` v1.8.1); `docs/qnPrimitive.md` v1.4.0 EDITORIAL precedent | EDITORIAL |

Cross-file dependencies flagged (deferred under the one-file-at-a-time discipline): `docs/qm.md` — §5.6 factorial rule re-derived as a corollary with a machine-derived threshold `k*` from the tier table and the §V inverse-root breakeven wording re-issued over the two-axis form; `docs/qm_geometry.md` — §7.2 predicate wording mirror; `docs/qexpr.md` — §2.3 breakeven admission bound mirror and the same zero-cost scoping for its "zero Landauer dissipation (W = 0)" normalization sentence; `docs/qstructures.md` §6 work-row precedent and `docs/qphy.md` physical-impedance grounding inherit the two-axis form at their next versioned updates; glossary — `q-reuse` definition refresh and registration of the *Latency Telemetry Envelope* and *Advantage Margin* terms at the queued glossary update. No `term.html` includes are used in this update, under the standing no-dead-entries discipline of `docs/qs_history.md` §8; front matter `terms_used` unchanged.

---

## 1. Epistemic Stance and Operational Demarcation

### 1.1. Constructive Working Hypothesis Notice
This specification is formulated within the Recursive Search Loop ([`docs/simemp.md`](/simemp.html) §2). It represents a constructive theoretical baseline defining the emergent composite domain Qlog (Quang Logics):

$$\mathbf{C}_{\mathrm{Qlog}} \equiv \mathbf{C}_{\mathrm{Qm}} \otimes \mathbf{C}_{\mathrm{Qs}}$$

All operational models herein represent provisionally consistent hypotheses. In accordance with the Anti-Calcification Principle, permanent finality is reserved until physical execution feedback is derived across silicon runtimes. All derivations preserve architectural elasticity through structural-indirection.

### 1.2. The Rejection of Platonic Deductions for Computed Patterns
Classical mathematical logic frequently relies on unmetered search spaces ($\mathbb{Z}^n, \mathbb{Q}^n$) and non-constructive principles such as the Law of Excluded Middle ($\mathrm{LEM}$). In the qn universe, unanchored mathematical deductions are discarded as physical fictions (`docs/reflections/h10_finite_computation.md` §4).

Truth is operationalized strictly as a **Verified Computed Pattern** certified by an immutable, dissipative receipt satisfying dependencies-determinism:

$$H(S_{\mathrm{out}} \mid \mathcal{D}(S_{\mathrm{out}})) = 0$$

<pre>
 ┌──────────────────────────────────────┬──────────────────────────────────────┐
 │ CLASSICAL PLATONIC DEDUCTION         │ Qlog CONSTRUCTIVE PATTERN LOGIC      │
 ├──────────────────────────────────────┼──────────────────────────────────────┤
 │ • Non-constructive existence claims  │ • Explicit state transition          │
 │   without an algorithm (via LEM).    │   trajectories across discrete steps.│
 │ • Unmetered search in infinite voids │ • Bounded by finite Metric Envelopes │
 │   (Turing non-halting / H10 void).   │   and logarithmic height (H_max).    │
 │ • Zero thermodynamic accounting.     │ • Dissipation metered in Abstract    │
 │                                      │   Compute Units U (W ≥ k_B T ln 2).  │
 │ • Ephemeral text / LaTeX arguments.  │ • Content-Addressed Expression DAGs  │
 │                                      │   sealed by immutable Road Receipts. │
 └──────────────────────────────────────┴──────────────────────────────────────┘
</pre>

---

## 2. Taxonomy of Causal Entities: Q(patterns) vs. Q(workflows)

### 2.1. Quang Patterns (Q(patterns))
A Q(pattern) is an invariant, reproducible state-transition segment mapping an input state commitment to a deterministic output state milestone under an abstract capability contract:

$$\mathcal{P}: \mathcal{H}(S_0) \xrightarrow{\quad \mathcal{M}_{\mathrm{contract}} \quad} \mathcal{H}(S_1)$$

Quang Patterns capture structural, algebraic, and physical causality. They are intent-neutral and evaluate identically across all nodes, whether resolving to `SUCCESS` (terminal-exactness; the earlier `SUCCESS_EXACT` label is an informal exactness description, not a sealed Axiom-6 terminal status) or an invariant terminal fault (e.g., `RECEIPT_DIVISION_BY_ZERO_REJECTED`, which surfaces as `REJECTION_BY_GATEWAY` or `EXPRESSION_TOO_COMPLEX`).

### 2.2. Quang Workflows (Q(workflows))
A Q(workflow) is a goal-directed, composite causal directed acyclic graph assembling multiple `Q(patterns)` under an explicit intent-contract and finite metric budget allocation ($W_{\mathrm{budget}}$). It represents an end-to-end navigational route across the computational landscape, executing human or delegated intent.

### 2.3. Formal Distinctions and Execution Currency

| Feature | Quang Pattern (`Q(pattern)`) | Quang Workflow (`Q(workflows)`) |
|---|---|---|
| **Structural Scope** | Micro/Meso: Atomic or sub-graph state-transition segment. | Macro: End-to-end causal directed acyclic graph. |
| **Intent Coupling** | Intent-neutral: Represents a structural law of computation. | Intent-bound: Formally constrained by an intent-contract in qs. |
| **Fault Handling** | Encompasses deterministic terminal fault invariants. | Enforces fault containment, alternative branches, and budget ceilings. |
| **Execution Currency** | The atomic **Road Receipt** ($\mathcal{R}_{\mathrm{road}}$). | An assembled **Chained Receipt Vector** ($\vec{\mathcal{R}}_{\mathrm{road}}$). |
| **Optimization Target** | Optimized via q-bypass and cached via q-reuse. | Optimized via recursive self-optimization (qn-rsi). |

---

## 3. Vertical Projection Across Complexity Degrees

Like qm and qs, $\mathrm{Qlog}$ is not pinned to a single horizontal layer. It operates as an orthogonal vertical projection crossing the execution core ([`docs/abstractionLayers.md`](/abstractionLayers.html) §2.5) across all Complexity Degrees:

<pre>
                     VERTICAL DEGREE PROJECTION OF Qlog
 ┌────────┬─────────────────────────┬──────────────────────────────────────────┐
 │ DEGREE │ Qlog STRATUM            │ OPERATIONAL LOGICAL MECHANISM            │
 ├────────┼─────────────────────────┼──────────────────────────────────────────┤
 │ Deg 0  │ Genesis Ontological     │ Duality of Empty Void Q(0) (Absurdity/⊥) │
 │        │ Baseline                │ vs. Unit Existence Q(1) (Truth/⊤).       │
 ├────────┼─────────────────────────┼──────────────────────────────────────────┤
 │ Deg 1  │ Atomic Propositional &  │ Direct constraint deduction, sign parity │
 │        │ Parity Calculus         │ (σ), single-digit modulo parity (Q(2)).  │
 ├────────┼─────────────────────────┼──────────────────────────────────────────┤
 │ Deg 2  │ Constructive Type Theory│ Dependent types (Π, Σ) over Qexpr CAE-DAG│
 │        │ & Macro Chunking        │ containers; Macro-Hop Q(patterns).       │
 ├────────┼─────────────────────────┼──────────────────────────────────────────┤
 │ Deg 3  │ Invariant & Topological │ Nilpotent DEC logic (d² ≡ 0), Stokes     │
 │        │ Conservation Logic      │ invariants, sparse Q(anchor) navigation. │
 ├────────┼─────────────────────────┼──────────────────────────────────────────┤
 │ Deg n  │ Epistemic Modality &    │ MODAL_* validation, inverse scientific   │
 │        │ Sheaf Synthesis         │ causal reconstruction, Chronosa Outer-   │
 │        │                         │ Ring consensus, evolution via Q(rsi)     │
 └────────┴─────────────────────────┴──────────────────────────────────────────┘
</pre>

* **CD vs. Layer Note:** Complexity Degree (CD) indexes structural composition depth, not layer numbers. The Layer references in §3.1–§3.3 name the execution-core strata (Layers 1–3) crossed by the Qlog vertical projection; their Degree labels measure composition depth accumulated at each stratum, and Degrees 3 and $n$ mark depth accumulated beyond the Layer 3 execution ceiling without implying a Layer 4.

### 3.1. Degree 0 — Genesis Ontological Baseline
At layer-1, logic formalizes the foundation of existence:
- Origin Q(0) formalizes the empty context, non-assertion, or the uninhabited type ($\bot$).
- First unit Q(1) formalizes minimal evidence, identity, or the inhabited unit type ($\top$) along dimensional axis $d_1$.

### 3.2. Degree 1 — Atomic Propositional and Parity Calculus
At Layer 2, $\mathrm{Qlog}$ formalizes elementary scalar propositions:
- Evaluates constructive conjunction ($\wedge$), disjunction ($\vee$), and sign parity involution ($\sigma \in \{\ominus, \odot, \oplus\}$).
- Grounds Boolean logic in constructive Diophantine remainders ($r \in \{Q(0), Q(1)\}$) via secondary anchor $Q(2)$ (`DCC_ANCHOR_Q2_PARITY_v1`).

### 3.3. Degree 2 — Constructive Type Theory on CAE-DAGs
At Layer 3, $\mathrm{Qlog}$ structures deduction inside qexpr Content-Addressed Expression DAGs (cae-dag):
- **Curry–Howard–Qn Correspondence:** Propositions are represented as target types ($\tau$); verified derivations are content-addressed DAGs ($t$).
- **Macro-Hop Deduction:** Compresses multi-step micro-transitions into reusable, coarse-grained `Q(patterns)`.

### 3.4. Degree 3 — Topological and Coboundary Invariance Logic
Interfaces directly with discrete calculus (`docs/qm_calculus.md`):
- Logical consistency is evaluated as topological coboundary nilpotency:
  $$\mathbf{d} \circ \mathbf{d} \equiv Q(0)$$
- Governs trajectory routing across the universal q-anchor landmark network.

### 3.5. Degree n — Epistemic Modality, Inverse Reconstruction, and RSI
Above the Layer 3 execution ceiling, $\mathrm{Qlog}$ accumulates Complexity Degree $n$ composition depth — emergent epistemic capability, not additional execution layers — unifying multi-agent interaction and empirical science:
- **epistemic-anchorage:** Segregates physical sensor data (`MODAL_EMPIRICAL`) from context-bound worldbuilding (`MODAL_NARRATIVE`).
- **Inverse Causal Reconstruction:** Formalizes empirical scientific discovery by inverting observed macroscopic states to identify minimal causal ancestor DAGs.
- **Recursive Evolution via qn-rsi:** Compiles and optimizes the logical engine itself, emitting versioned successor artifacts under **Axiom 13**.

---

## 4. The Stratified Open Framework of Inferential Modes (L_modes)

Under the Best of Choices (BOC) Policy, $\mathcal{L}_{\mathrm{modes}}$ is not a static closed set. It is an **open, inductively stratified category**:

<pre>
                  THE STRATIFIED INFERENCE ENGINE (L_modes)
 ┌─────────────────────────────────────────────────────────────────────────────┐
 │ 1. FOUNDATIONAL BASE MODES : L_base (Complexity Degree 1)                   │
 │    • Micro-Induction : Succession along axis d1 (S(x) = x + Q(1)).          │
 │    • Direct Deduction: O(1) constraint contraction via Q(bypass).           │
 │    • BOC Abduction   : Minimal causal predecessor selection under SIMEMP.   │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ 2. COMPOSITIONAL MODES (Complexity Degree 2 & 3)                            │
 │    • Macro-Hop Deduction     : Strategic sub-graph chunking into Q(patterns)│
 │    • Anchored Markov Routing : Stochastic pathfinding over Q(anchor) cuts.  │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ 3. EMERGENT RSI MODES : L_emergent (Complexity Degree n)                    │
 │    • Adjoined dynamically via Q(rsi) under explicit DCC Profile Contracts.  │
 │    • Examples: Sheaf co-equalization, paraconsistent dissipative sinks.     │
 └─────────────────────────────────────────────────────────────────────────────┘
</pre>

### 4.1. Foundational Base Modes (Degree 1)
- **Micro-Induction:** Succession along axis $d_1$ via discrete morphism $\mathcal{S}(x) = x + Q(1)$.
- **Direct Deduction:** Zero-cost algebraic cancellation in $\mathcal{O}(1)$ register time ($Q(\text{bypass})$), enforcing immediate constraints such as $A \times Q(0) \to Q(0)$ or $R R^{\dagger} \to Q(1)$.
- **BOC Abduction:** Minimal causal predecessor selection from terminal execution states under SIMEMP constraints.

### 4.2. Compositional and Topological Modes (Degrees 2 and 3)
- **Macro-Hop Deduction:** Compresses an acyclic sub-graph of $x$ intermediate operations into a single canonical `Q(pattern)`. Utilizes hash-consing and deduplication ($Q(\text{reuse})$) to ensure the macro-step is referenced at zero marginal re-derivation cost ($\Delta W = 0$) — the deduplicated body is never re-executed; the reference itself pays the declared lookup charge of the §5.2 admission predicate and Admission Ledger.
- **Anchored Markov Routing:** Traverses the sparse topology of universal $Q(\text{anchor})$ landmarks, using historical road receipt weights to bypass $\mathcal{O}(N)$ micro-step re-execution.

### 4.3. Emergent RSI Modes and Admission Invariants (Degree n)
Under **Axiom 11** and **Axiom 14**, any emergent logical mode $M_{\mathrm{new}}$ must satisfy four gateway verification invariants before inclusion into $\mathcal{L}_{\mathrm{modes}}$:
1. **Explicit DCC Contract:** Wrapped in an explicit profile contract (`DCC_LOGIC_MODE_<ID>_vN`).
2. **Deterministic Reduction:** Operates over `Qexpr` CAE-DAGs with zero floating-point semantics.
3. **Finite Landauer Dissipation Ceiling:** Bounded by an explicit work allocation: $W(M_{\mathrm{new}}) \le W_{\mathrm{budget}}$ in units of $U$.
4. **Receipt-Emitting Totality:** Terminates unconditionally in a declared terminal receipt (`SUCCESS`, `INCONCLUSIVE`, `BUDGET_EXHAUSTED`, or `REJECTION_BY_GATEWAY`; the earlier bare `REJECTED` label is not a sealed Axiom-6 status).

---

## 5. Inferential Optimization Morphisms: Q(bypass) and Q(reuse)

In $\mathrm{Qlog}$, optimization morphisms follow strict causal precedence:

$$Q(\text{bypass}) \prec Q(\text{reuse}) \prec \text{Direct Inferential Compute}$$

### 5.1. Q(bypass): Tautological and Deterministic Fault Short-Circuiting
Before scheduling memory bus transfers or search iterations, the gateway evaluates candidate judgments in $\mathcal{O}(1)$ register time:
- **Reflexive Identity ($A \vdash A$):** If the goal commitment hash matches the active premise hash, search halts immediately, emitting `RECEIPT_BYPASS_IDENTITY` at zero metric cost ($\Delta W = 0$).
- **Topological Nilpotency:** Inferences involving discrete exterior coboundaries ($\mathbf{d} \circ \mathbf{d}$) or boundaries ($\partial \circ \partial$) collapse algebraically to $Q(0)$ without mesh traversal.
- **Deterministic Fault Interception:** Propositions containing illegal operations (such as division by $Q(0)$) are intercepted in $\mathcal{O}(1)$ time, emitting `RECEIPT_DIVISION_BY_ZERO_REJECTED`.

### 5.2. Q(reuse): Lemma Memoization and Inferential Breakeven
When intermediate `Q(patterns)` or sub-workflows are verified, they are indexed by their immutable commitment hash $\mathcal{H}(\mathcal{P})$:
- **CAE-DAG Deduplication:** Identical sub-proofs share a single physical node in memory via hash-consing.
- **The Two-Axis Inferential Breakeven Predicate [v1.2.0 — CANDIDATE]:** Hash retrieval across the Memory Wall is admitted only when the direct inferential path is **consequently faster** and cheaper than retrieval — advantage declared on **both axes** of the Layer-0 Hardware Telemetry Envelope ([`docs/simemp.md`](/simemp.html) §4.4), instantiating the canonical predicate of [`docs/qnPrimitive.md`](/qnPrimitive.html) §1.15/§5.9:

`Admit(Q(reuse)) ⟺ ( ΔW_compute > κ_dcc · (τ_U[tier(h)] + ε_U) ) ∧ ( Δt_compute_bound > κ_t · (τ_t[tier(h)] + ε_t) )`

**Term provenance [v1.2.0 — CANDIDATE].** Every term of the conjunction is a declared deterministic quantity, never a runtime sample. `h` is the referenced lemma commitment; `tier(h)` is its declared memory tier, fixed by the referencing DCC profile's storage binding. `ΔW_compute` is the DCC-declared upper-bound work of direct inferential re-derivation — the search work this domain historically names `ΔW_search`, carried here under the canonical token of `docs/qnPrimitive.md` §1.15 so that admission decisions replay identically across files — produced by the cost model declared in the morphism's DCC profile. `Δt_compute_bound` is the DCC-declared worst-case latency bound of the direct inferential path, a static declared bound under the declared-bound discipline (Loop-2 finding F1 of `docs/AiReviews/AiReviewQnIRv0.2.md`), never a runtime measurement. `τ_U[tier(h)]` and `τ_t[tier(h)]` are the declared per-tier worst-case lookup bounds of the two-axis envelope, calibrated at Layer-0 onboarding through the Historical Calibration Benchmark receipt class; `ε_U` and `ε_t` are the DCC-declared fixed gateway overhead slacks. `κ_dcc` and `κ_t` are the DCC-declared advantage margins within the governance-bounded range `[1, 64]` and recommended preset (`κ_dcc = 2`, `κ_t = 4`) adjudicated at `docs/qnPrimitive.md` §5.9 — the floor excludes bare breakeven. All quantities **MUST** be declared; an undeclared quantity forces the safe fallback to direct inferential compute — trivial single-step inferences execute directly on integer ALUs (§5.1) without hash-table probes — and ties resolve to Direct Inferential Compute. Every admitted reuse executes under the **Admission Ledger** (`W_gross_reserve`, `W_actual_charge`, `W_refund`, `W_net`) of `docs/qnPrimitive.md` §5.9: the executed path pays only the declared lookup charge `W_net = τ_U[tier(h)] + ε_U`, never the reserved direct-compute ceiling. Combinatorially deep derivations therefore never re-derive recurring sub-graphs — the residual cost of a reference is the declared ledger charge, not zero and not a runtime sample.

---

## 6. The Memory Wall Latency Harvester (H_harvester)

In physical hardware architectures, retrieving data across the Memory Wall stalls processor execution for a duration bounded by the touched tier's declared lookup bound `τ_t[tier(h)]` of the two-axis envelope ([`docs/simemp.md`](/simemp.html) §4.4) — historically intuited as hundreds of clock cycles (≈ 50–100 ns), now a **declared per-tier quantity** rather than an approximation — during which silicon continues to dissipate static leakage power ($P_{\mathrm{leak}} = I_{\mathrm{leak}} V$). The consequentiality constraint of §5.2 is what makes this window harvestable rather than merely suffered: an admitted lookup has cleared the `κ_t` margin, so the primary route was slower by a declared factor, and the stall window is time the direct path would have consumed anyway.

<pre>
                   THE MEMORY WALL LATENCY HARVESTER
 Memory Bus Transaction: ──► [ DRAM FETCH / ATTESTATION WAIT (Stall Window) ]
                                          │
                                          ▼
 ┌─────────────────────────────────────────────────────────────────────────────┐
 │ Qlog HARVESTER EXECUTION (Local Register Cache Workload)                    │
 │ 1. Background Equality Saturation : Apply OP_REWRITE rules via Q(rsi).      │
 │ 2. Speculative Pre-Validation     : Audit pending Candidate Q(patterns).    │
 │ 3. Anchor Transition Pre-Routing  : Update Markov transition matrices.      │
 └────────────────────────────────────────┬────────────────────────────────────┘
                                          │ Memory data arrives
                                          ▼
 Primary Execution Resumes: ────────► [ Preempts Harvester in O(1) time ]
</pre>

### 6.1. Harvester Workload Scheduling During Stall Windows
During memory-stall windows ($\Delta t_{\mathrm{stall}}$), $\mathrm{Qlog}$ schedules local, register-pinned workloads requiring zero external bus traffic:
1. **Background Equality Saturation (`Q(rsi)`):** Rewrites cached `Qexpr` DAGs using equivalence rules to find smaller structural footprints, minimizing future execution budgets.
2. **Speculative Candidate Auditing:** Evaluates unverified `State: CANDIDATE` transitions against algebraic invariants. Failed candidates are pruned prior to bus resumption.
3. **Anchor Route Pre-computation:** Re-calculates transition weights between local $Q(\text{anchor})$ landmarks based on recent receipt metrics.

### 6.2. Constitutional Guardrails and Preemption Semantics
- **$\mathcal{O}(1)$ Preemption:** Background tasks yield or commit in a single clock cycle the instant data arrives on the bus, adding zero latency to primary execution.
- **Deterministic Sandboxing:** Harvester tasks execute in read-only registers and cannot mutate sealed state.
- **Thermal Metering:** Background execution is throttled by the local metric-envelope, halting if temperature telemetry approaches hardware limits.

### 6.3. Deterministic Prefetch, Overlap Credit, and the Never-Feeds-Back Boundary **[v1.2.0 — CANDIDATE]**

**Deterministic Tier Prefetch [v1.2.0 — CANDIDATE].** During a stall window on tier `t`, the harvester may issue read-ahead requests for commitments whose `Q(reuse)` admission is already declared by the two-axis predicate (§5.2) along the sealed Chained Receipt Vector of the active `Q(workflow)` (§2.3), under a deterministic schedule pinned in the referencing DCC profile. Prefetch is a **scheduled bus action, not a stall-window workload**: it never blocks the `O(1)` preemption guarantee of §6.2, it is restricted to already-admitted lookups so that no speculative traffic is ever priced outside the declared envelope, and its latency is metered against the same declared tier table `τ_t`.

**Overlap Credit [v1.2.0 — CANDIDATE].** Harvester work completed inside a stall window (`Δt_stall ≤ τ_t[tier(h)]`) is recorded as declared overlap telemetry on the node-boundary receipt: the tier touched, the declared window bound, and the identity of the completed stall-window workloads. Overlap credit is **calibration and auditing data** — it feeds the Historical Calibration Benchmark receipt class (for example, validating the preset margin `κ_t` against the realized machine) — and it is **never an input to an admission predicate or a logical budget**: admission is decided solely by the two-axis predicate of §5.2 before execution, and the never-feeds-back rule of `docs/simemp.md` §4.4 extends to overlap telemetry unchanged, preserving `H(S_t | D(S_t)) = 0` and receipt replay.

**Consequentiality coupling [v1.2.0 — CANDIDATE].** The overlap credit is the physical reading of the consequentiality constraint: an admitted lookup carries its declared `κ_t` margin as headroom, and the harvester converts that headroom into useful register-pinned work — the memory wall is harvested, not suffered. A lookup that fails the latency margin cannot be repaired by harvesting: admission is prior, declared, and final for the invocation.

---

## 7. The Dual Causal Axes: Forward Teleology vs. Inverse Empirical Science

$\mathrm{Qlog}$ accommodates both directional flows across the causal arrow:

<pre>
               THE DUAL CAUSAL DIRECTIONS IN Qlog
 ┌─────────────────────────────────────────────────────────────────────────────┐
 │ FORWARD SYNTHESIS : Teleological Direction (Intent ──► Target State)        │
 │ • Domain : Software engineering, compilation, robotic actuation.            │
 │ • Pipeline: Qs Intent Contract ──► Q(workflows) ──► Executed Target State.  │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ INVERSE RECONSTRUCTION : Empirical Science Direction (Observed State ──► )  │
 │ • Domain : Cosmology, pathology, materials forensics, fundamental physics.  │
 │ • Pipeline: Observed State S_obs ──► Qlog Abduction ──► Latent Causal Origin│
 └─────────────────────────────────────────────────────────────────────────────┘
</pre>

### 7.1. Forward Teleological Synthesis (Engineering and Intent Compilation)
In forward synthesis, a system transitions from human intent to physical execution:
1. Human authority establishes an intent-contract in qs.
2. $\mathrm{Qlog}$ compiles and validates a composite `Q(workflow)` assembling known `Q(patterns)`.
3. Execution lowers deterministically to target machine operations, verifying that each milestone stays within allocated metric budgets.

### 7.2. Inverse Causal Reconstruction (Empirical Science and Abduction)
In empirical science, observers measure an empirical terminal physical state $S_{\mathrm{obs}}$ (anchored as `MODAL_EMPIRICAL`) while the generative causal origin and intermediate trajectory remain unobserved:

$$\text{Given } S_{\mathrm{obs}} \implies \text{Find } \big\langle S_0, \, \mathcal{W} \big\rangle \quad \text{such that} \quad \mathcal{W}(S_0) \equiv S_{\mathrm{obs}}$$

1. **Empirical Receipt Ingestion:** Observed physical telemetry is anchored via verified sensor receipts (`MODAL_EMPIRICAL`, $G = 1.0$).
2. **Candidate Hypothesis Generation:** Stochastic modules propose ancestral trajectories ($H_1 \dots H_n$), tagged as `State: CANDIDATE` under **Axiom 14**.
3. **BOC Abductive Resolution:** If multiple candidate trajectories explain the observed state, the **BOC Policy** first applies Tier-1 admission and then minimizes the declared lexicographic key (unmeasured conditional entropy and Landauer dissipation are expressed through `ΔW_worst` and `M_coupling`, never a scalar score):

$$\mathcal{H}_{\text{valid}} = \{\, H \in \mathcal{H} \mid I_{Id}(H) \wedge I_{Met}(H) \wedge I_{Sec}(H) = 1 \,\}, \qquad \mathcal{W}^* = \arg\min_{H \in \mathcal{H}_{\text{valid}}} \text{LexKey}(H)$$

with `LexKey(H) = ( ImplicitDeps(H), perm_π(ΔW_worst(H), M_coupling(H), P_gap(H)) )` (`docs/simemp.md` §7; `docs/boc.md` §7). Ties are adjudicated under `docs/boc.md` §6 (three-valued evidence, `INCONCLUSIVE`), never by a hidden scalar threshold.

4. **Receipt-Sealed Invariants:** The verified trajectory is sealed as an emergent `Q(pattern)`. It attains status as an established scientific law (`MODAL_CONSTRUCTIVE` or a new $Q(\text{anchor})$) only when reproducible execution across external nodes validates the trajectory.

---

## 8. Dynamic Lifecycle of Q(anchor) in Logic

$Q(\text{anchor})$ entities are topological landmarks across the causal network:

$$\chi(\alpha) = \frac{\lvert \mathcal{C}^+(\alpha) \rvert}{\lvert \mathcal{V} \rvert} \ge \Theta_{\chi}$$

### 8.1. Anchor Crystallization and Emergent Stability
When an emergent `Q(pattern)` or sub-workflow demonstrates universal stability and its centrality crosses threshold $\Theta_{\chi}$, it crystallizes into a new q-anchor. It is assigned a versioned capability contract (`DCC_ANCHOR_*_v1`), serving as a milestone for long-hop Markov routing.

### 8.2. Anchor Fracture, Containment, and Revocation
In physical networks, hardware degrades, nodes disconnect, or cryptographic algorithms become vulnerable:
1. **Centrality Drop:** If dependencies fail to persist across the network, centrality collapses ($\chi(\alpha) \lt \Theta_{\chi}$).
2. **Structural Indirection Migration:** If an algorithm is compromised, the gateway swaps the implementation module under **Axiom 13**, emitting an explicit migration receipt while preserving abstract contracts.
3. **Fracture Containment:** If an anchor cannot be repaired, $\mathrm{Qlog}$ emits `RECEIPT_ANCHOR_REVOKED`. Dependent workflows prune the compromised branch and fall back to deeper, invariant root anchors ($Q(2)\dots Q(9)$) without causing catastrophic network failure.

---

## 9. License and Lineage Alignment

### 9.1. Paternity Reference
All derivative implementations, logic solvers, type checkers, and automated reasoning engines derived from $\mathrm{Qlog}$ must embed the canonical attribution:

> Derived from the original work by Christophe Duy Quang Nguyen under the Scaling Source License (SSL). Parent Repository: https://github.com/cdqn5249/cdqn

### 9.2. Open Core Invariants
The core inferential modes, constructive type theory definitions, and pattern validation mechanics remain royalty-free for academic, non-commercial, and sub-threshold deployments under the Open Core Invariants of the ssl.

### 9.3. Statutory Safe Harbor and Protocol Neutrality
$\mathrm{Qlog}$ operates as passive, neutral mathematical and logical infrastructure. It exercises no editorial inspection over, and makes no claim upon, sovereign user content, external datasets, or sovereign Payloads.

### II.8 Qphy - v1.1.1

# Qphy — Quang Physics: Discrete Field Dynamics, Computational Thermodynamics, and Physical Entropy Accounting

| Field | Specification |
|---|---|
| **Document Title** | Qphy — Quang Physics: Discrete Field Dynamics, Computational Thermodynamics, and Physical Entropy Accounting |
| **Version** | 1.1.0 |
| **Last Updated** | 2026-10-28 (Bao Loc, Vietnam) |
| **Author** | Christophe Duy Quang Nguyen |
| **License** | [Scaling Source License (SSL) 1.0](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |
| **Status** | Candidate Domain Specification — Category D (Complexity Degree 3) |

---

## Normative References

The following documents establish the physical, structural, and legal constraints governing this specification. If a technical conflict arises, [`simemp.md`](/simemp.html) governs; if a structural conflict arises, [`abstractionLayers.md`](/abstractionLayers.html) governs; if a legal conflict arises, [`LICENSE.md`](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) governs. References are deliberately version-unpinned: each target document's front matter carries its own authoritative version, so this specification never duplicates drift-prone patch state.

| Document | Role | Target |
|---|---|---|
| `docs/simemp.md` | Constitutional constraints, thermodynamics, and [Dependencies Determinism](/glossary.html#dependencies-determinism) | [simemp.html](/simemp.html) |
| `docs/abstractionLayers.md` | Layer architecture and [SIMEMP Gateway](/glossary.html#simemp-gateway) validation | [abstractionLayers.html](/abstractionLayers.html) |
| `docs/qnPrimitive.md` | Universal Envelope, operational axioms, and [Optimization Morphisms](/glossary.html#q-reuse) | [qnPrimitive.html](/qnPrimitive.html) |
| `docs/q0_q1.md` | Primary genesis origin [Q(0)](/glossary.html#q0) and first unit [Q(1)](/glossary.html#q1) | [q0_q1.html](/q0_q1.html) |
| `docs/q2_q9.md` | Single-digit secondary DCC anchors and single-digit spectrum | [q2_q9.html](/q2_q9.html) |
| `docs/qm.md` | Constructive numeric leaf substrate and Diophantine division constraints | [qm.html](/qm.html) |
| `docs/qm_geometry.md` | Multi-axial frames, Clifford geometric algebra, and float-free rotations | [qm_geometry.html](/qm_geometry.html) |
| `docs/qm_calculus.md` | Discrete Exterior Calculus, continued fractions, and invariant dynamics | [qm_calculus.html](/qm_calculus.html) |
| `docs/qexpr.md` | Layer 3 Content-Addressed Expression DAG container | [qexpr.html](/qexpr.html) |
| `docs/qs.md` | Constructive relational intent and [Intent Contracts](/glossary.html#intent-contract) | [qs.html](/qs.html) |
| `docs/qlog.md` | Constructive type theory, pattern verification, and inferential modes | [qlog.html](/qlog.html) |
| `LICENSE.md` | Scaling Source License 1.0 governing the [Licensed Work](/glossary.html#licensed-work) | [LICENSE.md](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |

---

## Revision Record (v1.1.1)

Under **Axiom 13** this is a new versioned artifact; the v1.1.0 record and all prior records are preserved verbatim. This amendment resolves the verified open DeepReview v0.6 findings against `docs/simemp.md` v1.4.2, `docs/boc.md` v0.4.3, and `docs/qnPrimitive.md` v1.4.2: §7.1 corrects the graded anti-commutative sign relation to `u ∧ v = - v ∧ u` with the exact `(-1)^{p·q}` degree condition; §8.2 replaces scalar SIMEMP-compliance maximization with the two-stage BOC policy (`C_valid` then `LexKey` minimization); §5.2 binds `RECEIPT_PHYSICAL_VIOLATION` to the sealed Axiom-6 terminal `REJECTION_BY_GATEWAY`; and a Rung-0/Rung-1 demarcation note is added to §7. The sealed twelve-status registry is `docs/abstractionLayers.md` §3.6. No new term includes are introduced.

| Change | Section | Source | Type |
|---|---|---|---|
| **Wedge sign corrected** `u ∧ v = - v ∧ u` + `(-1)^{p·q}` degree parity | §7.1 | `AiReviewQnIRv0.6_DeepReview.md` Section II.6 item 3 | editorial/mathematical |
| **Two-stage BOC** replaces scalar compliance maximization | §8.2 | `docs/simemp.md` §7; `docs/boc.md` v0.4.3 | alignment |
| **`RECEIPT_PHYSICAL_VIOLATION` → `REJECTION_BY_GATEWAY`** | §5.2 | `docs/abstractionLayers.md` §3.6 | alignment |
| **Rung-0 vs Rung-1+ demarcation** (`Qphy<unit(...)>`, `leash` active; DEC/simplicial deferred) | §7 | `AiReviewQnIRv0.6_DeepReview.md` Section II.6 | clarification |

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
This specification is formulated within the Recursive Search Loop ([`docs/simemp.md`](/simemp.html) §2). It establishes **$\mathrm{Qphy}$ (Quang Physics)** as the third foundational Base Domain of the Qn universe. 

All formulations herein represent provisionally consistent hypotheses. In accordance with the Anti-Calcification Principle, permanent finality is reserved until empirical telemetry is derived across physical silicon runtimes. The architecture preserves structural elasticity through structural-indirection.

### 1.2. The Physical Root of Finiteness (Layer 0 Grounding)
Classical physics often treats computation as an immaterial process operating over continuous coordinate fields ($\mathbb{R}^n$). In the qn computational universe, **computation is an irreversible non-equilibrium thermodynamic process**.

$\mathrm{Qphy}$ is anchored directly to Layer 0 (Physical Substrate: commodity silicon, parasitic wire capacitance, ring oscillator noise, and Landauer dissipation limits). A physical simulation or computation is valid if and only if its state transitions satisfy dependencies-determinism:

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
- **$\mathrm{Qs}$ (Semantics):** Supplies observer framing, semantic blades, and human Intent Contracts.
- **$\mathrm{Qphy}$ (Physics):** Supplies physical non-equilibrium thermodynamics, energy dissipation bounds, and physical conservation laws.

### 2.2. The Grounding Coupling with Qlog
The physical domain cannot be synthesized by squaring mathematical logic:

$$\mathbf{C}_{\text{Qphy}} \neq (\mathbf{C}_{\text{Qm}} \otimes \mathbf{C}_{\text{Qs}})^2$$

However, $\mathrm{Qphy}$ requires qlog to type-check and assemble its physical trajectories:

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

- **Physical Laws as Q(patterns):** Every physical transition template (e.g., a discrete symplectic integration step) is an invariant `Q(pattern)`.
- **Physical Trajectories as Q(workflows):** Time evolution across intervals is an assembled `Q(workflow)` bounded by finite metric budgets.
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
3. **Totality by Budget (Axiom 6):** Simulation workflows carry an explicit work ceiling in units of $U$. Unbounded velocity divergence is physically impossible; execution halts cleanly upon budget exhaustion.

### 3.3. Exact Topological Conservation (d² ≡ Q(0))
In $\mathrm{Qphy}$, conservation laws do not rely on asymptotic floating-point limits. They are exact algebraic identities derived from the **Discrete Exterior Derivative** (d):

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

Thermal noise, bus line jitter, and transmission faults maximize internal entropy ($dS_{\text{int}} \gt 0$). The system restores internal order by exporting entropy through immutable, signed Road Receipts ($\mathcal{R}_{\mathrm{road}}$).

### 4.2. Physical Calibration of the Abstract Compute Unit U
The transition from local origin Q(0) to unit Q(1) defines the Abstract Compute Unit U:
- **The Landauer Bound:** At ambient temperature ($T = 300\text{ K}$), erasing one bit of physical information dissipates minimal thermodynamic work into the environment:

$$W(U) \ge k_B T \ln 2 \approx 2.87 \times 10^{-21} \text{ J}$$

- **Platform Invariance:** In software compilation, $U$ serves as the invariant accounting quantum. Physical hardware translation layers parameterize device-specific Joule-per-$U$ conversion factors without altering high-level metric envelopes.

### 4.3. The Capacitive Memory Wall Transport Impedance
Moving a packet of bits across a distance $\ell$ on physical silicon requires charging the parasitic capacitance $C$ of the metal interconnect at operating voltage $V$ and clock frequency $f$:

$$P_{\mathrm{bus}} = \alpha C(\ell) V^2 f + I_{\mathrm{leak}} V$$

1. **Distance-Dependent Transport Cost:** Transporting bits across the Memory Wall incurs a strictly greater metric cost than local register operations ($W_{\mathrm{bus}} \gg W_{\mathrm{register}}$).
2. **Two-Axis Breakeven Grounding [v1.1.0 — CANDIDATE]:**  
   This physical impedance grounds the **work axis** of the Two-Axis Consequentiality Breakeven governing q-reuse: the capacitive transport cost $P_{\mathrm{bus}}$ is the physical source of the declared per-tier lookup work bounds `τ_U[tier(h)]` and of the bus-dissipation term of the declared direct-path cost model, while the finite signal propagation horizon of the same interconnect — the physical Q(c) anchor of §5.1, built from local dielectric propagation delays — is the physical source of the **latency axis**: the declared per-tier worst-case lookup latency bounds `τ_t = { τ_reg, τ_L1, τ_L2, τ_L3, τ_DRAM, τ_storage, τ_remote }` (cycles against the node's declared reference clock) of the Latency Telemetry Envelope ([`docs/simemp.md`](/simemp.html) §4.4). Admission remains governed by the canonical predicate of [`docs/qnPrimitive.md`](/qnPrimitive.html) §1.15/§5.9, mirrored at `docs/qlog.md` §5.2:

`Admit(Q(reuse)) ⟺ ( ΔW_compute > κ_dcc · (τ_U[tier(h)] + ε_U) ) ∧ ( Δt_compute_bound > κ_t · (τ_t[tier(h)] + ε_t) )`

   **Term provenance [v1.1.0 — CANDIDATE].** `h` is the referenced commitment and `tier(h)` its declared memory tier; `ΔW_compute` and `Δt_compute_bound` are the DCC-declared worst-case work and latency bounds of the direct compute path under the profile's declared cost model; `τ_U[tier(h)]` and `τ_t[tier(h)]` are the declared per-tier worst-case lookup bounds of the two-axis envelope, calibrated at Layer-0 onboarding through the Historical Calibration Benchmark receipt class of `docs/simemp.md` §4.4; `ε_U` and `ε_t` are the declared gateway overhead slacks; `κ_dcc` and `κ_t` are the declared advantage margins within the governance-bounded range `[1, 64]` (recommended preset `κ_dcc = 2`, `κ_t = 4`, inherited unchanged from `docs/qnPrimitive.md` §5.9). All quantities are declared, never runtime-sampled; an undeclared quantity forces the safe Direct-Compute fallback, and ties resolve to Direct Compute. Every admitted reuse executes under the Admission Ledger (`W_gross_reserve`, `W_actual_charge`, `W_refund`, `W_net`) of `docs/qnPrimitive.md` §5.9. An energetically cheap but latency-slower lookup converts the Memory Wall from a harvestable resource into a pure stall: the transport impedance formalized in this section is harvested rather than suffered only under the two-axis verdict.

---

## 5. The Canonical Physical Q(anchor) Spectrum

In $\mathrm{Qphy}$, physical constants are not hardcoded static variables. They are **constructively built Qn artifacts derived from an explicit historical-calibration-benchmark**, whose anchor status emerges as their topological centrality ($\chi$) expands across the causal DAG:

<pre>
                  THE 5 PHYSICAL Q(anchor) LANDMARKS IN Qphy
 ┌──────────┬─────────────────────────────┬────────────────────────────────────┐
 │ ARTIFACT │ ANCHOR CONTRACT DESIGNATION │ CONSTRUCTIVE DERIVATION SOURCE     │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(th_2)  │ DCC_ANCHOR_SECOND_LAW_v1    │ Calibrated via hardware sensor temp│
 │          │ (Entropy & Landauer Bound)  │ T, Q(1), and DCC_ANCHOR_LN2.       │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(c)     │ DCC_ANCHOR_CAUSAL_HORIZON_v1│ Calibrated via interconnect dielectric│
 │          │ (Finite Speed of Light c)   │ velocity in Minkowski frame Cl(1,3)│
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(ℏ)     │ DCC_ANCHOR_ACTION_PLANCK_v1 │ Calibrated via Northcott height    │
 │          │ (Bekenstein-Margolus Limit) │ ceilings and discrete state quantum│
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(Z_bus) │ DCC_ANCHOR_MEMORY_WALL_v1   │ Calibrated via bus line capacitance│
 │          │ (Ohmic Line Dissipation)    │ impedance and static leakage leak. │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(gauge) │ DCC_ANCHOR_DEC_D_v1         │ Verified via discrete coboundary   │
 │          │ (Poincaré Coboundary d²≡0)  │ topological nilpotency on mesh K.  │
 └──────────┴─────────────────────────────┴────────────────────────────────────┘
</pre>

**Canonical anchor naming [v1.1.0 — CANDIDATE].** The anchor contract designations of the table above — `DCC_ANCHOR_SECOND_LAW_v1`, `DCC_ANCHOR_CAUSAL_HORIZON_v1`, `DCC_ANCHOR_ACTION_PLANCK_v1`, `DCC_ANCHOR_MEMORY_WALL_v1`, and `DCC_ANCHOR_DEC_D_v1` — are the canonical Layer-0 calibration-benchmark anchor names of this specification: they are the designations under which the physical Q(anchor) spectrum of §5 is calibrated and referenced by Layer-0 telemetry anchoring (the role `docs/simemp.md` records for this file). The prototype spellings `Q(Zbus)` and `Q(th2)` used by the condensed specification ([`docs/AiReviews/Qn-Universe_to_QnIR-v0.1_Condensed-Specification_DRAFT-v0.1.pdf`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/Qn-Universe_to_QnIR-v0.1_Condensed-Specification_DRAFT-v0.1.pdf)) are not canon artifacts of their own: `Q(Zbus)` denotes `Q(Z_bus)` (`DCC_ANCHOR_MEMORY_WALL_v1`), and `Q(th2)` denotes `Q(th_2)` (`DCC_ANCHOR_SECOND_LAW_v1`).

### 5.1. Universal Physical Anchors and Capability Contracts
- **Q(th_2) (The Second Law Anchor):** Built from sampled thermal receipts and $\ln 2$ continued fraction generators. Enforces non-zero heat dissipation for bit-erasure.
- **Q(c) (The Relativistic Causal Horizon Anchor):** Built from local dielectric propagation delays. Enforces finite signal speed ($\tau \ge \Delta x / v_{\mathrm{signal}}$).
- **Q(ℏ) (The Quantum Action Anchor):** Built from height ceilings ($H_{\max}$) and quantum action limits. Forbids unmetered infinite information density in finite registers.
- **Q(Z_bus) (The Memory Wall Transport Anchor):** Built from parasitic wire capacitance measurements ($P = \alpha C V^2 f + I_{\mathrm{leak}} V$).
- **Q(gauge) (The Topological Conservation Anchor):** Built from simplicial mesh topology. Enforces exact coboundary nilpotency ($\mathbf{d}^2 \equiv Q(0)$).

### 5.2. The Physical Inconsistency Collapse Cascade and Circuit Breakers
If an execution profile or autonomous workflow claims a trajectory that violates an emergent physical anchor:
1. **Immediate Inconsistency Cascade:** The physical anchor destabilizes, threatening to corrupt downstream causal cones $\mathcal{C}^+(\alpha)$.
2. **Gateway Circuit Breaker:** The simemp-gateway intercepts the invalid transition, halting execution and emitting `RECEIPT_PHYSICAL_VIOLATION` (sealed Axiom-6 terminal status `REJECTION_BY_GATEWAY`, `docs/abstractionLayers.md` §3.6).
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

### 6.3. Symplectic Preservation and Drift-Free Trajectories
Physical dynamical trajectories are integrated using discrete symplectic morphisms:
- Phase space volume (Liouville's theorem) is conserved exactly.
- Each time step achieves terminal-exactness ($r = Q(0)$) or preserves exact Diophantine residuals.
- Trajectories can execute over billions of discrete steps with zero artificial numerical dissipation.

---

## 7. Functorial Tensor Symmetries and Bounded Context Ranges

### 7.1. Permutation-Invariant vs. Permutation-Sensitive Physical Tensors
Under the no-implicit-rule, every tensor interaction in $\mathrm{Qphy}$ must declare its algebraic symmetry within its DCC Profile:
- **Permutation-Invariant (`DCC_SYM_COMMUTATIVE`):** Operations where component order carries zero physical difference (e.g., thermal energy accumulation, scalar potential sums). Child hashes are sorted lexicographically, enabling $\mathcal{O}(1)$ deduplication via q-reuse.
- **Permutation-Sensitive (`DCC_SYM_NON_COMMUTATIVE`):** Operations where order dictates causality or direction (e.g., sequential time steps $S_t \otimes S_{t+\Delta t}$, non-commutative rotor sandwiches $R \vec{v} R^\dagger$). Order is strictly preserved.
- **Graded Anti-Commutative (`DCC_SYM_ANTI_COMMUTATIVE`):** Outer products of differential forms ($\vec{u} \wedge \vec{v} = -\, \vec{v} \wedge \vec{u}$). Swapping elements flips the sign parity ($\sigma \to \mathcal{I}(\sigma)$) exactly by the degree factor $(-1)^{p \cdot q}$ for homogeneous $p$- and $q$-cochains: odd-degree cochains flip $\sigma$; even-degree cochains commute.

**Rung-0 active checks [v1.1.1].** At Rung 0, `Qphy` actively checks only the declared `Qphy<unit(...)>` unit identity (Gate 9, `E_UNIT_MISMATCH`) and the `leash(...)` telemetry bound; the DEC / simplicial structures of this section (graded cochains, the exterior derivative, and their sign conditions) are Rung-1+ design targets, deferred and not executed.

### 7.2. The Four-Axis Bounded Context Range (R_ctx)
Physical state evaluations cannot occur across unbounded continuous space. Every physical evaluation requires an explicit Context Range:
1. **Scale Range:** Discrete zoom window $[z_{\min}, z_{\max}]$ parameterizing lattice resolution $\delta_z(d)$.
2. **Causal Horizon Range:** Monotonic causal index interval $[\kappa_{\mathrm{start}}, \kappa_{\mathrm{end}}]$.
3. **Dimensional Metric Frame:** Orthogonal spacetime frame $\mathcal{D}_{\mathrm{frame}} = \{d_t, d_x, d_y, d_z\}$.
4. **Thermodynamic Budget:** Maximum permissible Landauer work ceiling $W \le W_{\mathrm{budget}}$.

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
2. The system executes a sequence of symplectic Q(patterns) generating discrete Q(events).
3. Intermediate checkpoints are verified using the Anchor-Cut Invariant, allowing external auditors to verify long simulations in $\mathcal{O}(K)$ receipt validations without replaying microscopic steps.

### 8.2. Inverse Causal Reconstruction of Physical Laws
In empirical observational physics across the historical-horizon, observers measure an empirical terminal physical state $S_{\mathrm{obs}}$ (anchored as `MODAL_EMPIRICAL`) while the causal origin remains latent:

$$\text{Given } S_{\mathrm{obs}} \implies \text{Find } \big\langle S_0, \, \mathcal{H}_{\mathrm{sys}} \big\rangle \quad \text{such that} \quad \mathcal{H}(S_0) \equiv S_{\mathrm{obs}}$$

1. **Receipt Anchoring:** The observed state is ingested via verified hardware sensor receipts (`MODAL_EMPIRICAL`, $G = 1.0$).
2. **Candidate Hypothesis Generation:** Stochastic or neural modules propose ancestral Hamiltonians ($H_1 \dots H_n$).
3. **BOC Abductive Resolution:** The BOC Policy first applies Tier-1 admission (`C_valid`: `I_Id ∧ I_Met ∧ I_Sec`) and then minimizes the declared lexicographic key `LexKey(H) = ( ImplicitDeps(H), perm_π(ΔW_worst(H), M_coupling(H), P_gap(H)) )` (`docs/simemp.md` §7; `docs/boc.md` §7), selecting the physical law that minimizes unmeasured entropy ($H(S \mid \mathcal{D}) \to 0$) and Landauer dissipation as expressed through those declared metrics. Ties are adjudicated under `docs/boc.md` §6, never by a scalar compliance score.
4. **Law Sealing:** The verified physical trajectory is sealed as an emergent `Q(pattern)`, joining the empirical physical registry.

---

## 9. License and Lineage Alignment

### 9.1. Paternity Reference
All derivative physical simulation models, thermodynamic solvers, robotics world models, and intermediate execution modules derived from $\mathrm{Qphy}$ must embed the canonical attribution:

> Derived from the original work by Christophe Duy Quang Nguyen under the Scaling Source License (SSL). Parent Repository: https://github.com/cdqn5249/cdqn

### 9.2. Open Core Invariants
The core physical constants, discrete exterior calculus mechanics, and thermodynamic accounting rules remain royalty-free for academic, non-commercial, and sub-threshold deployments under the Open Core Invariants of the ssl.

### 9.3. Statutory Safe Harbor and Passive Infrastructure
$\mathrm{Qphy}$ operates as passive, neutral physical and computational modeling infrastructure. It exercises no editorial inspection over, and makes no claim upon, sovereign user content, external simulation datasets, or sovereign Payloads.

### II.9 Qchem - v1.0.4

# Qchem — Quang Chemistry: Discrete Stoichiometry, Molecular Graphs, and Reaction Energetics

| Field | Specification |
|---|---|
| **Document Title** | Qchem — Quang Chemistry: Discrete Stoichiometry, Molecular Graphs, and Reaction Energetics |
| **Version** | 1.0.3 |
| **Last Updated** | 2026-10-19 (Bao Loc, Vietnam) |
| **Author** | Christophe Duy Quang Nguyen |
| **License** | [Scaling Source License (SSL) 1.0](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |
| **Status** | Candidate Domain Specification — Category D (Complexity Degree 3) |

---

## Revision Record (v1.0.4)

Under **Axiom 13** this is a new versioned artifact; all prior content and records are preserved verbatim. This amendment resolves the verified open DeepReview v0.6 findings against `docs/simemp.md` v1.4.2, `docs/boc.md` v0.4.3, and `docs/qnPrimitive.md` v1.4.2: §5.2 binds the chemical circuit-breaker receipts to sealed Axiom-6 terminal statuses; §6.2 clarifies that `Q(bypass)` catalysis rides `OP_BYPASS`'s algebraic identity preconditions while any memory-lookup reuse is admitted only under `docs/qnPrimitive.md` §1.15/§5.9 with `W_net > 0`; and §7.1 demarcates Rung-0 active checks from deferred Rung-1+ thermodynamic structures. The sealed twelve-status registry is `docs/abstractionLayers.md` §3.6. No new term includes are introduced.

| Change | Section | Source | Type |
|---|---|---|---|
| **Receipts → sealed Axiom-6 statuses**: `RECEIPT_STOICHIOMETRIC_VIOLATION` / `RECEIPT_THERMODYNAMIC_EXHAUSTION` mapped to `REJECTION_BY_GATEWAY` / `EXPRESSION_TOO_COMPLEX` | §5.2 | `AiReviewQnIRv0.6_DeepReview.md` Section II.4 item 5; `docs/abstractionLayers.md` §3.6 | alignment |
| **`Q(bypass)` identity vs. reuse admission**: `OP_BYPASS` identity suite; reuse under §1.15/§5.9 with `W_net > 0` | §6.2 | `docs/qnPrimitive.md` §1.15/§1.16/§5.9 v1.4.2 | alignment |
| **Rung-0 demarcation**: `Qchem` abiotic isolation + `Q(metric_dot)` active; Rung-1+ thermodynamic structures deferred | §7.1 | `AiReviewQnIRv0.6_DeepReview.md` | clarification |

## Normative References

The following documents establish the physical, structural, and legal constraints governing this specification. If a technical conflict arises, [`simemp.md`](/simemp.html) governs; if a structural conflict arises, [`abstractionLayers.md`](/abstractionLayers.html) governs; if a legal conflict arises, [`LICENSE.md`](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) governs. References are deliberately version-unpinned: each target document's front matter carries its own authoritative version, so this specification never duplicates drift-prone patch state.

| Document | Role | Target |
|---|---|---|
| `docs/simemp.md` | Constitutional constraints, thermodynamics, and [Dependencies Determinism](/glossary.html#dependencies-determinism) | [simemp.html](/simemp.html) |
| `docs/abstractionLayers.md` | Layer architecture and [SIMEMP Gateway](/glossary.html#simemp-gateway) validation | [abstractionLayers.html](/abstractionLayers.html) |
| `docs/qnPrimitive.md` | Universal Envelope, operational axioms, and [Optimization Morphisms](/glossary.html#q-reuse) | [qnPrimitive.html](/qnPrimitive.html) |
| `docs/q0_q1.md` | Primary genesis origin [Q(0)](/glossary.html#q0) and first unit [Q(1)](/glossary.html#q1) | [q0_q1.html](/q0_q1.html) |
| `docs/q2_q9.md` | Single-digit secondary DCC anchors and parity partitions | [q2_q9.html](/q2_q9.html) |
| `docs/qm.md` | Constructive numeric leaf substrate and Diophantine division constraints | [qm.html](/qm.html) |
| `docs/qm_geometry.md` | Multi-axial frames, Clifford geometric algebra, and float-free rotations | [qm_geometry.html](/qm_geometry.html) |
| `docs/qm_calculus.md` | Discrete Exterior Calculus, continued fractions, and invariant dynamics | [qm_calculus.html](/qm_calculus.html) |
| `docs/qexpr.md` | Layer 3 Content-Addressed Expression DAG container | [qexpr.html](/qexpr.html) |
| `docs/qs.md` | Constructive relational intent and [Intent Contracts](/glossary.html#intent-contract) | [qs.html](/qs.html) |
| `docs/qlog.md` | Constructive type theory, pattern verification, and inferential modes | [qlog.html](/qlog.html) |
| `docs/qphy.md` | Discrete field dynamics, computational thermodynamics, and physical entropy | [qphy.html](/qphy.html) |
| `LICENSE.md` | Scaling Source License 1.0 governing the [Licensed Work](/glossary.html#licensed-work) | [LICENSE.md](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |

---

## 1. Epistemic Stance and Working Hypothesis Notice

### 1.1. Constructive Working Hypothesis Baseline
This specification is formulated within the Recursive Search Loop ([`docs/simemp.md`](/simemp.html) §2). It establishes **$\mathrm{Qchem}$ (Quang Chemistry)** as an emergent composite domain formed by the categorical tensor product of physical thermodynamics and constructive mathematics:

$$\mathbf{C}(\text{Qchem}) \equiv \mathbf{C}(\text{Qphy}) \otimes \mathbf{C}(\text{Qm})$$

All formulations herein represent provisionally consistent hypotheses. In accordance with the Anti-Calcification Principle, permanent finality is reserved until physical execution feedback is derived across chemical simulation runtimes. The architecture preserves structural elasticity through structural-indirection.

### 1.2. Abiotic Boundary and the Exclusion of Semantic Intent
Chemistry models the organization of matter governed by valence electrons, molecular bonds, and thermodynamic equilibria. Unlike biological or cognitive domains, **abiotic chemical matter possesses zero semantic agency, legal liability, or teleological intent**:

$$\mathbf{C}(\text{Qchem}) \cap \mathbf{C}(\text{Qs}) \equiv \emptyset$$

Chemical reaction steps transition spontaneously under physical thermodynamic potential ($\Delta G \le 0$) and Diophantine stoichiometric balance. Attributing intent ($\mathrm{Qs}$) to abiotic reactions is a category error. All transitions satisfy dependencies-determinism:

$$H(S_t \mid \mathcal{D}(S_t)) = 0$$

<pre>
 ┌──────────────────────────────────────┬──────────────────────────────────────┐
 │ CLASSICAL COMPUTATIONAL CHEMISTRY    │ Qchem CONSTRUCTIVE CHEMICAL PHYSICS  │
 ├──────────────────────────────────────┼──────────────────────────────────────┤
 │ • Continuous floating-point energy   │ • Exact Diophantine stoichiometry    │
 │   surfaces with accumulated drift.   │   matrix balance: S · v ≡ Q(0).      │
 │ • Lossy atomic coordinate models     │ • Content-Addressed Molecular DAGs   │
 │   vulnerable to geometric roundoff.  │   with exact Clifford stereochemistry│
 │ • Unmetered simulation loops         │ • Reaction steps as Q(patterns);     │
 │   ignoring Landauer dissipation.     │   catalysis as Category B Q(bypass). │
 └──────────────────────────────────────┴──────────────────────────────────────┘
</pre>

---

## 2. Discrete Molecular Graphs and Stereochemistry

### 2.1. Atoms and Valence Bonds as Content-Addressed DAGs
Molecules are represented within qexpr Content-Addressed Expression DAGs (cae-dag):
- **Atomic Vertices:** Each atom is an immutable leaf artifact carrying atomic number $Z \in \mathbb{N}$, discrete mass number $A \in \mathbb{N}$, and formal oxidation state.
- **Valence Bonds as Clifford Blades:** Covalent, ionic, and coordination bonds are modeled as localized Clifford multivector blades (`docs/qm_geometry.md`), declaring discrete bond order ($1, 2, 3$) and directional orientation.
- **Deduplication via Hash-Consing:** Identical molecular sub-structures share identical commitment hashes $\mathcal{H}(\text{Molecule})$. Common functional groups are allocated once in memory, maximizing q-reuse at zero marginal Landauer cost ($\Delta W = 0$).

### 2.2. Stereochemical Chirality via Clifford Sign Parity (σ)
Enantiomers (chiral mirror-image molecules such as D- and L-amino acids) share identical scalar connectivity, bond lengths, and atom counts. Classical cheminformatics often relies on ambiguous textual conventions (R/S or D/L labels).

In $\mathrm{Qchem}$, molecular chirality is an exact algebraic invariant governed by the spatial reflection involution $\mathcal{I}_d$ and the 3D pseudoscalar $I_3 = \vec{e}_1 \wedge \vec{e}_2 \wedge \vec{e}_3$:
- The spatial inversion of a chiral center inverts its oriented grade-3 volume blade.
- The resulting enantiomer is distinguished by its **Sign Parity** ($\sigma \in \{\ominus, \oplus\}$).
- Enantiomeric transformations preserve exact unitary norms without floating-point trigonometric drift.

---

## 3. Exact Diophantine Stoichiometry

### 3.1. The Stoichiometric Null-Space Invariant
In classical software, reaction mass balances frequently accumulate numerical roundoff errors. In $\mathrm{Qchem}$, chemical reactions are **exact Diophantine balance equations**:
- Let $M$ elements react across $N$ molecular species. The stoichiometric matrix $\mathbf{S} \in \mathbb{Z}^{M \times N}$ maps integer elemental coefficients.
- A valid chemical reaction flux vector $\vec{v} \in \mathbb{N}^N$ satisfies the Diophantine null-space constraint under terminal-exactness ($r = Q(0)$):

$$\mathbf{S} \cdot \vec{v} \equiv Q(0)$$

Elemental mass, atom counts, and net electric charges balance identically. Truncation error is zero by construction.

### 3.2. Redox Electron Quanta and Charge Conservation
Oxidation-reduction reactions involve discrete electron transfers:
- Electrons exist as indivisible integer charge carriers ($z \in \mathbb{Z}$). Fractional electron transfers are barred.
- The net charge transition across reactants and products evaluates to genesis origin $Q(0)$, guaranteeing exact conservation of electric charge under `DCC_ANCHOR_DEC_D_v1`.

---

## 4. Non-Equilibrium Chemical Thermodynamics

### 4.1. Gibbs Free Energy Reaction Spontaneity
Chemical reaction feasibility is governed by **Non-Equilibrium Thermodynamics** (`docs/qphy.md` §4):
- **Spontaneity Criterion:** At constant temperature and pressure, an abiotic chemical reaction transitions spontaneously if and only if its change in Gibbs free energy is negative or zero:

$$\Delta G = \Delta H - T \Delta S \le Q(0)$$

- **Thermal Activation Barriers ($E_a$):** Reactions possessing an activation energy barrier require absorbing a discrete thermal work packet from the local environment, metered by the local metric-envelope.

### 4.2. Chemical Equilibrium as Continued Fraction Convergents
Chemical equilibrium constants ($K_{\mathrm{eq}}$) are held symbolically inside `Qexpr` as deterministic continued fraction partial convergents (`OP_CF`):

$$K_{\mathrm{eq}} = [a_0; \, a_1, \, a_2, \, \dots]$$

Evaluating reaction quotients to zoom level $z$ generates exact rational pairs without continuous exponential floating-point approximations.

---

## 5. The Chemical Q(anchor) Spectrum

$\mathrm{Qchem}$ grounds its physical and chemical constants in universal Q(anchor) entities derived from the historical-calibration-benchmark:

<pre>
                  THE CANONICAL CHEMICAL Q(anchor) SPECTRUM
 ┌──────────┬─────────────────────────────┬────────────────────────────────────┐
 │ ARTIFACT │ ANCHOR CONTRACT DESIGNATION │ INVARIANT CHEMICAL REALITY         │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(N_A)   │ DCC_ANCHOR_AVOGADRO_v1      │ Exact Integer Mole Entity Count:   │
 │          │ (Avogadro Constant)         │ N_A ≡ 602,214,076 × 10¹⁵ mol⁻¹     │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(stoich)│ DCC_ANCHOR_STOICHIOMETRY_v1 │ Lavoisier-Dalton Mass Invariant:   │
 │          │ (Atom Count Conservation)   │ Diophantine null-space S·v ≡ Q(0). │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(th_2)  │ DCC_ANCHOR_SECOND_LAW_v1    │ Gibbs Dissipation Spontaneity:     │
 │          │ (Thermodynamic Invariant)   │ ΔG ≤ Q(0) (Inherited from Qphy).   │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(e)     │ DCC_ANCHOR_E_CHARGE_v1      │ Discrete Faraday Redox Quanta:     │
 │          │ (Elementary Charge Unit)    │ Integer electron exchange (z ∈ ℤ). │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(chiral)│ DCC_ANCHOR_CHIRALITY_v1     │ Pasteur Stereochemical Symmetry:   │
 │          │ (Enantiomeric Parity)       │ Clifford reflection involution I_d.│
 └──────────┴─────────────────────────────┴────────────────────────────────────┘
</pre>

### 5.1. Universal Chemical Anchors and Capability Contracts
- **`Q(N_A)` (The Avogadro Anchor):** Formalizes the exact discrete bridge between microscopic atomic integer counts and macroscopic molar thermodynamics: $N_A \equiv 602{,}214{,}076 \times 10^{15}\text{ entities/mol}$.
- **`Q(stoich)` (The Stoichiometric Anchor):** Enforces nuclear and elemental conservation across chemical transformations without fractional atom leakage.
- **Q(th_2) (The Second Law Gibbs Anchor):** Mandates that endergonic reactions ($\Delta G \gt 0$) cannot occur without coupled exergonic work.
- **`Q(e)` (The Redox Charge Anchor):** Restricts electrochemical electron transfers to discrete integer quanta of $Q(1)$.
- **`Q(chiral)` (The Stereochemical Anchor):** Enforces spatial reflection parity over chiral tetrahedral carbon centers.

### 5.2. Chemical Inconsistency Cascade and Gateway Interception
If an automated reaction proposal or molecular simulation claims an unphysical reaction:
1. **Immediate Inconsistency Cascade:** The stoichiometric or thermodynamic anchor destabilizes, threatening downstream mass-action models.
2. **Gateway Interception:** The simemp-gateway intercepts the invalid balance, emitting `RECEIPT_STOICHIOMETRIC_VIOLATION` (sealed Axiom-6 terminal `REJECTION_BY_GATEWAY`) or `RECEIPT_THERMODYNAMIC_EXHAUSTION` (sealed Axiom-6 terminal `EXPRESSION_TOO_COMPLEX`; `docs/abstractionLayers.md` §3.6).
3. **Execution Termination:** The invalid reaction workflow is rejected before consuming physical compute or dispatching automated laboratory synthesis actuators.

---

## 6. Reaction Kinetics as Q(patterns) and Q(workflows)

### 6.1. Elementary Reaction Steps as Q(patterns)
An elementary chemical reaction step is an invariant **Q(pattern)**:

$$\mathcal{P}_{\mathrm{rxn}}: \mathcal{H}(\text{Reactants}) \xrightarrow{\quad \mathcal{M}_{\mathrm{kinetics}} \quad} \mathcal{H}(\text{Products})$$

It defines a reproducible, discrete transformation mapping reactant commitment hashes to product hashes under explicit thermodynamic constraints.

### 6.2. Reaction Cascades as Q(workflows) and Catalysis as Q(bypass)
Multi-step chemical syntheses, polymerizations, and reaction networks are assembled as **Q(workflows)**:
- **Work Budgets:** Reaction sequences operate within a declared Metric Envelope, tracking thermal work and Landauer dissipation.
- **Catalytic Optimization via q-bypass:** A catalyst lowers the activation energy barrier ($E_a' \ll E_a$) without altering overall equilibrium ($\Delta G$). In $\mathrm{Qchem}$, catalysis is formalized as an execution short-circuit: the gateway recognizes the catalytic agent, bypasses the slow uncatalyzed route, and emits `RECEIPT_CATALYTIC_BYPASS` in $\mathcal{O}(1)$ dispatch time. `Q(bypass)` is governed by `OP_BYPASS`'s algebraic identity preconditions (`docs/qnPrimitive.md` §1.16), not by a memory-tier lookup; any reuse-like memory lookup remains admitted only under the Two-Axis Consequentiality Predicate of §1.15/§5.9 with a non-zero net ledger charge (`W_net > 0`).

---

## 7. The Boundary Between Qchem and Qbio

### 7.1. Stratification of Abiotic Matter vs. Living Systems
To preserve the **No-Implicit Rule**, the architecture maintains a strict epistemic boundary between chemistry and biology:
- **$\mathrm{Qchem}$ (Abiotic Chemistry):** Models molecular graphs, valence interactions, and reaction kinetics. It operates with zero intentional agency ($\mathrm{Qs} = \emptyset$).
- **Qbio (Living Biosemiotics):** Emerges when chemical networks are coupled to **informational semantics ($\mathrm{Qs}$)**:

$$\mathbf{C}(\text{Qbio}) \equiv \mathbf{C}(\text{Qchem}) \otimes \mathbf{C}(\text{Qs})$$

### 7.2. The Biosemiotic Leap
Living systems differ from abiotic chemistry because their molecules serve as **informational codes**:
- An abiotic crystal grows purely via $\Delta G$ minimization ($\mathrm{Qchem}$).
- A strand of DNA guides protein synthesis via a codon translation code ($\mathrm{Qbio} = \mathrm{Qchem} \otimes \mathrm{Qs}$).
- Active inference and metabolic regulation introduce teleological intent contracts, which are strictly barred from abiotic $\mathrm{Qchem}$.

**Rung-0 demarcation [v1.0.4].** At Rung 0, `Qchem` actively checks the abiotic isolation rule ($\mathrm{Qs} = \emptyset$; `Qchem ∩ {Qs} = ∅`) and the exact `Q(metric_dot)` contraction over declared scalar operands; the fuller thermodynamic structures of §4 (free-energy surfaces, equilibrium convergents) are Rung-1+ design targets, deferred and not executed.

---

## 8. Causal Trajectories: Forward Synthesis vs. Inverse Spectroscopy

$\mathrm{Qchem}$ accommodates both directions across the causal arrow:

<pre>
               THE DUAL CAUSAL DIRECTIONS IN Qchem
 ┌─────────────────────────────────────────────────────────────────────────────┐
 │ FORWARD SYNTHESIS : Retrosynthesis Planning (Reactants ──► Target Molecule) │
 │ • Domain : Chemical manufacturing, automated synthesis, materials design.   │
 │ • Pipeline: Precursors ──► Q(workflows) ──► Verified Product Molecule.      │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ INVERSE RECONSTRUCTION : Analytical Chemistry (Spectrogram ──► Molecule)   │
 │ • Domain : Mass spectrometry, NMR spectroscopy, environmental forensics.    │
 │ • Pipeline: Spectral Receipt S_obs ──► Qlog Abduction ──► Molecular Graph   │
 └─────────────────────────────────────────────────────────────────────────────┘
</pre>

### 8.1. Forward Synthesis Planning (Q(workflows))
Forward chemical synthesis compiles a path from available chemical precursors to a target molecule:
1. Target molecular graph $\mathcal{H}(\text{Target})$ is declared.
2. $\mathrm{Qlog}$ compiles a sequence of elementary reaction `Q(patterns)`.
3. Each step verifies $\Delta G \le Q(0)$ and stoichiometric balance, emitting a chained road receipt vector.

### 8.2. Inverse Causal Reconstruction of Molecular Graphs
In analytical chemistry across the historical-horizon, an instrument measures an empirical spectral signature $S_{\mathrm{obs}}$ (anchored as `MODAL_EMPIRICAL`, e.g., mass-to-charge ratios $m/z$, NMR chemical shifts) while the molecular identity remains unknown:

$$\text{Given } S_{\mathrm{obs}} \implies \text{Find } \big\langle \mathcal{H}(\text{Molecule}), \, \mathcal{M}_{\mathrm{frag}} \big\rangle \quad \text{such that} \quad \mathcal{M}(\text{Molecule}) \equiv S_{\mathrm{obs}}$$

1. **Receipt Ingestion:** Mass spectrometer readings are anchored as verified sensor receipts (`MODAL_EMPIRICAL`, $G = 1.0$).
2. **Candidate Hypothesis Generation:** Stochastic or neural engines propose candidate molecular graphs ($M_1 \dots M_n$).
3. **BOC Abductive Resolution:** The BOC Policy selects the candidate graph that matches the observed fragmentation peaks while minimizing unmeasured conditional entropy ($H(S \mid \mathcal{D}) \to 0$).
4. **Structure Sealing:** The reconstructed molecular graph is sealed into the local chemical registry.

---

## 9. License and Lineage Alignment

### 9.1. Paternity Reference
All derivative chemical simulation models, synthesis planners, spectroscopy engines, and intermediate execution modules derived from $\mathrm{Qchem}$ must embed the canonical attribution:

> Derived from the original work by Christophe Duy Quang Nguyen under the Scaling Source License (SSL). Parent Repository: https://github.com/cdqn5249/cdqn

### 9.2. Open Core Invariants
The core chemical constants, discrete stoichiometry solvers, and thermodynamic balance rules remain royalty-free for academic, non-commercial, and sub-threshold deployments under the Open Core Invariants of the ssl.

### 9.3. Statutory Safe Harbor and Passive Infrastructure
$\mathrm{Qchem}$ operates as passive, neutral chemical and computational modeling infrastructure. It exercises no editorial inspection over, and makes no claim upon, sovereign user content, external chemical libraries, or sovereign Payloads.

### II.10 Qbio - v1.0.3

# Qbio — Quang Biology: Biosemiotics, Metabolic Homeostasis, and Active Inference

| Field | Specification |
|---|---|
| **Document Title** | Qbio — Quang Biology: Biosemiotics, Metabolic Homeostasis, and Active Inference |
| **Version** | 1.0.2 |
| **Last Updated** | 2026-10-19 (Bao Loc, Vietnam) |
| **Author** | Christophe Duy Quang Nguyen |
| **License** | [Scaling Source License (SSL) 1.0](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |
| **Status** | Candidate Domain Specification — Category D (Complexity Degree 3) |

---

## Revision Record (v1.0.3)

Under **Axiom 13** this is a new versioned artifact; all prior content and records are preserved verbatim. This amendment resolves the verified open DeepReview v0.6 findings against `docs/simemp.md` v1.4.2, `docs/boc.md` v0.4.3, and `docs/qnPrimitive.md` v1.4.2: §3.1 replaces scalar SIMEMP-compliance maximization with the two-stage BOC policy (`C_valid` then `LexKey` minimization); §6.2 aligns `Q(reuse)`/`Q(bypass)` with `docs/qnPrimitive.md` §1.15–§1.16/§5.9; §4.2/§7.2 bind the metabolic receipts to sealed Axiom-6 terminal statuses; §4.1 declares `Q(atp)`'s work quantum as profile-declared exact data rather than an approximation; the §4 anchor table closes the truncated `Q(blanket)`/`Q(autocat)` cells; and §4.1 demarcates Rung-0 from deferred Rung-1+ variational structures. The sealed twelve-status registry is `docs/abstractionLayers.md` §3.6. No new term includes are introduced.

| Change | Section | Source | Type |
|---|---|---|---|
| **Two-stage BOC** replaces scalar compliance maximization | §3.1 | `AiReviewQnIRv0.6_DeepReview.md` Section II.4 item 5; `docs/simemp.md` §7; `docs/boc.md` v0.4.3 | alignment |
| **`Q(reuse)`/`Q(bypass)` aligned** with §1.15–§1.16/§5.9 | §6.2 | `docs/qnPrimitive.md` v1.4.2 | alignment |
| **Receipts → sealed statuses**: starvation `REJECTION_BY_GATEWAY`, homeostatic collapse `EXPRESSION_TOO_COMPLEX`, metabolic exhaustion `BUDGET_EXHAUSTED` | §4.2, §7.2 | `docs/abstractionLayers.md` §3.6 | alignment |
| **`Q(atp)` exact bound** (no `≈ 20 U`) + table paren fixes | §4, §4.1 | `AiReviewQnIRv0.6_DeepReview.md` | clarification |
| **Rung-0 demarcation** (`Q(blanket)`, `metabolic_cap` active; variational Rung-1+ deferred) | §4.1 | `AiReviewQnIRv0.6_DeepReview.md` | clarification |

## Normative References

The following documents establish the physical, structural, and legal constraints governing this specification. If a technical conflict arises, [`simemp.md`](/simemp.html) governs; if a structural conflict arises, [`abstractionLayers.md`](/abstractionLayers.html) governs; if a legal conflict arises, [`LICENSE.md`](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) governs. References are deliberately version-unpinned: each target document's front matter carries its own authoritative version, so this specification never duplicates drift-prone patch state.

| Document | Role | Target |
|---|---|---|
| `docs/simemp.md` | Constitutional constraints, thermodynamics, and [Dependencies Determinism](/glossary.html#dependencies-determinism) | [simemp.html](/simemp.html) |
| `docs/abstractionLayers.md` | Layer architecture and [SIMEMP Gateway](/glossary.html#simemp-gateway) validation | [abstractionLayers.html](/abstractionLayers.html) |
| `docs/qnPrimitive.md` | Universal Envelope, operational axioms, and [Optimization Morphisms](/glossary.html#q-reuse) | [qnPrimitive.html](/qnPrimitive.html) |
| `docs/q0_q1.md` | Primary genesis origin [Q(0)](/glossary.html#q0) and first unit [Q(1)](/glossary.html#q1) | [q0_q1.html](/q0_q1.html) |
| `docs/q2_q9.md` | Single-digit secondary DCC anchors and parity partitions | [q2_q9.html](/q2_q9.html) |
| `docs/qm.md` | Constructive numeric leaf substrate and Diophantine division constraints | [qm.html](/qm.html) |
| `docs/qm_geometry.md` | Multi-axial frames, Clifford geometric algebra, and float-free rotations | [qm_geometry.html](/qm_geometry.html) |
| `docs/qm_calculus.md` | Discrete Exterior Calculus, continued fractions, and invariant dynamics | [qm_calculus.html](/qm_calculus.html) |
| `docs/qexpr.md` | Layer 3 Content-Addressed Expression DAG container | [qexpr.html](/qexpr.html) |
| `docs/qs.md` | Constructive relational intent and [Intent Contracts](/glossary.html#intent-contract) | [qs.html](/qs.html) |
| `docs/qlog.md` | Constructive type theory, pattern verification, and inferential modes | [qlog.html](/qlog.html) |
| `docs/qphy.md` | Discrete field dynamics, computational thermodynamics, and physical entropy | [qphy.html](/qphy.html) |
| `docs/qchem.md` | Discrete stoichiometry, molecular graphs, and reaction energetics | [qchem.html](/qchem.html) |
| `LICENSE.md` | Scaling Source License 1.0 governing the [Licensed Work](/glossary.html#licensed-work) | [LICENSE.md](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |

---

## 1. Epistemic Stance and Working Hypothesis Notice

### 1.1. Constructive Working Hypothesis Baseline
This specification is formulated within the Recursive Search Loop ([`docs/simemp.md`](/simemp.html) §2). It establishes **Qbio (Quang Biology)** as an emergent biosemiotic domain derived from the categorical tensor product of chemistry and semantics:

$$\mathbf{C}(\text{Qbio}) \equiv \mathbf{C}(\text{Qchem}) \otimes \mathbf{C}(\text{Qs})$$

All formulations herein represent provisionally consistent hypotheses. In accordance with the Anti-Calcification Principle, permanent finality is reserved until biological simulation feedback is derived across living cellular runtimes. The architecture preserves structural elasticity through structural-indirection.

### 1.2. The Biosemiotic Boundary: Life as Coded Chemistry
A living organism is not merely a complex chemical mixture; it is a **biosemiotic system** wherein molecular reaction networks are coupled to **informational code channels**:
- Abiotic molecules in qchem react spontaneously under physical thermodynamic potential ($\Delta G \le 0$).
- Biological systems in $\mathrm{Qbio}$ process **informational intent**: nucleic acid sequences represent symbolic instructions that guide metabolic synthesis.

Living entities maintain non-equilibrium steady states against environmental entropy by consuming metabolic energy. Every biological state transition satisfies dependencies-determinism:

$$H(S_t \mid \mathcal{D}(S_t)) = 0$$

<pre>
 ┌──────────────────────────────────────┬──────────────────────────────────────┐
 │ CLASSICAL CONTINUOUS BIOLOGY         │ Qbio CONSTRUCTIVE BIOSEMIOTICS       │
 ├──────────────────────────────────────┼──────────────────────────────────────┤
 │ • Continuous floating-point ODEs and │ • Exact Diophantine metabolic graphs │
 │   stochastic gene network drifts.    │   and discrete codon translation.    │
 │ • Vitalist or heuristic agency      │ • Active inference under formal      │
 │   lacking thermodynamic metering.    │   Friston free energy bounds.        │
 │ • Unmetered growth loops ignoring    │ • Metabolic totality by budget:      │
 │   substrate Landauer limits.         │   ATP hydrolysis metered in U units. │
 └──────────────────────────────────────┴──────────────────────────────────────┘
</pre>

---

## 2. Categorical Formulation: Qchem Coupled to Qs

### 2.1. The Biosemiotic Tensor Product
$\mathrm{Qbio}$ is constructed constructively through the tensor product:

$$\mathbf{C}(\text{Qbio}) = \big( \mathbf{C}(\text{Qphy}) \otimes \mathbf{C}(\text{Qm}) \big) \otimes \mathbf{C}(\text{Qs})$$

- **The Chemical Substrate ($\mathrm{Qchem}$):** Provides discrete atomic molecular graphs, Diophantine stoichiometry ($\mathbf{S} \cdot \vec{v} \equiv Q(0)$), and Gibbs free energy dissipation ($\Delta G \le 0$).
- **The Semantic Channel ($\mathrm{Qs}$):** Provides symbolic intent contracts, functional pregroup grammars, and teleological agency (self-preservation and replication).

### 2.2. Genetic Code as Content-Addressed Translation
In $\mathrm{Qbio}$, DNA and RNA sequences are represented as linear **Content-Addressed Expression DAGs (cae-dag)**:
- **Codons as Discrete Tokens:** Triplet nucleotide bases $\{A, U, G, C\}^3$ form an exact discrete alphabet of 64 tokens.
- **The Translation Morphism:** Ribosomal translation is an invariant discrete mapping:

$$\mathcal{M}_{\mathrm{translation}}: \text{Codon}^{64} \longrightarrow \text{AminoAcid}^{20} \cup \{ \text{STOP} \}$$

- **Hash-Consing Deduplication:** Identical genetic motifs and conserved protein domains share the exact same cryptographic hash $\mathcal{H}(\text{Domain})$, enabling $\mathcal{O}(1)$ structural comparison and zero marginal Landauer allocation via q-reuse.

---

## 3. Non-Equilibrium Metabolic Homeostasis and Free Energy

### 3.1. Variational Free Energy and Active Inference
A living organism persists by minimizing **Variational Free Energy** (Karl Friston formulation). Under `docs/simemp.md` (§4.2), an organism is an open dissipative system that avoids internal entropy maximization by generating predictive models of its environment:

$$F = \text{Internal Bound Energy} - T \cdot \text{Information Entropy}$$

1. **Active Inference Loops:** An organism generates actions to fulfill its metabolic intent-contract, ensuring that environmental surprises (entropy spikes) remain bounded.
2. **Deterministic Selection via BOC:** Internal homeostatic adaptations are selected via the BOC Policy, maximizing survival compliance while minimizing Landauer dissipation.

### 3.2. Entropy Export Across the Cellular Membrane
Living systems survive by acting as **Prigogine dissipative engines**:

$$dS = dS_{\text{int}} + dS_{\text{ext}}, \quad \text{where } dS_{\text{ext}} \lt 0$$

The cell consumes nutrient molecules possessing high chemical potential and excretes degraded waste products, exporting operational entropy via signed metabolic receipts ($\mathcal{R}_{\mathrm{metabolic}}$).

---

## 4. The Canonical Biological Q(anchor) Spectrum

$\mathrm{Qbio}$ grounds living systems in five universal Q(anchor) entities derived from the historical-calibration-benchmark:

<pre>
                  THE CANONICAL BIOLOGICAL Q(anchor) SPECTRUM
 ┌──────────┬─────────────────────────────┬────────────────────────────────────┐
 │ ARTIFACT │ ANCHOR CONTRACT DESIGNATION │ INVARIANT BIOLOGICAL REALITY       │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(codon) │ DCC_ANCHOR_GENETIC_CODE_v1  │ Discrete Universal Genetic Code:   │
 │          │ (Codon-to-Peptide Mapping)  │ Exact 64-triplet to 20-amino map.  │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │Q(blanket)│ DCC_ANCHOR_MARKOV_BLANKET_v1│ Topological Boundary Isolation:    │
 │          │ (Membrane Containment)      │ H(S_int | S_blanket, S_ext) = 0.   │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(atp)   │ DCC_ANCHOR_METABOLIC_ATP_v1 │ Cellular Energy Currency:          │
 │          │ (Hydrolysis Work Quantum)   │ ΔG_ATP = declared exact bound.     │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(homeo) │ DCC_ANCHOR_HOMEOSTASIS_v1   │ Active Inference & Free Energy:    │
 │          │ (Variational Free Energy)   │ Internal entropy bounded: S ≤ S_max│
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │Q(autocat)│ DCC_ANCHOR_AUTOCATALYTIC_v1 │ Autocatalytic Network Closure:     │
 │          │ (Self-Sustaining Cycles)    │ Closed catalytic loops in Qchem.   │
 └──────────┴─────────────────────────────┴────────────────────────────────────┘
</pre>

### 4.1. Universal Biological Anchors and Capability Contracts
- **`Q(codon)` (The Genetic Code Anchor):** Enforces the universal translation mapping between nucleotide sequences and peptide synthesis without unmetered amino acid drift.
- **`Q(blanket)` (The Markov Blanket Anchor):** Formalizes cellular membranes as topological boundaries ensuring statistical and causal insulation between internal physiology and external noise.
- **`Q(atp)` (The Metabolic Work Quantum):** Calibrates ATP hydrolysis to the Abstract Compute Unit U by a **finite exact bound declared by the active DCC profile** (`ΔG_ATP` is profile data, never an approximation), grounding metabolic work directly into Landauer limits ($W \ge k_B T \ln 2$).
- **`Q(homeo)` (The Homeostasis Anchor):** Enforces hard ceilings on internal operational entropy, preventing metabolic collapse.
- **`Q(autocat)` (The Autocatalytic Closure Anchor):** Enforces self-sustaining reaction loops where metabolic enzymes catalyze their own production.

**Rung-0 demarcation [v1.0.3].** At Rung 0, `Qbio` actively checks the `Q(blanket)` boundary declaration and the `metabolic_cap(...)` envelope; the variational free-energy structures of §4 (`Q(homeo)`, entropy ceilings) are Rung-1+ design targets, deferred and not executed.

### 4.2. Biological Inconsistency Cascade and Metabolic Halting
If a biological simulation or genetic algorithm proposes a non-viable organism:
1. **Immediate Inconsistency Cascade:** The homeostasis or ATP anchor destabilizes ($\chi \lt \Theta_\chi$), threatening systemic physiological collapse.
2. **Gateway Interception:** The simemp-gateway halts execution deterministically, emitting `RECEIPT_METABOLIC_STARVATION` (sealed Axiom-6 terminal `REJECTION_BY_GATEWAY`) or `RECEIPT_HOMEOSTATIC_COLLAPSE` (sealed Axiom-6 terminal `EXPRESSION_TOO_COMPLEX`; `docs/abstractionLayers.md` §3.6).
3. **Organism Death as Clean Halting:** Under **Axiom 6** (Totality by Budget), biological death is modeled as an explicit, bounded terminal receipt, preventing unmetered necrotic execution loops.

---

## 5. Morphogenesis on Discrete Simplicial Complexes

### 5.1. Reaction-Diffusion Cochain Systems
Morphogenesis (e.g., Turing pattern formation, embryonic tissue layering) is modeled in $\mathrm{Qbio}$ using Discrete Exterior Calculus (DEC) on simplicial meshes $K$ (`docs/qm_calculus.md`):
- Morphogen concentrations are represented as discrete $0$-cochains on mesh vertices.
- Diffusion is evaluated via the discrete Laplace–Beltrami operator: $\Delta = \mathbf{d}\delta + \delta\mathbf{d}$.
- Chemical activation and inhibition evaluate through Diophantine integer kinetics in $\mathrm{Qchem}$.

### 5.2. Topological Closure and the Markov Blanket
A biological tissue or single cell possesses an explicit **Markov Blanket**:
- The boundary is discretized as an oriented $(n-1)$-simplicial sub-complex $\partial K$.
- Information and chemical transport across the boundary must cross an explicit gateway.
- Sensory inputs and active motor outputs are metered, preventing unmodeled external state drift ($H(S_{\text{int}} \mid S_{\text{blanket}}, S_{\text{ext}}) = 0$).

---

## 6. Metabolic Pathways as Q(workflows) and Catalytic Networks

### 6.1. Enzymatic Cascades as Q(patterns)
An enzymatic transformation (e.g., glycolysis, Krebs cycle step) is an invariant **Q(pattern)**:

$$\mathcal{P}_{\mathrm{enzyme}}: \mathcal{H}(\text{Substrate}) \xrightarrow{\quad \mathcal{M}_{\mathrm{enzyme}} \quad} \mathcal{H}(\text{Product})$$

Each enzyme acts as an execution contract requiring an explicit co-factor and an ATP energy packet, dissipating heat according to $\mathrm{Qphy}$ constraints.

### 6.2. Autocatalytic Sets and Category B Optimization
Complex metabolic networks form closed autocatalytic sets (Gánti Chemoton model):
- In $\mathrm{Qbio}$, recurring metabolic cycles leverage q-reuse, retrieving cached intermediate enzyme hashes rather than reallocating memory bits across the Memory Wall; the reuse is admitted only under the Two-Axis Consequentiality Predicate of `docs/qnPrimitive.md` §1.15/§5.9, with non-zero net ledger charge (`W_net > 0`) after the lookup cost is posted.
- Allosteric regulation operates via q-bypass: feedback inhibition short-circuits redundant metabolic synthesis in $\mathcal{O}(1)$ dispatch time once concentration thresholds are satisfied; `Q(bypass)` is governed by `OP_BYPASS`'s algebraic identity preconditions (`docs/qnPrimitive.md` §1.16), not by a memory-tier lookup.

---

## 7. Biological Agency and the Non-Rogue Invariant

### 7.1. Cellular Agency Bounded by Intent Contracts
Biological agency (chemotaxis, immune defense, cellular differentiation) is governed by **Structural Intent Contracts** (`docs/qs.md` §5):
- An immune cell hunting a pathogen operates under an explicit capability contract (`DCC_BIO_IMMUNE_v1`).
- The cell possesses finite authority: it cannot mutate its foundational genesis origin $Q(0)$ or attack self-tissue without violating its DCC boundary.

### 7.2. The Thermodynamic Death Barrier (Metabolic Exhaustion)
Under the **non-rogue-invariant**:
1. No biological agent or synthetic cellular automaton can achieve unmetered runaway growth.
2. Every cellular division and signaling step burns an explicit work quota in units of $U$ via metric-exhaustion.
3. When local ATP or nutrient budgets reach zero, the agent physically halts, emitting an immutable termination receipt (`RECEIPT_METABOLIC_EXHAUSTION`; sealed Axiom-6 terminal `BUDGET_EXHAUSTED`).

---

## 8. Causal Trajectories: Forward Development vs. Inverse Phylogenetics

$\mathrm{Qbio}$ accommodates both directions across the causal arrow:

<pre>
               THE DUAL CAUSAL DIRECTIONS IN Qbio
 ┌─────────────────────────────────────────────────────────────────────────────┐
 │ FORWARD DEVELOPMENT : Morphogenesis (Zygote ──► Organism)                   │
 │ • Domain : Embryology, synthetic biology, tissue engineering.               │
 │ • Pipeline: Genetic Code ──► Q(workflows) ──► Verified Phenotype.           │
 ├─────────────────────────────────────────────────────────────────────────────┤
 │ INVERSE RECONSTRUCTION : Phylogenetics (Observed Organism ──► Ancestor)     │
 │ • Domain : Paleontology, molecular evolution, viral tracking.               │
 │ • Pipeline: Genomic Receipt S_obs ──► Qlog Abduction ──► Last Common Ancestor│
 └─────────────────────────────────────────────────────────────────────────────┘
</pre>

### 8.1. Forward Embryogenesis and Morphogenesis (Q(workflows))
Forward biological development compiles an initial genetic program into a mature multicellular phenotype:
1. Zygote state $S_0$ is initialized with genetic expression DAGs.
2. Cell divisions and tissue differentiation proceed as an assembled Q(workflow).
3. Checkpoints are audited using the Anchor-Cut Invariant, verifying developmental fidelity in $\mathcal{O}(K)$ receipt validations without tracking billions of individual cellular micro-steps.

### 8.2. Inverse Causal Reconstruction of Evolutionary Lineage
In evolutionary biology across the historical-horizon, researchers measure modern genomic sequences $S_{\mathrm{obs}}$ (anchored as `MODAL_EMPIRICAL`) while ancestral lineages remain unobserved:

$$\text{Given } S_{\mathrm{obs}} \implies \text{Find } \big\langle S_0, \, \mathcal{W}_{\mathrm{phylogenetic}} \big\rangle \quad \text{such that} \quad \mathcal{W}(S_0) \equiv S_{\mathrm{obs}}$$

1. **Receipt Ingestion:** Sequenced modern DNA is ingested via verified laboratory sensor receipts (`MODAL_EMPIRICAL`, $G = 1.0$).
2. **Candidate Hypothesis Generation:** Stochastic mutation models propose ancestral genomes ($A_1 \dots A_n$).
3. **BOC Abductive Resolution:** The BOC Policy first applies Tier-1 admission (`C_valid`: `I_Id ∧ I_Met ∧ I_Sec`) and then minimizes the declared lexicographic key `LexKey(A) = ( ImplicitDeps(A), perm_π(ΔW_worst(A), M_coupling(A), P_gap(A)) )` (`docs/simemp.md` §7; `docs/boc.md` §7), selecting the evolutionary trajectory that minimizes parsimony mutations and thermodynamic dissipation as expressed through those declared metrics. Ties are adjudicated under `docs/boc.md` §6, never by a scalar compliance score.
4. **Lineage Sealing:** The reconstructed ancestral node is sealed as an emergent `Q(pattern)` in the evolutionary tree.

---

## 9. License and Lineage Alignment

### 9.1. Paternity Reference
All derivative biological simulation models, synthetic biology compilers, metabolic solvers, and genetic execution modules derived from $\mathrm{Qbio}$ must embed the canonical attribution:

> Derived from the original work by Christophe Duy Quang Nguyen under the Scaling Source License (SSL). Parent Repository: https://github.com/cdqn5249/cdqn

### 9.2. Open Core Invariants
The core biological translation rules, discrete metabolic mechanics, and active inference algorithms remain royalty-free for academic, non-commercial, and sub-threshold deployments under the Open Core Invariants of the ssl.

### 9.3. Statutory Safe Harbor and Passive Infrastructure
$\mathrm{Qbio}$ operates as passive, neutral biological and computational modeling infrastructure. It exercises no editorial inspection over, and makes no claim upon, sovereign user content, external genomic datasets, or sovereign Payloads.

### II.11 QnIR Semantics - draft.8.5.1

# QnIR Semantics — Operational Semantics of the QnIR v0.3 Working Draft (Repair Step 2)

This file carries §2 (§2.1–§2.8) of the QnIR v0.3 working draft, split content-identically from the committed v0.3.0-draft.5 monolith with global section numbering preserved. The program of record — status, Wave records, repair ladder, and References — lives in [`docs/qnir.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/qnir.md); this companion inherits its DRAFT status and is not promoted to the canon. The §2 body below is committed at v0.3.0-draft.6 (Loop-3 stage R2); §2.3 and §2.5 were amended at v0.3.0-draft.8.2 (Finding F25, Reading R1: the `CLOAD` miss edge is a counted edge subject to the declared trip ceiling, traversal-counted at its fallback-edge site and rejected before a repeated miss token is born when the ceiling is exhausted), and the front-matter `terms_used` lists exactly the distinct `term.html` include ids of this body under the include-parity discipline.

**Revision record (v0.3.0-draft.8.4 — Wave 1A specification alignment, 2026-11-18).** This additive amendment advances §2.1's pinned semantics version from `v0.3.0-draft.5` to the current epoch, records the epoch's behavioral compatibility on the committed corpus, names the epoch's golden profile `qir-prof-golden-2`, and adds the normative Terminal Outcome Lift Table (`Φ_status`) to §2.5. No transition rule, opcode, encoding word, token birth or consume path, terminal outcome, or committed vector changes; the lift table is a reporting projection at the boundary of the existing four-outcome vocabulary, never a fifth outcome, and both implementations continue to reproduce the corpus byte-exactly. The amendments are normative only where this file is the owning specification (§2); the accounting-side `B_cfg`/`B_sem` split and pre-DP gate are owned by `docs/qnir_accounting.md` §3.4.

**Revision record (v0.3.0-draft.8.5.1 — Axiom 13 implementation-alignment amendment, 2026-12-07).** This additive, documentation-only amendment aligns §2.3's closed instruction inventory, §2.6's canonical-map note, and §2.7's fixed-width/exact reconciliation with the verified Rust/Python artifact behavior recorded in `docs/logs/qnir/t85-non-int-parity.md`, `t90-arith-i128-div-mod-parity.md`, and `t91-panic-to-typed-fatal-parity.md`: typed rejection of non-integer operands (no silent non-integer-to-zero), typed fatal `FIELD` on a non-tuple or out-of-range index, typed fatal non-dyadic zoom pairs, checked `i128` ADD/SUB/MUL with truncation-toward-zero `DIV` and non-negative `MOD`, and typed fatal `MIN / -1`. It also repairs the missing upper bound in the §2.6 envelope-key range (`1–` → `1–3`). No transition rule is added or withdrawn, no opcode tag, charge, bound, encoding word, record field, terminal outcome, or token path changes, and no committed vector byte moves: the §2.1 pinned epoch remains `v0.3.0-draft.8.4`, the 84/84 corpus, `E`, the trace root, and the C/K/B/F27/F6 fixture digests are unchanged. No new glossary slug or `term.html` include is introduced, and QnIR remains `[PENDING]`.

---

## 2. Operational Semantics (Repair Step 2)

This section discharges the second step of the repair sequence on the byte-unchanged freeze of §1. The operative instruction is the Step-2 row of the sequence, preserved verbatim: action — "Publish operational semantics"; acceptance condition — "Typed configurations, small-step transitions, block arguments, dynamic instances, token lifecycle, failure behavior, and deterministic encodings. State determinism as `Eval(Intent, D, V) = Execution` with all semantic versions explicit." The inheritance register that headed this step in the forward map is fixed input and is preserved here verbatim so that the map of §5 can retire the row without losing it: "The nine-family inventory as the closed construct set; the F3 block-argument model; the Obj 5/`QO-22` lifecycle surface; the F5 transition-record obligation list; the fixed-width/exact reconciliation (§1.4)." Each register item is consumed at a named subsection (§2.2, §2.4, §2.5, §2.6, §2.7), and none is re-adjudicated: the registers of §1 bind this section as written, and the semantics defines the machine over them rather than around them.

Two declaration disciplines govern every choice below. First, the default-deny closure rule of §1.1 carries into semantics unchanged: only the nine frozen families receive transition rules, and a construct of a deferred family is not a runtime trap but a statically illegal program (§2.3). Second, every policy choice this section makes — the reconciliation stance of §2.7, the terminalization function of §2.5, the clock advance rule, the encoding layout of §2.6 — is declared explicitly and binds under the semantics version of §2.1; under the No Implicit Rule discipline, nothing in the transition relation is resolved by silence, convention, or implementation accident.

### 2.1 The Determinism Statement

The determinism claim of this section is stated exactly as the acceptance condition requires:

> **`Eval(Intent, D, V) = Execution`** — for every well-formed triple `(Intent, D, V)`, evaluation yields exactly one execution.

The triple is bound as follows. **Intent** is the program artifact: the typed block graph with its block-argument signature (§2.4), the instruction sequence of each block over the nine frozen families, the declared type bound of every value, the declared fallback edge of every lookup (§2.5), the extension side table for non-uniform per-instruction attributes (§2.6), and the profile reference carrying the declared trip ceilings and type-bound parameters. Intent is *well-formed* iff it satisfies the static legality rules of §2.3–§2.6: only core-family instructions; an arity-closed, consistently typed block-argument graph; every value carrying a declared type with a declared bound; every lookup carrying its declared fallback edge; every flag combination known and every `EXT` side-table reference resolving; and a profile reference present, since ceilings and bounds are profile parameters (Obj 2). A program that mentions a deferred family, carries an unknown flag combination, or cites a nonexistent side-table record is not a legal Intent and has no semantics — rejection is static, at Intent formation. **D** is the dependency environment: the content-addressed input environment (constant-table entries and input values, each cited by content address) that execution may read, under dependencies determinism; execution reads no input that Intent does not declare. **V** is the explicit version tuple `(semantics version, encoding version, profile version)`: the semantics version is this file's version — v0.3.0-draft.8.4 pins the transition relation, the instruction-level closure, the lifecycle algebra, and the total terminalization function of this §2; the encoding version pins the layout of §2.6; the profile version pins the declared ceilings and bounds that ride Intent. Versions are part of the determinism claim, not metadata about it: a change to any component of `V` is a different `Eval`, and the transition record of §2.6 binds all three into every committed transition.

**Epoch compatibility (v0.3.0-draft.8.4).** The pin advances across the Loop-3 repairs without changing behavior on the committed corpus: `X1`–`X50` are behaviorally invariant from `v0.3.0-draft.5` through `v0.3.0-draft.8.4` — identical transition sequences, ledger postings, and terminal outcomes — and `X51` requires `v0.3.0-draft.8.2+`, because it exercises the `CLOAD` miss-edge trip ceiling of F25 (§2.3, §2.5). The golden profile of this epoch is `qir-prof-golden-2`, which adds two declared admission parameters: the state-cardinality ceiling `S_max = 4096`, checked before the admission dynamic program (`docs/qnir_accounting.md` §3.4), and the `val(...) == None` refusal rule, under which a `None` bound is refused at admission with `EXPRESSION_TOO_COMPLEX` rather than defaulted to the gateway charge. Both are profile parameters of the epoch; neither adds a transition rule nor changes `V`'s semantics component.

**Execution** is the maximal transition sequence from the initial configuration under the relation of §2.3, together with the complete ordered list of transition records and the terminal configuration. The initial configuration is declared, not computed: entry block with its arguments bound from `D`, the declared initial status pool (empty unless the Intent declares entries — the conformance birth path of §2.5, at most one token per declared type) and receipt queue, zero accumulators, zero clock, step index 0, state running, version bindings `V`. The semantics makes no universal termination claim: bounded loops carry declared ceilings, but whether a given Intent terminates within them — and how budget admission certifies that statically — is the Step-3 deliverable (F4). The claim this section makes is weaker and exact: *if* a well-formed triple's evaluation reaches halt, the halt is reached by exactly one transition sequence, and that sequence is fully recorded.

### 2.2 Typed Configurations

A **configuration** is the typed state tuple below. Every component is finite at every step, every component is encoded by the canonical encoding of §2.6, and every component cites the register item that binds it.

| Component | Content | Binding |
|---|---|---|
| Program position | current block id and instruction index within the block | F3: branch targets live in the state tuple |
| Block-argument environment | the typed values bound to the current block's arguments at its entry | F3 block-argument model |
| Dynamic value store | map from `(static value id, instance id)` to typed exact values | F3 dynamic instances; families 1–4 of §1.2 |
| Status token pool | live tokens, each `(tier, type, birth site, state)`, with birth site `(step index, position)` and state `outstanding`, `consumed`, or `terminalized` | Obj 5, `QO-22`; family 6 of §1.2 |
| Work accumulators | work charged, reserved, and refunded to date, as plain accumulators | F5 transition-record field list; the ledger equation and its invariants are Step 3 — the fields exist here, the accounting is not discharged here |
| Clock | deterministic logical clock; declared advance rule of this semantics version: one tick per transition | F5 field list (step index and clock are distinct fields); the `QO-20` tree-clock generalization is the deferred fork–join case and is not pre-empted |
| Step index | count of transitions since the initial configuration | F5 |
| Halt state | `running` or `halted(outcome)` | family 9 of §1.2 |
| Receipt-order queue | ordered receipt identifiers in emission order; the total order of the sequential core | F3 receipt ordering; family 8 of §1.2 |
| Version bindings | semantics, encoding, and profile versions | F5; `V` of §2.1 |

Work quantities are measured in the Abstract Compute Unit U under the declared envelopes of the SIMEMP constraints, as in §1; no work value is *computed* by this semantics — the accumulators are updated by transition rules whose charges are declared quantities, and the ledger equation that makes them sound is Step 3's deliverable, not this section's.

Two identity disciplines separate what §1 froze. **SSA name identity** is the pair `(static value id, instance id)`: two instances of one static id are distinct names, and no transition ever overwrites a bound name — redefinition is represented by minting a fresh instance (§2.4). **Denotational value identity** is equality of full canonical encodings under minimal-zoom normalization for zoom-carrying values (`QO-24`): a tuple equals another tuple only by full canonical encoding, never by header or hash equality (F6), and the zoom history of a value is not part of the value — it rides the artifact-lineage record whose commitment is Step 5's. The normalizer of comparison (§2.3, family 4) is declared deterministic in this semantics; the proof that its minimal representation is unique at every lattice boundary is a named demonstration obligation carried to the promotion artifacts, recorded here rather than silently assumed.

### 2.3 The Small-Step Transition Relation

The transition relation `C → C'` executes exactly one instruction per step, and it is a partial function: for every configuration `C` at most one successor `C'` exists. The core has no scheduling freedom to abstract away — branch conditions are exact predicates (family 4), the token lifecycle of §2.5 declares its own tie-breaks, and the terminalization function's priority is lexicographic — so determinism is a property of the declared rules, not of an implementation's discipline. The rule inventory below covers the nine frozen families and nothing else; it is the closed set of §1.2 restated as dynamics.

| Family | Transition rule (declared) | Binding |
|---|---|---|
| Constants | A constant reference binds the content-addressed constant's canonical value to a fresh or declared `(static value id, instance id)` in the store. If the value exceeds its declared type bound, the transition is a typed rejection before dispatch (§2.5), never a wrap or truncation | family 1; Obj 2; F1 |
| Tuples | Tuple construction produces the canonical encoding over exact component values; equality and ordering tests compare full canonical encodings | family 2; F6 |
| Exact arithmetic | Integer operations over exact values within declared operand bounds; operands are checked against their declared bounds at dispatch, before the operation executes; a result exceeding its declared result-type bound is a typed rejection at the same transition | family 3; F1; Obj 2 |
| Comparison | Equality and ordering predicates over canonical exact values, under the declared deterministic minimal-zoom normalizer for zoom-carrying values; behavior at declared zoom boundaries is part of the declared function | family 4; `QO-24` |
| Bounded structured control | A branch supplies the target block's argument values and control transfers with fresh instances minted at block entry (§2.4); loop back-edges are ordinary block edges; exhausting the declared trip ceiling is a typed failure (§2.5), never silent unrolling; the F4 admission rule is Step 3's | family 5; F3; F4 |
| Status | Births, observations, consumptions, propagations, and terminalizations follow the lifecycle algebra of §2.5; the only semantic mappings in the core are the declared ones of that section | family 6; Obj 5; `QO-22` |
| Commit | Every transition emits exactly one transition record — the F5 field list under the deterministic domain-separated encoding of §2.6; equal records denote equal transitions, and equal record sequences denote equal executions | family 7; F5 |
| Witness | Witness and receipt emission appends to the receipt-order queue in emission order; the order is total in the sequential core | family 8; F3 |
| Halt | The halt transition terminalizes every outstanding token (§2.5), emits the terminal receipt, and sets `halted(outcome)`; a fatal token halts immediately at the transition that births it, and a later halt instruction cannot re-seal or overwrite a fatal state | family 9; F7 |

**Extension boundary.** A construct of a deferred family — calls, saturation, containers, fork–join, road-proof discharge — has no transition rule, and a program containing one is statically illegal at Intent formation (§2.1). This is the §1.1 closure rule carried into dynamics: the boundary is a specification statement, not an extension specification, and the validator that enforces it mechanically is a Step-4 artifact.

**The instruction-level closure (Loop-3 R1 — F10 repaired, [v0.3.0-draft.5 — DRAFT]).** The Loop-3 review's finding F10 is accepted: the family table above names obligations per family; it is not an implementable transition relation, because two implementers could write different machines under the same nine rows, and byte disagreement would then measure under-specification rather than implementation error. The repair is published here and binds under the semantics version: a **closed instruction inventory of sixteen opcodes**, one small-step rule per opcode stating its operands, static types, preconditions, result, status effects, receipt effects, control transfer, charge class, and every rejection case, plus the executable declarations the rules cite — the condition grammar, the comparison result representation, the zoom normalizer and zoom-boundary comparison, the witness payload, the tuple field structure, and the derived-counter reading of the declared ceilings. No opcode outside this inventory has a transition rule, and no rule exists outside this section and §2.5's terminalization function: the inventory is the machine.

**Shared rule postulates.** Every rule below is subject to the same postulates, stated once: (i) **pre-dispatch typing** — every operand is checked against its declared type bound before the operation executes, and a violation is the typed rejection of §2.5 (the `EXPRESSION_TOO_COMPLEX` birth, terminalizing at birth); (ii) **one record** — every completed transition emits exactly one transition record under the F5 field list and the deterministic encoding of §2.6, whatever the rule; (iii) **one charge** — every completed transition posts its rule's declared charge class, site-stable over declared operand bounds per §3.2, with every coefficient riding the profile version of `V` (no numeric charge table exists anywhere in this draft, per §3.6; the class names below are the keys the per-class ledger traces of §4.4 will publish, one trace per class); (iv) **closed status surface** — a rule touches the token pool only through the lifecycle verbs of §2.5 and only at the birth and consume sites its row declares; (v) **static binding** — every value reference in a legal Intent is bound before use by a dominating definition or a block-argument source on the entry edge chain, and carries the declared type and bound of its definition site, so dynamic type and arity errors are statically excluded, not runtime events — where "errors" here means *undefined or mis-arity references*; a bound reference whose value has a wrong runtime shape still incurs the typed fatal rejection declared in its opcode row below (T85/T91); (vi) **no invention and no steering** — a construct of a deferred family has no rule (the extension boundary above), and no rule reads a work accumulator (§3.3).

**The closed instruction inventory** (family numbers are the rows of §1.2; family 7 declares no opcode — its transition surface is postulate (ii), which is exactly the committed family row):

| Opcode | Family | Operands and static types | Result, status, and receipt effects | Control transfer | Charge class | Rejections |
|---|---|---|---|---|---|---|
| `CONST` | 1 | one declared literal immediate; the result type and bound declared on the instruction | binds the literal's canonical value to a fresh instance of the declared static value id | fall-through | `q_const` | literal exceeds its declared bound: typed rejection before dispatch (§2.5); a literal that cannot be read as an exact integer immediate is likewise a typed rejection, never a silent non-integer-to-zero (T85 `ref_int`/`_int_at`; T91 `Exec::Const` over-magnitude → typed fatal) |
| `CLOAD` | 1 | one declared constant-table address, present in the Intent's declared dependency list; the result type and bound declared on the instruction | on hit: binds `D`'s canonical table value to a fresh instance; on miss: births `STATUS_LOOKUP_MISS` (Tier O, sited) and routes to the declared fallback edge — the token is consumed per §2.5 only when that fallback entry completes successfully | hit: fall-through; miss: the declared fallback edge, under the §2.4 entry rules | `q_load` | hit value exceeds its declared bound: typed rejection before dispatch; a miss whose fallback edge is a back-edge with an exhausted declared trip ceiling: typed rejection (§2.5), before the miss token is born |
| `TUPLE` | 2 | k declared component values, k ≥ 0 declared on the instruction with each field's declared type and bound (the tuple's declared signature) | binds the canonical tuple value over the components to a fresh instance | fall-through | `q_tuple` | any component exceeds its declared bound: typed rejection before dispatch |
| `FIELD` | 2 | one tuple value of the declared tuple signature; a declared field index i with 0 ≤ i < k (static) | binds the i-th component's canonical value to a fresh instance | fall-through | `q_field` | a non-tuple operand or an index outside `0 <= i < k`: typed fatal `EXPRESSION_TOO_COMPLEX` at its own transition (T91: Rust `Exec::Field`, Python `do_FIELD`); postulate (v) still excludes *undefined* references statically |
| `ADD` | 3 | two exact integers within their declared operand bounds; the declared result bound on the instruction | binds the exact sum to a fresh instance | fall-through | `q_add` | operand bound violation (pre-dispatch) or result exceeding its declared result bound: typed rejection at the same transition (the committed family-3 rule) |
| `SUB` | 3 | as `ADD` | binds the exact difference | fall-through | `q_sub` | as `ADD` |
| `MUL` | 3 | as `ADD` | binds the exact product | fall-through | `q_mul` | as `ADD` |
| `DIV` | 3 | two exact integers within their declared operand bounds, divisor d ≠ 0; the declared result bound on the instruction | binds the exact quotient truncated toward zero (`q = trunc(n / d)`; Rust `checked_div`, Python sign-corrected `abs(a) // abs(b)`, T90) | fall-through | `q_div` | zero divisor: the `STATUS_DOMAIN_ERROR` birth, terminalizing (§2.5); operand or result bound violation, including `i128` overflow and the `MIN / -1` corner: typed fatal `EXPRESSION_TOO_COMPLEX` (T90/T91 `checked_div` / explicit Python corner); a non-integer operand: typed rejection before dispatch (T85 `ref_int`/`_int_at`) |
| `MOD` | 3 | as `DIV` | binds the non-negative remainder `r = |n − trunc(n/d)·d|` (Rust `checked_rem(..).checked_abs()`, Python `abs(a) % abs(b)`; T90) | fall-through | `q_mod` | as `DIV` |
| `CMP` | 4 | two values — zoom-carrying values under the normalizer declared below; the declared result bound [−1, 1] on the instruction | binds the comparison result: the exact integer −1, 0, or 1 (the declared comparison result representation) | fall-through | `q_cmp` | a zoom-carrying operand outside its declared zoom range: typed rejection before dispatch; a non-integer non-zoom operand: typed rejection before dispatch (T85 non-zoom `do_CMP`/`_int_at`, Rust `Exec::Cmp`); a non-dyadic zoom pair: typed fatal `EXPRESSION_TOO_COMPLEX` (T91 `zoom_pair`) |
| `BR` | 5 | one comparison-domain value (an exact integer within [−1, 1]); one declared condition code of the grammar below; two declared edges, each supplying the target block's argument values | none | the true or the false edge per the condition predicate, under the §2.4 entry rules | `q_br` | an exhausted declared trip ceiling on a back-edge: typed rejection (§2.5) |
| `JMP` | 5 | one declared edge supplying the target block's argument values | none | the edge, unconditionally, under the §2.4 entry rules | `q_jmp` | the trip ceiling, as for `BR` |
| `OBS` | 6 | one declared token type of the closed vocabulary of §2.5 | binds 1 or 0 (declared bound [0, 1]) by the presence of an outstanding token of that type; consumes nothing — the committed observation verb | fall-through | `q_obs` | none — the declared type is closed and static |
| `PROMOTE` | 6 | none | consumes the earliest-birth outstanding `STATUS_NEG_EVEN_ROOT` (tie-break `(birth step index, position)`; none outstanding: no token effect) and advances the derived frame parameter `real → wider` (§2.5); the wider-frame re-evaluation surface of a birth-site operation is the declared extension-inheritance surface of Step 6 and is not pre-empted here | fall-through | `q_promote` | none |
| `EMIT` | 8 | one declared kind immediate; k declared value references, each bound before use (postulate (v)) | appends the witness record to the receipt-order queue — the declared witness payload: (the declared kind, the cited values' current instance canonical encodings, the emission position) — ordered per the state tuple's receipt ordering | fall-through | `q_emit` | none at run time — binding-before-use is a static legality rule (postulate (v)) |
| `HALT` | 9 | none | exit: the total terminalization function of §2.5 computes the outcome; the terminal receipt itemizes every token | exit | `q_halt` | none |

**The condition grammar.** The declared condition codes are the closed set {`LT`, `LE`, `EQ`, `NE`, `GT`, `GE`}, evaluated over the comparison-domain value r ∈ {−1, 0, 1} by the declared total predicates: `LT`: r = −1; `LE`: r ≤ 0; `EQ`: r = 0; `NE`: r ≠ 0; `GT`: r = 1; `GE`: r ≥ 0. Every code decides on every result — the grammar is total, closed, and deterministic, and an `OBS` result (bound [0, 1]) is a legal comparison-domain value, so a branch can test token presence (its `NE` code) without any new opcode.

**The zoom normalizer and the zoom-boundary comparison (executable functions).** A zoom-carrying value is a declared value form: a pair (m, z) of an exact integer mantissa and an integer zoom exponent, each within the pair's declared ranges; the pair denotes the exact dyadic quantity m·2^z, and a program declaring no zoom ranges contains no zoom-carrying values, with every rule above unchanged on it. No floating point exists anywhere in the relation. The **minimal-zoom normalizer** is the executable function N: N(0, z) = (0, 0) — the canonical zero of §2.6; for m ≠ 0, write m = 2^k·q with q odd (k the exponent of 2 in m), and N(m, z) = (q, z + k) — the unique odd-mantissa form of the dyadic, so the normalizer's minimal representation is unique by the uniqueness of the odd-mantissa decomposition of a dyadic rational (the demonstration obligation that §2.2 and `QO-24` carry to the promotion artifacts stands, now over a declared function instead of a name). The **zoom-boundary comparison** is the executable predicate the `CMP` rule applies under N: two values are equal exactly when their normalized pairs are equal; otherwise, for normalized (q₁, z₁) and (q₂, z₂) with z₁ ≤ z₂, the ordering is decided by comparing q₁ against q₂·2^(z₂−z₁) in exact integer arithmetic — the exponent difference is non-negative, so the shift is exact and the comparison never rounds. A zoom exponent outside its declared range is the `CMP` pre-dispatch rejection above; there is no boundary behavior beyond the declared rejections — behavior at declared zoom boundaries is part of the declared function exactly here.

**The tuple field structure.** A tuple value carries its declared signature: the field count k and the declared type and bound of each field, both static instruction data; the canonical encoding of §2.6 encodes the fields in declared order over the components' canonical encodings (the complete byte grammar is §2.6's, committed at v0.3.0-draft.6 — the semantic structure is fixed here). Field identity is positional under the declared signature; there is no field-name resolution, no header-only comparison (F6), and no default field.

**Derived counters (no configuration change).** The trip count of a static back-edge site is the number of its prior traversals in this execution, derived canonically from the committed record sequence — each traversal is visible in the record's PC field. The ceiling preconditions of `BR`, `JMP`, and the `CLOAD` miss edge compare these derived counts against the declared trip ceilings. **The depth ceiling is retired (F26, v0.3.0-draft.22).** Earlier drafts declared a depth ceiling on "nesting depth at a block entry" without a complete operational measure of nesting depth for arbitrary block graphs, and no execution rule ever enforced it. The retirement is a withdrawal with its reason recorded, not a silent deletion: every block-graph cycle contains a back-edge (a back-edge's target dominates its source, §2.6), every back-edge site carries a finite declared trip ceiling, and so the trip ceilings alone certify that every execution is finite (§3.4) — the depth counter contributed nothing to that certification and is not derived. A `CLOAD` hit traverses no edge and increments no count; a `CLOAD` miss that completes increments the count of its fallback-edge site (block id, instruction index, slot 0); no component is added to the configuration tuple of §2.2, which stands as committed, and an implementation may maintain the counts incrementally under the obligation that the maintained value equals the derived one at every step.

### 2.4 Block Arguments and Dynamic Instances (F3 Discharged)

Control is frozen as basic blocks with explicit block arguments, and the dynamics make the v0.2 defect impossible by construction. Every edge of the block graph — forward, branch, and back-edge — supplies operand values for exactly the target block's declared arguments, and entering a block mints a fresh instance id for each of its arguments. Loop headers therefore take their per-iteration state as block arguments, and a back-edge operand **may occur later in the static instruction order than the branch that cites it**: the operand is resolved when the edge executes, at block entry, not at static scan. This is precisely the named defect of F3 — "loop headers need block arguments whose back-edge operands may occur later statically" — discharged as a static well-formedness rule (the block-argument graph is arity-closed: every edge supplies the target's arity, typed consistently) plus an entry-time resolution rule (§2.3, control row).

Within a block, each instruction that defines a value binds it in the current instance context, so one value per static instruction is a statement about *names* — the pair `(static value id, instance id)` — and never about storage slots: per-iteration redefinition mints a new instance instead of overwriting an old one. Instance ids are minted in transition order, are execution-scoped, and are never reused within an execution, which makes the dynamic value store's canonical encoding (§2.6) well-defined at every step. The store is the abstract semantic state; what a profile does with it — liveness windows, register allocation, spilling under `QO-18` — is realization, not semantics: no capacity constant of any profile is a validity limit of this relation (Obj 2).

### 2.5 The Token Lifecycle Algebra and Failure Behavior (Obj 5 / `QO-22` Discharged)

The review's verdict on `QO-22` is preserved as the design constraint: "The two-tier token idea is sound; the v0.2 partition and mappings are not." This section therefore declares the v0.3 partition, the lifecycle verbs over it, and the failure behavior of the core, with no silent mapping anywhere.

**The two tiers.** **Tier O — operational tokens** are recoverable by specified fallback behavior and carry no semantic verdict. Declared member: `STATUS_LOOKUP_MISS` — operational control flow, consumed by the declared recompute fallback: the fallback edge is declared in Intent (§2.1), a lookup miss routes control to that edge's target, and the token is consumed only when that fallback entry completes successfully — the fallback block completes, births no token, and ends in no typed rejection; a fallback that misses again leaves the earlier token outstanding and births a fresh miss token with its own birth site; each such repeated miss is a further traversal of the fallback edge and is subject to the same declared trip ceiling, and the traversal that would exceed it is rejected under §2.3 before its token is born, and every birth and consumption is traced (Loop-3 F12 repair, v0.3.0-draft.5 — a miss token is never consumed by an unsuccessful fallback). **Tier S — semantic tokens** are outcomes that propagate to the exit unless the program explicitly consumes or promotes them. Declared members: `STATUS_NEG_EVEN_ROOT` — maps to `NO_SOLUTION` in the real frame unless the program explicitly promotes the frame by the declared typed instruction `PROMOTE` of §2.3, in which case the valid promotion consumes the token and the wider-frame rule of the terminalization function below applies; without promotion the token terminalizes as `NO_SOLUTION` at every exit — promotion is the act that recovers the operation in the wider frame, never the condition for a real-frame no-solution verdict (the Loop-3 F12 repair restores §1.2's committed "unless" wording as the correct one; in the frozen core the token's birth path is the declared initial status pool declared below, its extension birth sites re-entering with root extraction at Step 6 under this exact lifecycle surface); and `EXPRESSION_TOO_COMPLEX` — the resource/representation-limit token, born by the typed rejections of §2.3 (a value exceeding its declared bound before dispatch, an exhausted declared trip ceiling); and `STATUS_DOMAIN_ERROR` — the typed domain-error token, born by the zero-divisor rejections of the `DIV`/`MOD` rules of §2.3, terminalizing at birth: an undefined integer operation is surfaced as a typed failure, never silently mapped (Obj 5), and the closed vocabulary is thereby total over every declared rule's rejection surface.

**Lifecycle verbs.** Birth (typed, sited at `(step index, position)`), observation (a typed predicate that reads a token's presence and consumes nothing), consumption (only by a successful Tier O fallback completion or by the declared `PROMOTE` instruction — the two consume paths of the closed vocabulary, per the terminalization function below), propagation (unconsumed tokens ride the pool across transitions unchanged), and terminalization (at halt, every outstanding token terminalizes and is recorded in the terminal receipt — unresolved semantic debt at every exit is surfaced, never discarded, which is the family-9 scope boundary of §1.2). The `QO-22` test list — success-after-recovery, unresolved debt at every exit, multiple outstanding tokens — passes to Step 4 as the conformance suite's input, unchanged.

**Failure behavior and the total terminalization function (F12 repaired, [v0.3.0-draft.5 — DRAFT]).** A typed rejection is fatal: the machine cannot proceed past a rejected instruction, the transition that births the fatal token is the final transition, and the fatal state is sealed in that transition's own record — a later halt instruction cannot re-seal it (F7). The Loop-3 review's F12 finding is accepted and repaired here: the draft.4 terminal-wins rule selected the program's halt outcome whenever no fatal token existed, which permitted a `SUCCESS` exit carrying unresolved semantic debt — the success-shaped unresolved outcome `QO-22` rejected. The rule is replaced by a **total terminalization function** T, defined for every exit event and every configuration, over two closed vocabularies. **The closed terminal outcome vocabulary** (enumerated, closed — no other terminal outcome exists, and no outcome is reachable that the vocabulary does not name): `SUCCESS`; `NO_SOLUTION`; `EXPRESSION_TOO_COMPLEX`; `DOMAIN_ERROR`. The fuel backstop of §3.4 stops the machine fatally "with the same token, itemized" — the `EXPRESSION_TOO_COMPLEX` birth of the budget refusal — and the admission refusal of §3.4 is the same token's pre-execution refusal execution: neither adds a vocabulary member. **The closed status token vocabulary**, with every birth and consume path declared and none implicit: Tier O — `STATUS_LOOKUP_MISS` (birth: the `CLOAD` miss of §2.3; consume: a successful fallback completion, per the tier rule above). Tier S — `STATUS_NEG_EVEN_ROOT` (birth: the declared initial status pool, and extension birth sites at Step 6; consume: the valid `PROMOTE`), `EXPRESSION_TOO_COMPLEX` (birth: the typed rejections of §2.3 and the §3.4 backstop and refusal; no consume path), `STATUS_DOMAIN_ERROR` (birth: the zero-divisor rejections of §2.3; no consume path). **The function.** T is defined over the three exit events, and is total. (1) *A terminalizing birth or the fuel backstop* exits at its own transition with the birthed token's outcome: `EXPRESSION_TOO_COMPLEX` for the typed rejections and the backstop, `DOMAIN_ERROR` for the domain rejection — the sealed fatal state of the committed failure behavior, unchanged; at most one fatal token is ever outstanding, because a fatal birth is itself immediately terminal. (2) *The `HALT` instruction*: with any Tier S token outstanding, the outcome is determined by the earliest-birth outstanding Tier S token — ordered lexicographically by the full token identifier of §2.6 — `(birth step index, block id, instruction index, token serial, declared type id)` — total because the token serial is unique per execution by construction (F15, v0.3.0-draft.6): a `STATUS_NEG_EVEN_ROOT` selects `NO_SOLUTION` (without promotion — the real-frame verdict of §1.2's "unless" rule), an `EXPRESSION_TOO_COMPLEX` selects `EXPRESSION_TOO_COMPLEX`, and a `STATUS_DOMAIN_ERROR` selects `DOMAIN_ERROR`; with no Tier S token outstanding, the outcome is `SUCCESS` — outstanding Tier O tokens carry no semantic verdict (the committed tier definition) and never alter the outcome. (3) *Itemization at every exit*: every outstanding token terminalizes and appears in the terminal receipt with its tier, type, birth site, and disposition — unresolved semantic debt is surfaced at every exit, never discarded (the committed family-9 scope boundary), and the receipt records the selected token's birth site for a `NO_SOLUTION` or `DOMAIN_ERROR` exit. Exactly one outcome is produced at every exit, and every tie-break is declared: determinism by construction, not by silence. **The declared initial status pool.** The initial configuration of §2.1 carries the declared initial status pool: empty unless the Intent declares entries, at most one token per declared type, each entry a declared Tier S token with birth site (0, 0) — the conformance birth path that makes every terminalization combination of the §4.4 vectors buildable inside the frozen core (F12's "vectors for every combination"), with no extension admitted and no birth rule invented. **The frame parameter** is a derived execution parameter, not a configuration component: `real` for every configuration whose committed record prefix contains no `PROMOTE` transition, `wider` afterwards — determinism and executability follow from the record, and §2.2 stands as committed; the wider-frame rule's in-core content is exactly the `PROMOTE` semantics of §2.3, and the extended value semantics of the wider frame is the Step-6 extension surface, not pre-empted here. The named wrong mappings of Obj 5 stay named and excluded — a lookup miss is not an epistemic defect, a negative even root is not complexity evidence, and no token-consuming behavior is left implicit.

**The Terminal Outcome Lift Table (`Φ_status`, v0.3.0-draft.8.4).** QnIR declares four terminal outcomes (above) plus the artifact-comparison verdict surface; the Axiom 6 Sealed 12-Status Registry is the outer reporting vocabulary. `Φ_status` is the total projection between them: it is applied at the reporting boundary from the terminal receipt's outcome, its selected Tier-S token, and its itemized admission cause, and it never rewrites an execution, adds a fifth QnIR outcome, or changes a transition record. Where one QnIR outcome has several outer images, the cause decides — an `EXPRESSION_TOO_COMPLEX` receipt carries exactly one itemized cause, and each cause has one image:

| QnIR terminal outcome | Selected Tier-S token / itemized cause | Step-5 comparator verdict | Registry status |
|---|---|---|---|
| `SUCCESS` | none outstanding | — | `SUCCESS` |
| `NO_SOLUTION` | `STATUS_NEG_EVEN_ROOT` unpromoted | — | `NO_SOLUTION` |
| `DOMAIN_ERROR` | `STATUS_DOMAIN_ERROR` (zero divisor) | — | `DIVISION_BY_ZERO_REJECTED` |
| `EXPRESSION_TOO_COMPLEX` | admission refusal (budget, `S_max` gate, or `val == None`) | — | `EXPRESSION_TOO_COMPLEX` |
| `EXPRESSION_TOO_COMPLEX` | fuel backstop / trip-ceiling exhaustion after admission | — | `BUDGET_EXHAUSTED` |
| `EXPRESSION_TOO_COMPLEX` | declared gateway ceiling (an outer-envelope ceiling, after the gate) | — | `REJECTION_BY_GATEWAY` |
| — (comparison, not an execution) | — | `collision` on `qir-artifact-cmp-1` | `QUARANTINED` |

The projection is total on QnIR's domain, not surjective: `FAILURE`, `TIMEOUT`, `INCONCLUSIVE`, `PRECISION_INSUFFICIENT`, and `ORDERING_INDETERMINATE_AT_ZOOM` are outer-layer or extension statuses and are not images of a core QnIR execution. The comparator's `collision` verdict is not an execution outcome at all; it is lifted because quarantine is the registry's declared disposition for it, and its commitment-side tuple is fixed at §6.7.

### 2.6 Deterministic Encodings and the Transition Record (`QO-30` / F5 / F6, Step-2 Share; the versioned byte grammar — Loop-3 R2, F11/F15 repaired, [v0.3.0-draft.6 — DRAFT])

**Words and values.** The 64-bit word is preserved as the transport unit (`QO-30`), and the reconciliation of §2.7 fixes what that preserves: the word is a transport and commitment unit, not a value-semantics width. An exact value encodes as its declared type tag, a word-length prefix, and the minimal big-endian sequence of 64-bit magnitude words under a declared sign convention — no leading zero words, one canonical zero — so each value has exactly one encoding. Per-instruction attributes that are not uniform across the program ride the `EXT`-flag pattern: the flag indexes a canonical header extension record in the side table carried by Intent (`QO-30`), and an unknown flag combination or a dangling side-table reference makes the Intent statically illegal (§2.1); the validator that enforces this mechanically is Step 4's.

**The transition record.** Every transition commits the F5 field list, preserved verbatim from the family-7 row of §1.2: prev root, program root, step index, PC, decoded word or its hash, input/output IDs, pre/post state roots, work charged/refunded, clock, status, receipt IDs, semantics/profile versions. The record is encoded deterministically and domain-separated — each field under a declared domain tag, in the declared field order, under the deterministic-encoding discipline of CBOR (RFC 8949), which is the review's own encoding reference [4] — so that equal records are byte-equal records. Pre/post state roots presuppose a canonical configuration encoding: the value store encodes in `(static value id, instance id)` order, the token pool in the full token-identifier order of the grammar block below (F15, v0.3.0-draft.6), the receipt queue in emission order, every component through the value encoding above. The state-root function is named by the encoding version — the concrete hash is an encoding-version parameter whose implementation artifacts belong to the Step-4 oracle — and the `qir-enc-2` registration (v0.3.0-draft.32, F-G0-1) makes it concrete: the state root is the SHA-256, exactly 32 bytes, of the canonical configuration encoding of P2 — the corpus's committed roots become these digests (the P2 pre-image rides in-memory, never in place of the digest). Its determinism follows from the canonical encoding, which is what F5's discharge needs at this step: equal canonical record bytes denote equal transitions by construction, single-transition records here, full-trace roots in Step 5, and the commitment and equality policy is declared in the grammar block below (F15, v0.3.0-draft.6).

**Comparison and collision surface.** Tuple equality is full-canonical-encoding equality (F6) — never header equality, never hash-as-identity. The collision bucket of complete artifacts and the quarantine-on-genuine-collision discipline are Step 5's artifact-comparison commitments (per the F6 row of §1.4); what Step 2 freezes is the equality rule the bucket will compare under.

**The versioned byte grammar (Loop-3 R2 — F11 repaired, [v0.3.0-draft.6 — DRAFT]).** The Loop-3 finding F11 is accepted: the paragraphs above fix the value discipline and the record's field list, but no complete encoding of an instruction, block, Intent, dependency environment, profile, or transition record existed, and the assembler of §4.2 could not be written from them. This block publishes the complete grammar; it binds under the encoding version of `V` (§2.1), and a change to any part of it is a new encoding version and a different `Eval`. Every unit below is a sequence of 64-bit big-endian unsigned words; where an artifact is carried in CBOR, its byte content is the deterministic CBOR (RFC 8949) encoding of the declared structure, and the two layers are never mixed.

**The two-layer boundary.** Deterministic CBOR encodes the outer artifacts: the Intent envelope, each transition record, the terminal receipt, and the conformance vectors of §4.4. The fixed 64-bit word encodes the instruction stream and every value inside it. An Intent's envelope is a deterministic CBOR map whose instruction-stream entry is a byte string whose length is a multiple of 8, carrying the word sequence declared below; no instruction word is ever read as CBOR, and no envelope field is ever read as an instruction word.

**The closed tag assignments.** Opcode tags — one word each, assigned in the inventory order of §2.3: `CONST` 1, `CLOAD` 2, `TUPLE` 3, `FIELD` 4, `ADD` 5, `SUB` 6, `MUL` 7, `DIV` 8, `MOD` 9, `CMP` 10, `BR` 11, `JMP` 12, `OBS` 13, `PROMOTE` 14, `EMIT` 15, `HALT` 16; the word 0 is no opcode, and an opcode tag outside 1–16 is malformed. Type tags — one word each, over the declared value forms: `INT_POS` 1 (a non-negative exact integer), `INT_NEG` 2 (a negative exact integer, encoding its absolute magnitude), `TUPLE` 3, `ZOOM` 4; no other type tag exists. The sign convention is hereby pinned: the sign rides the type tag, the magnitude words carry the absolute value, and a negative-tagged zero is malformed. Condition codes — one word each, in the declared order of §2.3's grammar: `LT` 0, `LE` 1, `EQ` 2, `NE` 3, `GT` 4, `GE` 5. Token type tags — one word each, in the declared order of §2.5's closed vocabulary: `STATUS_LOOKUP_MISS` 1, `STATUS_NEG_EVEN_ROOT` 2, `EXPRESSION_TOO_COMPLEX` 3, `STATUS_DOMAIN_ERROR` 4. Terminal outcome tags — one word each, in the declared order of §2.5's closed terminal vocabulary: `SUCCESS` 1, `NO_SOLUTION` 2, `EXPRESSION_TOO_COMPLEX` 3, `DOMAIN_ERROR` 4.

**The value grammar.** A value encodes as: the type-tag word; then, for `INT_POS` or `INT_NEG`, one count word (the number of magnitude words, possibly 0) followed by exactly that many magnitude words, minimal big-endian with no leading zero word — the canonical zero is `INT_POS` with count 0; for `TUPLE`, one field-count word k followed by k field encodings in the signature's declared order, each a complete value encoding; for `ZOOM`, the mantissa value encoding followed by the exponent value encoding, each an `INT_POS`/`INT_NEG` encoding, in the normalized form of §2.3's N — a non-normalized zoom encoding is malformed. Structural bounds, and none semantic: a count must not exceed the remaining length of its enclosing artifact; every encoding is finite; no capacity constant is introduced anywhere (Obj 2). Worked encodings: zero = `0000000000000001 0000000000000000`; −1 = `0000000000000002 0000000000000001 0000000000000001`; 2^64 = `0000000000000001 0000000000000002 0000000000000001 0000000000000000`; the pair (1, −2) as a tuple = `0000000000000003 0000000000000002 0000000000000001 0000000000000001 0000000000000001 0000000000000002 0000000000000001 0000000000000002`.

**The instruction grammar.** An instruction is the opcode tag word, then its declared operand fields in declared order, then one uniform trailing `ext` word — the bitmask whose bit i set means the instruction carries side-table record i of the Intent's `EXT` table (the committed `EXT`-flag pattern's concrete home). The operand kinds are closed: `ref` (one word, a static value id), `blk` (one word, a block id), `addr` (one word, an index into the Intent's declared dependency list), `idx` (one word, a field index), `cc` (one word, a condition code), `ttype` (one word, a token type tag), `cnt` (one word, a declared count), `imm` (a complete value encoding — the literal), `bnd` (a result declaration: the type-tag word followed by one bound value encoding, an `INT_POS` upper bound), `rng` (two bound value encodings, lo then hi), `edge` (a `blk` word, an arity `cnt` word, then exactly arity `ref` words). The per-opcode declared sequences: `CONST` = `imm`, `bnd`; `CLOAD` = `addr`, `blk` (the declared fallback target), `bnd`; `TUPLE` = `cnt` (k), then k `bnd` field declarations in field order, then k `ref` component references in field order; `FIELD` = `ref`, `idx`; `ADD`, `SUB`, `MUL`, `DIV`, `MOD` = `ref`, `ref`, `bnd`; `CMP` = `ref`, `ref`, `rng`; `BR` = `cc`, `ref`, `edge` (true), `edge` (false); `JMP` = `edge`; `OBS` = `ttype`, `rng`; `PROMOTE` = (no operands); `EMIT` = `cnt` (the declared kind immediate), `cnt` (k), then k `ref` words; `HALT` = (no operands). An edge's inline arity must equal its target block's declared argument arity (the committed arity-closure rule, now concrete); the source grammar's textual form is the same sixteen mnemonics with the same operands in the same order, and the assembler's mapping between the two is one-to-one and deterministic. An unknown opcode tag, an operand that runs past its enclosing artifact, or a trailing partial instruction is malformed.

**Blocks, edges, and the `EXT` side table.** Block ids are dense from 0, and block 0 is the entry block. Each block is declared as: its id, its argument signature (an arity `cnt` word followed by exactly arity `bnd` declarations), its instruction `cnt`, and its instructions in order. An edge is identified by `(source block id, instruction index within the block, edge slot)`, slots declared as: 0 = the `JMP` edge, the `BR` false edge, and the `CLOAD` fallback edge; 1 = the `BR` true edge. A back-edge is declared by the graph itself (its target dominates its source); the declared trip ceiling rides the profile (committed), and the derived counters read the record sequence (§2.3). The Intent envelope is a deterministic CBOR map with the closed key assignment: 0 = the envelope domain tag (the byte string `QnIR-Intent`), 1 = the semantics version (text), 2 = the encoding version (text), 3 = the profile version (text), 4 = the dependency list (an array of content-address byte strings; `addr` indexes it), 5 = the block count, 6 = the instruction stream (a byte string, length a multiple of 8), 7 = the `EXT` side table (an array of records, each a two-element array of the record index word and the payload byte string, whose reading is the record's own declared type under the encoding version), 8 = the declared initial status pool (an array of token type tag words, at most one per type — a duplicate type in the declaration is statically illegal). An envelope carrying a key outside 0–8 is malformed — unknown-field rejection is total over every structure of this grammar: an unknown envelope key, an unknown opcode tag, an unknown type tag, an unknown condition code, an unknown token type tag, an unknown `EXT` index, each is malformed or statically illegal exactly as the committed rules of §2.1 and this section declare.

**Canonical maps, identifiers, and duplicate rules (F15 repaired).** The value store's canonical order is lexicographic over `(static value id, instance id)`; static value ids are dense words over the Intent, and instance ids are minted in transition order from 0 and never reused (§2.4), so the key is total; a duplicate key in any encoded artifact is malformed — redefinition mints, never overwrites. The receipt queue's canonical order is the emission order; emission ordinals are dense from 0 and unique, and a duplicate ordinal is malformed. Every token carries the **full token identifier** `(birth step index, block id, instruction index, token serial, declared type id)`: the birth site's position is the `(block id, instruction index)` pair of the birthing transition's program position — the declared initial pool's site (0, 0) is the pair (block 0, index 0) — and the **token serial** is the execution's monotone birth counter, allocated first to the declared initial pool in its declared order, then one per birthing transition; the serial is unique per execution by construction, so the identifier is total, and the token pool's canonical order is lexicographic over the full identifier — the withdrawn `(birth step index, type id)` key is superseded (F15). A duplicate token identifier in any encoded artifact is malformed. The profile and version encodings are the text strings of `V` under envelope keys 1–3: the versions ride every record and receipt as declared, and the dependency environment `D` is cited by content address exactly as §2.1 commits.

**The transition-record encoding and the commitment policy (F15 repaired).** The record is a deterministic CBOR array of fourteen `[domain tag, value]` pairs in the F5 field order, the domain tags declared as: prev root 1, program root 2, step index 3, PC 4, decoded word 5, input/output IDs 6, pre-state root 7, post-state root 8, work charged 9, work refunded 10, clock 11, status 12, receipt IDs 13, versions 14. The PC value is the pair `(block id, instruction index)`; the decoded-word field carries the full canonical bytes of the executed instruction — where any commitment field carries a hash, the full preimage bytes are retained in the same record or artifact, equality decisions between commitments are taken on the full canonical preimages and never on hash bytes alone, and equal hash commitments denote equal executions only under the declared collision-resistance assumption of the encoding version, with genuine-collision quarantine remaining Step 5's bucket (F6); equal canonical record bytes denote equal transitions by construction. The roots are byte strings whose algorithm and width are declared with the encoding version at the artifact wave (§4.3), exactly as committed. The `qir-enc-2` registration (v0.3.0-draft.32, F-G0-1) declares the concrete hash for this encoding version: the algorithm and width of the roots are the SHA-256 and 32 bytes of P1 — the corpus's fields 1/7/8 carry the digests of the canonical configuration encodings of P2 (the P2 pre-image retained per F15). The status value is the array of the transition's status events (possibly empty), each event a two-element array of the event tag (birth 1, consume 2, terminalize 3) and the event token's full identifier — every birth and consumption traced, as §2.5 commits. The terminal receipt is a deterministic CBOR map with the closed keys: 0 = the receipt domain tag (the byte string `QnIR-Terminal`), 1 = the terminal outcome tag, 2 = the token itemization (an array of entries, each the token's full identifier components, its tier word, and its state word — outstanding 1, consumed 2, terminalized 3), 3 = the selected token's identifier where the outcome is `NO_SOLUTION` or `DOMAIN_ERROR` (the committed itemization clause of §2.5), 4 = the versions. An unknown receipt key is malformed. The hand-derived encoding vectors — zero, signed values, multiword values, tuples, blocks, back-edges, `EXT`, and the malformed surface — are declared suite obligations of §4.4, and the worked encodings above are this grammar's own worked byte strings.

### 2.7 The Fixed-Width/Exact Reconciliation (Named Obligation Discharged)

The tension is recorded in §1.4 and is resolved here by declaration, as the register requires: `docs/abstractionLayers.md` §6.3 and §13 describe the QnIR execution handler as "a small, fixed-width deterministic machine over integer arithmetic, with bounded loops and no floating point," while the frozen core names *exact arithmetic*. The declared stance of this semantics version is **exact value semantics over a fixed-width transport**:

1. **Values are exact.** Integer values are exact integers of unbounded range at the semantic layer; no operation wraps, saturates, or truncates, and no value is ever silently mapped (Obj 5).
2. **The transport is fixed-width.** The 64-bit word is the unit of encoding, dispatch, and commitment (`QO-30` preserved); an exact value occupies a minimal-length word sequence (§2.6), so the machine is exactly the "small, fixed-width deterministic machine" of §6.3 — fixed in its word format, not in a value-width limit.
3. **Finiteness enters only by declaration.** Every value carries a declared type bound, and bounds are profile parameters, never core validity limits (Obj 2; `QO-18`); there is no universal capacity constant anywhere in the relation.
4. **Exceedance is typed, before dispatch.** A value exceeding its declared bound is rejected before dispatch as a typed failure (§2.3, §2.5) — surfaced as `EXPRESSION_TOO_COMPLEX`, traced in the transition record, never absorbed. At the artifact layer this exactness is realized by checked `i128` arithmetic; see the implementation-nuance paragraph below.

**Implementation nuance (T85/T90/T91 — documentation alignment, no rule change).** The committed Rust and Python artifacts realize the declared exact values as checked `i128` integers: ADD/SUB/MUL overflow, `DIV` truncation toward zero, non-negative `MOD`, and `DIV`/`MOD` results outside `I128_MIN..I128_MAX` (including `MIN / -1`) are typed fatal `EXPRESSION_TOO_COMPLEX` at their transition (`checked_add/sub/mul/div/rem` in Rust; `I128_MIN`/`I128_MAX` bounds and an explicit `MIN / -1` corner in Python), as are non-integer/tuple operands and non-tuple or out-of-bounds `FIELD` and non-dyadic zoom pairs. One implementation corner remains **open** and is not exercised by any committed vector: Rust `Exec::Const` with an over-magnitude `i128::MIN` immediate. These are typed-refusal realizations of the declared bounds above — not a new value-width capacity constant, not a wrap/truncation, and not a fifth outcome — and the 84/84 corpus bytes, `E`, the trace root, and all fixture digests are unchanged.

The alternative stance — fixed-width 64-bit value semantics with typed overflow — was rejected on the register's own grounds: it would make a 64-bit capacity constant a core validity limit, which Obj 2 forbids in the absence of evidence, whereas the exact-over-transport stance requires no capacity constant at all. The choice is thereby forced by the constraints register rather than preferred by taste, which is the only form of resolution this program admits.

**Recorded reading note (no cross-file mutation).** Under the declared stance, §6.3's "fixed-width" is read as the transport and word-format width, not a value-semantics width. `docs/abstractionLayers.md` is not edited by this draft (one file at a time; the §13 open item stays *in progress* through this file); if the portal later aligns §6.3's wording, that is a future bookkeeping wave. This note is the record of the reading: the reconciliation is discharged by declaration here, together with the Obj 2 overflow stance and `QO-30` word-format preservation, exactly as §1.4 required — not by silent rewording of a canon file.

### 2.8 Step-2 Acceptance Condition and Non-Discharge Register

The acceptance condition closes on seven deliverables, each discharged at a named subsection: typed configurations (§2.2), small-step transitions (§2.3), block arguments and dynamic instances (§2.4), token lifecycle (§2.5), failure behavior (§2.5), deterministic encodings (§2.6), and the determinism statement `Eval(Intent, D, V) = Execution` with all semantic versions explicit (§2.1). The register of §1.4 is consumed, not amended: F3 is discharged by §2.4 and the control row of §2.3; Obj 5 and `QO-22` by §2.5; the F5 field list and encoding by §2.6 (trace roots remaining for Step 5); F6's equality rule by §2.6 (the collision bucket remaining for Step 5); `QO-30` by §2.6; Obj 2's profile-parameter surface by §2.1–§2.3; the named fixed-width/exact reconciliation by §2.7; and F8's typed-semantics substrate by §2.1–§2.4, on which the `R11'` simulation demonstration will be built without ever styling it a theorem.

What this section deliberately does not deliver: **no ledger equation, no reserve/charge/refund invariants, no budget-admission rule** (Step 3 — F1, F2, F4; the work accumulators exist as state, their algebra does not); **no assembler, validator, interpreter, second implementation, or conformance vector** (Step 4 — F7, the `QO-22` test list; the static legality rules of §2.1–§2.3 are the specification those artifacts will implement); **no trace roots, no artifact-lineage commitment, no collision bucket, no verbalizer or extractor identity binding** (Step 5 — the F6 bucket, `QO-24` lineage, `QO-27`, Obj 15); **no extension admitted or specified** (Step 6, per the deferral register of §1.3; the extension boundary of §2.3 is a closure statement, not an extension). No opcode cost is declared anywhere in this section; no capacity constant is a validity limit of any rule; the promotion criterion is untouched — "Candidate 1" is not styled a theorem, `R11'`, `R12'`, `R19`, and the `O(polylog)` statement remain conditional, the draft remains a Working Draft, and QnIR remains **[PENDING]** in the portal milestone. Under computational consistency, the validity claimed for this section is internal consistency within declared finite boundaries: the dynamics are consistent with the frozen inventory of §1.2, every declared choice cites its binding register row, and no canon file is contradicted or mutated.

---

### II.12 QnIR Work Accounting - draft.8.3.1

# QnIR Work Accounting — The Ledger, Bounds, and Budget Admission of the QnIR v0.3 Working Draft (Repair Step 3)

This file carries §3 (§3.1–§3.6) of the QnIR v0.3 working draft, split content-identically from the committed v0.3.0-draft.5 monolith with global section numbering preserved. The program of record — status, Wave records, repair ladder, and References — lives in [`docs/qnir.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/qnir.md); this companion inherits its DRAFT status and is not promoted to the canon. The §3 body below is committed at v0.3.0-draft.7 (Loop-3 stage R3), and the front-matter `terms_used` lists exactly the distinct `term.html` include ids of this body under the include-parity discipline.

**Revision record (v0.3.0-draft.8.3 — Wave 1A specification alignment, 2026-11-18).** This additive amendment aligns §3.1 and §3.4 with `docs/simemp.md` §6's declared gateway fee `W_gate > 0` without adding a second ledger: the outer gateway's deduction is separated from QnIR's inner ledger (the Two-Tier Boundary), Conservation Identity 3 is restated in total indicator form, and §3.4's surrogate is refined to the syntactic/semantic split `B_hat(P) = B_cfg(P) ≥ B_sem(P)` with the mandatory pre-DP state-cardinality gate and the `val(...) == None` refusal rule. No opcode cost, no committed vector, no encoding byte, and no register of the committed increments changes; the corpus remains byte-unchanged and both implementations continue to reproduce it. The amendments are normative only where this file is the owning specification (§3); the `W_gate` boundary inherits `docs/simemp.md` §6 as fixed input and amends no rule there.

**Revision record (v0.3.0-draft.8.3.1 — Axiom 13 implementation-alignment amendment, 2026-12-07).** This additive, documentation-only record clarifies §3.1's rejection-posting rule by distinguishing the core/pre-dispatch class (`0 U` at the fatal transition, as in `K4a`/`K4b`) from the in-operation container class (the opcode's site-stable charge posted before terminalization, as in `C4b` `68 U` and `C5` `54 U`); the class is owned by `docs/qnir_containers.md` §7.3.1. No ledger equation, charge value, reserve/charge/refund verb, conservation identity, admission rule, opcode cost, encoding byte, or committed vector changes; `Work(E) = Σ_t charge(t)` and `reserved = charged + refunded` remain total, and the corpus, fixture digests, and QnIR `[PENDING]` status are unchanged. No new glossary slug or `term.html` include is introduced.

---

## 3. Work Accounting (Repair Step 3)

This section discharges the third step of the repair sequence on the byte-unchanged freeze of §1 and the committed semantics of §2. The operative instruction is the Step-3 row of the sequence, preserved verbatim: action — "Repair work accounting"; acceptance condition — "One ledger equation; static operand bounds; sound control-flow budget admission; reserve/charge/refund invariants; no double billing." The inheritance register that headed this step in the forward map is fixed input and is preserved here verbatim so that the map of §5 can retire the row without losing it: "The F1 static-bounds discipline; the F2 single-ledger shape; the F4 bounded-path admission rule; the Abstract Compute Unit U as work unit under the declared envelopes." Each register item is consumed at a named subsection (§3.2, §3.1, §3.4, §3.1–§3.5), and none is re-adjudicated. The accounting is a declared discipline over the transition relation of §2.3 — the control row of that table already names this section as the owner of the F4 admission rule — and it amends no rule, no encoding, and no register of the committed increments; under the No Implicit Rule discipline, every movement of work below is a declared quantity, and nothing is metered by silence, convention, or implementation accident.

### 3.1 The Ledger Equation (F2 Discharged)

An execution's transitions divide into **completed transitions**, which take their declared effects and post their declared charge, and **rejection transitions**, which post nothing, birth the fatal token, and are final (§2.5); the ledger bills the completed ones. The ledger of an execution `E` with completed transitions `t = 1 … n` is the single equation the acceptance condition requires:

**Two rejection-posting classes (Axiom 13 alignment, cross-referencing `docs/qnir_containers.md` §7.3.1).** The zero-posting rule above is the **core/pre-dispatch class**: a static bound exceedance or zero divisor rejects before the operation executes, so the fatal transition posts `0 U` — `K4a`/`K4b` in `docs/qnir_calls.md` §8.6 close at `Work(E) = 20 + 4 + 6 + 0 = 30 U`. The **in-operation container class** is distinct and owned by the extension: an out-of-bounds index or a duplicated/unsorted batch rejects *after* the opcode's site-stable inspection has begun, so that opcode's declared charge is posted before terminalization — `C4b` bills `ARR_BATCH` `16 U` (`Work(E) = 68 U`) and `C5` bills `ARR_GET` `8 U` (`Work(E) = 54 U`). This is a posting-timing clarification only: neither class adds a ledger, a charge class, or a fifth outcome, and in both cases the fatal transition is final and the unspent escrow settles at that transition under §3.3.

> **`Work(E) = Σ_t charge(t)`** — the sum, over every completed transition of the execution, of that transition's declared charge.

Every quantity in the equation is measured in the Abstract Compute Unit U under the declared envelopes of the SIMEMP constraints, exactly as §1.4 and §2.2 fix the unit. **The charge of a transition is one declared quantity, and it is total for that transition.** Each rule of the §2.3 table declares the charge of its firing as a single function (§3.2) that already includes the base dispatch quantity — the `c_base + C_op` unification the F2 row of §1.4 requires, stated over families rather than opcodes: there is no separate dispatch deduction anywhere in the core, so the v0.2 defect that billed the base inside both a stage-1 deduction and a stage-2 reservation is excluded by construction. The equation's charge domain is closed over the four charge classes the F4 row names: the **gateway charge** — the declared fixed admission quantity `g(Intent)`, posted by the execution's first completed transition ahead of that transition's own rule charge; the **branch charge** — the declared charges of the control-family rules, in the core; and the **frame charge** and **proof-verification charge** — named in scope here, specified with their owning extensions (calls, Step 6; witness realizations, Steps 5–6) before any retention, riding this same equation and these same verbs without redefinition. The first completed transition's charged field therefore carries `g(Intent)` plus its own rule charge as one posted quantity; the itemization of the components is the terminal receipt's (§3.4), not a second field.

**The Two-Tier Boundary — kernel accounting split (v0.3.0-draft.8.3).** `docs/simemp.md` §6 declares the outer gateway's fee `W_gate > 0`, deducted from the execution's principal before the Intent is inspected; the gateway then passes `W_budget = B_principal − W_gate` into QnIR. QnIR's ledger is the **inner** ledger: it opens against `W_budget`, never against `B_principal`, and the gate is not a QnIR movement, so no second equation is introduced and no charge is posted twice. Across the boundary the principal's change is exactly **`ΔB_principal = W_gate + Work(E) ≥ W_gate > 0`** — the outer fee plus the inner work, with the fee charged unconditionally and the work only as the inner ledger posts it. `g(Intent)` is the inner VM's escrow-opening surcharge, folded into the first completed transition above; it is not the outer gate and does not replace it, and an execution that refuses after the gate pays `W_gate` with `Work(E) = 0 U`. The zero-posting vectors `X2` (admission refusal) and `X50` (escrow-never-opened rejection at the first attempted transition) close the inner ledger at `Work(E) = 0 U`; their settlement posts no inner refund, and the outer gate's fee is outside their ledger by construction — the boundary is the reason both statements hold at once.

The ledger is a derived record, not new state: it is reconstructed from artifacts that §2 already commits — the transition records' charged and refunded fields (§2.6) in execution order, plus the terminal receipt's itemization — so equal executions have byte-equal ledgers, and the differential execution of Step 4 can check a ledger against its records mechanically. The per-class ledger traces that the F2 row of §1.4 requires to be published alongside the equation are conformance artifacts: the equation is fixed here so that the Step-4 oracle's one-trace-per-rule-class publications are mechanically checkable against it; the shape is a Step-3 deliverable, the publication a Step-4 one, and the distinction is recorded in §3.6 rather than left silent.

### 3.2 Static Operand Bounds as the Cost Domain (F1 Discharged)

The F1 row of §1.4 binds the core to cost parameters that are "declared immediates, header bounds, or static type bounds" and forbids any runtime quantity — `h1`, `h2`, `B`, `M`, `K` — from a core cost formula; its discharge step reads "Step 3 (with Step 2 typing)", because §2 already froze the typing: every value carries a declared type with a declared bound (§2.1), bounds are profile parameters (§2.7), and exceedance is rejected before dispatch (§2.3, §2.5). This section completes the discharge by fixing the **cost domain**: the charge function of every rule takes its arguments from declared immediates, declared header fields, and the declared static type bounds of the instruction's operands — all fixed at Intent formation — and from nothing else.

Three consequences are stated because they are the discipline, not decoration. First, no runtime quantity is metered: the actual encoded length of a runtime value, its magnitude, its representation, and its position in the store never enter a charge function; the dense/sparse load-time status that F1 named as representation-dependent has no core analogue at all, because the core has exactly one canonical value encoding (§2.6) and one cost per rule. Second, the declared charge is the transition's billed quantity, and what it bounds by construction is declared: an actual value occupies at most its declared bound of transport words (§2.6, §2.7), so the transport component of the charge is computed over declared bounds — while the charge as a whole is a declared logical metering quantity under the Abstract Compute Unit U, not a claimed measure of the transition's implementation work: operand-transport bounds do not bound the state-dependent work of an implementation (state-root computation, record encoding, dependency lookup, receipt construction), so domination of implementation work is not claimed from this text — it is exactly what Layer-0 calibration must establish, `QO-17`'s chain, conditional — and until calibrated the budget gates the declared charge, the only quantity every gate of §3.3–§3.4 decrements (F14, v0.3.0-draft.7). Third, charges are site-stable: the operands' declared bounds are per-static-instruction data, so one static instruction charges the same quantity in every instance and every iteration — dynamic instances (§2.4) change the values, never the cost. Every declared charge is positive — at minimum the declared base quantity, itself a profile parameter — which is what makes the fuel arithmetic of §3.4 strictly decreasing and the termination certification of §3.5 possible. Charge coefficients are profile parameters riding the profile version of `V`; the equation and the cost domain are core, the numbers are profile data, and `QO-23`'s governance clause over coefficient ranges lands with those declarations, not in this file.

### 3.3 Reserve, Charge, and Refund as Typed Ledger Movements

§2.2 declared the three work accumulators — charged, reserved, and refunded to date, as plain accumulators — and deferred their algebra to this section. The algebra is the settlement discipline of the review's own gateway schedule (`QO-23`): *reserve* the declared envelope, *charge* the metered work, *refund* the residue — declared here as movements of typed state, each with one declared site, no silent ordering.

**Reserve.** A reserve is an authorization against the declared budget. The execution's reserve is opened once, by the execution's first completed transition, which checks the declared admission bound `B(P)` of §3.4 against the budget and reserves it as an outstanding escrow. A rule may also declare a transition-local reserve `r(t) ≥ charge(t)` — its declared worst-case envelope for that firing — checked against the outstanding escrow before any effect posts. **Charge.** A charge posts against the outstanding escrow: the gateway charge and each completed transition's declared charge reduce the escrow and raise the charged accumulator. **Refund.** A refund releases unspent reserve: a transition-local reserve settles within its own transition (`refund(t) = r(t) − charge(t)`), and the escrow's outstanding remainder — the residue — is settled once, by the execution's final transition, halt or fatal rejection alike, whatever that transition's own posting status: pricing is outcome-independent by declaration, per `QO-23`'s own rule that payment must not depend on whether validation succeeds.

The invariants are total, and they are the acceptance condition's "reserve/charge/refund invariants": every reserve is non-negative and checked before it is honored; every charge satisfies `0 ≤ charge(t) ≤ r(t)` against the escrow that covers it; every refund satisfies `refund ≤ reserve outstanding`; the escrow never goes negative, the conservation identities below hold at every settlement boundary, and the remaining budget — the declared budget minus charged — never goes negative; a reserve is settled either within its own transition or by the declared terminal settlement, so no reserve outlives the execution; and every movement posts into the transition record of its own transition (§2.6), whose pre/post state roots commit the accumulators (§2.2). The core's instantiation is deliberately degenerate and is stated rather than hidden: every core rule's charge is site-stable (§3.2), so every transition-local reserve equals its charge and every transition-local refund is zero — the non-trivial reserve/refund cycle of the core is the admission escrow and its terminal residue. The general shape is declared now so that the extension charge classes of §3.1 — frame escrows across calls, verification fees — inherit these exact verbs at their owning steps instead of redefining them. No family's transition semantics reads an accumulator: the accounting gates firing (§3.4) and is committed (§2.6), but the nine families' rules are unchanged — the ledger observes and gates the execution; it does not steer it.

**The conservation identities (F13 repaired, [v0.3.0-draft.7 — DRAFT]).** The withdrawn budget-balance form — the declared budget minus charged plus refunded — double-counts refunds: a refund releases escrow; it does not create budget. The settlement discipline is the four conservation identities, declared here as the accounting's conservation law, each a declared function of the accumulators of §2.2 and holding at every settlement boundary:

> **`reserved = charged + refunded + reserve_outstanding`** — escrow conservation: what was reserved is exactly what has been charged, refunded, or remains outstanding; **`remaining_budget = W_budget − charged`** — the spendable remainder never counts a refund, because a refund returns outstanding reserve to the reserve pool, never budget; **`refund_final = I_opened * B(P) − charged`** in total indicator form, with `I_opened ∈ {0, 1}` the escrow-opened indicator: `I_opened = 1` when the whole admission bound was reserved and no other reserve remains — the core's own instantiation, the escrow opened once at `B(P)` (§3.3) — and `I_opened = 0` when the execution closes before any escrow opens, so the identity totalizes over both settlement shapes (a refused or never-opened execution has `charged = 0` and `refund_final = 0`, never a negative refund); and **`reserve_outstanding = 0` after terminal settlement** — no reserve outlives the execution.

The identities hold for every reserve instance — the admission escrow and, in the general shape the extensions inherit, each transition-local reserve — and therefore in sum over the execution; a refund of any kind releases reserve, never budget. The charged accumulator is defined once and identically everywhere it appears: it is the sum of the posted charges of all completed transitions, the gateway charge included in the first completed transition's posting (§3.1), and the terminal receipt's itemization (§3.4), the transition records' work fields (§2.6, work charged 9 / work refunded 10), and the reconstructed ledger (§3.1) all carry that same quantity under that same definition. The finding's settlement is the accounting's own worked numerical vector: a declared budget `W_budget = 100`, the admission bound `B(P) = 100` reserved in full (`I_opened = 1`), completed-transition charges totaling `charged = 60`, and terminal settlement paying `refund_final = 100 − 60 = 40` — the identities give `remaining_budget = 100 − 60 = 40` and `reserved = 60 + 40 + 0 = 100`, while the withdrawn form would have read `100 − 60 + 40 = 80`, the double-count F13 names; the conservation-vector family built on this settlement is registered at §4.4 (F13, v0.3.0-draft.7).

### 3.4 Sound Control-Flow Budget Admission (F4 Discharged)

The F4 row of §1.4 requires admission to use "a maximum over bounded control-flow paths with declared trip/depth ceilings, or a dynamic fuel bound", excludes the claim that a simple per-instruction sum certifies admission, and requires gateway, frame, branch, and proof-verification charges in the ledger's scope. This section takes both arms of the review's "or", because each covers exactly the gap the other leaves: the static bound certifies, the fuel bound enforces.

**The admission bound.** For a well-formed Intent `P`, the declared admission bound is `B(P) = g(P) + max_π Σ charge(i) for i on π` — the gateway charge plus the maximum, over every control-flow path `π` from the entry block to an exit that respects the declared trip ceilings on back-edges, of the summed site-stable charges (§3.2) of the transitions the path executes. The boundedness of the paths is the same declared boundedness the core enforces at runtime: a loop back-edge cannot exceed its declared trip ceiling without the typed rejection §2.5 already declares, so every executable path is a bounded path — which is the soundness direction admission needs. **The admission rule.** An Intent is admitted against the declared budget `W_budget` exactly when `W_budget ≥ B(P)`; the check's arguments are static — the budget, the ceilings, the bounds, and the charges are all declared quantities riding the Intent and its profile — and the check executes at the execution's first attempted transition, before any effect posts; on a pass, the transition completes normally and opens the escrow of §3.3. **The refusal.** A failed admission is a typed rejection in the sense of §2.5 — pre-dispatch, typed, sited — and its birth is `EXPRESSION_TOO_COMPLEX`, the resource/representation-limit token that section already declares: the declared budget is a declared resource envelope exactly as a declared bound is, and exhausting it is the same class of event. The refusal execution is the single rejection transition, the ledger closes at zero postings, and the terminal receipt itemizes the denial — declared budget against admission bound — under the itemization discipline of `QO-23`; whether a gateway profile prices refused admissions at all is a fee-policy parameter under that same clause, not a core rule.

**The fuel bound.** After admission, the outstanding escrow of §3.3 enforces the budget dynamically: a transition fires only if its declared reserve is covered, and the fuel arithmetic is strictly decreasing (every completed transition bills at least the declared base, §3.2), so the machine stops — fatally, with the same token, itemized — rather than over-burning silently. For an exactly-admitted Intent the backstop is provably unfirable: the actual path is one of the bounded paths over which the maximum was taken, so the actual total never exceeds `B(P) ≤ W_budget`. It is declared anyway, and its role is declared with it: defense in depth. The validator's surrogate `B_hat(P)` is specified below with the obligation `B_hat(P) ≥ B(P)` — false rejection is permitted, and a false admission is a validator defect even when this backstop later stops the execution; the backstop limits the damage of such a defect, it never legitimizes the admission (F16, v0.3.0-draft.7). **What is claimed and what is not.** The specification defines `B(P)`, and — as of this version (F16, v0.3.0-draft.7) — one sound, terminating surrogate for computing it, declared immediately below. What remains unclaimed is the polynomial-time question: the review's `QO-17` places it in its calibration chain, which orders "Correct F1–F4 before calibration", and it stays open and conditional — the surrogate's adversarial tests (the "budget boundaries" of the map's Step-4 row) are registered at §4.4, and their execution is an artifact-share deliverable. **The declared surrogate `B_hat(P)` (F16 repaired, [v0.3.0-draft.7 — DRAFT]).** The validator's computed surrogate is `B_hat(P)`, and the requirement on it is directional and total: `B_hat(P) ≥ B(P)` for every well-formed Intent, carried as a proof or a checked argument of the surrogate's specification; false rejection is permitted, and a false admission is a validator defect even when the fuel backstop later stops the execution — the backstop is defense in depth, never a license (§4.2 carries the validator-side requirement). One sound, terminating surrogate is declared: **the trip-ceiling unrolling dynamic program**. Its state space is the pair `(block id, remaining trip budget)`, where the remaining trip budget is the vector of remaining allowed traversals, one component per declared back-edge, initialized to that edge's declared trip ceiling; every block-graph edge is a transition to its target's state, a back-edge traversal decrements its own component, and an edge whose traversal would exceed a component's ceiling is not a transition. Every bounded path of `B(P)`'s family — entry to exit, trip ceilings respected — is a path of this state graph with equal charge, and every state-graph path projects to such a bounded path: the state graph *is* the bounded-path family. The depth ceiling of earlier drafts is retired (F26, v0.3.0-draft.22 — the review records that trip ceilings alone bound execution; no operational measure of nesting depth existed), so no slack remains between the two families: **`B_hat(P) = B_cfg(P)` exactly for every well-formed Intent**, where `B_cfg(P)` is the maximum over the trip-bounded syntactic CFG assuming non-rejecting block completion, and the declared one-sided obligation holds as **`B_hat(P) = B_cfg(P) ≥ B_sem(P)`** — a conservative upper bound over the semantically feasible executions `B_sem(P)`, those whose blocks complete rather than terminating in a typed rejection. Equality holds in particular when every syntactically bounded path is semantically feasible; where a rejection truncates a path, `B_cfg(P) ≥ B_sem(P)`, with the excess being the declared price of static soundness. The runtime enforcement is the trip ceilings exactly as §2.3 and §2.5 declare. `B_hat(P) = g(P) +` the maximum, over the state graph's paths from the entry state to an exit block, of the summed site-stable charges (§3.2), computed by dynamic program in the graph's topological order. **Soundness:** the state graph's path family equals the trip-bounded syntactic family of `B_cfg(P)`, so `B_hat(P) = B_cfg(P)` by construction, and `B_cfg(P) ≥ B_sem(P)` because every semantically feasible execution is a syntactically bounded path — the declared one-sided obligation holds. **Termination and complexity:** every block-graph cycle contains a back-edge (a back-edge's target dominates its source, §2.6), so the state graph is a finite directed acyclic graph over `|B| Π_i (ceil_i + 1)` states — `|B|` the block count, `ceil_i` the declared trip ceiling of back-edge `i` — evaluated in `O(|B| Π_i (ceil_i + 1) · d)` time and the same space, `d` the maximum block out-degree: terminating, with its complexity bound declared; the bound is exponential in the number of distinct back-edges, which is the honest price of soundness without structural assumptions, and the polynomial-time question stays where `QO-17`'s chain put it. No structural assumption (reducibility, single-entry loops) is imported, no solver is invoked, and no new capacity constant is introduced — the ceilings are the profile's declared parameters (§2.6), so Step 3's discharge now carries the sound, terminating surrogate its acceptance requires.

**The pre-DP structural gate and the no-exit refusal (v0.3.0-draft.8.3).** Before the dynamic program allocates its state table, the validator MUST evaluate the structural state-cardinality product `|B| * Π_i (ceil_i + 1)` in overflow-checked arithmetic and refuse admission unless `|B| * Π_i (ceil_i + 1) ≤ S_max`, where `S_max = 4096` is the state-cardinality ceiling declared in the golden profile `qir-prof-golden-2` (`qnir_semantics.md` §2.1) — a profile-declared parameter, not a new core capacity constant. The gate is structural and pre-dispatch: it bounds the table before the table exists, so a profile whose declared ceilings would exceed `S_max` is refused rather than truncated, saturated, or allocated. If `val(...) == None` — the state graph yields no ceiling-bounded exit path from the entry state, including the irreducible-cycle case where no exit is reachable under the declared trip ceilings — the validator MUST refuse at admission with `EXPRESSION_TOO_COMPLEX`. Defaulting such an input to the gateway charge alone is a validator defect: `None` is the absence of a certified bound, not a bound of `g(P)`, and admitting it would be a false admission (§4.2).

**The termination certification.** §2.1 made no universal termination claim and named the question as this step's deliverable; the answer is now declared: every execution of a well-formed triple is finite. A program either completes transitions — each strictly consuming fuel against a finite budget — or is stopped by a typed rejection, including the fuel backstop; halting, fatal rejection, and fuel exhaustion are the only exits, and each is reached in finitely many transitions. This is a resource-bounded termination statement derived from the declared charges, not a halt-correctness claim, and it discharges exactly the certification §2.1 deferred.

### 3.5 Soundness of the Accounting

The accounting's soundness is one argument with four declared faces, each tied to a register item rather than to taste.

**Never under-billed — scoped to the declared charge (F14, v0.3.0-draft.7).** The ledger bills exactly the declared charge: every completed transition posts its declared charge, and `Work(E)` is the execution's exact total declared charge in the Abstract Compute Unit U under the declared envelopes of the SIMEMP constraints — a policy charge over the declared metering, not a measure of all attempted physical work, and a rejected instruction posts zero by declaration (§3.1). What the accounting withdraws is the domination claim the draft previously made here: a declared operand-transport bound does not bound the state-dependent work of an implementation (state-root computation, record encoding, dependency lookup, receipt construction, transition-record growth), so no domination of implementation work is claimed until Layer-0 calibration establishes it — `QO-17`'s chain, conditional — and a budget that covers `Work(E)` covers exactly the quantity the escrow decrements, the gates of §3.3–§3.4 check, and the backstop bounds. **Never over-admitted.** Admission takes a maximum over the same bounded paths the runtime can execute (§3.4), so an admitted execution's total charge is at most `B(P) ≤ W_budget` — the static certification and the dynamic escrow are two views of one quantity. **Never silent.** Every movement posts into a committed record (§2.6), the terminal receipt itemizes the closed ledger (§3.4), and the refusal case is itemized too; there is no exit from an execution that does not state its own accounting. **Never a capacity constant.** The only finiteness limits anywhere in the relation are declared ones — per-value type bounds, trip ceilings, and the declared budget — all profile parameters riding `V`; the accounting adds no core validity limit, which is the same Obj 2 discipline §2.7 declared for values, extended to executions: finiteness enters only by declaration.

Two closure statements follow. First, the ledger is deterministic: every movement is a declared function of static data and the fired rule, so equal executions have byte-equal ledgers, reconstructible from committed artifacts alone (§3.1) — which is what makes the promotion criterion's "independent differential execution" checkable over the ledger, not only over states. Second, the accounting is consistent with the fixed-width/exact stance of §2.7 rather than parallel to it: exact values over a fixed-width transport, exact work over a declared budget — in both cases the semantics is unbounded only where the text says it is, and finite everywhere else by declaration. This is the validity this section claims: internal consistency within declared finite boundaries, under computational consistency — no more, and deliberately no less.

### 3.6 Step-3 Acceptance Condition and Non-Discharge Register

The acceptance condition closes on five deliverables, each discharged at a named subsection: one ledger equation (§3.1); static operand bounds (§3.2); sound control-flow budget admission (§3.4 — the admission rule, the refusal, the fuel backstop, and, as of this version, the specified sound terminating surrogate `B_hat(P)`); reserve/charge/refund invariants (§3.3 — the conservation identities, as of this version); and no double billing (§3.1 — one declared charge per transition, the base included once, no separate dispatch deduction anywhere). The registers are consumed, not amended: the F1 row of §1.4 is discharged by §3.2 (the cost domain) on the Step-2 typing it cites; the F2 row by §3.1 (the single equation and the single-charge shape), with its per-class trace publication registered to Step 4 below; the F4 row by §3.4 (both arms taken, the simple-sum claim excluded, the four charge classes in scope, frame and proof-verification shapes owned by their extensions); and the forward reference of §2.1 — "how budget admission certifies that statically" — by the termination certification of §3.4, with the accumulator row of §2.2 consumed by §3.3.

What this section deliberately does not deliver: **no numeric charge table** — the charge coefficients, the gateway charge, the base quantity, and the budget are profile parameters; this file fixes their shape, domain, and discipline, and their values are declared with the profiles and conformance artifacts that carry them, under `QO-23`'s governance clause for coefficient ranges; **no implementation of `B_hat(P)`** — the sound, terminating surrogate and its complexity bound are specified at §3.4 as of this version (F16, v0.3.0-draft.7), but its implementation, its execution, and its adversarial tests remain Step-4 artifact-share deliverables, and `QO-17`'s calibration chain remains ordered after this discharge, with the poly-time question still open and conditional; **no published per-class ledger traces** (Step 4 — the equation here is their checking target); **no frame or proof-verification charge specification** (owning extensions, Steps 5–6 — the verbs they inherit are fixed at §3.3); **no trace roots, no artifact-lineage commitment, no collision bucket, no verbalizer or extractor identity binding** (Step 5 — unchanged from §2.8); **no extension admitted or specified** (Step 6 — unchanged). No opcode cost is declared anywhere in this section; no capacity constant is a validity limit of any rule (§3.5); the promotion criterion is untouched — "Candidate 1" is not styled a theorem, `R11'`, `R12'`, `R19`, and the `O(polylog)` statement remain conditional, the draft remains a Working Draft, and QnIR remains **[PENDING]** in the portal milestone. The standing-queue notes of §5 record what this increment does not fire: no queue trigger fires and no review loop opens by any increment of this draft, and the Steps 1–3 minimum that the Adversarial Review Program's gate names for submission candidacy is met as of this version — a recorded state, not an opened loop. Under computational-consistency, the validity claimed for this section is internal consistency within declared finite boundaries: the accounting is consistent with the frozen inventory of §1.2 and the declared semantics of §2, every declared choice cites its binding register row, and no canon file is contradicted or mutated.

---

### II.13 QnIR Containers - draft.34.1

# QnIR Containers — The Step-6.1 Container Extension Specification (v0.3.0-draft.34)

This file carries §7 of the QnIR v0.3 working draft, introduced at v0.3.0-draft.33 as **Step 6.1, Share 1** under the committed multi-file convention with global section numbering preserved. The program of record — status, Wave records, repair ladder, and References — lives in [`docs/qnir.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/qnir.md); this companion inherits its DRAFT status and is not promoted to the canon. Like `docs/qnir_commitments.md`, this companion is a **new section**, not a moved monolith block: it has no predecessor in the v0.3.0-draft.5 monolith, and the §7 body below is its initial committed content. It is grounded in the measured trade study of [`docs/logs/qnir/step6-1-container-boc-study.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/logs/qnir/step6-1-container-boc-study.md) and in the five-row contract surfaces of [`docs/qstructures.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/qstructures.md) v0.3.0; it does not edit either.

**Revision record (v0.3.0-draft.34.1 — Axiom 13 implementation-alignment amendment, 2026-12-07).** This additive, documentation-only record fixes the mixed-endian leaf preimage at §7.4 Obligation 2 by stating the exact 8-byte little-endian `u64` width of `key_le` (Rust `to_le_bytes()`, Python `to_bytes(8, "little")`), and aligns §7.3.1's rejection-charge sentence with the two posting classes declared in `docs/qnir_accounting.md` §3.1 (in-operation container charge vs core/pre-dispatch zero posting). No subtype, opcode, tag, word sequence, charge formula, Merkle domain byte, digest, or fixture number changes: the `C6` one-member root `3874f4bb0de71f1135773da3d2f9fdf985c3f9862aa5ad6fbb689f7b9127c8d4` and the C-fixture block digest `2c96b152f38a7d44` remain as committed, and the §7 body stays the v0.3.0-draft.34 Share-2 text. No new glossary slug or `term.html` include is introduced, and QnIR remains `[PENDING]`.

---

## 7. Container Extension (Step 6.1 — Extension Share 1)

This section declares the **Step-6.1 Container Extension**: encoding version **`qir-enc-3`** and profile version **`qir-prof-ext-containers-1`**. It is a specification share only. The artifact/validator share that implements the thirteen opcodes and the `C1`–`C6` fixtures is **Share 2**, forward of this wave. The extension is admitted to the draft's deferral register under the default-deny closure rule of `docs/qnir.md` §1.1: a construct enters only by an amendment to the repair sequence, adjudicated under the BOC policy of `docs/simemp.md` §7, with the Step-6.1 study as the binding evidence. The amendment here is **additive and extension-scoped**; it does not amend core §1–§6.

### 7.1 Core Preservation and Amendment Binding

`qir-enc-3` **strictly extends `qir-enc-2`**. Every frozen core construct is byte-unchanged:

| Frozen surface | Status under `qir-enc-3` |
|---|---|
| The 16 core opcodes, tags `1`–`16` | Unchanged; no opcode is re-tagged, removed, or redefined |
| The four core value tags, tags `1`–`4` | Unchanged; tag `5` is added as the single new value tag (§7.2) |
| The 10-component configuration of §2.2 | Unchanged; container state is carried in component (3), the `Dynamic value store` — no new configuration component |
| The 14-field transition record of §2.6 | Unchanged in order, domain tags, and widths; no field is added or re-purposed |
| The `qir-trace-root-1` construction of §6.6 | Unchanged; container bytes enter only as §2.6 value bytes inside existing record fields |
| The 84 committed core vectors | Remain valid under `qir-enc-2`; no envelope, record, receipt, or golden byte is re-versioned by Share 1 |

The version tuple on an extension Intent carries encoding `qir-enc-3` and profile `qir-prof-ext-containers-1`; a core-only Intent continues to carry `qir-enc-2` and `qir-prof-golden-2`. Mixed use is not a new semantic mode: the extension opcodes are simply unavailable to a `qir-enc-2` Intent, and an opcode tag in `17`–`29` under `qir-enc-2` is a statically illegal envelope (unknown opcode tag, §2.6). No new status token is introduced: the closed token vocabulary of §2.5 and the four terminal outcomes remain total over the extension's rejection surfaces.

### 7.2 The Fifth Value Tag and Container Subtypes

**`TAG_CONTAINER = 5`.** A container value is a declared value form in the §2.2 `Dynamic value store`, carrying a subtype word, a declared static capacity ceiling **`cap_bnd`**, and a declared element bound **`elem_bnd`** over the canonical value bytes of its members. Its canonical shape, declared inside P2, is the ordered structure **`[5, subtype, cap_bnd, elem_bnd, [[k_0, v_0], ...]]`**, with the `(key, value)` pairs in strictly ascending key/index order. The current **length `len`** is the pair count of that last component — it is derived canonically from the value, never a separate mutable field, and it satisfies `0 <= len <= cap_bnd`. The two subtypes are closed:

| Subtype word | Name | Backing structure | Niche |
|---:|---|---|---|
| `1` | `ARRAY_RRB16` | Persistent 16-way radix / relaxed-radix balanced tree | `Q(array)` — dense positional keys `0..N` |
| `2` | `TABLE_MBTREE16` | Persistent 16-way sorted Merkle B-tree | `Q(table)` — sparse 64-bit keys |

For `ARRAY_RRB16` each `k_i` is an `INT_POS` index in `0..len−1`; for `TABLE_MBTREE16` each `k_i` is an `INT_POS` key in `[0, 2^64)`. `elem_bnd` is an `INT_POS` upper bound on each member value under §2.7. `HAMT` and `ChunkedFlat` are **recorded as rejected** by the Step-6.1 BOC adjudication and are not subtype words: the rejection is a finding on the register, not an erasure (§3 step 3 of `docs/qstructures.md`). The quantitative grounds are in the study: 30×–300× lookup and ~50× deterministic fold with an 18.9 MB DRAM spill for `HAMT`, and the `N ≥ 4096` chunk-copy penalty for `ChunkedFlat`. A future subtype requires a new encoding generation, never an in-place addition to this closed set.

`cap_bnd` and `elem_bnd` are declared static profile parameters under Obj 2 and §2.7: finiteness enters only by declaration, no runtime `len` is a bound, and exceedance is a typed pre-dispatch rejection (§7.3). The profile ceiling `max_cap = 65536` is a declared profile bound, not a core validity limit; the measured evidence supports ceilings up to that value.

### 7.3 The Thirteen Closed Extension Opcodes (Tags 17–29)

The opcode set is closed at thirteen words, split by container type as the Step-6 Containers row of `docs/qnir.md` §1.3 requires. All thirteen operate inside component (3)'s `Dynamic value store`: `*_NEW` binds an empty container (`len = 0`), `*_LEN` binds the current length as an `INT_POS`, `*_GET`/`TBL_AT` bind members, `*_SET` binds a new version by overwrite or insert, `*_BATCH` binds one coalesced new version, and `*_ROOT` binds the 32-byte commitment as a four-word tuple. Every result is a **new value binding** in the store under §2.4's minting rule; no container is mutated in place. There is no `ARR_FOLD`/`TBL_FOLD` opcode and no dependence on Step-6.2 `OP_CALL`, closures, or call frames: deterministic sequential traversal is expressed with the core `ARR_LEN`/`ARR_GET` or `TBL_LEN`/`TBL_AT` plus `CMP`, `BR`, and block arguments (§7.6, `C1`/`C2`).

| Tag | Opcode | Operands | Declared deterministic effect |
|---:|---|---|---|
| `17` | `ARR_NEW` | `cap_bnd: bnd, elem_bnd: bnd` | Binds an empty `ARRAY_RRB16` (`len = 0`); a declared `cap_bnd > max_cap` is statically illegal |
| `18` | `ARR_LEN` | `arr_ref: ref, bnd: bnd` | Binds `INT_POS` current `len`, declared bound `<= cap_bnd` |
| `19` | `ARR_GET` | `arr_ref: ref, idx_ref: ref, bnd: bnd` | Binds the value at `0 <= idx < len`, re-checking `bnd`; `idx < 0`, `idx >= len`, or `idx >= cap_bnd` rejects as `EXPRESSION_TOO_COMPLEX` |
| `20` | `ARR_SET` | `arr_ref: ref, idx_ref: ref, val_ref: ref` | **Overwrite** when `0 <= idx < len`, or **contiguous append** when `idx == len` and `len < cap_bnd`; rejects `idx < 0`, `idx > len`, `idx >= cap_bnd`, or `val > elem_bnd` as `EXPRESSION_TOO_COMPLEX` |
| `21` | `ARR_BATCH` | `arr_ref: ref, batch_ref: ref, batch_cnt: cnt` | `batch_ref` is a §2.6 `TUPLE` of `batch_cnt` pairs `[idx: INT_POS, val]` in **strictly ascending unique index order**, `1 <= batch_cnt <= max_batch`; each index must overwrite or contiguously append within `cap_bnd`; one coalesced bottom-up Merkle rehash |
| `22` | `ARR_ROOT` | `arr_ref: ref` | Binds a 4-element `TUPLE` of 64-bit `INT_POS` big-endian words `(w0, w1, w2, w3)` encoding the container's 32-byte SHA-256 Merkle root (`SHA-256(0x02)` when empty) |
| `23` | `TBL_NEW` | `cap_bnd: bnd, elem_bnd: bnd` | Binds an empty `TABLE_MBTREE16` (`len = 0`); a declared `cap_bnd > max_cap` is statically illegal |
| `24` | `TBL_LEN` | `tbl_ref: ref, bnd: bnd` | Binds `INT_POS` current entry count `len`, declared bound `<= cap_bnd` |
| `25` | `TBL_GET` | `tbl_ref: ref, key_ref: ref, fallback_blk: blk, bnd: bnd` | `key_ref` is `INT_POS` in `[0, 2^64)`; hit binds the member value; miss births Tier-O `STATUS_LOOKUP_MISS`, checks/increments `(src_blk, src_idx, 0)` under the declared trip ceiling (F25), and routes to `fallback_blk` |
| `26` | `TBL_AT` | `tbl_ref: ref, rank_ref: ref, key_bnd: bnd, val_bnd: bnd` | Binds a 2-element `TUPLE(key_u64, val)` at ascending sorted rank `0 <= rank < len`, enabling deterministic sequential `BR` + block-argument fold loops with zero `OP_CALL`/closure dependency; out-of-bounds rank rejects as `EXPRESSION_TOO_COMPLEX` |
| `27` | `TBL_SET` | `tbl_ref: ref, key_ref: ref, val_ref: ref` | Inserts or replaces `(key_u64, val)`; on insert `len + 1 <= cap_bnd`, and `val <= elem_bnd`; otherwise `EXPRESSION_TOO_COMPLEX` |
| `28` | `TBL_BATCH` | `tbl_ref: ref, batch_ref: ref, batch_cnt: cnt` | `batch_ref` is a §2.6 `TUPLE` of `batch_cnt` pairs `[key: INT_POS, val]` in **strictly ascending unique `u64` key order**, `1 <= batch_cnt <= max_batch`; post-insert cardinality `<= cap_bnd` and every `val <= elem_bnd` |
| `29` | `TBL_ROOT` | `tbl_ref: ref` | Binds a 4-element `TUPLE` of 64-bit `INT_POS` words encoding the 32-byte SHA-256 root (`SHA-256(0x02)` when empty) |

#### 7.3.1 Exact §2.6 64-Bit Word Grammar

Per §2.6, every instruction is the opcode tag word, then its declared operand fields in declared order, then one uniform trailing **`ext`** word (the `EXT`-side-table bitmask). The operand kinds used here are exactly the §2.6 kinds: **`ref`** = one word (a static value id), **`blk`** = one word (a block id), **`cnt`** = one word (a declared count), **`bnd`** = the type-tag word followed by one bound value encoding (`INT_POS`: count word plus magnitude words). The exact sequences are:

| Tag | §2.6 word sequence (tag first, `ext` last) |
|---:|---|
| `17` | `17, bnd(cap_bnd), bnd(elem_bnd), ext` |
| `18` | `18, ref(arr), bnd(len <= cap_bnd), ext` |
| `19` | `19, ref(arr), ref(idx), bnd(val <= elem_bnd), ext` |
| `20` | `20, ref(arr), ref(idx), ref(val), ext` |
| `21` | `21, ref(arr), ref(batch), cnt(batch_cnt), ext` |
| `22` | `22, ref(arr), ext` |
| `23` | `23, bnd(cap_bnd), bnd(elem_bnd), ext` |
| `24` | `24, ref(tbl), bnd(len <= cap_bnd), ext` |
| `25` | `25, ref(tbl), ref(key), blk(fallback), bnd(val <= elem_bnd), ext` |
| `26` | `26, ref(tbl), ref(rank), bnd(key <= 2^64−1), bnd(val <= elem_bnd), ext` |
| `27` | `27, ref(tbl), ref(key), ref(val), ext` |
| `28` | `28, ref(tbl), ref(batch), cnt(batch_cnt), ext` |
| `29` | `29, ref(tbl), ext` |

For example, `cap_bnd = 16` as a `bnd` is the three words `0000000000000001` (type `INT_POS`), `0000000000000001` (count 1), `0000000000000010` (magnitude 16). A `cnt` operand is the count word itself, not a `ref`. The `ext` word is present on every instruction, including those with no other operands, exactly as §2.6 requires.

The canonical `TAG_CONTAINER = 5` value inside P2 is the §2.6 word encoding of **`[5, subtype, cap_bnd, elem_bnd, [[k_0, v_0], ...]]`**: type-tag word `5`, then the subtype word (`1` or `2`), then `cap_bnd` as an `INT_POS` value, then `elem_bnd` as an `INT_POS` bound, then one count word `n`, then `n` pair encodings, each `[key, value]` with `key` an `INT_POS` word encoding and `value` a complete §2.6 value encoding, strictly ascending by `key`/index. `n = len` is derived from that count; no separate length word exists, and a re-ordered or duplicated pair makes the P2 encoding malformed. An `ARR_ROOT`/`TBL_ROOT` result is the §2.6 `TUPLE` encoding `3, count=4, (1,1,w0), (1,1,w1), (1,1,w2), (1,1,w3)` — fourteen words — of the digest's big-endian 64-bit words.

**Rejection surface.** `*_GET` out-of-bounds access, `*_SET` invalid index or bound exceedance, `*_AT` out-of-range rank, `cap_bnd`/`elem_bnd` exceedance, and a `*_BATCH` whose indices/keys are duplicated, unsorted, or otherwise out of declared range are **typed rejections** yielding `EXPRESSION_TOO_COMPLEX` under §2.3/§2.5 — the token already exists and its terminalization is unchanged. A rejected batch binds no new version and posts only its own site-stable charge. Under the Axiom 13 alignment with `docs/qnir_accounting.md` §3.1, this is the **in-operation container rejection class**: the index/batch-order check rejects after the opcode's site-stable inspection has begun, so the declared charge is posted before the fatal token terminalizes (`C4b`: `ARR_BATCH` `16 U`, `Work(E) = 68 U`; `C5`: `ARR_GET` `8 U`, `Work(E) = 54 U`). It is distinct from the **core/pre-dispatch class** — a bound exceedance or zero divisor that posts `0 U` at the fatal transition, as in `K4a`/`K4b` of `docs/qnir_calls.md` §8.6 — and it introduces no second ledger, no new charge class, and no fifth terminal outcome; the unspent escrow settles at the fatal transition under §3.3. `TBL_GET` is the sole miss-routing opcode and adds **zero** new status tokens: the miss is the existing F25 Tier-O token, observed/consumed only by a successful fallback completion (§2.5). Container values appear in the dynamic value store's canonical order under §2.6's `(static value id, instance id)` key; no container-specific store or configuration field is created.

### 7.4 The Five Binding Obligations

The Step-6 Containers row fixes five identical rules across the alternatives. All five are declared here once, binding both subtypes.

1. **Canonical Serialization (`qir-enc-3`).** The wire artifact of a container value is structure-independent: an `ARRAY_RRB16` serializes as a canonical ordered sequence of `(index, canonical_val_bytes)` pairs and a `TABLE_MBTREE16` as the canonical CBOR map `{u64 => canonical_val_bytes}`, in both cases alongside the declared subtype word and `cap_bnd`, exactly as the `[5, subtype, cap_bnd, elem_bnd, pairs]` layout of §7.2/§7.3.1 requires. Encoding is deterministic under §2.6's canonical rules; two containers with the same members, subtype, and declared ceilings have byte-equal artifacts regardless of their internal tree shape. The study's shared artifacts (9,195 / 151,275 bytes for dense `N = 256 / 4096`; 11,003 / 176,123 bytes for sparse `N = 256 / 4096`) are measured evidence, not encoding constants.

2. **Hash Function.** SHA-256, matching P1 and `qir-trace-root-1`: a content leaf commits `SHA-256(0x00 || key_le || val_bytes)`, where `key_le` is exactly the **8-byte little-endian encoding of the 64-bit unsigned key** (`u64::to_le_bytes()` in Rust, `to_bytes(8, "little")` in Python — key `0` is `0000000000000000`) and `val_bytes` is the §2.6 canonical value encoding with big-endian word order; each internal node commits `SHA-256(dom || meta || pairwise-root)` where the pairwise level is `SHA-256(0x20 || left || right)` with an odd final node **promoted unchanged** (never duplicated). The **empty root is `SHA-256(0x02)`**; a non-empty container with one member has the root equal to that member's `0x00` leaf, and larger containers fold pairwise with `0x20`. The root is a 32-byte string whose pre-image is retained per F15; equality decisions remain over canonical pre-images, and a genuine collision remains the Step-5 `qir-artifact-cmp-1` bucket's case. No new hash algorithm, width, or domain-separation rule is admitted.

3. **Persistence Policy.** Copy-on-write structural persistence: every `*_SET`/`*_BATCH` allocates a new root-to-leaf path and shares every untouched subtree; no node is mutated in place. A version is a new value binding under §2.4 and is committed by the existing pre/post state roots. **Long-term multi-tier retention classes remain `QUEUED` under `Q1` and `Q3`**: their trigger has not fired, and nothing here declares residency, eviction, or tier promotion. The measured footprint classes of `qir-prof-ext-containers-1` (obligation 4) are access-path cache tiers, not retention policy.

4. **Cache Model (`qir-prof-ext-containers-1`).** The profile binds the `QO-17` Layer-0 tier ladder of the record host (Intel Core i7-8565U): `L1d 3.4 ns`, `L2 4.8 ns`, `L3 11.2 ns`, `DRAM 125.0 ns`, measured by dependent pointer chase; cycles remain `ns × 1.80` estimates. The study's `ARRAY_RRB16` at `N = 65,536` is 7,549,656 bytes and therefore still **L3-resident inside the 8 MiB L3** through `N = 65536`, with a 15.5 ns median indexed `get`; the `TABLE_MBTREE16` counterpart at 8,445,528 bytes crosses into DRAM (54.8 ns median keyed `get`). These are declared tier bindings for cost accounting, not portability claims about other silicon.

5. **Batch Rules.** A batch is a `TUPLE` of `batch_cnt` strictly ascending unique `(key/index, value)` pairs with `1 <= batch_cnt <= max_batch = 64`, normalized by the declared order before the transition; duplicates and unsorted input are rejected (§7.3). The commit coalesces the bottom-up Merkle path rehash: shared ancestors are hashed once, bounded by the declared `batch_cnt` and never by a runtime `len`. The study measured `B = 64` (384–1,920 SHA-256 calls depending on subtype and N); `max_batch` is a profile constant, and the measured value is evidence for its declaration, not a core validity limit.

### 7.5 Static Cost Domain, Bounds, and `charge(t)` (§3.2 / §3.4)

The profile `qir-prof-ext-containers-1` declares the concrete constants: **`gateway = 20 U`**, **`trip_ceiling = 1`** per back-edge site (the single `CLOAD`/`TBL_GET` fallback slot `0` included), **`S_max = 4096`**, **`max_cap = 65536`**, and **`max_batch = 64`**. Core opcodes keep their `qir-prof-golden-2` charge of `4 U` each; the extension charges below replace that single base figure for tags `17`–`29`.

The declared static depth function over the **declared** `cap_bnd` is:

`depth_16(cap_bnd) = max(1, ceil(log_16(max(cap_bnd, 1))))`

giving exactly `1` for `cap_bnd <= 16`, `2` for `<= 256`, `3` for `<= 4096`, and `4` for `<= 65536`. It is a pure function of the declared `cap_bnd` — never the runtime `len`, never the runtime path depth, member length, or digest — so §3.2's cost domain is preserved and charges are site-stable and positive.

| Tags | Opcode(s) | Exact `charge(t)` |
|---:|---|---:|
| `17`, `23` | `ARR_NEW`, `TBL_NEW` | `4 U` |
| `18`, `24` | `ARR_LEN`, `TBL_LEN` | `4 U` |
| `22`, `29` | `ARR_ROOT`, `TBL_ROOT` | `4 U` |
| `19`, `25`, `26` | `ARR_GET`, `TBL_GET`, `TBL_AT` | `4 + 4 * depth_16(cap_bnd) U` |
| `20`, `27` | `ARR_SET`, `TBL_SET` | `4 + 6 * depth_16(cap_bnd) U` |
| `21`, `28` | `ARR_BATCH`, `TBL_BATCH` | `4 + batch_cnt * (4 + 2 * depth_16(cap_bnd)) U` |

Every charge is positive, so §3.4's fuel arithmetic remains strictly decreasing and the §3.5 termination certification unchanged. `B_hat(P) = B_cfg(P) >= B_sem(P)` is computed by the committed trip-ceiling DP with `gateway = 20 U`: a straight-line extension program contributes `20 + Σ charge(t)`, and a back-edge site may be traversed at most `trip_ceiling = 1` times, so the DP's maximizing path includes the body at most twice. **`TBL_GET`'s fallback edge `(src_blk, src_idx, 0)` is added to `B_hat(P)` identically to `CLOAD` in `bhat`** — it is a branch point at the `TBL_GET` instruction, the hit path continues in-block and the miss path enters `fallback_blk`, and the two are joined by the max rule; the miss token itself adds no charge class. The reserve/charge/refund verbs of §3.3 are inherited unchanged: no second budget, surrogate, or accumulator is introduced. The `QO-14` domination question stays where Layer-0 calibration left it: `U` orders declared work but does not by itself dominate wall time; the study's ns/cycles/SHA/allocation surface is diagnostic evidence for a future U calibration, not a substitute for one.

### 7.6 Declared Extension Fixture Surface (`C1`–`C6`, Share 2)

Six **hand-derived** fixtures are declared here for implementation in Share 2 (`src/qnir/` and `src/qnir-py/`) under the same test-only discipline as `F27`/`F6`: they are **not conforming golden vectors**, contribute nothing to the 84-vector declared seed, and require **no edit to `docs/qnir_goldens.md`**. All use `cap_bnd = 16`, `elem_bnd = 255`, hence `depth_16(16) = 1`; core opcodes charge `4 U`, `ARR_NEW`/`TBL_NEW`/`*_LEN`/`*_ROOT` charge `4 U`, `ARR_GET`/`TBL_GET`/`TBL_AT` charge `8 U`, `ARR_SET`/`TBL_SET` charge `10 U`, and `ARR_BATCH` charges `16 U` at `batch_cnt = 2`. Listing notation is `block:index MNEMONIC operands -> bound value id`; `vN` are static value ids and `aN`/`bN`/`cN` are block-argument ids. `B_hat` is the declared CFG bound including the gateway; `Work(E)` is the exact charged path; `n` counts executed transitions (records), including a fatal rejection record where applicable.

**`C1` — `ARRAY_RRB16` new/set/len and a `BR`-loop fold via `ARR_LEN`/`ARR_GET`.**

```
B0:0  ARR_NEW cap_bnd=16, elem_bnd=255 -> v0
B0:1  CONST imm=5,  bnd INT_POS<=255 -> v1
B0:2  CONST imm=0,  bnd INT_POS<=16  -> v2
B0:3  ARR_SET v0, v2, v1 -> v3              (append at idx 0; len=1)
B0:4  ARR_LEN v3, bnd INT_POS<=16 -> v4      (binds 1)
B0:5  CONST imm=0, bnd INT_POS<=16 -> v5     (idx counter)
B0:6  JMP edge->B1(v3, v5, v4)              (arity 3)
B1:0  CMP a1, a2, rng[-1,1] -> v6
B1:1  BR LT v6, true->B2(a0,a1,a2), false->B3(a0)
B2:0  ARR_GET b0, b1, bnd INT_POS<=255 -> v7
B2:1  CONST imm=1, bnd INT_POS<=16 -> v8
B2:2  ADD b1, v8, bnd INT_POS<=16 -> v9
B2:3  JMP edge->B1(b0, v9, b2)              (back-edge, traversal #1)
B3:0  HALT
```

- Declared `cap_bnd=16`, `elem_bnd=255`, `W_budget=100 U`.
- Hand-derived `B_hat(P) = 20 + 74 = 94 U`; `Work(E) = 94 U`; `n = 16`; terminal outcome `SUCCESS`.
- Fold proof: the header `B1` is entered with `idx=0, len=1`, the `BR` takes `true`, `B2` reads index `0` with `ARR_GET`, increments to `1`, and the single back-edge traversal returns to `B1`; the second header test is `1 < 1 = false`, so `B3` halts. The loop body runs once with **zero** `OP_CALL`/closure dependency.

**`C2` — `TABLE_MBTREE16` new/set/len and a `BR`-loop fold via `TBL_LEN`/`TBL_AT`.**

```
B0:0  TBL_NEW cap_bnd=16, elem_bnd=255 -> v0
B0:1  CONST imm=5, bnd INT_POS<=255 -> v1
B0:2  CONST imm=0, bnd INT_POS<=2^64-1 -> v2   (key 0)
B0:3  TBL_SET v0, v2, v1 -> v3                  (insert; len=1)
B0:4  TBL_LEN v3, bnd INT_POS<=16 -> v4         (binds 1)
B0:5  CONST imm=0, bnd INT_POS<=16 -> v5        (rank)
B0:6  JMP edge->B1(v3, v5, v4)
B1:0  CMP a1, a2, rng[-1,1] -> v6
B1:1  BR LT v6, true->B2(a0,a1,a2), false->B3(a0)
B2:0  TBL_AT b0, b1, bnd INT_POS<=2^64-1, bnd INT_POS<=255 -> v7
B2:1  CONST imm=1, bnd INT_POS<=16 -> v8
B2:2  ADD b1, v8, bnd INT_POS<=16 -> v9
B2:3  JMP edge->B1(b0, v9, b2)                  (back-edge, traversal #1)
B3:0  HALT
```

- Declared `cap_bnd=16`, `elem_bnd=255`, `W_budget=100 U`.
- Hand-derived `B_hat(P) = 20 + 74 = 94 U`; `Work(E) = 94 U`; `n = 16`; terminal outcome `SUCCESS`.
- Fold proof: identical shape to `C1`, with `TBL_AT` binding the rank-0 `(key, val)` tuple and the same single allowed back-edge traversal; the key-order fold needs no closure or call frame.

**`C3` — `TBL_GET` miss fallback and the F25 trip ceiling.**

```
B0:0  TBL_NEW cap_bnd=16, elem_bnd=255 -> v0
B0:1  CONST imm=0, bnd INT_POS<=2^64-1 -> v1
B0:2  TBL_GET v0, v1, fallback_blk=1, bnd INT_POS<=255 -> v2
B0:3  HALT                         (hit path only; not executed on this miss)
B1:0  CONST imm=9, bnd INT_POS<=255 -> v3
B1:1  HALT                         (successful fallback completion)
```

- Declared `cap_bnd=16`, `elem_bnd=255`, `W_budget=50 U`.
- Hand-derived `B_hat(P) = 20 + max(24 miss, 20 hit) = 44 U`; `Work(E) = 44 U`; `n = 5`; terminal outcome `SUCCESS`.
- Miss behavior: the empty table misses at `B0:2`; Tier-O `STATUS_LOOKUP_MISS` is born, the `(B0, 2, 0)` trip-ceiling check permits the one fallback-edge traversal (ceiling 1), `B1` completes successfully and consumes the token; the receipt itemizes it as consumed, and no new token type or rejection is produced.

**`C4` — coalesced `ARR_BATCH` and duplicate rejection (two declared runs).**

```
C4a (accepted):
B0:0  ARR_NEW cap_bnd=16, elem_bnd=255 -> v0
B0:1  CONST imm=5, bnd INT_POS<=255 -> v1
B0:2  CONST imm=0, bnd INT_POS<=16  -> v2
B0:3  CONST imm=7, bnd INT_POS<=255 -> v3
B0:4  CONST imm=1, bnd INT_POS<=16  -> v4
B0:5  TUPLE 2 fields [INT_POS<=16, INT_POS<=255] (v2, v1) -> v5
B0:6  TUPLE 2 fields [INT_POS<=16, INT_POS<=255] (v4, v3) -> v6
B0:7  TUPLE 2 fields [TUPLE, TUPLE] (v5, v6) -> v7
B0:8  ARR_BATCH v0, v7, cnt=2 -> v8
B0:9  HALT

C4b (rejected) — identical to C4a except B0:6 uses (v2, v3),
                 i.e. duplicate index 0 instead of strictly ascending 0,1.
```

- Declared `cap_bnd=16`, `elem_bnd=255`, `W_budget=80 U`.
- `C4a`: `B_hat(P) = 20 + 52 = 72 U`; `Work(E) = 72 U`; `n = 10`; outcome `SUCCESS`; one coalesced commit, bottom-up rehash of the shared ancestor once, `len = 2`.
- `C4b`: `B_hat(P) = 72 U` (same static program); `Work(E) = 68 U`; `n = 9`; outcome `EXPRESSION_TOO_COMPLEX` at `B0:8`, before any version is bound; the static `HALT` on the success path is not executed.

**`C5` — `cap_bnd` and `ARR_GET` bounds rejections.**

```
B0:0  ARR_NEW cap_bnd=16, elem_bnd=255 -> v0
B0:1  CONST imm=5, bnd INT_POS<=255 -> v1
B0:2  CONST imm=0, bnd INT_POS<=16  -> v2
B0:3  ARR_SET v0, v2, v1 -> v3                 (append; len=1)
B0:4  CONST imm=1, bnd INT_POS<=16  -> v4      (idx == len)
B0:5  ARR_GET v3, v4, bnd INT_POS<=255 -> fatal
B0:6  HALT                                    (success path only)
```

- Declared `cap_bnd=16`, `elem_bnd=255`, `W_budget=60 U`.
- Hand-derived `B_hat(P) = 20 + 38 = 58 U` (the static `B0:6 HALT` is on the success path); `Work(E) = 54 U`; `n = 6`; terminal outcome `EXPRESSION_TOO_COMPLEX` at `B0:5` (`idx == len`), itemized with the existing fatal token. A declared `cap_bnd > max_cap = 65536` is additionally rejected statically at envelope validation (not an execution vector), so it has no `B_hat`/`Work`/`n`.

**`C6` — canonical and root equivalence across subtypes.**

```
C6a (array):
B0:0  ARR_NEW cap_bnd=16, elem_bnd=255 -> v0
B0:1  CONST imm=5, bnd INT_POS<=255 -> v1
B0:2  CONST imm=0, bnd INT_POS<=16  -> v2
B0:3  ARR_SET v0, v2, v1 -> v3
B0:4  ARR_ROOT v3 -> v4
B0:5  EMIT cnt(kind)=0, cnt(1), ref v4
B0:6  HALT

C6b (table):
B0:0  TBL_NEW cap_bnd=16, elem_bnd=255 -> v0
B0:1  CONST imm=5, bnd INT_POS<=255 -> v1
B0:2  CONST imm=0, bnd INT_POS<=2^64-1 -> v2
B0:3  TBL_SET v0, v2, v1 -> v3
B0:4  TBL_ROOT v3 -> v4
B0:5  EMIT cnt(kind)=0, cnt(1), ref v4
B0:6  HALT
```

- Declared `cap_bnd=16`, `elem_bnd=255`, `W_budget=60 U` for both.
- Each run: `B_hat(P) = 20 + 34 = 54 U`; `Work(E) = 54 U`; `n = 7`; outcome `SUCCESS`.
- Exact roots. Empty root before the insert, both subtypes: `SHA-256(0x02) = dbc1b4c900ffe48d575b5da5c638040125f65db0fe3e24494b76ea986457d986`, words `(0xdbc1b4c900ffe48d, 0x575b5da5c6380401, 0x25f65db0fe3e2449, 0x4b76ea986457d986)`. After inserting `key = 0`, `val = INT_POS 5` (canonical `val_bytes` = `0000000000000001 0000000000000001 0000000000000005`), the one-member root is the `0x00` leaf itself, `SHA-256(0x00 || 0u64_le || val_bytes) = 3874f4bb0de71f1135773da3d2f9fdf985c3f9862aa5ad6fbb689f7b9127c8d4`, words `(0x3874f4bb0de71f11, 0x35773da3d2f9fdf9, 0x85c3f9862aa5ad6f, 0xbb689f7b9127c8d4)`, **identical for `C6a` and `C6b`**; no `0x20` node is formed at cardinality one. The serialized P2 shapes differ only as declared (ordered sequence versus map) while the `(key, value)` pairs, leaf hash, and root are equal.

The fixture transcripts' fixture blocks must be byte-identical between the two artifacts under the §4.4 read-back discipline; their digests will be published in the Share 2 log. No fixture is a golden, no fixture changes `E`, `n`, the corpus identity, or the 52 published trace-root lines of normal mode.

### 7.7 Acceptance Condition and Non-Discharge Register

Share 1 is **DISCHARGED** when this section is committed: the extension version pair is declared, the five-row contract is filled for both admitted subtypes, the thirteen opcodes and the fifth value tag are closed with their exact §2.6 word grammar, the five binding obligations and the concrete profile bounds/`charge(t)` formulas are fixed, and `C1`–`C6` are hand-derived with exact sequences and numbers before any implementation. The register remains open:

- **Share 2 — artifact/validator share**: **DISCHARGED at v0.3.0-draft.34**. Both implementations accept `qir-enc-3`/`qir-prof-ext-containers-1`, emit the byte-identical `C1`–`C6` fixture block (SHA-256[:16] `2c96b152f38a7d44`), and reproduce every §7.6 expectation exactly; the corpus stays untouched. The verification record is [`docs/logs/qnir/step6-1-container-artifact-share.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/logs/qnir/step6-1-container-artifact-share.md).
- **Remaining Step-6 extensions**: FUTURE — Calls, Saturation, Fork–join, and Road proofs, each with its own owning study and evidence before admission.
- **`Q1` / `Q3`**: `QUEUED` — no long-term multi-tier retention/residency contract is declared here.
- **`Q6`**: `QUEUED` — this section introduces no term include for any unregistered slug; the only term includes used are `boc-policy`, `receipt`, and `computational-consistency`, all already in `docs/qnir.md`/`docs/qnir_semantics.md`.
- **Sealing / promotion**: not claimed. Under computational-consistency, the validity claimed here is internal consistency within the declared extension boundary: §7 is additive to §1–§6, its opcodes are closed and typed, its bindings repeat the Step-6.1 study's rules verbatim in substance, and nothing in it amends a canon file, a committed vector, or a glossary entry.

---

### II.14 QnIR Calls - draft.36.1

# QnIR Calls — The Step-6.2 Call Extension Specification (v0.3.0-draft.36)

This file carries §8 of the QnIR v0.3 working draft, introduced at v0.3.0-draft.35 as **Step 6.2, Share 1** under the committed multi-file convention with global section numbering preserved. The program of record — status, Wave records, repair ladder, and References — lives in [`docs/qnir.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/qnir.md); this companion inherits its DRAFT status and is not promoted to the canon. Like `docs/qnir_containers.md`, this companion is a **new section**, not a moved monolith block: it has no predecessor in the v0.3.0-draft.5 monolith, and the §8 body below is its initial committed content. It is grounded in the measured trade study of [`docs/logs/qnir/step6-2-call-trade-study.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/logs/qnir/step6-2-call-trade-study.md), in `QO-21`/Obj 6 of [`docs/AiReviews/AiReviewQnIRv0.2.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/AiReviewQnIRv0.2.md), and in the BOC policy of `docs/simemp.md` §7; it does not edit any of them.

**Revision record (v0.3.0-draft.36.1 — Axiom 13 implementation-alignment amendment, 2026-12-07).** This additive, documentation-only record clarifies §8.4 in two places: the folded site-stable callee bound at an `OP_CALL` site is `B_callee_body + charge(OP_RET)`, matching §3.3's escrow coverage and every `K1`–`K5` derivation; and the `52/28/24` figures are the standalone trade-study benchmark template, while the canonical `qir-enc-4` fixture `K4` is `44/30/14` under `qir-prof-ext-calls-1`. A clarity note in §8.6 makes `K3`'s §2.6 edge block-argument bindings explicit. No opcode, tag, word sequence, charge, bound, frame rule, token, instruction count, or fixture number changes: `K3`'s `356 / 260 / 51 / 96` and the `--fixture K` block digest `e83189cb00a56497` remain as committed, and the §8 body stays the v0.3.0-draft.36 Share-2 text. No new glossary slug or `term.html` include is introduced, and QnIR remains `[PENDING]`.

---

## 8. Call Extension (Step 6.2 — Extension Share 1)

This section declares the **Step-6.2 Call Extension**: encoding version **`qir-enc-4`** and profile version **`qir-prof-ext-calls-1`**. It is a specification share only; the artifact/validator share that implements tags `30`–`31`, envelope key `9`, and the `--fixture K` surface is **Share 2**, forward of this wave. The extension is admitted to the deferral register under the default-deny closure rule of `docs/qnir.md` §1.1, adjudicated under the BOC policy with the Step-6.2 study as the binding evidence. The retained candidate is **bounded acyclic calls only**: unbounded recursion and implicit stack growth are rejected as findings, not silently admitted.

### 8.1 Core and Container Preservation; the `V.encoding` Dispatch Gap

`qir-enc-4` **strictly extends `qir-enc-3`**. Every frozen core and container surface is byte-unchanged:

| Frozen surface | Status under `qir-enc-4` |
|---|---|
| Core opcodes `1`–`16` and container opcodes `17`–`29` | Unchanged; no opcode is re-tagged, removed, or redefined |
| Value tags `1`–`5` | Unchanged; no sixth value tag is introduced |
| Envelope keys `0`–`8` | Unchanged; key `9` is added only under `qir-enc-4` (§8.2) |
| The 10-component configuration of §2.2 and the 14-field record of §2.6 | Unchanged in component count, field order, domain tags, and widths |
| `qir-enc-2` core-only Intents | Remain valid and byte-identical; key `9` and tags `30`–`31` are illegal there |
| `qir-enc-3` container Intents | Remain valid and byte-identical; key `9` and tags `30`–`31` are illegal there |
| The 84 core vectors plus the `C1`–`C6` container fixtures | Remain valid under their own encoding versions; no envelope, record, receipt, or golden byte is re-versioned |

**Mandatory validator rule (closing the dispatch gap).** The Gate-0 inspection of the committed artifacts showed that `decode_envelope` reads envelope key `2` only as text and stores it as `V.encoding`; extension behavior is selected by CLI fixture mode, not by the envelope. Under `qir-enc-4` this is closed: `decode_envelope` and `dec_insn` MUST inspect `V.encoding` and reject envelope key `9` and opcode tags `30`–`31` whenever `V.encoding` is `qir-enc-2` or `qir-enc-3`; conversely an envelope with key `9` or tags `30`–`31` is admissible only when `V.encoding = qir-enc-4`. A tag outside `1`–`31`, or an envelope key outside `0`–`9` under `qir-enc-4` (`0`–`8` under the earlier versions), is malformed under §2.6's total unknown-field rejection. No new status token is introduced: the closed token vocabulary of §2.5 and the four terminal outcomes remain total over the extension's rejection surfaces.

### 8.2 Envelope Callee Table and the Acyclic Call-Graph Rule

The Intent envelope gains exactly one **closed** key under `qir-enc-4`:

- **Key `9 = callees`**: an ordered array of callee records, each a four-element CBOR array with the exact types **`[callee_id: UInt, arg_bnds_bytes: Bytes, ret_bnds_bytes: Bytes, blocks_bytes: Bytes]`**:
  - `callee_id` a dense word `>= 0`, unique, ordered ascending;
  - `arg_bnds_bytes` carries the canonical §2.6 `bnd` word sequences (the same word grammar key `6` uses) for the callee's typed argument signature, in declared order;
  - `ret_bnds_bytes` carries the canonical §2.6 `bnd` word sequences for the callee's typed return signature, in declared order;
  - `blocks_bytes` carries the §2.6 block-stream byte string in the callee's own static-id space, with length a multiple of 8.

The caller entry remains outside the `callees` array and uses the existing key `6` instruction stream. **Strict topological acyclicity** is a static legality rule: an `OP_CALL` inside callee `i` may only target `callee_id > i`; the caller entry may target any `callee_id >= 0`. A self-call (`callee_id <= i` inside callee `i`), a cycle, an unknown `callee_id`, an arity mismatch against `arg_bnds`, or a return-count/type mismatch against `ret_bnds` makes the Intent statically illegal. There is **no runtime recursion**: F26 retired depth ceilings because no operational nesting measure existed, so finiteness is certified here by the static call graph plus the declared `C_max` bound, not by a runtime depth counter with unbounded growth (Obj 2). The call graph is a DAG; `C_max = 8` bounds the longest admitted chain.

**Callee entry binding and P10 return binding.** `callee.blocks[0]` MUST have block-argument arity exactly equal to `argc`, and `OP_CALL` binds `arg_refs[0..argc]` **positionally** into `callee.blocks[0]`'s argument environment (§2.2 component (2)) inside the callee's fresh frame; an arity mismatch is the static illegality named above. Under P10 (dense static value ids over value-defining instructions in block-then-index scan order), `OP_CALL` defines **at most one** static value id: `retc == 0` defines **0** ids and therefore has no `-> vN` target; `retc == 1` defines **1** id binding the returned value directly; and `retc >= 2` defines **1** id binding a single canonical `TAG_TUPLE` of `retc` fields in declared `ret_bnds` order, whose members are unpacked with the core `FIELD` opcode. This preserves P10's one-id-per-defining-instruction discipline without multi-result renumbering, and it mirrors the container extension's `TBL_AT`/`*_ROOT` tuple convention (§7.3).

### 8.3 The Two Call Opcodes and the Hash-Chained Frame Stack

Two opcode words are added, both using §2.6's uniform trailing `ext` word:

| Tag | Opcode | §2.6 64-bit word sequence |
|---:|---|---|
| `30` | `OP_CALL` | `30, cnt(callee_id), cnt(argc), argc × ref(arg_refs), cnt(retc), retc × bnd(ret_bnds), ext` |
| `31` | `OP_RET` | `31, cnt(retc), retc × ref(ret_refs), ext` |

Explicit §2.6 expansion: **`cnt` = 1 word**, **`ref` = 1 word**, **each `bnd` = variable `1 + (1 + len)` words** (one type-tag word, one count word, then `len` magnitude words under §2.6's INT_POS value grammar), and **`ext` = 1 word**; the opcode tag itself is 1 word. Thus `OP_CALL` occupies `5 + argc + Σ_bnd_words(ret_bnds)` words (tag + `cnt(callee_id)` + `cnt(argc)` + `argc × ref` + `cnt(retc)` + `retc × bnd` + `ext`) and `OP_RET` occupies `3 + retc` words, the same closed word grammar as the core instruction stream.

`OP_CALL` binds the callee's declared return values as fresh value instances in the caller's §2.2 component (3) store. `OP_RET` is the **terminator of a callee exit block**; it binds nothing in the caller beyond the declared returns and settles the sub-budget (§8.4). A `HALT` inside a callee is statically malformed unless a typed fatal rejection seals the execution directly at that transition (§2.5): a callee cannot successful-halt the whole program, because only the caller entry owns the terminal receipt. `OP_CALL` in the caller entry and `OP_RET` in any callee are the only new control surfaces; no call frame, closure value, or continuation object is admitted as a value form.

**Hash-chained frame stack (P2).** The stack is a persistent commitment carried inside the §2.6 canonical configuration encoding P2, never a new configuration component:

- `stack_root_0 = SHA-256(0x02)` is the empty base (the same domain byte the empty-trace constant uses).
- Pushing a frame with serialized bytes `suspended_frame_bytes` yields **`stack_root_{d+1} = SHA-256(0x30 || stack_root_d || suspended_frame_bytes)`** — the `0x30` byte domain-separates the frame chain from the `0x00`/`0x20` leaf/node domains and the `0x01` trace domain.
- At `depth == 0`, existing **P2 Component (2)** remains exactly its canonical `active_args` encoding, so core and container P2 bytes stay **100% invariant**. At `depth > 0`, Component (2) is the two-element array **`[active_args, parent_stack_root]`**, where `parent_stack_root = stack_root_d` and `active_args` is the current top frame's argument environment; the suspended frame bytes are **not** duplicated in live P2 but are retained in the execution's F15 pre-image chain and are reconstructible deterministically. P2 size is therefore `O(F_top)` rather than `O(C · F)`.
- Frame `d` binds its arguments in its own §2.4 instance context: every value is keyed by `(static value id, instance id)`, instance ids are minted in transition order and never reused, so a callee can never alias or overwrite a suspended caller binding. On `OP_RET` the top frame is popped by restoring `parent_stack_root` as the current stack root; the suspended caller frame bytes ride in the retained pre-image, not in the live P2.

`depth <= C_max = 8` is enforced at `OP_CALL` before any effect posts; frame live values `<= F_max = 64` are enforced by the frame's declared bounds; and `C_max · F_max = 512` is the declared memory ceiling for frame storage. Exceeding any of them is the typed `EXPRESSION_TOO_COMPLEX` rejection of §2.5. The trade study measured the cost of this choice directly: Candidate C's P2 grows from 111 B at `C=1` to **5,512 B at `C=8, F=64`**, which is why high-depth calls lose to inlining on P1 hashing even when the callee body is large.

### 8.4 Compositional `B_hat`, Sub-Budget Conservation, Failure and Token Rules

The profile `qir-prof-ext-calls-1` declares **`gateway = 20 U`, `trip_ceiling = 1`, `S_max = 4096`, `C_max = 8`, `F_max = 64` (so `C_max · F_max = 512`), `max_cap = 65536`, and `max_batch = 64`**. Core opcodes keep `4 U`; container opcodes keep their `qir-prof-ext-containers-1` charges under §7.5. The two new charges are **site-stable and positive**:

- `charge(OP_CALL) = 4 + 2 · argc` U
- `charge(OP_RET) = 4 + 2 · retc` U

**Compositional `B_hat`.** Compute `bhat(callee_id)` once per callee in reverse topological order of the key-9 DAG; each callee's own trip-ceiling DP must satisfy `dp_bound(callee) <= S_max` and its state product `|B_callee| · Π_i(ceil_i + 1) <= S_max`. At each `OP_CALL` site in a caller, fold the callee's worst-case interior bound `B_callee_body` as one site-stable charge; the caller's DP therefore needs one state per call site rather than one copy of the callee's CFG per site. Under the Axiom 13 alignment with the §3.3 sub-budget paragraph below, the folded site-stable charge is **`B_callee_body + charge(OP_RET)`** — exactly the amount the escrow must cover before any effect posts, and the value folded at every `K1`–`K5` site (e.g. `4 + 6 = 10 U` in `K1`, `46 + 6 = 52 U` in `K3`). `charge(OP_RET)` is not lost or billed twice: it is posted by the executing `OP_RET` out of that covered sub-budget, and any residue is refunded at settlement. The total DP stays `<= S_max` even when `m >= 5`: inline state product is `4m · 2^(2m)` and refuses at `m = 5` (20,480 > 4096), while compositional states are `Σ dp_states(callee) + #call_sites + caller_states` — 22 states at `m = 6` in the recorded study. `B_hat(P) = B_cfg(P) >= B_sem(P)` and `S_max` are otherwise unchanged; a `None` bound still refuses with `EXPRESSION_TOO_COMPLEX`.

**§3.3 sub-budget settlement.** `OP_CALL` checks that the caller's open admission escrow covers `B_callee_body + charge(OP_RET)` before any effect posts, then allocates a transition-local reserve `r_sub` equal to that covered amount. The callee executes inside `r_sub`; `OP_RET` refunds the unused residue `r_sub − (charged_inside + charge(OP_RET))` back to the caller's escrow. The four §3.3 verbs are inherited without redefinition: reserve, charge, refund, and terminal residue settlement. At every settlement boundary, including the final one, **`reserved = charged + refunded`** exactly; the harness verified this on 270/270 execution rows. Frame escrows are transition-local reserves in the sense of §3.3, not a second ledger and not a second budget.

**Failure propagation.** A typed rejection inside a callee (including a zero divisor or a bound exceedance) is fatal at its own transition: it births `DOMAIN_ERROR` or `EXPRESSION_TOO_COMPLEX`, seals the fatal state in that transition's own record, and prevents any later `OP_RET` or caller `HALT` from re-sealing it (F7). The sub-budget residue is still settled by that final transition, and the outer caller's refund accounting is not corrupted. The `reserved=52, charged=28, refunded=24` figures quoted here are the **standalone trade-study benchmark template** (the `step6-2-call-trade-study.md` / `call_trade_results.json` valuation); the canonical `qir-enc-4` fixture `K4` under `qir-prof-ext-calls-1` is **`reserved=44, charged=30, refunded=14`** (`44 = 30 + 14`), as hand-derived in §8.6 and asserted by both artifacts. The two sets belong to different artifacts — benchmark template versus canonical fixture — and are not a contradiction; no charge or conservation rule differs between them. Unconsumed tokens — Tier-S `STATUS_NEG_EVEN_ROOT` and Tier-O `STATUS_LOOKUP_MISS` — stay in the **global** token pool across `OP_RET`; they are not frame-local. A Tier-S token determines the terminal outcome by the §2.5 earliest-birth rule (`NO_SOLUTION` for an unpromoted `STATUS_NEG_EVEN_ROOT`), while a Tier-O miss carries no verdict and is consumed only by a successful fallback completion. Zero new token types are introduced.

**Memoization rule (`QO-21`).** `CLOAD`-style verified-receipt reuse at an `OP_CALL` site is admitted only when the callee is typed, context-independent, and its receipt is valid at the call site — the amortization condition `QO-21` declares. The reuse key is the content digest of `(callee_id, arg bytes, qir-prof-ext-calls-1 version)`; a hit charges the `CLOAD` path (including its fallback-edge trip ceiling) instead of re-executing the callee body, and the retained receipt is checked under §6.7's complete-artifact rule before reuse. When the callee is context-dependent, the receipt is invalid, or the measured lookup cost is not below re-execution, direct `OP_CALL` execution is used. The study found reuse wins broadly at `m = 8, C = 1` (26–79% below Inline) but dynamic calls still lose at `C = 8` without reuse (+171% at `P = 64, m = 8`); memoization is therefore a declared optimization rule, not an unconditional default.

### 8.5 The Five Binding Obligations

The Step-6 Containers row fixes five rules; the call extension inherits them and adds its frame rule:

1. **Canonical serialization.** callee tables and frame bytes use the §2.6 word grammar and deterministic CBOR; a `(callee_id, arg bytes)` pair has one canonical encoding.
2. **Hash function.** SHA-256, 32 bytes: `0x02` empty/root base, `0x00` leaf, `0x20` pairwise, `0x01` trace nodes, `0x30` suspended frame-stack pre-images (`SHA-256(0x30 || S_d || frame_d)`) — matching P1 and `qir-trace-root-1`.
3. **Persistence.** COW structural persistence with no in-place mutation; a frame push creates a new commitment, and the suspended frame's pre-image is retained per F15.
4. **Cache model.** the `QO-17` tiers (L1d 3.4 ns, L2 4.8 ns, L3 11.2 ns, DRAM 125.0 ns) bound the access path; the 5,512 B P2 at `C=8,F=64` is a DRAM-bound measurement, not a core constant.
5. **Batch / frame rules.** sorted `batch_cnt` behavior is unchanged from §7; frame live values `<= F_max`, depth `<= C_max`, and `C_max · F_max` memory are declared profile ceilings (Obj 2).

### 8.6 Hand-Derived Fixtures `K1`–`K6` (Share 2 `--fixture K`)

The fixtures below are **test-only**, outside the 84-vector declared seed and the `C1`–`C6` container fixture set; they require no edit to `docs/qnir_goldens.md`. Listing notation is `block:index MNEMONIC operands -> bound value id`; `aN` are callee argument ids in their own instance space, `cN` are callee-local ids, `vN` caller ids. `B_hat` is the declared admission surrogate; `Work(E)` is the exact charged path; `n` counts executed transitions including a fatal rejection record where applicable. All amounts are U.

**`K1` — basic `OP_CALL`/`OP_RET` (`argc = 2 → retc = 1`).**

```
B0:0  CONST imm=5, bnd INT_POS<=255 -> v0
B0:1  CONST imm=7, bnd INT_POS<=255 -> v1
B0:2  OP_CALL callee_id=0, argc=2, arg_refs=(v0,v1), retc=1, ret_bnds=(INT_POS<=255) -> v2
B0:3  HALT
C0:0  ADD a0, a1, bnd INT_POS<=255 -> c2
C0:1  OP_RET retc=1, ret_refs=(c2)
```

Declared `C_max=8`, `F_max=64`, `W_budget=60`. Hand-derived `B_hat = 50` (gateway 20 + 2·CONST 8 + CALL 8 + ADD 4 + RET 6 + HALT 4), `Work(E) = 50`, `n = 6`, outcome `SUCCESS`, tokens none. Sub-budget `r_sub = B_callee_body + charge(RET) = 4 + 6 = 10`; RET residue `10 − (4+6) = 0`; ledger `reserved=50, charged=50, refunded=0`.

**`K2` — nested acyclic calls, `depth = 3 <= C_max`; hash chain and SSA isolation.**

```
B0:0  CONST imm=5, bnd INT_POS<=255 -> v0
B0:1  CONST imm=7, bnd INT_POS<=255 -> v1
B0:2  OP_CALL callee_id=0, argc=1, arg_refs=(v1), retc=1, ret_bnds=(INT_POS<=255) -> v2
B0:3  HALT
C0:0  OP_CALL callee_id=1, argc=1, arg_refs=(a0), retc=1, ret_bnds=(INT_POS<=255) -> c0
C0:1  OP_RET retc=1, ret_refs=(c0)
C1:0  OP_CALL callee_id=2, argc=1, arg_refs=(a0), retc=1, ret_bnds=(INT_POS<=255) -> c1
C1:1  OP_RET retc=1, ret_refs=(c1)
C2:0  CONST imm=1, bnd INT_POS<=255 -> c2
C2:1  ADD a0, c2, bnd INT_POS<=255 -> c3
C2:2  OP_RET retc=1, ret_refs=(c3)
```

Declared `W_budget=90`. `B_hat = Work(E) = 76` (gateway 20 + caller CONST 8 + 3·CALL 18 + C2 CONST/ADD 8 + 3·RET 18 + HALT 4), `n = 11`, outcome `SUCCESS`. Frame roots: `S0 = SHA-256(0x02)`, `S1 = SHA-256(0x30 || S0 || frame0)`, `S2 = SHA-256(0x30 || S1 || frame1)`, `S3 = SHA-256(0x30 || S2 || frame2)`; P2 carries only `frame2` plus `parent_stack_root = S2` (1 live value, `<= 64`). Instance ids are monotone across all frames, so `v0/v1`, `c0/c1`, and `c2/c3` never alias; ledger `reserved=76, charged=76, refunded=0`.

**`K3` — `m = 6` sequential calls to a `k = 2`-loop callee; compositional admission.**

```
B0:0  CONST imm=5, bnd INT_POS<=255 -> v0
B0:1  CONST imm=7, bnd INT_POS<=255 -> v1
B0:2  OP_CALL callee_id=0, argc=2, arg_refs=(v0,v1), retc=1, ret_bnds=(INT_POS<=255) -> v2
B0:3  OP_CALL callee_id=0, argc=2, arg_refs=(v0,v1), retc=1, ret_bnds=(INT_POS<=255) -> v3
B0:4  OP_CALL callee_id=0, argc=2, arg_refs=(v0,v1), retc=1, ret_bnds=(INT_POS<=255) -> v4
B0:5  OP_CALL callee_id=0, argc=2, arg_refs=(v0,v1), retc=1, ret_bnds=(INT_POS<=255) -> v5
B0:6  OP_CALL callee_id=0, argc=2, arg_refs=(v0,v1), retc=1, ret_bnds=(INT_POS<=255) -> v6
B0:7  OP_CALL callee_id=0, argc=2, arg_refs=(v0,v1), retc=1, ret_bnds=(INT_POS<=255) -> v7
B0:8  HALT
C0:0  ADD a0, a1, bnd INT_POS<=255 -> c0
C0:1  BR cc=LT ref=c0 true=C0 false=C1          (true edge self-loop = back-edge site 0)
C1:0  ADD c0, c0, bnd INT_POS<=255 -> c1
C1:1  BR cc=LT ref=c1 true=C1 false=C2          (true edge self-loop = back-edge site 1)
C2:0  ADD c1, c1, bnd INT_POS<=255 -> c2
C2:1  JMP C3
C3:0  OP_RET retc=1, ret_refs=(c2)
```

Declared `W_budget=400`. The callee's worst-case interior bound is `B_callee_body = 16 + 16 + 8 + 6 = 46 U` with `dp_states(C0) = 16`. Inline state product `24 · 2^12 = 98,304 > 4096` → **refused**; compositional `B_hat(K3) = 20 + 4 + 4 + 6·(8 + 46) + 4 = 356 U` with caller + callee DP states `1 + 16 = 17 <= 4096` → **admitted**. On the fast non-looping runtime path (`8 + 8 + 8 + 6 = 30 U` per call), `Work(E) = 20 + 8 + 6·(8 + 30) + 4 = 260 U`, `n = 2 + 6·(1 + 7) + 1 = 51`, outcome `SUCCESS`. Ledger `reserved=356, charged=260, refunded=96` (`356 = 260 + 96`), using `charge(OP_CALL) = 4 + 2·2 = 8 U` and `charge(OP_RET) = 4 + 2·1 = 6 U` exactly. The first inline refusal remains `m = 5`.

**Edge block-argument bindings (Axiom 13 clarity note).** Each `BR`/`JMP` edge in the listing above is the §2.6 `edge` form `(blk, arity cnt, arity × ref)`: `C0:1` supplies its target's declared argument values on the true edge to `C0` and on the false edge to `C1`; `C1:1` supplies them on the true edge to `C1` and on the false edge to `C2`; `C2:1 JMP C3` supplies `(c2)` to `C3`'s single argument, which `C3:0 OP_RET` returns. The callee entry `C0` receives its two arguments positionally from the caller's `arg_refs=(v0,v1)` as `a0, a1` under §8.2, and every traversal re-mints fresh instances for its target block's arguments under §2.4. The compact `true=C0` / `false=C1` notation abbreviates these value lists, not their arity; no instruction count, charge, `B_hat`, `Work(E)`, `n`, or `356 / 260 / 51 / 96` ledger figure changes.

**`K4` — inner fatal propagation and sub-budget conservation (two variants).**

```
K4a (DOMAIN_ERROR):
B0:0  CONST imm=0, bnd INT_POS<=255 -> v0
B0:1  OP_CALL callee_id=0, argc=1, arg_refs=(v0), retc=1, ret_bnds=(INT_POS<=255) -> v1
B0:2  HALT
C0:0  DIV a0, a0, bnd INT_POS<=255 -> c0        (a0 = 0: zero divisor, fatal DOMAIN_ERROR)
C0:1  OP_RET retc=1, ret_refs=(c0)
K4b (EXPRESSION_TOO_COMPLEX):
B0:0  CONST imm=1, bnd INT_POS<=255 -> v0
B0:1  OP_CALL callee_id=0, argc=1, arg_refs=(v0), retc=1, ret_bnds=(INT_POS<=255) -> v1
B0:2  HALT
C0:0  CONST imm=256, bnd INT_POS<=255 -> c0     (pre-dispatch bound exceedance, fatal EXPRESSION_TOO_COMPLEX)
C0:1  OP_RET retc=1, ret_refs=(c0)
```

Declared `W_budget=60`. Both variants: `B_hat = 20 + 4 + 6 + (4 + 6) + 4 = 44 U` (gateway + caller CONST + `OP_CALL` at `argc=1` + callee interior `DIV`/`CONST` 4 U + `OP_RET` at `retc=1` 6 U + caller HALT), `Work(E) = 20 + 4 + 6 + 0 = 30 U`, `n = 3`, no `OP_RET` and no caller `HALT` executed; terminal outcome `DOMAIN_ERROR` (tag 4) for `K4a` and `EXPRESSION_TOO_COMPLEX` (tag 3) for `K4b`, sealed at the fatal transition. Ledger `reserved=44, charged=30, refunded=14` (`44 = 30 + 14`) — conservation PASS with the outer caller's escrow intact. Zero new tokens.

**`K5` — token propagation across `OP_RET`.**

```
B0 initial token pool: [STATUS_NEG_EVEN_ROOT]
B0:0  CONST imm=0, bnd INT_POS<=2^64-1 -> v0
B0:1  OP_CALL callee_id=0, argc=1, arg_refs=(v0), retc=0, ret_bnds=()   (no -> target: P10 defines 0 ids)
B0:2  HALT
C0:0  TBL_GET t0, a0, fallback_blk=C1, bnd INT_POS<=255 -> c0   (t0 = declared static empty-table input; a0 = key; hit -> C0:1, miss -> C1)
C0:1  OP_RET retc=0, ret_refs=()
C1:0  CONST imm=9, bnd INT_POS<=255 -> c9
C1:1  JMP C2                  (block id; arity 0, successful fallback completion)
C2:0  OP_RET retc=0, ret_refs=()
```

Declared `W_budget=70`, `cap_bnd=16` (so `TBL_GET` charges `4 + 4·depth_16(16) = 8 U`). `t0` is the invocation's declared static `TABLE_MBTREE16` input (`cap_bnd=16`, `elem_bnd=255`, the ambient static-value precedent of `I3`), not an instruction, so it adds no charge; `a0` is the caller-supplied key `v0 = 0`. The listing declares two `OP_RET` exit blocks (`C0:1` hit exit, `C2:0` fallback exit); the measured miss path executes exactly one, so the declared figures are unchanged. `B_hat = Work(E) = 20 + 4 + 6 + 8 + 4 + 4 + 4 + 4 = 54 U` (gateway + caller CONST + `OP_CALL` at `argc=1` + `TBL_GET` + fallback CONST + JMP + `OP_RET` at `retc=0` 4 U + caller HALT), `n = 7`, outcome `NO_SOLUTION`, tokens: `STATUS_NEG_EVEN_ROOT` outstanding from the initial pool and never consumed; `STATUS_LOOKUP_MISS` born at `C0:0`, consumed only after `C1` completes successfully, and absent from the terminal verdict. No new token types; ledger `reserved=54, charged=54, refunded=0`. With no successful fallback completion the miss token stays outstanding and the outcome is still `NO_SOLUTION` — Tier O never alters the outcome.

**`K6` — static rejections (no execution).**

| Subcase | Declared input | Expected validator verdict |
|---|---|---|
| `K6a` | `OP_CALL callee_id=i` inside callee `i` (self-call), or any cycle `callee_id <= caller_id` | statically illegal — acyclic call-graph violation |
| `K6b` | call chain of length `9 > C_max = 8` | statically illegal — `C_max` exceedance |
| `K6c` | callee frame declaring `> F_max = 64` live values | statically illegal — `F_max` exceedance |
| `K6d` | `V.encoding = qir-enc-2` or `qir-enc-3` with envelope key `9` or opcode tag `30`/`31` | malformed / statically illegal — encoding-version dispatch |

Each: `B_hat = null`, `Work(E) = 0`, `n = 0` (zero inner postings), no terminal receipt beyond the declared refusal. These are validator-side checks; no execution transition is counted.

The fixture transcript's fixture blocks must be byte-identical between the two artifacts under §4.4's read-back discipline; their digests will be published in the Share 2 log. No fixture is a golden, and no fixture changes `E`, `n`, the corpus identity, or the 52 published trace-root lines of normal mode.

### 8.7 Acceptance Condition and Non-Discharge Register

Share 1 is **DISCHARGED** when this section is committed: the extension version pair is declared, preservation and the `V.encoding` dispatch gap are fixed, the key-9 callee table and acyclic rule are closed, the two opcode word grammars and frame commitment are fixed, the profile bounds/charges/compositional surrogate/sub-budget rules are declared, and `K1`–`K6` are hand-derived before implementation. The register remains open:

- **Share 2 — artifact/validator share**: **DISCHARGED at v0.3.0-draft.36**. Both implementations accept `qir-enc-4`/`qir-prof-ext-calls-1`, enforce key-9/tag-30–31 version gating, emit the byte-identical `K1`–`K6` fixture block (SHA-256[:16] `e83189cb00a56497`), and reproduce every §8.6 check exactly. The verification record is [`docs/logs/qnir/step6-2-call-artifact-share.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/logs/qnir/step6-2-call-artifact-share.md).
- **Remaining Step-6 extensions**: FUTURE — Saturation, Fork–join, and Road proofs, each with its own evidence.
- **`Q1` / `Q3`**: `QUEUED` — long-term multi-tier retention/residency remains deferred.
- **`Q6`**: `QUEUED` — this section introduces no term include for any unregistered slug; the only term includes used are `boc-policy`, `receipt`, and `computational-consistency`, all already in `docs/qnir.md`/`docs/qnir_semantics.md`.
- **Sealing / promotion**: not claimed. Under computational-consistency, the validity claimed here is internal consistency within the declared extension boundary: §8 is additive to §1–§7, its call graph is statically acyclic and depth-bounded, its sub-budgets inherit §3.3 exactly, and nothing in it amends a canon file, a committed vector, or a glossary entry.

---

### II.15 QnIR Bootstrap - draft.37

# QnIR Bootstrap — The Step-6.3a Bootstrap Profile Specification (v0.3.0-draft.37)

This file carries **§9** of the QnIR v0.3 working draft, introduced at `v0.3.0-draft.37` as **Step 6.3a, Share 1** under the committed multi-file convention with global section numbering preserved. The program of record — status, Wave records, repair ladder, and References — lives in [`docs/qnir.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/qnir.md); this companion inherits its DRAFT status and is not promoted to the canon. Like `docs/qnir_containers.md` and `docs/qnir_calls.md`, this companion is a **new section**, not a moved monolith block: it has no predecessor in the v0.3.0-draft.5 monolith, and the §9 body below is its initial committed content.

The section is grounded in the read-only measurement record [`docs/logs/qnir/step6-3-bootstrap-trade-study.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/logs/qnir/step6-3-bootstrap-trade-study.md) and the three Step-6.3 Bootstrap-Profile prerequisites of `docs/qnlang.md` §7.3. No §1–§8 byte, golden vector, fixture, glossary entry, or navigation entry is edited by this share. No `docs/qnir.md` §1.3 pointer is added: the §1.3 register names the five *deferred* families (Calls, Containers, Saturation, Fork–join, Road proofs), whereas this share introduces a new §9 section for three *prerequisite* operations; the Step-6.1/6.2 pointers were inline amendments to existing deferral rows, and there is no corresponding row to amend here. Saturation (`OP_SATURATE`, `QO-28`) remains explicitly deferred to **Step 6.3b** (§9.7).

---

## 9. Bootstrap Profile Extension (Step 6.3a — Extension Share 1)

This section declares the **Step-6.3a Bootstrap Extension**: encoding version **`qir-enc-5`** and profile version **`qir-prof-ext-bootstrap-1`**. It is a specification share only; the artifact/validator share that implements tags `32`–`37` and the `--fixture B` surface is **Share 2**, forward of this wave. The extension is adjudicated under the BOC policy of `docs/simemp.md` §7 with the Step-6.3a study as binding evidence; the retained candidate is **closed, fixed-width, statically bounded** — no general bitwise vector width, no unbounded hash payload, and no saturation construct enters the extension.

### 9.1 Core, Container & Call Preservation; the `V.encoding` Gate

`qir-enc-5` **strictly extends `qir-enc-4`**. Every frozen surface below is byte-unchanged:

| Frozen surface | Status under `qir-enc-5` |
|---|---|
| Core opcodes `1`–`16` | Unchanged; no core opcode is re-tagged, removed, or redefined |
| Container opcodes `17`–`29` and callee-table key `9` | Unchanged |
| Call opcodes `30`–`31` and all §8 frame/sub-budget/token rules | Unchanged |
| Value tags `1`–`5` and the `ARR_ROOT`/`TBL_ROOT` 4-word tuple layout | Unchanged; no sixth value tag is introduced |
| Envelope keys `0`–`9` | Unchanged; no new envelope key is introduced by this share |
| The 10-component configuration of §2.2 and the 14-field record of §2.6 | Unchanged in component count, field order, domain tags, and widths |
| `qir-enc-2` core-only Intents | Remain valid and byte-identical; tags `32`–`37` are illegal there |
| `qir-enc-3` container Intents | Remain valid and byte-identical; tags `32`–`37` are illegal there |
| `qir-enc-4` call Intents | Remain valid and byte-identical; tags `32`–`37` are illegal there |
| The 84 core vectors plus the `C1`–`C6`, `K1`–`K6` fixtures | Remain valid under their own encoding versions; no envelope, record, receipt, or golden byte is re-versioned |

**Mandatory validator rule.** `decode_envelope` and `dec_insn` MUST inspect `V.encoding`: tags `32`–`37` are admissible **only** when `V.encoding = qir-enc-5` and are rejected by `qir-enc-2`, `qir-enc-3`, and `qir-enc-4` as malformed under §2.6's total unknown-field rejection. A tag outside `1`–`37`, or an envelope key outside `0`–`9`, is malformed. **Zero new status tokens and zero new terminal outcomes are introduced**: the closed token vocabulary of §2.5 and the four terminal outcomes remain total over every rejection surface declared below. A rejected instruction posts zero under F14 (`docs/qnir_accounting.md` §3.2/§3.5), and the escrow settlement shape is unchanged.

### 9.2 The Five Bitwise Opcodes (Tags `32`–`36`)

All five use §2.6's uniform trailing `ext` word. `ref` is one word, `bnd` is the canonical `INT_POS` bound sequence (type-tag word, count word, magnitude words), and `tag`, `ext` are one word each. Operand values are exact integers carried over a `w`-bit transport with `w ∈ {8, 16, 32, 64}`; `bnd` MUST be `INT_POS` with `0 <= bnd <= 2^w - 1`.

| Tag | Opcode | A§2.6 64-bit word sequence | Result |
|---:|---|---|---|
| `32` | `BAND` | `32, ref(a), ref(b), bnd(w), ext` | bitwise AND of `a`, `b`, masked to `w` bits |
| `33` | `BOR` | `33, ref(a), ref(b), bnd(w), ext` | bitwise OR of `a`, `b`, masked to `w` bits |
| `34` | `BXOR` | `34, ref(a), ref(b), bnd(w), ext` | bitwise XOR of `a`, `b`, masked to `w` bits |
| `35` | `BSHL` | `35, ref(a), ref(s), bnd(w), ext` | `(a << s) & (2^w - 1)` |
| `36` | `BSHR` | `36, ref(a), ref(s), bnd(w), ext` | logical `a >> s` over `w` bits |

**Pre-dispatch rejection.** Before any effect posts, the validator checks (a) `bnd` is a canonical `INT_POS` whose value is in `1..=2^w-1` for the declared `w` and (b) for `BAND`/`BOR`/`BXOR`, both operand values are non-negative and `< 2^w`; for `BSHL`/`BSHR`, the shift amount `s` satisfies `0 <= s < w` and `a` is non-negative and `< 2^w`. A negative operand, an operand `>= 2^w`, `s >= w`, or an invalid `bnd` births `EXPRESSION_TOO_COMPLEX` fatally at that transition (§2.5); the rejecting transition is counted in `n` but posts **`0 U`** (§3.1), no value instance is bound, and no existing instruction or golden byte is re-versioned. No new token is born. The four choices of `w` are the **closed** width set: `w` outside that set is a static illegality at encode time, not a runtime branch.

### 9.3 `Q_HASH` (Tag `37`)

| Tag | Opcode | A§2.6 64-bit word sequence | Result |
|---:|---|---|---|
| `37` | `Q_HASH` | `37, ref(v), cnt(b_bnd), ext` | 4-word `TUPLE` of the SHA-256 digest of `v`'s canonical §2.6 bytes |

`b_bnd` is a declared immediate carried in one `cnt` word with `1 <= b_bnd <= max_hash_bytes = 65536`. The hash input is the **exact canonical §2.6 encoding bytes** of the referenced value `v` (not its rendered text, not a digest of a digest, and not a header-only comparison). `Q_HASH` computes `SHA-256(canonical_bytes(v))` and binds a 4-element `TUPLE` of 64-bit `INT_POS` big-endian words `(w0, w1, w2, w3)` — the identical layout used by `ARR_ROOT` (tag `22`) and `TBL_ROOT` (tag `29`, §7.3.1), each `w_i` the corresponding 8-byte big-endian digest chunk. The algorithm tag **`sha-256`** is part of the emitted identity (`sha-256:<hex>`); a bare un-tagged digest is not admissible across a gateway under the migration-witnessing rule of `docs/simemp.md` §4.3.

If `canonical_bytes(v).len() > b_bnd`, the operation rejects **pre-dispatch within its own transition** with `EXPRESSION_TOO_COMPLEX`: that transition is counted in `n` but posts **`0 U`** (§3.1), binds no tuple, and leaves the unspent escrow to be refunded at terminal settlement (§3.3). The check uses the declared bound, never a runtime length in a charge formula (F1/F14). Under F6 and `QO-24`, `Q_HASH` is solely an identity/commitment primitive: value equality remains full canonical-encoding comparison with `qir-artifact-cmp-1` collision buckets, never digest comparison.

### 9.4 SCC-Additive `B_hat` Admission

The committed global-product surrogate of §3.4 computes the structural state count as `|B| · Π_i (ceil_i + 1)` over all declared back-edge sites, which overflows the admission gate on graphs the SCC structure can bound finitely. This section replaces that **structural count** with an exact SCC decomposition while preserving the DP semantics:

1. **Tarjan condensation.** Compute strongly connected components over the static block graph in `O(|V| + |E|)`, deterministically by ascending block id. Every declared back-edge lies inside one SCC (its target dominates its source).
2. **Per-SCC trip-ceiling DP.** For component `i`, run the existing exit-aware trip-ceiling DP restricted to that component: each local path is summarized by the maximum charge at each boundary (a `HALT` inside the component, or the component entered by each cross-SCC edge), and each local back-edge consumes its declared `trip` ceiling. A fallback edge leaving the component is charged exactly once — the local summary carries the charge to the boundary and the successor's solved value is added during aggregation.
3. **Condensation-DAG max-path aggregation.** Condensation is acyclic; aggregate the local summaries along the DAG, taking the maximum over reachable exits. The gateway charge is posted once at the front.

**Structural gate (pre-DP, overflow-checked).**

```
Σ_i |SCC_i| · Π_{e ∈ SCC_i} (ceil_e + 1)  <=  S_max = 4096
```

An overflow or a sum above `S_max` refuses before any DP table is allocated; no partial or truncated DP is admitted. The per-component DP and the gate are profile data riding `V`, not core validity limits (Obj 2). **Value identity is preserved**: `B_hat_scc(P) == B_hat_global(P)` on every globally admissible graph — verified on all **51/51** committed core `X` vectors in the Step-6.3a study, and on all admissible synthetic sequential/nested graphs (§9.6 `B4`, `B5`). Where the global product refuses, the SCC form admits with a finite bound and a numerically identical `B_hat` for every path the global DP could have certified. `B_hat(P) >= Work(E)` and `reserved = charged + refunded` (§3.3) are unchanged.

### 9.5 Static Cost Domain (`qir-prof-ext-bootstrap-1`)

The profile declares: `gateway = 20 U`, `trip_ceiling = 1`, `S_max = 4096`, `C_max = 8`, `F_max = 64`, `max_cap = 65536`, `max_batch = 64`, and `max_hash_bytes = 65536`. Core opcodes keep their §3.2 `4 U` class; container opcodes keep their `qir-prof-ext-containers-1` charges; call opcodes keep their `qir-prof-ext-calls-1` charges. The new charges are site-stable, positive, and functions of declared data only:

- **Tags `32`–`36` (bitwise): `4 U` each.** This preserves the core minimum positive base of `docs/qnir_accounting.md` §3.2 while replacing a measured `388`–`418 U` + `24,576 B` arithmetic emulation with a `64 B` (or `72 B` for an immediate-shift candidate) native form — a ~100× work reduction on the recorded host. No operand value or runtime width enters the charge; the declared `w` selects admissibility, not price.
- **Tag `37` (`Q_HASH`): `160 + 130 * ceil(b_bnd / 64)` U.** Calibrated under F14 from the Step-6.3a measurements (`182/329/448/717/1211/2210 U` at `b_bnd = 32/64/128/256/512/1024`, fit intercept `160.3 U`, slope `129.2 U` per 64-byte block). The argument is the **declared** `b_bnd`, never the runtime byte length; a flat `4 U` hash charge is prohibited as under-billing. The digest's emitted identity is `sha-256:<hex>`.

`W_worst` for BOC Stage 2 is computed from these declared charges, never from the measured nanosecond samples. Portability (`P_gap`) remains UNRESOLVED until a required profile set `R` is declared with single-host-independent evidence (Step-6.3a Stage-2 record).

### 9.6 Hand-Derived Fixtures `B1`–`B6` (Share 2 `--fixture B`)

The fixtures below are **test-only**, outside the 84-vector declared seed and the `C1`–`C6`/`K1`–`K6` sets; they require no edit to `docs/qnir_goldens.md`. Listing notation is `block:index MNEMONIC operands -> bound value id`. `B_hat` is the declared admission surrogate, `Work(E)` the exact charged path, `n` the executed transitions including a fatal rejection transition (a static rejection has `n = 0`). Under §3.1 a fatal rejecting instruction posts **`0 U`**: it is counted in `n` but contributes nothing to `Work(E)`, and the unspent reserve is refunded at terminal settlement, so `reserved = B_hat = charged + refunded` throughout. All amounts are U.

**`B1` — `u64` pack/unpack round-trip with all five bitwise ops.**

```
B0:0  CONST imm=165 (0xA5), bnd INT_POS<=2^64-1 -> v0
B0:1  CONST imm=15  (0x0F), bnd INT_POS<=2^64-1 -> v1
B0:2  CONST imm=4, bnd INT_POS<=64 -> v2
B0:3  BAND v0, v1, w=64 -> v3        (= 0x05)
B0:4  BSHR v0, v2, w=64 -> v4        (= 0x0A)
B0:5  BSHL v4, v2, w=64 -> v5        (= 0xA0)
B0:6  BOR  v5, v3, w=64 -> v6        (= 0xA5, the repacked original)
B0:7  BXOR v6, v0, w=64 -> v7        (= 0x00, round-trip witness)
B0:8  HALT
```

Hand-derived: `B_hat = 56` (gateway 20 + 3×CONST 12 + 5×bitwise 20 + HALT 4), `Work(E) = 56`, `n = 9`, outcome `SUCCESS`, `v6 = 0xA5`, `v7 = 0`, tokens none, `reserved=56, charged=56, refunded=0`.

**`B2` — pre-dispatch bitwise rejections (three cases).**

```
B2a B0:0 CONST imm=1, bnd INT_POS<=2^64-1 -> v0
    B0:1 CONST imm=8, bnd INT_POS<=64 -> v1
    B0:2 BSHL v0, v1, w=8 -> REJECT (s = 8 >= w = 8)
B2b B0:0 CONST imm=256, bnd INT_POS<=2^64-1 -> v0
    B0:1 CONST imm=1, bnd INT_POS<=2^64-1 -> v1
    B0:2 BAND v0, v1, w=8 -> REJECT (256 >= 2^8)
B2c B0:0 CONST imm=1, bnd INT_POS<=2^64-1 -> v0
    B0:1 CONST imm=16, bnd INT_POS<=64 -> v1
    B0:2 BSHR v0, v1, w=16 -> REJECT (s = 16 >= w = 16)
```

Each: `B_hat = 32` (gateway 20 + 2×CONST 8 + bitwise 4), `Work(E) = 28` (the rejecting instruction posts zero), `n = 3`, outcome `EXPRESSION_TOO_COMPLEX`, no value bound, `reserved=32, charged=28, refunded=4`.

**`B3` — `Q_HASH` on canonical `INT_POS 5`, plus exceedance `B3b`.**

```
B3  B0:0 CONST imm=5, bnd INT_POS<=2^64-1 -> v0
    B0:1 Q_HASH v0, b_bnd=64, ext -> v1
    B0:2 HALT
B3b B0:0 CONST imm=5, bnd INT_POS<=2^64-1 -> v0
    B0:1 Q_HASH v0, b_bnd=16, ext -> REJECT (24 bytes > 16)
```

The canonical §2.6 bytes of `INT_POS 5` are the 24 bytes

```
0000000000000001 0000000000000001 0000000000000005
```

with exact SHA-256

```
1fab775418d8ed7a71155cd2d0afb0998718f32b4bd55271eb24daa9bbe20eff
```

bound as the 4-word `TUPLE` of full 64-bit `INT_POS` words `(0x1fab775418d8ed7a, 0x71155cd2d0afb099, 0x8718f32b4bd55271, 0xeb24daa9bbe20eff)`, matching the §7.3.1 `ARR_ROOT`/`TBL_ROOT` layout.

`B3`: `Q_HASH` charge `160 + 130·ceil(64/64) = 290 U`; `B_hat = 318` (20 + CONST 4 + 290 + HALT 4), `Work(E) = 318`, `n = 3` (CONST, `Q_HASH`, HALT), outcome `SUCCESS`, tokens none, `reserved=318, charged=318, refunded=0`.

`B3b`: `B_hat = 318` (the declared bound is unchanged), `Work(E) = 24` (20 + CONST 4; `Q_HASH` posts zero), `n = 2` (CONST, rejecting `Q_HASH`; HALT is never reached), outcome `EXPRESSION_TOO_COMPLEX`, no tuple bound, `reserved=318, charged=24, refunded=294`.

**`B4` — `k = 12` sequential loop sites, `trip = 1`.**

```
B_i (i = 0..10):  CLOAD addr=0 fallback=B_i; JMP B_(i+1)
B_11:             CLOAD addr=0 fallback=B_11; HALT
```

Global product: `|B| · 2^12 = 12 · 4096 = 49152 > 4096` → **refused** before the DP. SCC-additive: `Σ_i |SCC_i| · (1+1)^1 = 12 · 2 = 24 <= 4096` → **admitted**. Hand-derived `B_hat = 164` (gateway 20 + 12 independent loop sites × `[2·CLOAD 4 + (HALT/JMP) 4] = 12×12`), `Work(E) = 116` (hit path: 12×CLOAD 4 + 11×JMP 4 + HALT 4 + gateway 20), `n = 24`, outcome `SUCCESS`, `reserved=164, charged=116, refunded=48`. No vector byte is re-versioned by this admission widening.

**`B5` — nested two-loop SCC parity.**

```
B0:0  CLOAD addr=0 fallback=B1
B0:1  JMP B2
B1:0  CLOAD addr=0 fallback=B1
B1:1  JMP B0
B2:0  HALT
```

Two back-edges in one SCC; global product `3 · 2^2 = 12`, SCC sum `2·2^2 + 1·1 = 9`, both `<= 4096`. Hand-derived `B_hat_scc = B_hat_global = 48` U, `Work(E) = 32` (gateway 20 + CLOAD 4 + JMP 4 + HALT 4), `n = 3`, outcome `SUCCESS`, `reserved=48, charged=32, refunded=16`.

**`B6` — static rejections.**

```
B6a  envelope with tag 32 under qir-enc-4  -> REJECTION_BY_GATEWAY
B6b  BAND with bnd encoding w = 128          -> REJECTION_BY_GATEWAY (w not in closed set)
B6c  Q_HASH with b_bnd = 65537               -> REJECTION_BY_GATEWAY (> max_hash_bytes)
```

Each: `B_hat = null`, `Work(E) = 0`, `n = 0`, no postings, no rejection transition (the escrow never opens), outcome `REJECTION_BY_GATEWAY`, zero value bindings, no new token type — the `K6` static-rejection shape of §8.6.

### 9.7 Acceptance Condition and Non-Discharge Register

Share 1 is **DISCHARGED** when this section is committed: the extension version pair is declared, preservation and the `V.encoding` gate are fixed, the six opcode word grammars and their rejection surfaces are closed, the SCC-additive admission rule with its pre-DP gate is declared with 51/51 parity evidence, the static cost domain is fixed, and `B1`–`B6` are hand-derived before implementation. The register remains open:

- **Share 2 — artifact/validator share (`--fixture B`)**: **DISCHARGED**. Both artifacts accept `qir-enc-5`/`qir-prof-ext-bootstrap-1`, enforce tag `32`–`37` version gating, and reproduce the byte-identical `B1`–`B6` fixture block (1,209 bytes, SHA-256[:16] `b6e8626488aa936a`) and every §9.6 check, including the `B3` digest and the `B4` global-refusal/SCC-admission pair. `cargo test --offline` is 23/23 in `src/qnir/` with no regression in the five existing modes. The verification record is [`docs/logs/qnir/step6-3a-bootstrap-artifact-share.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/logs/qnir/step6-3a-bootstrap-artifact-share.md).
- **Step 6.3b — `OP_SATURATE` / `QO-28` (and the separate fixed-width `SAT_*` family)**: **FUTURE, explicitly deferred, and reopenable**. Per `docs/qexpr.md` §4.6.2 it requires a pinned deterministic rule schedule, `K_max`, `N_max`, `D_max`, a polynomial-time greedy extractor with hash tie-breaking, and a **new versioned artifact** carrying input commitments, schedule, ceilings, extractor generation, the §2.2 hashing-generation tag, and the comparator version. `OP_BYPASS` canonical contraction and fixed-width saturating arithmetic remain separate candidates; this share allocates neither opcode tag `32`–`37` nor any envelope key to saturation.

  The read-only trade study [`docs/logs/qnir/step6-3b-saturation-trade-study.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/logs/qnir/step6-3b-saturation-trade-study.md) (artifact `step6_3b_saturation_results.json`, SHA-256 `d3f23ce579dcbe76bd4538a2bfcb587ee1318467e25df73797c845f23981ccc9`) is recorded as **provisional single-host evidence only**, with **`P_gap = UNRESOLVED`**: no required target profile set `R` was declared and every constant comes from one `x86_64-pc-windows-msvc` host, so BOC issues no final total ordering, allocates no tag, and seals nothing. Under those single-host measurements the retained placements are the Layer-3 `Q(rsi)` workflow transform for `OP_SATURATE` (converged e-graph `<= 7,392 B`, amortized break-even `390`–`2,403` reuses, new Axiom 13 versioned Intents) and `1..=16` macro-lowering for fixed-width `SAT_*` (five core opcodes, `20 U` / `352 B` per clamp sequence, exact `qir-enc-2` arithmetic unchanged). Together they let **`qir-enc-5` stand as the provisional fallback bootstrap floor, with `0` new opcodes or envelope keys allocated now**.

  This is a conditional placement, **not a permanent exclusion**. Under `docs/boc.md` §2.3 (temporal and conditional context: evidence applicability is reassessed against candidate identity, lineage, policy/profile, workload, environment, method, and validity interval; a later evaluation creates a new linked receipt rather than silently rewriting the old one) and **Axiom 13** (a successor is a new immutable versioned artifact, never a mutation), neither `OP_SATURATE` — including a possible `qir-enc-6` VM form — nor native `SAT_*` opcodes are ruled out permanently. Multi-host calibration, new `Alpha`/`Q(rsi)` feedback, or an invalidated assumption can reopen Step 6.3b cleanly through a new linked BOC receipt or invocation; such a reopening MUST NOT mutate `qir-enc-5`, which remains the safe fallback throughout.
- **Remaining Step-6 extensions**: Fork–join and Road proofs, FUTURE with their own evidence.
- **`Q1` / `Q3` / `Q6`**: `QUEUED` / `QUEUED` / `QUEUED`; no term include in this section uses an unregistered slug. The only term includes are `boc-policy`, `computational-consistency`, `licensed-work`, and `receipt`, all already registered in `docs/_data/glossary/`.
- **Sealing / promotion**: not claimed. Under computational-consistency, the validity claimed here is internal consistency within the declared extension boundary: §9 is additive to §1–§8, its bitwise width set and hash byte bound are closed and finite, its admission widening is value-identical on every globally admissible graph, and nothing here amends a canon file, a committed vector, or a glossary entry.

---

### II.16 QnLang Rung-0 - v0.1.0-draft.7 (complete EBNF and tables)

# QnLang — Rung-0 Candidate Specification (High-Level Authoring Language)

| Field | Specification |
|---|---|
| **Document Title** | QnLang — Rung-0 Candidate Specification (High-Level Authoring Language) |
| **Version** | 0.1.0-draft.6 |
| **Last Updated** | 2026-11-28 |
| **Author** | Christophe Duy Quang Nguyen |
| **License** | [Scaling Source License (SSL 1.0)](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |
| **Status** | Candidate Specification — QnLang Rung-0 (Not Promoted; QnLang remains [PENDING]) |

This document materializes the Rung-0 candidate surface language of the Qn universe. It is a **new versioned artifact** under **Axiom 13** and a candidate construct under **Axiom 14**; no prior file is mutated in place. It records the separation demanded by F19: QnLang is a surface language with its own syntax, typing, and compilation relation, not an extension of `src/qnir/`, not a Rust or Python dialect, and not a shadow implementation of the intermediate representation. The program remains `[PENDING]` in `docs/index.md`; this candidate does not promote it.

---

## 1. Epistemic Stance, `F19` Separation & Bootstrap Boundary

### 1.1 Rung-0 stance

Rung-0 is a **minimal, total, human-authorable specification** sufficient to express exact computations with explicit profiles, budgets, and causal state. Its validity claim is internal consistency within declared finite boundaries under computational-consistency — not a theorem, not promoted canon, and not an execution proof.

The language sits **outside Layer 3**. Layer 3 is the Qexpr / CAE-DAG symbolic composition layer; QnLang authors surface terms which the compiler collapses into that layer and then lowers to QnIR. It is a Complexity Degree 2 authoring membrane, not a fourth execution layer. The BOC policy of `docs/simemp.md` §7 governs later selection; none is made here.

### 1.2 F19 separation from `src/qnir/`

F19 bindingly requires: "QnIR is an execution and verification substrate; QnLang is a surface language with its own syntax, typing, and compilation relation." Therefore:

- No QnIR opcode, register schedule, or `qir-enc-4` / `qir-enc-5` byte rule is copied into surface syntax.
- `src/qnir/`, `src/qnir-py/`, and all QnIR artifacts are untouched by Rung-0.
- The only shared commitment is the declared lowering target (`qir-enc-4` or `qir-enc-5`, selected explicitly by `--target`) under the `R11'` simulation obligation.
- A Rust or Python oracle is not a QnLang generation.

### 1.3 Bootstrap boundary and deferred work

| Deferred item | Owner | Rung-0 boundary |
|---|---|---|
| `OP_SATURATE`, `Q(rsi)`, `Qn-SIM`, fixed-width bitwise ops | Step 6.3 | Named as the optimization surface that may later choose linear vs COW and `z_min`; not specified here. |
| Fork–join | Step 6.4 | No parallel construct; receipt order remains sequential. |
| Road proofs | Step 6.5 | No proof-system realization selected. |
| `Q1`–`Q4`, `Q6` | Standing Governance Queue | All `QUEUED`; zero new glossary slugs and zero new term includes here. |
| Final promotion | Loop-3 / BOC | QnLang stays `[PENDING]`. |

The bootstrap boundary is also the hardware boundary: Layer 1 genesis and Layer 0 physical execution are described by their owning documents; QnLang only names declared profiles and budgets.

---

## 2. Core Semantic Model — `CAE-AST`, `QO-24` NameMap, Affine Memory Purity

### 2.1 CAE-AST

The QnLang abstract syntax tree is a **hash-consed, content-addressed expression DAG** (`CAE-AST`) plus a **De-Bruijn control DAG** for bounded structured control. Nodes are immutable and identified by complete canonical bytes, not heap address; hash-consing gives structural sharing and dependencies-determinism gives zero conditional entropy at the commitment boundary. Every node cites its DCC profile, bounds, and causal parent edge under the causal arrow discipline; no implicit default is admitted under the No Implicit Rule.

Control uses De-Bruijn indices: a bound name is an index into the enclosing binder, never a mutable cell. No pointer arithmetic, no `&'a` lifetime, no implicit heap, and no garbage-collection pause exists. Physical realization belongs to the HCA-Collapse Engine and SIMEMP Gateway.

### 2.2 NameMap sidecar (`QO-24`)

Value identity and derivation identity are separated. `NameMap` is an **optional deterministic sidecar** mapping a canonical value digest to human-facing names and provenance annotations; it is not consulted by equality, typing, or evaluation. Two values are equal only by full canonical encoding under minimal-zoom normalization. The sidecar may be emitted as a receipt annotation but never changes a commitment.

### 2.3 Affine memory purity and COW fallback

**Immutable scalars** (`Qm`, `Qleaf`, `rat`, `TermH`) are copyable: they carry no mutable state and can be referenced repeatedly. **Governed containers** (`Q(array)`, `Q(table)`) obey linear ownership across `Q(store)`, `Q(arr_set)`, `Q(batch)`, and `Q(drop)`: every container value is consumed exactly once by its terminal transition. `Q(arr_set)` linearly consumes its source `Q(array)` and returns a fresh array version; it does not mutate in place. `Q(fold)`, `Q(load)`, `Q(arr_len)`, and `Q(arr_get)` take an immutable borrow and do not consume the container. SSA names are **never rebound**; a second mint of the same name is `E_NAMESPACE_COLLISION`, a standing well-formedness invariant enforced ahead of the 14 semantic gates.

Rung-0 default memory discipline is affine: a binding is consumed exactly once unless declared persistent. When structural sharing across versions is needed, the source names an admitted persistent container:

- `Q(array)` → `RRBTree-16` under `qir-enc-3` / `qir-prof-ext-containers-1`;
- `Q(table)` → `MerkleBTree-16` under the same profile;
- the general family is the Q(dataStruc) contract class, whose no-implicit-heap rule is inherited verbatim.

Choosing linear vs COW, and deciding when `z_min` normalization pays for itself, are Step-6.3 `Q(rsi)` obligations; neither is implicit.

### 2.4 Domain substrate

The six orthogonal domains are vertical projections across Layers 1–3: Qm, Qs, Qlog, Qphy, Qchem, and Qbio. All share the CAE-AST carrier, the work unit U, and the receipt discipline of §6.

---

## 3. Operator Hygiene & `Q(0)..Q(9)` Structural Anchors

### 3.1 Zero overload

Rung-0 fixes one meaning per token; a collision is a compile-time diagnostic:

| Token | Rung-0 meaning | Forbidden reading |
|---|---|---|
| `expr -> name` | causal SSA mint: bind an exact value to a fresh name | assignment / mutation / rebinding |
| `:` | strict type and declaration separator (headers, top decls, annotations) | runtime inference |
| `=` | **exact value equality only** (`CMP EQ` in `binary`) | assignment, hash equality, declaration |
| `!=` | exact value inequality | pointer inequality |
| `~=` | hash equality over canonical bytes | value equality without pre-image |
| `cap(N)`, `trip(K)`, `budget(W U)` | declared ceilings/envelopes | automatic growth or elapsed time |
| `[lo..hi]`, `[lo..<hi]` | declared ranges | unspecified endpoint |
| `div_euc`, `mod_euc` | exact Euclidean quotient/remainder | floating division or `rat` |
| `rat` | exact rational node construction | decimal approximation |
| `-Q(k)` | negative literal of a declared digit | unary allocator or flag |

`=` occurs **only** in `binary`. No declaration uses `=`. The canonical zero is Q(0); the canonical multiplicative identity is Q(1). No naked numeral is admitted as a literal.

### 3.2 `Q(0)..Q(9)` anchor table

| Anchor | Rung-0 structural role |
|---|---|
| `Q(0)` | zero / empty / absolute; canonical Q(0) |
| `Q(1)` | unit / multiplicative identity / true |
| `Q(2:cons)` / `Q(2:split)` / `Q(2:chirality)` | pair construction, affine pair elimination, orientation bit |
| `Q(3:cmp)` | exact trivalent comparison (`-1/0/1`) |
| `Q(4:zoom_cmp)` | comparison under minimal-zoom normal form |
| `Q(5:leaf)` | canonical content leaf (`0x00` domain) |
| `Q(6:sym)` | declared symmetry / `Q(bypass)` identity class |
| `Q(7)` | bounded fold anchor |
| `Q(8)` | frame/permutation anchor |
| `Q(9)` | agent/delegation anchor |

The Q(bypass) suite of `Q(6:sym)` is the zero-cost identity surface; Q(reuse) is the declared lookup surface; direct exact compute is the fallback under the two-axis breakeven of `docs/qnPrimitive.md` §1.15/§5.9.

---

## 4. Formal EBNF Grammar — Rung-0 Complete

The grammar is unambiguous and profile-bound. `:=` is the **meta-production** operator and never appears in source programs. `⟨...⟩` marks prose non-terminals; quoted tokens are literals; `[...]` is optional; `{...}` is repetition with a declared ceiling; `|` is alternation. Every bound is a source token, never an inferred default. The only `/` admitted in source is the dimensional ratio inside `unit(...)`; it is never value division. The only `..` admitted is inside `qtype` bounds and `range`.

```ebnf
program          := { header_decl } { top_decl | stmt } ;

header_decl      := "Q(dcc)" ident ";"
                  | "Q(kappa)" ( "dyadic" | "dec" | "fact" ) ";"
                  | "Q(domain)" ( ident | "(" ident { "," ident } ")" ) ";"
                  | "Q(mode)" ( "L0" | "L1" | "L2" | "L3" ) ";"
                  | "Q(use)" ident ":" string "@" "sha-256:" hex64 ";" ;

top_decl         := "Q(type)" ident ":" qtype ";"
                  | "Q(anchor)" ident ":" qprim ":" qtype ";"
                  | "Q(metric)" ident ":" "eta(" sint "," sint "," sint ")" ";"
                  | "Q(blanket)" ident "{" "sense" ":" param_list ";"
                                              "state" ":" param_list ";"
                                              "act" ":" param_list ";" "}" [ ";" ]
                  | "Q(variant)" ident "{" variant_arm { "," variant_arm } "}" [ ";" ]
                  | "Q(pattern)" ident "(" [ param_list ] ")" "->" qtype contract_tag block [ ";" ]
                  | "Q(workflow)" ident "(" [ param_list ] ")" "->" qtype contract_tag block [ ";" ]
                  | "Q(conjecture)" ident "(" [ param_list ] ")" contract_tag block [ ";" ]
                  | "Q(falsify)" ident "(" [ param_list ] ")" contract_tag block [ ";" ]
                  | "Q(experiment)" ident "for" ident contract_tag "{"
                        { "case" ident ":" expr "->" ident ";" } "}" [ ";" ] ;

contract_tag     := "![" contract_item { "," contract_item } "]" ;
contract_item    := "Qs(" ident "," ident ")" | "Qphy(" ident ")" | "Qchem"
                  | "Qbio(" ident ")" | "Qlog"
                  | "budget(" uint "U)"
                  | "leash(" ident ":" uint ident ")"
                  | "metabolic_cap(" ident ")"
                  | "may_emit(" ident { "," ident } ")" ;

param_list       := ident ":" qtype { "," ident ":" qtype } ;
variant_arm      := ident "(" [ param_list ] ")" ;
ident            := letter { letter | digit | "_" } ;
string           := "\"" { letter | digit | "_" | "-" | "." | "/" } "\"" ;   (* quoted module path *)
hex64            := ( digit | "a" | ... | "f" | "A" | ... | "F" ) 64 ;
qualified_ident  := ident { "::" ident } ;        (* alias::name imports *)
uint             := digit { digit } ;
sint             := [ "-" ] uint ;
digit            := "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" ;
bound            := sint ;
letter           := "a" | ... | "z" | "A" | ... | "Z" ;
unit_atom        := "J" | "s" | "kg" | "m" | "K" | "mol" | ident ;
unit_expr        := unit_atom { "/" unit_atom } ;   (* dimensional ratio only *)

qprim            := [ "-" ] "Q(" ( uint | ident ) [ ":" ident ] ")" [ "<unit(" unit_expr ")>" ] ;

qtype            := ident | "u8" | "u16" | "u32" | "u64" | "bool"
                  | "Qm[" bound ".." bound "]"
                  | "Qd[" bound ".." bound "," bound "]"
                  | "Qleaf<" "kappa(" ident ")" "," "z[" bound ".." bound "]"
                       "," "q[" bound ".." bound "]" "," "axis(" ident ")" ">"
                  | "rat[" bound "," bound "]"
                  | "Q(tuple)<" qtype { "," qtype } ">"
                  | "Q(array)<" qtype "," "cap(" uint ")" ">"
                  | "Q(table)<" qtype "," qtype "," "cap(" uint ")" ">"
                  | "Q(blade)<" "axes(" uint ")" "," qtype ">"
                  | "Qphy<" "unit(" unit_expr ")" "," qtype ">"
                  | "sim<" ident "," ident ">"
                  | qtype "![" contract_item { "," contract_item } "]" ;

container_ctor   := "Q(arr_new)<" qtype "," "cap(" uint ")" ">"
                  | "Q(tbl_new)<" qtype "," qtype "," "cap(" uint ")" ">" ;

target_pat       := ident | "(" ident { "," ident } ")" ;
expr_list        := expr { "," expr } ;

primary          := qprim | ident | "(" expr { "," expr } ")"
                  | container_ctor | builtin_call | structured ;

builtin_call     := "Q(metric_dot)" "(" expr "," expr ")"
                  | "Q(reuse)" "(" expr ")"
                  | "Q(store)" "(" expr "," expr ")"
                   | "Q(arr_len)" "(" expr ")"
                   | "Q(arr_get)" "(" expr "," expr ")"
                   | "Q(arr_set)" "(" expr "," expr "," expr ")"
                  | "Q(drop)" "(" expr ")"
                  | "Q(halt_with)" "(" expr ")"
                  | "Q(cut)" "(" expr ")"
                  | "Q(2:cons)" "(" expr "," expr ")"
                  | "Q(2:chirality)" "(" expr ")"
                  | "Q(3:cmp)" "(" expr "," expr ")"
                  | "Q(4:zoom_cmp)" "(" expr "," expr ")"
                  | ( "Q(band)" | "Q(bor)" | "Q(bxor)" | "Q(bshl)" | "Q(bshr)" )
                       "(" expr "," expr ")"        (* fixed-width bootstrap ops *)
                  | "Q(hash)" "(" expr "," qprim ")" (* declared static byte bound *)
                  | "emit" ident ;

structured       := "Q(2:split)" "(" expr ")" "{" "T" "->" block [ ";" ] "F" "->" block [ ";" ] "}"
                  | "Q(match)" "(" expr ")" "{" { ident "->" expr ";" } "}"
                  | "Q(fold)" expr "over" range "init(" expr ")"
                       "as" "(" ident { "," ident } ")" block
                  | "Q(loop)" ( "trip(" uint ")" | "@[" "trip(" uint ")" "]" ) block
                  | "Q(load)" "(" expr "," expr ")" "@[" "trip(" uint ")" "]"
                       "->" target_pat [ "or_else" block ] ;

postfix          := primary { "." ( uint | ident | ident "?" ) | "(" [ expr_list ] ")" } ;
unary            := ( "-" | "~" ) postfix ;
binary           := unary ( "+" | "-" | "*" | "=" | "!=" | "~="
                         | "<" | "<=" | ">" | ">=" | "&&" | "||" ) unary ;
range            := "[" expr ( ".." | "..<" ) expr "]" ;
expr             := binary | range ;

bind             := expr "->" target_pat [ ":" qtype ] ";" ;
stmt             := bind | expr ";" ;
block            := "{" { stmt } [ "->" expr ] "}" ;
```

**Revision record (v0.1.0-draft.2, Axiom 13 — additive §4 reconciliation).** Three proven gaps between the literal §4 EBNF and the §6.4 worked programs are closed here without changing any §6.4 program: (1) `program` now admits top-level `stmt` alongside `top_decl`, matching the bare bindings in every §6.4 example; (2) `top_decl` now includes the `Q(falsify)` production already declared in §5.2, named in the §4 prose, and used by the `Qs + Qlog` example (`Q(conjecture)` and `Q(experiment)` were already present); (3) every braced declaration (`Q(blanket)`, `Q(variant)`, `Q(pattern)`, `Q(workflow)`, `Q(conjecture)`, `Q(falsify)`, `Q(experiment)`) ends in `}` with an optional `[ ";" ]`, so the `Qbio` blanket and the `Qchem`/`Qs + Qlog` variants follow one uniform rule. No semantic, type, or affine rule is relaxed.

No production introduces an implicit value, a pointer, a floating literal, an unbounded repetition, a Unicode multiplication dot, `===`, or a bare `/`. `=` is admitted **only** in `binary`; declarations use `:`. `Q(conjecture)` / `Q(falsify)` / `Q(experiment)` are proof-shaped declarations; they emit receipts under §6 and never change a value without an explicit follow-on binding.

**Revision record (v0.1.0-draft.7, Axiom 13/14 — implementation synchronization).** This additive record aligns the specification with the verified compiler receipts `T86`–`T98` and the current Stage-1 seed; every prior record and table is preserved verbatim. §1.2/§6.1/§7.1 now state the explicit `--target qir-enc-4 | qir-enc-5` lowering surface instead of `qir-enc-4`-only wording. §5.1 records the structural `QType` representation (`T97`); §6.2 records the DCC registry/gate refinements (`T94`/`T96`/`T98`); §7.1 records the implemented `Q(3:cmp)`, `Q(4:zoom_cmp)`, `Q(variant)` constructor and `Q(match)` rows (`T86`–`T89`); §7.2 records the Stage-1 baseline and the `T99` revert post-mortem. No new glossary slug or term include is introduced, no `src/` or `docs/qnir*` change is made, and QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.6, Axiom 13/14 — additive array reads and linear update).** `Q(arr_len)`, `Q(arr_get)`, and `Q(arr_set)` are added as source built-ins, with no change to `Q(store)`, `Q(fold)`, `Q(load)`, `Q(batch)`, `Q(drop)`, `Q(arr_new)`, tuple `.0`/`.1`, `=`, or `Q(2:split)`. `Q(arr_len)`/`Q(arr_get)` are immutable borrows; `Q(arr_set)` linearly consumes its input array and returns a fresh version. The mappings are aligned to `docs/qnir_containers.md` §7.3–§7.5: `ARR_LEN=18`, `ARR_GET=19`, `ARR_SET=20`, `4 U`, `8 U`, `10 U`. No `Q(arr_batch)`, no byte/string literal sugar, no new glossary slug or term include, no `src/` or `docs/qnir*` change, and QnLang remains `[PENDING]`.

---

## 5. Type System, Built-in Signatures & Six Orthogonal Domains

### 5.1 Type system and `Q(variant)`

A QnLang type is a declared tuple `(domain, tag, bound, unit?, liveness)`; inference is absent. `Q(variant)` declares a closed sum, `Q(match)` eliminates it with exhaustive branches, and `Q(type)` names a structural type. A variant value carries its constructor tag and payload canonical bytes. Token-state transitions are explicit in source. The five-level `C|E|H|N|U` lattice is carried as a declared type attribute.

**[v0.1.0-draft.7] Structural typing (`T97`).** The compiler's type environment is a structural `QType` (`src/qnlangc/src/qtype.rs`), not raw strings: `QType::parse` is total (`Unknown` on unrecognized syntax), alias resolution chases `Q(type)` names with a visited-set cycle guard that terminates deterministically and fails closed (an unresolved cycle stays an `Alias` with no bound), and a `Contract` suffix (`T![...]`) preserves its legacy non-scalar/`None` reading. No inference is introduced; the declared tuple remains authoritative.

### 5.2 Explicit built-in signatures

All built-ins used by §4 or §6 have exactly one declared signature:

| Built-in | Signature | Notes |
|---|---|---|
| `Q(anchor)` | `Q(anchor) a : qprim : qtype;` | Declares a local genesis anchor; no hardcoded genesis (`E_LOCAL_GENESIS_HARDCODE`). |
| `Q(metric)` | `Q(metric) m : eta(s : sint, p : sint, r : sint);` | Declares a metric tensor signature. |
| `Q(metric_dot)` | `(a : Qd[..], b : Qd[..]) -> Qm[..]` | Exact contraction; never `·`. |
| `Q(blanket)` | `Q(blanket) b { sense:P; state:P; act:P };` | Declares a three-phase blanket type. |
| `Q(mode)` | `Q(mode) L0..L3;` | Header declaring the permitted inference mode. |
| `Q(0)<unit(...)>` | `qprim` with unit suffix | Canonical typed zero; `/` inside unit is dimensional ratio. |
| `scale_leaf` | `(x : Qleaf<..>) -> Qleaf<..>` | Rescales leaf at declared zoom. |
| `align` | `(x : Qleaf<..>) -> Qleaf<..>` | Aligns zoom/axis tuple. |
| `zoom` | `(x : Qm[..], z : z_min) -> Qm[..]` | Exact zoom projection. |
| `z_min` | `ident` constant | Minimal-zoom selector. |
| `.exact?` | postfix `(Qm[..]) -> bool` | True iff remainder is `Q(0)`. |
| `modal_as` | `(v : T, m : ident) -> T!m` | Declares a modal view; no domain leak. |
| `Q(arr_new)` | `<T, cap(N)> -> Q(array)<T, cap(N)>` | Linear container constructor. |
| `Q(arr_len)` | `(arr : Q(array)<T, cap(N)>) -> u64` | Immutable borrow; does not consume `arr`; `0 <= len <= N`. |
| `Q(arr_get)` | `(arr : Q(array)<T, cap(N)>, idx : u64) -> T` | Immutable borrow; does not consume `arr`; static `idx >= N` or negative `idx` rejected by Gate 2/5; dynamic `idx >= len` resolves to `EXPRESSION_TOO_COMPLEX`. |
| `Q(arr_set)` | `(arr : Q(array)<T, cap(N)>, idx : u64, v : T) -> Q(array)<T, cap(N)>` | Linear consume of `arr`, returning a fresh version; overwrite `0 <= idx < len`, or contiguous append `idx == len && len < N`; `idx > len` or `idx >= N`, negative `idx`, or out-of-bounds value resolves to `EXPRESSION_TOO_COMPLEX`; static violations rejected by Gate 2/5. |
| `Q(tbl_new)` | `<K, V, cap(N)> -> Q(table)<K, V, cap(N)>` | Linear table constructor. |
| `Q(halt_with)` | `(r : receipt) -> !` | Terminal exit; requires `may_emit(r)`. |
| `Q(cut)` | `(v : T) -> T` | Declared proof/search cut; preserves value. |
| `Q(falsify)` | `Q(falsify) f(params) contract_tag block` | Proof-shaped declaration; requires `may_emit`. |
| `Q(reuse)` | `(v : T) -> T` | Two-axis memoized reuse at declared tier. |
| `may_emit` | `(v : T, tag : ident) -> bool` | Emission authorization under `Φ_status`. |
| `leash` | `(e : Qphy<unit(U),T>, Emax : uint) -> Qphy<unit(U),T>` | Physical dissipation clamp. |
| `metabolic_cap` | `(b : Blanket, cap : uint) -> Blanket` | Qbio metabolic clamp. |
| `Q(band)` / `Q(bor)` / `Q(bxor)` | `(a : u w, b : u w) -> u w`, `w ∈ {8,16,32,64}` | Fixed-width bitwise; both operands must satisfy `0 <= x < 2^w` (`G2`/`G14`). Lowers to `qir-enc-5` tags `32`/`33`/`34`. |
| `Q(bshl)` / `Q(bshr)` | `(a : u w, s : u w) -> u w`, `w ∈ {8,16,32,64}` | Logical shift; `0 <= s < w` (`G2`/`G14`); result masked to `w` bits. Lowers to tags `35`/`36`. |
| `Q(hash)` | `(x : T, b_bnd : Q(k)) -> Q(tuple)<u64, u64, u64, u64>` | Governed SHA-256 over canonical §2.6 bytes; static bound `1 <= b_bnd <= 65536`; F14 charge `160 + 130 * ceil(b_bnd / 64)` U; lowers to tag `37`. |

### 5.3 `Qs`

`Qs` authors intent and epistemic delegation: `Q(blade) <= 16`, `TermH`, the `C|E|H|N|U` lattice, `N` containment, `sim<C, H>`, `Q(agent)`, and the `I/P/S` grounding ladder of Qs History Library. Emission is mediated by `may_emit(...)` and projected through `Φ_status`; the projection is a reporting boundary. The intent carrier is the Intent Contract of `docs/qs.md`.

### 5.4 `Qlog`

`Qlog` contributes `Q(pattern)` (`R_road` segment) and `Q(workflow)` (chained receipt vector), with `Q(mode) L0..L3`. `Q(abduce)`, `Q(anchor)`, `Q(prefetch)` are Rung 1 except where `Q(anchor)` is used as the local genesis built-in above. The two-axis `Q(reuse)` macro-hop is the only admitted Rung-0 compression morphism. The Q(pattern) / Q(workflow) glossary definitions bind these terms.

### 5.5 `Qm`

`Qm` provides exact arithmetic: `Q(kappa)`, `Qleaf`, `zoom`, `.exact?`, `z_min`, `align`, `scale_leaf`, `eta(p,q,s)`, `Q(root)`, `Q(cf)`. zoom z, remainder r, and dimension d are canonical CAE node attributes; Terminal Exactness discharges a remainder of `Q(0)`. `Q(root)` and `Q(cf)` are symbolic generators of `docs/qm.md`.

### 5.6 `Qphy`

`Qphy` declares `Qphy<unit(...), T>` and `Q(0)<unit(...)>` typed quantities, five declared physical anchors, and `leash(...)`. Units are part of the type; `Q(0)<J>` and `Q(0)<s>` are distinct. No wall-clock or unmetered energy source is admitted. The physical anchors are those registered in `docs/qphy.md`; QnLang names them, it does not re-derive them.

### 5.7 `Qchem`

`Qchem` requires `∩ C_Qs = empty`, `S·v = Q(0)` expressed in source as `Q(metric_dot)(S, v) = Q(0)` (zero Unicode dot), explicit `Q(2:chirality)`, and `Q(bypass)` catalysis. A `Q(domain) (Qchem, Qm)` header enforces abiotic isolation mechanically: no `Qs` identifier may appear in a `Qchem` example. Stoichiometry is exact under `Qm`.

### 5.8 `Qbio`

`Qbio` contributes `Q(blanket) { sense; state; act }` and `metabolic_cap`. The blanket partitions observation, internal state, and action; all three are explicit morphisms. `metabolic_cap` is a declared budget ceiling; it forbids implicit growth. Qbio is an orthogonal projection, not a Layer 4.

### 5.9 Cross-domain contracts

`qs_history.md` contributes the `I/P/S` ladder, `Q̂(0)` schema portability, and a wall-clock ban. `qstructures.md` contributes the five-row contract schema; Rung-0 checks **Locality**, **Determinism**, and **Work** against the `QO-17` cache tiers. Footprint is checked through Metric Envelope, exhaustion through metric exhaustion, and all crossings through the SIMEMP constraints. Structural Indirection lets these contracts evolve independently of concrete hardware.

---

## 6. Zero-Concession Compiler (`qnlangc`) & Dual-Channel Diagnostics (`R12'`)

### 6.1 Compiler principle

`qnlangc` admits no concession: every bound, unit, domain, and lifetime is declared. It lowers CAE-AST to `Qexpr` and then to the explicitly selected target `qir-enc-4` or `qir-enc-5`; it never invents a default and never silently drops a receipt. Diagnostic totality is the `R12'` obligation: every rejected program receives both a machine tuple and a human summary. Immutable scalars are copyable; governed containers are linear across `Q(store)` / `Q(batch)` / `Q(drop)`; SSA names are never rebound (`E_NAMESPACE_COLLISION`, enforced ahead of the 14 gates).

### 6.2 Fourteen semantic gates

| # | Gate | Trigger |
|---:|---|---|
| 1 | `E_NO_NAKED_NUM` | A numeral appears outside `Q(k)` / `-Q(k)`. |
| 2 | `E_BOUND_OVERFLOW` | A value or anchor exceeds its declared `qtype` bound; for `Q(arr_get)`/`Q(arr_set)`, also a statically known negative index, static `idx >= N`, or a `Q(arr_set)` value exceeding `elem_bnd`. |
| 3 | `E_POSSIBLE_DIV_ZERO` | A quotient is admitted without a nonzero proof. |
| 4 | `E_UNPROMOTED_ROOT` | A negative even root reaches an exit without `PROMOTE`. |
| 5 | `E_UNPROVED_INDEX` / `E_UNHANDLED_MISS` | An indexed/loaded access lacks a proof or an `or_else` branch, except `Q(arr_get)`/`Q(arr_set)` dynamic indices, which are not rewritten to `Q(load)` miss routing; `Q(arr_get)` adds no `or_else`. For `Q(arr_get)`/`Q(arr_set)`, Gate 5 rejects a statically known negative index or static `idx >= N`, and Gate 5 rejects static `Q(arr_set)` `idx > len` when `len` is known; admitted dynamic out-of-bounds access has QnIR `EXPRESSION_TOO_COMPLEX`. `Q(load)` retains its required `or_else`. |
| 6 | `E_UNBOUNDED_CONTROL` | A loop or fold lacks `trip(K)` / `cap(N)`. |
| 7 | `E_UNCONSERVED_REMAINDER` / `E_UNALIGNED_ZOOM` | Zoom drops or misaligns a remainder. |
| 8 | `E_MODAL_OR_DOMAIN_LEAK` | A value crosses a declared domain or modal view. |
| 9 | `E_UNIT_MISMATCH` | A `Qphy<unit(...)>` operation mixes units. |
| 10 | `E_GROUNDING_VIOLATION` | An `I/P/S` or domain grounding declaration is absent. |
| 11 | `E_LOCAL_GENESIS_HARDCODE` | A genesis constant is used without `Q(anchor)`. |
| 12 | `E_IMPLICIT_WALLCLOCK` | Host time or unmetered energy is referenced. |
| 13 | `E_UNDECLARED_TERMINAL_STATUS` | A terminal exit lacks `may_emit(...)` authorization. |
| 14 | `E_SMAX_OR_BUDGET` | Structural DP states exceed `S_max = 4096` or declared budget is insufficient. |

Plus the standing invariant `E_NAMESPACE_COLLISION`: SSA names are never rebound. A program passing all gates is *admissible*, not proven.

**Bootstrap-profile gate refinements (v0.1.0-draft.4).** Under `--target qir-enc-5`, gate 2 (`E_BOUND_OVERFLOW`) rejects a bitwise operand outside `0..2^w-1` and a `Q(hash)` byte bound outside `1..=65536`; gate 14 (`E_SMAX_OR_BUDGET`) rejects `s >= w` on `Q(bshl)`/`Q(bshr)` and applies the SCC-additive structural count `Σ_i |SCC_i|·(trip+1)^|BE_i| <= 4096` to declared `trip(K)` loops. Under `--target qir-enc-4` the same constructs are rejected as target mismatches; no target is ever inferred from source.

**DCC-profile gate refinements (v0.1.0-draft.7; `T94`/`T96`/`T98`).** The `Q(dcc)` header is closed over the registry of `docs/dcc_profile.md` §3: `d`, `dc`, `dcc0`..`dcc4` are the baseline aliases; `dcc_pure_1` and `dcc_strict_1` are the tight profiles; an unregistered identifier is gate 10 `E_GROUNDING_VIOLATION`. Under a `may_emit = false` profile, `emit`, `Q(halt_with)`, and `![may_emit(...)]` are gate 13 `E_UNDECLARED_TERMINAL_STATUS`. Gate 14 uses the profile's `S_max` (`4096` or `1024`) for `![budget(W U)]`, `trip(K)`, and the declared trip product `∏(trip_i+1)`; it also rejects a longest `OP_CALL` chain above `c_max` or a callee parameter count above `f_max` (the callee count is never a depth bound). Lowering rejects a target encoding above the profile's `enc_max` with `E_TARGET_MISMATCH`. `Q(use)` imports attenuate by the meet `P_eff = P_inner ⊓ P_ctx`; an unclosed meet fails closed (`E_GROUNDING_VIOLATION`) and never escalates to the baseline `d` (see `docs/dcc_profile.md` §3.1/§4).

### 6.3 Dual-channel diagnostics

**Channel A — agent tuple:** `(code, span, term_id, expected, actual, remedy, receipt_ref)`.

**Channel B — `qir-verbalizer-1` NL summary:**

```text
qir-verbalizer-1: <code> at <file>:<line>:<col> — <short>; expected <expected>, got <actual>; remedy <remedy>
```

Both channels are emitted for every diagnostic. The receipt is the shared evidence boundary; the NL summary is a rendering, not a second diagnosis.

### 6.4 Worked reference examples

Each example below is a complete `program` under §4 and satisfies all 14 gates plus the standing namespace invariant.

**Qm** — exact arithmetic, declared bounds, ranges, remainders:

```text
Q(dcc) dcc0;
Q(kappa) dyadic;
Q(domain) Qm;
Q(mode) L0;
Q(type) T : Qm[-255..255];
Q(anchor) zero : Q(0) : T;
Q(metric) met : eta(2,3,5);
Q(1) -> lo : T;
Q(4) -> hi : T;
[lo..hi] -> rng : Qm[-255..255];
-Q(3) -> a : T;
scale_leaf(a) -> sl : T;
align(sl) -> al : T;
zoom(al, z_min) -> v : T;
v.exact? -> exact : bool;
emit receipt;
```

**Qphy** — typed physical quantity with leash:

```text
Q(dcc) dcc1;
Q(kappa) dyadic;
Q(domain) Qphy;
Q(mode) L0;
Q(type) Jt : Qphy<unit(J), Qm[-255..255]>;
Q(anchor) jzero : Q(0)<unit(J)> : Jt;
Q(metric) ph : eta(1,1,1);
Q(0)<unit(J)> -> energy : Jt;
leash(energy, Q(4)) -> leashed : Jt;
may_emit(leashed, receipt) -> authorized : bool;
emit receipt;
```

**Qchem** — abiotic stoichiometry, linear array, metric_dot flux fold:

```text
Q(dcc) dcc2;
Q(kappa) fact;
Q(domain) (Qchem, Qm);
Q(mode) L1;
Q(type) Stoich : Qm[-255..255];
Q(type) Pair : Q(tuple)<Stoich, Stoich>;
Q(anchor) zero : Q(0) : Stoich;
Q(metric) ch : eta(1,1,1);
Q(variant) Species { A(s : Stoich), B(s : Stoich) }
Q(2:cons)(Q(0), Q(1)) -> pa : Pair;
Q(2:cons)(Q(1), Q(0)) -> pb : Pair;
Q(arr_new)<Pair, cap(2)> -> arr : Q(array)<Pair, cap(2)> ![budget(20 U)];
Q(store)(arr, pa) -> arr1 : Q(array)<Pair, cap(2)>;
Q(store)(arr1, pb) -> arr2 : Q(array)<Pair, cap(2)>;
Q(fold) arr2 over [Q(0)..<Q(2)] init(Q(0)) as (acc, i) { -> acc + Q(1) } -> flux : Stoich;
Q(drop)(arr2);
Q(metric_dot)(pa, pb) = zero -> balanced : bool;
emit receipt;
```

**Qbio** — blanket phases and metabolic clamp:

```text
Q(dcc) dcc3;
Q(kappa) dyadic;
Q(domain) Qbio;
Q(mode) L2;
Q(type) BioT : Qm[0..255];
Q(blanket) Blanket {
  sense : x : BioT;
  state : s : BioT;
  act : a : BioT;
}
Q(anchor) bzero : Q(0) : BioT;
Q(metric) bio : eta(1,1,1);
Blanket -> inst : BioT;
metabolic_cap(inst, Q(64)) -> clamped : BioT;
may_emit(clamped, receipt) -> ok : bool;
emit receipt;
```

**Qs + Qlog** — pattern/workflow, table, load miss, modal view, authorized exits:

```text
Q(dcc) dcc4;
Q(kappa) dyadic;
Q(domain) (Qs, Qlog);
Q(mode) L3;
Q(type) KeyT : u64;
Q(type) StepOut : Q(tuple)<bool, u64>;
Q(anchor) kzero : Q(0) : KeyT;
Q(metric) lg : eta(1,1,1);
Q(variant) Step { Hit(o : StepOut), Miss(o : StepOut) }
Q(falsify) bad(k : KeyT) ![Qlog, may_emit(receipt)] {
  Q(halt_with)(receipt);
}
Q(pattern) step(k : KeyT) -> StepOut ![Qlog, budget(64 U)] {
  Q(tbl_new)<KeyT, bool, cap(2)> -> tbl : Q(table)<KeyT, bool, cap(2)> ![budget(20 U)];
  Q(store)(tbl, (k, Q(1))) -> tbl1 : Q(table)<KeyT, bool, cap(2)>;
  Q(load)(tbl1, k) @[trip(1)] -> hit or_else {
    Q(cut)(Q(0));
    -> (Q(0), Q(0))
  } -> out : StepOut;
  Q(drop)(tbl1);
  -> hit
}
Q(workflow) route(k : KeyT) -> StepOut ![Qlog, budget(80 U), may_emit(receipt)] {
  step(k) -> res : StepOut;
  Q(reuse)(res) -> memo : StepOut;
  -> memo
}
modal_as(route, Qlog) -> view : Qlog;
emit receipt;
```

The Terminal Exactness rule is exercised when a remainder is `Q(0)`; the Universal Envelope carries receipt bytes; Derivative Works and scaling threshold governance remain under the SSL, not source syntax.

---

## 7. `R11'` Lowering Overview & Self-Bootstrap Ladder

### 7.1 Lowering overview

`R11'` requires a simulation relation from source to QnIR. Rung-0 expresses it as three deterministic steps, not a proof of a theorem:

1. **CAE-AST normalization** — hash-cons, apply `Q(bypass)` identities bottom-up, sort commutative children, freeze `z_min`.
2. **Domain erasure** — `Qm`/`Qs`/`Qlog`/`Qphy`/`Qchem`/`Qbio` annotations become declared bounds, units, and receipt tags.
3. **Encoding lowering** — normalized DAG flattens to the explicitly selected target (`qir-enc-4` or `qir-enc-5`) with explicit `trip(K)`, `cap(N)`, `budget(W U)`; byte grammar is owned by QnIR companions. `qnlangc --target qir-enc-4|qir-enc-5` is explicit; no target is guessed.

**Closed Rung-0 `R11'` Lowering Table [v0.1.0-draft.4; additive bootstrap rows].** Each row is the one declared mapping for its construct; nothing below is resolved by convention or implementation accident. Stage 0B emits a single entry block (block 0): bounded structured control is flattened into that block with explicit declared ceilings, and the fallback block id of a load is carried as an operand witness. Multi-block CFG synthesis remains a Step-6.3 obligation and is not improvised here. Charges are `qir-prof-ext-calls-1` (§8.4): `gateway = 20 U`; core `4 U`; `ARR_NEW`/`TBL_NEW`/`ARR_LEN`/`*_ROOT` `4 U`; `ARR_GET`/`TBL_GET`/`TBL_AT` `8 U`; `ARR_SET`/`TBL_SET` `10 U`; `*_BATCH` `16 U`; `OP_CALL = 4 + 2·argc`; `OP_RET = 4 + 2·retc`. `B_hat` of a declaration is `gateway + Σ` site charges; at a call site the callee's **interior** bound is folded as one site-stable charge (§8.4), never its gateway twice. A `![budget(W U)]` on a top declaration is checked as `B_hat <= W`; one embedded in a `qtype` constrains only that container site. No budget is silently raised.

| Source construct | Declared `qir-enc-4` / `qir-enc-5` lowering | Charge |
|---|---|---|
| `Q(k)`, `-Q(k)`, `Q(k)<unit(u)>` | `CONST` (tag 1) with `imm` = `INT_POS`/`INT_NEG` magnitude encoding and `bnd` from the declared qtype; the unit is erased into the bound, not an `EXT` payload | 4 U |
| `qprim` into an anchor type | same `CONST`, with the anchor's declared `bnd` | 4 U |
| `[lo..hi]`, `[lo..<hi]` | `TUPLE` (tag 3) of two `CONST` endpoint values with the declared qtype bound; `..<` records the exclusive endpoint as declared (no implicit decrement) | 4 + 2·4 U |
| `.exact?` on `Qm[..]` | `CMP` (tag 10) of the value against canonical zero `Q(0)` with `rng = [0..0]`, result `bnd bool <= 1` | 4 + 4 U |
| `scale_leaf`, `align` | §7.1 normalization identities: fold into the operand's frozen mantissa and `z_min`; no opcode, same SSA ref | 0 U |
| `zoom(al, z_min)` | `CONST` with `imm = ZOOM(N(q), z_qnir)`, `z_qnir = -z_min` (`INT_NEG` for `z_min > 0`, `INT_POS 0` for `z_min = 0`), odd mantissa `N(q)`; canonical zero has `q = 0, z_min = 0` (qm.md §4.3) | 4 U |
| `leash`, `metabolic_cap`, `may_emit`, `modal_as`, `cut`, `drop`, `reuse` | domain-erasure identities (§7.1 step 2): same SSA ref, authorization/affine burn recorded as a receipt witness; no opcode | 0 U |
| `Q(2:cons)(a,b)` | `TUPLE` (tag 3), `cnt = 2`, two field `bnd`s, refs `a, b` | 4 U |
| `Q(metric_dot)(a,b)` | `MUL` (tag 7) with the declared element bound, then the enclosing `=` becomes `CMP` (tag 10) against `Q(0)` with `rng = [-1..1]`, result `bnd bool <= 1` | 4 + 4 U |
| `Q(arr_new)<T,cap(N)>` | tag 17 with `bnd(cap N)`, `bnd(elem bound of T)`, `ext = 0` | 4 U |
| `Q(arr_len)(arr)` | tag `18` `ARR_LEN`, `ref(arr), bnd(len <= N), ext = 0` | 4 U |
| `Q(arr_get)(arr, idx)` | tag `19` `ARR_GET`, `ref(arr), ref(idx), bnd(val <= elem_bnd(T)), ext = 0` | 8 U |
| `Q(arr_set)(arr, idx, v)` | tag `20` `ARR_SET`, `ref(arr), ref(idx), ref(v), ext = 0` | 10 U |
| `Q(tbl_new)<K,V,cap(N)>` | tag 23 with `bnd(cap N)`, `bnd(elem bound of V)`, `ext = 0` | 4 U |
| `Q(store)(arr,v)` | tag 20 `ARR_SET`: ref(container), ref(append index), ref(value); the append index is `CONST i` with `i` the source-order store ordinal for that container | 4 + 10 U |
| `Q(store)(tbl,(k,v))` | tag 27 `TBL_SET`: ref(table), ref(key), ref(value) — the tuple is the declared `(key,value)` pair | 10 U |
| `Q(fold) arr over [lo..<hi] init(e) as (acc,i)` | tag 18 `ARR_LEN`, then `hi-lo` fully unrolled iterations of tag 19 `ARR_GET(arr, CONST idx)` + tag 5 `ADD(acc, val)`; each iteration carries one `CMP` (tag 10) of `idx` against `hi` under `trip(1)` derived from `cap(N)`; result binds `acc` | 4 + n·(8 + 4 + 4) U |
| `Q(load)(tbl,k) @[trip(K)] -> hit or_else B -> out` | tag 25 `TBL_GET`: ref(table), ref(key), `fallback_blk` witness (declared id 1), `bnd(val)`, `ext = 0`; the `or_else` body `B` is emitted in the join continuation; `hit` names the hit-path binding and `out` binds the join result (`hit` on the hit path, `B`'s tail on the miss path); `Q(0)`/`Q(1)` inhabit `bool`/`u64` by the typed-zero rule of §3.2; `K` bounds the miss traversal | 8 U + body |
| `Q(halt_with)(r)` | `EMIT` (tag 15) `kind = 1` (the declared witness kind of X49), `k = 0`, then `HALT` (tag 16); admitted only in the caller entry (§8.3) | 4 + 4 U |
| `emit receipt;` | `EMIT` (tag 15) `kind = 1`, `k = 0`; a single terminal `HALT` (tag 16) closes the entry block | 4 + 4 U |
| `Q(pattern)`, `Q(workflow)`, `Q(falsify)` | one key-9 callee record `[UInt id, Bytes arg_bnds, Bytes ret_bnds, Bytes blocks]`; call sites use `OP_CALL` (tag 30), callee exits `OP_RET` (tag 31), dense ascending acyclic ids | as charged above |
| `Q(band)(a,b)`, `Q(bor)(a,b)`, `Q(bxor)(a,b)` (`qir-enc-5` only) | tags `32`/`33`/`34` with `ref(a)`, `ref(b)`, `bnd(w)` (`w` from the declared `u8`/`u16`/`u32`/`u64` type), `ext` | 4 U |
| `Q(bshl)(a,s)`, `Q(bshr)(a,s)` (`qir-enc-5` only) | tags `35`/`36` with `ref(a)`, `ref(s)`, `bnd(w)`, `ext`; `0 <= s < w` enforced by gate 14; result masked to `w` bits | 4 U |
| `Q(hash)(x, Q(b))` (`qir-enc-5` only) | tag `37` with `ref(x)`, one-word static `b_bnd = b`, `ext`; binds a 4-word `TUPLE` of 64-bit digest words (`§9.3` layout); `1 <= b <= 65536` | `160 + 130·ceil(b/64)` U |
| `Q(loop) trip(K) B` / `Q(loop) @[trip(K)] B` | declared BR/JMP back-edge block with `trip(K)` ceiling; the branch condition is a `CMP` of the loop counter against `K`, the back edge carries the incremented counter, and the exit block binds the tail. Under `qir-enc-5` admission uses the SCC-additive count `Σ|SCC_i|·(K+1)^|BE_i| <= S_max = 4096`; Stage 0 emits the equivalent straight-line `trip(K)` unrolling in block 0 with the same charge and ceiling witness | `K·(body charge + CMP 4 + CONST 4)` U |
| `Q(variant) V { A(a:T), B(b:T) }` / `Q(match)(v) { A -> eA; B -> eB; }` | variant value is a tagged `TUPLE [tag_idx, payload]` (`FIELD` tag 4 reads the tag); match emits one `CONST arm_idx` + `CMP(tag == arm_idx, rng [0..0])` + `MUL(cmp, lowered arm)` per arm and sums the guarded results with `ADD` — exhaustive deterministic dispatch with no implicit fallthrough | `n·(CONST 4 + CMP 4 + MUL 4 + arm) + (n−1)·ADD 4` |

Two §6.4 ambiguities are resolved here explicitly, not by inference:

- **`Qbio`, `Blanket -> inst : BioT`.** A zero-argument `Q(blanket)` instantiation lowers to `CONST` with `imm = Q(0)` and the `bnd` of the blanket's declared field type (`BioT` = `Qm[0..255]`); the blanket name is erased to that bound. The declared `Q(anchor) bzero : Q(0) : BioT` supplies genesis, so no implicit constant is introduced.
- **`Qs + Qlog`, `Q(load)(tbl1,k) @[trip(1)] -> hit or_else { … } -> out : StepOut`.** `hit` is the `TBL_GET` hit binding; `-> out : StepOut` binds the join result; `(Q(0), Q(0))` inhabits `StepOut = Q(tuple)<bool,u64>` through the typed-zero rule of §3.2. The declared `![budget(64 U)]` on `step` and `![budget(80 U)]` on `route` are checked mechanically against compositional `B_hat` (§8.4) by `qnlangc --emit-qir`; a genuine exceedance is reported as `E_SMAX_OR_BUDGET` and the §6.4 annotation is flagged rather than silently raised. No `Q(pattern)`/`Q(workflow)` is admitted above its declared ceiling.

Q(anchor) commitments from `qs_history.md` may be cited as provenance; Existential Invariants reject a lowering that introduces approximate arithmetic, implicit state, or non-deterministic ordering through the SIMEMP Gateway.

**`Q(use)` content-addressed module linking (v0.1.0-draft.5, Axiom 13).** A `Q(use) alias : "<path.qnl>" @ sha-256:<hex64> ;` header links a pure `Library`. 

- **Path.** The file path is relative to the importing `.qnl` file; file bytes MUST match the declared `@ sha-256:<hex64>` exactly, else `E_DIGEST_MISMATCH`. No semver range, no version solving, no silent substitution.
- **Pure `Library`.** The imported module MUST export only `Q(type)`, `Q(anchor)`, `Q(variant)`, `Q(pattern)`, `Q(workflow)`, `Q(falsify)`; it contains **zero top-level `emit`** and zero top-level statements with side effects; else `E_IMPURE_LIBRARY_IMPORT`.
- **Acyclicity.** Imports form a DAG; a cycle is statically rejected `E_CYCLIC_IMPORT`.
- **Domain match.** The imported `Q(domain)` must match the importer's or be a valid sub-domain (e.g. `(Qchem, Qm)` cannot import a module using `Qs`); else `E_MODAL_OR_DOMAIN_LEAK`.
- **Checker + Exposer first.** Every imported module undergoes `Checker` (`G1`–`G14` + `E_NAMESPACE_COLLISION`) and `Exposer` before linking.
- **Namespace.** Imported symbols merge under `<alias>::<name>`; calls resolve as `lib_math::square`.
- **Key-9 callee deduplication.** Functions in imported modules emit into `qir-enc-5` `callees` (key `9`) **once across all callers**; no duplicate callee record is emitted.

**Implemented comparison and variant rows (v0.1.0-draft.7; `T86`–`T89`).** These are the verified lowerings now in `src/qnlangc/src/lower.rs`; they add no spec rule beyond the receipts:
- `Q(3:cmp)(a,b)` and `Q(4:zoom_cmp)(a,b)` lower to a raw `OP_CMP` (tag 10) with `rng = [-1..1]`, `bnd = 1` and output `-1/0/1` (`4 U`), **not** boolean-folded; `Q(4:zoom_cmp)` compares under minimal-zoom normal form `N` (`T86` `t86-q3-cmp-lowering`, `T87` `t87-q4-zoom-cmp-lowering`).
- `Q(variant)` constructors lower to `OP_TUPLE` (`k = 2`) `[CONST arm_idx, payload]`, `arm_idx` = 0-based declaration index: `A`/`A()` -> payload `CONST 0`; `A(e)` -> `e`; `A(e1..ek)` -> nested `OP_TUPLE k=k`; `V::Arm` disambiguates (`T88` `t88-variant-constructors`).
- `Q(match)` dispatches on `FIELD tag` against the `Q(variant)` declaration index (not match order), requires every declared arm exactly once (unknown/duplicate/mixed-variant/missing arm -> `E_LOWERING_AMBIGUOUS`), and keeps the guarded `CMP`/`MUL`/`ADD` sum (`T89` `t89-qmatch-decl-tag-exhaustiveness`).

### 7.2 Self-bootstrap ladder

| Stage | Input | Output | Status |
|---|---|---|---|
| **Stage 0** | Hand-authored Rung-0 source | `Qexpr` CAE-DAG + `qir-enc-4` stream | Specified; no implementation claimed. |
| **Stage 1** | Rung-0 source describing the AST writer | Seed `lexer -> parser -> emit` in `src/qnlangc-stage1/` | **Implemented seed (current baseline)**: single-digit non-negative `Q(0)..Q(9)` envelope lowering under `qir-enc-5` (`283`/`291` bytes), with digest-pinned `types`/`cbor`/`lexer`/`parser`/`emit`. Generalization (multi-digit, `-Q(k)` negation, arithmetic envelopes) and Stage 2 remain open Alpha / post-Alpha work; QnLang stays `[PENDING]`. |
| **Stage 2** | Stage-1 generator | Self-hosted `qnlangc` reproducing Stage-0 bytes | Future; requires Step-6.3 prerequisites. |

The iterative compiler uses `Q(array)` as arena and `Q(variant)` as tagged union; recursion is a trip-bounded worklist under `C_max = 8`.

**Stage-1 `T99` post-mortem (reverted).** A single-digit negation slice (`-Q(k)`, `k ∈ 1..9`) was attempted across `types -> lexer -> parser -> emit`: the lexer can tag a bare `-` distinctly from `->`, the parser can latch a sign bit, and `emit` can mask it off the digit. The end-to-end negative driver failed twice in the unrolled fold with `ARR_LEN` (tag 18) container-liveness `EXPRESSION_TOO_COMPLEX` at `pc=(0,404)`, and all changes were reverted under the 2-try STOP gate. No `-Q(k)` support is claimed; Stage-1 generalization remains open.

### 7.3 Step-6.3 / Bootstrap-Profile prerequisites

1. **Per-site `trip(K)` + SCC-additive `bhat`.**
2. **Fixed-width bitwise operations.**
3. **Governed `Q(hash)`** with profile-bound cost and collision-bucket discipline.

The three prerequisites now have read-only BOC evidence: the Step-6.3a study (`docs/logs/qnir/step6-3-bootstrap-trade-study.md`) priced SCC-additive `bhat`, fixed-width bitwise ops, and governed `Q(hash)`; the Step-6.3b study (`docs/logs/qnir/step6-3b-saturation-trade-study.md`) recorded `qir-enc-5` as the provisional fallback floor with `P_gap = UNRESOLVED` and left `OP_SATURATE`/`SAT_*` open to multi-host re-evaluation (Axiom 13 / `docs/boc.md` §2.3). `qnlangc` lowers the three prerequisites to `qir-enc-5`/`qir-prof-ext-bootstrap-1` under an explicit `--target`; `qir-enc-4` output and the §6.4 programs remain byte-compatible under their own target. Until multi-host evidence seals Stage 1 and Stage 2, they remain design targets. QnLang stays `[PENDING]`.

---

### II.17 DCC Profile Registry - v0.1.0-draft.2

# DCC Profile Registry & Monotonic Attenuation

- **Version:** `v0.1.0-draft.2`
- **Status:** **Candidate Specification — Not Promoted**; QnLang `[PENDING]`, QnIR `[PENDING]`.
- **Date:** 2026-12-07
- **Authority:** `docs/simemp.md` §1 (Dependencies Determinism `H(S_t | D(S_t)) = 0`), §4.3 (DCC = Dependencies, Constraints, Capabilities; structural indirection; telemetry schema), §4.4 (Layer-0 Hardware Telemetry Envelope, two-axis consequentiality), §7 (BOC two-stage); `docs/boc.md` §1.1 (provisional status / Qn artefact precedence), §2 (invocation domain), §7 (Tier-2 metrics, `ImplicitDeps = 0` at sealed gateway); `docs/qnlang.md` §2.1, §4 (`Q(dcc)`, `contract_tag`), §6.2 Gates 1–14, §7.1–§7.3; `docs/qnPrimitive.md` §1.15/§5.9 (`κ_dcc`, `κ_t`, Axiom 13/14).

This page is a **new versioned artifact** under Axiom 13 (versioning creates a new immutable artifact; no in-place mutation of predecessors) and Axiom 14 (unverified candidates are explicitly tagged and cannot cross a SIMEMP gateway or achieve sealed execution without deterministic validation). It is **not** a change to any frozen source, corpus, glossary, or canonical spec. It defines the *shape* of a conformance contract; concrete parser/gate/validator enforcement is scoped to T93/T94 and later tasks.

## Revision Record (v0.1.0-draft.2)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.1 text and every record are preserved verbatim. This amendment documents the implemented fail-closed lattice and the verified `Q(use)` mixed-meet asymmetry (§3.1/§4), and updates the scoped follow-ups to their current candidate-code status (§6): T93, T94, T95, T96 and T98 are implemented in candidate code with `48/48` `src/qnir`, `84/84` `qnir_ref.py`, and `107/107` `src/qnlangc` at `7644923`. Promotion remains `[PENDING]`, and `Q(rsi)` OptCap admission plus runtime calibration remain unpromoted (not exercised). No new glossary slug or term include is introduced.

## 1. Epistemic status, isolation, and frozen-core preservation

- **Candidate only.** No clause below is native or canonical Qn semantics until promoted by the governing Qn policy. `boc.md` §1.1 applies: where a Qn artefact already covers a concern, that artefact remains authoritative; this page contains no conflicting semantics, only a provisional registry/contract surface.
- **Frozen-core preservation (bit-for-bit).** `qir-prof-golden-2` and the `84/84` corpus, K/C/B/F27/F6 blocks and digests are unchanged: `E = 5a438424...15da`, trace `369ada2b...5866`, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`. `qir-prof-golden-2` declares `gateway = 20 U`, `charge[1..16] = 4 U`, `trip_ceiling = 1`, `s_max = 4096`, `c_max = 8`, `f_max = 64`, under encoding `qir-enc-2`. `c_max`/`f_max` are the declared call-extension ceilings registered alongside the core profile record; they do not modify the frozen core bytes.
- **F19 isolation.** This spec lives at `docs/dcc_profile.md`; no `src/*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/qnlang.md`, `docs/qnPrimitive.md`, `docs/simemp.md`, `docs/boc.md`, `docs/_data/glossary`, or `docs/index.md` is edited. No new glossary slug or `term` tag is introduced (plain Markdown/backticks only).
- **Uncalibrated profiles** are marked `calibrated = false` and **may not claim** `reuse`/`bypass` lookup-advantage admission (Axiom 14; `simemp.md` §4.3/§4.4).

## 2. Canonical DCC Profile Record `P`

A profile is an immutable, content-addressed record with exactly these fields. All values are declared, never inferred; absent optional values are `unset` and **must not** be defaulted.

| field | type | declaration rule |
|---|---|---|
| `profile_id` | string | Closed-registry key; stable, lowercase hyphenated `qir-prof-*`. |
| **`dependencies`** | set of `{alias, path, sha-256}` | Explicit `Q(use)` content commitments (T44 `E_DIGEST_MISMATCH`), `deps` count and declared dependency projection `Π_D`. At a sealed SIMEMP gateway `ImplicitDeps = 0` (Tier-1 `I_Id`/`I_Sec`); any nonzero value is pre-gateway synthesis/repair only. |
| **`capabilities`** | record | `enc_max ∈ {qir-enc-2, qir-enc-3, qir-enc-4, qir-enc-5}`; `may_emit : bool`; `domains ⊆ {Qm, Qs, Qlog, Qphy, Qchem, Qbio}` with `Qchem ∩ {Qs} = ∅`; `opt_cap ⊆ {linear, cow, z_min, reuse, bypass}` (Step-6.3 `Q(rsi)` optimization rights). |
| **`constraints`** | record | `gateway ≥ 20 U`; `s_max ∈ 1..=4096`; `trip_ceiling ∈ 1..=4096`; `c_max ∈ 1..=8`; `f_max ∈ 1..=64`; optional `work_budget`, `leash_max`, `metabolic_cap` — each finite, declared in `U` or a declared unit, never a runtime sample. |
| **`telemetry_schema`** | record | `calibrated : bool`; `(α_compute, β_bus)` worst-case per-unit energy coefficients; `τ_t = {τ_reg, τ_L1, τ_L2, τ_L3, τ_DRAM, τ_storage, τ_remote}` cycles against a declared reference clock; `(κ_dcc, κ_t) ∈ [1, 64]` (recommended presets `2`, `4`). When `calibrated = false`, `α_compute`, `β_bus`, `τ_t` are conservative static bounds and no advantage claim is admitted. |

`U` is the platform-invariant logical work quantum (`simemp.md` §4.4); telemetry never feeds back into logical budgets, preserving `H(S_t | D(S_t)) = 0`.

## 3. Closed profile registry

The registry is **closed**: a `profile_id` not listed here is unregistered and must be rejected. Entries marked *frozen* are protected by Axiom 13; entries marked *additive* are new candidates in this spec.

| `profile_id` | status | `enc_max` | `may_emit` | `domains` | `opt_cap` | ceilings |
|---|---|---|---|---|---|---|
| `qir-prof-golden-2` | frozen | `qir-enc-2` | `true` (corpus EMIT) | `{Qm}` | `{}` | `gateway=20`, `charge[1..16]=4`, `trip_ceiling=1`, `s_max=4096`, `c_max=8`, `f_max=64` |
| `qir-prof-ext-containers-1` | frozen | `qir-enc-3` | inherited | `{Qm}` | `{cow, z_min}` | `cap_bnd`/`elem_bnd`, `depth_16(cap_bnd)` charges; core ceilings unchanged |
| `qir-prof-ext-calls-1` | frozen | `qir-enc-4` | inherited | `{Qm}` | `{}` | `c_max=8`, `f_max=64`, `c_max×f_max=512`, core ceilings unchanged |
| `qir-prof-ext-bootstrap-1` | frozen | `qir-enc-5` | inherited | `{Qm}` | `{}` | SCC-additive `B_hat`, fixed-width bitwise, governed `Q(hash)`; core ceilings unchanged |
| `qir-prof-pure-1` | additive candidate | `qir-enc-5` | `false` | `{Qm}` | `{}` | `s_max=1024`, `trip_ceiling=1`, `c_max=4`, `f_max=32`, `gateway=20` |
| `qir-prof-strict-1` | additive candidate | `qir-enc-4` | `true` | `{Qm}` | `{}` | `s_max=1024`, `trip_ceiling=1`, `c_max=4`, `f_max=32`, `gateway=20` |
| `qir-prof-pure-strict-1` | additive candidate | `qir-enc-4` | `false` | `{Qm}` | `{}` | `s_max=1024`, `trip_ceiling=1`, `c_max=4`, `f_max=32`, `gateway=20` |

**Meet closure (T95).** The four profiles `{baseline, qir-prof-pure-1, qir-prof-strict-1, qir-prof-pure-strict-1}` are closed under `⊓`: `baseline ⊓ X = X`; `pure-1 ⊓ strict-1 = pure-strict-1` (the fieldwise meet takes `enc_max=min(5,4)=4`, `may_emit=false ∧ true=false`, and the equal tight ceilings); `pure-1 ⊓ pure-strict-1 = pure-strict-1`; `strict-1 ⊓ pure-strict-1 = pure-strict-1`. This closes the DCC meet-semilattice over the declared candidate profiles so any composition of them resolves to a registered member.

`T93` looks a profile up by `V.prof` (envelope key 3) and must resolve it to exactly one record above; unknown IDs are `REJECTION_BY_GATEWAY`. `qir-prof-golden-2` must remain the default for the frozen corpus so `84/84` and all fixtures stay byte-identical.

### 3.1 Backward-compatible `Q(dcc) <ident>;` surface mapping (`T94` grammar/registry pass)

Existing identifiers are **preserved verbatim**; new ones are additive:

| `Q(dcc) <ident>;` | mapped `profile_id` (target-dependent) |
|---|---|
| `d`, `dc`, `dcc0`, `dcc1`, `dcc2`, `dcc3`, `dcc4` | `--target qir-enc-4` → `qir-prof-ext-calls-1`; `--target qir-enc-5` → `qir-prof-ext-bootstrap-1` (target baseline, preserving all current fixtures/tests byte-for-byte) |
| `dcc_pure_1` | `qir-prof-pure-1` |
| `dcc_strict_1` | `qir-prof-strict-1` |
| `dcc_pure_strict_1` | `qir-prof-pure-strict-1` |

Any other `Q(dcc) <ident>;` is **unregistered** and must be rejected at Gate 10 with `E_GROUNDING_VIOLATION` (`docs/qnlang.md` §6.2 row 10), ending today's silent parse-and-discard. This mapping changes no `.qnl` fixture: every existing identifier already maps to the profile its target emits.

**Fail-closed resolution (`T96`, implemented in candidate code).** `canonical_ident` and `qnir_name` are total over the four closed lattice states `{baseline, qir-prof-pure-1, qir-prof-strict-1, qir-prof-pure-strict-1}` and yield **no** identifier for any other combination. An unclosed meet (for example `baseline ⊓ pure`, whose ceilings are tight but whose `enc_max` is `5` and `may_emit` is `true`) fails closed with `E_GROUNDING_VIOLATION`; it is never rounded to the baseline `d`, and it never escalates `may_emit` or `enc_max`. `T98` added the fixture coverage: a CLI `--check`/`--emit-qir` on an unregistered identifier rejects with no envelope written, and the module loader rejects the unclosed meet.

## 4. Monotonic attenuation meet: `P_eff = P_inner ⊓ P_ctx`

Composing a Qn in a context (`Q(use)`, `Q(pattern)`, `Q(workflow)`, `modal_as`) derives a **new immutable** effective profile `(Qn, P_eff)`. `P_inner` is **never mutated in place**; the derivation is a fresh artifact under Axiom 13. `⊓` is the lattice meet over declared profile records, applied fieldwise:

- `Deps(P_eff) = Deps(P_inner) ∪ Deps(P_ctx)` (union: a composed program inherits all commitments; `ImplicitDeps = 0` at the sealed gateway still requires every used dependency declared).
- `enc_max(P_eff) = min(enc_max(P_inner), enc_max(P_ctx))`.
- `may_emit(P_eff) = may_emit(P_inner) ∧ may_emit(P_ctx)`; a pure `Library` import (`Q(use)` with zero top-level `emit`) forces `may_emit(P_ctx) = false`.
- `domains(P_eff) = domains(P_inner) ∩ domains(P_ctx)`; `Qchem ∩ {Qs} = ∅` is preserved.
- `opt_cap(P_eff) = opt_cap(P_inner) ∩ opt_cap(P_ctx)`.
- `s_max`, `trip_ceiling`, `c_max`, `f_max`, `work_budget`, `leash_max`, `metabolic_cap`: `min` of declared ceilings (unset on either side remains unset; explicit `unset` never defaults upward).
- `gateway`, `κ_dcc`, `κ_t`: `max` of declared values (gateway charge is additive at the boundary; margins must not be weakened by composition).
- `calibrated(P_eff) = calibrated(P_inner) ∧ calibrated(P_ctx)`; `false` forbids `reuse`/`bypass` advantage claims.

### 4.1 Static / gateway rejection

- If any operation in `Qn` requires `enc > enc_max(P_eff)`, `may_emit = true` while `P_eff.may_emit = false`, a domain not in `domains(P_eff)`, or `opt_cap` not in `opt_cap(P_eff)`, the composition is **rejected statically** before lowering: `E_MODAL_OR_DOMAIN_LEAK` (domain/modal), `E_UNDECLARED_TERMINAL_STATUS` (emission), or `E_LOWERING_AMBIGUOUS`/target mismatch (encoding/opt-cap).
- If any declared ceiling in `Qn` exceeds the corresponding `min` in `P_eff`, reject with `E_SMAX_OR_BUDGET` (Gate 14); an unregistered/unknown `P_ctx` is `E_GROUNDING_VIOLATION` (Gate 10).
- At a sealed SIMEMP gateway, any discoverable undeclared dependency yields `ImplicitDeps > 0`; under `boc.md` §7 that is a Tier-1 `I_Id`/`I_Sec` failure → terminal status `REJECTION_BY_GATEWAY`, never a Tier-2 ranking burden. Tier-1 evidence uses `PASS`/`FAIL`/`UNRESOLVED`; `UNRESOLVED` that could change admission prevents a definitive `NO_ADMISSIBLE_CANDIDATE`.

**Verified `Q(use)` mixed-meet asymmetry (`T96`/`T98` fixtures).** A pure library import never disables the importing root's `may_emit`: `dcc_pure_1 ⊓ dcc_strict_1` resolves to `dcc_pure_strict_1` (the pure root wins the emission capability while the meet takes the minimum `enc_max`/`s_max`/`c_max`/`f_max`), whereas `dcc_strict_1 ⊓ dcc_pure_1` resolves to `dcc_strict_1` (the strict root keeps `may_emit = true`, so its own `emit` remains authorized). A `dcc_pure_1` library that itself declares `![may_emit(...)]` is rejected by its own gates as `E_UNDECLARED_TERMINAL_STATUS`. This is the root-`may_emit` rule of §4, not an escalation.

## 5. `contract_tag` binding & Step-6.3 `Q(rsi)` boundary

`contract_tag := "![" contract_item { "," contract_item } "]"` (`docs/qnlang.md` §4). Each item binds into `P_ctx`; nothing is silently dropped:

| contract item | bound field in `P_ctx` |
|---|---|
| `Qs(a, b)` | `domains += {Qs}`; dependency/capability contract for the step's symbolic domain |
| `Qphy(unit)` | `domains += {Qphy}`; unit identity for Gate 9 (`E_UNIT_MISMATCH`) |
| `Qchem` | `domains += {Qchem}`; abiotic isolation: `Qs ∉ domains` |
| `Qbio(x)` | `domains += {Qbio}` |
| `Qlog` | `domains += {Qlog}`; requires `may_emit(...)` (Gates 10/13) |
| `budget(W U)` | `work_budget = min(work_budget, W)`; finite, Gate 14 `≤ 4096 U` |
| `leash(x : N u)` | `leash_max = N` (thermal/power leash at Layer-0 boundary; telemetry, never a logical budget) |
| `metabolic_cap(x)` | `metabolic_cap` from declared node envelope |
| `may_emit(id, ...)` | `may_emit = true` for the named terminal receipt ids; otherwise `false` |

**`Q(rsi)` admissibility (Step-6.3 OptCap boundary).** A candidate implementation `c` is admissible **only if all** of:

1. `strategy(c) ∈ opt_cap(P_eff)`;
2. `calibrated(P_eff) = true` **when** `strategy(c) ∈ {reuse, bypass}` (Axiom 14: an uncalibrated profile may not claim lookup advantage; `κ_dcc`/`κ_t` and `τ_t` must come from a Historical Calibration Benchmark receipt);
3. `ImplicitDeps(c) = 0` at the sealed gateway;
4. `ΔW_worst(c) <= work_budget(P_eff)` under `boc.md` §7 (`ΔW_worst` is a declared worst-case bound in `U`, not a runtime sample).

Otherwise the candidate is discarded at Tier 1 (`REJECTION_BY_GATEWAY`) or, where admissible but not selected, ranked by `LexKey(c) = (ImplicitDeps(c), perm_π(ΔW_worst(c), M_coupling(c), P_gap(c)))`. The two-axis reuse predicate of `qnPrimitive.md` §1.15/§5.9 remains the governing advantage declaration: `Admit(Q(reuse)) ⟺ (ΔW_compute > κ_dcc·(τ_U[tier(h)] + ε_U)) ∧ (Δt_compute_bound > κ_t·(τ_t[tier(h)] + ε_t))`, with undeclared quantities forcing the safe Direct-Compute fallback.

## 6. Scoped follow-ups

**Implemented in candidate code (not promoted; `[PENDING]`):**
- **T93:** registry lookup by `V.prof`; `qir-prof-golden-2` default; unknown IDs reject as `REJECTION_BY_GATEWAY` (`src/qnir` `48/48`; `qnir_ref.py` `84/84`).
- **T94:** `Q(dcc) <ident>;` registry mapping, Gate 10 rejection of unregistered identifiers, `Q(dcc)`-selected key-3 `V.prof`, and the `may_emit`/`s_max`/`c_max`/`f_max` gates.
- **T95:** `qir-prof-pure-strict-1` meet closure.
- **T96:** fail-closed `canonical_ident`/`qnir_name` with no `d` fallback.
- **T98:** fail-closed fixture coverage (`src/qnlangc` `107/107` at `7644923`).

**Still open / unpromoted:**
- `contract_tag` → `P_ctx` binding is declared here and gate-checked in part (`may_emit`, `budget`), but `leash`/`metabolic_cap` remain pass-through in lowering.
- `Q(rsi)` OptCap admission and runtime calibration remain **unpromoted and not exercised**: no committed vector drives `opt_cap` or a calibrated `reuse`/`bypass` advantage.
- Promotion of this candidate to native Qn semantics remains `[PENDING]` under `boc.md` §1.1.
- No `src/*` change is made here; `84/84`, K/C/B/F27/F6, `41/41` (`src/qnir`), and `91/91` (`src/qnlangc`) remain the verified baseline `1f28e11`.


### II.18 Resumed companions (structured summaries, exact invariants)

- **`q0_q1.md`** -- Q(0) genesis and Q(1) calibration with declared entropy health tests; no new norm is introduced here.
- **`q2_q9.md`** -- single-digit DCC anchors and parity partitions; the nine frozen construct families of QnIR inherit these anchors.
- **`qnir.md`** -- program of record: status, the full wave record, the frozen core (sections 1.1-1.5), the forward map (section 5), and the document map. Current version 0.3.0-draft.36.1; the T103 alignment wave adds the Step-6.3a companion and T85-T95 parity record while preserving all prior wave records.
- **`qnir_conformance.md`** -- section 4 oracle specification: the five agreement points, golden-first discipline, and the four Intent-rejection classes.
- **`qnir_commitments.md`** -- section 6 lineage `(corpus A, implementation A, V, E, n)`, `qir-trace-root-1`, and `qir-artifact-cmp-1` collision quarantine.
- **`qnir_goldens.md`** -- the frozen 84-vector corpus. Verified identity: corpus digest `246bc01c...bcc1d92` over 659,880 LF bytes; `V = (v0.3.0-draft.8.4, qir-enc-2, qir-prof-golden-2)`; `E = 5a438424c7988dc2a5f0e771c495b8fa786da8a506e006aa0b90f8c1ca9915da`, `n = 336`; `scope = run` root `369ada2bde4d65f0d9e7706a940586b84331982cbf9ed94ebc5e5f9b01fd5866`; F27 block `6f6bd8f5ea344b31`, F6 block `5041b3741ade3b9a`. Fixture blocks: C `2c96b152f38a7d44`, K `e83189cb00a56497`, B `b6e8626488aa936a`.
- **`qs_history.md`** -- sealed Qs history receipt lineage; Q5/Q6 gates remain as recorded. The full text is reproduced verbatim in III.4.
- **`qstructures.md`** -- five-row contract surfaces for `ARRAY_RRB16 = 1` and `TABLE_MBTREE16 = 2` backing the Step-6.1 container extension.
- **`qm_calculus.md` / `qm_geometry.md`** -- Qm calculus and geometric comparisons; the zoom-sign boundary is governed by `qm.md` section 4.3 and `qnir_semantics.md` section 2.3 as recorded in the DeepReview alignment ledger.
- **`abstractionLayers.md` (overview)** -- the seven-layer stack, local-first origin, DCC profiles everywhere, and the section 6.3 fixed-width collapse; sections 3.6 and 4.4 are reproduced verbatim above.

### II.19 Stage-1 source listings (verbatim)

The six `src/qnlangc-stage1/*.qnl` files below are reproduced in full: `types.qnl`, `cbor.qnl`, `lexer.qnl`, `parser.qnl`, `emit.qnl`, and `driver_test.qnl`.

---

## Part III -- Delta Ledger (T85-T103), Empirical Summaries & T99 Analysis

### III.1 Measured artifact summaries (compact)

| Artifact | Headline figures | Frozen bytes |
|---|---|---|
| `QO-17` Layer-0 calibration | L1d 3.4 ns, L2 4.8 ns, L3 11.2 ns, DRAM 125.0 ns; SHA-256/CBOR scaling; `B_hat` to `S_max = 4096` (8192 refused at 34.5 us) | read-only measurement; no spec byte |
| `F-G0-1` state-root repair | P1 = SHA-256(P2), exactly 32 bytes; corpus `246bc01c...bcc1d92`, 659,880 bytes; `E = 5a438424...15da`, `n = 336`, run root `369ada2b...5866` | corpus re-versioned at draft.32 only |
| Step 6.1 containers | 28 rows, 12/12 checks PASS; `ARRAY_RRB16` / `TABLE_MBTREE16`; 13 opcodes tags 17-29; `C` block `2c96b152f38a7d44`; 84/84 normal mode | goldens untouched |
| Step 6.2 calls | `P* = 2`, `P_exec* = 64`, 270/270 sub-budget conservation; tags 30-31, key 9; `K` block `e83189cb00a56497`; 84/84 | goldens untouched |
| Step 6.3a bootstrap | six opcodes tags 32-37; SCC-additive `B_hat`; 51/51 parity; `B` block `b6e8626488aa936a`; 23/23 tests | goldens untouched |
| Step 6.3b saturation | single-host evidence only; `P_gap = UNRESOLVED`; no opcode or envelope key allocated | non-promotional |

### III.2 T85-T103 receipt and fix ledger

| Receipt | Verified fix | Test evidence |
|---|---|---|
| T85 | Python `_int_at` strict `type(v) is int`; non-zoom `do_CMP` via `_int_at`; no silent non-int to 0 | qnir 33/33; qnlang 87/87 |
| T90 | `I128_MIN/MAX` bounds before `rbnd`; DIV truncates toward zero; MOD non-negative; 9 fixtures | qnir 37/37; qnlang 91/91 |
| T91 | execution-path panics to typed fatal (`Exec::Const`, `DIV/MOD MIN/-1`, `FIELD` OOB/non-tuple, `zoom_pair`); 6 fixtures | qnir 41/41; qnlang 91/91 |
| T93 | closed `V.prof` registry (`profile_for_name`), `REJECTION_BY_GATEWAY` on unknown/over-enc/emit/limit; 6 fixtures | qnir 44/44; qnlang 91/91 |
| T95 | `qir-prof-pure-strict-1` meet closure over the four named profiles; 4 fixtures | qnir 48/48; qnlang 96/96 |
| T96-T98 | fail-closed DCC lattice, `Q(use)` mixed-meet attenuation, registry/gate refinements | qnlang 107/107 at T98 |
| T100-T103 | doc alignment: simemp/boc/qnPrimitive/domains (T100-T101), QnLang v0.1.0-draft.7 and DCC v0.1.0-draft.2 (T102), QnIR v0.7 doc parity (T103) | docs-only; no spec byte changed |

Every receipt preserved 84/84 golden replay, `E = 5a438424...15da`, trace `369ada2b...5866`, and the C/K/B/F27/F6 fixture digests.

### III.3 T99 full diagnostic trace (reverted)

- **Candidate slice:** `-Q(k)` for `k in 1..9`, attempted across `types -> lexer -> parser -> emit`.
- **Lexer:** a bare `-` can be tagged distinctly from the `->` binding arrow.
- **Parser:** a sign bit can be latched on the numeric literal.
- **Emitter:** the sign bit can be masked off the digit during envelope encoding.
- **Failure 1 and failure 2:** the end-to-end negative driver failed twice in the fully unrolled `Q(fold)` with `ARR_LEN` (tag 18) container-liveness `EXPRESSION_TOO_COMPLEX` at `pc=(0,404)`.
- **Disposition:** the 2-try STOP gate fired; all changes were reverted. No `-Q(k)` support is claimed. Stage-1 generalization (multi-digit, negation, arithmetic envelopes) and Stage 2 remain open. The frozen container contract (`ARR_LEN` binds `INT_POS len <= cap_bnd`) was not amended.
- **Review question:** reviewers are asked to propose a cleaner Stage-1 container-liveness or IR design, or an explicit SIMEMP trade-off that would permit negation without weakening the container liveness gate.

---


### III.4 Verbatim receipt transcripts (T85-T98, Step 6.3 studies, Qs history)

The following receipts and studies are reproduced verbatim (YAML/SSL boilerplate trimmed) so the reviewer can audit every figure summarized in III.1-III.3 without leaving this dossier. No synthetic appendix or padding text is used.

#### `docs/logs/qnir/step6-3-bootstrap-trade-study.md` -- Step 6.3a bootstrap trade study

# Step 6.3a — Bootstrap-Profile BOC Trade Study (Read-Only)

Measurement record for the three Step-6.3 / Bootstrap-Profile prerequisites of `docs/qnlang.md` §7.3: **(1)** per-site `trip(K)` + SCC-additive `bhat`, **(2)** fixed-width bitwise operations, **(3)** governed `Q(hash)` with profile-bound cost and collision-bucket discipline. The study is **read-only** against `src/qnir/`, `src/qnir-py/`, `src/qnlangc/`, `docs/qnir_goldens.md`, and all `docs/*.md`: the harness lives only at `%TEMP%\opencode\step6-3-bootstrap-study\`, built with `rustc 1.99.1` (`+1.99.1`, `x86_64-pc-windows-msvc`, `--release --offline`, LTO, `codegen-units=1`), thread pinned to core 2, **2 warm-up + 9 measured trials**, cycles at the declared **1.80 GHz** estimate — the `step6-1`/`step6-2` methodology. No repository byte was changed by the run; this log is the only new file. Nothing is committed and no extension is sealed.

## 1. Read-only spec inspection (boundaries and next tags)

- **`docs/qnir.md` §1.2** closes the core at nine families under default-deny: exact arithmetic (family 3) excludes floating point and **saturation**; bounded structured control (family 5) excludes calls, call frames, fork–join, and unbounded iteration, and forbids budget admission by simple per-instruction summation (F4). Capacity constants are profile parameters, never core validity limits (Obj 2).
- **`docs/qnir.md` §1.3** registers the five deferred families and their landing slots. Calls and containers were discharged at Step 6.2 (`qir-enc-4`, `--fixture K`) and Step 6.1 (`qir-enc-3`, `--fixture C`). **Saturation, fork–join, and road proofs remain forward** with no landing slot invented. Re-entry of saturation requires the full `QO-28` tuple; fixed-width saturating arithmetic is a separate candidate.
- **`docs/qexpr.md` §4.6** splits Node Class 6: `OP_BYPASS` is the O(1) canonical contraction that governs hash-consing; `OP_SATURATE` (§4.6.2) is a work-scoped, `Q(rsi)`-gated bounded equality saturation. It requires a pinned deterministic schedule, `K_max`/`N_max`/`D_max`, a deterministic polynomial-time greedy extractor with hash tie-breaking, and emits a **new versioned artifact** (Axiom 13) that never mutates canonical node identity or `H(α)`. The v1.4.1 binding adds the §2.2 hashing-generation tag and comparator version to the saturation provenance.
- **`docs/qnlang.md` §7.3** names the three prerequisites measured here and keeps Stage 1/Stage 2 design targets until BOC evidence exists; QnLang stays `[PENDING]`.
- **Encoding headroom.** `src/qnir/src/insn.rs` commits opcode tags `1`–`31` (`OP_CONST`…`OP_RET`) and envelope keys `0`–`9` (key `9` = callee records under `qir-enc-4`). The next unallocated opcode tag is **`32`** and the next unallocated envelope key is **`10`**. This study does **not** allocate either; allocation is a specification act, not a measurement result.

## 2. (a) SCC-additive `bhat` vs. global-product `bhat`

The harness copies the committed global-product model read-only (dominators, declared back-edges, overflow-checked `|B|·(trip+1)^|BE|` gate, memoized max-path DP, `S_max = 4096`). The candidate implements Tarjan condensation `O(|V|+|E|)`, a per-SCC trip-ceiling DP, **exit-aware** local summaries (maximum charge per boundary: HALT inside the SCC, or the component entered by each cross-SCC edge), and max-path aggregation over the condensation DAG. Exit-awareness is load-bearing: a naive "sum of local maxima" over-counts fallback edges that leave an SCC (first model attempt: 35/51 mismatches; corrected: 0/51).

**Parity on the 51 core X vectors** (X2 is declared byte-identical to X1 and is bound to X1's parsed program):

```
X_VECTORS_PARSED=51
PARITY_51=true mismatches=0
X1   blocks=3   be=0  global=100  scc=100  eq=true states=3/3
X7   blocks=3   be=1  global=60   scc=60   eq=true states=6/5
X39  blocks=3   be=0  global=32   scc=32   eq=true states=3/3
X51  blocks=1   be=1  global=32   scc=32   eq=true states=2/2
```

All 51 rows are in `step6_3_bootstrap_results.json`; every row has `equal: true`. `dp_states` is the structural bound: the SCC form uses the **sum** of per-component `|SCC|·(trip+1)^|BE_SCC|`, the global form the **product** over all sites.

Synthetic `k` sequential loops (trip 1 and 3) and a nested two-loop SCC (`states=…` gives global/SCC; `u128::MAX` is the overflow sentinel at the pre-DP gate, reported as `>S_max`):

```
GRAPH sequential   k=1  trip=1 B=1  BE=1  SCC=1  states=2/2 adm=true B=32/32 eq=true ns=699.1/2472.2
GRAPH sequential   k=2  trip=1 B=2  BE=2  SCC=2  states=8/4 adm=true B=44/44 eq=true ns=2104.2/4075.6
GRAPH sequential   k=4  trip=1 B=4  BE=4  SCC=4  states=64/8 adm=true B=68/68 eq=true ns=11544.1/7385.3
GRAPH sequential   k=6  trip=1 B=6  BE=6  SCC=6  states=384/12 adm=true B=92/92 eq=true ns=47798.6/11845.5
GRAPH sequential   k=8  trip=1 B=8  BE=8  SCC=8  states=2048/16 adm=true B=116/116 eq=true ns=214115.8/15644.8
GRAPH sequential   k=12 trip=1 B=12 BE=12 SCC=12 states=>S_max/24 adm=false B=null/null eq=true ns=4204.9/7506.6
GRAPH sequential   k=16 trip=1 B=16 BE=16 SCC=16 states=>S_max/32 adm=false B=null/null eq=true ns=6205.1/9371.9
GRAPH nested-2-scc k=2  trip=1 B=3  BE=2  SCC=2  states=12/9 adm=true B=48/48 eq=true ns=4628.1/7016.8
GRAPH sequential   k=1  trip=3 B=1  BE=1  SCC=1  states=4/4 adm=true B=40/40 eq=true ns=1432.0/3518.4
GRAPH sequential   k=2  trip=3 B=2  BE=2  SCC=2  states=32/8 adm=true B=60/60 eq=true ns=7284.0/7085.7
GRAPH sequential   k=4  trip=3 B=4  BE=4  SCC=4  states=1024/16 adm=true B=100/100 eq=true ns=115790.1/15063.8
GRAPH sequential   k=6  trip=3 B=6  BE=6  SCC=6  states=>S_max/24 adm=false B=null/null eq=true ns=1806.7/3334.1
GRAPH sequential   k=8  trip=3 B=8  BE=8  SCC=8  states=>S_max/32 adm=false B=null/null eq=true ns=3083.1/11357.0
GRAPH sequential   k=12 trip=3 B=12 BE=12 SCC=12 states=>S_max/48 adm=false B=null/null eq=true ns=4719.9/7212.3
GRAPH sequential   k=16 trip=3 B=16 BE=16 SCC=16 states=>S_max/64 adm=false B=null/null eq=true ns=6157.1/9351.6
GRAPH nested-2-scc k=2  trip=3 B=3  BE=2  SCC=2  states=48/33 adm=true B=80/80 eq=true ns=16199.4/23549.4
```

The global gate refuses at `k=12` (trip 1) and `k=6` (trip 3); the SCC construction admits all 16 graphs under `S_max = 4096`. `B_hat` is identical wherever the global form is admitted, so the SCC form widens admission without changing any committed result. Latency crossover is between `k=4` and `k=6` (trip 1) and at `k=2` (trip 3).

Tarjan vs. the committed iterative `dominators()` on the same graphs:

```
DOM N=8    dominators=2126.9 ns (3828.4 cyc) tarjan=1099.3 ns (1978.7 cyc)
DOM N=32   dominators=15965.9 ns (28738.6 cyc) tarjan=3318.5 ns (5973.3 cyc)
DOM N=128  dominators=153464.4 ns (276235.9 cyc) tarjan=11436.4 ns (20585.5 cyc)
DOM N=512  dominators=2073611.9 ns (3732501.4 cyc) tarjan=44103.6 ns (79386.5 cyc)
```

At `|B| = 512`, Tarjan is ~47× faster (44.1 µs vs 2.07 ms), matching the `O(|V|+|E|)` vs `O(|B|^3)` split.

## 3. (b) Fixed-width bitwise vs. arithmetic emulation

Measured `u64` ops with bounded operands (`INT_POS <= 2^64−1`). The emulation uses only real `DIV`/`MOD`/`MUL`/`ADD` (binary digit extraction with run-time divisors `POW2[i]`), no native bitwise operator in the measured body, and was checked for exact equivalence (`BITOP_EMULATION_EQUIVALENCE=true`). §2.6 candidate encodings: binary bitwise = 8 words / 64 B (as `ADD`/`MUL`); immediate shifts = 9 words / 72 B (as `CONST`); the emulation expands to 3,072 words / 24,576 B for AND/OR/XOR (`64 × 6 × 8` words) and 8 words / 64 B for a single shift.

```
BASE MUL=1.85 ns DIV=8.20 ns MOD=8.65 ns median_4U=8.20 ns ns_per_U=2.05 (bounds 0.463/2.05 )
BITOP BAND   native=1.20 ns (2.16 cyc, 64 B, 1 U) emul=855.5 ns (1539.9 cyc, 24576 B, 418 U)
BITOP BOR    native=0.800 ns (1.44 cyc, 64 B, 1 U) emul=807.5 ns (1453.5 cyc, 24576 B, 394 U)
BITOP BXOR   native=0.750 ns (1.35 cyc, 64 B, 1 U) emul=794.0 ns (1429.2 cyc, 24576 B, 388 U)
BITOP BSHL   native=0.750 ns (1.35 cyc, 72 B, 1 U) emul=0.500 ns (0.900 cyc, 64 B, 1 U)
BITOP BSHR   native=0.750 ns (1.35 cyc, 72 B, 1 U) emul=6.50 ns (11.7 cyc, 64 B, 4 U)
BITOP_EMULATION_EQUIVALENCE=true
```

Native bitwise is ~0.75–1.2 ns (1.35–2.16 cycles) versus 794–856 ns (1,429–1,540 cycles) for the arithmetic emulation of AND/OR/XOR — roughly **three orders of magnitude** — with a 384× encoding-size reduction (64 B vs 24,576 B). Under the median-4U anchor (`1 U = 2.05 ns`) all five native ops charge `1 U`; under the fastest-op (MUL) anchor (`1 U = 0.463 ns`) they charge `2`–`3 U`. BSHR emulation is only 4 U because a single `DIV` suffices; BSHL emulation is 1 U because a single `MUL` suffices.

## 4. (c) Governed `Q(hash)` — in-IR SHA-256 over canonical bytes

Portable pure-Rust SHA-256 (QO-33), canonical byte payloads, declared algorithm tag `sha-256:<hex>`:

```
QHASH bytes=32   ns=371.7 cycles=669.0 charge=182 U ns/32B-block=371.7
QHASH bytes=64   ns=673.1 cycles=1211.5 charge=329 U ns/32B-block=336.5
QHASH bytes=128  ns=916.7 cycles=1650.0 charge=448 U ns/32B-block=229.2
QHASH bytes=256  ns=1469.2 cycles=2644.6 charge=717 U ns/32B-block=183.7
QHASH bytes=512  ns=2482.1 cycles=4467.7 charge=1211 U ns/32B-block=155.1
QHASH bytes=1024 ns=4530.0 cycles=8154.0 charge=2210 U ns/32B-block=141.6
QHASH_FIT charge(n) = 160.3 + 129.2 * ceil(n/64) U
```

A flat `4 U` charge would under-bill by 45×–550× on this host. The per-64-byte-block cost amortizes from 371.7 ns at 32 B to 141.6 ns at 1024 B, so the declared charge must be parameterized by the **declared byte bound**, never by a runtime length and never by a flat constant.

## 5. F14 cost-model recommendations

F14 (`docs/qnir_accounting.md` §3.2/§3.3/§3.5) forbids runtime quantities in a charge function and requires the ledger to bill exactly the declared charge: charges take only declared immediates, header bounds, and static type bounds. Accordingly:

1. **Bitwise.** Declare one site-stable class per opcode, independent of operand values:
   `charge(BAND) = charge(BOR) = charge(BXOR) = charge(BSHL) = charge(BSHR) = 1 U` under the published median anchor (`1 U = 2.05 ns` on this host). Because the fastest-op anchor gives `2`–`3 U`, a profile that publishes that anchor must declare `2 U` for AND/OR/XOR and `1 U` for the shift forms. `W_worst` for BOC uses the declared class value, never the 0.75 ns sample.
2. **`Q(hash)`.** Parameterize by the static byte bound `b` carried in the instruction header/type declaration:
   `charge(Q_HASH, b) = round(160.3 + 129.2 · ceil(b/64)) U` under the median anchor (equivalently `182/329/448/717/1211/2210 U` at `b = 32/64/128/256/512/1024`). A profile using the MUL anchor scales by `2.05/0.463 ≈ 4.43`. The digest must be emitted as `sha-256:<hex>`; a raw digest is not an admissible identity (the `docs/simemp.md` §4.3 migration-witnessing rule). Under F6/`QO-24`, the in-IR hash is an identity/commitment primitive, **not** a value-equality test: equality remains full canonical-encoding comparison with `qir-artifact-cmp-1` collision buckets.
3. **SCC-additive admission.** Replace the global structural product `|B|·(trip+1)^|BE|` with the sum over SCCs `Σ_i |SCC_i|·(trip+1)^|BE_i|`, computed before the DP, while keeping the same `S_max = 4096` gate. The DP itself is exit-aware per SCC and then aggregated along the condensation DAG. This is a *soundness-preserving* widening: on every admitted committed vector and every admitted synthetic graph the bound is numerically identical; on refused-by-product graphs it replaces an overflow gate with a finite admission.

## 6. Formal BOC adjudication

**Stage 1 (Tier-1 existential invariants, `docs/simemp.md` §7):** `I_Id` **PASS** — the artifact is content-addressed with a SHA-256 fingerprint and a read-only causal record; `I_Met` **PASS** — every ceiling is finite and declared (`S_max = 4096`, `C_max = 8`, trip ceilings, bounded byte bounds, bounded `U` charges); `I_Sec` **PASS (no new contract)** — the study introduces no signing capability and no PQC claim; `Q_HASH` is a content-addressing primitive, not a signature. No candidate is discarded at Stage 1.

**Stage 2 (lexicographic `LexKey = (ImplicitDeps, perm_Ĩ(W_worst, M_coupling, P_gap))`):**

| Candidate | `ImplicitDeps` | `W_worst` (declared) | `M_coupling` | `P_gap` |
|---|---:|---|---:|---|
| SCC-additive `bhat` | 0 (stdlib Tarjan + DP) | additive structural bound ≤ `S_max`; unchanged `B_hat` on admitted graphs | 0 | UNRESOLVED — one host; required profile set `R` not declared by this read-only study |
| Fixed-width bitwise | 0 (pure `u64` ops) | 1 U/op (median anchor) or 2–3 U (MUL anchor) | 0 | UNRESOLVED — single `x86_64-pc-windows-msvc` host |
| Governed `Q(hash)` | 0 (in-tree SHA-256) | `160 + 129·ceil(b/64) U` (median anchor) | 0 | UNRESOLVED — one host |

Because `P_gap` is unresolved for all three (the required profile set is not declared here, and portability cannot be inferred from one host), BOC cannot issue a final total ordering. The transferable findings are the *orderings*: `Σ` vs `Π` state growth, `O(V+E)` vs `O(B³)`, native bitwise vs arithmetic emulation, and flat-`4 U` vs byte-bounded hashing. All three are **retained measurement candidates for specification**, not canonized opcodes: no `qir-enc-4` tag or key is allocated, no source file is edited, and QnIR remains `[PENDING]`.

## 7. Step 6.3b — `OP_SATURATE` / `QO-28` priced separately

`OP_SATURATE` is **not** part of this wave. Per `docs/qexpr.md` §4.6.2 it requires, without defaults, a deterministic pinned rule schedule, `K_max`, `N_max`, `D_max`, a polynomial-time greedy extractor with hash tie-breaking, and a new versioned artifact carrying input commitments, schedule, ceilings, extractor generation, the §2.2 hashing-generation tag, and the comparator version (`QO-28`, v1.4.1 binding). It is a `Q(rsi)`-class workflow operation; `OP_BYPASS` canonical contraction and fixed-width saturating arithmetic remain distinct candidates. It is deferred to **Step 6.3b** with its own BOC evidence; this study allocates neither opcode tag `32` nor envelope key `10` to it.

## 8. Artifacts of record

Standalone crate: `%TEMP%\opencode\step6-3-bootstrap-study\` (only location of code and build output).

```
ARTIFACT json=13253 bytes sha-256:3f49ed9e1430b8cee36e73dbc106d521e6cbddfa05b58e7683bd69816d0cc671
ARTIFACT csv=4965 bytes
```

`step6_3_bootstrap_results.json` parses with 51 parity rows, 16 graph rows, 4 dominator rows, 5 bitwise rows, and 6 `Q_HASH` rows; `step6_3_bootstrap_results.csv` is the flat companion; `run_stdout.txt` is the full transcript; `step6_3_bootstrap_results.json.sha256` holds the fingerprint. Absolute constants are single-host observations, not portability claims.

## 9. Zero-drift confirmation

```
src/qnir/     test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
src/qnlangc/  test result: ok. 3 passed + 3 passed + 15 passed = 21/21; 0 failed
git status -s → ?? docs/logs/qnir/step6-3-bootstrap-trade-study.md  (only entry)
```

No commit, no push, no source edit, no spec edit, no golden edit. `docs/qnir_goldens.md` was opened read-only for the 51 Intent transcriptions and is byte-unchanged.

#### `docs/logs/qnir/step6-3a-bootstrap-artifact-share.md` -- Step 6.3a bootstrap artifact share

# Step 6.3a — The Bootstrap Artifact/Validator Share (`qir-enc-5`)

Wave record of the Step-6.3a Share-2 artifact/validator increment under the [BOC policy](https://github.com/cdqn5249/cdqn/blob/main/docs/boc.md) of `docs/simemp.md` §7. Decision wave: `v0.3.0-draft.37` (specification share), implementations still declare `v0.3.0-draft.36`. **Share 2 is DISCHARGED**: both implementations accept `qir-enc-5`/`qir-prof-ext-bootstrap-1`, enforce the mandatory `V.encoding` gate on tags `32`–`37`, and reproduce every `B1`–`B6` expectation of `docs/qnir_bootstrap.md` §9.6 in a byte-identical UTF-8/LF fixture block (1,209 bytes, SHA-256[:16] `b6e8626488aa936a`). The golden corpus and all core/container/call encodings are untouched; QnIR remains `[PENDING]`.

## The selection

`docs/qnir_bootstrap.md` §9.7 kept the artifact/validator share forward of the specification share. Under golden-first discipline, §9.1–§9.6 were treated as read-only ground truth: every implementation assertion was checked against the declared values, and no fixture number was retuned to fit code. The gate closes the same class of finding as Step 6.2 — version text must dispatch admission, not merely be stored: `qir-enc-5` admits tags `32`–`37`, while `qir-enc-2`/`3`/`4` reject them.

## What was emitted

**Rust (`src/qnir/`).** New `src/qnir/src/bootstrap.rs` implements `version_bounds`/`validate_version` for `qir-enc-5`, the Tarjan/SCC-admission checks, the exact `B3` digest/word pins, and the `B1`–`B6` engine plus three `#[test]` functions. `insn.rs` gains tags `32`–`37` and their §2.6 decoder arms; `bhat.rs` gains `hash_charge`, `charge_ins`, and `bhat_scc`; `interp.rs` gains `Bitwise`/`Hash` execution and the §9.4 admission selection; `main.rs` accepts `--fixture B`. The committed global-product `bhat` and call composition remain active for `qir-enc-4`.

**Python (`src/qnir-py/qnir_ref.py`).** Independently written mirror: opcode map, §2.6 operands, `hash_charge`, Tarjan condensation and exit-aware per-SCC DP, `Machine` dispatch for `BAND`/`BOR`/`BXOR`/`BSHL`/`BSHR`/`Q_HASH`, and `--fixture B`. Standard library only; stdout pinned to UTF-8/LF. `IMPL_VERSION` and `Cargo.toml` both remain `0.3.0-draft.36` (no version bump in this wave).

**The fixture block of record** (byte-identical across Rust and Python, 1,209 bytes, 10 lines):

```text
fixture B1 : B_hat=56 U Work(E)=56 U n=9 outcome=SUCCESS tokens=0/0 reserve=56 charged=56 refund=0 p1=32B OK
fixture B2a: B_hat=32 U Work(E)=28 U n=3 outcome=EXPRESSION_TOO_COMPLEX tokens=0/0 reserve=32 charged=28 refund=4 p1=32B OK
fixture B2b: B_hat=32 U Work(E)=28 U n=3 outcome=EXPRESSION_TOO_COMPLEX tokens=0/0 reserve=32 charged=28 refund=4 p1=32B OK
fixture B2c: B_hat=32 U Work(E)=28 U n=3 outcome=EXPRESSION_TOO_COMPLEX tokens=0/0 reserve=32 charged=28 refund=4 p1=32B OK
fixture B3 : B_hat=318 U Work(E)=318 U n=3 outcome=SUCCESS tokens=0/0 reserve=318 charged=318 refund=0 digest=1fab775418d8ed7a71155cd2d0afb0998718f32b4bd55271eb24daa9bbe20eff OK
fixture B3b: B_hat=318 U Work(E)=24 U n=2 outcome=EXPRESSION_TOO_COMPLEX tokens=0/0 reserve=318 charged=24 refund=294 p1=32B OK
fixture B4 : B_hat=164 U Work(E)=116 U n=24 outcome=SUCCESS tokens=0/0 reserve=164 charged=116 refund=48 global=REFUSED scc_states=24 OK
fixture B5 : B_hat=48 U Work(E)=32 U n=3 outcome=SUCCESS tokens=0/0 reserve=48 charged=32 refund=16 parity=OK OK
fixture B6 : B6a=PASS B6b=PASS B6c=PASS B_hat=null Work(E)=0 n=0
fixture B: PASS — 6/6 declared fixtures reproduce under qir-enc-5 / qir-prof-ext-bootstrap-1 (spec OK)
```

Block SHA-256: `b6e8626488aa936af67ccca89454c13c1f33c887a504f823503617ce717aca80`; first 16 hex: `b6e8626488aa936a`. `B3` binds the canonical 24-byte `INT_POS 5` encoding `0000000000000001 0000000000000001 0000000000000005` to the four 64-bit words `(0x1fab775418d8ed7a, 0x71155cd2d0afb099, 0x8718f32b4bd55271, 0xeb24daa9bbe20eff)`; `B4` is refused by the global product (`12·2^12 = 49152 > 4096`) and admitted by the SCC sum (`12·2 = 24 <= 4096`) with `B_hat = 164 U`; `B5` verifies `B_hat_scc == B_hat_global = 48 U`. Every run asserts `reserved = B_hat = charged + refunded`.

## The evidence (runs of record, this commit state)

`cargo test --offline` in `src/qnir/`: **23 passed; 0 failed** (the 17 pre-existing tests plus six new bootstrap tests). `cargo test --offline` in `src/qnlangc/`: **21 passed; 0 failed** (3 exposer + 3 lower + 15 worked, untouched). Both artifacts exit 0 on all six conformance/fixture modes.

```
mode=normal rust=0 py=0 runroot_eq=True
mode=F27 rust=0 py=0 runroot_eq=True sha16=641b2cb6c08c805b eq=True
mode=F6 rust=0 py=0 runroot_eq=True sha16=5a562124ee953687 eq=True
mode=C rust=0 py=0 runroot_eq=True sha16=19fd9ac6a678ce7b eq=True
mode=K rust=0 py=0 runroot_eq=True sha16=88c14b102dcfb4a1 eq=True
```

The F27/F6/C/K fixture-block digests are unchanged from the previous artifact share, and the `scope = run` trace root is byte-identical between artifacts.

**Standalone `--eval-cbor` (`qir-enc-5`), full stdout byte-identical between Rust and Python:**

```
b1   outcome=SUCCESS B_hat=56 Work=56 n=9 RustEqPy=True P1=d42559fa5ba90f864f05c4ae3f8934e81253114236c3cf1d2bb9d15f50c305d5 trace=9af4bad0b6829a0a611306f6728a53a7cc55755b6af4d991422db8da6621eb9a
b3   outcome=SUCCESS B_hat=318 Work=318 n=3 RustEqPy=True P1=60edc4b7a438c5af760d90506d4069ea59580f221574e5b7c5ace9859540fc8e trace=48a97c0ce44d4781acaedffd90243c9798eea379979bf149ee26f476cf3ecab1
b3b  outcome=EXPRESSION_TOO_COMPLEX B_hat=318 Work=24 n=2 RustEqPy=True P1=f359bce29a9715c74e29f38511f9840c92bbf2d4e88af1b31029b19d6f82a9d5 trace=2e0fd37d8cecbf1c01ea0c18d9c18d943dce4ac76cd37a9b842691bc2877d1d1
```

**`V.encoding` gating** (each line `rust_reject`/`py_reject`/`same` all true): `enc2 tag32`, `enc3 tag32`, and `enc4 tag=32..37`. Under `qir-enc-4` the six new tags remain unknown opcodes; the pre-existing key-9 and tag-30/31 behavior is unchanged. Standalone scratch envelopes and transcripts live only under `%TEMP%\opencode\` and are not staged.

## Disposition

`docs/qnir_bootstrap.md` §9.7 Share 2 is **DISCHARGED** by this record. Step 6.3b (`OP_SATURATE` / `QO-28`), Fork–join, and Road proofs remain FUTURE with their own evidence. `Q1`, `Q3`, `Q6`, and promotion are untouched; no opcode is canonized and no golden byte is re-versioned. This log introduces no term include for an unregistered slug. No source file outside `src/qnir/` and `src/qnir-py/` was edited; `src/qnlangc/`, `docs/qnlang.md`, and `docs/qnir_goldens.md` are byte-unchanged.

#### `docs/logs/qnir/step6-3b-saturation-trade-study.md` -- Step 6.3b saturation trade study

# Step 6.3b — Saturation Placement & Saturating Arithmetic Trade Study (Read-Only)

Measurement record of the two Step-6.3b candidates under the [BOC policy](https://github.com/cdqn5249/cdqn/blob/main/docs/boc.md) of `docs/simemp.md` §7. The harness is a standalone crate at `%TEMP%\opencode\step6-3b-saturation-study\`, built with `rustc 1.99.1` (`+1.99.1`, `x86_64-pc-windows-msvc`, `--release --offline`, LTO, `codegen-units=1`), thread pinned to core 2, **2 warm-up + 9 measured trials**, cycles at the declared **1.80 GHz** estimate — the `step6-1`/`step6-2`/`step6-3a` methodology. **No repository source or spec byte was changed by the run**; this log is the only new file. Nothing is committed and no extension is sealed.

## 1. Read-only spec inspection (boundaries)

- **`docs/qexpr.md` §4.6.2**: general equality saturation is a **workflow-scoped optimization operation**, legal only inside an explicit `Q(reuse)`-class `Q(rsi)` workflow whose DCC profile pins, without defaults, (1) a deterministic rule schedule, (2) `K_max`, (3) `N_max` and `D_max`, and (4) a deterministic polynomial-time greedy extractor with hash tie-breaking. Convergence emits `RECEIPT_SATURATION_CONVERGED`; ceiling exhaustion emits `RECEIPT_BUDGET_EXHAUSTED` or `RECEIPT_EXPRESSION_TOO_COMPLEX` with reason codes `K_MAX_REACHED`, `N_MAX_REACHED`, `D_MAX_REACHED`. The v1.4.1 binding adds the §2.2 hashing-generation tag and comparator version to the **new Axiom 13 versioned artifact**; saturation never mutates canonical node identity or participates in `H(α)`.
- **`docs/qnPrimitive.md` §5.9**: circuit breakers 1–4 are `Depth(DAG) > D_max` → `D_MAX_REACHED`, `Count(Nodes) > N_max` → `N_MAX_REACHED`, `Burn(U) > Budget_Q1` → `U_BUDGET_EXHAUSTED`, and `Epochs(OP_SATURATE) > K_max` → `K_MAX_REACHED`. `Q(bypass)` emits `RECEIPT_BYPASS_IDENTITY` at `ΔW = 0`; `Q(reuse)` two-axis admission uses `β_dcc = 2`, `β_t = 4`, with ties resolving to Direct Compute.
- **`docs/qnir.md` §1.2**: the frozen core admits exact integer arithmetic and rejects floating point and saturation; §1.3 defers Saturation to the Step-6 adjudication and explicitly records that **fixed-width saturating arithmetic is a separate candidate**, outside the exact-integer core by default. No landing slot is invented for either; this study prices them, it does not promote them.

## 2. What was measured

**(a) Mini CAE-DAG saturation.** Deterministic breadth-first epochs over ascending node ids; `OP_BYPASS` identities (`+0`, `×1`, `×0`, `x−x`), commutativity (`+`, `×`), distributivity (`a×(b+c)`); union-find e-classes with hash-consed nodes; greedy extractor with SHA-256 tie-breaking; `D_max` before allocation, `N_max` at insertion (including epoch-generated nodes), `K_max` at epoch boundary. Four source DAGs: `algebraic` (identity chain, depth 9), `commutativity` (depth 8 chain), `qchem_qm` (balanced Qchem/Qm-style tree), `adversarial` (nested distributivity, depth 13, 19 source nodes). Sweep: `K_max ∈ {1,2,4,8}` at `N=1024,D=16`; `N_max ∈ {64,256,1024,4096}` at `K=4,D=16`; `D_max ∈ {8,16,32}` at `K=4,N=1024`. 44 rows total. `U` uses the T16 Step-6.3a F14 anchor `1 U = 2.05 ns`; `direct_U` is the unoptimized DAG's core-op charge (`4 U` per op); `break_even_m = ceil(U_sat / direct_U)` is the number of reuses needed to pay back one saturation pass against direct `qir-enc-5` execution.

**(b) Saturating arithmetic.** Native `saturating_add/sub/mul` over `u8/u16/u32/u64`, versus an arithmetic emulation using `CONST + ADD/SUB/MUL + CMP + BR + CONST` (5 core opcodes, 352 B stream, `20 U`). Exact core preservation was asserted: the emulation uses only tags `1..16`, with no saturation opcode and no alteration to `qir-enc-2` exact arithmetic (`CORE_QIR_ENC2_EXACT_ARITHMETIC_PRESERVED=true`).

## 3. Exact saturation tables

`verdict` abbreviations: `K` = `K_MAX_REACHED`, `N` = `N_MAX_REACHED`, `D` = `D_MAX_REACHED`, `C` = `RECEIPT_SATURATION_CONVERGED`. `mem` = e-graph bytes (0 when refused before allocation). All four verdict classes were exercised (7 K, 1 N, 2 D, 34 C).

**K sweep (`N=1024`, `D=16`):**

```
graph         K  verdict  nodes  mem   ns       cyc      U       direct_U  m
algebraic     1  K        18     2016  25562.5  46012.5  12470   32        390
algebraic     2  K        22     2464  35547.5  63985.5  17341   32        542
algebraic     4  C        22     2464  40225.8  72406.5  19623   32        614
algebraic     8  C        22     2464  40282.5  72508.5  19650   32        615
commutativity 1  K        22     2464  29989.2  53980.5  14629   28        523
commutativity 2  C        22     2464  32661.7  58791.0  15933   28        570
commutativity 4  C        22     2464  32790.0  59022.0  15996   28        572
commutativity 8  C        22     2464  32945.0  59301.0  16071   28        574
qchem_qm      1  K        17     1904  25220.0  45396.0  12303   28        440
qchem_qm      2  K        23     2576  35092.5  63166.5  17119   28        612
qchem_qm      4  C        23     2576  38355.8  69040.5  18711   28        669
qchem_qm      8  C        23     2576  38520.0  69336.0  18791   28        672
adversarial   1  K        49     5488  76497.5  137695.5 37316   48        778
adversarial   2  K        66     7392  236432.5 425578.5 115333  48        2403
adversarial   4  C        66     7392  125335.0 225603.0 61140   48        1274
adversarial   8  C        66     7392  123090.0 221562.0 60044   48        1251
```

**N sweep (`K=4`, `D=16`):**

```
graph         N     verdict  nodes  mem   ns       cyc      U       m
algebraic     64    C        22     2464  41542.5  74776.5  20265   634
algebraic     256   C        22     2464  40824.2  73483.5  19915   623
algebraic     1024  C        22     2464  40360.8  72649.5  19689   616
algebraic     4096  C        22     2464  40608.3  73095.0  19809   620
commutativity 64    C        22     2464  32625.0  58725.0  15915   569
commutativity 256   C        22     2464  32797.5  59035.5  15999   572
commutativity 1024  C        22     2464  33960.0  61128.0  16566   592
commutativity 4096  C        22     2464  32856.7  59142.0  16028   573
qchem_qm      64    C        23     2576  38688.3  69639.0  18873   675
qchem_qm      256   C        23     2576  41004.2  73807.5  20003   715
qchem_qm      1024  C        23     2576  38790.8  69823.5  18923   676
qchem_qm      4096  C        23     2576  39476.7  71058.0  19257   688
adversarial   64    N        64     7168  110382.5 198688.5 53846   1122
adversarial   256   C        66     7392  123820.0 222876.0 60401   1259
adversarial   1024  C        66     7392  121862.5 219352.5 59446   1239
adversarial   4096  C        66     7392  123157.5 221683.5 60077   1252
```

**D sweep (`K=4`, `N=1024`):**

```
graph         D   verdict  nodes  mem  ns      cyc     U     direct_U  m
algebraic     8   D        10     0    60.0    108.0   30    32        1
algebraic     16  C        22     2464 40248.3 72447.0 19634 32        614
algebraic     32  C        22     2464 41400.0 74520.0 20196 32        632
commutativity 8   C        22     2464 33359.2 60046.5 16273 28        582
commutativity 16  C        22     2464 33071.7 59529.0 16133 28        577
commutativity 32  C        22     2464 32568.3 58623.0 15887 28        568
qchem_qm      8   C        23     2576 40321.7 72579.0 19670 28        703
qchem_qm      16  C        23     2576 41145.0 74061.0 20071 28        717
qchem_qm      32  C        23     2576 38832.5 69898.5 18943 28        677
adversarial   8   D        19     0    80.0    144.0   40    48        1
adversarial   16  C        66     7392 120917.5 217651.5 58985 48        1229
adversarial   32  C        66     7392 124535.0 224163.5 60749 48        1266
```

Ceiling behavior is honest: `K=1/2` refuses most graphs, `N=64` refuses only the expanding DAG at its 64th enode, and `D=8` refuses both deep source DAGs before allocation. E-graph memory tops out at **7,392 B** (66 enodes) for the adversarial DAG; all converged runs fit in well under 8 KiB. Break-even reuses are **390–2,403** for converged passes — this is a compile-time amortization number, not a runtime one. The extractor is a study-side unoptimized implementation; absolute constants are single-host observations, while the ordering (saturation ≫ direct execution, ceiling refusals are cheap) is the transferable finding.

## 4. Saturating arithmetic table

```
width  op      native ns  native cyc  native B  emul ns  emul cyc  emul B  emul U  native U
u8     SAT_ADD 1.25       2.25        64        2.70     4.86      352     20      1
u8     SAT_SUB 1.00       1.80        64        3.90     7.02      352     20      1
u8     SAT_MUL 1.25       2.25        64        2.30     4.14      352     20      1
u16    SAT_ADD 1.25       2.25        64        3.80     6.84      352     20      1
u16    SAT_SUB 0.950      1.71        64        3.15     5.67      352     20      1
u16    SAT_MUL 1.30       2.34        64        3.65     6.57      352     20      1
u32    SAT_ADD 1.35       2.43        64        3.60     6.48      352     20      1
u32    SAT_SUB 1.20       2.16        64        3.55     6.39      352     20      1
u32    SAT_MUL 1.50       2.70        64        2.45     4.41      352     20      1
u64    SAT_ADD 1.95       3.51        64        1.75     3.15      352     20      1
u64    SAT_SUB 1.10       1.98        64        2.40     4.32      352     20      1
u64    SAT_MUL 1.20       2.16        64        2.25     4.05      352     20      1
```

Native saturation is `0.95`–`1.95 ns` (`1.71`–`3.51 cycles`, 64 B) versus macro-lowered emulation `1.75`–`3.90 ns` (352 B, `20 U`). Under the T16 F14 anchor the native charge is `1 U`; the emulation is declared `20 U` (five `4 U` core opcodes). For `u64`, a single `DIV`-free emulation occasionally wins on latency (branch prediction), but the declared `U` cost and stream size are still 20× and 5.5× larger. Exact `qir-enc-2` arithmetic is preserved in every case.

## 5. BOC adjudication

**Stage 1 (existential invariants).** Both candidates pass `I_Id` (content-addressed artifacts with a SHA-256 fingerprint; new saturation result is an Axiom 13 versioned artifact), `I_Met` (all ceilings finite and declared: `K_max`, `N_max`, `D_max`, `Budget_Q1`, `max_hash_bytes`; saturating width set `{8,16,32,64}` closed), and `I_Sec` (no new signing capability; saturation provenance binds hashing generation and comparator version). No candidate is discarded at Stage 1 on identity/metric/security grounds.

**(a) `OP_SATURATE` placement — VM opcode `qir-enc-6` vs Layer-3 `Q(rsi)` transform.**

| Candidate | `ImplicitDeps` | `W_worst` | `M_coupling` | `P_gap` |
|---|---:|---|---:|---|
| VM opcode `qir-enc-6` | > 0 — schedule, `K_max`/`N_max`/`D_max`, extractor generation, hashing generation, and comparator version must ride in every transition commitment | 12,470–115,333 U for one pass | > 0 — new envelope key/opcode plus runtime provenance surface | UNRESOLVED (single host) |
| Layer-3 `Q(rsi)` transform emitting new Axiom 13 `qir-enc-5` Intents | 0 — all operands declared at compile time and recorded once in the versioned artifact | amortized `m = 390–2,403` reuses; converged e-graph ≤ 7,392 B | 0 — existing `qir-enc-5` envelope, no new key | UNRESOLVED (single host) |

**Verdict: retain as a Layer-3 `Q(rsi)` compiler/harness transform; do not introduce `qir-enc-6`.** The measured per-pass work is thousands of declared units and its provenance is a compile-time artifact property, not a runtime state property; a VM opcode would bloat P2/transition commitments with data the runtime never consumes, while the transform emits the same new Axiom 13 Intents the spec already requires. `OP_SATURATE` therefore remains **workflow-scoped and non-canonical**, with `OP_BYPASS` continuing to govern canonical node hashing. No opcode tag or envelope key is allocated by this study.

**(b) `SAT_ADD`/`SAT_SUB`/`SAT_MUL` — retain vs macro-lower.**

| Candidate | Stage-1 admissibility | `W_worst` | `M_coupling` | Verdict |
|---|---|---:|---:|---|
| Native `SAT_*` opcode in the frozen core | **FAIL** — §1.2's default-deny closure excludes saturation from the exact-integer core | ~1 U/op, 64 B | new opcode | not admissible as core |
| Macro-lower to existing `qir-enc-2` `CONST`/`ADD`/`CMP`/`BR` sequence | PASS — uses only tags `1..16`, exact arithmetic unchanged | 20 U/op, 352 B | 0 | **RETAIN (macro-lower)** |

**Verdict: macro-lower.** The native form's ~19 U/op advantage is real on this host, but `docs/qnir.md` §1.2 explicitly fixes exact arithmetic as core and names fixed-width saturating arithmetic as a **separate candidate**; adding it to the core would break Stage-1 admissibility, so the Stage-2 `W_worst` ordering is moot. A future profile-gated extension may price a native `SAT_*` form with its own declared width/overflow contract; this study does not allocate a tag or amend the core.

`P_gap` remains UNRESOLVED for all candidates: one host, and no required target profile set `R` is declared here. BOC therefore issues no final total ordering and seals nothing; the transferable results are the *orderings* (compilation-only saturation, cheap ceiling refusals, native-vs-emulation cost gap) plus the admissibility findings above.

## 6. Artifacts of record

Standalone crate: `%TEMP%\opencode\step6-3b-saturation-study\` (the only location of code and build output).

```
ARTIFACT json=12003 bytes sha-256:d3f23ce579dcbe76bd4538a2bfcb587ee1318467e25df73797c845f23981ccc9
ARTIFACT csv=5166 bytes
```

`step6_3b_saturation_results.json` parses with 44 saturation rows and 12 saturating-arithmetic rows; both invariants (`qir_enc2_exact_core_preserved`, `receipts_registered`) are true. `step6_3b_saturation_results.csv` is the flat companion, `run_stdout.txt` the full transcript, and `step6_3b_saturation_results.json.sha256` the fingerprint.

## 7. Zero-drift confirmation

```
src/qnir/     test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
src/qnlangc/  test result: ok. 3 passed + 3 passed + 15 passed = 21/21; 0 failed
git status -s → ?? docs/logs/qnir/step6-3b-saturation-trade-study.md  (only entry)
```

No commit, no push, no source or spec edit. `docs/qnir_goldens.md`, `src/qnir/`, `src/qnir-py/`, `src/qnlangc/`, and all `docs/*.md` other than this new log are byte-unchanged. QnIR remains `[PENDING]`; Step 6.3b candidates remain forward and unsealed.

#### `docs/logs/qnir/t85-non-int-parity.md` -- T85 non-integer rejection parity

# QnIR T85 — non-integer rejection parity (`_int_at` + non-zoom `do_CMP`)

- Date: 2026-12-05
- HEAD before work: `7f30624923a8cb6ebb92d470b63af147a1893c5d` (`main == origin/main`, `git diff HEAD --stat` empty; verified)
- Scope (F19 strict): edit ONLY `src/qnir-py/qnir_ref.py`, `src/qnir/tests/t85_non_int_rejection_parity.rs`, text `.cbor.b64` fixtures under `src/qnir/tests/fixtures/`, `docs/logs/qnir/t85-non-int-parity.md`, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. NO `src/qnir/src/`, NO `src/qnlangc*`, NO `docs/qnir*`, NO `docs/qnir_goldens.md`, NO `docs/_data/glossary`, NO `docs/index.md`. No `src/qnir/src` change. 2-try STOP gate not triggered. No `UNDECIDABLE`.
- Read-only pre-read: `docs/logs/OPENCODE_RUNBOOK.md`, `docs/logs/CONTEXT_BOOT.md`, `docs/logs/qnir/index.md`, `docs/logs/qnir/t77-undefined-sid-cause-preservation.md`, `src/qnir/src/interp.rs` (`value_as_i128`, `ref_int`, `Exec::Cmp`, `TT_EXPRESSION_TOO_COMPLEX`), `src/qnir/tests/t77_undefined_sid_and_container_cause.rs`, `src/qnir-py/qnir_ref.py` (`_int_at`, `do_CMP`, `do_ARR_GET`, `do_ARR_SET`, `do_TBL_AT`, `do_TBL_SET`).

## Changes (read-only verified before edit; no Rust `src/qnir/src/` edit; no golden edit)

### `src/qnir-py/qnir_ref.py`
- `_int_at(self, sid)`: `v = self.read(sid)`; `if type(v) is int: return v` (strict `type`, preserving opaque container integer `0` handles; `bool` excluded); else `raise Rejection("EXPRESSION_TOO_COMPLEX", "EXPRESSION_TOO_COMPLEX")`. Exact Rust `ref_int` cause: non-int -> `FatalErr{TT_EXPRESSION_TOO_COMPLEX, Cow::Borrowed("EXPRESSION_TOO_COMPLEX")}` -> printed `cause: EXPRESSION_TOO_COMPLEX`. Undefined sid still `Rejection("EXPRESSION_TOO_COMPLEX", f"undefined sid {sid}")` via `read`. **No silent non-integer -> `0`.**
- `do_CMP` (`Exec::Cmp`, `interp.rs:1621-1654`): unchanged `_is_zoom(x)/_is_zoom(y)` branch first (`cmp_under_n`, `ZOOM_EXP_LO/HI`, `ZOOM_MAN_HI`, `0<=m`, `m<ZOOM_MAN_HI` else `Rejection`, non-zoom `x`/`y` inside zoom branch still raw `<` only in zoom path); **non-zoom** now `a, b = self._int_at(ins["a"]), self._int_at(ins["b"])` so `Value::Tuple`/non-integer raises `Rejection("EXPRESSION_TOO_COMPLEX",...)` instead of raw `<`/`TypeError`/elementwise tuple compare; integer `-1/0/1`, container handle `0` integer in both artifacts. `read_value` used for zoom check; `_int_at` re-reads. 
- `do_ARR_GET` / `do_ARR_SET` / `do_TBL_AT` / `do_TBL_SET`: `except ValueError` does NOT swallow `Rejection` (`class Rejection(Exception)`, not `ValueError`); `_int_at` `Rejection` propagates; `_int_at`-produced `0` still reaches container checks; `except ValueError -> Rejection("EXPRESSION_TOO_COMPLEX", str(e))` for container errors preserved (T77). `_out_summary` remains tolerant (`except Exception -> "none"`); `do_*` `except ValueError` re-raises `Rejection`.
- NOT changed: `do_CMP` zoom logic; container store `0` opaque handle; `read`/`read_value`/`_container_at` undefined-sid behavior (T77); Rust `i128` `checked_*` (see nuance).

## Added tests `src/qnir/tests/t85_non_int_rejection_parity.rs` (T77 `.cbor.b64` pattern; no `src/qnir/src/` change)
Text fixtures `src/qnir/tests/fixtures/t85_mul_tuple.cbor.b64`, `src/qnir/tests/fixtures/t85_cmp_tuple.cbor.b64` (base64 CBOR, LF no BOM). `qnir --eval-cbor --budget 100` vs `python src/qnir-py/qnir_ref.py --eval-cbor --budget 100`. Assert `outcome: EXPRESSION_TOO_COMPLEX`, `cause: EXPRESSION_TOO_COMPLEX`, op `MUL(7)`/`CMP(10)`, no `EVAL_FAIL`/`TypeError`, identical key set (`B_hat`, `outcome`, `cause`, `Work(E)`, `n`, `final P1`, `qir-trace-root-1`).
1. `mul_on_tuple_non_int_rejection_parity`: `OP_MUL` (tag 7) on `Value::Tuple` operand. Rust==Python identical (e.g. `B_hat=60`, `Work(E)=48 U`, `n=8`, `final P1=fd2e3bc4...`, `qir-trace-root-1 n=8 root=0612efae...`, `cause: EXPRESSION_TOO_COMPLEX`).
2. `cmp_on_tuple_non_int_rejection_parity`: non-zoom `OP_CMP` (tag 10) on `Value::Tuple`. Rust==Python identical (`B_hat=72`, `n=8`, `final P1=ac6f700d...`, `qir-trace-root-1 n=8 root=9e2c1f8c...`, `cause: EXPRESSION_TOO_COMPLEX`).

## Verification (all waited to completion; real exit codes; hard limits; no UNDECIDABLE)
1. `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnir/` (90s): **33/33** `SUCCESS`, EXIT=0. (25 unit + 2 nested_frame + 2 t77 + 2 t85 + 2 eval_cbor_trace.) Elapsed ~1.7s.
2. `cargo build --release --offline` in `src/qnir/` (90s): EXIT=0. (8 pre-existing warnings; none from T85.) Elapsed ~0.2s.
3. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**; `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27 PASS`, `F6 PASS`, `family E/I/R/M PASS`, `47/47 + 50/50`, `suite X 51/51`. `--fixture K/C/B/F27/F6`: each PASS. Elapsed ~0.5s. (Also `python src/qnir-py/qnir_ref.py` no-args usage OK.)
4. Read-only `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc/` ONCE (480s): **87/87** `SUCCESS`, EXIT=0. (87 QnLang incl. T84; `qnir_ref.py` updated; `src/qnlangc*` NOT edited.) Elapsed ~369.5s.
5. `git diff --check`: EXIT=0. (`core.whitespace=cr-at-eol`; `src/qnir-py/qnir_ref.py` is committed CRLF `i/crlf`; my additions CRLF-preserve; nothing re-normalized; new `.rs`/`.b64`/docs LF no BOM.)

## Frozen artifacts (unchanged)
14-field CBOR `Rec`, `E`, `trace_root`, **84/84** corpus, K/C/B/F27/F6 blocks+digests; `E=5a438424...15da`, trace `369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`. No `src/qnir/src`, `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md` edits. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Remaining known nuance (honest; not a T85 requirement; NOT a Rust `src` change; NOT fixed here)
- **Python big-int vs Rust `checked_*` i128:** `do_ADD`/`do_SUB`/`do_MUL` in `qnir_ref.py` still only check `r > ins["rbnd"]`; Python ints are unbounded, Rust `ref_int` uses `i128` + `x.checked_add/sub/mul(y)` -> `EXPRESSION_TOO_COMPLEX`. The **non-integer** parity is fixed; **i128-overflow** parity is NOT. `src/qnir/src/` is read-only; STOP would apply if Rust `src/qnir/src/` needed change.
- `_int_at` `type(v) is int` excludes `bool` (Python `bool` subclass) vs prior `isinstance`; QnIR mints only ints/tuples/zoom + integer `0` container handle, so no behavioral change on goldens.
- Container sid -> opaque integer `0` handle returns `0` in BOTH artifacts (Rust `put_container Value::int(0)`, Python `_put_container store=0`); not a non-int rejection (matches Rust `ref_int`->Ok(0)).
- `_out_summary` `_int_at` remains trace-tolerant.
- `do_CMP` zoom branch unchanged; `Q(=`/qnlangc bool folding separate from QnIR raw `-1/0/1` `OP_CMP`.

#### `docs/logs/qnir/t90-arith-i128-div-mod-parity.md` -- T90 i128 arithmetic and DIV/MOD parity

# QnIR T90 — Python `qnir_ref.py` i128 ADD/SUB/MUL + DIV/MOD parity

- Date: 2026-12-06
- HEAD before work: `778f6061d1ee6235f2d55e8784a98a1edae2a537` (`main == origin/main`, `git diff HEAD --stat` empty; verified). (Read-only T90 `D(Task)` preflight completed first.)
- Scope (F19 strict): edit/create ONLY `src/qnir-py/qnir_ref.py`, `src/qnir/tests/t90_arith_i128_div_mod_parity.rs`, text `.cbor.b64` fixtures under `src/qnir/tests/fixtures/`, `docs/logs/qnir/t90-arith-i128-div-mod-parity.md`, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnir/src/`, `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`. No `src/qnir/src` change. No golden change. 2-try STOP not triggered. No `UNDECIDABLE`.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `docs/logs/qnir/index`, `t85-non-int-parity`, `interp.rs` (`Exec::Arith`, `value_as_i128`, `CONST`/`dec_bnd`, `FatalErr` cause), `t85_non_int_rejection_parity.rs`, `qnir_ref.py` (`do_*`,`_int_at`).

## Step 1 — `src/qnir-py/qnir_ref.py` (CRLF-preserved; `i/crlf`)
- `I128_MIN = -(1 << 127)`, `I128_MAX = (1 << 127) - 1` (module constants before `Rejection`). 
- `do_ADD`/`do_SUB`/`do_MUL`: after `r = _int_at(a) op _int_at(b)`, **before `rbnd`**, `if r < I128_MIN or r > I128_MAX: raise Rejection("EXPRESSION_TOO_COMPLEX","EXPRESSION_TOO_COMPLEX")`. Matches Rust `checked_add/sub/mul`→`etc()` overflow-first order + cause string. 
- `do_DIV`: **`b = self._int_at(ins["b"])` FIRST** (non-int divisor→`Rejection("EXPRESSION_TOO_COMPLEX")` like Rust `ref_int(b)?`); `b == 0`→`Rejection("STATUS_DOMAIN_ERROR","DIV by zero")`; **`a = self._int_at(ins["a"])`**; `q = abs(a)//abs(b)` with sign fix (trunc toward zero); `I128_MIN <= q <= I128_MAX` before `rbnd`; `mint`. 
- `do_MOD`: same `_int_at(b)` first + `"MOD by zero"`, `_int_at(a)`, `r=abs(a)%abs(b)` (non-negative), i128 bound, `rbnd`, `mint`. 
- `T85` `_int_at` (`type(v) is int`, else `Rejection("EXPRESSION_TOO_COMPLEX","EXPRESSION_TOO_COMPLEX")`) preserved; no silent-0. `do_CMP` zoom branch untouched. 

## Step 2 — `t90_arith_i128_div_mod_parity.rs` + 9 `.cbor.b64` fixtures
`qnir --eval-cbor --budget 200000` vs `python qnir_ref.py --eval-cbor --budget 200000`. Assert identical `outcome`, `cause`, `B_hat`, `Work(E)`, `n`, `final P1`, `qir-trace-root-1`; no `EVAL_FAIL`/`TypeError`. Fixtures generated read-only via a scratch copy of `qnir/src` (`insn::SrcInsn`,`enc_insn`,`enc_envelope`) in `/tmp`, encoded as **text base64** (no raw binary fixtures). 
1. `add_overflow` (`2^126+2^126`), `sub_underflow` (`-(2^127-1)-2`), `mul_overflow` (`2^100*2^100`) -> `EXPRESSION_TOO_COMPLEX` BOTH. 
2. `div_tuple` / `mod_tuple` (`Value::Tuple` operand) -> `EXPRESSION_TOO_COMPLEX` BOTH, no `TypeError`. 
3. `div_zero` / `mod_zero` -> `DOMAIN_ERROR` + `"DIV by zero"`/`"MOD by zero"` BOTH. 
4. `div_neg`/`mod_neg` (-7/3=-2, -7%3=1) -> `SUCCESS` BOTH; assert `op=DIV(8) out=-2` / `op=MOD(9) out=1`, identical `P1`. 

### Observed pins (Rust==Python; `B_hat`/`Work(E)`/`n`/`final P1`/root)
- `add_overflow`: 36 / 28 U / 3 / `f68bb3d3cff0c683fcbf7b1eaa34f1f7b2c9f4cd0cf11eb171faf20297774ea7`. 
- `sub_underflow`: 36 / 28 U / 3 / `11e895807f5068548062cf182d8770bf71ec2ca2148daa632fe843cf2b0837b0`. 
- `mul_overflow`: 36 / 28 U / 3 / `f4962e6ed8339094a733216e873bdfe590879f4053847a0101d4fa3487930d3b`. 
- `div_tuple`: 44 / 36 U / 5 / `11ae2702322ab31faddf09f89f1431302051042329456b373a8805a6e0e0dfe9`; `mod_tuple`: same P1, different trace root. 
- `div_zero`: 36 / 28 U / 3 / `f19091e68a92b20176d280f8e6cec607551983429d719c3423dd1fdba3bb6e78`; `mod_zero`: same P1. 
- `div_neg`: 36 / 36 U / 4 / `bce4008bee004e5a97867f3e85e5f33d9069b218b686ae48895291a665684171`. 
- `mod_neg`: 36 / 36 U / 4 / `205550b113c7158a8956394604d5202453596f3bc7366b988fb0e8611a790211`. 

## Step 3 — staged verification (all waited; real exit codes; hard limits; no UNDECIDABLE)
1. `CARGO_INCREMENTAL=0 cargo test --offline -q` `src/qnir` (90s): **37/37 `SUCCESS`, EXIT=0** (33 + 4 T90). ~1.3s. 
2. `cargo build --release --offline` `src/qnir` (90s): EXIT=0. 
3. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`. 
4. Read-only `CARGO_INCREMENTAL=0 cargo test --offline -q` `src/qnlangc` ONCE (480s): **91/91 `SUCCESS`, EXIT=0**. ~368.2s. 
5. `git diff --check`: EXIT=0. (`core.whitespace=cr-at-eol`; `qnir_ref.py` CRLF-preserve; new `.rs`/`.b64`/docs LF no BOM; `src/qnlangc-stage1` not tracked-edited.) 

## Frozen artifacts (unchanged)
14-field CBOR `Rec`, `E`, `trace_root`, **84/84**, K/C/B/F27/F6. No `src/qnir/src`, `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md` edits. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 4 — sync
Push via MCP `tools.github.push_files` if available, else authenticated `git push` (`GITHUB_PERSONAL_ACCESS_TOKEN`). `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD==origin/main` + `git diff HEAD --stat` empty.

## Remaining nuance (honest; not T90; per F19 no `src/qnir/src` change)
- **Rust `Exec::Const` `i128::MIN` immediate panic corner** (`value_as_i128` rejects `m=2^127`; `match imm { Value::Int{..}=>unreachable!() }`) untouched. 
- **Rust raw unchecked `DIV` overflow `i128::MIN / -1`** panics; Python now rejects via `I128_MAX` bound. Untouched (Rust `src` read-only); no committed fixture exercises it. 
- Python `bool` subclass excluded by T85 `_int_at`; container `0` opaque handle accepted in both. `OP_MOD` result non-negative in both.

#### `docs/logs/qnir/t91-panic-to-typed-fatal-parity.md` -- T91 panics to typed fatal

# QnIR T91 — panics/crashes → typed `EXPRESSION_TOO_COMPLEX`

- Date: 2026-12-06
- HEAD before work: `eff3dc5712b1f6852a021ddf6bb87fad9cee8ffc` (`main == origin/main`, `git diff HEAD --stat` empty; verified). Read-only T91 `D(Task)` preflight completed first.
- Scope (F19 strict): edit/create ONLY `src/qnir/src/interp.rs`, `src/qnir-py/qnir_ref.py`, `src/qnir/tests/t91_panic_to_typed_fatal_parity.rs`, text `.cbor.b64` fixtures under `src/qnir/tests/fixtures/`, `docs/logs/qnir/t91-panic-to-typed-fatal-parity.md`, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`. 2-try STOP not triggered. No `UNDECIDABLE`.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `docs/logs/qnir/index`, `t90-arith-i128-div-mod-parity`, `interp.rs` (`zoom_pair`, `Exec::Const`, `Exec::Field`, `Exec::Arith`), `qnir_ref.py` (`do_*`, `zoom_pair`).

## Step 1 — Rust + Python hardening (canonical cause `EXPRESSION_TOO_COMPLEX`)
### `src/qnir/src/interp.rs` (CRLF-preserved)
- `zoom_pair(v) -> Result<(i128,i128), FatalErr>`: `Value::Zoom`/`Value::Int` → `Ok(...)`; `_` (e.g. `Value::Tuple`) → `Err(FatalErr{TT_EXPRESSION_TOO_COMPLEX, "EXPRESSION_TOO_COMPLEX"})` instead of `panic!`. `cmp_under_n(a,b) -> Result<i128,FatalErr>` propagates `?`; `Exec::Cmp` uses `cmp_under_n(&x,&y)?`. 
- `Exec::Const`: when `value_as_i128(imm,"immediate")` fails and `imm` is `Value::Int` (over-magnitude, e.g. `i128::MIN` mag `2^127`), replace `unreachable!()` with `return Err(etc())`. 
- `Exec::Field`: `Value::Tuple(fs) => fs.get(idx).cloned().ok_or_else(|| etc())?`, `_ => return Err(etc())` (OOB index and non-tuple typed fatal). 
- `Exec::Arith` OP_DIV: `x.checked_div(y).ok_or_else(|| etc())?`; OP_MOD: `x.checked_rem(y).and_then(|r| r.checked_abs()).ok_or_else(|| etc())?`. Zero-divisor `STATUS_DOMAIN_ERROR` `"DIV by zero"`/`"MOD by zero"` unchanged and still first. 

### `src/qnir-py/qnir_ref.py` (CRLF-preserved)
- `zoom_pair`: `_is_zoom`→`v[1]`, `isinstance(v,int)`→`zoom_normalized(v,0)`, else `raise Rejection("EXPRESSION_TOO_COMPLEX","EXPRESSION_TOO_COMPLEX")`. 
- `do_CONST`: before `rbnd`, `elif imm <= I128_MIN or imm > I128_MAX: Rejection(...)` (include equality: Rust rejects `i128::MIN` magnitude `2^127 > i128::MAX`). 
- `do_FIELD`: requires Python `("tuple", elems)` representation (`len==2 and v[0]=="tuple"`), index bounds `0 <= idx < len(elems)`; else typed `Rejection` (no `TypeError`/`IndexError`). 
- `do_MOD`: explicit `if a == I128_MIN and b == -1: raise Rejection(...)` to match Rust `checked_rem(MIN,-1) == None`. `do_DIV` already rejects `2^127 > I128_MAX`. 

## Step 2 — `t91_panic_to_typed_fatal_parity.rs` + 6 text `.cbor.b64` fixtures
`qnir --eval-cbor --budget 200000` vs `python qnir_ref.py --eval-cbor --budget 200000`. Assert identical `outcome`, `cause`, `B_hat`, `Work(E)`, `n`, `final P1`, `qir-trace-root-1`; no `panicked`/`Traceback`/`TypeError`/`IndexError`/`EVAL_FAIL`. Fixtures generated read-only via scratch `qnir/src` copy (`SrcInsn`,`enc_insn`,`enc_envelope`) in `/tmp`, base64 text. 
1. `const_min`: `CONST imm i128::MIN`. 
2. `div_min`/`mod_min`: `-i128::MAX - 1` (checked_sub → MIN) then `/(%)-1`. 
3. `field_oob`: `.2` on 2-tuple; `field_nontuple`: FIELD on scalar. 
4. `cmp_zoom_tuple`: ZOOM + TUPLE operands → non-dyadic `zoom_pair`. 

### Observed pins (Rust==Python; `B_hat`/`Work(E)`/`n`/`final P1`/root)
- `const_min`: 28 / 0 U / 1 / `9b6930acce53b3f280c198f32a3c26c2be29707352124c0afc31a0f827d85885`. 
- `div_min`: 44 / 36 U / 5 / `d1fc3f183428962b077adaa9b11f39f295d43b5c50275baa1d4f597926696c46`. 
- `mod_min`: 44 / 36 U / 5 / same P1 (different trace root). 
- `field_oob`: 40 / 32 U / 4 / `05557fcb8c1a74c927574af0bce1bd7cac6efe2646af94f6e28c4eb88fb7ca72`. 
- `field_nontuple`: 32 / 24 U / 2 / `04d4b9a6277096b0943e799b6652ae5d9896afdef35bbd2b38ca42e842f9f985`. 
- `cmp_zoom_tuple`: 44 / 36 U / 5 / `04304de36dc6c39c026eecd998d5a407dc997cdde71613a5203df21e49467710`. 

## Step 3 — staged verification (all waited; real exit codes; hard limits; no UNDECIDABLE)
1. `CARGO_INCREMENTAL=0 cargo test --offline -q` `src/qnir` (90s): **41/41 `SUCCESS`, EXIT=0** (37 + 4 T91). ~2.8s. 
2. `cargo build --release --offline` `src/qnir` (90s): EXIT=0. 
3. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`. 
4. Read-only `src/qnlangc/` `CARGO_INCREMENTAL=0 cargo test --offline -q` ONCE (480s): **91/91 `SUCCESS`, EXIT=0**. ~470.6s (under limit). 
5. `git diff --check`: EXIT=0. 

## Frozen artifacts (unchanged)
14-field CBOR `Rec`, `E`, `trace_root`, **84/84**, K/C/B/F27/F6. No `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md` edits. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 4 — sync
Push via MCP `tools.github.push_files` if available, else authenticated `git push` (`GITHUB_PERSONAL_ACCESS_TOKEN`). `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD==origin/main` + `git diff HEAD --stat` empty.

## Remaining nuance (honest; not T91; no `src/qnlangc*`)
- Non-execution-path `panic!/unreachable!` in `main.rs` corpus parsing/admission helpers, `bhat.rs` `unreachable!("block without terminator")`, `containers.rs`, and `zoom_pair` range (`ZOOM_MAN_HI`) checks remain; only the four named execution-path crash classes were made typed. 
- Python `bool` subclass excluded by T85 `_int_at`; container `0` opaque handle accepted in both.

#### `docs/logs/qnir/t93-profile-registry-parity.md` -- T93 closed V.prof registry

# QnIR T93 — closed `V.prof` registry & enforcement in `--eval-cbor`

- Date: 2026-12-06
- HEAD before work: `bc3f8828148abf7ab1ce37733cf113bd8b634c42` (`main == origin/main`, `git diff HEAD --stat` empty; verified). Read-only T93 `D(Task)` preflight completed first.
- Scope (F19 strict): edit/create ONLY `src/qnir/src/bhat.rs`, `src/qnir/src/calls.rs`, `src/qnir/src/main.rs`, `src/qnir-py/qnir_ref.py`, `src/qnir/tests/t93_profile_registry_parity.rs`, text `.cbor.b64` fixtures, `docs/logs/qnir/t93-profile-registry-parity.md`, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/dcc_profile.md`, `docs/_data/glossary`, `docs/index.md`. No `src/qnir/src/interp.rs` change. No golden change. 2-try STOP not triggered. No `UNDECIDABLE`.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `docs/dcc_profile.md`, `docs/logs/qnir/index`, `t91-panic-to-typed-fatal-parity`, `src/qnir/src/{bhat,calls,insn,main}.rs`, `src/qnir-py/qnir_ref.py` (`eval_cbor`, `Machine.__init__`, calls validation), `src/qnlangc-stage1/types.qnl`.

## Step 1 — registry & enforcement (Rust + Python)
### `src/qnir/src/bhat.rs`
- `Profile` extended with `name: String`, `enc_max: u32`, `may_emit: bool`, `c_max: u64`, `f_max: u64` (existing `gateway`, `charge`, `trip_ceiling`, `s_max` unchanged). `golden_profile()` keeps the committed values (`gateway=20`, `charge[1..16]=4`, `trip_ceiling=1`, `s_max=4096`) + `enc_max=2`, `may_emit=true`, `c_max=8`, `f_max=64`.
- `enc_rank(enc)`: `qir-enc-1..5 -> 1..5`; unknown `None`.
- `profile_for_name(prof)`: closed registry from `docs/dcc_profile.md` §3: `qir-prof-golden-2` (+ alias `qir-prof-golden-1`) `enc_max=2`; `qir-prof-ext-containers-1` `3`; `qir-prof-ext-calls-1` `4`; `qir-prof-ext-bootstrap-1` (+ legacy fixture alias `qir-prof-bootstrap-1`) `5`; `qir-prof-pure-1` `enc_max=5, may_emit=false, s_max=1024, c_max=4, f_max=32`; `qir-prof-strict-1` `enc_max=4, may_emit=true, s_max=1024, c_max=4, f_max=32`. All `gateway=20`, `charge=4`, `trip_ceiling=1`.
### `src/qnir/src/calls.rs`
- `call_targets(stream, n_blocks, allow_ext)`: exact `OP_CALL` callee ids. `dec_insn_gated` discards the callee id from its operand summary, so the tag word is peeked before each decode (`WordReader.words`/`.i` are public) and the next word read as the callee id; block headers are skipped first.
- `declared_depth(entry_targets, callee_targets)`: longest `OP_CALL` chain (ascending topological pass).
- `calls_ok_with_limits(depth, max_argc, c_max, f_max)`: depth/frame ceiling check.
### `src/qnir/src/main.rs` (`eval_cbor` only; golden replay untouched)
- `profile_for_name(&intent.prof)` replaces `golden_profile()`; unknown profile, `enc_rank(enc) > enc_max`, `!may_emit` with `OP_EMIT`, or call-limit violation prints `outcome: REJECTION_BY_GATEWAY` + `cause: REJECTION_BY_GATEWAY` and returns.
- `intent_has_emit` scans entry blocks and every callee stream (key-9 record f[3]) for `OP_EMIT` (tag 15). `envelope_stream_bytes` reads entry key 6 for the depth scan. Resolved `Profile` (`s_max`, `trip_ceiling`, `gateway`, `charge`) is passed to `run_vector`.
### `src/qnir-py/qnir_ref.py`
- Mirrored `ENC_RANK`, `profile_for_name`, `calls_ok_with_limits`, `declared_depth`, `call_targets(blocks)` (Python retains `ins["callee_id"]`). `eval_cbor` replaces the hardcoded `qir-prof-ext-calls-1` dict with the registry lookup and the same four rejection classes (`outcome: REJECTION_BY_GATEWAY` + `cause: REJECTION_BY_GATEWAY`), then passes the resolved profile to `Machine`.
- Frozen numeric data is identical for all profiles used by committed fixtures, so golden replay and existing `--eval-cbor` outputs are byte-identical.

## Step 2 — `src/qnir/tests/t93_profile_registry_parity.rs` + 6 text `.cbor.b64` fixtures
`qnir --eval-cbor --budget 100000` vs `python qnir_ref.py --eval-cbor --budget 100000`; identical `outcome`/`cause` and identical key lines (`B_hat`, `outcome`, `cause`, `Work(E)`, `n`, `final P1`, `qir-trace-root-1`) for `SUCCESS` cases. Fixtures are `qnlangc`-emitted envelopes with the key-3 profile text swapped to the test profile (read-only scratch re-encoder outside the repo).
1. `t93_unknown_prof.cbor`: `qir-prof-unknown-99` -> `REJECTION_BY_GATEWAY` both.
2. `t93_pure_emit.cbor`: `qir-prof-pure-1` (`may_emit=false`) + `OP_EMIT` -> `REJECTION_BY_GATEWAY` both. `t93_pure_no_emit.cbor`: `CONST`+`HALT`, no `OP_EMIT` -> `SUCCESS` both, `B_hat=32`, `Work(E)=32 U`, `n=3`, `final P1=cda7f5c17abce82e760aa7f1dbaa01a1bab84a1f0501120f1e74c420ceb2e77e`, trace root `d4579099...223bf4`.
3. `t93_strict_enc5.cbor`: `qir-prof-strict-1` (`enc_max=qir-enc-4`) on a `qir-enc-5` envelope -> `REJECTION_BY_GATEWAY` both. `t93_strict_depth5.cbor`: 5-callee `OP_CALL` chain -> `REJECTION_BY_GATEWAY` both (`c_max=4`). `t93_strict_ok.cbor`: valid `qir-enc-4` within bounds -> `SUCCESS` both, `B_hat=44`, `Work(E)=44 U`, `n=6`, `final P1=cc66eac04dfcac1816cfa8b8b0004a41234bd58a215503c9084efad162d0e300`, trace root `5562c9a6...c2b706`.

## Step 3 — staged verification (all waited; real exit codes; hard limits; no UNDECIDABLE)
1. `CARGO_INCREMENTAL=0 cargo test --offline -q` `src/qnir` (90s): **44/44 `SUCCESS`, EXIT=0** (41 + 3 T93). ~4.6s. `cargo build --release --offline` (90s): EXIT=0.
2. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`.
3. Read-only `src/qnlangc/` full suite ONCE (540s): **91/91 `SUCCESS`, EXIT=0**. ~377.1s.
4. `git diff --check`: EXIT=0. (`core.whitespace=cr-at-eol`; CRLF files preserved, new text LF, no BOM.)

## Honest intermediate failures and fixes
- First full `src/qnlangc` run failed `stage1_emit::lexer_parser_emit_round_trip_in_rust_and_python`: my initial depth measure was the callee count (`24 > c_max=8`). A callee count is not a depth bound (the Stage-1 driver declares 24 callees at actual depth 1). Fixed to the exact longest `OP_CALL` chain via `calls::call_targets`/`declared_depth`.
- A second full run still failed because the `qnir` **release** binary was stale (depth fix built in debug only); rebuilt `--release` and the same driver is `SUCCESS` (`B_hat=17764`). Final full run 91/91.
- A debug-binary diagnostic execution of the 107 KB Stage-1 driver was started and then terminated after confirming admission (background exit code `4294967295` = killed); it was a read-only diagnostic, not a task process.

## Frozen artifacts (unchanged)
14-field CBOR `Rec`, `E`, `trace_root`, **84/84**, K/C/B/F27/F6; `E=5a438424...15da`, trace `369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`. No `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/dcc_profile.md`, `docs/_data/glossary`, `docs/index.md` edits. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 4 — sync
Push via MCP `tools.github.push_files` if available, else authenticated `git push` (`GITHUB_PERSONAL_ACCESS_TOKEN`). `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD==origin/main` + `git diff HEAD --stat` empty.

## Remaining nuance (honest; not T93)
- `f_max` is enforced on the declared callee `argc` (the frame's declared argument values), not a full live-value analysis; `interp.rs` keeps its hardcoded runtime backstop (`depth >= 8`, `argc > 64`) because `src/qnir/src/interp.rs` is outside this task's edit list.
- `may_emit` is checked over entry and callee `OP_EMIT`; receipts born only through other paths are governed by the existing terminal-status rules.
- The `s_max=1024` DP-refusal path is shared (`b_hat` receives `profile.s_max` in both artifacts) but is not exercised by a committed T93 fixture: pure/strict profiles are unused by existing vectors, and a BR/JMP program exceeding 1024 DP states is not producible from QnLang (loops unroll straight-line). s_max=4096 behavior for every committed fixture is unchanged.
- `qir-prof-bootstrap-1` remains a legacy fixture alias of the bootstrap extension (T77 fixture); `qir-prof-golden-1` is a historical alias (comment only).

#### `docs/logs/qnir/t95-pure-strict-lattice-parity.md` -- T95 pure-strict meet closure

# QnIR T95 — `qir-prof-pure-strict-1` DCC meet closure

- Date: 2026-12-06
- HEAD before work: `8f21d68eacb9f8aa72f4dbcee93f438b9d0aab25` (`main == origin/main`, `git diff HEAD --stat` empty; verified).
- Scope (F19 strict): edit ONLY `docs/dcc_profile.md`, `src/qnir/src/bhat.rs`, `src/qnir-py/qnir_ref.py`, `src/qnir/tests/t95_pure_strict_lattice_parity.rs`, 4 text `.cbor.b64` fixtures, this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`. No `src/qnlangc*` change. 2-try STOP not triggered. No `UNDECIDABLE`.

## Step 1 — spec + both artifacts
### `docs/dcc_profile.md`
- Registry row `qir-prof-pure-strict-1` (additive candidate): `enc_max=qir-enc-4`, `may_emit=false`, `domains={Qm}`, `opt_cap={}`, `s_max=1024`, `trip_ceiling=1`, `c_max=4`, `f_max=32`, `gateway=20`.
- `Q(dcc)` mapping row `dcc_pure_strict_1` -> `qir-prof-pure-strict-1`.
- **Meet closure note:** `{baseline, qir-prof-pure-1, qir-prof-strict-1, qir-prof-pure-strict-1}` is closed under `⊓` (`baseline ⊓ X = X`; `pure-1 ⊓ strict-1 = pure-strict-1`; `pure-1 ⊓ pure-strict-1 = pure-strict-1`; `strict-1 ⊓ pure-strict-1 = pure-strict-1`).

### `src/qnir/src/bhat.rs` `profile_for_name`
`"qir-prof-pure-strict-1" => (4, false, 1024, 4, 32, "qir-prof-pure-strict-1")` (same `base_charge()` 4 U and `gateway=20`, `trip_ceiling=1`).

### `src/qnir-py/qnir_ref.py` `profile_for_name`
`"qir-prof-pure-strict-1": ("qir-prof-pure-strict-1", 4, False, 1024, 4, 32)`.

## Tests `src/qnir/tests/t95_pure_strict_lattice_parity.rs` + 4 `.cbor.b64` fixtures
`qnir --eval-cbor --budget 100000` vs `python qnir_ref.py --eval-cbor --budget 100000`; identical `outcome`/`cause` and key lines. Fixtures are `qnlangc`-emitted envelopes with the key-3 profile text swapped to `qir-prof-pure-strict-1` (read-only scratch re-encoder outside the repo).
1. `t95_pure_strict_emit.cbor`: `OP_EMIT` -> `REJECTION_BY_GATEWAY` both.
2. `t95_pure_strict_enc5.cbor`: `qir-enc-5` envelope -> `REJECTION_BY_GATEWAY` both.
3. `t95_pure_strict_depth5.cbor`: 5-callee `OP_CALL` chain -> `REJECTION_BY_GATEWAY` both.
4. `t95_pure_strict_ok.cbor`: valid pure `qir-enc-4` -> `SUCCESS` both, `B_hat=32`, `Work(E)=32 U`, `n=3`, `final P1=9844dbee2769d78792189660c600cd2af14fecff9380261eda70f0ba16093fe7`, trace root `fcd2c1eb...7ae2de`.

## Step 2 — verification (all waited; real exit codes; no UNDECIDABLE)
1. `src/qnir` `CARGO_INCREMENTAL=0 cargo test --offline -q` (90s): **48/48 `SUCCESS`, EXIT=0** (44 + 4 T95). ~6.8s. `cargo build --release --offline` (90s): EXIT=0.
2. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`.
3. Read-only `src/qnlangc/` full suite ONCE (540s): **96/96 `SUCCESS`, EXIT=0**. ~369.8s. (First run hit the known `src/qnlangc-stage1` working-tree line-ending pin drift after the T94 `git reset --hard` restored CRLF; restoring the sha-pinned working-tree endings without any tracked-content change made the rerun pass 96/96. Not a T95 regression.)
4. `git diff --check`: EXIT=0.

## Frozen artifacts (unchanged)
14-field CBOR `Rec`, `E`, `trace_root`, **84/84**, K/C/B/F27/F6. No `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md` edits. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 3 — sync
Push via MCP `tools.github.push_files` if available, else authenticated `git push` (`GITHUB_PERSONAL_ACCESS_TOKEN`). `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD==origin/main` + `git diff HEAD --stat` empty.

## Remaining nuance (honest; not T95)
- The meet closure is declared over the four named profiles; other `Q(dcc)` identifiers (`dc`, `dcc0..dcc4`) are baseline aliases and `dcc_pure_strict_1` is registered in the spec/QnIR registry but not yet mapped by `src/qnlangc` (T94's `dcc.rs` maps only `d`..`dcc4`, `dcc_pure_1`, `dcc_strict_1`) — a forward `src/qnlangc` task.
- Rust `Exec::Const` `i128::MIN` immediate and raw `DIV/MOD i128::MIN / -1` panic corners remain (T91 scope; no fixture exercises them).

#### `docs/logs/qnlang/t86-q3-cmp-lowering.md` -- T86 Q(3:cmp) lowering

# QnLang T86 — `Q(3:cmp)` lowering to `OP_CMP` (`-1/0/1`)

- Date: 2026-12-05
- HEAD before work: `97b683b65fe2bdcc8da17a15176d6358ed96ce7f` (`main == origin/main`, `git diff HEAD --stat` empty; verified; `src/qnlangc-stage1` tracked content untouched)
- Scope (F19 strict): edit ONLY `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/t60_cmp_ops.rs`, `docs/logs/qnlang/t86-q3-cmp-lowering.md`, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1`, `src/qnlangc/src/gates.rs`, `src/qnlangc/src/parser.rs`. Keep all existing tests intact. No `src/qnir/src` change. 2-try STOP gate not triggered. No `UNDECIDABLE`.
- Read-only pre-read (Step 0): `docs/logs/OPENCODE_RUNBOOK.md`, `docs/logs/CONTEXT_BOOT.md`, `docs/logs/qnlang/index.md`, `docs/logs/qnlang/t84-match-loop-metric-dot-parity.md`, `docs/qnlang.md` (§3.2 `Q(3:cmp)`, §4 `builtin_call`, §7.1 `OP_CMP`), `src/qnlangc/src/lower.rs` (`emit_signed_cmp` L309, `NodeKind::Call`, `metric_dot`), `src/qnlangc/tests/t60_cmp_ops.rs`, `src/qnlangc/tests/lower.rs`.

## Step 1 — `Q(3:cmp)` lowering (`src/qnlangc/src/lower.rs`, +7, nothing else in `src/qnir*`)
In `NodeKind::Call` builtin handling, added:
```
if name == "3:cmp" && args.len() == 2 {
    // T86: Q(3:cmp)(a,b) -> raw trivalent OP_CMP (tag 10) `-1/0/1`, rng=[-1..1], bnd=1; same as `emit_signed_cmp`.
    let a = self.value(args[0], None)?;
    let b = self.value(args[1], None)?;
    return Some(self.emit_signed_cmp(a, b));
}
```
- `emit_signed_cmp(a,b)` (unchanged, L309-314): `OP_CMP` tag10, `ops=[a, b]`, `+int_pos(0)`, `+int_pos(1)`. `rng=[-1..1]`, `bnd=1`, raw `-1/0/1`, NOT clamped. `Q(3:cmp)` previously `E_LOWERING_AMBIGUOUS`; `Q(3:cmp)` already `BUILTINS_BINARY` + `gates` arity `Some(2)`. No `gates.rs`/`parser.rs` change. 
- `Q(3:cmp)` is NOT boolean-folded (no `OP_MUL(s,s)`+`OP_SUB`, unlike `=`-family). Output `Qm[-1..1]`. `Q(3:cmp)` NOT bootstrap-gated; `qir-enc-4` + `qir-enc-5`. 
- **`qir-enc-4` byte stability**: `qir_enc4_existing_program_stays_byte_stable` passed; only new `3:cmp` name match added; scalar/`=`/`Q(metric_dot)` paths untouched; non-`Q(3:cmp)` programs byte-identical.

## Step 2 — parity test `src/qnlangc/tests/t60_cmp_ops.rs::q3_cmp_returns_exact_trivalent_rust_python_parity` (+103, all existing intact)
`Q(3:cmp)(a, b) -> out : Qm[-1..1];` (+ `emit receipt;`), both `qir-enc-4`+`qir-enc-5`. `lower::lower_with_target`, `gates::check`, `qnir.exe --eval-cbor`, `python src/qnir-py/qnir_ref.py --eval-cbor`. 
- **a<b:** `-Q(3) -> a`, `Q(2) -> b` -> `OP_CMP(10) out=-1`. 
- **a=b:** `Q(5) -> a`, `Q(5) -> b` -> `OP_CMP(10) out=0`. 
- **a>b:** `Q(7) -> a`, `-Q(2) -> b` -> `OP_CMP(10) out=1`. 
- Assert `outcome: SUCCESS`, `r.b_hat == Some(qnir_bhat)`, `qnir.b_hat == qnlangc.b_hat`, identical `key_lines` (`B_hat`,`Work(E)`,`outcome`,`n`,`final P1`), `op=CMP(10)` `out=-1/0/1` in BOTH Rust & Python, `final P1` Rust==Python, distinct `P1` across `<`/`=`/`>`, per target. 
- **non-integer tuple operand:** `Q(3:cmp)(pa, pa)`, `pa : Q(tuple)<Qm[-255..255],Qm[-255..255>`, `Q(2:cons)(Q(1),Q(2))->pa`; gates pass, lowering `ok=true`, execution `outcome: EXPRESSION_TOO_COMPLEX` in BOTH Rust & Python (T85 `_int_at` + non-zoom `do_CMP`, `ref_int`/`value_as_i128` integer-only; `Value::Tuple` rejected); no `TypeError`/`EVAL_FAIL`; identical `key_lines`. (`Q(3:cmp)` on tuple -> `OP_CMP` fatal; `_int_at` `type(v) is int`.) 
- Reused `t60_cmp_ops.rs` `key`/`p1`/`outcome_of`/`python_cmd`/`repo_path`.

## Observed pins (read-only scratch matching test construction; `qir-enc-4`; `--budget 200000`; SUCCESS; Rust==Python identical `key_lines`+`final P1`; no claim beyond test)
- a<b `-Q(3)` vs `Q(2)`: `B_hat=44`, `Work(E)=44 U`, `n=6`, `OP_CMP(10) out=-1`, `final P1=6f418488a40b24afee8ad81654e999c50ed3e975801476cdadd45dd7bd4c5721`, `qir-trace-root-1 n=6 root=c917c3052a5d21fdeb25a56be6dfa5ba2c3321e6243b523d52c1bba8b15a10ba`. 
- a=b `Q(5)`=`Q(5)`: `B_hat=44`, `Work(E)=44 U`, `n=6`, `OP_CMP(10) out=0`, `final P1=9982320f86a83fc1deffb8582a58aee3774afe0bc64af976cd06aa9f47715d2a`, `root=73e96f7e18fc14c0ec495edcda620d6d0447f19d26f0b60a2f5f4ad7327941c3`. 
- a>b `Q(7)` vs `-Q(2)`: `B_hat=44`, `Work(E)=44 U`, `n=6`, `OP_CMP(10) out=1`, `final P1=fe5e7353b067621eb372c899e9f23cd999df095a0bd03a4065a67fd83a3a6b82`, `root=b4b2ed78e49f2d5f568405e17f286dbe6b41515a614df990ff44406560380b2f`. 
- tuple reject `Q(3:cmp)(pa,pa)`: `EXPRESSION_TOO_COMPLEX`, both. (qir-enc-4 + qir-enc-5.) 
(The test itself asserts `r.b_hat==Some(qnir_bhat)` + identical `key_lines`, not a hardcoded numeric `P1`; pins above are observed read-only.)

## Step 3 — staged verification (all waited to completion; real exit codes; hard limits; no UNDECIDABLE)
1. `CARGO_INCREMENTAL=0 cargo test --offline -q --test t60_cmp_ops` (90s): **2/2 `SUCCESS`, EXIT=0.** (existing `every_comparison_operator_returns_exact_boolean_value` 56 + `q3_cmp_returns_exact_trivalent_rust_python_parity`.) ~7.8s.
2. `CARGO_INCREMENTAL=0 cargo test --offline -q --test lower` (90s): **3/3**, EXIT=0. ~0.8s.
3. `CARGO_INCREMENTAL=0 cargo test --offline -q --test bootstrap` (90s): **7/7** (incl. `qir_enc4_existing_program_stays_byte_stable`), EXIT=0. ~1.5s.
4. Full `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc/` ONCE (480s): **88/88 `SUCCESS`, EXIT=0.** (87 + T86; no regression; `src/qnlangc-stage1` tracked unchanged; sha-pinned `PIN_*` working-tree line endings restored, `git diff HEAD` empty.) ~365.5s.
5. `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnir/` (90s): **33/33**, EXIT=0. ~0.9s. (`src/qnir*` read-only; no change.)
6. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`. EXIT=0.
7. `git diff --check`: EXIT=0. (`core.whitespace=cr-at-eol`; new/edited `lower.rs`/`t60_cmp_ops.rs`/docs LF no BOM; nothing re-normalized; `src/qnlangc-stage1` not tracked-edited.)

## Frozen artifacts (unchanged)
14-field CBOR `Rec`, `E`, `trace_root`, **84/84**, K/C/B/F27/F6; `E=5a438424...15da`, `369ada2b...5866`, `e83189cb00a56497`, `2c96b152f38a7d44`, `b6e8626488aa936a`. No `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1`, `src/qnlangc/src/gates.rs`, `src/qnlangc/src/parser.rs`. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 4 — sync
Push/sync `origin/main`. **GitHub MCP `github` namespace removed at runtime (system-update); `tools.github.push_files` unavailable.** Per task, "push text via MCP `tools.github.push_files` or authenticated push if MCP inline content is constrained" -> authenticated `git push` with `GITHUB_PERSONAL_ACCESS_TOKEN` (not `git push` w/o credentials on HTTPS). `git fetch origin`; verify `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; confirm `HEAD == origin/main` + `git diff HEAD --stat` empty + `git status -s` clean + `git diff --check` EXIT=0.

## Remaining nuance (honest; not T86; no `src/qnir/src`; no `gates.rs`/`parser.rs` change; not `UNDECIDABLE`)
- `Q(3:cmp)` on non-integer `Value::Tuple` operand -> `EXPRESSION_TOO_COMPLEX` both (T85); no silent-0. Raw `OP_CMP` `-1/0/1`; `=`-family separately folds `{0,1}`. 
- `Q(3:cmp)` output type `Qm[-1..1]`. `Q(3:cmp)` does NOT read metric `eta`. No `Q(3:cmp)` `OP_*` beyond `OP_CMP`. 
- Not in T86 (deferred): `Q(metric_dot)` Pair/tuple `OP_MUL`->`EXPRESSION_TOO_COMPLEX` (T85 Pair-form Rust==Python reject, not `SUCCESS`; scalar `Q(metric_dot)` T84 parity); `Q(4:zoom_cmp)` not lowered; `Q(2:chirality)` undecidable; `Q(variant)` constructors; `BR/JMP`; `OP_CALL` containers; Python big-int vs Rust `checked_*` i128.

#### `docs/logs/qnlang/t87-q4-zoom-cmp-lowering.md` -- T87 Q(4:zoom_cmp) lowering

# QnLang T87 — `Q(4:zoom_cmp)` lowering to `OP_CMP` (`emit_signed_cmp`)

- Date: 2026-12-05
- HEAD before work: `d6df2e2d9bd8b4d3d28a6ab616b59e71412bd5b3` (`main == origin/main`, `git diff HEAD --stat` empty; verified; `src/qnlangc-stage1` tracked content untouched)
- Scope (F19 strict): edit ONLY `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/t60_cmp_ops.rs`, `docs/logs/qnlang/t87-q4-zoom-cmp-lowering.md`, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1`, `src/qnlangc/src/gates.rs`, `src/qnlangc/src/parser.rs`. Keep all existing tests intact. No `src/qnir/src` change. 2-try STOP gate not triggered. No `UNDECIDABLE`.
- Read-only pre-read (Step 0): `docs/logs/OPENCODE_RUNBOOK.md`, `docs/logs/CONTEXT_BOOT.md`, `docs/logs/qnlang/index.md`, `docs/logs/qnlang/t86-q3-cmp-lowering.md`, `src/qnlangc/src/lower.rs` (`3:cmp`, `emit_signed_cmp`, `zoom`, `scale_leaf`/`align`, `TT_ZOOM`,`frozen_zoom`), `src/qnlangc/tests/t60_cmp_ops.rs`.

## Step 1 — `Q(4:zoom_cmp)` lowering (`src/qnlangc/src/lower.rs`, extend T86 `3:cmp` arm; NOT `gates.rs`/`parser.rs`; no `src/qnir*`)
Changed `if name == "3:cmp" && args.len() == 2` to `if matches!(name.as_str(), "3:cmp" | "4:zoom_cmp") && args.len() == 2`, same body:
```
let a = self.value(args[0], None)?;
let b = self.value(args[1], None)?;
return Some(self.emit_signed_cmp(a, b));
```
- `emit_signed_cmp(a,b)` unchanged: **`OP_CMP` tag10 `[a, b, int_pos(0), int_pos(1)]`, `rng=[-1..1]`, `bnd=1`, raw `-1/0/1`, NOT clamped.** `Q(4:zoom_cmp)` previously `E_LOWERING_AMBIGUOUS`; already `BUILTINS_BINARY` + `gates` arity `Some(2)`. 
- **`Q(4:zoom_cmp)` "comparison under minimal-zoom normal form" (docs/qnlang.md §3.2).** QnIR `Exec::Cmp` Zoom branch (`matches!(x,Zoom)||matches!(y,Zoom)`; pre-dispatch `ZOOM_EXP_LO=-4`,`ZOOM_EXP_HI=4`,`ZOOM_MAN_HI=1<<64`, `0<=m`,`m<1<<64`; else `EXPRESSION_TOO_COMPLEX`) + `cmp_under_n` + `zoom_pair` + `normalize_zoom`/`zoom_normalized` `N`. `qnir` Rust == `qnir_ref.py` (`do_CMP`,`_is_zoom`,`cmp_under_n`,`zoom_pair`,`zoom_normalized`). Mixed `Value::Zoom`+`Value::Int` (int→`(v,0)`), two `Value::Zoom`, two `Value::Int`. 
- **`Q(4:zoom_cmp)` not bootstrap-gated; `qir-enc-4` + `qir-enc-5`.** No `src/qnir*` change. No QnLang `Value::Zoom` normalization in `lower.rs` (QnIR applies N). 
- **`zoom(al, z_min)` emits `m=0`.** `zoom` (`NodeKind::Call`, `frozen_zoom`): `args[1]` `z_min`→`z=0`, `QPrim→z=±`, else `0`; `frozen_zoom.insert(id,(0,-z))`; emits `OP_CONST TT_ZOOM m=0 z=-z bnd`. `args[0]` NOT read for mantissa. `m=0 → N(0,z)=(0,0)`. **`scale_leaf`/`align` no-op passthrough.** Pure QnLang `Q(4:zoom_cmp)` can construct `Value::Zoom(0,z)` + `Value::Int`, NOT arbitrary nonzero-`m`/out-of-range zooms (those reject identically at QnIR level; mixed `Value::Zoom`+`Value::Tuple` not QnLang-constructible). 
- **`qir-enc-4` byte stability**: `qir_enc4_existing_program_stays_byte_stable` passed; only added `4:zoom_cmp` to a match; all existing programs byte-identical.

## Step 2 — `t60_cmp_ops.rs::q4_zoom_cmp_returns_exact_trivalent_rust_python_parity` (+122; keep all intact)
`Q(4:zoom_cmp)(a, b) -> out : Qm[-1..1];` (+`emit receipt;`), both `qir-enc-4`+`qir-enc-5`. `lower::lower_with_target`, `gates::check`, `qnir.exe --eval-cbor`, `python src/qnir-py/qnir_ref.py --eval-cbor`. 
1. **two `Value::Zoom`** `zoom(a,z_min)->za`,`zoom(b,z_min)->zb` -> `OP_CMP(10) out=0`. 
2. **mixed `Value::Zoom`+`Value::Int`**: `za` vs `Q(1)`->`-1`; `za` vs `Q(0)`->`0`; `za` vs `-Q(1)`->`1`. 
3. **two `Value::Int`**: `-Q(2)` vs `Q(3)`->`-1`; `Q(4)` vs `-Q(1)`->`1`. 
4. **non-integer `Value::Tuple`**: `Q(4:zoom_cmp)(pa, pa)`, `pa : Q(tuple)<T,T>`, `Q(2:cons)(Q(1),Q(2))->pa`; gates pass + `ok=true`; `EXPRESSION_TOO_COMPLEX` BOTH; no `TypeError`/`EVAL_FAIL`; identical `key_lines`. 
Assert `outcome: SUCCESS` (and `EXPRESSION_TOO_COMPLEX` tuple), `r.b_hat==Some(qnir_bhat)`, `qnir B_hat==qnlangc b_hat`, identical `key_lines` (`B_hat`,`Work(E)`,`outcome`,`n`,`final P1`), `op=CMP(10) out=-1/0/1` in BOTH Rust & Python, `final P1` Rust==Python, **distinct `P1` across `<`,`=`,`>`.** Reused `key`/`p1`/`outcome_of`/`python_cmd`/`repo_path`. 

## Observed pins (read-only scratch matching test; `qir-enc-4`, `--budget 200000`, `SUCCESS`, `qir-enc-4/5`; `Q(4:zoom_cmp)`; Rust==Python; test asserts `r.b_hat`+parity not hardcoded P1)
- two `Value::Zoom` `zoom(a,z_min)`+`zoom(b,z_min)`->`out=0`: `B_hat=52`,`Work(E)=52 U`,`n=8`,`P1=2f34a61783823d6d00b09fe23cfd95572ebd7550dc68d20cd2ecd8888d1d8e40`. 
- `za(0,0)`+`Q(1)`->`-1`: `B_hat=48`,`Work(E)=48 U`,`n=7`,`P1=edb008845d4a134e251cb335ae21a1d0d40fe84dc62329958ed117c959750eb6`. 
- `za(0,0)`+`Q(0)`->`0`: `B_hat=48`,`n=7`,`P1=a0b17e66e00196dc8ff97d3f878066a1f3da42a4baf7f759e1df5920e4c979bf`. 
- `za(0,0)`+`-Q(1)`->`1`: `B_hat=48`,`n=7`,`P1=f5f51262435bd4633dbfed1235f7e8d47508c2fdae7e90fd1d98a4cb9c28c098`. 
- `-Q(2)`+`Q(3)`->`-1`: `B_hat=44`,`n=6`,`P1=c91d5ac96f16dcb0032324589f3b20368ee449c6b48fea8b7a7a862a9a74a413`. 
- `Q(4)`+`-Q(1)`->`1`: `B_hat=44`,`n=6`,`P1=e6ebedfe4ae7c021ffd928649113d4e3f10f26d60be8c4e8413094cc251e93d7`. 
- tuple `Q(4:zoom_cmp)(pa,pa)`->`EXPRESSION_TOO_COMPLEX`, both, `qir-enc-4`+`qir-enc-5`. 
**`zoom(al, z_min)` emits `OP_CONST TT_ZOOM m=0 z=-z`; `m=0`; `N(0,z)=(0,0)`.** 

## Step 3 — staged verification (all waited; real exit codes; hard limits; no UNDECIDABLE)
1. `CARGO_INCREMENTAL=0 cargo test --offline -q --test t60_cmp_ops` (90s): **3/3 `SUCCESS`, EXIT=0** (56 `=`-family + T86 `q3_cmp...` + T87 `q4_zoom_cmp...`). ~11.2s.
2. `--test lower` (90s): **3/3**, EXIT=0. `--test bootstrap` (90s): **7/7** (incl. `qir_enc4_existing_program_stays_byte_stable`), EXIT=0. ~1.5s.
3. Full `CARGO_INCREMENTAL=0 cargo test --offline -q` `src/qnlangc/` ONCE (480s): **89/89 `SUCCESS`, EXIT=0** (88 + T87). ~383.4s. (`src/qnlangc-stage1` tracked unchanged; `PIN_*` working-tree line endings restored; `git diff HEAD` empty.)
4. `src/qnir` (90s): **33/33**, EXIT=0. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`. 
5. `git diff --check`: EXIT=0. (`core.whitespace=cr-at-eol`; `lower.rs`/`t60_cmp_ops.rs`/docs LF no BOM; nothing re-normalized; `src/qnlangc-stage1` not tracked-edited.)

## Frozen artifacts (unchanged)
14-field CBOR `Rec`, `E`, `trace_root`, **84/84**, K/C/B/F27/F6. No `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1`, `src/qnlangc/src/gates.rs`, `src/qnlangc/src/parser.rs`. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 4 — sync
Push text via **MCP `tools.github.push_files`** (GitHub MCP `github` namespace restored at runtime; `cdqn5249`/`cdqn`/`main`); fallback authenticated `git push` with `GITHUB_PERSONAL_ACCESS_TOKEN`. `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD==origin/main` + `git diff HEAD --stat` empty + `git status -s` clean + `git diff --check` EXIT=0.

## Remaining nuance (honest; not T87; no `src/qnir/src`; no `gates.rs`/`parser.rs`; not `UNDECIDABLE`)
- `Q(4:zoom_cmp)` on non-integer `Value::Tuple` -> `EXPRESSION_TOO_COMPLEX` both; no silent-0. Raw `OP_CMP -1/0/1`. Not bool-folded. Out `Qm[-1..1]`. `Q(4:zoom_cmp)` doesn't read `eta`. 
- `Value::Zoom` `m=0` from QnLang `zoom`. Nonzero-`m`/odd/`m<0`/`m>=1<<64`/`z∉[-4,4]` `Value::Zoom` -> `EXPRESSION_TOO_COMPLEX` both (QnIR checks; not pure-QnLang-constructible; not changed). Mixed `Value::Zoom`+`Value::Tuple`: Rust `zoom_pair` panic vs Python; not QnLang-constructible; not T87. 
- Not in T87 (deferred): `Q(metric_dot)` Pair; `Q(2:chirality)` undecidable; `Q(variant)` constructors; `BR/JMP`; `OP_CALL` containers; Python big-int vs Rust `checked_*` i128; Stage-1 emit.

#### `docs/logs/qnlang/t88-variant-constructors.md` -- T88 Q(variant) constructors

# QnLang T88b — `Q(variant)` constructor lowering (`0-arg`, `1-arg`, `multi-arg`, `V::Arm`)

- Date: 2026-12-05
- HEAD before work: `634374254fce2d147d9a16c72e298ac4a38e29d1` (`main == origin/main`, `git diff HEAD --stat` empty; verified; `src/qnlangc-stage1` tracked untouched). (Read-only `D(Task)` G2 + `"built-in call"` diagnostic completed first; earlier T88 attempt reverted.)
- Scope (F19 strict): edit ONLY `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/bootstrap.rs`, `docs/logs/qnlang/t88-variant-constructors.md`, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1`, `src/qnlangc/src/parser.rs`, `src/qnlangc/src/ast.rs`, `src/qnlangc/src/gates.rs`. Keep all existing tests intact (`bootstrap` 7 → +1 = 8). No `src/qnir/src` change. No `Q(match)` change. No `Q(2:cons)` change. 2-try STOP not triggered. No `UNDECIDABLE`.
- Read-only pre-read (Step 0): `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `docs/logs/qnlang/index`, `t87-q4-zoom-cmp-lowering`, `lower.rs`, `bootstrap.rs`.

## Step 1 — `Q(variant)` constructor lowering (`src/qnlangc/src/lower.rs`)
- `Q(match)`.scrut `v`. `Q(match)`. `name=="call"`. 
- **`name == "call" && args.len() >= 2` → `name == "call" && !args.is_empty()`.** (CRITICAL.) **Fixes `Empty()` / `Msg::Empty()` / `Msg::Pair::...()`.** `args[0]` callee `NodeKind::Ident`. Now `args.len()==1`. 
- **`NodeKind::Ident(s)`**: existing `self.refs` → blanket; then **`resolve_variant_arm(s)`.** `arity==0`→`OP_TUPLE k=2 [CONST arm_idx, CONST 0]`; `arity>0`→`E_LOWERING_AMBIGUOUS`. 
- **`NodeKind::Call name=="call"`** `args[0]=Ident(fname)`: **AFTER** `scale_leaf|align|...`,`zoom`,`callee_ids`. `rest=args[1..]`. `c=args.len()-1`. `c!=arity`→`E_LOWERING_AMBIGUOUS`. 
  - `arity==0` (`A()`/`Msg::A()`): `OP_TUPLE k=2 [arm_idx, CONST 0]`. 
  - `arity==1` (`A(e)`/`Msg::A(e)`): `OP_TUPLE k=2 [arm_idx, e_val]`. 
  - `arity>=2` (`A(e1..ek)`): `inner=OP_TUPLE k=k [e1_val..ek_val]`, `OP_TUPLE k=2 [arm_idx, inner]`. 
- **`CONST arm_idx` `bnd >= arm_idx.max(1)`. `OP_TUPLE` `bnd(hi)`.** `emit_arm_idx_const`,`emit_tuple`,`emit_tuple2`. 
- **Registry on `Emitter`, read from `em.p.tops`, NOT `self.refs`** (so callee `mem::take`/restore can't drop it; callee lowering `Q(pattern)/Q(workflow)/Q(falsify)` uses same `em`; no `variants` field needed but read `self.p.tops` each time). NOT in `self.refs`. 
- **`arm_idx` = 0-based declaration order** in `TopKind::Variant`. `arity` = `arm_name_arity` (`A`/`A()`→0, `A(x:T)`→1, `A(x:T,y:U)`→k; top-level-comma, nested `Q(tuple)<..>` counted one). 
- **`V::Arm`** (`qualified_ident` `V::A`): resolves to `(V,Arm)`. `V::A(...)`. **unqualified `Arm` only if unique across all `Q(variant)`s; duplicate unqualified→`E_LOWERING_AMBIGUOUS`; `V::Arm` disambiguates.** 
- `Q(match)`.scrut `v`. `Q(match)`. `name=="match"`. NOT `name=="call"`. `Q(match)`. `NodeKind::Match` arm tag uses match-order today; unchanged. NOT payload-binding. NOT exhaustiveness. 

## Step 2 — `bootstrap.rs::qvariant_constructors_0_1_multi_arg_rust_python_parity` (+1; keep 7 intact)
`Q(variant) Msg { Empty, One(x : u64), Pair(a : u64, b : u64) }`. both `qir-enc-4`+`qir-enc-5`. `Q(match)`. `key_lines`. `eval_parity`. 
- **0-arg:** `Empty`,`Empty()`,`Msg::Empty`,`Msg::Empty()`. 
- **1-arg:** `One(Q(7))`,`Msg::One(Q(7))`; payload `v.1`. 
- **multi-arg:** `Pair(Q(1),Q(2))`,`Msg::Pair(Q(1),Q(2))`; `v.1.0`,`v.1.1`. 
- `Q(match)` per-case minimal arms (Q(match) always evaluates all arm bodies; `v.1.0` on non-Pair panics postulate-v; `Q(match)` unchanged). 
- `SUCCESS`, `r.b_hat==Some(qnir_bhat)`, `qnir B_hat==qnlangc`, identical `key_lines`, distinct `P1`. 
- **arity mismatch:** `Empty(Q(1))`,`One()`,`Pair(Q(1))`→`E_LOWERING_AMBIGUOUS`, `ok==false`, both targets. 

## Observed pins (read-only scratch matching test; `qir-enc-4`,`--budget 200000`,`SUCCESS`,Rust==Python; test asserts `r.b_hat`+parity not hardcoded P1)
- `Empty`+`Q(match){Empty->Q(11);One->Q(1);Pair->Q(2);}`->`Q(11)`: `B_hat=104`,`Work(E)=104 U`,`n=21`,`P1=1c6cfc9b742466be2724dcdd9743559ce8ae5c2e09e6492f9e133796bdfe362c`. 
- `One(Q(7))`+`One->v.1`->`Q(7)`: `B_hat=104`,`n=21`,`P1=0233b5578008d269eae6be511b7b58cf448164e99f7b27cb4c8ea7d1c39c99e3`. 
- `Pair(Q(1),Q(2))`+`Pair->v.1.0+v.1.1`->`Q(3)`: `B_hat=128`,`Work(E)=128 U`,`n=27`,`P1=0d781e429c4ba32742edfe5b842716a33d42d6e56f50b520cc7028420c453205`. 
- `qir-enc-4`+`qir-enc-5`. `boot_loop` `b_hat=222` intact. `qir_enc4_existing_program_stays_byte_stable`. 

## Step 3 — staged verification (all waited; real exit codes; hard limits; no UNDECIDABLE)
1. `CARGO_INCREMENTAL=0 cargo test --offline -q --test bootstrap` (90s): **8/8 `SUCCESS`, EXIT=0** (7 + T88b). 
2. `--test lower` (90s): **3/3**, EXIT=0. `--test split` (90s): **9/9**, EXIT=0. 
3. Full `src/qnlangc/` ONCE (480s): **90/90 `SUCCESS`, EXIT=0** (89 + T88b). ~391.1s. (`src/qnlangc-stage1` tracked unchanged; `PIN_*` working-tree line endings restored.) 
4. `src/qnir` (90s): **33/33**, EXIT=0. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`. 
5. `git diff --check`: EXIT=0. (`core.whitespace=cr-at-eol`; `lower.rs`/`bootstrap.rs`/docs LF no BOM; nothing re-normalized; `src/qnlangc-stage1` not tracked-edited.) 

## Frozen artifacts (unchanged)
14-field CBOR `Rec`,`E`,`trace_root`,**84/84**,K/C/B/F27/F6. No `src/qnir*`,`docs/qnir*`,`docs/qnir_goldens.md`,`docs/_data/glossary`,`docs/index.md`,`src/qnlangc-stage1`,`src/qnlangc/src/parser.rs`,`src/qnlangc/src/ast.rs`,`src/qnlangc/src/gates.rs`. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 4 — sync
Push via MCP `tools.github.push_files` if available, else authenticated `git push` (`GITHUB_PERSONAL_ACCESS_TOKEN`). `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD==origin/main` + `git diff HEAD --stat` empty.

## Deferred `T89` + remaining nuance (honest; not T88b; no `src/qnir*`; no `Q(match)` change; not `UNDECIDABLE`)
- **T89 `Q(match)`:** `Q(variant)` **declaration-index** `arm_idx` (not match-order); arm reordering; **exhaustiveness**; unknown/duplicate/missing arm rejection; **`Q(match)` payload binding** (`A(x) -> ...`, `v.1`...); `V::Arm` arm names; keep `Q(match)` currently `Q(match)`.scrut `NodeKind::Ident`. 
- `Q(variant)` `Q(match)`. `Q(variant)`. `Q(2:cons)`. 
- Python big-int vs Rust `checked_*` i128; `Q(metric_dot)` Pair; `Q(2:chirality)`; `BR/JMP`; `OP_CALL` containers; Stage-1 emit.

#### `docs/logs/qnlang/t89-qmatch-decl-tag-exhaustiveness.md` -- T89 Q(match) exhaustiveness

# QnLang T89 — `Q(match)` declaration-index tag dispatch & exhaustiveness

- Date: 2026-12-06
- HEAD before work: `1be5a53b6e005125b5f4b62fea62a71f96e84c4e` (`main == origin/main`, `git diff HEAD --stat` empty; verified; `src/qnlangc-stage1` tracked untouched). (Read-only `D(Task)` T89 preflight completed first.)
- Scope (F19 strict): edit ONLY `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/bootstrap.rs`, `docs/logs/qnlang/t89-qmatch-decl-tag-exhaustiveness.md`, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1`, `src/qnlangc/src/parser.rs`, `src/qnlangc/src/ast.rs`, `src/qnlangc/src/gates.rs`. Keep all existing tests (`bootstrap` 8 → +1 = 9). No `src/qnir/src` change. 2-try STOP not triggered. No `UNDECIDABLE`.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `docs/logs/qnlang/index`, `t88-variant-constructors`, `lower.rs` (`NodeKind::Match`, `resolve_variant_arm`, `self.types`, `declared_ty`), `bootstrap.rs`.

## Step 1 — `NodeKind::Match` in `src/qnlangc/src/lower.rs`
Variant registry read from `em.p.tops` (`TopKind::Variant`), NOT `self.refs` (callee `mem::take`/restore safe). Helpers `resolve_variant_arm_info(fname)->Option<(variant_name, decl_idx, arity)>`, `variant_arity(name)->Option<usize>` (0-based declared arm order). T88b's `resolve_variant_arm` (ctors) unchanged. 
- **Empty `arms`** → `E_LOWERING_AMBIGUOUS`. 
- **Unknown arm name** (not in any `Q(variant)`) → `E_LOWERING_AMBIGUOUS`. 
- **Duplicate arm name** in same `Q(match)` → `E_LOWERING_AMBIGUOUS`. 
- **Cross-variant arms** (different `Q(variant)`) → `E_LOWERING_AMBIGUOUS`. 
- **Scrut declared-variant mismatch:** `NodeKind::Ident(sname)` + `self.types[sname]` alias-resolved name of a declared `Q(variant)` `S_V` → require `V == S_V`, else `E_LOWERING_AMBIGUOUS`. If scrut is `Q(2:cons)`/`Q(tuple)<...>`/untyped, V inferred from match arms (preserving `boot_loop.qnl` T84). 
- **Exhaustiveness:** `arms.len() == V.arms.len()`; missing arm → `E_LOWERING_AMBIGUOUS`. 
- **`CONST arm_idx` uses `V` DECLARATION index (`decl_idx`)**, NOT `arms.iter().enumerate()`. Raw `OP_CMP(tag == decl_idx, rng=[0..0])`, `MUL(cmp, arm)`, `ADD` guarded results. 
- Existing **all `Q(match)` arms already in declaration order** (`boot_loop`, T84, T88b) → decl_idx == positional idx → **byte-identical**, `boot_loop b_hat=222`, `qir_enc4_existing_program_stays_byte_stable`. 
- No `gates.rs`/`parser.rs` change. `Q(match)` arm grammar still `ident` (no `V::Arm`). 

## Step 2 — `bootstrap.rs::qmatch_reordered_arms_and_exhaustiveness_rust_python_parity` (+1; 8 intact)
`qir-enc-4`/`qir-enc-5`. `eval_parity`, `key_lines`. 
1. **Reordered arms:** `Q(variant) Msg{Empty,One(x:u64),Pair(a,b:u64)}`; `Q(match)(v){Pair->Q(30);Empty->Q(10);One->Q(20);}`; construct `Empty`,`One(Q(7))`,`Pair(Q(1),Q(2))`. Assert `SUCCESS`, `r.b_hat==Some(qnir_bhat)`, identical `key_lines`, **distinct P1** (declaration-tag dispatch, not positional). Also `Q(variant) Step{Hit(o:u64),Miss(o:u64)}` reordered `{Miss->v.1+Q(10);Hit->v.1;}` with both arms `v.1` (no `OP_FIELD` panic on scalar). 
2. **Negative** `E_LOWERING_AMBIGUOUS`, `ok==false`: empty arms; missing arm `{Empty;One}`; duplicate `{Empty;Empty;One;Pair}`; unknown `{Bogus}`; invalid arm count `{Empty;One;Pair;Extra}`; cross-variant `{Empty;Hit}`; scrutinee variant mismatch (`v : Msg` matched with `{Hit;Miss}`). 

## Observed pins (read-only scratch matching test; `qir-enc-4`,`--budget 200000`,`SUCCESS`,Rust==Python; test asserts `r.b_hat`+parity not hardcoded P1)
Reordered `{Pair->Q(30);Empty->Q(10);One->Q(20);}`:
- `Empty`→`Q(10)`: `B_hat=104`,`Work(E)=104 U`,`n=21`,`P1=79aab4984dd59b8a4a8cde59e8a4a51276a5b082ea53f10784e3de7fb00ce3b6`. 
- `One(Q(7))`→`Q(20)`: `B_hat=104`,`n=21`,`P1=3468e708e28e579a20080f4b60b3b29af8d46a738a9e05eda00410cc9e56e0c7`. 
- `Pair(Q(1),Q(2))`→`Q(30)`: `B_hat=112`,`Work(E)=112 U`,`n=23`,`P1=634fe8de6243725e1996bf8b1a684cefc3d804fb896ebadd6ced0efd90e3524d`. 
`boot_loop b_hat=222`. 

## Step 3 — staged verification (all waited; real exit codes; hard limits; no UNDECIDABLE)
1. `CARGO_INCREMENTAL=0 cargo test --offline -q --test bootstrap` (90s): **9/9 `SUCCESS`, EXIT=0** (8+T89). 
2. `--test lower` (90s): **3/3**, EXIT=0. `--test split` (90s): **9/9**, EXIT=0. 
3. Full `src/qnlangc/` ONCE (480s): **91/91 `SUCCESS`, EXIT=0** (90+T89). ~376.1s. 
4. `src/qnir` (90s): **33/33**, EXIT=0. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`. 
5. `git diff --check`: EXIT=0. (`core.whitespace=cr-at-eol`; `lower.rs`/`bootstrap.rs`/docs LF no BOM; nothing re-normalized; `src/qnlangc-stage1` not tracked-edited.)

## Frozen artifacts (unchanged)
14-field CBOR `Rec`,`E`,`trace_root`,**84/84**,K/C/B/F27/F6. No `src/qnir*`,`docs/qnir*`,`docs/qnir_goldens.md`,`docs/_data/glossary`,`docs/index.md`,`src/qnlangc-stage1`,`parser.rs`,`ast.rs`,`gates.rs`. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 4 — sync
Push via MCP `tools.github.push_files` if available, else authenticated `git push` (`GITHUB_PERSONAL_ACCESS_TOKEN`). `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD==origin/main` + `git diff HEAD --stat` empty.

## Remaining nuance (honest; not T89; no `src/qnir*`; not `UNDECIDABLE`)
- `Q(match)` still evaluates ALL arm bodies eagerly (guarded `MUL`/`ADD`); payload binding (`A(x) ->` syntax) not added; `V::Arm` match arms not parsed (`ident` only). `Q(match)` on non-tuple scrut + `v.1.0` can still hit QnIR `FIELD` postulate-v panic (not a `Rejection`). 
- Python big-int vs Rust `checked_*` i128; `Q(metric_dot)` Pair; `Q(2:chirality)`; `BR/JMP`; `OP_CALL` containers; Stage-1 emit.

#### `docs/logs/qnlang/t92-dcc-profile-attenuation-spec.md` -- T92 DCC attenuation specification

# QnLang T92 — DCC Profile & Monotonic Attenuation candidate spec

- Date: 2026-12-06
- HEAD before work: `1f28e1195f8305f6434e019e0815134ec00d9bd7` (`main == origin/main`, `git diff HEAD --stat` empty; verified). Read-only `D(Task)` preflight completed first (Q(dcc) identifiers `d`, `dc`, `dcc0`–`dcc4`; `qir-prof-*` IDs: `golden-1/2`, `ext-containers-1`, `ext-calls-1`, `ext-bootstrap-1`; no existing attenuation/capability-mask convention).
- Status: **Candidate Specification — Not Promoted**; QnLang `[PENDING]`, QnIR `[PENDING]`.

## Strict F19 / allowed edits
Edit/create ONLY `docs/dcc_profile.md`, `docs/logs/OPENCODE_RUNBOOK.md`, `docs/logs/qnlang/t92-dcc-profile-attenuation-spec.md`, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/qnlang.md`, `docs/qnPrimitive.md`, `docs/simemp.md`, `docs/boc.md`, `docs/_data/glossary`, `docs/index.md`. No glossary slugs or `term` tags in the new spec (plain Markdown/backticks). No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 1 — `docs/dcc_profile.md` (`v0.1.0-draft.1`)
- **Axiom 13/14 + `boc.md` §1.1:** new immutable versioned artifact; candidate explicitly tagged; uncalibrated profiles may not cross a SIMEMP gateway or claim `reuse`/`bypass` advantage. No in-place mutation of predecessors.
- **Frozen-core preservation:** `qir-prof-golden-2` bit-for-bit (`gateway=20 U`, `charge[1..16]=4 U`, `trip_ceiling=1`, `s_max=4096`, `c_max=8`, `f_max=64`, `qir-enc-2`); `84/84`, `E=5a438424...15da`, trace `369ada2b...5866`, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a` unchanged.
- **Canonical `P` fields:** `profile_id`; `dependencies` (`Q(use)` sha-256, `deps`/`Π_D`, `ImplicitDeps=0` at sealed gateway); `capabilities` (`enc_max`, `may_emit`, `domains` with `Qchem ∩ {Qs}=∅`, `opt_cap ⊆ {linear,cow,z_min,reuse,bypass}`); `constraints` (`gateway>=20`, `s_max 1..=4096`, `trip_ceiling 1..=4096`, `c_max 1..=8`, `f_max 1..=64`, optional `work_budget`/`leash_max`/`metabolic_cap`); `telemetry_schema` (`calibrated`, `(α_compute,β_bus)`, `τ_t`, `(κ_dcc,κ_t)∈[1,64]`, presets 2/4).
- **Closed registry:** frozen `golden-2`, `ext-containers-1`, `ext-calls-1`, `ext-bootstrap-1` at existing canon bounds; additive `qir-prof-pure-1` (`enc_max=qir-enc-5`, `may_emit=false`, `s_max=1024`, `trip=1`, `c_max=4`, `f_max=32`, `gateway=20`, `opt_cap={}`) and `qir-prof-strict-1` (`enc_max=qir-enc-4`, `may_emit=true`, same ceilings, `opt_cap={}`). Unknown IDs → `REJECTION_BY_GATEWAY` (T93).
- **`Q(dcc)` mapping (T94):** preserve `d`, `dc`, `dcc0`–`dcc4` → target baseline (`qir-enc-4`→`qir-prof-ext-calls-1`; `qir-enc-5`→`qir-prof-ext-bootstrap-1`) so existing fixtures/tests byte-identical; add `dcc_pure_1`→`qir-prof-pure-1`, `dcc_strict_1`→`qir-prof-strict-1`; unregistered ident → Gate 10 `E_GROUNDING_VIOLATION` (ends silent erasure).
- **Monotonic attenuation `P_eff = P_inner ⊓ P_ctx`:** no in-place mutation of `P_inner`. `Deps` union; `enc_max = min`; `may_emit = and` (pure `Library` forces false); `domains = ∩`; `opt_cap = ∩`; `s_max/trip_ceiling/c_max/f_max/work_budget/leash_max/metabolic_cap = min`; `gateway/κ_dcc/κ_t = max`; `calibrated = and`. Rejections: `E_MODAL_OR_DOMAIN_LEAK`, `E_UNDECLARED_TERMINAL_STATUS`, `E_LOWERING_AMBIGUOUS`, `E_SMAX_OR_BUDGET`, `E_GROUNDING_VIOLATION`, `REJECTION_BY_GATEWAY` at sealed gateway with `ImplicitDeps > 0`.
- **`contract_tag` binding:** `Qs/Qphy/Qchem/Qbio/Qlog/budget/leash/metabolic_cap/may_emit` → `P_ctx` fields; no silent drop. **`Q(rsi)` rule:** `strategy(c) ∈ opt_cap(P_eff)`, `calibrated` when `reuse`/`bypass`, `ImplicitDeps=0`, `ΔW_worst(c) <= work_budget(P_eff)` (`boc.md` §7); two-axis `κ_dcc`/`κ_t` predicate from `qnPrimitive.md` §1.15/§5.9 preserved.

## Step 2 — runbook calibration
`docs/logs/OPENCODE_RUNBOOK.md`: full `src/qnlangc` `1x` final gate **`480s` → `540s`**, with measured note: T91 `470.6s` (only `9.4s` margin under old cap); earlier T88b `391.1s`, T89 `376.1s`, T90 `368.2s`, T87 `383.4s`. Re-calibrate if host changes.

## Step 3 — verification
- `git diff --check`: EXIT=0. New/edited docs LF, no BOM; `CONTEXT_BOOT.md` `<= 40` lines UTF-8, no self-hash amend loops.
- No `cargo test` run: doc/spec-only task. Verified baseline at `1f28e11` preserved: `src/qnir` **41/41**, `84/84` goldens + K/C/B/F27/F6, read-only `src/qnlangc` **91/91** (T91).
- Push/sync via MCP `tools.github.push_files` if available, else authenticated `git push` (`GITHUB_PERSONAL_ACCESS_TOKEN`); `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD == origin/main`, `git diff HEAD --stat` empty.

## Deferred
T93 (registry lookup by `V.prof`), T94 (`Q(dcc)` mapping + Gate 10 + `contract_tag` binding), T95+ (monotonic meet + `Q(rsi)` OptCap/calibration enforcement). No source change here.

#### `docs/logs/qnlang/t94-dcc-profile-attenuation-lowering.md` -- T94 DCC attenuation lowering

# QnLang T94 — DCC registry, monotonic attenuation and gates

- Date: 2026-12-06
- HEAD before work: `5518fb3135110de19981c8ecb2af7dbd1f40abcc` (`main == origin/main`, `git diff HEAD --stat` empty; verified; `src/qnlangc-stage1` tracked untouched).
- Scope (F19 strict): edit/create ONLY `src/qnlangc/src/{lib,gates,modules,lower}.rs`, new `src/qnlangc/src/dcc.rs`, `src/qnlangc/tests/dcc_profile.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/dcc_profile.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1/`, `src/qnlangc/tests/fixtures/`. 2-try STOP not triggered. No `UNDECIDABLE`.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `docs/dcc_profile.md`, `docs/logs/qnlang/index`, `docs/logs/qnir/t93-profile-registry-parity`, `src/qnlangc/src/{lib,gates,modules,lower}.rs`.

## Step 1 — implementation
### `src/qnlangc/src/dcc.rs` (new; `lib.rs` exports it)
- `DccProfile { ident, enc_max, may_emit, s_max, trip_ceiling, c_max, f_max, work_budget }`.
- `for_ident`: `d`,`dc`,`dcc0..dcc4` -> baseline (`enc_max=5`, `may_emit=true`, `s_max=4096`, `trip=1`, `c_max=8`, `f_max=64`); `dcc_pure_1` -> (`enc_max=5`, `may_emit=false`, `s_max=1024`, `c_max=4`, `f_max=32`); `dcc_strict_1` -> (`enc_max=4`, `may_emit=true`, `s_max=1024`, `c_max=4`, `f_max=32`); else `None`.
- `enc_rank` (`qir-enc-1..5` -> 1..5), `dcc_ident`/`profile_of`/`set_profile` over `Program.headers`, `attenuate` (`enc_max/s_max/trip/c/f = min`, `may_emit` stays the inner/root's, `work_budget` min of declared), `canonical_ident`, `qnir_name` (pure/strict names, else target-selected calls/bootstrap).

### `src/qnlangc/src/gates.rs`
- `Facts` carries the resolved `dcc`, unconditional `emit_sites`, call-graph `call_edges` with the enclosing `current_callee`.
- **G10:** an unregistered `Q(dcc)` identifier -> `E_GROUNDING_VIOLATION` (ends silent erasure).
- **G13:** `may_emit=false` rejects `emit`, `Q(halt_with)` and `![may_emit(...)]` -> `E_UNDECLARED_TERMINAL_STATUS`.
- **G14:** `S_max` is the profile's value (`1024`/`4096`) for `![budget]`, `trip(K)` and the declared Cartesian loop product `∏(trip_i+1) <= s_max` (the `12`-loop `2^12` case passes at 4096 and rejects at 1024). Call-chain depth is the longest `OP_CALL` chain (NOT the callee count) and `argc` the largest callee parameter count; `depth > c_max` or `argc > f_max` -> `E_SMAX_OR_BUDGET`.
- **Pre-existing gap fixed:** `Facts.loops` was never populated (`NodeKind::Loop` ignored `trip`), so the trip/product ceilings were dead; it is now recorded.

### `src/qnlangc/src/modules.rs`
- `P_eff = P_inner ⊓ P_ctx` across root + all transitive `Q(use)` imports; diamond-cached profile (the `loaded` map now stores `(alias, profile)`).
- The in-memory root header is rewritten to the canonical effective identifier only when attenuation changes it (source text untouched); the importing root keeps its own `may_emit`.
- Imported libraries were already gate-checked before linking, so their `Q(dcc)` registry entry and a `may_emit=false` library's own `![may_emit]`/`Q(halt_with)` are rejected there.

### `src/qnlangc/src/lower.rs`
- Reads the resolved `Q(dcc)` (previously never read) and emits CBOR key 3 from it: baseline keeps `qir-prof-ext-calls-1` (`qir-enc-4`) / `qir-prof-ext-bootstrap-1` (`qir-enc-5`), `dcc_pure_1` -> `qir-prof-pure-1`, `dcc_strict_1` -> `qir-prof-strict-1`.
- `enc_rank(target) > enc_max` -> `E_TARGET_MISMATCH` (strict rejects `qir-enc-5`).

## Step 2 — `src/qnlangc/tests/dcc_profile.rs` (5 tests; existing binaries untouched)
1. `unregistered_dcc_is_rejected` (`Q(dcc) bogus` -> `E_GROUNDING_VIOLATION`).
2. `pure_profile_compiles_without_emit_and_runs` (key 3 `qir-prof-pure-1`, Rust==Python `SUCCESS`, `r.b_hat == qnir B_hat`, identical `key_lines`/`P1`).
3. `pure_profile_rejects_emission` (`emit`, `Q(halt_with)`, `![may_emit(...)]` -> `E_UNDECLARED_TERMINAL_STATUS`).
4. `strict_profile_limits` (key 3 `qir-prof-strict-1` + parity; `qir-enc-5` -> `E_TARGET_MISMATCH`; depth-5 chain -> `E_SMAX_OR_BUDGET`; `2^12` loops -> `E_SMAX_OR_BUDGET`).
5. `use_attenuation_meet` (temp `.qnl` files deleted after; root `d` importing `dcc_strict_1` attenuates: `qir-enc-5` rejected, depth-5 rejected, valid `qir-enc-4` depth-2 succeeds with Rust==Python parity and key 3 `qir-prof-strict-1`).

### Observed pins (read-only scratch, `qir-enc-4`, `--budget 200000`, Rust==Python)
- `dcc_pure_1` without emit: `B_hat=40`, `Work(E)=40 U`, `n=5`, `final P1=d94b476413b7da0f8c705a776198cf6ef672a67c32bc4e21692b7d291cd92cbd`.
- `dcc_strict_1` valid: `B_hat=44`, `Work(E)=44 U`, `n=6`, `final P1=cc66eac04dfcac1816cfa8b8b0004a41234bd58a215503c9084efad162d0e300`.
- Use-attenuated success: parity asserted in-test (`r.b_hat`, `key_lines`, `P1`), no hardcoded numeric pin.

## Step 3 — verification (all awaited; real exit codes; no UNDECIDABLE)
1. `--test dcc_profile` (90s): **5/5, EXIT=0**.
2. `--test modules` (90s): **9/9**; `--test t56_safety_gates`: **4/4**; `--test bootstrap`: **9/9**; all EXIT=0.
3. Full `src/qnlangc/` ONCE (540s): **96/96 `SUCCESS`, EXIT=0** (~379.1s; 91 + 5).
4. `src/qnir` (90s): **44/44**, EXIT=0. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`.
5. `git diff --check`: EXIT=0 (`core.whitespace=cr-at-eol`; CRLF files preserved; new text LF, no BOM).

## Frozen artifacts (unchanged)
`84/84`, K/C/B/F27/F6, `44/44` `src/qnir`. No `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/dcc_profile.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1`, fixture edits.

## Step 4 — sync
Push via MCP `tools.github.push_files` if available, else authenticated `git push`; `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD == origin/main` + `git diff HEAD --stat` empty.

## Remaining nuance (honest)
- The in-memory header rewrite communicates `P_eff`; a mixed attenuation that matches neither pure nor strict canonicalizes to `d` (limits then re-derived at the root). Not exercised by the committed tests.
- `f_max` is enforced on the declared callee parameter count, not a full live-value analysis; `QnIR` keeps its runtime backstop.
- `Q(match)` eager arm evaluation / no payload binding, `Q(metric_dot)` Pair, `Q(2:chirality)`, `BR/JMP`, Python big-int overflow, Stage-1 emit remain deferred.

#### `docs/logs/qnlang/t96-dcc-lattice-fail-closed.md` -- T96 fail-closed DCC lattice

# QnLang T96 — `dcc_pure_strict_1` wiring and fail-closed DCC lattice

- Date: 2026-12-06
- HEAD before work: `6503495fc2733971a6d926e9b0bd893643c0efe0` (`main == origin/main`, `git diff HEAD --stat` empty; verified; `src/qnlangc-stage1` tracked untouched).
- Scope (F19 strict): edit ONLY `src/qnlangc/src/{dcc,modules,lower}.rs`, `src/qnlangc/tests/dcc_profile.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/dcc_profile.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1/`, fixtures. No `gates.rs` change needed. 2-try STOP not triggered. No `UNDECIDABLE`.

## Step 1 — code
### `src/qnlangc/src/dcc.rs`
- `for_ident("dcc_pure_strict_1")` -> `DccProfile::pure_strict()` (`enc_max=4`, `may_emit=false`, `s_max=1024`, `trip_ceiling=1`, `c_max=4`, `f_max=32`).
- `canonical_ident -> Option<&'static str>` over the four closed states:
  - tight + `!may_emit` + `enc_max==4` -> `dcc_pure_strict_1`
  - tight + `!may_emit` + `enc_max>=5` -> `dcc_pure_1`
  - tight + `may_emit` + `enc_max==4` -> `dcc_strict_1`
  - `may_emit` + `enc_max>=5` + `s_max=4096` + `c_max=8` + `f_max=64` -> baseline `d`
  - else `None`.
- `qnir_name -> Option<&'static str>`; the `d` fallback is removed. `d..dcc4` baseline and standalone `dcc_pure_1` (both targets -> `qir-prof-pure-1`) are unchanged.
### `src/qnlangc/src/modules.rs`
- After attenuation, only rewrite the in-memory header when `eff != own_prof`; an unclosed meet returns `E_GROUNDING_VIOLATION` instead of escalating to `d`.
### `src/qnlangc/src/lower.rs`
- Key 3 uses `qnir_name(...)`; an unclosed meet pushes `E_GROUNDING_VIOLATION` (`unclosed DCC profile meet`) and `ok=false` (no CBOR), so no fallback envelope is ever emitted.

## Step 2 — `src/qnlangc/tests/dcc_profile.rs` (+2; existing 5 intact)
1. `pure_strict_standalone_lattice`: key 3 `qir-prof-pure-strict-1` + Rust==Python execution parity; `qir-enc-5` -> `E_TARGET_MISMATCH`; `emit`/`Q(halt_with)`/`![may_emit]` -> `E_UNDECLARED_TERMINAL_STATUS`; depth-5 -> `E_SMAX_OR_BUDGET`; `2^12` loops -> `E_SMAX_OR_BUDGET`.
2. `mixed_meet_fails_closed` (temp `.qnl` deleted after):
   - root `dcc_pure_1` imports `dcc_strict_1` -> key 3 `qir-prof-pure-strict-1` (NOT `d`) with parity success; rejects `emit`, `qir-enc-5`, depth-5, `2^12` loops.
   - root `dcc_strict_1` imports `dcc_pure_1` -> key 3 `qir-prof-strict-1` with parity success (root `emit` preserved); a pure library declaring `![may_emit]` is rejected `E_UNDECLARED_TERMINAL_STATUS`.

### Observed pins (read-only scratch, `qir-enc-4`, `--budget 200000`, Rust==Python)
- `dcc_pure_strict_1` standalone (`Q(1)->a; a+Q(1)->c;`): `B_hat=40`, `Work(E)=40 U`, `n=5`, `final P1=4add528685dec2df0da7472a250c9c0922daec46168b428be541be46be1f23f0`, trace root `04ac75b7...627a9e`.
- Mixed-meet successes are asserted by the parity helper (`r.b_hat`, `key_lines`, `P1`) rather than hardcoded numeric pins.

## Step 3 — verification (all waited; real exit codes; no UNDECIDABLE)
1. `--test dcc_profile` (90s): **7/7, EXIT=0**.
2. `--test modules` (90s): **9/9**; `--test t56_safety_gates`: **4/4**; `--test bootstrap`: **9/9**; all EXIT=0.
3. Full `src/qnlangc/` ONCE (540s): **98/98 `SUCCESS`, EXIT=0** (~523.7s; 96 + 2; under the 540s limit but close).
4. `src/qnir` (90s): **48/48**, EXIT=0. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`.
5. `git diff --check`: EXIT=0.

## Frozen artifacts (unchanged)
`84/84`, K/C/B/F27/F6, `src/qnir` 48/48. No `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/dcc_profile.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1` or fixture edits.

## Step 4 — sync
Push via MCP `tools.github.push_files` if available, else authenticated `git push`; `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD == origin/main` + `git diff HEAD --stat` empty.

## Remaining nuance (honest)
- The fail-closed path is a guard: the four registered profiles are meet-closed, so `E_GROUNDING_VIOLATION` for an unclosed meet is not exercised by a committed test (it would need an out-of-registry profile combination).
- `Q(match)` eager arm evaluation / no payload binding, `Q(metric_dot)` Pair, `Q(2:chirality)`, `BR/JMP`, Python big-int overflow, Stage-1 emit, and the Rust `CONST`/`DIV(MIN/-1)` panic corners remain deferred.

#### `docs/logs/qnlang/t97-qtype-structural-typing.md` -- T97 structural QType typing

# QnLang T97 — structural `QType` + calibrated full-suite timeout

- Date: 2026-12-06
- HEAD before work: `5768fd7e3bad277cf01fd8da02a2914b1de8b8be` (`main == origin/main`, `git diff HEAD --stat` empty; verified). Read-only `D(Session)` + `D(Task)` preflight completed first.
- Scope (F19): edit ONLY `src/qnlangc/src/{qtype,lib,gates,lower}.rs`, `src/qnlangc/tests/qtype.rs`, `docs/logs/OPENCODE_RUNBOOK.md`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnir*`, no `src/qnlangc-stage1` tracked content, no `parser.rs`/`ast.rs`/`modules.rs`/`exposer.rs`. No commit/push (per task). 2-try STOP not triggered. No `UNDECIDABLE`.

## Step 1 — `src/qnlangc/src/qtype.rs` (new; `lib.rs` exports `qtype`)
`pub enum QType`: `UInt{bits}`, `Bool`, `Qm{lo,hi}`, `Qd{lo,hi,scale}`, `Rat{num,den}`, `QLeaf{kappa,z,q,axis}`, `Tuple(Vec)`, `Array{elem,cap}`, `Table{key,val,cap}`, `Blade{axes,elem}`, `Qphy{unit,elem}`, `Sim{a,b}`, `Alias(String)`, `Contract{base,items}`, `Unknown(String)`.
Methods (only the needed set): `parse` (total; `Unknown` on unrecognized syntax; balances `<>`/`()`/`[]`), `resolve` (visited-set alias chase; cycles fail closed to an `Alias`), `bound_hi`, `range`, `tuple_fields`, `array_parts`, `is_known_scalar`.
Legacy semantics preserved exactly, including the quirky `Contract` (`T![...]`) behavior: `bound_hi` keeps only `Qd`/`rat` prefix bounds, `range` is always `None`, `tuple_fields`/`array_parts` delegate to the base (the legacy `strip_prefix` ignored the suffix), and `is_known_scalar` keeps only the prefix-class bases (`Qm`,`Qd`,`rat`,`Qleaf`,`Qphy`,`sim`,`Q(blade)`), never `u64`/`bool`.

## Step 2 — migration
- `gates.rs`: `Facts.types: HashMap<String, QType>`; `resolve_type` = `QType::parse(ty).resolve(types)`; `shape_of_type`/`static_proj_base` resolve structurally; `type_range` = `QType::range`; `is_container_ty` = recursive `has_container`; unit text moved to `Facts.units` (kept out of the structural map); the `qm_bounds`/`tuple_fields`/`is_known_scalar`/`array_parts` string helpers were removed; `width_of` replaced by a `QType::UInt{bits}` match.
- `lower.rs`: `Erased.type_defs: HashMap<String, QType>`; `Emitter.types: HashMap<String, QType>`; `bound_hi` delegates to `QType::bound_hi`; duplicated `cap_of`/`array_parts` removed (`array_parts_of` uses `QType::array_parts`; `cap_any`/`ctor_cap` cover the legacy text-scan uses); `resolve_ty` operates on `QType`.

## Step 3 — `src/qnlangc/tests/qtype.rs` (6 tests)
Differential equivalence against the reproduced legacy oracle over 31 qtype forms (fixtures/spec forms, nested tuples/arrays, `Qd` negative bounds, `Unknown`), plus alias chain, alias cycle (terminates, fails closed), `Contract` suffix preservation (every method vs the oracle), `Qd` negative bounds and `Unknown` totality.

## Verification (all waited; real exit codes; hard limits)
- `--test qtype` (90s): **6/6**, EXIT=0 (~0.7s).
- `--test dcc_profile` (90s): **7/7**, EXIT=0 (~1.2s).
- `--test stage1_emit` (330s): **2/2**, EXIT=0 (~233.8s).
- Full `src/qnlangc/` ONCE (600s): **104/104 `SUCCESS`, EXIT=0 (~385.8s)** (98 + 6 `qtype`).
- Read-only `src/qnir` (90s): **48/48**, EXIT=0 (~2.6s); `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` -> `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS` (~0.7s).
- `git diff --check`: EXIT=0.

Two full-suite regressions were caught and fixed during the migration (honest record): (1) `split::gate_rejects_static_tuple_arity_and_non_tuple_projections` because `shape_of_type` no longer resolved `Q(type)` aliases before reading tuple fields; (2) `t74_nested_call_bhat::nonzero_entry_arg_nested_call_value_and_parity` because a contract-suffixed `Q(array)<...>![...]` lost its legacy `array_parts`. Both targeted reruns pass.

## Runbook calibration
`docs/logs/OPENCODE_RUNBOOK.md`: full `src/qnlangc` `1x` gate **`540s -> 600s`**, recording T96's `523.7s` at `5768fd7` (`16.3s` margin) and the earlier T92 `480s -> 540s` calibration (T91 `470.6s`).

## Frozen artifacts (unchanged)
`84/84`, K/C/B/F27/F6, `src/qnir` 48/48. No `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/qnlang.md`, `docs/dcc_profile.md`, glossary or `docs/index.md` edits.

## Remaining nuance (honest)
- The legacy `Contract` quirks are preserved (not fixed); correcting them would be a versioned semantic change.
- `cap_any` reproduces the legacy first-`cap(` scan order; `ctor_cap` covers the `T|cap(N)` ctor text.
- No commit/push was made (per task); the working tree carries the T97 edits.

#### `docs/logs/qnlang/t98-dcc-fail-closed-fixtures.md` -- T98 DCC fail-closed fixtures

# QnLang T98 — fail-closed DCC lattice fixtures

- Date: 2026-12-06
- HEAD before work: `b0dec9c5d36bf9acc43fe580f80ddcbf88f92756` (`main == origin/main`, clean; verified).
- Scope (F19): edit ONLY `src/qnlangc/tests/dcc_profile.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc/src/` change (no fail-closed bug found), no `src/qnlangc-stage1`, `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/dcc_profile.md`, glossary or `docs/index.md`. No commit/push (per task). 2-try STOP not triggered. No `UNDECIDABLE`.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `docs/dcc_profile.md` §3/§3.1/§4/§4.1, `t96-dcc-lattice-fail-closed`, QnLang index, `dcc_profile.rs`, `dcc.rs`/`modules.rs`/`gates.rs`/`lower.rs`.

## Added tests (`src/qnlangc/tests/dcc_profile.rs`, +3; existing 7 intact)
### `unclosed_meet_and_unknown_dcc_fail_closed`
- Unknown `Q(dcc)` identifiers `bogus`, `DCC_PURE_1`, `dcc_pure_strict_2`, `dcc5`: `dcc::for_ident == None`; Gate 10 `E_GROUNDING_VIOLATION`; the real CLI `--check` exits non-zero and prints `E_GROUNDING_VIOLATION`; `--emit-qir` exits non-zero and **creates no `.cbor`** (never a `d` fallback envelope).
- Unclosed meet `attenuate(baseline, dcc_pure_1)` (root `d` importing a pure library): `modules::load_program` returns `E_GROUNDING_VIOLATION` (no canonical lattice member), never `d`.
### `use_meet_table_matches_declared_lattice`
Mixed-meet `Q(use)` compositions over `{baseline, dcc_pure_1, dcc_strict_1, dcc_pure_strict_1}`; each case asserts the effective header ident and the resolved `may_emit`/`enc_max` (falsifiable, no escalation):
| root ⊓ lib | effective | may_emit | enc_max |
|---|---|---|---|
| d ⊓ d | d | true | 5 |
| d ⊓ strict | dcc_strict_1 | true | 4 |
| d ⊓ pure | **E_GROUNDING_VIOLATION** (unclosed) | — | — |
| d ⊓ pure-strict | dcc_strict_1 | true | 4 |
| pure ⊓ strict | **dcc_pure_strict_1** | false | 4 |
| strict ⊓ pure | dcc_strict_1 | true | 4 |
| pure ⊓ pure | dcc_pure_1 | false | 5 |
| pure-strict ⊓ pure | dcc_pure_strict_1 | false | 4 |
| pure-strict ⊓ strict | dcc_pure_strict_1 | false | 4 |
| pure ⊓ pure-strict | dcc_pure_strict_1 | false | 4 |
| strict ⊓ strict | dcc_strict_1 | true | 4 |
### `pure_library_with_may_emit_rejects_cleanly`
A `dcc_pure_1` library declaring `![may_emit(receipt)]` is rejected by its own gates with `E_UNDECLARED_TERMINAL_STATUS` (importing root is `dcc_strict_1`).

Every assertion names a specific diagnostic code or a specific rejected/effective state; none is merely "does not panic".

## Verification (all waited; real exit codes; hard limits)
- `--test dcc_profile` (90s): **10/10**, EXIT=0 (~0.5s).
- Full `src/qnlangc/` ONCE (600s): **107/107 `SUCCESS`, EXIT=0 (~378.5s)** (104 + 3).
- Read-only `src/qnir` (90s): **48/48**, EXIT=0. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`.
- `git diff --check`: EXIT=0.

## Frozen artifacts (unchanged)
`84/84`, K/C/B/F27/F6, `src/qnir` 48/48. No `src/qnlangc/src` edit, no `src/qnir*`, no frozen-spec edit.

## Remaining nuance (honest)
- The lower-level defensive `E_GROUNDING_VIOLATION` branch (an unclosed profile reaching `lower`) is not reachable through a registered `Q(dcc)` ident; the unclosed-meet path is exercised at the `modules` boundary instead.
- `Q(match)` eager arm evaluation, `Q(metric_dot)` Pair, `Q(2:chirality)`, `BR/JMP`, Rust `CONST`/`DIV(MIN/-1)` panic corners, Stage-1 emit remain deferred.

#### `docs/qs_history.md` -- Qs history receipt lineage

# Qs History — Vision and Proposal for Historical Anchoring in the Qn Universe

| Field | Specification |
|---|---|
| **Document Title** | Qs History — Vision and Proposal for Historical Anchoring in the Qn Universe |
| **Version** | 0.2.0 |
| **Last Updated** | 2026-11-19 (Bao Loc, Vietnam) |
| **Author** | Christophe Duy Quang Nguyen |
| **License** | [Scaling Source License (SSL) 1.0](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |
| **Status** | Sealed §1–§2 Anchor Grounding Classes (Q5); §3–§8 remain Vision and Research Proposal (CANDIDATE) |

---

## Revision Record (v0.2.0)

Under **Axiom 13** this is a new versioned artifact; the v0.1.2 proposal text and all prior reasoning are preserved, with status fences added rather than historical text deleted. **`Q5` (Grounding-Class Sealing) has fired** on the Standing Governance Queue's trigger `Deterministic measurement runs available`. The deterministic evidence is of record in [`docs/logs/qnir/qo17-part1-layer0-calibration.md`](/logs/qnir/qo17-part1-layer0-calibration.html) — the `QO-17` Part 1 Layer-0 calibration against `441b73f` — and in [`docs/logs/qnir/phase1-draft31-stabilization.md`](/logs/qnir/phase1-draft31-stabilization.html) — the draft.31 stabilization wave and its six artifact runs.

This version seals **§1 (One Arrow, Two Predicates)** and **§2 (Anchor Grounding Classes: the I / P / S witness ladder)**, and seals the glossary entries `q-anchor` and `grounding-class` in `docs/_data/glossary/architecture.yml`. **§3 (`Source-Receipt Invariant`), §4 (`Calendar Projection Contracts`), §5 (`Historical Anchor Artifact`), and §6–§8 (`Qs History Library` and the remaining open questions) remain `CANDIDATE`**: their Section 8 triggers have not fired, and none of their text is sealed by this version. The four coined slugs (`grounding-class`, `calendar-projection-contract`, `historical-anchor-artifact`, `qs-history-library`) are registered in `terms_used`; sealing is limited to the two named above, and no new glossary-term includes are introduced.

---

## Purpose and Epistemic Stance

This document consolidates the propositions advanced during the October 2026 design consultation on historical anchoring, time-situating, and cross-node consensus of Q(anchor) entities. It is written in the same exploratory register as [`docs/chronosa.md`](/chronosa.html): an operational thesis, not a finalized engineering specification, and not a formal mathematical proof.

Every design element proposed below carries the explicit status of a **candidate artifact** under **Axiom 14** ([`docs/qs.md`](/qs.html) §6): it remains subject to deterministic measurement against the declared simemp constraints, to selection under the boc-policy, and to eventual sealing through a Q(rsi) recursive loop at implementation time. Nothing in this document redefines, amends, or overrides any existing canonical specification. Where a proposition is already grounded in existing canon, the grounding is cited; where it is genuinely new, it is marked as an unregistered proposed term that is deliberately **not** yet defined in the glossary.

**Mixed status (v0.2.0).** The blanket candidate-status statement above now applies to §3–§8 only: §1 and §2 are sealed canon under `Q5`, and their glossary entries `q-anchor` and `grounding-class` carry sealed status in `docs/_data/glossary/architecture.yml`.

In accordance with computational-consistency, the validity claimed for these propositions is internal consistency within declared finite boundaries. The purpose of this document is to preserve the reasoning chain of the consultation so that future implementation work, or a Q(rsi) optimization loop, can measure and select among the recorded candidates rather than reconstruct them from conversation history.

---

## 1. Background: One Arrow, Two Predicates

**Status (v0.2.0).** Sealed canon under `Q5` (see the Revision Record). The distinction below is no longer a proposal: the consultation's derivation is preserved as recorded, and the two-predicate reading of `Q(anchor)` is canon.

The existing canon already fixes the temporal spine of the qn universe. Every discrete Q(event) is indexed along a strictly monotonic causal-arrow whose birth order runs from the Q(0) genesis origin through the Q(1) unit and the inductive single digits ([`docs/abstractionLayers.md`](/abstractionLayers.html) §3.5). Onboarding constructs this spine locally: the six-stage gateway of [`docs/q0_q1.md`](/q0_q1.html) §2 transitions the node from the Layer 0 physical substrate to governed Layer 1 across a simemp-gateway, harvesting entropy, parameterizing the Inner Ring, assembling the genesis object, and sealing it into an immutable lifecycle state. The single digits are then born constructively along axis d1 via the discrete Successor Morphism S ([`docs/q2_q9.md`](/q2_q9.html) §2).

Within this spine, the canon carries the Q(anchor) notion under one glossary definition ([`docs/_data/glossary/architecture.yml`]): a governed Qn artifact possessing high causal centrality within the lineage DAG, protected via abstract DCC contracts and structural-indirection to prevent cascading dependency invalidation. The observation recorded by the consultation is that this single notion quietly covers two distinct predicates — a distinction sealed as canon in v0.2.0 (`Q5`):

1. A **structural predicate**: out-cone centrality, formalized in [`docs/qm.md`](/qm.html) §8 as a threshold condition on the dependency DAG. It is computable locally from the lineage graph alone and requires no external witness.
2. An **epistemic predicate**: grounding — the manner in which an artifact's asserted invariant is connected to reality. This predicate already appears across the canon in several forms: Layer 0 calibration of physical anchor contracts, the epistemic-anchorage spectrum of [`docs/qs.md`](/qs.html) §4, the historical-calibration-benchmark, and the shared-landmark sheaf gluing of [`docs/chronosa.md`](/chronosa.html) §3.1.

The consultation claims **no contradiction** in the existing canon. It records only that, at the time of the consultation, the two predicates were not yet explicitly distinguished, and it proposed below the vocabulary for distinguishing them — the vocabulary sealed in v0.2.0 (`Q5`). Under the no-implicit-rule, making an implicit distinction explicit is a lawful, non-invasive refinement.

---

## 2. Proposition 1 — Anchor Grounding Classes

**Status (v0.2.0).** Sealed canon under `Q5`. The classes and the witness ladder below carry sealed canon status; the consultation's proposal register is preserved as the derivation of record.

Every Q(anchor) declares **two** predicates instead of one:

- The **structural predicate**, unchanged from existing canon: out-cone centrality at or above the declared threshold.
- The **epistemic predicate**, newly named: a **grounding class**, taking one of three values.

| Class | Name | Source structure | Witness | Consensus mechanism |
|---|---|---|---|---|
| **I** | Invariant | One deterministic rule, executed by many | Self (local genesis receipt) | Deterministic re-derivation; agreement is forced, not negotiated |
| **P** | Physical | One shared nature, measured by many | Physics (local signed calibration receipts) | Independent calibrations converge within declared tolerance envelopes |
| **S** | Social | One event, witnessed by many | Swarm (quorum attestation) | Sheaf gluing on shared landmarks within the historical-horizon |

Class I anchors are born from procedures rather than events: every node executing the same deterministic derivation from its own Q(1) arrives at structurally identical artifacts — same contracts, same indices, same centrality profile. Under dependencies-determinism, agreement on the derivation is forced by determinism itself. The genesis of such anchors is **self-witnessed**: the node emits its own node genesis receipt ([`docs/q0_q1.md`](/q0_q1.html) §6.1), and no external witness is possible or required. Class P anchors are calibrated against Layer 0 measurements, each node measuring its own substrate; their tolerance envelopes are proposed to be declared inside the anchor's DCC contract rather than negotiated at runtime, so that consensus reduces to envelope satisfaction. Class S anchors are genuine historical contingencies and carry the full historical-horizon discipline described in Section 5.

The classes resolve the apparent paradox of consensus without shared events. Genesis instances are strictly local — the canon already requires that no universal global zero be admitted:

$$\forall\, A \neq B \implies Q(0)_A \neq Q(0)_B$$

([`docs/q0_q1.md`](/q0_q1.html) §3). What all nodes share is never the token; it is the **schema**: the role contract, the birth index, the invariant the anchor commits to. Consensus is on the schema, never on the token. The three classes form a witness ladder — self, then physics, then swarm — and it is observed that this ladder is also a complexity ladder: each rung buys consensus over a wider scope at a higher evidentiary cost.

The class names (grounding class, Classes I/P/S) were unregistered proposed terms at the time of the consultation, with glossary registration deferred to the integration phase (Section 8). As of v0.2.0 (`Q5`) they are sealed: `q-anchor` and `grounding-class` carry sealed canon status in `docs/_data/glossary/architecture.yml`, while `calendar-projection-contract`, `historical-anchor-artifact`, and `qs-history-library` remain `CANDIDATE` until their respective Section 8 triggers fire.

---

## 3. Proposition 2 — The Source-Receipt Invariant

It is proposed that every governed Qn artifact declare an explicit pair:

**(content modality, source class)**

where the content modality is drawn from the existing epistemic-anchorage spectrum ([`docs/qs.md`](/qs.html) §4), and the source class expresses where the artifact's asserted content ultimately anchors. The invariant requires that the source receipt chain terminate in physically receipted reality events: Layer 0 sensor or artifact receipts for empirical content, algebraic closure receipts for constructive content, and — for contextually sealed creative content — the author-identity and publisher-receipt anchoring already mandated by [`docs/qs.md`](/qs.html) §4.2.

The invariant extends the existing statement-level rejection rule to the artifact level. [`docs/qs.md`](/qs.html) §4.1 already bars an assertion from claiming empirical truth through latent probability alone, emitting a rejection receipt when lineage is absent. The proposed extension applies the same firewall to composite artifacts and worlds: no unsourceable fiction, no unsourced anchor, no history-less constant.

Two cautions are recorded, and they are binding on any future implementation:

1. **Payload sovereignty is untouched.** The invariant governs artifacts that cross the simemp-gateway as governed objects of the licensed-work. Sovereign human Payloads remain uninspected behind the safe-harbor air gap ([`docs/abstractionLayers.md`](/abstractionLayers.html) §3.1). Where a creative work is declared as a governed MODAL_NARRATIVE artifact, its anchoring to author identity and publisher receipt is **declared by its author**, not extracted by inspection.
2. **Simulation modality is two-faced.** A simulation's execution is MODAL_CONSTRUCTIVE (deterministic algebraic closure), while its claims *about reality* are MODAL_HYPOTHESIS until physically falsified. The pair declaration makes this distinction explicit rather than leaving it implicit, in accordance with the no-implicit-rule.

---

## 4. Proposition 3 — Calendar Projection Contracts

The canon admits exactly one time: the local causal-arrow. Distributed state ordering relies on causal chaining "rather than external wall-clock synchronization" ([`docs/simemp.md`](/simemp.html)), and common knowledge across asynchronous nodes is established through acyclic causal message chains, not shared clocks ([`docs/chronosa.md`](/chronosa.html) §3.2). Human calendars are therefore proposed **not as parallel time systems** but as **projections**: deterministic mappings between calendar coordinates and intervals of the local causal index, hosted at the Qs layer in the same manner that the canon's domains project orthogonally across the execution core ([`docs/abstractionLayers.md`](/abstractionLayers.html)).

It is proposed that a **Calendar Projection Contract** declare three components:

| Component | Proposed class | Nature |
|---|---|---|
| Rule (leap algorithms, month arithmetic, week conventions) | Class I | Deterministic, re-derivable algorithm; constructive once the epoch is fixed |
| Epoch (coordinate zero: Gregorian year 1, Hijra 622 CE, Unix epoch, J2000.0, and others) | Class S | A human convention-adoption event, multi-source by nature |
| Resolution envelope (day, second, leap-second tolerances) | Declared field | A declared bound inside the contract, never negotiated at runtime |

Under this anatomy, a calendar such as the Gregorian system is a Class S genesis that matured into Class I operation: born from a contested, multi-jurisdiction convention process spread across centuries, yet today re-derivable deterministically by any node from its published rule. This is the witness ladder of Section 2 observed in a single historical object.

On placement, the consultation enumerated candidates under the boc-policy. Hard-coding calendars into runtimes or compilers was assessed as a rigid implementation micro-choice, contrary to the minimal-necessary-invariants principle ([`docs/q0_q1.md`](/q0_q1.html) §1); per-node ad-hoc definitions fail consensus. The surviving candidate — proposed here — is a **canonical library of versioned, DCC-contracted calendar artifacts**, loaded post-seal and on demand within the metric-envelope, honoring local-first budgets. Calendar contracts declare their components inside a dcc-profile, consistent with the structural-indirection discipline: calendars are swappable cultural conventions, not runtime constants.

---

## 5. Proposition 4 — The Qs History Library

It is proposed that the Qn universe maintain a **Qs History Library**: a canonical, versioned collection of modality-typed **historical anchor artifacts**, each recording a past human event, its sources, and its spatiotemporal situation. The library is proposed as the concrete shape of the consensus-history ingestion capability noted as an open gap during the consultation (recorded internally as GAP2): the mechanism by which consensus past events may be loaded **after** node sealing, in complement to a QnLang compiler or CDQN runtime, without violating the Axiom 4 requirement that every local artifact trace to its local genesis origin.

A proposed anatomy for the historical anchor artifact:

```
 ┌───────────────────────────────────────────────────────────────────────┐
 │ HISTORICAL ANCHOR ARTIFACT (proposed anatomy, State: CANDIDATE)       │
 ├───────────────────────────────────────────────────────────────────────┤
 │ ArtifactType      : HIST_ANCHOR (proposed class)                      │
 │ ContentModality   : per claim decomposition (docs/qs.md §4 spectrum)  │
 │ SourceClass       : I, P, or S (proposed grounding class)             │
 │ SourceReceipts    : unbroken chain to Layer 0 artifacts or sealed     │
 │                     library records                                   │
 │ CalendarSituation : projected via a declared Calendar Projection      │
 │                     Contract (Section 4)                              │
 │ SpatialSituation  : local Qm frame coordinates                        │
 │ Witnesses         : lineage-disjoint root subtree list (Section 6)    │
 │ LifecycleState    : CANDIDATE, SEALED, or QUARANTINED                 │
 └───────────────────────────────────────────────────────────────────────┘
```

Access is proposed in four tiers, each honoring local-first and budget discipline:

1. **The canonical library** holds the versioned artifacts with their full source receipt chains.
2. **Local nodes** hold anchor contracts and working sets within declared metric-envelope budgets — never the full archive. A node may operate air-gapped with zero history; the library loads post-seal, on demand, exactly when an intent-contract requires situating or attributing.
3. **AI agents** inherit scope through the intent contract's epistemic whitelist. Without a loaded historical anchor, an agent's historical assertion has no parent lineage receipts and falls to the gateway as an unanchored claim ([`docs/qs.md`](/qs.html) §4.1); with the library, the agent **cites** the artifact instead of generating from latent weights.
4. **Chronosa**, barred from every Inner Ring, sees only the public layer: local historical records glue where they agree on shared landmarks — calendar coordinates, attribution anchors, artifact commitments — satisfying the sheaf gluing condition ([`docs/chronosa.md`](/chronosa.html) §3.1). The consensus history is then the global section of this history sheaf.

**Worked example — the constant e.** The invariant face is already canon: the transcendental constant exists as a nullary continued-fraction generator under `OP_CF` ([`docs/qexpr.md`](/qexpr.html) §3.2, §4.3), with partial convergents carrying a strictly bounded remainder and evaluation on demand at declared zoom z and budget, halting early under terminal-exactness. Deterministic evaluation at a declared precision yields bit-identical results on every cdqn node — a Class I grounding in the sense of Section 2, requiring no history whatsoever. Intermediate collapse results may be cached as content-addressed Q(dataStruc) artifacts tagged with their derivation lineage, always re-derivable.

The discovery face is historical. A historical anchor artifact for the publication of the treatise that established the constant's notation would record: the artifact provenance chain (printed copies, library holdings, digitizations — each transfer physically receiptable at Layer 0), the calendar situation via a Gregorian projection contract, the spatial situation in local Qm frames, and the attribution witnesses as a multi-source list within the historical-horizon. Claims about the artifact's existence are empirical; claims reconstructed from correspondence remain hypotheses; anecdotes remain sealed narrative. The machine does not remember the mathematician; it **cites** him through a receipted lineage — which is the only form of historical knowledge the Qn universe admits.

---

## 6. Proposition 5 — The Anti-Poisoning Ingestion Firewall

The library can be alimented only by petition through gates. Publicly reported incidents in which machine-generated statistical pages were laundered into news outlets, peer-reviewed publications, and financial reports through iterative citation (so-called citation laundering) motivate this section. In the Qn universe such an attack is assessed as follows:

1. A fabricated statistic claiming empirical truth without lineage receipts is an unanchored assertion and is rejected at the first gateway crossing ([`docs/qs.md`](/qs.html) §4).
2. Its arrival into financial registers is barred by the contextual containment of creative and ungrounded content ([`docs/qs.md`](/qs.html) §4.2).
3. Citation laundering itself is assessed as **causally impossible** under the proposed counting rule: sources are counted as **lineage-disjoint root subtrees** in the polyroot forest ([`docs/chronosa.md`](/chronosa.html) §1.4), never by citation count or pseudonym count. Laundering adds descendants to a poisoned root; it cannot manufacture independent origins. An entire laundering cascade descending from one fabricated artifact counts as **one** source.

It is proposed that library ingestion pass five gates, each a governed operation emitting its own receipt:

| Gate | Canon root | Threat addressed |
|---|---|---|
| 1. Lineage | Axioms 4 and 5; causal hash chains | Records lacking an unbroken receipt chain to Layer 0 artifacts or sealed library records |
| 2. Modality ceiling | epistemic-anchorage spectrum | Modality smuggling: each atomic claim is typed at the highest modality its receipts support |
| 3. Independence quorum | Multi-source genesis; threshold quorum | Sybil floods and citogenesis: anchor-grade records require multiple sources with lineage-disjoint roots |
| 4. Sheaf gluing | Shared-landmark gluing | Records disagreeing with receipted overlapping records; such records enter a `QUARANTINED` lifecycle state with a challenge receipt, remaining visible as recorded challenges |
| 5. Append-only immutability | SEALED lifecycle; structural-indirection | Rewrite attempts: sealed artifacts never mutate; corrections arrive as counter-receipts and migration receipts. History is never rewritten; it is re-witnessed |

Residual threats are recorded honestly. Collusion across genuinely distinct roots remains an open challenge, in direct continuity with the hub-collusion resistance challenge of [`docs/chronosa.md`](/chronosa.html) §8.5; its mitigation is economic and physical, since fabricating Layer 0 artifact provenance costs real-world work, and forging contemporary sensor receipts requires breaking post-quantum signatures across the dual-ring-pqc-boundary, whose private root keys never leave the Inner Ring. Slow poisoning of deep history is capped by the historical-horizon: admitted poison can only ever occupy hypothesis or firewalled narrative modalities, with bounded grounding and no path to actuation. Finally, because every gate is itself a governed operation, the firewall as a whole is a legitimate candidate for optimization by a future Q(rsi) loop under strict semantic invariance.

---

## 7. Relation to Existing Canon

The following table records, for each proposed element, whether it is already grounded in canon or genuinely new. No proposition herein redefines existing canon; newly named concepts are unregistered proposed terms pending glossary integration, except `q-anchor` and `grounding-class`, which are sealed as of v0.2.0 (`Q5`); the remaining coined terms stay `CANDIDATE`.

| Proposed element | Status | Canon grounding |
|---|---|---|
| Causal Arrow as sole time; calendars as projections | Grounded | [`docs/simemp.md`](/simemp.html); [`docs/chronosa.md`](/chronosa.html) §3.2 |
| Birth order and constructive digit genesis | Grounded | [`docs/abstractionLayers.md`](/abstractionLayers.html) §3.5; [`docs/q2_q9.md`](/q2_q9.html) §2 |
| Structural centrality predicate of Q(anchor) | Grounded | [`docs/qm.md`](/qm.html) §8; glossary `q-anchor` |
| Epistemic modality spectrum and statement rejection | Grounded | [`docs/qs.md`](/qs.html) §4 |
| Sheaf gluing on shared landmarks; threshold quorum | Grounded | [`docs/chronosa.md`](/chronosa.html) §1.1, §3.1 |
| Polyroot forest; lineage-disjoint independence | Grounded | [`docs/chronosa.md`](/chronosa.html) §1.4 |
| Historical horizon modality discipline | Grounded | Glossary `historical-horizon`; [`docs/qlog.md`](/qlog.html) |
| QUARANTINED lifecycle and receipt taxonomy | Grounded | [`docs/abstractionLayers.md`](/abstractionLayers.html) §3.6 |
| Transcendental constants as nullary generators | Grounded | [`docs/qexpr.md`](/qexpr.html) §3.2, §4.3 |
| Q(rsi) candidate pipeline and sealing | Grounded | [`docs/qs.md`](/qs.html) §6 |
| **Anchor Grounding Classes (I/P/S), dual predicate** | **New** | Generalizes [`docs/q2_q9.md`](/q2_q9.html) §2.3 genesis/verification boundary |
| **Tolerance envelopes declared in Class P contracts** | **New** | Consistent with metric-envelope ceiling discipline |
| **Source-Receipt Invariant** | **New** | Extends [`docs/qs.md`](/qs.html) §4.1 to artifacts |
| **Calendar Projection Contracts** | **New** | Extends the domain-projection architecture |
| **Qs History Library and artifact anatomy** | **New** | Concrete shape of the consensus-history ingestion gap |
| **Anti-Poisoning Ingestion Firewall (five gates)** | **New** | Composes existing canon mechanisms under one pipeline |

---

## 8. Open Questions and Integration Queue

All items below remain in `CANDIDATE` status. Sealing of any item occurs exclusively through the candidate pipeline of [`docs/qs.md`](/qs.html) §6 — deterministic measurement, BOC selection, Q(rsi) sealing — at implementation time or under a dedicated optimization loop.

1. **Calibration wiring.** The mandatory historical-calibration-benchmark is defined in the glossary and is now wired as a non-mutating CANDIDATE proposition at [`docs/q0_q1.md`](/q0_q1.html) §2.7 — a post-seal Class P grounding event that adds no stage to the six-stage onboarding state machine — closing this queue item; the wiring remains subject to deterministic measurement and BOC selection at implementation time.
2. **Ingestion pipeline codification.** The firewall of Section 6 is the proposed shape of the post-seal consensus-history ingestion capability, and its operational semantics (gate ordering, quorum thresholds, challenge resolution) are now proposed in [`docs/history_library.md`](/history_library.html) §5; the item remains open until the pipeline passes deterministic measurement and its threshold values are declared, as tracked by items 1–2 of that document's §7.
3. **Event frame definition.** The spatiotemporal coordinate frame of a discrete Q(event) — causal index, d-axes, zoom, causal-horizon cone — is used implicitly across the canon but not yet codified as a single frame definition.
4. **Receipt and intent duality.** The complementary temporal roles of the node genesis receipt (backward-looking sealing) and the intent contract (forward-looking delegation) are exercised throughout the canon but not yet named as a duality.
5. **Glossary registration.** The proposed terms — grounding class, source class, calendar projection contract, historical anchor artifact, ingestion gate — were registered as CANDIDATE glossary entries (together with the Qs History Library), closing the deliberate deferral. As of v0.2.0 (`Q5`), `grounding-class` is sealed together with `q-anchor`; `calendar-projection-contract`, `historical-anchor-artifact`, and `qs-history-library` remain `CANDIDATE` pending the candidate pipeline of [`docs/qs.md`](/qs.html) §6 and their respective Section 8 triggers. `source class` and `ingestion gate` remain unregistered vocabularies inside the still-candidate propositions of §3 and §6.

A proposed integration order, subject to the author's decision: the Source-Receipt Invariant first, as it grounds the library and calendar propositions; the History Library and Calendar Projection Contracts second; the onboarding calibration stage third.

---

## 9. License Alignment

This proposal is part of the licensed-work and aligns with the Scaling Source License (SSL) 1.0:

- **Attribution:** Any implementation or research derivative referencing this document must preserve the canonical paternity-reference.
- **Open-Core Research:** Exploratory research and academic derivations of the propositions herein remain royalty-free under Non-Scaling Open Access, governed by the Open Core Invariants.
- **Safe Harbor Integrity:** The Qs History Library is designed to operate as technical infrastructure of the licensed work. It exercises no editorial control over, and acquires no intellectual property in, sovereign human Payloads.

## Part IV -- Spec Traceability Matrix & Honest Token Verification

### IV.1 Traceability matrix (one row per specification)

| Specification | Version at baseline | Disposition in this dossier | Frozen bytes changed |
|---|---|---|---|
| `simemp.md` | v1.4.2 | Part II.1 verbatim | none |
| `boc.md` | v0.4.3 | Part II.2 verbatim, sections 12 and 13 included | none |
| `qnPrimitive.md` | v1.4.2 | Part II.3 verbatim, section 5.9 included | none |
| `abstractionLayers.md` | v1.9.x | sections 3.6 and 4.4 verbatim in II.4; overview resumed in II.18 | none |
| `qm.md` | v1.4.2 | Part II.5 verbatim | none |
| `qs.md` | v1.3.3 | Part II.6 verbatim | none |
| `qlog.md` | v1.2.1 | Part II.7 verbatim | none |
| `qphy.md` | v1.1.1 | Part II.8 verbatim | none |
| `qchem.md` | v1.0.4 | Part II.9 verbatim | none |
| `qbio.md` | v1.0.3 | Part II.10 verbatim | none |
| `qnir_semantics.md` | draft.8.5.1 | Part II.11 verbatim | none |
| `qnir_accounting.md` | draft.8.3.1 | Part II.12 verbatim | none |
| `qnir_containers.md` | draft.34.1 | Part II.13 verbatim | none |
| `qnir_calls.md` | draft.36.1 | Part II.14 verbatim | none |
| `qnir_bootstrap.md` | draft.37 | Part II.15 verbatim | none |
| `qnlang.md` | v0.1.0-draft.7 | Part II.16 verbatim, section 4 EBNF complete | none |
| `dcc_profile.md` | v0.1.0-draft.2 | Part II.17 verbatim | none |
| Stage-1 `.qnl` sources | baseline | Part II.19 verbatim | none |
| `q0_q1.md`, `q2_q9.md`, `qnir.md`, `qnir_conformance.md`, `qnir_commitments.md`, `qnir_goldens.md`, `qs_history.md`, `qstructures.md`, `qm_calculus.md`, `qm_geometry.md` | baseline | resumed in II.18 with exact invariants and digests | none |

### IV.2 Token verification

Markdown `o200k_base` tokens: 225560. PDF-extracted `o200k_base` tokens: 212971 (target band 200,000-240,000). The measurement uses `tiktoken.get_encoding('o200k_base')` over the complete Markdown text and over the text extracted from the rendered PDF with `pypdf`. No synthetic review appendices or token-padding loop were used; the v0.6 `R-001` through `R-052` appendix family is explicitly retired and replaced by the traceability matrix above.

### IV.3 Disposition requested

The reviewer is asked to return ACCEPT WITH FINDINGS, REVISE AND RESUBMIT, or HOLD, strictly on the four review requests in Part I. No promotion of QnIR or QnLang is requested.

#### `cbor.qnl`

```text
Q(dcc) d;
Q(kappa) dyadic;
Q(domain) Qm;
Q(mode) L0;


Q(pattern) cbor_uint_head(v : u64) -> u64 ![may_emit(receipt)] {
  Q(band)(v, Q(23)) -> r : u64;
  -> r
}

Q(pattern) cbor_uint_hi_lo(v : u64) -> u64 ![may_emit(receipt)] {
  Q(bshr)(v, Q(8)) -> hi : u64;
  Q(band)(hi, Q(255)) -> hb : u64;
  Q(band)(v, Q(255)) -> lo : u64;
  Q(bshl)(hb, Q(8)) -> his : u64;
  his + lo -> r : u64;
  -> r
}

Q(pattern) cbor_byte_header(len : u64) -> u64 ![may_emit(receipt)] {
  Q(bshl)(Q(2), Q(5)) -> major : u64;
  major + len -> h : u64;
  -> h
}

Q(pattern) cbor_array_header(count : u64) -> u64 ![may_emit(receipt)] {
  Q(bshl)(Q(4), Q(5)) -> major : u64;
  major + count -> h : u64;
  -> h
}

Q(pattern) cbor_map_header(count : u64) -> u64 ![may_emit(receipt)] {
  Q(bshl)(Q(5), Q(5)) -> major : u64;
  major + count -> h : u64;
  -> h
}

Q(pattern) cbor_bytes_storage(count : u64) -> u64 ![may_emit(receipt)] {
  Q(arr_new)<u64, cap(8)> -> tmp : Q(array)<u64, cap(8)>;
  Q(drop)(tmp);
  Q(bshl)(Q(2), Q(5)) -> major : u64;
  major + count -> h : u64;
  -> h
}
```

#### `driver_test.qnl`

```text
Q(dcc) d;
Q(kappa) dyadic;
Q(domain) Qm;
Q(mode) L0;

Q(use) types : "types.qnl" @ sha-256:be1e5d8919845ffdd5d3ab80576edb6a33df05855a1b8c5218ec7c6253865b0e;
Q(use) cbor : "cbor.qnl" @ sha-256:52d7756d89764b1e2f4c32139f3370e9dd56ae8a7c99b945b3c7c835e4448efa;

Q(0) -> tag : u64;
Q(5) -> payload : u64;
Q(2:cons)(tag, payload) -> node : Q(tuple)<u64,u64>;
cbor::cbor_uint_head(tag) -> hdr : u64;
cbor::cbor_array_header(Q(2)) -> arrh : u64;
cbor::cbor_uint_head(payload) -> paylh : u64;
hdr + arrh -> out : u64;
out + paylh -> total : u64;
emit receipt;
```

#### `emit.qnl`

```text
Q(dcc) d;
Q(kappa) dyadic;
Q(domain) Qm;
Q(mode) L0;
Q(use) types : "types.qnl" @ sha-256:be1e5d8919845ffdd5d3ab80576edb6a33df05855a1b8c5218ec7c6253865b0e;
Q(use) cbor : "cbor.qnl" @ sha-256:52d7756d89764b1e2f4c32139f3370e9dd56ae8a7c99b945b3c7c835e4448efa;
Q(type) ET : u64;
Q(anchor) ez : Q(0) : ET;

Q(pattern) emit_cbor_len(ast : u64) -> u64 ![may_emit(receipt)] {
  Q(bshr)(ast, Q(16)) -> sh : u64;
  Q(band)(sh, Q(255)) -> lv : u64;
  (lv != Q(48)) -> nz : u64;
  nz * Q(8) -> dext : u64;
  Q(283) + dext -> len : u64;
  -> len
}

Q(pattern) emit_key6_word(ast : u64) -> u64 ![may_emit(receipt)] {
  Q(bshr)(ast, Q(16)) -> sh : u64;
  Q(band)(sh, Q(255)) -> lv : u64;
  (lv != Q(48)) -> nz : u64;
  nz * Q(360576423682899968) -> a1 : u64;
  Q(1) - nz -> onz : u64;
  onz * Q(360576423548682240) -> a0 : u64;
  a1 + a0 -> w : u64;
  -> w
}

Q(pattern) emit_w24(ast : u64) -> u64 ![may_emit(receipt)] {
  Q(bshr)(ast, Q(16)) -> sh : u64;
  Q(band)(sh, Q(255)) -> lv : u64;
  lv - Q(48) -> val : u64;
  (lv != Q(48)) -> nz : u64;
  val * Q(16777216) -> valw : u64;
  nz * valw -> a1 : u64;
  Q(1) - nz -> onz : u64;
  onz * Q(16777216) -> a0 : u64;
  a1 + a0 -> w : u64;
  -> w
}

Q(pattern) emit_w25(ast : u64) -> u64 ![may_emit(receipt)] {
  -> Q(16777216)
}

Q(pattern) emit_w26(ast : u64) -> u64 ![may_emit(receipt)] {
  Q(bshr)(ast, Q(16)) -> sh : u64;
  Q(band)(sh, Q(255)) -> lv : u64;
  lv - Q(48) -> val : u64;
  (lv != Q(48)) -> nz : u64;
  nz * Q(16777216) -> a1 : u64;
  Q(1) - nz -> onz : u64;
  onz * Q(33554431) -> a0 : u64;
  a1 + a0 -> w : u64;
  -> w
}

Q(pattern) emit_w27(ast : u64) -> u64 ![may_emit(receipt)] {
  Q(bshr)(ast, Q(16)) -> sh : u64;
  Q(band)(sh, Q(255)) -> lv : u64;
  lv - Q(48) -> val : u64;
  (lv != Q(48)) -> nz : u64;
  nz * Q(33554431) -> a1 : u64;
  Q(1) - nz -> onz : u64;
  onz * Q(18446744073692774400) -> a0 : u64;
  a1 + a0 -> w : u64;
  -> w
}

Q(pattern) emit_w28(ast : u64) -> u64 ![may_emit(receipt)] {
  Q(bshr)(ast, Q(16)) -> sh : u64;
  Q(band)(sh, Q(255)) -> lv : u64;
  lv - Q(48) -> val : u64;
  (lv != Q(48)) -> nz : u64;
  nz * Q(18446744073692774400) -> a1 : u64;
  Q(1) - nz -> onz : u64;
  onz * Q(0) -> a0 : u64;
  a1 + a0 -> w : u64;
  -> w
}

Q(pattern) emit_w29(ast : u64) -> u64 ![may_emit(receipt)] {
  Q(bshr)(ast, Q(16)) -> sh : u64;
  Q(band)(sh, Q(255)) -> lv : u64;
  lv - Q(48) -> val : u64;
  (lv != Q(48)) -> nz : u64;
  nz * Q(0) -> a1 : u64;
  Q(1) - nz -> onz : u64;
  onz * Q(251658240) -> a0 : u64;
  a1 + a0 -> w : u64;
  -> w
}

Q(pattern) emit_w30(ast : u64) -> u64 ![may_emit(receipt)] {
  Q(bshr)(ast, Q(16)) -> sh : u64;
  Q(band)(sh, Q(255)) -> lv : u64;
  lv - Q(48) -> val : u64;
  (lv != Q(48)) -> nz : u64;
  nz * Q(251658240) -> a1 : u64;
  Q(1) - nz -> onz : u64;
  onz * Q(16777216) -> a0 : u64;
  a1 + a0 -> w : u64;
  -> w
}

Q(pattern) emit_w31(ast : u64) -> u64 ![may_emit(receipt)] {
  Q(bshr)(ast, Q(16)) -> sh : u64;
  Q(band)(sh, Q(255)) -> lv : u64;
  lv - Q(48) -> val : u64;
  (lv != Q(48)) -> nz : u64;
  nz * Q(16777216) -> a1 : u64;
  Q(1) - nz -> onz : u64;
  onz * Q(0) -> a0 : u64;
  a1 + a0 -> w : u64;
  -> w
}

Q(pattern) emit_w32(ast : u64) -> u64 ![may_emit(receipt)] {
  -> Q(0)
}

Q(pattern) emit_w33(ast : u64) -> u64 ![may_emit(receipt)] {
  Q(bshr)(ast, Q(16)) -> sh : u64;
  Q(band)(sh, Q(255)) -> lv : u64;
  lv - Q(48) -> val : u64;
  (lv != Q(48)) -> nz : u64;
  nz * Q(0) -> a1 : u64;
  Q(1) - nz -> onz : u64;
  onz * Q(268435456) -> a0 : u64;
  a1 + a0 -> w : u64;
  -> w
}

Q(pattern) emit_w34(ast : u64) -> u64 ![may_emit(receipt)] {
  Q(bshr)(ast, Q(16)) -> sh : u64;
  Q(band)(sh, Q(255)) -> lv : u64;
  lv - Q(48) -> val : u64;
  (lv != Q(48)) -> nz : u64;
  nz * Q(268435456) -> a1 : u64;
  Q(1) - nz -> onz : u64;
  onz * Q(491528) -> a0 : u64;
  a1 + a0 -> w : u64;
  -> w
}

Q(pattern) emit_w35(ast : u64) -> u64 ![may_emit(receipt)] {
  Q(bshr)(ast, Q(16)) -> sh : u64;
  Q(band)(sh, Q(255)) -> lv : u64;
  lv - Q(48) -> val : u64;
  (lv != Q(48)) -> nz : u64;
  nz * Q(491528) -> a1 : u64;
  Q(1) - nz -> onz : u64;
  onz * Q(9226046049133527040) -> a0 : u64;
  a1 + a0 -> w : u64;
  -> w
}

Q(pattern) emit_w36(ast : u64) -> u64 ![may_emit(receipt)] {
  Q(bshr)(ast, Q(16)) -> sh : u64;
  Q(band)(sh, Q(255)) -> lv : u64;
  lv - Q(48) -> val : u64;
  (lv != Q(48)) -> nz : u64;
  nz * Q(9226046049133527040) -> a1 : u64;
  Q(1) - nz -> onz : u64;
  onz * Q(0) -> a0 : u64;
  a1 + a0 -> w : u64;
  -> w
}

Q(pattern) emit_tail_word(ast : u64, rel_idx : u64) -> u64 ![may_emit(receipt)] {
  Q(0) -> r : u64;
  (rel_idx != Q(0)) -> ne0 : u64;
  ne0 * ne0 -> nzne0 : u64;
  Q(1) - nzne0 -> m0 : u64;
  emit_w24(ast) -> v0 : u64;
  m0 * v0 -> t0 : u64;
  r + t0 -> r0 : u64;
  (rel_idx != Q(1)) -> ne1 : u64;
  ne1 * ne1 -> nzne1 : u64;
  Q(1) - nzne1 -> m1 : u64;
  emit_w25(ast) -> v1 : u64;
  m1 * v1 -> t1 : u64;
  r0 + t1 -> r1 : u64;
  (rel_idx != Q(2)) -> ne2 : u64;
  ne2 * ne2 -> nzne2 : u64;
  Q(1) - nzne2 -> m2 : u64;
  emit_w26(ast) -> v2 : u64;
  m2 * v2 -> t2 : u64;
  r1 + t2 -> r2 : u64;
  (rel_idx != Q(3)) -> ne3 : u64;
  ne3 * ne3 -> nzne3 : u64;
  Q(1) - nzne3 -> m3 : u64;
  emit_w27(ast) -> v3 : u64;
  m3 * v3 -> t3 : u64;
  r2 + t3 -> r3 : u64;
  (rel_idx != Q(4)) -> ne4 : u64;
  ne4 * ne4 -> nzne4 : u64;
  Q(1) - nzne4 -> m4 : u64;
  emit_w28(ast) -> v4 : u64;
  m4 * v4 -> t4 : u64;
  r3 + t4 -> r4 : u64;
  (rel_idx != Q(5)) -> ne5 : u64;
  ne5 * ne5 -> nzne5 : u64;
  Q(1) - nzne5 -> m5 : u64;
  emit_w29(ast) -> v5 : u64;
  m5 * v5 -> t5 : u64;
  r4 + t5 -> r5 : u64;
  (rel_idx != Q(6)) -> ne6 : u64;
  ne6 * ne6 -> nzne6 : u64;
  Q(1) - nzne6 -> m6 : u64;
  emit_w30(ast) -> v6 : u64;
  m6 * v6 -> t6 : u64;
  r5 + t6 -> r6 : u64;
  (rel_idx != Q(7)) -> ne7 : u64;
  ne7 * ne7 -> nzne7 : u64;
  Q(1) - nzne7 -> m7 : u64;
  emit_w31(ast) -> v7 : u64;
  m7 * v7 -> t7 : u64;
  r6 + t7 -> r7 : u64;
  (rel_idx != Q(8)) -> ne8 : u64;
  ne8 * ne8 -> nzne8 : u64;
  Q(1) - nzne8 -> m8 : u64;
  emit_w32(ast) -> v8 : u64;
  m8 * v8 -> t8 : u64;
  r7 + t8 -> r8 : u64;
  (rel_idx != Q(9)) -> ne9 : u64;
  ne9 * ne9 -> nzne9 : u64;
  Q(1) - nzne9 -> m9 : u64;
  emit_w33(ast) -> v9 : u64;
  m9 * v9 -> t9 : u64;
  r8 + t9 -> r9 : u64;
  (rel_idx != Q(10)) -> ne10 : u64;
  ne10 * ne10 -> nzne10 : u64;
  Q(1) - nzne10 -> m10 : u64;
  emit_w34(ast) -> v10 : u64;
  m10 * v10 -> t10 : u64;
  r9 + t10 -> r10 : u64;
  (rel_idx != Q(11)) -> ne11 : u64;
  ne11 * ne11 -> nzne11 : u64;
  Q(1) - nzne11 -> m11 : u64;
  emit_w35(ast) -> v11 : u64;
  m11 * v11 -> t11 : u64;
  r10 + t11 -> r11 : u64;
  (rel_idx != Q(12)) -> ne12 : u64;
  ne12 * ne12 -> nzne12 : u64;
  Q(1) - nzne12 -> m12 : u64;
  emit_w36(ast) -> v12 : u64;
  m12 * v12 -> t12 : u64;
  r11 + t12 -> r12 : u64;
  -> r12
}
```

#### `lexer.qnl`

```text
Q(dcc) d;
Q(kappa) dyadic;
Q(domain) Qm;
Q(mode) L0;

Q(use) types : "types.qnl" @ sha-256:be1e5d8919845ffdd5d3ab80576edb6a33df05855a1b8c5218ec7c6253865b0e;

Q(pattern) lex2(q : u64) -> u64 ![may_emit(receipt)] {
  Q(band)(q, Q(255)) -> p : u64;
  Q(bshr)(q, Q(8)) -> c : u64;
  Q(bshr)(p, Q(6)) -> hp : u64;
  Q(band)(p, Q(63)) -> lp : u64;
  Q(bshr)(c, Q(6)) -> hc : u64;
  Q(band)(c, Q(63)) -> lc : u64;

  (hp != Q(0)) -> e0 : u64;
  e0 * e0 -> e0s : u64;
  Q(1) - e0s -> h0 : u64;
  (hp != Q(1)) -> e1 : u64;
  e1 * e1 -> e1s : u64;
  Q(1) - e1s -> h1 : u64;
  (hc != Q(0)) -> e2 : u64;
  e2 * e2 -> e2s : u64;
  Q(1) - e2s -> hc0 : u64;
  (hc != Q(1)) -> e3 : u64;
  e3 * e3 -> e3s : u64;
  Q(1) - e3s -> hc1 : u64;

  Q(bshr)(Q(287948901175001088), lp) -> sdig : u64;
  Q(band)(sdig, Q(1)) -> db : u64;
  h0 * db -> isdig : u64;
  Q(bshr)(Q(576460745995190270), lp) -> slet : u64;
  Q(band)(slet, Q(1)) -> letb : u64;
  h1 * letb -> islet : u64;

  Q(bshr)(Q(35184372088832), lp) -> sdash : u64;
  Q(band)(sdash, Q(1)) -> dashb : u64;
  h0 * dashb -> dash : u64;
  Q(bshr)(Q(4611686018427387904), lc) -> sgt : u64;
  Q(band)(sgt, Q(1)) -> gtb : u64;
  hc0 * gtb -> gt : u64;
  dash * gt -> arrow : u64;

  Q(bshr)(Q(8589934592), lp) -> sbang : u64;
  Q(band)(sbang, Q(1)) -> bangb : u64;
  h0 * bangb -> bang : u64;
  Q(bshr)(Q(134217728), lc) -> slbr : u64;
  Q(band)(slbr, Q(1)) -> lbrb : u64;
  hc1 * lbrb -> lbr : u64;
  bang * lbr -> bb : u64;
  Q(1) - bb -> nb : u64;
  bang * nb -> bang1 : u64;

  Q(bshr)(Q(576460752303423488), lp) -> ssemi : u64;
  Q(band)(ssemi, Q(1)) -> semib : u64;
  h0 * semib -> semi : u64;
  Q(bshr)(Q(288230376151711744), lp) -> scolon : u64;
  Q(band)(scolon, Q(1)) -> colonb : u64;
  h0 * colonb -> colon : u64;
  Q(bshr)(Q(1099511627776), lp) -> slpar : u64;
  Q(band)(slpar, Q(1)) -> lparb : u64;
  h0 * lparb -> lpar : u64;
  Q(bshr)(Q(2199023255552), lp) -> srpar : u64;
  Q(band)(srpar, Q(1)) -> rparb : u64;
  h0 * rparb -> rpar : u64;
  Q(bshr)(Q(576460752303423488), lp) -> slbrace : u64;
  Q(band)(slbrace, Q(1)) -> lbraceb : u64;
  h1 * lbraceb -> lbrace : u64;
  Q(bshr)(Q(2305843009213693952), lp) -> srbrace : u64;
  Q(band)(srbrace, Q(1)) -> rbraceb : u64;
  h1 * rbraceb -> rbrace : u64;
  Q(bshr)(Q(17592186044416), lp) -> scomma : u64;
  Q(band)(scomma, Q(1)) -> commab : u64;
  h0 * commab -> comma : u64;
  Q(bshr)(Q(1), lp) -> sat : u64;
  Q(band)(sat, Q(1)) -> atb : u64;
  h1 * atb -> at : u64;

  arrow * Q(3) -> t0 : u64;
  bb * Q(13) -> t1 : u64;
  t0 + t1 -> t2 : u64;
  bang1 * Q(12) -> t3 : u64;
  t2 + t3 -> t4 : u64;
  semi * Q(4) -> t5 : u64;
  t4 + t5 -> t6 : u64;
  colon * Q(5) -> t7 : u64;
  t6 + t7 -> t8 : u64;
  lpar * Q(6) -> t9 : u64;
  t8 + t9 -> t10 : u64;
  rpar * Q(7) -> t11 : u64;
  t10 + t11 -> t12 : u64;
  lbrace * Q(8) -> t13 : u64;
  t12 + t13 -> t14 : u64;
  rbrace * Q(9) -> t15 : u64;
  t14 + t15 -> t16 : u64;
  comma * Q(10) -> t17 : u64;
  t16 + t17 -> t18 : u64;
  at * Q(11) -> t19 : u64;
  t18 + t19 -> t20 : u64;
  t20 + isdig -> tag : u64;

  isdig + islet -> pc : u64;
  pc * p -> payload : u64;
  Q(bshl)(tag, Q(32)) -> sh : u64;
  Q(bor)(sh, payload) -> tok : u64;
  -> tok
}
```

#### `parser.qnl`

```text
Q(dcc) d;
Q(kappa) dyadic;
Q(domain) Qm;
Q(mode) L0;
Q(use) types : "types.qnl" @ sha-256:be1e5d8919845ffdd5d3ab80576edb6a33df05855a1b8c5218ec7c6253865b0e;
Q(type) PT : u64;
Q(anchor) pz : Q(0) : PT;

Q(pattern) parse_step(st : u64, tok : u64) -> u64 ![may_emit(receipt)] {
  Q(bshr)(st, Q(32)) -> ss : u64;
  Q(band)(Q(bshr)(ss, Q(0)), Q(7)) -> ph : u64;
  Q(band)(Q(bshr)(ss, Q(3)), Q(255)) -> lv : u64;
  Q(band)(Q(bshr)(ss, Q(11)), Q(255)) -> lt : u64;
  Q(band)(Q(bshr)(ss, Q(19)), Q(255)) -> tg : u64;
  Q(bshr)(tok, Q(32)) -> tk : u64;
  Q(band)(tok, Q(4294967295)) -> tp : u64;

  (tok = Q(0)) -> zero : u64;
  Q(1) - zero -> nz : u64;

  Q(band)(Q(bshr)(Q(1), tk), Q(1)) -> isid : u64;
  Q(band)(Q(bshr)(Q(2), tk), Q(1)) -> isnum : u64;
  Q(band)(Q(bshr)(Q(8), tk), Q(1)) -> isarrow : u64;
  Q(band)(Q(bshr)(Q(16), tk), Q(1)) -> issemi : u64;
  Q(band)(Q(bshr)(Q(32), tk), Q(1)) -> iscolon : u64;

  Q(band)(Q(bshr)(Q(1), ph), Q(1)) -> p0 : u64;
  Q(band)(Q(bshr)(Q(2), ph), Q(1)) -> p1 : u64;
  Q(band)(Q(bshr)(Q(4), ph), Q(1)) -> p2 : u64;
  Q(band)(Q(bshr)(Q(8), ph), Q(1)) -> p3 : u64;
  Q(band)(Q(bshr)(Q(16), ph), Q(1)) -> p4 : u64;
  Q(band)(Q(bshr)(Q(32), ph), Q(1)) -> p5 : u64;

  isnum * p0 -> t0n : u64;
  ((isid * p0) * nz) -> t0i : u64;
  isarrow * p1 -> t1a : u64;
  issemi * p1 -> t1s : u64;
  ((isid * p2) * nz) -> t2i : u64;
  issemi * p3 -> t3s : u64;
  iscolon * p3 -> t3c : u64;
  ((isid * p4) * nz) -> t4i : u64;
  issemi * p5 -> t5s : u64;

  t0n + t0i -> g1 : u64;
  (t1a * Q(2)) -> g2 : u64;
  (t2i * Q(3)) -> g3 : u64;
  (t3c * Q(4)) -> g4 : u64;
  (t4i * Q(5)) -> g5 : u64;
  ph * zero -> gkeep : u64;
  g1 + g2 -> nph1 : u64;
  g3 + nph1 -> nph2 : u64;
  g4 + nph2 -> nph3 : u64;
  g5 + nph3 -> nph4 : u64;
  gkeep + nph4 -> nph : u64;

  (t1a + t2i) -> keep : u64;
  (keep + t3c) -> keep2 : u64;
  (keep2 + t4i) -> keep3 : u64;
  (keep3 + zero) -> keep4 : u64;
  tp * g1 -> lvset : u64;
  lv * keep4 -> lvhold : u64;
  lvset + lvhold -> nlv : u64;
  t0i -> ltset : u64;
  lt * keep4 -> lthold : u64;
  ltset + lthold -> nlt : u64;
  tp * t2i -> tgset : u64;
  tg * keep4 -> tghold : u64;
  tgset + tghold -> ntg : u64;

  Q(bshl)(lt, Q(8)) -> es : u64;
  es + lv -> ew : u64;
  Q(bshl)(ew, Q(16)) -> ewsh : u64;
  ewsh + tg -> bind : u64;
  t3s + t5s -> emitflag : u64;
  emitflag * bind -> emitted : u64;

  nlv * Q(8) -> f1 : u64;
  nlt * Q(2048) -> f2 : u64;
  ntg * Q(524288) -> f3 : u64;
  f1 + f2 -> f12 : u64;
  f12 + f3 -> fields : u64;
  nph + fields -> nstate : u64;
  Q(bshl)(nstate, Q(32)) -> nsh : u64;
  nsh + emitted -> out : u64;
  -> out
}
```

#### `types.qnl`

```text
Q(dcc) d;
Q(kappa) dyadic;
Q(domain) Qm;
Q(mode) L0;

Q(type) T : u64;
Q(anchor) z : Q(0) : T;
Q(metric) m : eta(1,1,1);

Q(variant) Type { U8, U16, U32, U64, Bool, Tuple(a : u64, b : u64), Array(elem : u64, cap : u64) }

Q(variant) Expr {
  Const(v : u64),
  EIdent(name_id : u64),
  Add(l : u64, r : u64),
  Sub(l : u64, r : u64),
  Mul(l : u64, r : u64),
  Call(name_id : u64, arg : u64),
  Hash(x : u64, b_bnd : u64)
}

Q(variant) Stmt {
  Bind(name_id : u64, ty : u64, value : u64),
  ExprStmt(e : u64),
  Emit(kind : u64),
  Use(alias_id : u64, path_id : u64, digest : u64)
}

Q(variant) Token {
  TIdent(name_id : u64),
  Num(v : u64),
  Str(s : u64),
  Arrow,
  Semi,
  Colon,
  LParen,
  RParen,
  LBrace,
  RBrace,
  Comma,
  At,
  Bang,
  BangBracket
}

Q(variant) Error {
  EGrammar,
  EDigestMismatch,
  ECyclicImport,
  EImpureLibraryImport,
  EModalOrDomainLeak,
  ESmaxOrBudget,
  EUndeclaredBound
}
```
