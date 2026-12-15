# Loop-8 Technical Dossier & Adversarial Review Proposal (v0.9)

**Date:** 2026-12-15
**Baseline:** `9deae2ac9da43c1efbc02fb192dbd9a49f6b122d` (`main == origin/main`, clean)
**Status:** Review Proposal -- Not Promoted. QnIR and QnLang remain `[PENDING]`.

**Total size:** 742409 bytes, 5280 lines. **Token estimate:** 181,160 (chars/4) / 133,047 (words×1.35) — within the 200k target / 280k ceiling for this dossier class.

## Part I -- Executive Framing & Adversarial Review Requests

### I.1 System status at the v0.9 review boundary

The committed baseline is `9deae2a`. `src/qnir` passes **120/120** tests and `src/qnir-py/qnir_ref.py` reproduces the frozen **84/84** golden corpus (`E = 5a438424…15da`, trace root `369ada2b…5866`, digests unchanged). `src/qnlangc` passes **290/290** tests at this baseline, run as balanced shards under the runbook 300-second hard ceiling (Stage-2 sub-shards at or under 150 seconds by measured per-function timings). `src/qnlangc-stage1/` seeds are digest-pinned (`parser 98c4b622…`, `emit c988dd14…`, `pipeline 0b937a85…`, `dynemit e58ef884…`, `lexer b768079d…`, `types be1e5d89…`, `cbor 67e02e42…`, `driver_test 81838018…`). This dossier is a *standalone* record. Part II reproduces the governing texts verbatim after removing only Jekyll YAML front matter; term includes are rendered to their visible text and `relative_url` links to their path in this copy only. Part III condenses the delta evidence receipts (T172–T214) with sealed SHAs and short flagship excerpts; Part IV gives the full traceability matrix, including every excluded document by digest, line count, and byte size. The full repository at the baseline commit remains the single source of truth.

### I.1b Implementation delta since the v0.8 review boundary (T176–T214, baseline 3319688..9deae2a)

| Task | Receipt title | Sealed | Receipt |
|---|---|---|---|
| T176 | | `???????` | (boot record) |
| T177 | QnIR T177 max block arity F_max enforcement | `43e6c78` | `docs/logs/qnir/t177-max-block-arity-fmax.md` |
| T178 | | `1abb698` | (boot record) |
| T179 | QnIR T179 maximal-prefix B_hat DP | `8d89c36` | `docs/logs/qnir/t179-maximal-prefix-bhat.md` |
| T180 | QnIR T180 in-DP OP_CALL interior folding | `f8989a8` | `docs/logs/qnir/t180-in-dp-call-folding.md` |
| T181 | QnLang T181 in-DP OP_CALL folding and maximal-prefix alignment in lower.rs | `404750e` | `docs/logs/qnlang/t181-in-dp-folding.md` |
| T182 | QnLang T182 Gate 14 alignment and affine container hardening in gates.rs | `ab0b2b6` | `docs/logs/qnlang/t182-gate14-affine.md` |
| T183 | | `921d568` | (boot record) |
| T184 | | `465f879` | (boot record) |
| T185 | | `af84e33` | (boot record) |
| T186 | | `d0718d1` | (boot record) |
| T187 | QnIR T187 intra-frame container edge-transfer specification | `1b010e4` | `docs/logs/qnir/t187-edge-container-spec.md` |
| T188 | QnIR T188 intra-frame container edge-transfer implementation | `b26b274` | `docs/logs/qnir/t188-edge-container-impl.md` |
| T189 | | `???????` | (boot record) |
| T190 | QnIR T190 Python empty-refs fall-through, calls §8.7 status sync, and qnlangc Q3 parity check | `a8cae35` | `docs/logs/qnir/t190-empty-refs-and-status.md` |
| T191 | QnLang T191 intra-frame block-argument container signatures (rtag = 2) | `7b0a561` | `docs/logs/qnlang/t191-block-arg-containers.md` |
| T192 | QnLang T192 exact per-callee F_max peak-liveness parity in lower.rs | `63db594` | `docs/logs/qnlang/t192-fmax-peak-parity.md` |
| T193 | QnLang T193 Stage-2 seed fail-closed hardening (sentinel + overflow) | `3761a50` | `docs/logs/qnlang/t193-stage2-fail-closed.md` |
| T194 | QnLang T194 EBNF stub repair and per-variant match namespaces | `???????` | `docs/logs/qnlang/t194-stubs-and-match-ns.md` |
| T195 | QnLang T195 structured control (Q(2:if) lazy branch, Q(match) block arms and scalar cases) | `f783d9a` | `docs/logs/qnlang/t195-if-match-control.md` |
| T196 | QnLang T196 Two-Layer Duration Contract promotion | `6f6a301` | `docs/logs/qnlang/t196-two-layer-duration-contract.md` |
| T197 | QnIR T197 OP_TUPLE / non-int trace-render parity (A4, Rust out=none) | `5bba374` | `docs/logs/qnir/t197-tuple-trace-render-parity.md` |
| T198 | QnLang T198 Q(break) loop early-exit and modules/exposer If/Break descent | `b0ccc01` | `docs/logs/qnlang/t198-break-and-module-if.md` |
| T199 | QnIR T199 OP_CALL/OP_RET tuple boundary parity and Python sid-0 trace guard | `90e27e8` | `docs/logs/qnir/t199-call-tuple-parity.md` |
| T200 | QnLang T200 tuple boundary signatures (rtag=3 at OP_CALL/OP_RET) | `631b6e5` | `docs/logs/qnlang/t200-tuple-call-sigs.md` |
| T201 | QnLang T201 dedicated portal sync (index.md v1.14.6) | `812bf82` | `docs/logs/qnlang/t201-portal-sync.md` |
| T202 | QnIR T202 O(1) key_bnd tail check (sorted-pairs maximum) | `6cf6dfc` | `docs/logs/qnir/t202-keybnd-tail-check.md` |
| T203 | QnLang T203 --check lowering parity and stage2 trace de-normalization | `db29a60` | `docs/logs/qnlang/t203-check-parity-and-cleanup.md` |
| T204 | QnLang T204 pipeline emit_program sentinel E2E coverage and A3 reachability | `47ce091` | `docs/logs/qnlang/t204-pipeline-sentinel-e2e.md` |
| T205 | QnLang T205 parse_all short-stream padding and via-stream sentinel parity | `48d4663` | `docs/logs/qnlang/t205-parse-all-pad.md` |
| T206 | QnLang T206 incomplete-bind fail-closed guards in pipeline and dynemit | `8d8b79e` | `docs/logs/qnlang/t206-incomplete-bind-guards.md` |
| T207 | QnLang T207 Q(bypass) contraction coverage and doc alignment | `bf416b2` | `docs/logs/qnlang/t207-q-bypass-coverage.md` |
| T208 | QnLang T208 may_emit bool lowering, value-position Q(drop) rejection, affine effective-name fix | `2645b45` | `docs/logs/qnlang/t208-mayemit-drop-soundness.md` |
| T209 | QnLang T209 AST-accurate Gate-8/11/13 enforcement in gates.rs | `b76de49` | `docs/logs/qnlang/t209-gate13-ast.md` |
| T210 | QnLang T210 verbose deterministic telemetry, observation walls, and C1/C2 sub-shards | `3cc482f` | `docs/logs/qnlang/t210-verbose-telemetry-and-shards.md` |
| T211 | QnLang T211 per-exit LoopExit affine reconciliation | `6078c9f` | `docs/logs/qnlang/t211-loop-exit-affine.md` |
| T212 | QnLang T212 three-digit literal lane, overflow sentinel, and lv decode fix | `3a6c5bf` | `docs/logs/qnlang/t212-three-digit-and-ovf-sentinel.md` |
| T213 | QnLang T213 dynemit wide-literal closure (harness word_len root cause) | `5410d81` | `docs/logs/qnlang/t213-dynemit-wide-lit-len.md` |
| T214 | QnLang T214 full portal and root README sync at sealed T213 baseline | `9deae2a` | `docs/logs/qnlang/t214-full-docs-and-readme-sync.md` |

### I.2 Review request 1 -- v0.8 closure and regression check (T176–T202)

The v0.8 Deep Review (baseline `3319688`) raised findings across exit-only `B_hat(P)` path semantics, affine ownership/multi-return containers, compositional `B_hat`/`F_max`/`S_max` parity risks, domain/container inconsistencies, SIMEMP/BOC edge cases, and dossier presentation. Since then the repository sealed, among others: exact per-callee `F_max` peak-liveness parity (T192), maximal-prefix in-DP `OP_CALL` folding (T181, discharging the outside-DP summation risk), intra-frame container edge transfer in both artifacts (T187/T188), tuple frame boundaries `rtag=3`/`rtag=4` (T199), O(1) `key_bnd` tail check (T202), and trace-render parity (T197). Reviewers are asked to verify each v0.8 finding against the sealed delta in Part III, to hunt for regressions the new machinery introduced, and to state explicitly which v0.8 findings remain open.

### I.3 Review request 2 -- Two-Layer Duration Contract soundness (T196)

`docs/simemp.md` v1.5.0 (§4.4), `docs/boc.md` v0.4.6, `docs/dcc_profile.md` draft.9, and `docs/qphy.md` v1.1.4 promote the Two-Layer Duration Contract: Layer 1 `U_crit = U_op_crit + Σ_tier hits_tier · τ_U[tier]` in the platform-invariant unit `U` (not a LexKey component or receipt field at Alpha), Layer 2 `T_phys` as an exact rational upper bound in seconds with `L_exec = 1` constrained at Alpha and the identity `Δt_compute_bound ≡ τ_compute · U_op_crit`. The compiler reports `U_op_crit = B_hat − 20` (gateway) under `--verbose` (Part II.8/II.3). Reviewers are asked to attack the duration algebra: whether `U_crit ≤ ΔW_worst` really holds under the tail/miss accounting, whether the `τ_t` latency axis stays correctly decoupled from admission predicates, and whether any Alpha claim silently requires `L_exec > 1`.

### I.4 Review request 3 -- Rung-0 control, affine, and boundary soundness

Structured control now includes lazy `Q(2:if)` branches, `Q(match)` block and scalar-case arms with `else` (T195), `Q(break)` early exit with per-exit LoopExit reconciliation (T198/T211, including the recorded both-arms-break narrowing residual), `rtag=2` linear container moves and `rtag=3` tuple boundary signatures (T191/T199/T200), exact `{0,1}` comparison folds, AST-accurate Gate-8/11/13 authorization (T209), `--check` lowering parity with exact `F_max` enforcement (T203, T210), and observation-only `--verbose` phase walls that never feed admission (T210). Reviewers are asked to construct programs that stress arm consumption snapshots, break-exit consumption, tuple/container boundary typing, and deadline-free telemetry leakage into governed accounting.

### I.5 Review request 4 -- Stage-1/2 0..255 fail-closed seeds (T193–T213)

The Stage-1/2 seeds hardened fail-closed rule by rule: sentinel selection (T193), `parse_all` short-stream padding (T205), incomplete-bind guards (T206), symbolic-qprim and identity-arity closure (T207), `may_emit` bool lowering and value-position `Q(drop)` rejection (T208), three-digit `0..255` literals with `>255` overflow sentinel and masked `lv` decode lanes (T212), and the dynemit wide-literal closure (T213, harness `word_len` root cause — seed byte-unchanged). Reviewers are asked to feed binds the builders accept and compare against `qnlangc` reference envelopes, hunting for any grouping (pending operand, rank order, statement boundary, immediate width) the templates misread.

### I.6 Review request 5 -- Post-Alpha Step 6.3–6.5 readiness and roadmap review

`docs/logs/boc-u-guided-discovery-roadmap.md` (Part II.9) proposes the Step 6.3–6.5 path: C3 hybrid CAE-DAG saturation behind the sealed gateway, the 16-rule `OP_BYPASS` confluence certificate (a QnIR v0.2 sealing prerequisite per `qexpr.md` §4.6.1; only the three arithmetic rules have qnlangc AST shapes today, and the seed guard lanes make naive lower-side contraction a parity-breaking campaign), Step 6.3b saturation with `P_gap = UNRESOLVED`, and Stage-2 key-9 callee emission (no seed lane exists today). Reviewers are asked whether the phased matrix is falsifiable as written, whether the C3 projection claims respect `ImplicitDeps = 0`, and which Alpha-exit criterion is weakest.

### I.7 Review request 6 -- Triage of the remaining honest residuals

Known residuals carried into this boundary, each recorded in its sealing receipt: Gate-4 `PROMOTE` remains a textual witness (no AST form exists); Gate-5's `proof` contract exemption is dead (no parser item produces it); `Qchem` §5.7 catalysis prose has no gate or fixture coverage and no gate requires the `metric_dot = Q(0)` form or explicit chirality; the Python `Container.get_key` linear scan; the LoopExit both-arms-break narrowing; and wider seed literals beyond the byte lane. Reviewers are asked to triage which residuals are specification defects versus deliberate deferrals, and whether any residual silently invalidates a claim made in Parts I–II of this dossier.

### I.8 How to review this dossier

Read Part I for the claims, Part III for the sealed evidence behind each claim, and Part II for the normative text any finding must cite. Three reading paths are suggested. The closure path (I.2) attacks the v0.8 findings: for each, cite the sealing receipt in Part III or construct the regression. The soundness path (I.3, I.4) attacks duration algebra and control/affine/boundary semantics: construct a program whose static bound differs from executed work, or whose break-exit consumption the reconciliation misjudges. The seed/governance path (I.5, I.6, I.7) attacks the Stage-1/2 templates and the roadmap: feed binds the builders accept, and test whether any retained claim lacks the proof or measurement its admission presupposes. Findings should cite Part II sections by their II-numbering and Part III receipts by T-number; disagreements with Part I framing are the expected output of an adversarial review. Output format requested (mirroring the v0.8 Deep Review schema): a HIGH LEVEL SUMMARY (Summary; Strengths; Weaknesses; Potential Issues and Suggestions), followed by one section per dossier part, each split into "Potential Mistakes and Improvements" and "Minor Corrections and Typos", with every finding anchored to a Part II section or Part III T-number.

Exclusions are deliberate and should not be read as gaps in the record: `qnir_goldens.md` corpus vectors are bound by the digests quoted in I.1 and reproduce 84/84 in both artifacts; `qnir.md`, `qnir_semantics.md` (beyond the §2.2/§2.4/§2.6 excerpts in II.10), `qnir_commitments.md`, `qnir_conformance.md`, `abstractionLayers.md`, `qm_geometry.md`, `qm_calculus.md`, `qnPrimitive.md`, `chronosa.md`, and `qstructures.md` are excluded by citation with exact digests in Part IV; receipts beyond the flagship excerpts are condensed in Part III to sealed SHA + outcome + path. This dossier was generated by deterministic concatenation from `9deae2a` (front matter stripped, includes rendered) with no other editorial change to Part II texts.

---
## Part II -- Verbatim Core Specifications & Resumed Companions

All texts in this part are reproduced from `9deae2a`. Only YAML front matter was removed. Term includes are rendered to their visible text and `relative_url` links to their path in this copy only. Pipe tables, diagrams, revision records, and math spans are intact. QnIR companion specifications are excerpted by anchored section ranges (II.10–II.14); the remaining specifications are excluded by citation in Part IV.

### II.1 Constitutional Constraints - SIMEMP -- `docs/simemp.md`


# SIMEMP: Thesis and Constraints for the Qn and cdqn Stack

| Field | Specification |
|---|---|
| **Document Title** | SIMEMP: Thesis and Constraints for the Qn and cdqn Stack |
| **Version** | 1.5.0 |
| **Last Updated** | 2026-12-14 |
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

**Telemetry Schema [v1.3.0 — CANDIDATE; `τ_U` declared at v1.4.3].** Every DCC profile additionally declares a **telemetry schema** binding the node-local Layer-0 telemetry of §4.4: the per-unit energy coefficients (`α_compute`, `β_bus`), the per-tier worst-case lookup **work** bound table (`τ_U`, in Abstract Compute Units `U`), and the per-tier worst-case lookup **latency** bound table (`τ_t`, in cycles), the declared worst-case compute-side cycle bound (`τ_compute`, in cycles per `U` along the critical path), the declared minimum sustained reference clock (`f_clk_ref`, in hertz) against which every declared cycle bound is expressed, and the declared execution-lane floor (`L_exec`, dimensionless, constrained to `1` in Alpha), each anchored to a **Historical Calibration Benchmark receipt**. Until calibration receipts are physically realized on Layer 0 (§2.2), profiles declare statically chosen conservative bounds flagged **uncalibrated** under **Axiom 14**; an uncalibrated profile may not claim lookup-advantage admission under §4.4's consequentiality constraint, because a fabricated tier bound would manufacture the very advantage it claims to measure. **[v1.4.4]** The calibration wording is harmonized with §4.4: `τ_U` and `τ_t` are profile-fixed static bounds *qualified/verified* at Layer-0 onboarding via Historical Calibration Benchmark receipts (never calibrated per node), and the uncalibrated-profile bar applies only to lookup-advantage admission for `Q(reuse)` under §4.4 — it does not extend to `Q(bypass)`, which is governed solely by its `O(1)` algebraic identity preconditions (see the §4.4 amendment).

If a concrete cryptographic primitive or implementation module suffers a zero-day vulnerability, structural indirection allows the system to swap the implementation module and emit an explicit migration receipt without fracturing the abstract DCC contract or breaking causal lineage.

**Migration Witnessing [v1.2.0 — CANDIDATE].** Because node identity and causal lineage are content-addressed by cryptographic digests, swapping a compromised primitive invalidates historical hash bindings unless digests are self-describing. Every content-addressed digest therefore carries an explicit **algorithm tag** (a multihash-style prefix identifying its hash function), and every migration receipt records both the superseded and the successor algorithm identifiers. Historical commitments are preserved by **re-witnessing**: previously sealed artifacts are re-digested under the successor primitive and re-sealed with fresh signatures, each re-witness record anchoring back to the original commitment so that lineage verification remains possible across the full algorithm history. Bare un-tagged digests are not admissible across a simemp-gateway.

### 4.4. The Abstract Compute Unit U and the Layer-0 Hardware Telemetry Envelope [v1.2.0 — CANDIDATE]

The Abstract Compute Unit U is defined strictly as a **platform-invariant logical work quantum** at Layers 1–3 and in QnIR: the unique unit in which totality guarantees, static instruction costs, and cross-node receipt verification are expressed, normalized by definition so that the minimal governed state transition Q(0) → Q(1) costs exactly 1 U. U is deliberately not a physical measurement. Joule costs vary continuously with silicon process node, voltage–frequency scaling, ambient temperature, and cache residency — quantities unknowable statically at the IR level — and folding them into U would break deterministic cross-node receipt verification, violating the substrate/invariant (car-vs-road) separation. One bit of logical erasure corresponds to the theoretical Landauer floor `W ≥ k_B T ln 2` (§4.1); that floor is a scale relation anchored in Qphy, not a per-node meter reading.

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

**Stage-1 placement (aligned with `docs/boc.md` §7, v0.4.4).** At a sealed SIMEMP Gateway, `ImplicitDeps(c) = 0` is enforced as a **Stage-1** requirement under both `I_Id` and `I_Sec`: a candidate with any discoverable undeclared dependency is inadmissible (terminal `REJECTION_BY_GATEWAY`) and never enters Tier-2 ranking, with `LexKey(c)` retaining its four-component schema and `ImplicitDeps(c) = 0` fixed in first position for every Tier-1-admitted candidate. The value `ImplicitDeps(c) > 0` is admissible **strictly inside pre-gateway synthesis/repair BOC profiles**, where it ranks candidate repairs before they cross the gateway. This parent statement is operationalized by `docs/boc.md` §7 and its conformance surface in §12; the two documents remain aligned.

**Evidence and comparison.** Every Tier-2 value carries one evidence modality: `MEASURED`, `FORMALLY_DERIVED`, `QUALITATIVE`, or `UNKNOWN`. Quantitative values are comparable only under compatible metric definitions, units, workload/profile contexts, and evaluation semantics. Qualitative values require the same versioned ordinal rubric, or an explicit validated mapping. Qualitative and quantitative values MUST NOT be compared by assigning an arbitrary numeric score. `UNKNOWN` is never zero, optimal, or harmless. In lexicographic comparison, the next component is examined only when the preceding component is established equal; an unknown or incomparable decision-relevant component cannot be skipped. No weighted average or implicit normalization is permitted.

**Rubric mode.** Where Tier-2 quantities remain qualitative architectural judgments, BOC operates as a structured rationale rubric. Every verdict MUST tabulate each finalist's Tier-1 evidence state, Tier-2 trade-off vector, evidence modality, rubric version where applicable, and declared priority ordering. A verdict that cannot produce this tabulation is not BOC-compliant. Residual full-key ties require refinement of DCC metadata or explicit principal adjudication recorded in the decision receipt; no silent tie-breaking is permitted.

**Conditional validity and failure history.** A BOC result is a decision under a specific candidate identity, dependency lineage, DCC profile, workload, target-profile set, evidence context, and observation point. It is not an eternal property of a candidate. Historical receipts remain immutable. Evidence may be reused in a later invocation only after its applicability to the new context is checked; reuse of evidence does not reuse the previous decision. Failures require traceable justification and, where feasible, reproduction or post-mortem analysis. A non-reproducible failure is not automatically a pass. A changed dependency lineage or evaluation context triggers reassessment, not automatic exoneration or automatic rejection.

The operational requirements, result states, evidence records, metric domains, and conformance tests are specified in the [BOC specification](/boc.html). When implementation paths conflict, BOC selects the option that minimizes implicit state and preserves Tier-1 invariants, even if it requires higher operational overhead.

---

## 8. Alignment with the Scaling Source License

The architectural constraints directly enforce the legal mechanics of the ssl:

- **Open Core Invariants:** Identity and security layers cryptographically preserve the Open Core Invariants (anti-patent retaliation and non-scaling open-access clauses) across derivative lineage trees.
- **Scale Auditing:** The Metric invariant provides native, verifiable telemetry (active instances, container count, agent instances, and monthly transaction volumes) to verify whether deployment scale crosses the scaling-threshold.
- **Safe Harbor Neutrality:** The technical substrate operates as a neutral conduit, preserving sovereign user content and applications as uninspected Payloads.

---

## 9. Conclusion

The SIMEMP framework is a provisional, evolutionary thesis designed to formalize physical computing limits into explicit architectural constraints. By grounding computational abstractions in non-equilibrium thermodynamics, dependencies determinism, and structural indirection, SIMEMP establishes an adaptable foundation for exploring finite, accountable, and generative computational systems across the cdqn network. All subsequent primitive derivations and operational specifications remain subject to verification and revision under this framework.

### II.2 Decision Theory - BOC -- `docs/boc.md`


# BOC: Decision, Comparison, and Receipt Specification

| Field | Specification |
|---|---|
| **Document Title** | BOC: Decision, Comparison, and Receipt Specification |
| **Version** | 0.4.6 |
| **Last Updated** | 2026-12-14 |
| **Author** | Christophe Duy Quang Nguyen via GPT-6 (OpenAI) and Claude Sonnet 5.5 (Anthropic) |
| **Status** | Provisional implementation specification for the Qn-universe implementation; subject to replacement or binding by equivalent Qn artefacts |
| **Parent Policy** | `docs/simemp.md` §7 |
| **License** | [Scaling Source License (SSL) 1.0](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |

---

## Revision Record (v0.4.2)

Under **Axiom 13** this is a new versioned artifact; no earlier table row, the §9 canonical RFC 8785 string rule, or the Stage-1 three-valued logic is mutated. This amendment places `ImplicitDeps(c) = 0` as a Stage-1 (`I_Id`/`I_Sec`) requirement at sealed SIMEMP Gateways and confines `ImplicitDeps(c) > 0` to pre-gateway synthesis/repair profiles (§7); bounds `MEASURED` `ΔW_worst(c)` to exhaustive deterministic evaluation over a finite/singleton workload domain and fixes `MEASURED`/`FORMALLY_DERIVED` comparability (§8.1–§8.2); adds deterministic frontier-reduction pruning so `UNKNOWN` on a dominated candidate is non-decision-affecting (§8.3); and keys atomic pre-operation reservation checkpoints by `op_id = H(invocation_id || candidate_id || stage_step)` so recovery never re-debits `B` or `W_gate` (§10.8). No new term includes are introduced.

## Revision Record (v0.4.3)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v0.4.2)` and every earlier record, table, and receipt shape are preserved verbatim except the synchronized specification-version fields it explicitly owns. This amendment resolves the verified open findings of `AiReviews/AiReviewQnIRv0.6_DeepReview.md` (Section II.2, item 5, and item 2): §7 now states explicitly that at a sealed SIMEMP Gateway `LexKey(c)` retains its four-component schema with `ImplicitDeps(c) = 0` fixed in first position for every Tier-1-admitted candidate, while any candidate with `ImplicitDeps(c) > 0` is rejected at Stage 1 and never enters Tier-2 ranking (the ambiguous pronoun is removed); §10.8 now frames `op_id` with an explicit ASCII domain separator and length-prefixed components, and declares the canonical `candidate_id` sentinel `__INVOCATION__` for invocation-wide operations lacking an individual candidate (`W_gate` pre-inspection debit and final receipt sealing). The illustrative receipt and §14 are synchronized to `boc 0.4.3` / `simemp 1.4.2`. No result state, metric, receipt field other than the specification versions, conformance test, or test outcome changes. No new term includes are introduced.

## Revision Record (v0.4.4)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v0.4.3)` and every earlier record, table, and receipt shape are preserved verbatim except the synchronized specification-version fields this record explicitly owns. This amendment resolves the verified open finding of `AiReviews/AiReviewQnIRv0.7_DeepReview.md` on the §12 conformance surface: `BOC-2-T01` is scoped explicitly to pre-gateway synthesis/repair profiles (where `ImplicitDeps(c) > 0` is admissible), and the companion row `BOC-2-T13` verifies that at a sealed SIMEMP Gateway `ImplicitDeps(c) > 0` is rejected at Stage 1 with `REJECTION_BY_GATEWAY` and no Tier-2 key assigned (`BOC-3-T03`). The §7 Stage-1 placement text is unchanged; the illustrative receipt and §14 are synchronized to `boc 0.4.4` / `simemp 1.4.3`. No result state, metric, receipt field other than the specification versions, prior conformance test, or test outcome changes. No new term includes are introduced.

## Revision Record (v0.4.5)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v0.4.4)` and every earlier record, table, and receipt shape are preserved verbatim except the synchronized specification-version fields this record explicitly owns. This amendment resolves the verified open findings of `AiReviews/AiReviewQnIRv0.8_DeepReview.md` (Part II.1–II.2): the required target-profile set `R` is recorded inside the §2 invocation domain with sealed-gateway non-emptiness (empty or unbound `R` is a malformed invocation; new conformance row `BOC-2-T14`, with the §7.4 amendment); §10.8 states the `W_gate` cross-store crash-idempotency requirement explicitly; §10.3 mandates upfront pre-reservation of receipt-sealing cost so `BUDGET_EXHAUSTED` can always be sealed; §3.1 clarifies the singleton admissible-set rule (fail-closed `INCONCLUSIVE` on decision-relevant `UNKNOWN` Tier-2 metrics, aligning §4 step 6, §8.3, and `BOC-1-T04`); §8.1 clarifies cross-modality direct comparison over a common finite domain; and §2.1 reserves the `__INVOCATION__` sentinel while §9.10 binds `adjudication_authority` and notes the `tier1`/`tier2` residence. The illustrative receipt and §14 are synchronized to `boc 0.4.5` / `simemp 1.4.4`, including the `ΔW_worst(c)` notation fix in §14. No result state, metric definition, or receipt field other than the synchronized specification versions and the §9.10 authority binding changes. No new term includes are introduced.

## Revision Record (v0.4.6)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v0.4.5)` and every earlier record, table, and receipt shape are preserved verbatim except the synchronized specification-version fields this record explicitly owns. This amendment is a **specification-version synchronization only**: it follows the `docs/simemp.md` v1.5.0 Two-Layer Duration Contract package and records `boc 0.4.6` / `simemp 1.5.0` in the illustrative receipt and §14. The parent policy's Tier-2 key `LexKey(c) = ( ImplicitDeps(c), perm_π(ΔW_worst(c), M_coupling(c), P_gap(c)) )` is unchanged, and the newly declared `U_crit` and `T_phys` are **not** comparison-key components and **not** receipt fields at Alpha; §9.10 gains no duration field, and adding one is a separate versioned artifact under §14. No result state, metric definition, invocation input, receipt field, canonicalization rule, conformance test, or test outcome changes. No new term includes are introduced.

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

**Required target-profile set `R` [v0.4.5].** The required target-profile set `R` is bound inside the invocation context of `P` (the DCC decision context) before evaluation and is part of the immutable bound inputs, alongside `C`, `P`, `W`, `π`, `B`, `A`, and `T`. For sealed-gateway invocations `R` MUST be finite and **non-empty**: an empty or unbound `R` is a malformed invocation and produces a validation error record, not a decision receipt (§9) — `P_gap(c) = 0` over an empty `R` MUST NOT be used to bypass the portability component. In an explicitly scoped provisional pre-gateway study invocation the bound profile MAY declare `P_gap` inapplicable; the receipt then records `P_gap = UNKNOWN` under that scope, and the invocation MUST NOT return `SELECTED` on portability grounds. The §7.4 amendment states the same rule at the metric definition.

### 2.1. Candidate identity

Each candidate MUST have:

- a stable candidate identifier;
- an immutable identity commitment for the artifact or design description evaluated;
- a declared dependency-lineage commitment;
- references to its Tier-1 and Tier-2 evidence.

Different declared identities remain distinct even if their descriptions appear equivalent. BOC MUST NOT infer candidate identity from a short hash comparison alone. Any canonical equivalence rule MUST be separately specified and evidenced. The canonical invocation sentinel `__INVOCATION__` (§10.8) is **reserved**: no candidate identity MUST equal it, and a `candidate_id` colliding with the sentinel is a malformed invocation.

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

**Singleton admissible set [v0.4.5].** When exactly one candidate passes Tier 1 (`|C_valid| = 1`), `SELECTED` still requires that candidate's complete Tier-2 key to be established: a decision-relevant `UNKNOWN` Tier-2 metric on the sole admissible candidate yields `INCONCLUSIVE`, unless the bound profile explicitly waives that optional Tier-2 metric for singleton admissible sets (recorded in the receipt). This fail-closed reading aligns §3.1 with §4 step 6 (the declared Tier-2 key is evaluated for every admissible candidate), §8.3 (an unresolved component that could affect the selected candidate blocks selection), and `BOC-1-T04` (unique minimality under the complete key).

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

**Amendment [v0.4.5].** `R` MUST be non-empty for sealed-gateway invocations: an empty or unbound `R` is a malformed invocation (validation error record, §9; conformance row `BOC-2-T14`), and `P_gap` MUST NOT default vacuously to `0`. The invocation-domain statement and scope rule are declared in §2.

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

**Cross-modality direct comparison [v0.4.5].** Direct numeric comparison between an exhaustive `MEASURED` maximum over finite `W` and a `FORMALLY_DERIVED` upper bound over the same finite `W` (same workload contract, cost-model version, and unit) **is permitted**: both are valid upper bounds over the whole common domain, so the numerically smaller governs. The no-displacement rule protects only a candidate's own full-domain worst-case bound: a finer (tighter, partial, or subdomain) value MUST NOT replace that candidate's declared full-domain bound without a declared, independently justified mapping.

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
    "boc": "0.4.6",
    "simemp": "1.5.0",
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
    "adjudication_authority": "<authority-id>",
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

The example intentionally uses placeholders and an illustrative unresolved result. It is not a receipt for an actual evaluation and MUST NOT be committed or presented as evidence of a completed BOC invocation. In this shape the `tier1` and `tier2` logical fields of §9.1 reside inside the per-candidate records of `candidates`, and `invocation.adjudication_authority` binds the adjudication authority `A` of §2.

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

**Receipt-sealing pre-reservation [v0.4.5].** Whenever receipt construction, verification, or sealing is charged to `B`, the evaluation plan MUST pre-reserve the worst-case sealing cost upfront, before Tier-1 evaluation begins. A `BUDGET_EXHAUSTED` result MUST therefore always be sealable within that reserved allocation (§9, §10.9); exhaustion of the evaluation sub-budget MUST NOT prevent sealing the `BUDGET_EXHAUSTED` receipt.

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

**Cross-store `W_gate` idempotency [v0.4.5].** The `op_id` reservation discipline above covers the candidate work budget `B` within the invocation's own checkpoint store. `W_gate` is deducted from the invoking principal's outer budget outside that store (`docs/simemp.md` §6), so checkpoint-local atomicity alone cannot prevent a crash between the outer debit and the checkpoint write from double-charging (or skipping) the fee on resumption. Crash-recovery idempotency for `W_gate` therefore REQUIRES one of: (a) co-committing the outer principal-balance debit and the initial BOC checkpoint in a single atomic transaction keyed by `op_id`; or (b) passing `op_id` as a mandatory idempotency key to the outer principal-balance ledger, which MUST deduplicate retries by that key. Where neither mechanism is available, the evaluator MUST stop with an unresolved recovery condition rather than risk double accounting.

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
| BOC-2-T01 | Candidate has one discoverable dependency absent from its commitment, in a pre-gateway synthesis/repair profile | `ImplicitDeps` increases by one |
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
| BOC-2-T13 | At a sealed SIMEMP Gateway, a candidate has a discoverable dependency absent from its commitment (`ImplicitDeps(c) > 0`) | Rejected at Stage 1 with `REJECTION_BY_GATEWAY`; no Tier-2 key assigned (`BOC-3-T03`) |
| BOC-2-T14 | Sealed-gateway invocation binds an empty or unbound required target-profile set `R` | Malformed invocation (validation error record, no decision receipt); `P_gap` MUST NOT default vacuously to 0 |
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

This document is a versioned, provisional implementation specification subordinate to `docs/simemp.md` §7. Version 0.3.0 added immutable decision-receipt content, evidence-manifest, canonicalization, integrity-commitment, signature, and verification requirements to the BOC-1 and BOC-2 decision and comparison rules. Version 0.3.1 clarified that these implementation specifications remain provisional pending equivalent native Qn artefacts, established Qn artefact precedence and mapping requirements, and limited conformance language to this provisional BOC profile. Version 0.4.0 adds a provisional operational evaluation protocol for deterministic scheduling, budget reservation and settlement, Tier-1 short-circuit recording, Tier-2 comparison completion, atomic checkpoints, interruption, recovery, idempotency, and operational reproducibility. It retains the parent policy correction from `P_coverage` to `P_gap`. Version 0.4.1 is a documentation-only correction: it removes a blank-line gap that split the §12 conformance table so that the BOC-4 rows rendered outside it, updates the illustrative receipt's specification-version field, and records co-attribution in the metadata. No requirement, result state, metric, receipt field, conformance test, or test outcome changed. Version 0.4.2 adds four provisional clarifications without changing any result state, metric, receipt field, conformance test, or test outcome: (1) the Stage-1 placement of the undeclared-dependency requirement `ImplicitDeps(c) = 0` under both `I_Id` and `I_Sec`, with `ImplicitDeps(c) > 0` admissible only inside pre-gateway synthesis/repair BOC profiles; (2) the `MEASURED`-scope rule restricting `ΔW_worst(c)` to exhaustive deterministic evaluation of a finite workload domain under the declared cost model; (3) the frontier-reduction pruning rule that skips a candidate strictly dominated at an earlier component `j < k`; and (4) the atomic persistence of every in-flight pre-operation budget reservation with each checkpoint. The illustrative receipt's specification-version fields are synchronized to `boc 0.4.2` and `simemp 1.4.1`. Version 0.4.3 resolves two verified DeepReview v0.6 findings: the §7 `ImplicitDeps` wording now fixes `LexKey(c)`'s four-component schema with `ImplicitDeps(c) = 0` first for all Tier-1-admitted candidates, and §10.8 frames `op_id` with a domain separator and length-prefixed components plus the `__INVOCATION__` sentinel. The illustrative receipt's specification-version fields are synchronized to `boc 0.4.3` and `simemp 1.4.2`. Version 0.4.4 resolves the verified DeepReview v0.7 finding on the §12 conformance surface: `BOC-2-T01` is scoped to pre-gateway synthesis/repair profiles and `BOC-2-T13` is added for sealed-gateway Stage-1 rejection of `ImplicitDeps(c) > 0`; the illustrative receipt's specification-version fields are synchronized to `boc 0.4.4` and `simemp 1.4.3`. Version 0.4.5 resolves the verified Deep Review v0.8 findings on the invocation domain and operational protocol: `R` bound inside `P` with sealed-gateway non-emptiness (new `BOC-2-T14`), the singleton admissible-set fail-closed rule, cross-modality direct comparison over a common finite domain, `W_gate` cross-store idempotency, mandatory receipt-sealing pre-reservation, the `__INVOCATION__` reservation, and the §9.10/§14 version synchronization to `boc 0.4.5` / `simemp 1.4.4`. The illustrative receipt's specification-version fields are synchronized to `boc 0.4.5` and `simemp 1.4.4`. Version 0.4.6 is a specification-version synchronization only: it records `boc 0.4.6` / `simemp 1.5.0` in the illustrative receipt and in this section, following the SIMEMP v1.5.0 Two-Layer Duration Contract, which declares the logical reference duration `U_crit` and the node-projected duration `T_phys` without adding a Tier-2 key component or a receipt field. No requirement, result state, metric, conformance test, or test outcome changed.

Any future change to result states, invocation inputs, evidence semantics, lineage/applicability rules, receipt fields, canonicalization, or commitment semantics MUST be made through a new versioned artifact under the repository's versioning discipline. When an equivalent Qn artefact becomes authoritative, update the mapping and disposition through a versioned change; do not leave duplicate competing definitions. Historical decision receipts remain immutable.

The parent policy is coordinated in `docs/simemp.md` v1.5.0. The two documents MUST remain aligned: changes to the Tier-2 key or metric direction require coordinated versioned updates. This BOC document remains provisional for implementation until its requirements have been mapped to, and where appropriate replaced by, equivalent accepted Qn artefacts.

### II.3 DCC Profile Registry & Monotonic Attenuation -- `docs/dcc_profile.md`


# DCC Profile Registry & Monotonic Attenuation

- **Version:** `v0.1.0-draft.9`
- **Status:** **Candidate Specification — Not Promoted**; QnLang `[PENDING]`, QnIR `[PENDING]`.
- **Date:** 2026-12-15
- **Authority:** `docs/simemp.md` §1 (Dependencies Determinism `H(S_t | D(S_t)) = 0`), §4.3 (DCC = Dependencies, Constraints, Capabilities; structural indirection; telemetry schema), §4.4 (Layer-0 Hardware Telemetry Envelope, two-axis consequentiality), §7 (BOC two-stage); `docs/boc.md` §1.1 (provisional status / Qn artefact precedence), §2 (invocation domain), §7 (Tier-2 metrics, `ImplicitDeps = 0` at sealed gateway); `docs/qnlang.md` §2.1, §4 (`Q(dcc)`, `contract_tag`), §6.2 Gates 1–14, §7.1–§7.3; `docs/qnPrimitive.md` §1.15/§5.9 (`κ_dcc`, `κ_t`, Axiom 13/14).

This page is a **new versioned artifact** under Axiom 13 (versioning creates a new immutable artifact; no in-place mutation of predecessors) and Axiom 14 (unverified candidates are explicitly tagged and cannot cross a SIMEMP gateway or achieve sealed execution without deterministic validation). It is **not** a change to any frozen source, corpus, glossary, or canonical spec. It defines the *shape* of a conformance contract; concrete parser/gate/validator enforcement is scoped to T93/T94 and later tasks.

## Revision Record (v0.1.0-draft.2)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.1 text and every record are preserved verbatim. This amendment documents the implemented fail-closed lattice and the verified `Q(use)` mixed-meet asymmetry (§3.1/§4), and updates the scoped follow-ups to their current candidate-code status (§6): T93, T94, T95, T96 and T98 are implemented in candidate code with `48/48` `src/qnir`, `84/84` `qnir_ref.py`, and `107/107` `src/qnlangc` at `7644923`. Promotion remains `[PENDING]`, and `Q(rsi)` OptCap admission plus runtime calibration remain unpromoted (not exercised). No new glossary slug or term include is introduced.

## Revision Record (v0.1.0-draft.3)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.2 text and its record are preserved verbatim. This amendment separates the **symmetric, commutative four-state meet semilattice `⊓`** (same-scope constraint intersection, `may_emit = ∧`) from the **asymmetric, non-commutative module-import attenuation `P_root ◁ P_lib`** (`T107`): `Q(use)` inherits the importing root's `may_emit`, minimizes `enc_max`/ceilings, and fails closed `E_GROUNDING_VIOLATION` on an unregistered result. The contradictory draft.2 bullet-3 clause that forced `may_emit(P_ctx) = false` under `∧` is replaced by the `◁` rule; the non-monotonicity of `◁` is recorded (`d ◁ pure-strict-1 → strict-1`, while `d ◁ pure-1` is rejected because no `(enc=5, emit=true, tight)` profile is registered). §5 clarifies Gate 14's `work_budget` (`U`) versus `S_max` (state cardinality) under `T112` and records QnIR's `argc`-only `f_max` parity. §6 refreshes the verified baseline to `48/48` `src/qnir`, `84/84` `qnir_ref.py`, and `116/116` `src/qnlangc` at `eed3a1f`, and adds `T107`/`T112` status. Promotion remains `[PENDING]`; `Q(rsi)` OptCap and runtime calibration remain unexercised. No new glossary slug or term include is introduced.

## Revision Record (v0.1.0-draft.4)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.3 text and its records are preserved verbatim. This amendment specifies **one additive candidate profile**, `qir-prof-loop-1` (`Q(dcc) dcc_loop_1;`), identical to the baseline tuple (`enc_max = qir-enc-5`, `may_emit = true`, `domains = {Qm}`, `opt_cap = {}`, `s_max = 4096`, `c_max = 8`, `f_max = 64`, `gateway = 20`) except `trip_ceiling = 8`, enabling bounded multi-iteration loops without mutating any frozen profile. `K = 8` is chosen against `s_max = 4096`: `(K+1)^k` admits `k <= 3` back-edges per SCC (`9^3 = 729`; `9^4 = 6561` refuses fail-closed pre-DP), while `K = 16` would refuse `k = 3` (`17^3 = 4913`) and inflate per-level worst-case traversal bounds with no added nesting depth. Closure: under `⊓` the five-state set is closed (`loop-1 ⊓ baseline = baseline` via `min(8,1) = 1`; `loop-1 ⊓ loop-1 = loop-1`; meets with `pure-1`/`strict-1`/`pure-strict-1` resolve to those states); under `◁`, `loop-1 ◁ pure-1` fails closed `E_GROUNDING_VIOLATION` (no `(enc=5, emit=true, tight)` member) while `loop-1 ◁ strict-1` and `loop-1 ◁ pure-strict-1` resolve to `strict-1`, and every `X ◁ loop-1` resolves to `X` (full analysis in §3/§4). This record is **spec-only**: no registry code changes here; T137 registers the profile in QnIR (`bhat.rs`/`qnir_ref.py`), T138 wires QnLang (`dcc.rs`/`canonical_ident`/Gate 14, including the required `trip_ceiling` discrimination so a trip-8 tuple cannot canonicalize to `d`), and `Q(loop)`/`Q(fold)` multi-block lowering follows T138. QnLang `[PENDING]` and QnIR `[PENDING]` stand; no new glossary slug or term include is introduced.

## Revision Record (v0.1.0-draft.5)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.4 text and its records are preserved verbatim (including the draft.4 `spec-only` annotations in §3/§4 and the §6 follow-up bullet, which now read as history). This amendment records the candidate-code implementation of the loop-1 profile chain: `T137` registers `qir-prof-loop-1` (`trip_ceiling = 8`) identically in QnIR Rust and Python (`76/76`, `84/84`); `T138` wires `dcc_loop_1` in QnLang with the `trip_ceiling` discrimination in `canonical_ident` and the full fieldwise `meet` beside `attenuate`; `T139`/`T140` lower `Q(loop)`/`Q(fold)` to multi-block `BR`/`JMP` loops under `trip_ceiling > 1` with Gate-14 ceiling checks, keeping trip-1 profiles on the unrolled path bit-for-bit; `T142` extends the lazy `Q(load)` `or_else` lowering to callees (`src/qnlangc` and `146/146`). §6 gains the implemented bullets and a supersession note for the draft.4 follow-up bullet. `leash`/`metabolic_cap` lowering and `Q(rsi)` OptCap / runtime calibration remain open and unpromoted; promotion remains `[PENDING]`. No new glossary slug or term include is introduced.

## Revision Record (v0.1.0-draft.6)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.5 text and its records are preserved verbatim except the specification-version fields and the corrections this record explicitly owns. This amendment resolves the verified open findings of `AiReviews/AiReviewQnIRv0.8_DeepReview.md` (Part II.12): §2's `telemetry_schema` gains the `τ_U` work-bound table and the `(ε_U, ε_t)` gateway slacks, matching `docs/simemp.md` v1.4.4 §4.3/§4.4; §3's `domains` column is reconciled with candidate code (no profile-carried domain restriction; program domains enter via §5 contract items, `Qchem` isolation preserved); §3.1's fail-closed example is corrected from `baseline ⊓ pure` to the asymmetric attenuation `d ◁ pure-1`; §5 records the landed T127/T177 `f_max` enforcement in QnIR against the still-open qnlangc Gate-14 `argc`-only gap, and scopes the `calibrated = true` admissibility condition strictly to `Q(reuse)` (`Q(bypass)` decoupled per `simemp.md` v1.4.4); §6 records T180–T182 (`src/qnir` `96/96`, `qnir_ref.py` `84/84`, `src/qnlangc` `201/201`) and refreshes the stale baseline counts. `Q(rsi)` OptCap and runtime calibration remain unpromoted and unexercised; no new glossary slug or term include is introduced.

## Revision Record (v0.1.0-draft.7)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.6 text and its records are preserved verbatim except the specification-version fields this record explicitly owns. This amendment closes the draft.6 residual `f_max` compiler gap (§5 amendment below): the emitted-envelope path now enforces QnIR's exact `max(peak, max_b arity(b)) <= f_max` metric per callee in `lower_with_target` (T192), while Gate 14 retains its pre-lowering `argc` conjunct and gates-only `--check` remains `argc`-only. No profile value, ceiling, charge, or fixture number changes; no new glossary slug or `term.html` include is introduced.

## Revision Record (v0.1.0-draft.8)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.7 text and its records are preserved verbatim except the specification-version fields this record explicitly owns. This amendment is the `dcc_profile.md` leg of the coordinated **Two-Layer Duration Contract** package (`docs/simemp.md` v1.5.0 §4.3/§4.4; `docs/boc.md` v0.4.6 version sync; `docs/qphy.md` v1.1.4). §2's `telemetry_schema` gains the stored compute-side and clock-side fields `τ_compute` (cycles per `U` on the critical path), `f_clk_ref` (minimum sustained reference clock in hertz), and `L_exec` (execution-lane floor, constrained to `1` in Alpha), and records that `U_crit` and `T_phys` are *derived* from the declared critical-path record and never stored. §4 gains the fieldwise composition rules for the whole telemetry schema, which draft.7 left undeclared even though §5 evaluates `Admit(Q(reuse))` over `P_eff`. §1/§2/§5 extend the uncalibrated bar from `reuse` lookup advantage to `T_phys` duration claims, leaving the platform-invariant `U_crit` available. §6 records that no `T_phys` receipt vector exists. No profile value, ceiling, charge, fixture, digest, or registry row changes; no new glossary slug or `term.html` include is introduced.

## Revision Record (v0.1.0-draft.9)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.8 text and its records are preserved verbatim except the specification-version fields this record explicitly owns. This amendment closes the draft.7 residual recorded in §5: gates-only `--check` no longer remains `argc`-only — `qnlangc --check` now runs the same non-committing lowering analysis as `--expose` on gate-clean programs, so the exact `max(peak, max_b arity(b)) <= f_max` metric (T192) and declared-budget checks reject `--check` identically to the emission path, while gate-dirty programs short-circuit unchanged (T203). No profile value, ceiling, charge, or fixture number changes; no new glossary slug or `term.html` include is introduced.

## 1. Epistemic status, isolation, and frozen-core preservation

- **Candidate only.** No clause below is native or canonical Qn semantics until promoted by the governing Qn policy. `boc.md` §1.1 applies: where a Qn artefact already covers a concern, that artefact remains authoritative; this page contains no conflicting semantics, only a provisional registry/contract surface.
- **Frozen-core preservation (bit-for-bit).** `qir-prof-golden-2` and the `84/84` corpus, K/C/B/F27/F6 blocks and digests are unchanged: `E = 5a438424...15da`, trace `369ada2b...5866`, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`. `qir-prof-golden-2` declares `gateway = 20 U`, `charge[1..16] = 4 U`, `trip_ceiling = 1`, `s_max = 4096`, `c_max = 8`, `f_max = 64`, under encoding `qir-enc-2`. `c_max`/`f_max` are the declared call-extension ceilings registered alongside the core profile record; they do not modify the frozen core bytes.
- **F19 isolation.** This spec lives at `docs/dcc_profile.md`; no `src/*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/qnlang.md`, `docs/qnPrimitive.md`, `docs/simemp.md`, `docs/boc.md`, `docs/_data/glossary`, or `docs/index.md` is edited. No new glossary slug or `` tag is introduced (plain Markdown/backticks only).
- **Uncalibrated profiles** are marked `calibrated = false` and **may not claim** `reuse` lookup-advantage admission (Axiom 14; `simemp.md` §4.3/§4.4 as amended at v1.5.0 — `Q(bypass)` is decoupled from calibration and governed solely by its `O(1)` algebraic identity preconditions). They also **may not claim** a `T_phys` duration bound (draft.8): an uncalibrated profile reports the platform-invariant `U_crit` only, because the clock and lane floors `(f_clk_ref, L_exec)` and the cycle bounds `(τ_compute, τ_t)` would otherwise be fabricated quantities.
- **Coordinated package (draft.8).** The F19 isolation bullet above scopes *this artifact's own* edit set: this page edits only `docs/dcc_profile.md`. The v1.5.0 SIMEMP amendment and the v0.1.0-draft.8 text here are one coordinated Axiom-13 package; the companion edits to `docs/simemp.md`, `docs/boc.md`, and `docs/qphy.md` are made in their own versioned artifacts, never from this page.

## 2. Canonical DCC Profile Record `P`

A profile is an immutable, content-addressed record with exactly these fields. All values are declared, never inferred; absent optional values are `unset` and **must not** be defaulted.

| field | type | declaration rule |
|---|---|---|
| `profile_id` | string | Closed-registry key; stable, lowercase hyphenated `qir-prof-*`. |
| **`dependencies`** | set of `{alias, path, sha-256}` | Explicit `Q(use)` content commitments (T44 `E_DIGEST_MISMATCH`), `deps` count and declared dependency projection `Π_D`. At a sealed SIMEMP gateway `ImplicitDeps = 0` (Tier-1 `I_Id`/`I_Sec`); any nonzero value is pre-gateway synthesis/repair only. |
| **`capabilities`** | record | `enc_max ∈ {qir-enc-2, qir-enc-3, qir-enc-4, qir-enc-5}`; `may_emit : bool`; `domains ⊆ {Qm, Qs, Qlog, Qphy, Qchem, Qbio}` with `Qchem ∩ {Qs} = ∅`; `opt_cap ⊆ {linear, cow, z_min, reuse, bypass}` (Step-6.3 `Q(rsi)` optimization rights). |
| **`constraints`** | record | `gateway ≥ 20 U`; `s_max ∈ 1..=4096`; `trip_ceiling ∈ 1..=4096`; `c_max ∈ 1..=8`; `f_max ∈ 1..=64`; optional `work_budget`, `leash_max`, `metabolic_cap` — each finite, declared in `U` or a declared unit, never a runtime sample. |
| **`telemetry_schema`** | record | `calibrated : bool`; `(α_compute, β_bus)` worst-case per-unit energy coefficients; `τ_U = {τ_U[reg], τ_U[L1], τ_U[L2], τ_U[L3], τ_U[DRAM], τ_U[storage], τ_U[remote]}` per-tier worst-case lookup **work** bounds in `U` (draft.6, matching `simemp.md` v1.4.4 §4.3/§4.4, refreshed to v1.5.0 at draft.8); `τ_t = {τ_reg, τ_L1, τ_L2, τ_L3, τ_DRAM, τ_storage, τ_remote}` cycles against a declared reference clock; `(ε_U, ε_t)` declared gateway overhead slacks (draft.6); `(κ_dcc, κ_t) ∈ [1, 64]` (recommended presets `2`, `4`); `τ_compute` declared worst-case compute cycles per `U` on the critical path (draft.8); `f_clk_ref` declared minimum sustained reference clock in hertz, against which every declared cycle bound is expressed (draft.8); `L_exec` declared execution-lane floor, dimensionless and constrained to `1` in Alpha (draft.8); `U_crit` and `T_phys` are **derived** from the declared critical-path record `(U_op_crit, {hits_tier})` and these fields and are **never stored** (draft.8, `simemp.md` v1.5.0 §4.4). When `calibrated = false`, `(α_compute, β_bus)`, `τ_U`, `τ_t`, `τ_compute`, `f_clk_ref`, and `L_exec` are conservative static bounds, no `Q(reuse)` advantage claim is admitted, and no `T_phys` bound is claimed. |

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
| `qir-prof-loop-1` | additive candidate (draft.4, spec-only) | `qir-enc-5` | `true` | `{Qm}` | `{}` | `s_max=4096`, `trip_ceiling=8`, `c_max=8`, `f_max=64`, `gateway=20` |

**`domains` column reconciliation (draft.6).** The `domains` column above records each profile's declared substrate domain set, **not** a restriction on the domains a program may contract: the candidate `DccProfile` record in `dcc.rs` carries no `domains` field at all, and no gate rejects a program for declaring `Qphy`, `Qchem`, `Qbio`, `Qs`, or `Qlog` contract items under a baseline profile. Program domains enter exclusively through the §5 `contract_tag` bindings (`Qs`/`Qphy`/`Qchem`/`Qbio`/`Qlog` items each add their domain; `Qchem ∩ {Qs} = ∅` isolation is enforced at Gate 8), and the §6.4 worked programs under baseline profiles (`Qphy`, `Qchem`, `Qbio`, `Qs + Qlog`) are admitted on exactly that basis. The `{Qm}` entries are therefore read as the substrate declaration of the frozen/additive tuples themselves (their declared arithmetic substrate is `Qm`), superseding any reading of the column as a program-domain allowlist.

**Meet closure (T95).** The four profiles `{baseline, qir-prof-pure-1, qir-prof-strict-1, qir-prof-pure-strict-1}` are closed under `⊓`: `baseline ⊓ X = X`; `pure-1 ⊓ strict-1 = pure-strict-1` (the fieldwise meet takes `enc_max=min(5,4)=4`, `may_emit=false ∧ true=false`, and the equal tight ceilings); `pure-1 ⊓ pure-strict-1 = pure-strict-1`; `strict-1 ⊓ pure-strict-1 = pure-strict-1`. This closes the DCC meet-semilattice over the declared candidate profiles so any composition of them resolves to a registered member. `⊓` is **symmetric and commutative** and applies only to same-scope constraint intersection; it is distinct from the asymmetric module-import operator `◁` of §4.

**Loop-1 meet closure (draft.4, spec-only).** Adding `qir-prof-loop-1` (baseline tuple with `trip_ceiling = 8`) keeps the set closed under `⊓`: `loop-1 ⊓ loop-1 = loop-1`; `loop-1 ⊓ baseline = baseline` (every field equal except `trip_ceiling = min(8,1) = 1`); `loop-1 ⊓ pure-1 = pure-1`, `loop-1 ⊓ strict-1 = strict-1`, and `loop-1 ⊓ pure-strict-1 = pure-strict-1` (minima on both sides reproduce the tight tuples, `trip_ceiling = min(8,1) = 1`). No meet with `loop-1` produces an unregistered combination, because `loop-1` differs from `baseline` only in `trip_ceiling` and every other profile has `trip_ceiling = 1`. The choice `K = 8` is justified against `s_max = 4096` in §2/§3.4 terms: the pre-DP structural bound `(K+1)^k <= s_max` per SCC admits `k <= 3` back-edges (`9^3 = 729`; `9^4 = 6561` refuses fail-closed), the SCC-additive sum charges `9 x |SCC|` per single-loop SCC so sequential loops accumulate linearly, and `K = 16` would refuse `k = 3` outright (`17^3 = 4913`). Registration in code is T137 (QnIR) / T138 (QnLang); until then `qir-prof-loop-1` is unregistered in artifacts and lookup of it must reject.

`T93` looks a profile up by `V.prof` (envelope key 3) and must resolve it to exactly one record above; unknown IDs are `REJECTION_BY_GATEWAY`. `qir-prof-golden-2` must remain the default for the frozen corpus so `84/84` and all fixtures stay byte-identical.

### 3.1 Backward-compatible `Q(dcc) <ident>;` surface mapping (`T94` grammar/registry pass)

Existing identifiers are **preserved verbatim**; new ones are additive:

| `Q(dcc) <ident>;` | mapped `profile_id` (target-dependent) |
|---|---|
| `d`, `dc`, `dcc0`, `dcc1`, `dcc2`, `dcc3`, `dcc4` | `--target qir-enc-4` → `qir-prof-ext-calls-1`; `--target qir-enc-5` → `qir-prof-ext-bootstrap-1` (target baseline, preserving all current fixtures/tests byte-for-byte) |
| `dcc_pure_1` | `qir-prof-pure-1` |
| `dcc_strict_1` | `qir-prof-strict-1` |
| `dcc_pure_strict_1` | `qir-prof-pure-strict-1` |
| `dcc_loop_1` | `qir-prof-loop-1` (draft.4 additive; resolves only after T137/T138 land) |

Any other `Q(dcc) <ident>;` is **unregistered** and must be rejected at Gate 10 with `E_GROUNDING_VIOLATION` (`docs/qnlang.md` §6.2 row 10), ending today's silent parse-and-discard. This mapping changes no `.qnl` fixture: every existing identifier already maps to the profile its target emits.

**Fail-closed resolution (`T96`, implemented in candidate code).** `canonical_ident` and `qnir_name` are total over the four closed lattice states `{baseline, qir-prof-pure-1, qir-prof-strict-1, qir-prof-pure-strict-1}` and yield **no** identifier for any other combination. An unclosed composition (for example the asymmetric attenuation `d ◁ pure-1`, whose tight ceilings inherit the root `may_emit = true` at `enc_max = 5` — a tuple no registry profile has — fails closed with `E_GROUNDING_VIOLATION`; it is never rounded to the baseline `d`, and it never escalates `may_emit` or `enc_max`. (Draft.6 correction: the unclosed shape is produced by `◁` import attenuation, not by the symmetric meet, which is closed over the registry by §3.) `T98` added the fixture coverage: a CLI `--check`/`--emit-qir` on an unregistered identifier rejects with no envelope written, and the module loader rejects the unclosed meet. Draft.4 adds one required discrimination (T138): today's `canonical_ident` branches test only `s_max`/`c_max`/`f_max`/`enc_max`/`may_emit` and never `trip_ceiling`, so a `trip_ceiling = 8` baseline tuple would wrongly canonicalize to `d`; T138 must add the `dcc_loop_1` branch (`trip_ceiling = 8` at baseline ceilings, `enc_max >= 5`, `may_emit = true`) ahead of the baseline branch and require `trip_ceiling = 1` in the baseline branch explicitly.

## 4. Same-scope meet `⊓` vs module-import attenuation `P_root ◁ P_lib`

Composing a Qn in a context (`Q(use)`, `Q(pattern)`, `Q(workflow)`, `modal_as`) derives a **new immutable** effective profile `(Qn, P_eff)`; operands are **never mutated in place** (Axiom 13). Two distinct operators are declared:

- **`⊓` (symmetric, commutative).** The same-scope lattice meet over the closed four-state registry (§3), applied fieldwise below. It requires `may_emit = ∧` and a registered result; it is **not** used for `Q(use)` imports.
- **`◁` (asymmetric, non-commutative).** `dcc::attenuate` for `Q(use)`: `P_eff = P_root ◁ P_lib` inherits the **importing root's** `may_emit`, takes `min` of `enc_max` and every declared ceiling, and fails closed `E_GROUNDING_VIOLATION` when the result is unregistered. It is non-monotonic over the registry: `d ◁ pure-strict-1 → strict-1` (tight ceilings, `enc=4`, root `may_emit = true`), while `d ◁ pure-1` is **rejected** because no `(enc=5, emit=true, tight)` profile is registered in QnIR.

The fieldwise rules below describe `⊓`; under `◁` the `may_emit` rule is replaced as stated above:

- `Deps(P_eff) = Deps(P_inner) ∪ Deps(P_ctx)` (union: a composed program inherits all commitments; `ImplicitDeps = 0` at the sealed gateway still requires every used dependency declared).
- `enc_max(P_eff) = min(enc_max(P_inner), enc_max(P_ctx))`.
- `may_emit(P_eff) = may_emit(P_inner) ∧ may_emit(P_ctx)` under `⊓`; under `Q(use)` attenuation the rule is **`may_emit(P_eff) = may_emit(P_root)`** — a pure library never disables the importing root's emission authority (`T107`). The draft.2 `may_emit(P_ctx) = false` clause is superseded for import composition; it remains true only for the library's own profile.
- `domains(P_eff) = domains(P_inner) ∩ domains(P_ctx)`; `Qchem ∩ {Qs} = ∅` is preserved.
- `opt_cap(P_eff) = opt_cap(P_inner) ∩ opt_cap(P_ctx)`.
- `s_max`, `trip_ceiling`, `c_max`, `f_max`, `work_budget`, `leash_max`, `metabolic_cap`: `min` of declared ceilings (unset on either side remains unset; explicit `unset` never defaults upward).
- `gateway`, `κ_dcc`, `κ_t`: `max` of declared values (gateway charge is additive at the boundary; margins must not be weakened by composition).
- `τ_U`, `τ_t`, `τ_compute`, `α_compute`, `β_bus`, `ε_U`, `ε_t`: `max` of declared bounds (draft.8). A composition must not narrow a declared ceiling, so the widest bound governs every derived duration; `τ_U` and `τ_t` were already read by §5 under `P_eff` but their composition rule is stated only here.
- `f_clk_ref`, `L_exec`: `min` of declared floors (draft.8) — the slowest reference clock and the fewest execution lanes govern, so a composed profile can never claim a shorter `T_phys` than either operand alone.
- A telemetry field unset on either side remains `unset` and never defaults to a bound; any unset field forbids a `T_phys` claim for the composed profile, exactly as `calibrated(P_eff) = false` does.
- `calibrated(P_eff) = calibrated(P_inner) ∧ calibrated(P_ctx)`; `false` forbids `reuse`/`bypass` advantage claims.

**Cross-module enforcement (`T107`).** `src/qnlangc/src/modules.rs` first checks every imported library under its own `Q(dcc)` profile, then — after `P_eff = P_root ◁ P_lib` is written onto the canonical root header — **re-checks every retained imported declaration with `gates::check` under `P_eff`**. A `dcc_pure_1` root importing a `d`/`dcc_strict_1` library that declares `![may_emit(...)]`, `emit`, or `Q(halt_with)` is rejected statically at Gate 13 with `E_UNDECLARED_TERMINAL_STATUS`, and no `.cbor` envelope is written; roots that own `may_emit` (`d ◁ d`, `d ◁ dcc_strict_1`, `dcc_strict_1 ◁ d`, `dcc_strict_1 ◁ dcc_strict_1`) remain accepted. An unclosed meet still fails closed `E_GROUNDING_VIOLATION`, never escalating to `d`.

### 4.1 Static / gateway rejection

- If any operation in `Qn` requires `enc > enc_max(P_eff)`, `may_emit = true` while `P_eff.may_emit = false`, a domain not in `domains(P_eff)`, or `opt_cap` not in `opt_cap(P_eff)`, the composition is **rejected statically** before lowering: `E_MODAL_OR_DOMAIN_LEAK` (domain/modal), `E_UNDECLARED_TERMINAL_STATUS` (emission), or `E_LOWERING_AMBIGUOUS`/target mismatch (encoding/opt-cap).
- If any declared ceiling in `Qn` exceeds the corresponding `min` in `P_eff`, reject with `E_SMAX_OR_BUDGET` (Gate 14); an unregistered/unknown `P_ctx` is `E_GROUNDING_VIOLATION` (Gate 10).
- At a sealed SIMEMP gateway, any discoverable undeclared dependency yields `ImplicitDeps > 0`; under `boc.md` §7 that is a Tier-1 `I_Id`/`I_Sec` failure → terminal status `REJECTION_BY_GATEWAY`, never a Tier-2 ranking burden. Tier-1 evidence uses `PASS`/`FAIL`/`UNRESOLVED`; `UNRESOLVED` that could change admission prevents a definitive `NO_ADMISSIBLE_CANDIDATE`.

**Verified `Q(use)` attenuation asymmetry (`T96`/`T98` fixtures).** A pure library import never disables the importing root's `may_emit`: `dcc_pure_1 ◁ dcc_strict_1` resolves to `dcc_pure_strict_1` (the pure root's `may_emit = false` is inherited while `◁` takes the minimum `enc_max`/`s_max`/`c_max`/`f_max`), whereas `dcc_strict_1 ◁ dcc_pure_1` resolves to `dcc_strict_1` (the strict root keeps `may_emit = true`, so its own `emit` remains authorized). A `dcc_pure_1` library that itself declares `![may_emit(...)]` is rejected by its own gates as `E_UNDECLARED_TERMINAL_STATUS`. This is the root-`may_emit` rule of §4, not an escalation.

**Loop-1 attenuation (draft.4, spec-only; T138 implements).** With `◁` = root-`may_emit` inheritance plus fieldwise minima (including `trip_ceiling`), every pair involving `loop-1` either resolves to a registered member or fails closed: `loop-1 ◁ baseline -> baseline` and `loop-1 ◁ loop-1 -> loop-1` (minima are the baseline tuple, `trip_ceiling = min(8,1) = 1` resp. `8`); **`loop-1 ◁ pure-1` is rejected** (`E_GROUNDING_VIOLATION`) — root-emit inheritance yields `(enc=5, emit=true, s_max=1024, trip=1, c_max=4, f_max=32)`, for which no profile is registered (the same shape as `d ◁ pure-1`); **`loop-1 ◁ strict-1 -> strict-1`** and **`loop-1 ◁ pure-strict-1 -> strict-1`** (root `may_emit = true` inherited, tight minima, `trip_ceiling = 1`). In the reverse direction every `X ◁ loop-1` resolves to `X` (`baseline`, `pure-1`, `strict-1`, `pure-strict-1` in turn): the library's `trip_ceiling = 8` never raises the result above the root's `trip_ceiling = 1`, so importing a loop-profile library into a trip-1 root yields the root's own profile (loop iterations inside the library remain bounded by the attenuated `1` — a library needing `trip > 1` must be imported only by a `loop-1` root, where `loop-1 ◁ loop-1 -> loop-1` preserves it). No pair escalates `enc_max`, `may_emit`, or any ceiling.

## 5. `contract_tag` binding & Step-6.3 `Q(rsi)` boundary

`contract_tag := "![" contract_item { "," contract_item } "]"` (`docs/qnlang.md` §4). Each item binds into `P_ctx`; nothing is silently dropped:

| contract item | bound field in `P_ctx` |
|---|---|
| `Qs(a, b)` | `domains += {Qs}`; dependency/capability contract for the step's symbolic domain |
| `Qphy(unit)` | `domains += {Qphy}`; unit identity for Gate 9 (`E_UNIT_MISMATCH`) |
| `Qchem` | `domains += {Qchem}`; abiotic isolation: `Qs ∉ domains` |
| `Qbio(x)` | `domains += {Qbio}` |
| `Qlog` | `domains += {Qlog}`; requires `may_emit(...)` (Gates 10/13) |
| `budget(W U)` | `work_budget = min(work_budget, W)`; finite declared work in `U`. Under **T112**, Gate 14 checks it against `P.work_budget` **only when `Some`**, never against `S_max` (a state cardinality); `lower.rs` separately checks `B_hat <= declared budget` and reports `E_SMAX_OR_BUDGET` |
| `leash(x : N u)` | `leash_max = N` (thermal/power leash at Layer-0 boundary; telemetry, never a logical budget) |
| `metabolic_cap(x)` | `metabolic_cap` from declared node envelope |
| `may_emit(id, ...)` | `may_emit = true` for the named terminal receipt ids; otherwise `false` |

**Gate-14 ceiling separation (`T112`).** `s_max` bounds declared structural loop states (Cartesian `∏(trip+1)` under `qir-enc-4`, SCC-additive sum under `--target qir-enc-5`), never work in `U`; `work_budget` is the optional declared work ceiling in `U`, and `lower.rs` owns `B_hat <= declared budget`. **`f_max`** currently bounds the declared callee `argc`, in parity with the implemented QnIR call extension (`docs/qnir_calls.md` `draft.36.2`), plus the hardcoded runtime backstops (`depth >= 8`, `argc > 64`); full frame-live-value enforcement remains an open hardening item.

**Amendment (draft.6 — `f_max` status and `Q(bypass)` decoupling).** The baseline `f_max` sentence above is superseded for the current context: QnIR now enforces exact simultaneous-liveness `F_max` (T127) extended to every block's arity (`max(peak, max_b arity(b))`, T177) at the static gateway and runtime backstops in both artifacts. Honestly recorded residual gap: **qnlangc Gate 14 still checks callee `argc` only** — a callee whose peak simultaneous liveness (or non-entry block arity) exceeds `f_max` can pass Gate 14 and emit an envelope QnIR then rejects; compiler-side peak-liveness parity remains open. Separately, `Q(bypass)` admissibility no longer requires `calibrated = true` (decoupled per `simemp.md` v1.4.4 §4.4: governed solely by its `O(1)` algebraic identity preconditions); item 2 below is scoped accordingly.

**Amendment (draft.7 — exact `f_max` peak-liveness parity landed; `T192`).** The residual gap recorded above is closed for the emission path: `lower_with_target` computes the exact QnIR gateway metric `max(peak, max_b arity(b))` per callee over the emitted blocks (backward liveness mirroring QnIR T127, arity term T177) and rejects with `E_SMAX_OR_BUDGET` — no envelope — when it exceeds the resolved profile's `f_max`. Gate 14's pre-lowering `argc` conjunct is retained; the gates-only `--check` mode remains `argc`-only (documented residual). No profile value, charge, or fixture number changes.

**Amendment (draft.9 — `--check` lowering parity landed; `T203`).** The residual recorded above is closed for the CLI check path: `qnlangc --check` runs `analyze_with_target` on gate-clean programs and merges its diagnostics, so exact `F_max` peak-liveness and declared-budget exceedances reject `--check` with `E_SMAX_OR_BUDGET` identically to emission; Gate 14's pre-lowering `argc` conjunct is retained and gate-dirty programs short-circuit without lowering. No profile value, charge, or fixture number changes.

**`Q(rsi)` admissibility (Step-6.3 OptCap boundary).** A candidate implementation `c` is admissible **only if all** of:

1. `strategy(c) ∈ opt_cap(P_eff)`;
2. `calibrated(P_eff) = true` **when** `strategy(c) = reuse` (Axiom 14: an uncalibrated profile may not claim lookup advantage; `κ_dcc`/`κ_t`, `τ_U`, and `τ_t` must come from a Historical Calibration Benchmark receipt; `Q(bypass)` is decoupled from calibration per `simemp.md` v1.4.4 and needs no calibrated profile); a `T_phys` duration claim requires `calibrated(P_eff) = true` for the same reason (draft.8), and an uncalibrated profile reports the platform-invariant `U_crit` only;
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
- **T107:** `modules.rs` re-checks every imported declaration under the canonical attenuated `P_eff = P_root ◁ P_lib`, rejecting `![may_emit]`/`emit`/`Q(halt_with)` statically at Gate 13 with no envelope written.
- **T112:** `QType::Contract` delegates `bound_hi`/`range`/`is_known_scalar` to its base with alias-resolution recursion; Gate 14 is target-aware (`qir-enc-4` Cartesian, `--target qir-enc-5` SCC-additive) and compares `![budget(W U)]` only with `work_budget`, never `S_max`.
- **T137:** `qir-prof-loop-1` (`trip_ceiling = 8`) registered in QnIR Rust (`bhat.rs` registry tuple) and Python (`qnir_ref.py`) with identical trip-traversal and pre-DP refusal parity fixtures (`src/qnir` `76/76`; `qnir_ref.py` `84/84`).
- **T138:** `dcc_loop_1` wired in QnLang (`dcc.rs`): `canonical_ident` loop branch ahead of baseline (tight/baseline require `trip_ceiling = 1`), `qnir_name` emits `qir-prof-loop-1` under both targets (`enc_max` is a ceiling), and a fieldwise `meet()` implements §4 beside the existing `attenuate()`; the full draft.4 closure table is test-asserted.
- **T139:** `Q(loop)` lowers to a reducible single-header multi-block `BR`/`JMP` loop under `trip_ceiling > 1` (trip-1 profiles keep the legacy unrolled path bit-for-bit); `max_path_charge` is a trip-aware `(block, remaining)` DP over dominator back-edges; Gate 14 rejects `trip(K)` above the profile ceiling.
- **T140:** `Q(fold)` likewise lowers to multi-block `BR`/`JMP` under `trip_ceiling > 1` (`ARR_LEN` once pre-loop, `(acc, i)` carried, empty ranges return `init`); Gate 14 counts literal fold iterations (`fold_iters`) and rejects ranges above the ceiling, counting folds in the SCC-additive sum only under `trip > 1` (dynamic endpoints uncounted statically).
- **T142:** lazy multi-block `Q(load)` `or_else` enabled inside callees (the T121 QnIR frame fix removed the blocker); fixture budgets re-adjudicated to measured `B_hat` (`qs_qlog` step `92 U` / route `176 U`, `call_worked` step `80 U`, envelope `1320` bytes); `src/qnlangc` `146/146`.
- **T180:** QnIR folds `OP_CALL` interiors inside the `B_hat`/`bhat_scc` DP per traversal in both artifacts (bottom-up; flat post-DP summation removed) with per-program runtime trip ceilings (`src/qnir` `96/96`; `qnir_ref.py` `84/84`).
- **T181:** `lower.rs` mirrors T180/T179 exactly (`dp_charge` in-DP folding + maximal-prefix latch terminals; emitted bytes unchanged; pins `20272`/`35956`/`40710`/`43672` intact).
- **T182:** Gate 14 uniform `(trip_ceiling+1)` pricing for every back-edge (loops and literal/dynamic folds) under `trip_ceiling > 1`, and path-sensitive affine evaluation in `gates.rs` (branch snapshots reconciled at joins, sequential `Q(2:split)` arms, loop-capture ban with carried-version exemptions, bare-expression drops); `src/qnlangc` `201/201`.

**Still open / unpromoted:**
- **T136 (this spec, draft.4):** `qir-prof-loop-1` / `dcc_loop_1` (`trip_ceiling = 8`) is specified candidate-only above; no code registers it yet. **T137 (QnIR):** register the tuple in `bhat.rs::profile_for_name` and the Python mirror with Rust==Python parity fixtures. **T138 (QnLang):** `dcc.rs` profile + `canonical_ident` `trip_ceiling` discrimination (§3.1) + Gate 14 trip accounting. **`Q(loop)`/`Q(fold)` multi-block lowering** under a `trip_ceiling > 1` profile follows T138. Until T137/T138 land, `qir-prof-loop-1` lookup rejects as unregistered. **Draft.5 supersession:** T137–T142 have since landed as recorded in the Implemented list above; the `leash`/`metabolic_cap` lowering and `Q(rsi)` OptCap / runtime-calibration items below remain open.
- `contract_tag` → `P_ctx` binding is declared here and gate-checked in part (`may_emit`, `budget`), but `leash`/`metabolic_cap` remain pass-through in lowering.
- `Q(rsi)` OptCap admission and runtime calibration remain **unpromoted and not exercised**: no committed vector drives `opt_cap` or a calibrated `reuse`/`bypass` advantage.
- **`T_phys` receipt vector (draft.8):** no committed vector exercises a `T_phys` bound, a `P_thermal` leash, or a duration receipt field. `docs/boc.md` §9.10 carries no duration field and Alpha does not add one, so `T_phys` is declarable and replayable from static tables but not yet receipted; promoting it into the receipt is a separate versioned artifact under `docs/boc.md` §14.
- Promotion of this candidate to native Qn semantics remains `[PENDING]` under `boc.md` §1.1.
- No `src/*` change is made here; `84/84` and K/C/B/F27/F6 (`E = 5a438424…15da`, trace `369ada2b…5866`) remain the verified baseline, now at `96/96` (`src/qnir`), `84/84` (`qnir_ref.py`), and `201/201` (`src/qnlangc`) after T180–T182 (the draft.3-era `48/48` and `116/116` figures above remain as their historical snapshots). QnLang `[PENDING]` and QnIR `[PENDING]` stand; promotion of this candidate remains `[PENDING]` under `boc.md` §1.1.

### II.4 Qm -- Quang Mathematics -- `docs/qm.md`


# Qm — Quang Mathematics: Constructive Numeric and Relational Substrate

| Field | Specification |
|---|---|
| **Document Title** | Qm — Quang Mathematics: Constructive Numeric and Relational Substrate |
| **Version** | 1.4.4 |
| **Last Updated** | 2026-12-13 |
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

## Alignment Record (v1.4.3)

Under **Axiom 13** this is a new versioned artifact; the `Alignment Record (v1.4.2)` and all prior records and tables are preserved verbatim. This amendment resolves the verified open DeepReview v0.7 findings of `AiReviews/AiReviewQnIRv0.7_DeepReview.md` without altering core `Qm` semantics: §5.3 corrects the zero-quotient condition of Euclidean division to `0 <= A < |B|` (a negative `A` can yield `C < 0` while `0 <= R < |B|` holds); §4.1 corrects the incremental-digit range for `k >= 1` to `κ(k)/κ(k-1) - 1` and clarifies `d_0 = q_0 ∈ ℕ_{≤ H_max}`; §5.5.I states the identity base's logarithmic height as `0` (`h(Q(1)) = 0`, distinct from the `Cons_B` chain depth `h_cons(Q(1)) = 1` of §3.6); and §5.3 distinguishes pre-dispatch gateway interception of division by origin (`REJECTION_BY_GATEWAY`) from runtime zero-divisor evaluation (`DIVISION_BY_ZERO_REJECTED`, `docs/abstractionLayers.md` §3.6 and `docs/qnir_semantics.md` §2.5). No numeric rule, tuple form, or committed vector changes. No new term includes are introduced.

## Alignment Record (v1.4.4)

Under **Axiom 13** this is a new versioned artifact; the `Alignment Record (v1.4.3)` and all prior records and tables are preserved verbatim except the two unbalanced-delimiter typos this record explicitly owns. This amendment resolves the verified open findings of `AiReviews/AiReviewQnIRv0.8_DeepReview.md` (Part II.3): §3.4's Form 1 collapsed residual is corrected to identically `Q(0)` (nonzero residuals are Form 2 handles, §5.7 rational pairs, or finer-quantum numerators); §4.3's `ZOOM=4` lowering is restricted to nonnegative mantissas per the frozen QnIR contract (negative dyadic leaves lower via `TUPLE` rational/sign wrapper or reject); §5.3/§5.6.III align negative factorials on the sealed `DIVISION_BY_ZERO_REJECTED` status and §5.5.III binds the indeterminate-origin receipt to `REJECTION_BY_GATEWAY` (both per `docs/abstractionLayers.md` §3.6); the §3.6/§4.3/§6 hash-equality clauses are qualified by F6/QO-24 canonical pre-image verification; and the unbalanced delimiters in §5.5.IV are corrected (the §5.5.II zoom delimiter was already balanced). No new term includes are introduced; the `terms_used` bijection is preserved exactly (35 == 35).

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

**Amendment [v1.4.4 — Form 1 residual correction; supersedes the collapsed-residual sentence above for the current context].** Since `δ_z(d) ≤ 1` at every zoom (κ(z) ≥ 1, §3.3), the only integer in the half-open cell `[0, δ_z(d))` is `0`: a **Form 1 collapsed residual is identically `Q(0)`** (the baseline clause "when additionally `r_z = Q(0)`" was vacuous). Nonzero residuals are never carried as collapsed integers: they are carried as Form 2 commitment handles, as canonical rational pairs (§5.7), or re-expressed at a finer declared zoom quantum (§4.1 cascade) where the cleared numerator is an integer count of finer cells. §5.1–§5.2 partitions and the §6 enclosures read consistently under this correction: the §6 point interval is the Form 1 case (residual exactly `Q(0)` after expansion), and a nonzero `r_A` there denotes the rational-pair/handle residual value, not a collapsed integer.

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

- **Incremental digits** $$d_k \in \{0, 1, \dots, \kappa(k)/\kappa(k-1) - 1\}$$ for $$k \ge 1$$ are the per-step quotients produced by the cascade, with $$d_0 \equiv q_0 \in \mathbb{N}_{\le H_{\mathrm{max}}}$$. The bound follows from $$r_z = d_{z+1} \cdot \delta_{z+1}(d) + r_{z+1}$$ with $$0 \le r_z \lt \delta_z(d) = Q(1)/\kappa(z)$$; it is stated as $$d_k \lt \kappa(k)/\kappa(k-1)$$ (the earlier $$\kappa(k+1)/\kappa(k)$$ was off by one step, masked under constant-ratio schedules but violated under `Factorial`). The cascade equation above is stated over incremental digits.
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

**Amendment [v1.4.4 — `ZOOM=4` sign restriction; supersedes the lossless claim above for the current context].** The claim that every dyadic leaf lowers losslessly with negated exponent is corrected: QnIR's frozen `ZOOM=4` contract (`docs/qnir_semantics.md` §2.3; the non-negative-mantissa restriction in `value.rs`) rejects a negative mantissa at nonzero exponent with `E_LOWERING_AMBIGUOUS`. `ZOOM=4` lowering is therefore restricted to nonnegative leaves (σ = ⊕, odd mantissa `q_{z_min}`); a negative dyadic leaf with `z_min > 0` lowers as an exact `TUPLE` rational (sign-magnitude numerator/denominator pair, §5.7) or a sign wrapper around the positive dyadic word, and MUST NOT be encoded as a negative-mantissa `ZOOM=4` word. Zero leaves are unaffected.

**Amendment [v1.4.4 — hash-equality qualification; applies at §3.6, §4.3 above, and §6].** The identity clauses stating `H(A) = H(B)` if and only if `A ≡ B` are qualified: value equivalence is equality of **canonical normalized encodings**; digest equality is a content-addressing index only, subject to canonical pre-image verification under F6/QO-24 (full encoding comparison, `qir-artifact-cmp-1` collision buckets). The §6 `Rel` equivalence branch reads accordingly (both residuals collapsed and canonical encodings equal after §4.3 normalization, hashes serving as the index).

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
- **Quotient determination:** $$C$$ is uniquely determined by the constraint equation; $$\sigma_C = \mathrm{sgn}(C)$$, with the **signed-zero guard** $$\sigma_C \to \odot$$ whenever $$C = Q(0)$$ (which occurs exactly when $$0 \le A \lt \lvert B \rvert$$; for a negative $$A$$ the Euclidean constraint yields $$C \lt 0$$ even when $$\lvert A \rvert \lt \lvert B \rvert$$ — e.g. $$A = -1, B = 3$$ gives $$C = -1, R = 2$$; §3.1).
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

**Amendment [v1.4.4 — negative-factorial terminal status].** The example above naming the negative-factorial argument of §5.6.III as a `NO_SOLUTION` case is corrected: `(−k)!` is intercepted as division by origin (§5.6.III) and records the sealed Axiom-6 terminal status `DIVISION_BY_ZERO_REJECTED` (`docs/abstractionLayers.md` §3.6 closed twelve-status set). `NO_SOLUTION` remains reserved for constructive impossibility proofs proper (for example the §5.5.IV even-root obstruction); bounded-search exhaustion remains `RECEIPT_BUDGET_EXHAUSTED` as stated.

#### Terminal Rejection

Attempted division by origin $$Q(0)$$ violates the DCC constraint and is intercepted deterministically at the gateway, emitting the immutable receipt `RECEIPT_DIVISION_BY_ZERO_REJECTED` with sealed Axiom-6 terminal status `REJECTION_BY_GATEWAY` and code `ERR_DIV_ZERO` for the **pre-dispatch gateway interception** (the earlier bare `REJECTED` label is not a sealed status; `docs/abstractionLayers.md` §3.6). A zero-divisor evaluated **inside the runtime** instead lifts to the sealed terminal `DIVISION_BY_ZERO_REJECTED` (`docs/qnir_semantics.md` §2.5, `DOMAIN_ERROR`), so the two paths are distinguished rather than conflated.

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

Evaluated at Layer 3 under `OP_FOLD`. The memory footprint expands linearly with the exponent: $$h(A^B) = B \cdot h(A) \le H_{\max}$$, evaluated on the reduced coprime form of $$A$$. The bound is tight for $$|A| \gt Q(1)$$; the identity base $$A = Q(1)$$ satisfies $$Q(1)^B = Q(1)$$ (logarithmic height $$0$$, since $$h(Q(1)) = \log(Q(1)) = 0$$ under §5.3's definition; the `Cons_B` chain depth $$h_{\mathrm{cons}}(Q(1)) = 1$$ of §3.6 is a distinct measure) for every exponent $$B$$, and a negative base carries the §5.5.II parity sign (odd $$B$$ flips $$\sigma$$, even $$B$$ preserves it) without changing the height. If the resulting bit size exceeds the metric envelope ceiling, compilation halts with `RECEIPT_EXPRESSION_TOO_COMPLEX`.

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

**Amendment [v1.4.4 — origin-exponent status binding].** `RECEIPT_INDETERMINATE_ORIGIN_EXPONENT` is not itself a sealed terminal status: an unparameterized `0^0` evaluation halts with sealed Axiom-6 terminal status `REJECTION_BY_GATEWAY` (`docs/abstractionLayers.md` §3.6), the indeterminate-origin receipt serving as its reason record. A profile carrying `DCC_ZERO_EXPONENT_v1` that defines the value explicitly is unaffected.

#### IV. Radical Morphisms and Dimensional Promotion
Roots are defined constructively as polynomial Diophantine equations under `OP_ROOT`:

$$\sqrt[n]{A} \implies \mathrm{Find} \; X \quad \mathrm{such} \; \mathrm{that} \quad X^n - A = Q(0)$$

- **Singularity of Root Zero ($$\sqrt[Q(0)]{A}$$):** Expressed as rational exponent $$A^{\frac{Q(1)}{Q(0)}}$$, extracting the $$Q(0)$$-th root requires division by origin in the exponent denominator. The gateway halts execution with `RECEIPT_DIVISION_BY_ZERO_REJECTED`.
- **Odd Roots of Negative Scalars ($$n \in \mathcal{Q}_{\mathrm{odd}}$$):** Because an odd number of spatial reflections preserves negative orientation ($$\ominus^n = \ominus$$), odd roots of negative quantities are algebraically closed within 1D discrete space ($$\mathcal{Q}_1$$). For example, $$\sqrt[3]{\ominus 8} = \ominus 2$$ under Terminal Exactness.
- **Even Roots of Negative Scalars ($$n \in \mathcal{Q}_{\mathrm{even}}$$):** In 1D scalar space, no orientation satisfies $$\sigma \otimes \sigma = \ominus$$. An attempt to compute $$\sqrt{\ominus A}$$ in 1D is intercepted by the gateway and promoted to Dimension 2 ($$d_2$$) as an oriented planar bivector blade in Clifford Geometric Algebra ($$\mathcal{C}\ell_{p,q}$$):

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

### II.5 Qs -- Quang Semantics -- `docs/qs.md`


# Qs — Quang Semantics: Constructive Relational Intent and Epistemic Grounding

| Field | Specification |
|---|---|
| **Document Title** | Qs — Quang Semantics: Constructive Relational Intent and Epistemic Grounding |
| **Version** | 1.3.5 |
| **Last Updated** | 2026-12-13 |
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

## Revision Record (v1.3.4)

Under **Axiom 13** this is a new versioned artifact; the v1.3.3 record and all prior records and tables are preserved verbatim. This amendment resolves the verified open DeepReview v0.7 findings of `AiReviews/AiReviewQnIRv0.7_DeepReview.md`: §6.2's `RECEIPT_INTENT_PARSE_AMBIGUOUS` trigger now cites the §6 two-stage BOC tie / unresolved-evidence condition (`docs/boc.md` §6) instead of the retired scalar "BOC compliance threshold"; §5.3's cross-reference is corrected to §§2.2 and 3.3; §4.1's `RECEIPT_UNANCHORED_ASSERTION_REJECTED` and the four §6.2 parser-boundary receipts are bound to sealed Axiom-6 terminal statuses; and §6's Metering paragraph no longer defers billing attribution, since `W_gate` is fixed in `docs/simemp.md` §6. No new term includes are introduced.

## Revision Record (v1.3.5)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v1.3.4)` and all prior records and tables are preserved verbatim. This amendment resolves the verified open findings of `AiReviews/AiReviewQnIRv0.8_DeepReview.md` (Part II.3 item 6 and item 7): an explicit Rung-0 vs Rung-1+ demarcation note is appended at the end of §1; §4's grounding metric is given a constructive rational/tier definition superseding the diagram's float bounds; §5.3's handle scope is re-targeted from the retired `qir-enc-1` to a future post-`qir-enc-5` extension slot; and §6's lifecycle wording is aligned with `docs/boc.md` §10 (PAUSED checkpoint record vs COMPLETED rejection receipt). No new term includes are introduced; the `terms_used` bijection is preserved exactly (29 == 29).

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

**Rung-0 demarcation [v1.3.5].** The following constructs specified in this file remain `[CANDIDATE]` specification with no Rung-0 implementation in `qnlangc` or `src/qnir`: Clifford semantic blades and Rational Cayley Rotors (§2–§3), the §6.1 Round-Trip Paraphrase & Co-Signing Handshake as an executed protocol (its §6.2 receipts are specified, not executed), `W_verbalize` as a computed charge (declared fee only; no verbalizer runs in Rung-0 code), and `r_social` beyond its opaque-handle scoping (§5.3). The Rung-0 executable surface is the typed pipeline of §6 steps 1–4 minus the handshake step; everything named here is a Rung-1+ design target and MUST NOT be read as implemented behavior.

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

**Grounding metric correction [v1.3.5; supersedes the float bounds in the spectrum diagram above].** The diagram's `0.3 < G < 1.0` notation is retired (Axiom 10 admits no floating literals). `G` is a constructive rational quantity: the exact fraction (present-and-verified anchorage receipts over required anchorage receipts, an exact `Qm` rational) of the statement's required anchorage — L0 sensor receipts for `MODAL_EMPIRICAL`, closure receipts for `MODAL_CONSTRUCTIVE`. The tiers are discrete and total over all `G >= 0`: `G = 1` (classes 1–2); `3/10 < G < 1` (`MODAL_HYPOTHESIS`); `0 < G <= 3/10` (`MODAL_HYPOTHESIS`, weak sub-tier); absent/`∅` (`MODAL_UNANCHORED`, rejected at the gateway). `MODAL_NARRATIVE` carries no `G` (context-sealed by author identity, §4.2). `G` is never computed from parser confidence scores or neural probabilities (§4.4); an uncomputable `G` is `UNKNOWN`, never a default.

### 4.1. The Lineage Verification Mandate
Under **Axiom 4** and **Axiom 5** ([`docs/qnPrimitive.md`](/qnPrimitive.html)), a statement cannot claim empirical truth through latent probability alone.  
If an artificial agent asserts: *"The motor temperature is 450°C"*, the gateway queries its lineage:
* If the lineage contains an unbroken causal chain terminating in a verified layer-0 hardware sensor receipt, it is admitted as `MODAL_EMPIRICAL`.
* If the assertion traces only to an internal neural probability distribution without sensor receipts, the gateway intercepts it:

$$\text{Gateway Action: } \mathrm{Reject}\Big(\mathcal{H}(\mathrm{Statement})\Big) \implies \text{Emits Receipt}$$

The gateway emits the rejection receipt `RECEIPT_UNANCHORED_ASSERTION_REJECTED` (sealed Axiom-6 terminal `REJECTION_BY_GATEWAY`; `docs/abstractionLayers.md` §3.6); the claim is physically barred from entering the execution pipeline.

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

Sections §2.2 and §3.3 conserve $r_{\mathrm{social}}$ but leave its logical type unspecified: representing $\text{Action} = (\text{Delegation} \times \text{Actor}) + r_{\mathrm{social}}$ as a Diophantine conservation constraint does not by itself say how multi-clause legal or safety obligations, deadline expirations, or secondary reparations are encoded into the residual once a primary obligation is only partially violated. The reviewer proposal recorded here anchors the semantics of `DCC_INTENT_CONTRACT_v1` in **resource-bounded dyadic deontic logic with contrary-to-duty (CTD) obligations**, composed with **dynamic epistemic logic (DEL)** for multi-agent state updates.

Under this candidate reading:

* Primary obligations

  $$\mathcal{O}_{\mathrm{actor}}(\alpha \mid W_{\mathrm{allowed}})$$

  , permissions $P(\alpha)$, and prohibitions $F(\alpha)$ carry explicit work budgets drawn from the contract's Metric Budget field.
* When a primary obligation goes unfulfilled, a **reparational secondary obligation** $\mathcal{O}(\beta \mid \neg\alpha)$ takes effect by construction — the contrary-to-duty structure.
* This gives $r_{\mathrm{social}} \neq Q(0)$ a rigorous logical type: a **persistent CTD obligation sub-DAG** that remains in the lineage until discharged by a matching receipt. Multi-clause obligations, deadline expirations, and secondary reparations then encode as additional CTD structure on the residual instead of silently vanishing at partial violation, which is exactly the anti-abandonment property §3.3 mandates.

The full formal calculus — sequent presentation, discharge rules, and the interaction of CTD structure with the **Axiom 6** terminal states — is deferred to a dedicated versioned update. This subsection records the candidate anchoring only, so that downstream files do not hard-code an untyped reading of $r_{\mathrm{social}}$ in the interim.

**Committed form and finite bounds [v1.3.1].** Until that update, $r_{\mathrm{social}}$ is scoped strictly as an **opaque Layer-3 commitment handle** `H(α_rem)` carried in `qir-enc-1` `EXT` key `7`; no consumer may interpret its bytes or infer CTD structure from the handle itself. This subsection remains gated `[CANDIDATE / NON-PROMOTING]` until finite DEL bounds are sealed: `W_worlds_max` on the possible-worlds enumeration and `K_max` on modal update depth, with exhaustion emitting `RECEIPT_BUDGET_EXHAUSTED` and `RECEIPT_EXPRESSION_TOO_COMPLEX` respectively. The handle commits to a residual sub-DAG; it is not a new epistemic credential, and §5.1/§5.2 continue to apply unchanged.

**Amendment [v1.3.5 — handle encoding slot].** The `qir-enc-1` `EXT` key 7 scoping above is superseded: no `qir-enc-1` exists in the QnIR v0.3 stack (envelope keys 0–9 are frozen/assigned under `qir-enc-2` through `qir-enc-5`). Until a versioned extension allocates it, `r_social` remains an opaque Layer-3 commitment handle carried outside the envelope key space; its eventual slot is a future post-`qir-enc-5` extension key allocated by versioned update, never key 7 of a retired encoding.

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

**Metering.** Every stage of the pipeline — parsing, deterministic measurement, BOC selection, verbalization, and co-signature verification — consumes finite compute and memory work and is metered under **Axiom 6**. Generation behind the stochastic boundary remains free; gateway-crossing validation work is billed to the invoking principal as the static `W_gate > 0` fee fixed in [`docs/simemp.md`](/simemp.html) §6 (the Two-Tier Boundary), with the inner QnIR ledger opening only against `W_budget = B_principal − W_gate`.

**Verbalization fee [v1.3.1].** Deterministic verbalization (`qir-verbalizer-1`, step 1 above) is a **pre-seal boundary transform**: it runs before the co-signature decision and is billed as a static, size-linear fee `W_verbalize(|Contract|)` inside the outer gateway fee `W_gate` fixed in `docs/simemp.md` §6 — not as an inner QnIR work posting. The charge is recorded regardless of the §6.2 outcome, including `RECEIPT_ROUNDTRIP_CONFIRMATION_REJECTED`, because the canonical read-back was produced in full before the principal could reject it.

**Human wait latency [v1.3.1].** The interval between presentation of the read-back and the principal's co-signature is not unmetered ambient time: the invocation enters the `PAUSED` lifecycle state of `docs/boc.md` §10 at an **atomic checkpoint receipt**, established before the transition to `RUNNING` on co-signature. `PAUSED` is a lifecycle state and not a BOC outcome; on rejection the invocation is `ABORTED` with its checkpoint preserved, and no sealing decision is manufactured from the wait.

**Lifecycle clarification [v1.3.5].** The `PAUSED` wait is recorded by an atomic checkpoint — a lifecycle checkpoint record under `docs/boc.md` §10.7, **not** a completed decision receipt (which §10.1/§10.7 forbid representing as one). Principal rejection in §6.1 instead emits the `COMPLETED` negative receipt `RECEIPT_ROUNDTRIP_CONFIRMATION_REJECTED` with sealed terminal `REJECTION_BY_GATEWAY` (§6.2 table); the invocation is `ABORTED` only in the checkpoint-lifecycle sense that no sealing decision is manufactured from the wait. The baseline wording above is superseded accordingly.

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
| `RECEIPT_INTENT_PARSE_AMBIGUOUS` | Multiple non-isomorphic candidate DAGs fit the prompt with equal two-stage BOC keys and unresolved three-valued evidence (`PASS`/`FAIL`/`UNRESOLVED`; §6, step 3, `docs/boc.md` §6) — the intent-level analogue of `ORDERING_INDETERMINATE_AT_ZOOM` ([`docs/qm.md`](/qm.html)) | No seal; sealed Axiom-6 terminal `INCONCLUSIVE`. The ambiguity is surfaced to the principal; the §6.1 handshake runs on the disambiguated set, or a fresh utterance is requested |
| `RECEIPT_INTENT_MODALITY_MISMATCH` | The candidate's declared epistemic modality conflicts with the Epistemic Scope of `DCC_INTENT_CONTRACT_v1` or with the §4.4 ceiling | The candidate is rejected at the boundary (sealed Axiom-6 terminal `REJECTION_BY_GATEWAY`) and re-typed no higher than `MODAL_HYPOTHESIS`, or re-proposed |
| `RECEIPT_INTENT_SCHEMA_MISMATCH` | The candidate fails structural validation against the `DCC_INTENT_CONTRACT_v1` schema (missing or ill-typed contract fields) | The candidate is rejected at the boundary (sealed Axiom-6 terminal `REJECTION_BY_GATEWAY`); no contractual obligations attach to it |
| `RECEIPT_ROUNDTRIP_CONFIRMATION_REJECTED` | The principal rejects the canonical read-back in §6.1 | The candidate is discarded (sealed Axiom-6 terminal `REJECTION_BY_GATEWAY`); a negative receipt is sealed in the lineage, and the failed parse path is recorded |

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

### II.6 Qlog -- Quang Logics -- `docs/qlog.md`


# Qlog — Quang Logics: Constructive Type Theory, Pattern Verification, and Epistemic Deduction

| Field | Specification |
|---|---|
| **Document Title** | Qlog — Quang Logics: Constructive Type Theory, Pattern Verification, and Epistemic Deduction |
| **Version** | 1.2.3 |
| **Last Updated** | 2026-12-13 |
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

## Revision Record (v1.2.2)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v1.2.1)` and all prior records are preserved verbatim. This amendment resolves the verified open DeepReview v0.7 findings of `AiReviews/AiReviewQnIRv0.7_DeepReview.md`: §5.2's breakeven prose is inverted to match the governing inequality (retrieval is admitted only when it is consequently faster and cheaper than direct inferential re-derivation); §6's Memory Wall Latency Harvester diagram replaces the deprecated `OP_REWRITE` alias with `OP_SATURATE`; §2.1 distinguishes the pre-dispatch gateway interception of division by origin (`REJECTION_BY_GATEWAY`) from runtime zero-divisor evaluation (`DIVISION_BY_ZERO_REJECTED`); and a Rung-0 vs. Rung-1+ demarcation note records which Qlog constructs are active in Rung-0. No new term includes are introduced.

## Revision Record (v1.2.3)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v1.2.2)` and all prior records are preserved verbatim. This amendment resolves the verified open findings of `AiReviews/AiReviewQnIRv0.8_DeepReview.md` (Part II.3 items 3 and 6, item 8 in part): §2.3 gains the `Q(reuse)` Rung-0 erasure clarification; §6 gains the harvester ephemeral/advisory bound and the Rung-1+ hardware-hypothesis framing; §4.3 item 3's ceiling is renamed to logical-work wording. The v1.2.0 record row 2 `H(S_t` escaped-pipe rendering was checked and is correct Markdown table escaping inside its table cell — no change. No new term includes are introduced; the `terms_used` bijection is preserved exactly (28 == 28).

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

Quang Patterns capture structural, algebraic, and physical causality. They are intent-neutral and evaluate identically across all nodes, whether resolving to `SUCCESS` (terminal-exactness; the earlier `SUCCESS_EXACT` label is an informal exactness description, not a sealed Axiom-6 terminal status) or an invariant terminal fault (e.g., `RECEIPT_DIVISION_BY_ZERO_REJECTED`: a pre-dispatch gateway interception surfaces as `REJECTION_BY_GATEWAY`, while a zero divisor evaluated inside the runtime lifts to the sealed `DIVISION_BY_ZERO_REJECTED` of `docs/qnir_semantics.md` §2.5).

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

**Rung-0 demarcation [v1.2.2].** At Rung 0, `Q(pattern)`, `Q(workflow)`, and `Q(reuse)` are active; `Q(abduce)` and `Q(prefetch)` (specified in §6.3 and §7.2) are deferred to Rung 1+ per `docs/qnlang.md` §5.4. **[v1.2.3 clarification]** `Q(reuse)` at Rung 0 is a `0 U` domain-erasure identity in lowering (`docs/qnlang.md` §7.1; calibrated `reuse`/`bypass` admission is unexercised per `docs/dcc_profile.md` §6): the two-axis `Admit(Q(reuse))` predicate is fully specified but no calibrated lookup admission is executed at Rung 0, and `Q(bypass)` is likewise decoupled from calibration per `docs/simemp.md` v1.4.4.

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
3. **Finite Logical Work Ceiling:** Bounded by an explicit work allocation: $W(M_{\mathrm{new}}) \le W_{\mathrm{budget}}$ in units of $U$.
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
- **The Two-Axis Inferential Breakeven Predicate [v1.2.0 — CANDIDATE]:** Hash retrieval across the Memory Wall is admitted only when **retrieval is consequently faster and cheaper than the direct inferential path** — advantage declared on **both axes** of the Layer-0 Hardware Telemetry Envelope ([`docs/simemp.md`](/simemp.html) §4.4), instantiating the canonical predicate of [`docs/qnPrimitive.md`](/qnPrimitive.html) §1.15/§5.9:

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
 │ 1. Background Equality Saturation : Apply OP_SATURATE rules via Q(rsi).     │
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

**Amendment [v1.2.3 — harvester observability bound; supersedes the commit-timing reading above for the current context].** Background equality saturation (`OP_SATURATE`), speculative candidate auditing, and Markov transition-weight recomputation are strictly **ephemeral and advisory**: their outputs never mutate state visible to governed replay on the basis of physical bus-arrival timing or thermal throttling, preserving the Observational Determinism Invariant of `docs/simemp.md` §1 (`H(S_t | D(S_t)) = 0`). Any harvester result that is to affect governed execution MUST cross a deterministic step-count boundary as a declared, receipted input — never a same-cycle commit gated on bus data arrival. The "read-only registers / single-cycle commit" model of §6.2 is a **Rung-1+ hardware co-design hypothesis**, not a claim about commodity Layer-0 silicon; absent specialized shadow-register or transactional hardware it MUST be read as a bounded-step yield model (L1-scratchpad residency with deterministic-step preemption).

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

### II.7 Qphy -- Quang Physics -- `docs/qphy.md`


# Qphy — Quang Physics: Discrete Field Dynamics, Computational Thermodynamics, and Physical Entropy Accounting

| Field | Specification |
|---|---|
| **Document Title** | Qphy — Quang Physics: Discrete Field Dynamics, Computational Thermodynamics, and Physical Entropy Accounting |
| **Version** | 1.1.4 |
| **Last Updated** | 2026-12-14 |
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

## Revision Record (v1.1.2)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v1.1.1)` and all prior records are preserved verbatim. This amendment resolves the verified open DeepReview v0.7 finding of `AiReviews/AiReviewQnIRv0.7_DeepReview.md` on §7.1: swapping two homogeneous differential forms flips the orientation `σ` if and only if both degrees `p` and `q` are odd (`(-1)^{p·q} = -1`); if either factor has even degree, they commute. No rule, anchor, or committed byte changes. No new term includes are introduced.

## Revision Record (v1.1.3)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v1.1.2)` and all prior records are preserved verbatim. This amendment resolves the verified open findings of `AiReviews/AiReviewQnIRv0.8_DeepReview.md` (Part II.3 items 6 and 8): §7.1 gains the `leash(...)` Rung-0 erasure clarification; §4.1 mirrors the epistemic entropy-export clarification of `docs/simemp.md` §4.2; §7.2 item 4's ceiling is renamed to logical-work wording; §6.2 states the telemetry-envelope coupling between the double leashes; and the §5 `Q(Z_bus)` row's "static leakage leak" typo is corrected. No new term includes are introduced; the `terms_used` bijection is preserved exactly (32 == 32).

## Revision Record (v1.1.4)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v1.1.3)` and all prior records are preserved verbatim. This amendment is the `qphy.md` leg of the coordinated **Two-Layer Duration Contract** package (`docs/simemp.md` v1.5.0 §4.3/§4.4; `docs/dcc_profile.md` v0.1.0-draft.8; `docs/boc.md` v0.4.6 version sync). Four changes are stated here. First, §4.2 states the **time dual** of the Joule-per-`U` translation: the declared compute-side cycle bound `τ_compute` and the minimum sustained reference clock `f_clk_ref`, so the device translation is the pair `(τ_compute, f_clk_ref)` alongside `(α_compute, β_bus)`. Second, §4.3 identifies the frequency symbol `f` of the bus-dissipation formula as that declared reference clock `f_clk_ref`, closing a previously dangling symbol. Third, §5.1 anchors duration bounds as `Qphy<unit(s), T>` and power bounds as `Qphy<unit(J/s), T>` — both already admissible under the `unit_atom`/`unit_expr` grammar, and distinct under Gate 9 string equality, so neither may be abbreviated to `W`. Fourth, §6.2 supplies the missing **rate** coupling `E_phys · 1 ≤ P_thermal · T_phys`, cross-multiplied in exact rational arithmetic, which makes the previously declared-but-unused `P_thermal` cap enforceable. No term includes are introduced; the `terms_used` bijection is preserved exactly (32 == 32).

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

**Amendment [v1.1.3 — epistemic export mirror].** Mirroring `docs/simemp.md` §4.2: the entropy exported by a bounded receipt is **epistemic, not thermal** — a receipt compresses audit state for an external verifier, reducing the verifier's information uncertainty about the transition it attests. The physical act of allocating, hashing, signing, and transmitting that receipt is itself irreversible Layer-0 work and **increases** internal dissipation (`dS_internal > 0`) on the emitting node; the Prigogine balance above is an accounting-structure analogy, not an identity of thermodynamic quantities, and the physical energy ledger is carried separately by the Layer-0 Hardware Telemetry Envelope (§4.2, `docs/simemp.md` §4.4).

### 4.2. Physical Calibration of the Abstract Compute Unit U
The transition from local origin Q(0) to unit Q(1) defines the Abstract Compute Unit U:
- **The Landauer Bound:** At ambient temperature ($T = 300\text{ K}$), erasing one bit of physical information dissipates minimal thermodynamic work into the environment:

$$W(U) \ge k_B T \ln 2 \approx 2.87 \times 10^{-21} \text{ J}$$

- **Platform Invariance:** In software compilation, $U$ serves as the invariant accounting quantum. Physical hardware translation layers parameterize device-specific Joule-per-$U$ conversion factors without altering high-level metric envelopes. The same translation layers parameterize a **time dual** [v1.1.4]: the declared compute-side cycle bound `τ_compute` (worst-case compute cycles per $U$ on the critical path) and the declared minimum sustained reference clock `f_clk_ref` in hertz. The energy coefficients `(α_compute, β_bus)` and the time parameters `(τ_compute, f_clk_ref)` are both Layer-0 telemetry metadata (the Two-Layer Duration Contract of `docs/simemp.md` §4.4, v1.5.0); neither alters the high-level metric envelope, and $U$ remains device-independent.

### 4.3. The Capacitive Memory Wall Transport Impedance
Moving a packet of bits across a distance $\ell$ on physical silicon requires charging the parasitic capacitance $C$ of the metal interconnect at operating voltage $V$ and clock frequency $f$:

$$P_{\mathrm{bus}} = \alpha C(\ell) V^2 f + I_{\mathrm{leak}} V$$

**Reference-clock binding [v1.1.4].** The frequency symbol `f` in this dissipation formula is the profile's declared minimum sustained reference clock `f_clk_ref` of `docs/simemp.md` §4.4 (v1.5.0): the same clock that every declared per-tier cycle bound `τ_t` and the compute-side cycle bound `τ_compute` are expressed against, and the denominator of the node-projected duration `T_phys`. Bus dissipation and duration therefore share one declared reference clock rather than two independent frequency parameters.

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
 │          │ (Ohmic Line Dissipation)    │ impedance and static leakage current. │
 ├──────────┼─────────────────────────────┼────────────────────────────────────┤
 │ Q(gauge) │ DCC_ANCHOR_DEC_D_v1         │ Verified via discrete coboundary   │
 │          │ (Poincaré Coboundary d²≡0)  │ topological nilpotency on mesh K.  │
 └──────────┴─────────────────────────────┴────────────────────────────────────┘
</pre>

**Canonical anchor naming [v1.1.0 — CANDIDATE].** The anchor contract designations of the table above — `DCC_ANCHOR_SECOND_LAW_v1`, `DCC_ANCHOR_CAUSAL_HORIZON_v1`, `DCC_ANCHOR_ACTION_PLANCK_v1`, `DCC_ANCHOR_MEMORY_WALL_v1`, and `DCC_ANCHOR_DEC_D_v1` — are the canonical Layer-0 calibration-benchmark anchor names of this specification: they are the designations under which the physical Q(anchor) spectrum of §5 is calibrated and referenced by Layer-0 telemetry anchoring (the role `docs/simemp.md` records for this file). The prototype spellings `Q(Zbus)` and `Q(th2)` used by the condensed specification ([`docs/AiReviews/Qn-Universe_to_QnIR-v0.1_Condensed-Specification_DRAFT-v0.1.pdf`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/Qn-Universe_to_QnIR-v0.1_Condensed-Specification_DRAFT-v0.1.pdf)) are not canon artifacts of their own: `Q(Zbus)` denotes `Q(Z_bus)` (`DCC_ANCHOR_MEMORY_WALL_v1`), and `Q(th2)` denotes `Q(th_2)` (`DCC_ANCHOR_SECOND_LAW_v1`).

### 5.1. Universal Physical Anchors and Capability Contracts
- **Q(th_2) (The Second Law Anchor):** Built from sampled thermal receipts and $\ln 2$ continued fraction generators. Enforces non-zero heat dissipation for bit-erasure.
- **Q(c) (The Relativistic Causal Horizon Anchor):** Built from local dielectric propagation delays. Enforces finite signal speed ($\tau \ge \Delta x / v_{\mathrm{signal}}$). **[v1.1.4]** This anchor is where declared duration bounds are typed: a projected duration is a `Qphy<unit(s), T>` quantity and a power/rate bound is a `Qphy<unit(J/s), T>` quantity. Both spellings are admissible — `s` is a declared `unit_atom` and `J/s` a declared `unit_expr` ratio — and they are distinct strings under Gate 9 equality, so a duration MUST NOT be spelled `unit(m s)` and a rate MUST NOT be abbreviated to `unit(W)`.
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

**Coupling [v1.1.3].** The two leashes above are coupled only through the Layer-0 Hardware Telemetry Envelope of `docs/simemp.md` §4.4: the Internal Leash's logical work `U_op`/`U_mem` converts to physical energy via the declared coefficients, and the External Leash is satisfiable only if that converted energy (plus the trajectory's kinetic/potential terms) fits `E_battery` — concretely, `α_compute · U_op + β_bus · U_mem <= E_battery` with `α_compute`/`β_bus` the profile-fixed worst-case coefficients. No direct identity between `U` and Joules exists; the envelope inequality is the sole coupling, and both leashes MUST be checked against it at admission.

**Rate coupling [v1.1.4].** The envelope above bounds *energy*, not *power*, so a declared thermal cap in Watts was previously unenforceable: a rate needs a duration, and the envelope declared none. The Two-Layer Duration Contract of `docs/simemp.md` §4.4 (v1.5.0) supplies the node-projected `T_phys` in exact SI seconds, and the thermal leash becomes the cross-multiplied rate inequality `E_phys · 1 <= P_thermal · T_phys` — equivalently `P_thermal >= E_phys / T_phys` — with `P_thermal` declared as `Qphy<unit(J/s), T>` so that `unit(J/s) · unit(s) = unit(J)` holds by construction. The check MUST be performed by cross-multiplication in exact rational arithmetic, never by forming `1 / T_phys` or `1 / f_clk_ref` in floating point. Both sides remain Layer-0 telemetry metadata: they gate the leash at the node boundary and never feed back into a logical budget or an admission predicate.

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

### II.8 QnLang -- Rung-0 Candidate Specification -- `docs/qnlang.md`


# QnLang — Rung-0 Candidate Specification (High-Level Authoring Language)

| Field | Specification |
|---|---|
| **Document Title** | QnLang — Rung-0 Candidate Specification (High-Level Authoring Language) |
| **Version** | 0.1.0-draft.31 |
| **Last Updated** | 2026-12-15 |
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

**Immutable scalars** (`Qm`, `Qleaf`, `rat`, `TermH`) are copyable: they carry no mutable state and can be referenced repeatedly. **Governed containers** (`Q(array)`, `Q(table)`) obey linear ownership across `Q(store)`, `Q(arr_set)`, and `Q(drop)`: every container value is consumed exactly once by its terminal transition. `Q(arr_set)` linearly consumes its source `Q(array)` and returns a fresh array version; it does not mutate in place. `Q(fold)`, `Q(load)`, `Q(arr_len)`, and `Q(arr_get)` take an immutable borrow and do not consume the container. SSA names are **never rebound**; a second mint of the same name is `E_NAMESPACE_COLLISION`, a standing well-formedness invariant enforced ahead of the 14 semantic gates.

Rung-0 default memory discipline is affine: a binding is consumed exactly once unless declared persistent. When structural sharing across versions is needed, the source names an admitted persistent container:

- `Q(array)` → `RRBTree-16` under `qir-enc-3` / `qir-prof-ext-containers-1`;
- `Q(table)` → `MerkleBTree-16` under the same profile;
- the general family is the Q(dataStruc) contract class, whose no-implicit-heap rule is inherited verbatim.

Choosing linear vs COW, and deciding when `z_min` normalization pays for itself, are Step-6.3 `Q(rsi)` obligations; neither is implicit.

**Affine evaluation rulings (v0.1.0-draft.13; `T182`).** Affine linearity is evaluated path-sensitively: `Q(match)` and `Q(load)` `or_else` arms evaluate on isolated consumption snapshots reconciled at the join — an outer container consumed in mutually exclusive arms is admitted, while consumption on only some arms rejects (`E_AFFINE_MISSING_DROP` at the first consuming span, reconciled to the unanimous state). `Q(2:split)` arms are **sequential**, not branches: the guarded-sum lowering evaluates both arms, so both-consume is `E_AFFINE_DOUBLE_CONSUME`. Inside `Q(loop)`/`Q(fold)` bodies, consuming an outer-scope linear container (drop, version-producing `Q(arr_set)`/`Q(store)`/`Q(batch)` without a carried result, or a consuming call) is rejected as a loop capture; loop-local containers, fold binders, and version chains whose result is rebound under the same name or flows to the loop tail (the T144 carried-bind shape) remain admitted. A bare expression statement (`expr;`) discarding a container-typed result (`Q(arr_new)`, `Q(tbl_new)`, `Q(arr_set)`, `Q(store)`, a container-returning call) rejects with `E_AFFINE_MISSING_DROP`. The standing `E_NAMESPACE_COLLISION` invariant governs **source** binds (per scope root): loop-carried threading is a lowering-internal mechanism that binds carried values to block arguments, not a source re-mint, so T144 carried shapes do not collide with it. `Q(2:if)` arms are lazy branches evaluated on isolated snapshots reconciled unanimously at the join (like `Q(match)`), never sequential like `Q(2:split)`; a tail-less `Q(2:if)` or `Q(match)` arm is admitted only when every non-halting arm is tail-less (arity-0 join) or the arm halts, and mixed value/no-value arms fail closed at lowering. `Q(break)` (T198) is admitted only inside a `trip_ceiling > 1` `Q(loop)` body (never in `Q(fold)`, `Q(2:split)` arms, or trip-1 profiles): its value, when present, replaces the loop tail on the break edge itself. **Loop-exit reconciliation (v0.1.0-draft.29; `T211`, superseding the T198 v1 restriction in this paragraph):** a governed container first declared inside a loop body is admitted iff it is consumed on every reachable exit — each `Q(break)` exit and the fallthrough/latch path (a body ending in an unconditional direct break has no fallthrough requirement); branch arms terminated by `Q(break)` do not flow to their join and are reconciled per-exit instead of by join unanimity; missing consumption on any exit is `E_AFFINE_MISSING_DROP`, double consumption stays `E_AFFINE_DOUBLE_CONSUME`, and the T182 loop-capture ban on outer containers is unchanged.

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
| `Q(2:cons)` / `Q(2:split)` / `Q(2:chirality)` / `Q(2:if)` | pair construction, affine pair elimination, orientation bit, lazy two-way branch (T195; eager guarded-sum elimination remains `Q(2:split)` only) |
| `Q(3:cmp)` | exact trivalent comparison (`-1/0/1`) |
| `Q(4:zoom_cmp)` | comparison under minimal-zoom normal form |
| `Q(5:leaf)` | canonical content leaf (`0x00` domain) |
| `Q(6:sym)` | declared symmetry / `Q(bypass)` identity class |
| `Q(7)` | bounded fold anchor |
| `Q(8)` | frame/permutation anchor |
| `Q(9)` | agent/delegation anchor |

The Q(bypass) suite of `Q(6:sym)` is the zero-cost identity surface; Q(reuse) is the declared lookup surface; direct exact compute is the fallback under the two-axis breakeven of `docs/qnPrimitive.md` §1.15/§5.9. In the sealed `qnlangc` baseline this surface is `[PENDING]` (T207): the sixteen-rule suite is owned by `docs/qexpr.md` §4.6.1 at Layer 3, `Q(bypass)(e)` and bare `Q(bypass)` / `Q(6:sym)` values fail closed with `E_LOWERING_AMBIGUOUS`, and only the identity wrappers of §7.1 lower at zero cost.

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
                  | "nonzero(" ident ")"
                  | "may_emit(" ident { "," ident } ")" ;

param_list       := ident ":" qtype { "," ident ":" qtype } ;
variant_arm      := ident [ "(" [ param_list ] ")" ] ;
ident            := letter { letter | digit | "_" } ;
string           := "\"" { letter | digit | "_" | "-" | "." | "/" } "\"" ;   (* quoted module path *)
hex64            := ( digit | "a" | ... | "f" | "A" | ... | "F" ) 64 ;
qualified_ident  := ident { "::" ident } ;        (* a bare ident is the 1-segment case; alias::name imports *)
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

primary          := qprim | qualified_ident | "(" expr { "," expr } ")"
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
                  | ( "Q(div_euc)" | "Q(mod_euc)" ) "(" expr "," expr ")"
                  | "emit" ident ;

structured       := "Q(2:split)" "(" expr ")" "{" "T" "->" block [ ";" ] "F" "->" block [ ";" ] "}"
                  | "Q(2:if)" "(" expr ")" "{" "T" "->" block [ ";" ] "F" "->" block [ ";" ] "}"
                  | "Q(match)" "(" expr ")" "{" { match_arm } "}"
                  | "Q(fold)" expr "over" range "init(" expr ")"
                       "as" "(" ident { "," ident } ")" block
                  | "Q(loop)" ( "trip(" uint ")" | "@[" "trip(" uint ")" "]" ) block
                  | "Q(break)" [ "(" expr ")" ]
                  | "Q(load)" "(" expr "," expr ")" "@[" "trip(" uint ")" "]"
                       "->" target_pat [ "or_else" block ] ;

match_arm        := match_head "->" ( block [ ";" ] | expr ";" ) ;
match_head       := qprim | "else" | qualified_ident ;

postfix          := primary { "." ( uint | ident | ident "?" ) | "(" [ expr_list ] ")" } ;
unary            := [ "-" | "~" ] postfix ;
binary           := unary { ( "+" | "-" | "*" | "=" | "!=" | "~="
                         | "<" | "<=" | ">" | ">=" | "&&" | "||" ) unary } ;
range            := "[" expr ( ".." | "..<" ) expr "]" ;
expr             := binary | range ;

bind             := expr "->" target_pat [ ":" qtype ] ";" ;
stmt             := bind | expr ";" ;
block            := "{" { stmt } [ "->" expr ] "}" ;
```

**Revision record (v0.1.0-draft.2, Axiom 13 — additive §4 reconciliation).** Three proven gaps between the literal §4 EBNF and the §6.4 worked programs are closed here without changing any §6.4 program: (1) `program` now admits top-level `stmt` alongside `top_decl`, matching the bare bindings in every §6.4 example; (2) `top_decl` now includes the `Q(falsify)` production already declared in §5.2, named in the §4 prose, and used by the `Qs + Qlog` example (`Q(conjecture)` and `Q(experiment)` were already present); (3) every braced declaration (`Q(blanket)`, `Q(variant)`, `Q(pattern)`, `Q(workflow)`, `Q(conjecture)`, `Q(falsify)`, `Q(experiment)`) ends in `}` with an optional `[ ";" ]`, so the `Qbio` blanket and the `Qchem`/`Qs + Qlog` variants follow one uniform rule. No semantic, type, or affine rule is relaxed.

No production introduces an implicit value, a pointer, a floating literal, an unbounded repetition, a Unicode multiplication dot, `===`, or a bare `/`. The `-` of `unary` does not apply to a `qprim`: `-Q(` is owned solely by the optional minus inside `qprim` (the parser's lookahead routes `-Q(...)` there and never through `unary_minus`), so `-Q(k)` has exactly one parse; unary `-` and `~` apply to non-`qprim` postfix expressions (v0.1.0-draft.13 clarification, matching `parser.rs`). `=` is admitted **only** in `binary`; declarations use `:`. `Q(conjecture)` / `Q(falsify)` / `Q(experiment)` are proof-shaped declarations; they emit receipts under §6 and never change a value without an explicit follow-on binding.

**Revision record (v0.1.0-draft.7, Axiom 13/14 — implementation synchronization).** This additive record aligns the specification with the verified compiler receipts `T86`–`T98` and the current Stage-1 seed; every prior record and table is preserved verbatim. §1.2/§6.1/§7.1 now state the explicit `--target qir-enc-4 | qir-enc-5` lowering surface instead of `qir-enc-4`-only wording. §5.1 records the structural `QType` representation (`T97`); §6.2 records the DCC registry/gate refinements (`T94`/`T96`/`T98`); §7.1 records the implemented `Q(3:cmp)`, `Q(4:zoom_cmp)`, `Q(variant)` constructor and `Q(match)` rows (`T86`–`T89`); §7.2 records the Stage-1 baseline and the `T99` revert post-mortem. No new glossary slug or term include is introduced, no `src/` or `docs/qnir*` change is made, and QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.6, Axiom 13/14 — additive array reads and linear update).** `Q(arr_len)`, `Q(arr_get)`, and `Q(arr_set)` are added as source built-ins, with no change to `Q(store)`, `Q(fold)`, `Q(load)`, `Q(batch)`, `Q(drop)`, `Q(arr_new)`, tuple `.0`/`.1`, `=`, or `Q(2:split)`. `Q(arr_len)`/`Q(arr_get)` are immutable borrows; `Q(arr_set)` linearly consumes its input array and returns a fresh version. The mappings are aligned to `docs/qnir_containers.md` §7.3–§7.5: `ARR_LEN=18`, `ARR_GET=19`, `ARR_SET=20`, `4 U`, `8 U`, `10 U`. No `Q(arr_batch)`, no byte/string literal sugar, no new glossary slug or term include, no `src/` or `docs/qnir*` change, and QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.8, Axiom 13 — DeepReview v0.7 QnLang/DCC alignment and T106–T112 sync).** This additive record preserves every prior record, table, digest, and §6.4 program verbatim and resolves the remaining review findings in three places. §4 makes `variant_arm` admit zero-argument unit variants, wires `qualified_ident` into `primary` (a bare `ident` is its 1-segment case), and makes the `unary` prefix and `binary` operator repetitions optional as implemented. §2.3/§6.1 drop the stale `Q(batch)` linear-consumer mention; §5.1 records T112's `Contract`-base alias resolution and bound/range/scalar delegation; §6.2 resolves the draft.4/draft.7 Gate-14 conflict (Cartesian `gates::check` for `qir-enc-4` vs T112 SCC-additive `gates::check_with_target` for `--target qir-enc-5`; `![budget(W U)]` checked against `P.work_budget` only when `Some`, never `S_max`, with `lower.rs` owning `B_hat <= declared budget`); §5.6 restores the `<unit(...)>` spelling. §7.1 escapes the SCC table pipes and records the T108 `zoom`/`Q(metric_dot)`/`Q(match)` rows plus the algorithm-agility boundary; §7.2 records T106's CBOR mask fix and refines the T99 post-mortem. No new glossary slug or term include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.9, Axiom 13 — T117–T142 candidate-code synchronization).** This additive record preserves every prior record, table, and §6.4 program verbatim (the §7.1 eager `Q(match)` row and the §6.4 historical budget listing below stand as history) and documents the verified candidate code of `T117`–`T142` in three places. §6.2 records the `dcc_loop_1` wiring (`T138`), the `trip_ceiling > 1` Gate-14 ceiling checks for `Q(loop)` trip counts and literal `Q(fold)` iteration counts with `fold_iters` SCC-additive counting and the static-vs-dynamic range split (`T139`/`T140`), and the lexical scope isolation of `Facts.types` (`T129`) and of the affine `consumed` set (`T132`) in `gates.rs`. §7.1 records the genuine multi-block `BR`/`JMP` lowering of `Q(match)` (`T117`), `Q(load)` in entry and callee streams (`T120`/`T142`), `Q(loop)` (`T139`), and `Q(fold)` (`T140`), with `Q(loop)`/`Q(fold)` gated on `trip_ceiling > 1` and the `trip_ceiling = 1` unrolled path preserved bit-for-bit; it also records the `T142` executable-fixture budget deltas relative to the §6.4 historical listing. §7.2 records the Stage-1 bounded increments `T128` (unsigned `0..99`) and `T134` (signed `-Q(0)`/`-Q(1)`/`-Q(42)`, `emit.qnl` untouched), superseding the `T99` post-mortem's blanket no-negation statement for that bounded set only. No new glossary slug or term include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.10, Axiom 13 — T144–T150 candidate-code synchronization).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents the verified candidate code of `T144`–`T150` in three places. §6.2 records the `OP_CALL` linear container admission and affine move modeling (`T150`, implementing `docs/qnir_calls.md` §8.2.1 `rtag = 2`). §7.1 records nested `Q(loop)`/`Q(fold)` recursive carried binds and emitting-block latch attribution (`T144`) and the absolute in-block branch-patch indexing fix exposed by post-call branches (`T150`). §7.2 records the Stage-1 bounded binary `+` increment (`T145`): lexer code `14`, parser state bits `28`/`29`, `emit.qnl` untouched, execution-equivalent parser-folded `CONST` envelopes. No new glossary slug or term include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.11, Axiom 13 — T155 Stage-1 genuine `OP_ADD` synchronization).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents the verified candidate code of `T155` in §7.2: genuine `OP_ADD` byte-exact CBOR emission in the Stage-1 seed (parser two-bind emission with `is_add` bind bit 9, `emit_add_*` template patterns, operand order by arena node-digest rank), superseding the T145 parser-folded interim path for the bounded single-digit set. `lexer.qnl` is unchanged (token code `14` from T145); `parser.qnl` is now `d32da327…` and `emit.qnl` `af1df81a…` (LF digests); the emit-driver budget bound is recalibrated to `31000` on measured timings, suite `158/158`. No new glossary slug or term include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.12, Axiom 13 — T158–T169 Stage-2 seed and `OP_MUL` synchronization).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in three places. §7.1 records the `T160` boolean-fold operand-order fix and the `T164` per-site `OP_CALL` `B_hat` counting fix. §7.2 records the modular pipeline seed (`T158`), the dynamic `dynemit` builder/framer (`T162`/`T165`/`T168`), and `OP_MUL` support (`T169`), with suite `181/181`. No new glossary slug or term include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.13, Axiom 13 — T181/T182 compiler synchronization and Deep Review v0.8 alignment).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in four places. The metadata table above is synchronized to this version. §4 gains the `-Q(k)` parse clarification (the `qprim` minus owns `-Q(`; `unary` minus applies to non-`qprim` postfix expressions only, matching `parser.rs`), and §5.2 gains the missing `Q(store)`, `Q(drop)`, and `Q(2:cons)` signature rows. §2.3 and §6.2 record T182's path-sensitive affine evaluation (branch snapshots reconciled at joins, sequential `Q(2:split)` arms, loop-capture ban with carried-version exemptions, bare-expression `E_AFFINE_MISSING_DROP`), the `E_NAMESPACE_COLLISION` versus loop-carried threading clarification, T181's in-DP `OP_CALL` folding with maximal-prefix terminals, and Gate 14's uniform `(trip_ceiling + 1)` back-edge pricing including dynamic folds; the §7.1 historical-listing direction is corrected to "above". §7.2 records the `dynemit.qnl` post-T169 LF digest confirmation (`a2becbb0…`), the `pad-64` capacity ceiling and fail-closed overflow gap, the single-digit second-operand limits, and silent no-bind drops tracked as a Stage-2 prerequisite. No new glossary slug or term include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.14, Axiom 13 — intra-frame block-argument container signatures; `T191`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in one place. §7.1 gains the intra-frame container block-argument note: loop-carried binds, fold accumulators, and loop/match/load results of container type now declare `rtag = 2` signature words via `sig_words_for_ty` (per `docs/qnir_calls.md` §8.2.1 as amended at draft.36.8 and the T188 copy-on-write edge transfer), where pre-T191 lowering declared them with scalar `(rtag, bound)` sigs — silently bound as opaque `0` pre-T188 and typed-rejected post-T188. Unbound container-typed carried binds (dead on first entry) are excluded from loop header arguments; scalar/tuple emission is bit-identical and all pins are unchanged. No new glossary slug or `term.html` include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.15, Axiom 13 — exact `f_max` peak-liveness parity; `T192`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in one place. §6.2 records that `lower_with_target` now enforces the exact per-callee `max(peak, max_b arity(b)) <= f_max` metric over the emitted blocks (QnIR T127+T177 parity), rejecting with `E_SMAX_OR_BUDGET` and no envelope on exceedance; Gate 14's pre-lowering `argc` conjunct is retained and gates-only `--check` remains `argc`-only. No opcode, charge, bound, fixture number, or pin changes; no new glossary slug or `term.html` include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.16, Axiom 13 — Stage-2 fail-closed hardening; `T193`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in one place. §7.2 records the fail-closed contract: `parser.qnl` emits a sentinel bind and latches poison (state bit 30) on invalid transitions instead of silently dropping the statement; `dynemit.qnl` `build_words` marks slot 63 with `u64::MAX` on sentinel binds, binds beyond slot 3, or word counts above 63, and `frame_envelope` returns an empty array on that marker; `pipeline.qnl` `emit_program` tail-selects an empty array on the same conditions. Valid-input envelopes remain bit-identical (283/291/364/412/420/428/436/492/500 B); seed LF digests updated (parser/pipeline/dynemit; lexer/emit/types/cbor unchanged). No new glossary slug or `term.html` include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.17, Axiom 13 — EBNF stub repair and per-variant match namespaces; `T194`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in one place. §4 adds the `Q(div_euc)` / `Q(mod_euc)` builtin productions and the `nonzero(ident)` contract item (the explicit G3 quotient proof; no prior contract item could satisfy G3), and notes that `Q(match)` arm heads admit `qualified_ident`. §5.2 adds rows for `~x`, `-x`, `&&`/`||`, and `Q(div_euc)`/`Q(mod_euc)`; §7.1 records their lowering. The compiler now lowers unary `~` to `BXOR(x, 2^w - 1)` under `qir-enc-5` only (fixed-width `u8`/`u16`/`u32`/`u64`; `E_TARGET_MISMATCH` under `qir-enc-4`, `E_BOUND_OVERFLOW` for non-fixed-width operands), unary `-` to `SUB(CONST 0, x)` under the declared bound, and `&&`/`||` as non-short-circuit exact-`{0,1}` boolean composition (each operand normalized through `CMP`/`MUL`). `Q(div_euc)` lowers over `DIV(8)` with the signed-remainder adjustment; `Q(mod_euc)` lowers over `MOD(9)` with the `a < 0 && r != 0` adjustment, both yielding `a = b*q + r` with `0 <= r < |b|`, Rust/Python parity. `Q(variant)` arm names are no longer merged into the top-level SSA namespace: same-named arms in distinct variants (including `Q(use)`-linked modules) coexist, `Q(match)` accepts `V::Arm` / `alias::V::Arm` heads, unqualified arms resolve through the scrutinee's declared variant, and ambiguous unqualified arms fail closed with `E_LOWERING_AMBIGUOUS`. No `src/qnir*` change, no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.18, Axiom 13 — structured control: `Q(2:if)` and `Q(match)` block/scalar arms; `T195`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in four places. §4 adds the `Q(2:if)` structured production (`T`/`F` block heads mirroring `Q(2:split)`) and the `match_arm`/`match_head` productions (`qualified_ident` | `qprim` | `else` heads; block or `expr;` bodies). §2.3 records that `Q(2:if)` arms are lazy branches reconciled unanimously at the join, never sequential like `Q(2:split)`, with tail-less arms admitted only when every non-halting arm is tail-less (arity-0 join) or the arm halts. §3.2 adds `Q(2:if)` to the `Q(2:*)` anchor row. §7.1 records the lazy `BR`/`JMP` lowering of `Q(2:if)` (single `CMP` against 0, arity-1 `block_sig_words` join admitting container results, arity-0 join for statement-only arms), `Q(match)` block arms, and scalar `Q(match)` cases on `u8`/`u16`/`u32`/`u64`/`bool`/`Qm[lo..hi]` scrutinees with at most one `else`, range/duplicate/exhaustiveness fail-closed at lowering; a `Q(2:if)` in a program carrying a `Q(use)` header fails closed at gates until the module arena-shift descends `If` (follow-up). `Q(break)` is queued as T198 and is not admitted here. No `src/qnir*` change, no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.19, Axiom 13 — `Q(break)` loop early-exit and `Q(use)` descent for `If`/`Break`; `T198`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in four places. §4 adds the `Q(break)` production (optional value). §2.3 records the admission rule (trip_ceiling>1 `Q(loop)` bodies only; never fold/split/trip-1) and the affine v1 restriction (no first-declared governed containers inside a break-containing loop body; carried rebinds admitted; full loop-exit reconciliation is a follow-up). §7.1 records the lowering: a `JMP` into the loop join carrying the break value (when the loop has a tail) plus current carried binds, terminating the current block with post-break tail/latch suppressed, and the lifting of the draft.18 `Q(use)`+`Q(2:if)` fail-closed guard now that module arena-shift and exposer reachability descend `If` and `Break`. A pre-existing T139 tail-less loop join-edge off-by-one (a dummy tail word emitted under a tail-less join arity, corrupting every downstream block header) is fixed in the same wave; no previously decodable envelope changes. Tuple-typed `OP_CALL` parameters remain unsupported by the QnIR substrate (`ref_int` argument path) and are unchanged. No `src/qnir*` change, no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.20, Axiom 13 — tuple boundary signatures in lowering; `T200`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in two places. §7.1 records that callee boundary signatures now carry the `rtag = 3` form for tuple-typed parameters and returns at all four boundary positions (callee block-0 `arg_bnds`, key-9 `arg_bnds`/`ret_bnds`, `OP_CALL` return signature) through the shared `boundary_sig_words` lowering, with scalar and container emission byte-identical and `OP_RET` (`retc = 1`) unchanged; QnLang functions still declare exactly one return type, so tuple returns are sole `rtag = 3` returns and multi-return packing remains a QnIR-level surface only. No gates change: container-inside-tuple parameters/returns were already rejected (`E_UNSUPPORTED_CALL_CONTAINER`) and stay rejected. Every previously emitted envelope without tuple-typed boundary signatures is byte-identical; no new glossary slug or `term.html` include is introduced, and QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.21, Axiom 13 — `--check` lowering parity; `T203`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in two places. §6.2 records that `qnlangc --check` now runs the non-committing lowering analysis on gate-clean programs (mirroring `--expose`), so exact `F_max` peak-liveness, declared-budget, and lowering-admissibility diagnostics reject `--check` identically to the emission path, while gate-dirty programs short-circuit with unchanged diagnostics; the draft.15 gates-only residual is superseded for the current context. No opcode, charge, bound, fixture number, or pin changes; no new glossary slug or `term.html` include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.22, Axiom 13 — Stage-2 A3 reachability and pipeline sentinel coverage; `T204`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified seed behavior in one place. §7.2 records that the draft.16 mid-build residual is unreachable for admitted inputs (at most 3 statement binds; worst-case emission bounded near 51 measured words against the 63/64 thresholds, with the `eovf` marker branch dormant until the bind limit or statement set expands), that `pipeline.qnl` `emit_program` sentinel selection is now covered end-to-end at its nodes-array boundary, and the recorded boundary that invalid-transition streams through `lex_all -> parse_all` currently fatal inside `parse_all` before `emit_program` can select empty. No seed byte, pin, opcode, charge, or fixture number changes; no new glossary slug or `term.html` include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.23, Axiom 13 — `parse_all` short-stream padding; `T205`).** This additive record preserves every prior record, table, and §6.4 program verbatim and closes the draft.22 full-stream residual. §7.2 records that the fatal was a short-token-array bounds fault (`arr_get(toksx, j)` at `j == arr_len(toksx)` in the fixed `[1..<13]` fold; `lex_all` pads only deficits of 1–4), not poison arithmetic, cap overflow, or the sentinel value; that `parse_all` now pads `toks` to length 12 with twelve unrolled guarded appends before the terminator append (valid-path bytes bit-identical; `parser.qnl` untouched, pipeline LF digest updated to `40a05d33…`); and that via-stream sentinel selection (`3++4` -> `arr_len(words) == 0`) plus short-valid parse traversal are now covered end-to-end with Rust/Python parity. No opcode, charge, or fixture number changes; no new glossary slug or `term.html` include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.24, Axiom 13 — incomplete-bind fail-closed guards in both Stage-2 seeds; `T206`).** This additive record preserves every prior record, table, and §6.4 program verbatim and closes the draft.23 `emit_program` template residual (and its `dynemit` analogue). §7.2 records that the fatal was a value-bound rejection in the template word build, not an index or capacity fault: an absent AST slot decodes as byte `0`, which the digit lane reads as `0 - 48`, yielding word `-0x30000000`, and the container store rejects that write, so a program whose statements never complete a bind (`7;`, `3+4;`, or a bind followed by an unfinished statement) fataled with `EXPRESSION_TOO_COMPLEX` instead of selecting the documented empty result. Both seeds now OR an unpaired-bind predicate into their existing error selectors (`iserr` in `emit_program`, `eerr` in `build_words`), gate the ADD lane with the negation of that selector (`isadd = nzadd * niserr`, identical to the sealed `1 - nztga` whenever the guard is clear), and feed the build the constant `3145728` in place of the raw slot whenever the selector is set, so no absent byte is ever decoded; the existing tail-select then returns the empty array (`emit_program`) or the slot-63 `u64::MAX` marker with an empty frame (`dynemit`). Term isolation was measured on a temp-only copy: the new unpaired terms alone select empty on `7;`, `3+4;` and bind-then-op nodes (`uinc`/`iserr` = `1`) and stay clear (`0`) on the valid single-bind shape, while removing them lets `7;` and `3+4;` fault again and removing the sealed sentinel terms wrongly admits the invalid shapes — so the added terms are load-bearing and do not overlap the sentinel coverage. Every valid program keeps the guard clear and is byte-identical (all six byte-exact pipeline cases and all seventeen `dynemit` cases still match their reference envelopes, with lower `B_hat` == QnIR `B_hat`). Measured `B_hat`: pipeline drivers `38356 -> 38572` (bound `40000` unchanged), `pipeline -> dynemit` e2e `48028 -> 48192`/`48392` (caps `60000` unchanged). Seed LF digests: pipeline `ef55bf30…` (`748` lines), `dynemit` `2039bca0…` (`2451` lines); `types`/`lexer`/`parser`/`emit`/`cbor` untouched. Coverage adds two pipeline tests (via-stream `7;` and `3+4;`; synthetic bind-then-op nodes) and one `dynemit` test (three incomplete shapes), `256` tests total, run as four shards under the runbook's `300s` ceiling. No opcode, charge, or fixture number changes; no new glossary slug or `term.html` include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.25, Axiom 13 — `Q(bypass)` contraction coverage and doc alignment; `T207`).** This additive record preserves every prior record, table, and §6.4 program verbatim and closes the recorded `Q(bypass)` zero-coverage residual. Verified at the sealed T206 baseline: the `lower.rs` normalization arm for a call literally named `Q(bypass)` was unreachable (the parser mints that head only as a symbolic `qprim`, never as a `Call`), so the map it filled was always empty, `Q(bypass)(e)` failed closed as an undeclared built-in call, and a bare symbolic `Q(bypass)` or `Q(6:sym)` value decoded silently as `Q(0)`. T207 deletes the dead arm and its resolver, makes a non-numeric symbolic `qprim` value fail closed (`E_LOWERING_AMBIGUOUS`, numeric anchors unchanged), and checks the declared arity of the nine-name zero-cost identity surface before its operand is read (a zero-argument application previously indexed an empty slice instead of diagnosing). The sixteen-rule `OP_BYPASS` suite remains a Layer-3 canonical contraction owned by `docs/qexpr.md` §4.6.1; `qnlangc` normalization does not apply it, and add-`Q(0)` / multiply-by-`Q(1)` shapes keep their ordinary emitted charges. §3.2 and §7.1 below record this sealed status. No opcode, charge, fixture, seed, or pin changes; no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.26, Axiom 13 — `may_emit` bool lowering and value-position `Q(drop)` rejection; `T208`).** This additive record preserves every prior record, table, and §6.4 program verbatim and closes the draft.25 `may_emit` result-type and `Q(drop)` value-form residuals. §5.2/§7.1 record that `may_emit(v, tag)` lowering now evaluates `v` under its own bound, discards the ref, and emits bool `CONST 1` at 4 U (the operand's value and bound no longer alias the result; `may_emit(Q(0), receipt)` and `may_emit(Q(42), receipt)` both execute as `Q(1)` and take the true arm of a `Q(2:if)`), and that `Q(drop)`/`drop` outside bare-statement position (bind target, operand, argument, or tail) is rejected at gates with `E_LOWERING_AMBIGUOUS` while statement-position consumption is unchanged. The affine consume switch now matches the effective callee name, so the plain `drop(c);` form consumes its container instead of the callee ident. Fixture envelopes for `qphy`/`qbio` change by the added bool `CONST` (recorded in the T208 receipt); no seed, pin, or opcode changes. No new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.27, Axiom 13 — AST-accurate Gate-8/11/13 enforcement; `T209`).** This additive record preserves every prior record, table, and §6.4 program verbatim. §6.2 records that gates 8 and 13 no longer scan raw source text for `may_emit(`: authorization comes from parsed contract tags and expression `may_emit(...)` calls by effective callee name, a `may_emit = false` profile rejects both forms (plus `emit` and `Q(halt_with)` in either call form, closing the plain-form `halt_with(x)` evasion), and gate 11 fires only on a real `Q(0)` node when no `Q(anchor)` is declared. The dead `halt_withs` collection is removed. Gate 4's textual `PROMOTE` witness and the §3.1 lexical hygiene scan are unchanged (residuals in the T208/T209 receipts). No seed, pin, opcode, or envelope changes; no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.28, Axiom 13 — `--verbose` deterministic telemetry and `u_op_crit`; `T210`).** This additive record preserves every prior record, table, and §6.4 program verbatim. §6.3/§7.1 record the strict telemetry workflow: `qnlangc --verbose` (all modes) reports exact-integer deterministic metrics already computed by gates and lowering (`b_hat`, `u_op_crit = b_hat − 20`, per-declaration budget pairs, per-callee `F_max` metrics, Gate-14 `S_max`/`C_max` counts against profile caps) plus observation-only host phase walls in integer ms, kept strictly separate from governed `U` accounting and never admitted into CBOR, the Exposer readback body, budgets, or any gate. Default output without `--verbose` is byte-identical. No seed, pin, opcode, charge, or envelope changes; no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.29, Axiom 13 — per-exit LoopExit affine reconciliation; `T211`).** This additive record preserves every prior record, table, and §6.4 program verbatim and closes the T198 loop-exit follow-up. §2.3/§7.2 record that the affine v1 blanket ban on first-declaring governed containers inside a `Q(break)` loop body is superseded: a body-local container is admitted iff consumed on every reachable exit (each break snapshot plus the fallthrough/latch path, unless the body ends in an unconditional direct break), break-terminated branch arms are excluded from join unanimity and reconciled per-exit at the loop frame, and nested-loop breaks attach only to their innermost loop. Missing consumption on any exit is `E_AFFINE_MISSING_DROP`; double consumption and the T182 outer-container loop capture are unchanged. No seed, pin, opcode, charge, or envelope changes for previously admitted programs; no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.30, Axiom 13 — three-digit literal lane and overflow sentinel; `T212`).** This additive record preserves every prior record, table, and §6.4 program verbatim. §7.2 records that seed literals now range `0..255` and `-Q(0)..-Q(255)`: the parser fold already accumulated multi-digit values by phase-1 re-entry, the accumulator overflow (`>255`, including 4+ digit forms) now invalidates into the existing sentinel `4294967295` + poison latch instead of wrapping mod 256, and the `lv` decode lanes in `emit.qnl`/`pipeline.qnl`/`dynemit.qnl` read the masked form identical to the sealed decode below 208 and correct through 255. Multi-digit operator operands remain sentinel-rejected. Seed LF digests updated (parser `98c4b622…`, emit `c988dd14…`, pipeline `0b937a85…`, dynemit `e58ef884…`); `lexer`/`types`/`cbor` untouched. No `src/qnlangc/src/*` or `src/qnir*` change; no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.31, Axiom 13 — dynemit wide-literal closure; `T213`).** This additive record preserves every prior record, table, and §6.4 program verbatim. §7.2 records that the draft.30 dynemit positive-≥128 frame divergence is closed: the seed was correct (`build_words` output dumps identical in structure for `Q(200)` and `-Q(255)` binds), and the 288-vs-291 B compare failure traced to the test harness `word_len` parameter (36 vs the required 37 output words for the 291 B envelope). `dynemit_lit200_byte_exact` and `dynemit_lit255_byte_exact` now pass byte-exact against the qnlangc reference with Rust/Python parity; `dynemit.qnl` bytes and LF digest `e58ef884…` are unchanged. No seed, pin, opcode, charge, or envelope changes; no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

---

## 5. Type System, Built-in Signatures & Six Orthogonal Domains

### 5.1 Type system and `Q(variant)`

A QnLang type is a declared tuple `(domain, tag, bound, unit?, liveness)`; inference is absent. `Q(variant)` declares a closed sum, `Q(match)` eliminates it with exhaustive branches, and `Q(type)` names a structural type. A variant value carries its constructor tag and payload canonical bytes. Token-state transitions are explicit in source. The five-level `C|E|H|N|U` lattice is carried as a declared type attribute.

**[v0.1.0-draft.7; T112 update] Structural typing (`T97`/`T112`).** The compiler's type environment is a structural `QType` (`src/qnlangc/src/qtype.rs`), not raw strings: `QType::parse` is total (`Unknown` on unrecognized syntax), alias resolution chases `Q(type)` names with a visited-set cycle guard that terminates deterministically and fails closed (an unresolved cycle stays an `Alias` with no bound), and a `Contract` suffix (`T![...]`) **delegates `bound_hi`, `range`, and `is_known_scalar` to its base** (as `tuple_fields`/`array_parts` already did). Under **T112**, `resolve(env)` recurses into `Contract.base` using the same visited-set guard, so aliases inside a suffix (`T![...]`) resolve through the environment while a contract alias cycle still fails closed; the pre-T112 legacy non-scalar/`None` reading is superseded. No inference is introduced; the declared tuple remains authoritative.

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
| `Q(store)` | `(arr : Q(array)<T, cap(N)>, v : T) -> Q(array)<T, cap(N)>` / `(tbl : Q(table)<K, V, cap(N)>, (k : K, v : V)) -> Q(table)<K, V, cap(N)>` | Linear consume returning a fresh version (append/overwrite); lowers to `ARR_SET` (tag 20) / `TBL_SET` (tag 27). |
| `Q(drop)` | `(c : Q(array)<T, cap(N)> \| Q(table)<K, V, cap(N)>) -> !` | Terminal linear consumption point; unit result, never a value. As a statement it is the affine consumption point; its lowering is the same zero-cost identity (T207). Value-position uses (bind target, operand, argument, or tail) are rejected at gates (T208). |
| `Q(2:cons)` | `(a : T, b : U) -> Q(tuple)<T, U>` | Pair construction; lowers to `TUPLE` (tag 3) with two field bounds. |
| `Q(tbl_new)` | `<K, V, cap(N)> -> Q(table)<K, V, cap(N)>` | Linear table constructor. |
| `Q(halt_with)` | `(r : receipt) -> !` | Terminal exit; requires `may_emit(r)`. |
| `Q(cut)` | `(v : T) -> T` | Declared proof/search cut; preserves value. |
| `Q(falsify)` | `Q(falsify) f(params) contract_tag block` | Proof-shaped declaration; requires `may_emit`. |
| `Q(reuse)` | `(v : T) -> T` | Two-axis memoized reuse at declared tier. |
| `may_emit` | `(v : T, tag : ident) -> bool` | Emission authorization under `Φ_status`. Lowering evaluates the operand under its own bound, discards its ref, and emits bool `CONST 1` (4 U, T208); the `bool` result is a lowered SSA value independent of the operand's value and bound. |
| `leash` | `(e : Qphy<unit(U),T>, Emax : uint) -> Qphy<unit(U),T>` | Physical dissipation clamp. |
| `metabolic_cap` | `(b : Blanket, cap : uint) -> Blanket` | Qbio metabolic clamp. |
| `Q(band)` / `Q(bor)` / `Q(bxor)` | `(a : u w, b : u w) -> u w`, `w ∈ {8,16,32,64}` | Fixed-width bitwise; both operands must satisfy `0 <= x < 2^w` (`G2`/`G14`). Lowers to `qir-enc-5` tags `32`/`33`/`34`. |
| `Q(bshl)` / `Q(bshr)` | `(a : u w, s : u w) -> u w`, `w ∈ {8,16,32,64}` | Logical shift; `0 <= s < w` (`G2`/`G14`); result masked to `w` bits. Lowers to tags `35`/`36`. |
| `Q(hash)` | `(x : T, b_bnd : Q(k)) -> Q(tuple)<u64, u64, u64, u64>` | Governed SHA-256 over canonical §2.6 bytes; static bound `1 <= b_bnd <= 65536`; F14 charge `160 + 130 * ceil(b_bnd / 64)` U; lowers to tag `37`. |
| `~x` | `(x : u w) -> u w`, `w ∈ {8,16,32,64}` | Fixed-width bitwise NOT; `0 <= x < 2^w` (`G2`/`G14`); `qir-enc-5` only. Lowers to `BXOR(x, 2^w - 1)` (tags `34`, `1`). |
| `-x` | `(x : scalar) -> scalar` | Unary negation of a declared scalar; lowers to `SUB(CONST 0, x)` (tags `1`, `6`) under the declared result bound. `-Q(k)` remains a signed `qprim` literal, not this production. |
| `a && b`, `a \|\| b` | `(a : scalar, b : scalar) -> bool` | Non-short-circuit logical composition; each operand normalizes to exact `{0,1}` (true iff nonzero), then `&&` is `MUL` and `\|\|` is `1 - (1-a)(1-b)` (tags `10`, `7`, `6`). |
| `Q(div_euc)` / `Q(mod_euc)` | `(a : T, b : T) -> T` | Exact Euclidean quotient/remainder over `DIV(8)` / `MOD(9)`; `a = b*q + r` with `0 <= r < \|b\|`; G3 requires an explicit `nonzero(b)` contract item. |

### 5.3 `Qs`

`Qs` authors intent and epistemic delegation: `Q(blade) <= 16`, `TermH`, the `C|E|H|N|U` lattice, `N` containment, `sim<C, H>`, `Q(agent)`, and the `I/P/S` grounding ladder of Qs History Library. Emission is mediated by `may_emit(...)` and projected through `Φ_status`; the projection is a reporting boundary. The intent carrier is the Intent Contract of `docs/qs.md`.

### 5.4 `Qlog`

`Qlog` contributes `Q(pattern)` (`R_road` segment) and `Q(workflow)` (chained receipt vector), with `Q(mode) L0..L3`. `Q(abduce)`, `Q(anchor)`, `Q(prefetch)` are Rung 1 except where `Q(anchor)` is used as the local genesis built-in above. The two-axis `Q(reuse)` macro-hop is the only admitted Rung-0 compression morphism. The Q(pattern) / Q(workflow) glossary definitions bind these terms.

### 5.5 `Qm`

`Qm` provides exact arithmetic: `Q(kappa)`, `Qleaf`, `zoom`, `.exact?`, `z_min`, `align`, `scale_leaf`, `eta(p,q,s)`, `Q(root)`, `Q(cf)`. zoom z, remainder r, and dimension d are canonical CAE node attributes; Terminal Exactness discharges a remainder of `Q(0)`. `Q(root)` and `Q(cf)` are symbolic generators of `docs/qm.md`.

### 5.6 `Qphy`

`Qphy` declares `Qphy<unit(...), T>` and `Q(0)<unit(...)>` typed quantities, five declared physical anchors, and `leash(...)`. Units are part of the type; `Q(0)<unit(J)>` and `Q(0)<unit(s)>` are distinct. No wall-clock or unmetered energy source is admitted. The physical anchors are those registered in `docs/qphy.md`; QnLang names them, it does not re-derive them.

### 5.7 `Qchem`

`Qchem` requires `∩ C_Qs = empty`, `S·v = Q(0)` expressed in source as `Q(metric_dot)(S, v) = Q(0)` (zero Unicode dot), explicit `Q(2:chirality)`, and `Q(bypass)` catalysis. A `Q(domain) (Qchem, Qm)` header enforces abiotic isolation mechanically: no `Qs` identifier may appear in a `Qchem` example. Stoichiometry is exact under `Qm`.

### 5.8 `Qbio`

`Qbio` contributes `Q(blanket) { sense; state; act }` and `metabolic_cap`. The blanket partitions observation, internal state, and action; all three are explicit morphisms. `metabolic_cap` is a declared budget ceiling; it forbids implicit growth. Qbio is an orthogonal projection, not a Layer 4.

### 5.9 Cross-domain contracts

`qs_history.md` contributes the `I/P/S` ladder, `Q̂(0)` schema portability, and a wall-clock ban. `qstructures.md` contributes the five-row contract schema; Rung-0 checks **Locality**, **Determinism**, and **Work** against the `QO-17` cache tiers. Footprint is checked through Metric Envelope, exhaustion through metric exhaustion, and all crossings through the SIMEMP constraints. Structural Indirection lets these contracts evolve independently of concrete hardware.

---

## 6. Zero-Concession Compiler (`qnlangc`) & Dual-Channel Diagnostics (`R12'`)

### 6.1 Compiler principle

`qnlangc` admits no concession: every bound, unit, domain, and lifetime is declared. It lowers CAE-AST to `Qexpr` and then to the explicitly selected target `qir-enc-4` or `qir-enc-5`; it never invents a default and never silently drops a receipt. Diagnostic totality is the `R12'` obligation: every rejected program receives both a machine tuple and a human summary. Immutable scalars are copyable; governed containers are linear across `Q(store)` / `Q(arr_set)` / `Q(drop)`; SSA names are never rebound (`E_NAMESPACE_COLLISION`, enforced ahead of the 14 gates).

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

**Gate-8/11/13 AST enforcement (v0.1.0-draft.27; `T209`).** Gates 8 and 13 authorization is AST-accurate: a contract tag `![may_emit(...)]` (counted from the parsed contract items) or an expression `may_emit(...)` call (either form, by effective callee name) authorizes; a textual `may_emit(` inside a string literal authorizes nothing. Under a `may_emit = false` profile both forms reject with gate 13, alongside `emit` and `Q(halt_with)` in either call form. Gate 11 fires only on a real `Q(0)` qprim node in the arena when no `Q(anchor)` is declared; a textual `Q(0)` in a string does not fire. Gate 4's `PROMOTE` witness remains a textual check (no AST form exists), and the §3.1 lexical hygiene scan remains textual by design.

**Bootstrap-profile gate refinements (v0.1.0-draft.4).** Under `--target qir-enc-5`, gate 2 (`E_BOUND_OVERFLOW`) rejects a bitwise operand outside `0..2^w-1` and a `Q(hash)` byte bound outside `1..=65536`; gate 14 (`E_SMAX_OR_BUDGET`) rejects `s >= w` on `Q(bshl)`/`Q(bshr)` and applies the SCC-additive structural count `Σ_i |SCC_i|·(trip+1)^|BE_i| <= 4096` to declared `trip(K)` loops. Under `--target qir-enc-4` the same constructs are rejected as target mismatches; no target is ever inferred from source.

**DCC-profile gate refinements (v0.1.0-draft.7; `T94`/`T96`/`T98`).** The `Q(dcc)` header is closed over the registry of `docs/dcc_profile.md` §3: `d`, `dc`, `dcc0`..`dcc4` are the baseline aliases; `dcc_pure_1` and `dcc_strict_1` are the tight profiles; an unregistered identifier is gate 10 `E_GROUNDING_VIOLATION`. Under a `may_emit = false` profile, `emit`, `Q(halt_with)`, and `![may_emit(...)]` are gate 13 `E_UNDECLARED_TERMINAL_STATUS`. Gate 14 uses the profile's `S_max` (`4096` or `1024`) for `![budget(W U)]`, `trip(K)`, and the declared trip product `∏(trip_i+1)`; it also rejects a longest `OP_CALL` chain above `c_max` or a callee parameter count above `f_max` (the callee count is never a depth bound). Lowering rejects a target encoding above the profile's `enc_max` with `E_TARGET_MISMATCH`. `Q(use)` imports attenuate by the meet `P_eff = P_inner ⊓ P_ctx`; an unclosed meet fails closed (`E_GROUNDING_VIOLATION`) and never escalates to the baseline `d` (see `docs/dcc_profile.md` §3.1/§4).

**Gate-14 conflict resolution (v0.1.0-draft.8; `T112`; `SUPERSEDES_FOR_CURRENT_CONTEXT` for the draft.4/draft.7 wording under `docs/boc.md` §9.8).** The draft.4 `Σ_i |SCC_i|·(trip+1)^|BE_i|` sentence recorded the Step-6.3a design target, not the implemented default checker; both earlier paragraphs remain valid in their original context. The current rule is target-explicit: `gates::check` (the default and every pre-T112 caller, i.e. `qir-enc-4`) applies the **Cartesian** structural bound `∏(trip_i + 1) <= s_max`; `--target qir-enc-5` calls `gates::check_with_target` (**T112**), which applies the **SCC-additive** count — nested loops within one SCC multiply `(trip+1)`, disjoint sequential loops sum, and the sum must be `<= s_max`. Both retain the per-site `trip(K) <= s_max`, the `c_max` call-chain ceiling, and the `f_max` callee-`argc` ceiling. `![budget(W U)]` is a work quantity: Gate 14 checks it against `P.work_budget` **only when `Some`**, never against the `S_max` state cardinality; `lower.rs` remains the authority for `B_hat <= declared budget` (`E_SMAX_OR_BUDGET`). For `Q(use)` imports the asymmetric `P_eff = P_root ◁ P_lib` of `T107` applies, not the symmetric meet (see `docs/dcc_profile.md` §4).

**Trip-ceiling and scope-isolation refinements (v0.1.0-draft.9; `T129`/`T132`/`T138`/`T139`/`T140`).** The `dcc_loop_1` profile (`qir-prof-loop-1`, `trip_ceiling = 8`) is registered in `dcc.rs` with full fieldwise meet `⊓` and attenuation `◁` closure (`T138`; `canonical_ident` discriminates on `trip_ceiling`, so a trip-8 tuple never canonicalizes to `d`). Under a profile with `trip_ceiling > 1`, `Q(loop)` and `Q(fold)` lower to real `BR` back-edge loops, so Gate 14 rejects a declared `trip(K)` above the ceiling, and a statically declared literal fold iteration count above the ceiling, with `E_SMAX_OR_BUDGET` and no envelope (`T139`/`T140`). Fold iteration counting is the `fold_iters` rule: `hi - lo` for `[lo..<hi]`, `hi - lo + 1` for inclusive `[lo..hi]`, `0` when empty or reversed; literal counts join the SCC-additive state sum exactly like `Q(loop)` trip sites **only** under `trip_ceiling > 1` (the `qir-enc-4` Cartesian product remains over `trip(K)` sites). Dynamic range endpoints carry no static count: they are evaluated at runtime by the lowering and bounded only by the back-edge DP budget (the static-vs-dynamic split). Gate state is lexically scope-isolated: `Facts.types` is keyed by `(scope, name)` with parent-chain resolution to program scope plus a separate alias map (`T129`), and the affine `consumed` set is keyed by declaring scope so same-named containers in sibling scopes neither cross-trigger nor mask `E_AFFINE_DOUBLE_CONSUME` / `E_AFFINE_USE_AFTER_CONSUME` / `E_AFFINE_MISSING_DROP` (`T132`). Trip-1 profiles keep every legacy admission exactly (Stage-1 folds such as `[1..<14]` are uncounted and unrolled as before).

**`OP_CALL` linear container refinements (v0.1.0-draft.10; `T150`, implementing `docs/qnir_calls.md` §8.2.1).** `E_UNSUPPORTED_CALL_CONTAINER` is lifted for scalar-element linear containers: `Q(array)<T, cap(N)>` and `Q(table)<K, V, cap(N)>` parameters and return types with `N >= 1` whose element/key/value types resolve to statically known scalars are admitted, emit `rtag = 2` boundary signatures matching §8.2.1, and cross frames by affine move. Caller-side, each container argument is a consuming move in its declaring scope: passing the same container twice in one call is `E_AFFINE_DOUBLE_CONSUME`, any post-call borrow or consuming use of the moved sid is `E_AFFINE_USE_AFTER_CONSUME`, and moved-out arguments need no caller `Q(drop)`. Callee-side, container parameters are owned linear containers in the callee scope: they must be consumed (`Q(drop)`/`Q(arr_set)`/`Q(store)`) or transferred out by the tail return, else `E_AFFINE_MISSING_DROP`; container-typed call results bind as fresh linear containers in the caller and likewise require consumption. Nested containers (container-of-container elements) and non-scalar element shapes remain fail-closed with `E_UNSUPPORTED_CALL_CONTAINER`, as do missing-capacity signatures.

**In-DP folding, maximal-prefix pricing, Gate-14 uniformity, and path-sensitive affine (v0.1.0-draft.13; `T181`/`T182`).** `lower::dp_charge` prices each `OP_CALL` site inside the DP at `base + folded[cid]` per traversal (callee interiors computed bottom-up, descending cid; the flat `direct[]`/`cur_direct` summation is removed) and prices pruned back-edge prefixes maximally (ending before the latch charge), so `lower B_hat == QnIR B_hat` exactly on loop-call, mutually-exclusive-arm, and nested loop-in-callee shapes (`T181` falsifiable parity tests; emitted bytes unchanged). Gate 14 under `trip_ceiling > 1` prices **every** emitted back-edge — loops and literal/dynamic folds alike — at the uniform `(trip_ceiling + 1)` factor (SCC-additive sum and Cartesian product alike), matching QnIR's pre-DP `S_max` gate; the separate `trip(K) <= trip_ceiling` and literal-`fold_iters <= trip_ceiling` range checks are unchanged, and `trip_ceiling = 1` unrolled behavior is unchanged. Affine consumption is path-sensitive per §2.3 (branch snapshots reconciled at joins; sequential `Q(2:split)` arms; loop-capture ban with fold-binder, loop-local, and carried-version exemptions; bare-expression `E_AFFINE_MISSING_DROP`). Honest residual gap: Gate 14's `f_max` check still covers callee `argc` only (compiler-side peak-liveness parity with QnIR T127/T177 remains open; see `docs/dcc_profile.md` §5 draft.6). Superseded in part at draft.15 (`T192`): `lower_with_target` now enforces the exact per-callee metric `max(peak, max_b arity(b)) <= f_max` over the emitted blocks on the emission path; Gate 14's pre-lowering `argc` conjunct is retained and gates-only `--check` remains `argc`-only (see `docs/dcc_profile.md` §5 draft.7).

**`--check` lowering parity (v0.1.0-draft.21; `T203`).** `qnlangc --check` now runs the non-committing lowering analysis (`analyze_with_target`, mirroring `--expose`) on gate-clean programs and merges its diagnostics: exact `F_max` peak-liveness exceedances and declared-budget overruns reject `--check` with `E_SMAX_OR_BUDGET` identically to the emission path, and lowering-only diagnostics (`E_LOWERING_AMBIGUOUS`, target mismatch) likewise surface at check time. Gate-dirty programs short-circuit without lowering, so their diagnostic sets are unchanged. The draft.15 gates-only residual is superseded for the current context; Gate 14's pre-lowering `argc` conjunct is retained verbatim.

### 6.3 Dual-channel diagnostics

**Channel A — agent tuple:** `(code, span, term_id, expected, actual, remedy, receipt_ref)`.

**Channel B — `qir-verbalizer-1` NL summary:**

```text
qir-verbalizer-1: <code> at <file>:<line>:<col> — <short>; expected <expected>, got <actual>; remedy <remedy>
```

Both channels are emitted for every diagnostic. The receipt is the shared evidence boundary; the NL summary is a rendering, not a second diagnosis.

**Verbose telemetry (v0.1.0-draft.28; `T210`).** `qnlangc --verbose` (all modes) adds deterministic telemetry — `b_hat`, `u_op_crit` (= `b_hat − 20`, the critical-path compute term; the tier-hits term of `U_crit` is 0 in the flat per-op charge model, and no tier table is declared in the DCC profile), per-declaration budget pairs, per-callee `F_max` metrics, and Gate-14 `S_max`/`C_max` counts against profile caps, all exact integers — plus observation-only host phase walls (integer ms) kept in a separate `observation` object. Telemetry never enters CBOR, the Exposer readback body, budgets, or any admission decision; default output without `--verbose` is unchanged.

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

1. **CAE-AST normalization** — hash-cons, apply `Q(bypass)` identities bottom-up, sort commutative children, freeze `z_min`. (The `Q(bypass)` clause is `[PENDING]` in `qnlangc`; see the §7.1 table row below and `docs/qexpr.md` §4.6.1 for the Layer-3 suite, T207.)
2. **Domain erasure** — `Qm`/`Qs`/`Qlog`/`Qphy`/`Qchem`/`Qbio` annotations become declared bounds, units, and receipt tags.
3. **Encoding lowering** — normalized DAG flattens to the explicitly selected target (`qir-enc-4` or `qir-enc-5`) with explicit `trip(K)`, `cap(N)`, `budget(W U)`; byte grammar is owned by QnIR companions. `qnlangc --target qir-enc-4|qir-enc-5` is explicit; no target is guessed.

**Closed Rung-0 `R11'` Lowering Table [v0.1.0-draft.4; additive bootstrap rows].** Each row is the one declared mapping for its construct; nothing below is resolved by convention or implementation accident. Stage 0B emits a single entry block (block 0): bounded structured control is flattened into that block with explicit declared ceilings, and the fallback block id of a load is carried as an operand witness. Multi-block CFG synthesis remains a Step-6.3 obligation and is not improvised here. Charges are `qir-prof-ext-calls-1` (§8.4): `gateway = 20 U`; core `4 U`; `ARR_NEW`/`TBL_NEW`/`ARR_LEN`/`*_ROOT` `4 U`; `ARR_GET`/`TBL_GET`/`TBL_AT` `8 U`; `ARR_SET`/`TBL_SET` `10 U`; `*_BATCH` `16 U`; `OP_CALL = 4 + 2·argc`; `OP_RET = 4 + 2·retc`. `B_hat` of a declaration is `gateway + Σ` site charges; at a call site the callee's **interior** bound is folded as one site-stable charge (§8.4), never its gateway twice. A `![budget(W U)]` on a top declaration is checked as `B_hat <= W`; one embedded in a `qtype` constrains only that container site. No budget is silently raised.

| Source construct | Declared `qir-enc-4` / `qir-enc-5` lowering | Charge |
|---|---|---|
| `Q(k)`, `-Q(k)`, `Q(k)<unit(u)>` | `CONST` (tag 1) with `imm` = `INT_POS`/`INT_NEG` magnitude encoding and `bnd` from the declared qtype; the unit is erased into the bound, not an `EXT` payload | 4 U |
| `qprim` into an anchor type | same `CONST`, with the anchor's declared `bnd` | 4 U |
| `[lo..hi]`, `[lo..<hi]` | `TUPLE` (tag 3) of two `CONST` endpoint values with the declared qtype bound; `..<` records the exclusive endpoint as declared (no implicit decrement) | 4 + 2·4 U |
| `.exact?` on `Qm[..]` | `CMP` (tag 10) of the value against canonical zero `Q(0)` with `rng = [0..0]`, result `bnd bool <= 1` | 4 + 4 U |
| `scale_leaf`, `align` | §7.1 normalization identities: identity return of the operand ref (a static-constant application is also read by the zoom mantissa fold); no opcode, same SSA ref, one operand (T207) | 0 U |
| `Q(bypass)(e)`, bare `Q(bypass)`, `Q(6:sym)` | `[PENDING]` no lowering in `qnlangc`: fails closed `E_LOWERING_AMBIGUOUS` in both call and value forms (T207); the sixteen-rule `OP_BYPASS` contraction is Layer-3 canonical semantics (`docs/qexpr.md` §4.6.1), not a `qnlangc` normalization step | no artifact |
| `zoom(al, z_min)` | **T108**: normalize to `N(q, z_qnir)` with `z_qnir = -z_min` and odd mantissa (`z_min > 0` → `INT_NEG` exponent; canonical zero `(0,0)`). `z_qnir == 0` canonicalizes to an integer `CONST` (`INT_POS`/`INT_NEG`); `m > 0 && z_qnir != 0` emits `ZOOM(N(q), z_qnir)`; `m < 0 && z_qnir != 0` fails closed `E_LOWERING_AMBIGUOUS` under the frozen non-negative-mantissa contract (`value.rs:181–186`, qm.md §4.3) | 4 U |
| `leash`, `metabolic_cap`, `modal_as`, `cut`, `drop`, `reuse` | domain-erasure identities (§7.1 step 2): same SSA ref; no opcode and no receipt witness emitted (T207); declared arity is one operand for `cut`/`drop`/`reuse` and two (value plus declared witness) for `leash`/`metabolic_cap`/`modal_as` | 0 U |
| `may_emit(v, tag)` | evaluates `v` under its own bound, discards its ref, emits bool `CONST 1` (tag 1, `bnd 1`); two operands (T208) | 4 U |
| `Q(2:cons)(a,b)` | `TUPLE` (tag 3), `cnt = 2`, two field `bnd`s, refs `a, b` | 4 U |
| `Q(metric_dot)(a,b)` | **T108**: scalar operands lower to `OP_MUL` (tag 7) with the declared element bound, then the enclosing `=` becomes `CMP` (tag 10) against `Q(0)` with `rng = [-1..1]`, result `bnd bool <= 1`; equal-arity `Q(tuple)` operands contract element-wise via `FIELD` (tag 4) + `MUL` + `ADD` instead of applying `MUL` to the tuples | 4 + 4 U (scalar); tuple contraction adds `FIELD`/`MUL`/`ADD` per element |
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
| `Q(loop) trip(K) B` / `Q(loop) @[trip(K)] B` | declared BR/JMP back-edge block with `trip(K)` ceiling; the branch condition is a `CMP` of the loop counter against `K`, the back edge carries the incremented counter, and the exit block binds the tail. Under `--target qir-enc-5` admission uses the SCC-additive count `Σ\|SCC_i\|·(K+1)^\|BE_i\| <= S_max = 4096`; under `qir-enc-4` the Cartesian `∏(K+1) <= S_max` applies (§6.2). Stage 0 emits the equivalent straight-line `trip(K)` unrolling in block 0 with the same charge and ceiling witness | `K·(body charge + CMP 4 + CONST 4)` U |
| `Q(variant) V { A(a:T), B(b:T) }` / `Q(match)(v) { A -> eA; B -> eB; }` | variant value is a tagged `TUPLE [tag_idx, payload]` (`FIELD` tag 4 reads the tag); match emits one `CONST arm_idx` + `CMP(tag == arm_idx, rng [0..0])` + `MUL(cmp, lowered arm)` per arm and sums the guarded results with `ADD` — exhaustive deterministic dispatch with no implicit fallthrough. **T108**: the raw `OP_CMP` (`-1/0/1`) is first folded to `{0,1}` via `1 - cmp * cmp` before arm weighting/sum; Stage 0B evaluates all arm bodies eagerly in the single entry block, while future `BR`/`JMP` multi-block dispatch remains a separate structural task | `n·(CONST 4 + CMP 4 + MUL 4 + arm) + (n−1)·ADD 4` (T108 adds `CMP 1`, `MUL 4`, `CONST 4`, `SUB 4` per arm) |

**Algorithm-Agility Boundary.** The `sha-256:` digest in `Q(use)` and the `4×u64` digest layout in `Q(hash)` are only the Rung-0 / `qir-enc-5` initial baseline; future hash algorithms extend through versioned profiles, migration receipts, and re-witnessing under `docs/simemp.md` §4.3 and `docs/boc.md` §9.6, never by silently changing a committed byte. **`u_op_crit` (T210):** `B_hat = 20` (gateway) `+ U_op_crit`, where `U_op_crit` is the `max_path_charge` DP value (longest causal path including callee interiors folded per traversal); `qnlangc` reports it under `--verbose` only.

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

**Multi-block CFG rows (v0.1.0-draft.9; `T117`/`T120`/`T139`/`T140`/`T142`).** The eager rows above are preserved as Stage-0 history; the verified candidate lowering in `src/qnlangc/src/lower.rs` is now genuinely multi-block. `Q(match)` dispatches lazily (`T117`): one check block per non-final arm, each arm lowered exclusively in its own block, joining through an arity-1 block (the table's eager guarded-sum row is superseded in code, not in text). `Q(load)` `or_else` is lazy in the entry stream (`T120`) and, since `T142`, identically inside callees: `TBL_GET` carries the real fallback block id, the hit arm branches to the arity-1 join without executing `or_else`, and the miss arm alone evaluates the fallback (the frozen table's literal fallback witness `1` is historical). `Q(loop)` (`T139`) and `Q(fold)` (`T140`) lower to reducible single-header `BR`/`JMP` loops **only** under `trip_ceiling > 1` (preheader ceiling check, loop block carrying the counter plus loop-carried binds — `(acc, i)` for folds — arity join carrying the tail/result; folds emit `ARR_LEN` once pre-loop and honor inclusive/exclusive limits, empty ranges returning `init`); under `trip_ceiling = 1` both keep the Stage-0 unrolled single-block path bit-for-bit, and the trip-aware `max_path_charge` DP bounds entry and callee interiors alike. Executable-fixture budget deltas (`T142`, measured `B_hat`): the §6.4 historical listing above declares `step` budget `64 U` and `route` budget `80 U`; the executable fixtures now declare `qs_qlog.qnl` `step` `92 U` / `route` `176 U` and `call_worked.qnl` `step` `80 U`, with the `call_worked` envelope at `1320` bytes (was `856` under the single-block callee). No budget is silently raised: each delta is the measured admission bound of the lazy multi-block shape. Container-typed block arguments (loop-carried binds, fold accumulators, loop/match/load results) declare `rtag = 2` signatures via `sig_words_for_ty` per `docs/qnir_calls.md` §8.2.1 (draft.36.8 intra-frame positions; T188 copy-on-write edge transfer) (T191).

**Nested-loop and patch-index refinements (v0.1.0-draft.10; `T144`/`T150`).** Nested `Q(loop)`/`Q(fold)` under `trip_ceiling > 1` now match unrolled semantics exactly: loop-carried binds are collected recursively across nested loop/match/load/split bodies (fold bodies excluded — their binds stay iteration-local), so an accumulator rebound only inside an inner loop threads the outer back-edge instead of reading the stale pre-loop sid; and every latch `BR` records its outgoing CFG edges on the emitting block (`self.cur`), so the trip-aware `max_path_charge` DP sees the exact emitted CFG and `B_hat` matches QnIR on nested shapes (pre-fix nested example: lower `244` vs QnIR `692`). Branch-target patching (`note_target_word`) likewise uses absolute in-block indices, fixing a desync where anchor words flushed into entry block 0 at callee emission shifted every later entry-branch patch (any `OP_CALL` before an entry `Q(load)`/`Q(loop)`/`Q(fold)`/`Q(match)` branch). Programs without callees are byte-identical under the fix.

**Boolean-fold and `B_hat` parity fixes (v0.1.0-draft.12; `T160`/`T164`).** `emit_bool_sub_const` in `lower.rs` emitted `SUB(a, CONST(1))` (`a - 1`) where its contract requires `1 - a`: `=`/`~=`/`<`/`>` true cases evaluated to `-1` (root-caused in the T163 audit; the T60 outcome-index test could not distinguish `-1` from `1`). The operand-order fix restores exact `{0, 1}` semantics for all seven comparison operators (28 direct-value cases, Rust and Python) with `B_hat` unchanged. Separately, callee `direct[]` fold counting now records per-emitted-`OP_CALL`-site interiors (mirroring QnIR `callee_calls` over decoded blocks) instead of one count per AST node, restoring exact lower `B_hat` == QnIR `B_hat` parity for callees calling helpers inside unrolled folds (`pipeline.qnl` drivers `16030 -> 35956`; `pipeline -> dynemit` e2e `20784 -> 40710` at pre-generalization measurement). Emitted envelope bytes are untouched by both fixes.

**Stub-repair lowering rows (v0.1.0-draft.17; `T194`).** These candidate rows complete constructs that were previously parsed but unlowered, plus the two Euclidean builtins. `~x` requires an operand bound to a declared fixed-width `u8`/`u16`/`u32`/`u64` under `qir-enc-5` (the width is the declared width; a bare literal must be bound first): `CONST mask` with `mask = 2^w - 1` then `BXOR(x, mask)` (tag `34`) carrying `bnd(w)`; `qir-enc-4` rejects with `E_TARGET_MISMATCH` and a non-fixed-width or undeclared operand rejects with `E_BOUND_OVERFLOW`. Unary `-x` emits `CONST 0` then `SUB(0, x)` (tag `6`) under the enclosing declared bound; `-Q(k)` keeps its single signed-`qprim` parse and is not routed through `unary_minus`. `a && b` and `a || b` are strict binary forms (non-short-circuit): each operand becomes exact `{0,1}` via `CMP` (tag `10`) against `0` followed by `MUL` (tag `7`) of the sign with itself; `&&` is `MUL(a,b)` and `||` is `1 - (1-a)(1-b)`. `Q(div_euc)(a,b)` uses `DIV(8)` (truncating toward zero) and recovers `rem = a - b*q`; when `rem < 0` it subtracts `sign(b)` from the quotient. `Q(mod_euc)(a,b)` uses `MOD(9)` (`r = |a % b|`); when `a < 0` and `r != 0` it returns `|b| - r`. Both satisfy `a = b*q + r`, `0 <= r < |b|`, with Rust/Python parity; `G3` admits a quotient only under an explicit `nonzero(b)` contract item. `Q(match)` arm heads admit `qualified_ident` (`V::Arm`, `alias::V::Arm`); arm names are scoped to their declaring variant and are not merged into the top-level SSA namespace, unqualified arms resolve through the scrutinee's declared variant, and an ambiguous unqualified arm fails closed with `E_LOWERING_AMBIGUOUS`. No `src/qnir*` change is made.

**Structured-control rows (v0.1.0-draft.18; `T195`).** `Q(2:if)(cond){T->block;F->block;}` is a lazy branch, never the `Q(2:split)` guarded sum: the condition is compared once (`CMP(cond, Q(0))`, `BR NE` to the T arm block, fallthrough to the F arm block, both arity-0 edges), each arm lowers exclusively in its own block, and the arms join through one block argument when any non-halting arm yields a value (`block_sig_words` of the declared result type, so container results cross the join under T191) or through an arity-0 join when every non-halting arm is tail-less; mixed value/tail-less non-halting arms and halting arms emit no join jump for the halting path only, with mixed shapes failing closed `E_LOWERING_AMBIGUOUS`. `Q(match)` arms additionally admit block bodies (`{ stmt; -> expr }`, lowered statement-by-statement with the same join discipline) and, on a scrutinee declared `u8`/`u16`/`u32`/`u64`/`bool`/`Qm[lo..hi]`, scalar `qprim` case heads with at most one `else` arm: cases dispatch by a `CONST`+`CMP`+`BR EQ` check chain over the scrutinee (the last case reached by fallthrough `JMP` only when the case set exactly covers the declared range, otherwise the `else` arm is the fallthrough), duplicates, out-of-range cases, mixed variant/scalar heads, and non-exhaustive case sets without `else` all fail closed `E_LOWERING_AMBIGUOUS`, and an undeclared or complex scrutinee admits no scalar mode. A `Q(2:if)` anywhere in a program carrying a `Q(use)` header fails closed at gates until the module arena-shift and exposer walks descend `If` (follow-up); `Q(break)` is not admitted and is queued as T198. No `src/qnir*` change is made.

**Loop-break and module-descent rows (v0.1.0-draft.19; `T198`).** `Q(break)` / `Q(break)(expr)` is admitted only inside a `trip_ceiling > 1` `Q(loop)` body: it lowers to a `JMP` into that loop's join block carrying the break value when the loop has a tail (a bare break requires a tail-less loop and a valued break requires a tail) plus the current carried binds — the latch exit edge's shape — and terminates the current block, so post-break statements, the body tail, and the latch are not emitted on that path (dead emission would desync the block-granular admission charge from QnIR's terminator-stopping block charge). Consumption inside the break value rides the enclosing loop's affine capture rules; body-local governed containers in a break-containing loop are reconciled per exit under §2.3 (draft.29; `T211`), superseding the affine v1 restriction. Module arena-shift and exposer reachability now descend `NodeKind::If` and `NodeKind::Break`, lifting the draft.18 fail-closed guard: `Q(2:if)`, block/scalar `Q(match)` arms, and loop+break patterns inside `Q(use)`-linked libraries execute end-to-end with Rust/Python parity. The same wave fixes a pre-existing tail-less-loop join-edge encoding defect (an unconditional dummy tail word under a tail-less join arity); every previously decodable envelope is byte-identical. No `src/qnir*` change is made.

**Tuple boundary-signature rows (v0.1.0-draft.20; `T200`).** Callee boundary signatures carry the `rtag = 3` form for tuple-typed parameters and returns at all four boundary positions — callee block-0 `arg_bnds`, key-9 `arg_bnds`/`ret_bnds`, and the `OP_CALL` return signature — through the shared `boundary_sig_words` lowering (container layout for container shapes, legacy scalar words otherwise; every previously emitted envelope without tuple-typed boundary signatures is byte-identical). A QnLang function declares exactly one return type, so a tuple return is a sole `rtag = 3` return bound at `OP_RET` (`retc = 1`, unchanged emission) and multi-return packing remains a QnIR-level surface only; tuple parameters bind positionally into block 0 and unpack with `FIELD` as before. Container-inside-tuple parameters and returns remain gate-rejected (`E_UNSUPPORTED_CALL_CONTAINER`). No `src/qnir*` change is made.

### 7.2 Self-bootstrap ladder

| Stage | Input | Output | Status |
|---|---|---|---|
| **Stage 0** | Hand-authored Rung-0 source | `Qexpr` CAE-DAG + `qir-enc-4` stream | Specified; no implementation claimed. |
| **Stage 1** | Rung-0 source describing the AST writer | Seed `lexer -> parser -> emit` in `src/qnlangc-stage1/` | **Implemented seed (current baseline)**: single-digit non-negative `Q(0)..Q(9)` envelope lowering under `qir-enc-5` (`283`/`291` bytes), with digest-pinned `types`/`cbor`/`lexer`/`parser`/`emit`. Generalization (multi-digit, `-Q(k)` negation, arithmetic envelopes) and Stage 2 remain open Alpha / post-Alpha work; QnLang stays `[PENDING]`. |
| **Stage 2** | Stage-1 generator | Self-hosted `qnlangc` reproducing Stage-0 bytes | Future; requires Step-6.3 prerequisites. |

The iterative compiler uses `Q(array)` as arena and `Q(variant)` as tagged union; recursion is a trip-bounded worklist under `C_max = 8`.

**Stage-1 `T106` CBOR additional-info fix.** `cbor.qnl`'s `cbor_uint_head` used `Q(23)` (`0b10111`), whose cleared bit 3 mapped CBOR additional-info `8..15` to `0..7`; it is now `Q(31)` (`0x1f`), so `8..15` are preserved while `0..7` and `16..23` are unchanged. The falsifiable probe asserts `cbor_uint_head(Q(8)) == 8`, `cbor_uint_head(Q(15)) == 15`, and `cbor_array_header(Q(8)) == 136` (`t106-cbor-mask-fix.md`).

**Stage-1 `T99` post-mortem (reverted).** A single-digit negation slice (`-Q(k)`, `k ∈ 1..9`) was attempted across `types -> lexer -> parser -> emit`: the lexer can tag a bare `-` distinctly from `->`, the parser can latch a sign bit, and `emit` can mask it off the digit. The end-to-end negative driver failed twice at fold entry: in the unrolled Block 0, `ARR_LEN` (tag 18) checks `bnd(hi)` against the per-instance container store, and the re-minted negative-slice instance is rejected there with `EXPRESSION_TOO_COMPLEX` at `pc=(0,404)`. All changes were reverted under the 2-try STOP gate. No `-Q(k)` support is claimed; Stage-1 generalization remains open.

**Stage-1 bounded increments (v0.1.0-draft.9; `T128`/`T134`).** Two bounded increments have since landed in the seed, superseding the post-mortem's blanket statement for exactly these bounded sets. `T128` adds bounded unsigned multi-digit decimals `0..99` in `parser.qnl` (digit-at-phase-1 accumulation into the biased 8-bit `lv` by mod-256 addition; `emit.qnl` untouched). `T134` adds bounded signed literals `-Q(0)`, `-Q(1)`, `-Q(42)`: a lone `-` token (code `2`) and sign-bit accumulation in `lexer.qnl`/`parser.qnl`, with `emit.qnl` untouched (`-Q(0)` lowers byte-identically to `Q(0)`; the sign rides the computed emit slot). Arithmetic envelopes (`+`/`*`), wider literals, and Stage 2 remain open; QnLang stays `[PENDING]`.

**Stage-1 bounded binary `+` (v0.1.0-draft.10; `T145`).** A third bounded increment has landed in the seed: bounded unsigned single-digit binary `+` (`Q(a)+Q(b)` with `a, b` single digits) in `lexer.qnl`/`parser.qnl` (`emit.qnl` untouched): the lexer emits token code `14` for `+`, and the parser folds the second digit into `lv` via state bits `28` (plus-pending) and `29` (second-digit-consumed), accepting `+` only at phase `1` with an unsigned single-digit first operand and clearing phase/sign/plus bits on any invalid transition (signed-first, double-plus, stray minus), so invalid syntax emits no bind. The emitted envelope is the parser-folded single-`CONST` shape (283/291 bytes), execution-equivalent to the genuine `OP_ADD` reference envelopes (412/428 bytes: identical `SUCCESS` and final scalar in both QnIR artifacts) but not byte-equal to them; the emit-driver `B_hat` assert is recalibrated to `27000` on measured timings (driver baselines re-measured at T145, suite `157/157`). Genuine `OP_ADD` byte-exact emission, `*`, wider literals, and Stage 2 remain open; QnLang stays `[PENDING]`.

**Stage-1 genuine `OP_ADD` emission (v0.1.0-draft.11; `T155`).** The bounded `+` increment now emits genuine `OP_ADD` CBOR byte-for-byte, superseding the T145 parser-folded interim for this bounded set: `parser.qnl` emits two binds (first operand at the `+` token, second operand at `;` with `is_add` at bind bit 9 = `512` — a previously free bit, so every literal bind stays bit-identical), and `emit.qnl`'s `emit_add_*` masked-template patterns plus `cap(56)`/54-chunk drivers reproduce the exact reference envelopes (412 B for `Q(0)+Q(0)`, 420 B asymmetric-zero, 428 B otherwise; length law `396 + 8·(a!=0) + 8·(b!=0)`, stream insn count `6`, executed `Work(E) = 44 U`, `n = 6` in both artifacts). Operand order matches `qnlangc`'s commutative normalization (arena node-digest order over digits `9 < 8 < 1 < 0 < 3 < 2 < 5 < 4 < 7 < 6`, computed in-driver). `lexer.qnl` is untouched (code `14` from T145; LF digest `9dc8d381…`); `parser.qnl` LF digest is now `d32da327…` and `emit.qnl` `af1df81a…`; the emit-driver budget bound is recalibrated to `31000` (measured ADD drivers `30792`), suite `158/158`. `*`, wider literals/operands, and Stage 2 remain open; QnLang stays `[PENDING]`.

**Stage-2 modular seed (v0.1.0-draft.12; `T158`/`T162`/`T165`/`T168`).** `pipeline.qnl` (LF digest `38a735c1…`) modularizes the Stage-1 driver folds into `lex_all -> parse_all -> emit_program` stages passing `Q(array)` containers across `OP_CALL`/`OP_RET` (T150 `rtag = 2` moves), and `dynemit.qnl` (LF digest `a2becbb0…`) replaces the hardcoded 37/54-chunk templates with a dynamic instruction-word builder plus a word-packed multi-byte CBOR framer (shortest-form heads incl. info 24/25, key-6 stream bytes packed big-endian, empty key-9), leaving `types`/`cbor`/`emit` untouched. `build_words` loops over statement binds (pending-ADD state in array slots, rank-table operand order, pad-64 frame with true count in slot 63) and emits multi-statement envelopes byte-for-byte (364 B two-statement, 436 B three-statement, 492 B mixed literal+ADD), wired end-to-end with `pipeline.qnl` (`lex_all -> parse_all -> build_words -> frame_envelope`, DP == QnIR `B_hat`); all single-statement envelopes (283/291/412/420/428 B) and the literal/ADD `emit.qnl` paths stay byte-identical.

**Stage-1/2 `OP_MUL` (v0.1.0-draft.12; `T169`).** `lexer.qnl` (LF digest `b768079d…`) tokenizes `*` as code `15`; `parser.qnl` (LF digest `bfc13d1a…`) generalizes the pending-operator state (`isop` over bits 28/29, bits 30–31 still free) and stamps op kind on the first-operand bind from the operator token class (`isplus*512 + ismul*1024`: bit 9 = ADD, bit 10 = MUL; second-operand and literal binds keep bits 9–10 = 0) — superseding the T155 paragraph's bit-9-on-second-bind description, which the T158 trace proved structurally zero. `dynemit.qnl` extracts `ismul` from the pending bind and selects opcode `5 + 2*ismul`. Verified envelopes: `Q(3)*Q(4)` 428 B, `Q(0)*Q(0)` 412 B, mixed literal+`OP_MUL` 500 B (re-executed scalars 12/0/12 in both artifacts); signed-first, double-operator, and mixed `3+4*5` forms emit no bind. Suite `181/181` (full wall 384.63 s post-T166 memoization). Key-9 callee emission in the seed, wider literals/operands, and Stage-2 self-hosting remain open; QnLang stays `[PENDING]`.

**Stage-2 seed boundaries (v0.1.0-draft.13; `T181`/`T182` alignment).** The `dynemit.qnl` post-T169 LF digest is confirmed unchanged at `a2becbb0…` (the `OP_MUL` paragraph above). Documented dynamic-emitter boundaries, all currently silent or implicit in the seed: the builder frame is `pad-64` — at most 3 statement binds and a 63-word capacity ceiling (slot 63 stores the true word count); exceeding 63 emitted words has **no fail-closed diagnostic** in the seed (slot overwrite / runtime fault instead of a typed error), tracked here as an open gap. The pending-operator rank table covers single-digit operands `0..9` only: an unsigned single-digit first operand paired with a multi-digit or signed second operand (for example `Q(3)+Q(12)`, `Q(3)+-Q(4)`) is outside the verified set, as are signed-first and mixed `3+4*5` forms, which emit no bind. Replacing those silent no-bind drops with explicit error codes is a prerequisite for Stage-2 self-hosting and remains open. (**Superseded at draft.16 (`T193`):** the parser now emits a sentinel bind (`4294967295`, unreachable by any valid bind, which stays below `2^24`) on invalid transitions and latches poison in state bit 30 (phase stays 0, emission stays sentinel); `dynemit.qnl` `build_words` detects sentinel bind words, binds beyond slot 3, and word counts above 63, marking slot 63 with `u64::MAX`, and `frame_envelope` returns an empty array on that marker; `pipeline.qnl` `emit_program` tail-selects an empty array on the same conditions. Remaining residual: word counts above 64 still surface as a mid-build cap-fatal runtime rejection (loud, untyped) rather than the clean marker. Seed LF digests now: lexer `b768079d…` (unchanged), parser `39bb0068…`, pipeline `40a05d33…` (updated at draft.23; `T205`), dynemit `64861649…`.)

**A3 reachability and pipeline sentinel coverage (v0.1.0-draft.22; `T204`).** The mid-build residual above is unreachable for every admitted input: `build_words` admits at most 3 statement binds (the beyond-bind check dominates word count), and worst-case emission is bounded by the fixed header plus at most 9 words per bind (maximum-size immediate/bound encodings) plus the emit/halt tail — the largest verified admitted shape (`mixedmul`, 500 B) measures 51 words, below both the 63-word marker threshold and the 64-word write ceiling; the overflow branch is dormant until the bind limit or statement set expands, and fails safe (empty frame) whenever it does fire. The `pipeline.qnl` `emit_program` sentinel selection is now covered end-to-end with Rust/Python parity (`T204`, nodes-array boundary: `arr_len(words) == 0` on a sentinel bind). One boundary remains recorded: invalid-transition *streams* through `lex_all -> parse_all` currently fatal inside `parse_all` on poisoned-state slot arithmetic before `emit_program` can select empty (all five probed streams; `parse_step` itself emits sentinel binds cleanly at Stage-1), so the guard is exercised at its designed input boundary while full-stream sentinel traversal remains open.

**`parse_all` short-stream padding (v0.1.0-draft.23; `T205`).** The recorded boundary is closed. Root cause, verified against execution traces: the fatal instruction was `arr_get(toksx, j)` (`pipeline.qnl` `parse_all`, line 190 pre-fix) at fold index `j == arr_len(toksx)` — the fixed `[Q(1)..<Q(13)]` fold requires a token array of length at least 13 (`tlen >= 12` after the terminator append), while `lex_all`'s pad chain only fires for deficits of 1–4, so streams with `tlen <= 7` walked off the end (the poisoned state, sentinel binds, and cap-16 capacity were all uninvolved; a short *valid* stream faulted identically). `parse_all` now pads `toks` to length 12 before the terminator append with twelve unrolled guarded appends (`arr_set(acc, arr_len(acc) * (arr_len(acc) < 12), Q(0))` — append while short, overwrite slot 0 with 0 once at length); an equivalent fold was rejected during implementation because fold lowering materializes an implicit `arr_get(source, k)` fetch that faults on the short source itself. For every previously admitted stream (`tlen >= 12`, and the ln 8–11 range `lex_all` already pads) the padded array is byte-identical, so all valid-path envelopes are unchanged; `parser.qnl` is untouched and the pipeline LF digest is now `40a05d33…` (measured pipeline driver `B_hat` 38356, bound 40000 unchanged). Coverage: via-stream sentinel end-to-end (`3++4` through lex/parse/emit selects empty, exact trace parity in both artifacts) and short-valid parse traversal (`3+4` completes all twelve parse steps; the `emit_program` template build on the missing second bind remains a separate recorded residual). Advisory probe (no test asserted): `3+*4` also selects empty post-fix — the `*` in pending-plus phase takes the parser's pending-bad invalid path (`pendbad`), not the multiply path — recorded here without a `parser.qnl` change.

**Incomplete-bind fail-closed guards (v0.1.0-draft.24; `T206`).** The draft.23 residual and its `dynemit` analogue are closed. Trace-verified root cause: the fault was a **value** rejection, not an index or capacity fault. `emit_program`'s template build derives each word from an AST slot's bytes through the digit lane (`val = byte - 48`), so an absent slot (state `0`) decodes to `-48`, and byte 16 of that slot then contributes `-48 * 2^24 = -805306368`; the negative word reaches `arr_set`, whose value bound rejects it, and the run fataled with `EXPRESSION_TOO_COMPLEX` (trace: `pc=612 MUL out=0`, `pc=613 MUL out=-805306368`, `pc=614 ADD`, `pc=615 CONST(1)`, `pc=616 ARR_SET` fatal) instead of selecting the documented empty program. The pad blocks and their `pt*` guards behave correctly on length-1 node arrays, so no index clamp was needed. Both seeds now OR an unpaired-bind predicate over the inspected slots (low-byte and zero tests) into their error selectors (`iserr` in `emit_program`, `eerr` in `build_words`), gate the ADD lane with the selector's negation (`isadd = nzadd * niserr`, which equals the sealed `1 - nztga` whenever the guard is clear, so valid programs keep their exact lane), and substitute the constant `3145728` for the raw slot word whenever the selector is set, so no absent byte is ever decoded; the existing tail-select then returns the empty array (`emit_program`) or the slot-63 `u64::MAX` marker with an empty frame (`dynemit`). Term isolation, measured on a temp-only copy: the added unpaired terms report `uinc`/`iserr` = `1` for `7;`, `3+4;` and bind-then-op nodes and `0` for the valid single-bind shape; removing them restores the fault on `7;`/`3+4;`, and removing the sealed sentinel terms admits the invalid shapes (both `54` words), so the two coverages are disjoint and both load-bearing. Valid paths are bit-identical: all six byte-exact pipeline cases still match their reference envelopes and all seventeen `dynemit` cases still pass, with lower `B_hat` == QnIR `B_hat` on every case. Measured `B_hat`: pipeline drivers `38356 -> 38572` (bound `40000` unchanged, the smallest round bound above the measurement), `pipeline -> dynemit` e2e `48028 -> 48192`/`48392` (caps `60000` unchanged). Seed LF digests: pipeline `ef55bf30…` (`748` lines), `dynemit` `2039bca0…` (`2451` lines); `types`/`lexer`/`parser`/`emit`/`cbor` untouched, no `src/qnlangc/src/*` and no `src/qnir*` change. Coverage: `pipeline_incomplete_bind_streams_fail_closed` (`7;` and `3+4;` through `lex_all -> parse_all -> emit_program`, `arr_len(words) == 0`, both artifacts), `pipeline_bind_then_op_nodes_fail_closed` (synthetic bind-then-op nodes array, same empty result), and `dynemit_incomplete_bind_fails_closed_empty_frame` (`[]`, `[op]`, `[bind, op]` -> slot 63 `u64::MAX`, frame length `0`). Recorded residual: malformed multi-statement shapes longer than the `16`-code store chain can only be built synthetically at the nodes boundary (`1->x;3+4;` parses to the right nodes but cannot be replayed through a `16`-slot stream), so via-stream coverage stays limited to short forms; the `3+*4` pending-bad advisory from draft.23 is unchanged.

**Three-digit literal lane and overflow sentinel (v0.1.0-draft.30; `T212`).** The seed digit fold already accumulated multi-digit literals by re-entering phase 1 per digit (temp-copy probes: `123` binds lv=171 correctly; values 0..207 byte-exact through pipeline), but two gaps remained, both probe-verified: values 208..255 wrap the `lv` byte below `48`, making every `lv - 48` decode lane in `emit.qnl`/`pipeline.qnl`/`dynemit.qnl` produce a negative word the container store rejects (`EXPRESSION_TOO_COMPLEX`), and values >255 silently wrapped mod 256 (`256` bound exactly as `0`). `parser.qnl` now guards the accumulator (`acc0 >> 8 != 0` at the literal latch) into the existing invalid chain — sentinel `4294967295` plus poison bit 30, no wraparound — and the 76 decode lanes read the masked form `(lv + 208) & 255`, identical to `lv - 48` for values 0..207 and correct through 255. Contract: literals `0..255` and `-Q(0)..-Q(255)` are supported (byte-exact through emit/pipeline; dynemit negative lane byte-exact, positive ≥128 dynemit frame divergence recorded in the T212 receipt); multi-digit operator operands remain sentinel-rejected as before. Seed LF digests now: parser `98c4b622…`, emit `c988dd14…`, pipeline `0b937a85…`, dynemit `e58ef884…`; `lexer`/`types`/`cbor` untouched. Measured `B_hat`: stage1_parser driver `21340 -> 21592` (exact assert recalibrated); pipeline and emit drivers remain within their asserted bounds (`40000`/`33000`).

**Dynemit wide-literal closure (v0.1.0-draft.31; `T213`).** The draft.30 dynemit positive-≥128 frame divergence is closed as a test-harness artifact, not a seed defect. Temp-copy probes dump `build_words` output for the `Q(200)` and `-Q(255)` binds: identical structure (`wl` slot 63 = 26, imm slots `[tag, TT-occ, nz, val]` with only the sign/magnitude words differing), so `frame_envelope` framing is correct for both; the failing compare came from the harness driver reading 36 of the 37 output words the 291 B envelope requires (`word_len` parameter). With `word_len=37`, `dynemit_lit200_byte_exact` and `dynemit_lit255_byte_exact` pass byte-exact against the qnlangc reference (291 B, Rust/Python parity, lower `B_hat` == QnIR `B_hat` within the existing caps); `dynemit.qnl` bytes are unchanged (LF digest `e58ef884…`).

### 7.3 Step-6.3 / Bootstrap-Profile prerequisites

1. **Per-site `trip(K)` + SCC-additive `bhat`.**
2. **Fixed-width bitwise operations.**
3. **Governed `Q(hash)`** with profile-bound cost and collision-bucket discipline.

The three prerequisites now have read-only BOC evidence: the Step-6.3a study (`docs/logs/qnir/step6-3-bootstrap-trade-study.md`) priced SCC-additive `bhat`, fixed-width bitwise ops, and governed `Q(hash)`; the Step-6.3b study (`docs/logs/qnir/step6-3b-saturation-trade-study.md`) recorded `qir-enc-5` as the provisional fallback floor with `P_gap = UNRESOLVED` and left `OP_SATURATE`/`SAT_*` open to multi-host re-evaluation (Axiom 13 / `docs/boc.md` §2.3). `qnlangc` lowers the three prerequisites to `qir-enc-5`/`qir-prof-ext-bootstrap-1` under an explicit `--target`; `qir-enc-4` output and the §6.4 programs remain byte-compatible under their own target. Until multi-host evidence seals Stage 1 and Stage 2, they remain design targets. QnLang stays `[PENDING]`.

---

## License and Invariant Lineage

This companion is part of the Licensed Work and aligns with the Scaling Source License (SSL 1.0). Derivatives must preserve the canonical Paternity Reference; non-scaling access is governed by the Open Core Invariants. Its lineage is the committed Qn universe at `92487c2`: it adds a Rung-0 candidate under **Axiom 13/14**, changes no byte of `src/qnir/`, `docs/qnir*.md`, `docs/qnir_goldens.md`, the glossary, or `docs/index.md`, and leaves QnLang `[PENDING]` and `Q6` `QUEUED`.

### II.9 Proposal -- BOC U-Guided Discovery Roadmap -- `docs/logs/boc-u-guided-discovery-roadmap.md`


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
| **C3 — hybrid CAE-DAG saturation** | Hash-consing plus `Q(bypass)` `O(1)` identity contraction plus `Q(reuse)` two-axis lookup, driven by free generative search behind the gateway. | `ImplicitDeps = 0` by construction (shared sub-DAG commitments are declared); `I_Met` from finite `F_max` bounds; `I_Sec` from capability contracts. | `ΔW_worst` `FORMALLY_DERIVED`; `M_coupling` reduced by hash-consing; `P_gap` per target; residual `QUALITATIVE` handled by rubric mode. | `Q(bypass)` charges 0 U; `Q(reuse)` charges `W_net = τ_U[tier(h)] + ε_U` only when both margins clear, otherwise direct compute. | Governed search surface plus deterministic BOC selector. |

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
| **Pre-Alpha → Alpha** | T194 sealed at `62180d5`; this docs-only skeleton reviewed. | C1 catalog; equivalence-witness harness on minimal seeds; hardware projection skeleton; **immediate candidate spec-promotion package** amending SIMEMP §4.3/§4.4, `dcc_profile.md`, and `qphy.md` (plus the `boc.md` version sync) to declare `U_crit`, `τ_compute`, `f_clk_ref`, and `L_exec` alongside `α_compute`, `β_bus`, and `τ_t` (**T196**, stopped uncommitted for review). | Rust, Python, and native receipts bit-identical over the full envelope for a named seed set; any mismatch localizes to a seed-sized artefact; the duration-contract amendment is reviewed and `T_phys` is replayable from static tables. Strict/verbose telemetry (deterministic utilization ratios plus observation-only phase walls) is persisted in task receipts under `docs/logs/` only — explicitly not a governed receipt field, CBOR field, or LexKey component. | A4 QnIR TUPLE trace parity; T195 `Q(2:if)`/`Q(match)`/`Q(break)`; B1 `key_bnd`; SIMEMP §4.4; `dcc_profile.md`; `qphy.md`. |
| **Step 6.3 (Post-Alpha)** | Alpha exit passes; Step-6.3a evidence recorded. | SCC-additive `bhat`, fixed-width bitwise operations, governed `Q(hash)`; C3 saturation; `Q(bypass)`/`Q(reuse)` economics; free generative search behind the gateway with `W_gate` billing. | Deterministic BOC selection over C1 and C3 under modality discipline; no runtime sample in any admission predicate; budget exhaustion receipted. | Step 6.3a/6.3b; A4; T195. |
| **Step 6.4 (Post-Alpha)** | Step 6.3 exit; sequential receipt parity; duration-contract promotion accepted and `U_crit`, `τ_compute`, `f_clk_ref`, and `L_exec` (constrained to `1` at Alpha) declared **ahead of fork-join**. | Fork-join schedule; projection catalog for laptop, cloud, and SoC. | Projection reproduces the onboarding receipt within declared error bars; fork-join receipt order deterministic and `F_max` per-arm plus join exact. | Step 6.3; onboarding-qualified tables. |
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

### II.10 QnIR Operational Semantics (Excerpts) -- `docs/qnir_semantics.md`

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

**Governed container instances (clarified v0.3.0-draft.8.5.4).** The dynamic value store carries two representations for one governed container instance: the immutable container body, governed under its `(static value id, instance id)` key, and the opaque integer handle `0` stored at that same key in the scalar store view. P2 serialization takes the container body from the governed instance (canonical bytes, `docs/qnir_containers.md` §7.3.1) whenever the key is governed, and the scalar handle otherwise; the handle is never a container value. Intra-frame edge binding (below) registers the same immutable body under the target instance key without disturbing the source instance — copy-on-write sharing, distinct from the frame-boundary move of `docs/qnir_calls.md` §8.2.1, which re-keys the body and invalidates the source sid in the suspended caller context.

### 2.4 Block Arguments and Dynamic Instances (F3 Discharged)

Control is frozen as basic blocks with explicit block arguments, and the dynamics make the v0.2 defect impossible by construction. Every edge of the block graph — forward, branch, and back-edge — supplies operand values for exactly the target block's declared arguments, and entering a block mints a fresh instance id for each of its arguments. Loop headers therefore take their per-iteration state as block arguments, and a back-edge operand **may occur later in the static instruction order than the branch that cites it**: the operand is resolved when the edge executes, at block entry, not at static scan. This is precisely the named defect of F3 — "loop headers need block arguments whose back-edge operands may occur later statically" — discharged as a static well-formedness rule (the block-argument graph is arity-closed: every edge supplies the target's arity, typed consistently) plus an entry-time resolution rule (§2.3, control row).

Within a block, each instruction that defines a value binds it in the current instance context, so one value per static instruction is a statement about *names* — the pair `(static value id, instance id)` — and never about storage slots: per-iteration redefinition mints a new instance instead of overwriting an old one. Instance ids are minted in transition order, are execution-scoped, and are never reused within an execution, which makes the dynamic value store's canonical encoding (§2.6) well-defined at every step.

**Container block arguments (v0.3.0-draft.8.5.4).** A block argument whose declared signature is a container bound signature (`rtag = 2`; admissible on blocks `>= 0` in both entry and callee streams, per `docs/qnir_calls.md` §8.2.1 as amended) binds as follows at block entry: every source value is read before any target argument is minted (simultaneous transfer for self-loops, as above); a governed container source is validated against the target signature (subtype, capacity, key-bound, and element-bound, §8.2.1) and the **same immutable container body is registered under the freshly minted `(target_sid, new_iid)`**, preserving the source `(src_sid, src_iid)` instance unchanged — copy-on-write registration, never an in-place mutation and never a frame-boundary invalidation. Binding a governed container source to a scalar (`rtag = 1`) block argument is a typed rejection (`EXPRESSION_TOO_COMPLEX` at the binding transition): the opaque handle `0` MUST NOT pass as a scalar zero. Conversely a scalar source bound to a container argument rejects the same way. This clarification changes no committed vector (none declares a container block argument) and no scalar edge behavior. The store is the abstract semantic state; what a profile does with it — liveness windows, register allocation, spilling under `QO-18` — is realization, not semantics: no capacity constant of any profile is a validity limit of this relation (Obj 2).

### 2.6 Deterministic Encodings and the Transition Record (`QO-30` / F5 / F6, Step-2 Share; the versioned byte grammar — Loop-3 R2, F11/F15 repaired, [v0.3.0-draft.6 — DRAFT])

**Words and values.** The 64-bit word is preserved as the transport unit (`QO-30`), and the reconciliation of §2.7 fixes what that preserves: the word is a transport and commitment unit, not a value-semantics width. An exact value encodes as its declared type tag, a word-length prefix, and the minimal big-endian sequence of 64-bit magnitude words under a declared sign convention — no leading zero words, one canonical zero — so each value has exactly one encoding. Per-instruction attributes that are not uniform across the program ride the `EXT`-flag pattern: the flag indexes a canonical header extension record in the side table carried by Intent (`QO-30`), and an unknown flag combination or a dangling side-table reference makes the Intent statically illegal (§2.1); the validator that enforces this mechanically is Step 4's.

**The transition record.** Every transition commits the F5 field list, preserved verbatim from the family-7 row of §1.2: prev root, program root, step index, PC, decoded word or its hash, input/output IDs, pre/post state roots, work charged/refunded, clock, status, receipt IDs, semantics/profile versions. The record is encoded deterministically and domain-separated — each field under a declared domain tag, in the declared field order, under the deterministic-encoding discipline of CBOR (RFC 8949), which is the review's own encoding reference [4] — so that equal records are byte-equal records. Pre/post state roots presuppose a canonical configuration encoding: the value store encodes in `(static value id, instance id)` order, the token pool in the full token-identifier order of the grammar block below (F15, v0.3.0-draft.6), the receipt queue in emission order, every component through the value encoding above. The state-root function is named by the encoding version — the concrete hash is an encoding-version parameter whose implementation artifacts belong to the Step-4 oracle — and the `qir-enc-2` registration (v0.3.0-draft.32, F-G0-1) makes it concrete: the state root is the SHA-256, exactly 32 bytes, of the canonical configuration encoding of P2 — the corpus's committed roots become these digests (the P2 pre-image rides in-memory, never in place of the digest). Its determinism follows from the canonical encoding, which is what F5's discharge needs at this step: equal canonical record bytes denote equal transitions by construction, single-transition records here, full-trace roots in Step 5, and the commitment and equality policy is declared in the grammar block below (F15, v0.3.0-draft.6).

**Comparison and collision surface.** Tuple equality is full-canonical-encoding equality (F6) — never header equality, never hash-as-identity. The collision bucket of complete artifacts and the quarantine-on-genuine-collision discipline are Step 5's artifact-comparison commitments (per the F6 row of §1.4); what Step 2 freezes is the equality rule the bucket will compare under.

**The versioned byte grammar (Loop-3 R2 — F11 repaired, [v0.3.0-draft.6 — DRAFT]).** The Loop-3 finding F11 is accepted: the paragraphs above fix the value discipline and the record's field list, but no complete encoding of an instruction, block, Intent, dependency environment, profile, or transition record existed, and the assembler of §4.2 could not be written from them. This block publishes the complete grammar; it binds under the encoding version of `V` (§2.1), and a change to any part of it is a new encoding version and a different `Eval`. Every unit below is a sequence of 64-bit big-endian unsigned words; where an artifact is carried in CBOR, its byte content is the deterministic CBOR (RFC 8949) encoding of the declared structure, and the two layers are never mixed.

**The two-layer boundary.** Deterministic CBOR encodes the outer artifacts: the Intent envelope, each transition record, the terminal receipt, and the conformance vectors of §4.4. The fixed 64-bit word encodes the instruction stream and every value inside it. An Intent's envelope is a deterministic CBOR map whose instruction-stream entry is a byte string whose length is a multiple of 8, carrying the word sequence declared below; no instruction word is ever read as CBOR, and no envelope field is ever read as an instruction word.

**The closed tag assignments.** Opcode tags — one word each, assigned in the inventory order of §2.3: `CONST` 1, `CLOAD` 2, `TUPLE` 3, `FIELD` 4, `ADD` 5, `SUB` 6, `MUL` 7, `DIV` 8, `MOD` 9, `CMP` 10, `BR` 11, `JMP` 12, `OBS` 13, `PROMOTE` 14, `EMIT` 15, `HALT` 16; the word 0 is no opcode, and an opcode tag outside 1–16 is malformed. Type tags — one word each, over the declared value forms: `INT_POS` 1 (a non-negative exact integer), `INT_NEG` 2 (a negative exact integer, encoding its absolute magnitude), `TUPLE` 3, `ZOOM` 4; no other type tag exists. The sign convention is hereby pinned: the sign rides the type tag, the magnitude words carry the absolute value, and a negative-tagged zero is malformed. Condition codes — one word each, in the declared order of §2.3's grammar: `LT` 0, `LE` 1, `EQ` 2, `NE` 3, `GT` 4, `GE` 5. Token type tags — one word each, in the declared order of §2.5's closed vocabulary: `STATUS_LOOKUP_MISS` 1, `STATUS_NEG_EVEN_ROOT` 2, `EXPRESSION_TOO_COMPLEX` 3, `STATUS_DOMAIN_ERROR` 4. Terminal outcome tags — one word each, in the declared order of §2.5's closed terminal vocabulary: `SUCCESS` 1, `NO_SOLUTION` 2, `EXPRESSION_TOO_COMPLEX` 3, `DOMAIN_ERROR` 4.

**The value grammar.** A value encodes as: the type-tag word; then, for `INT_POS` or `INT_NEG`, one count word (the number of magnitude words, possibly 0) followed by exactly that many magnitude words, minimal big-endian with no leading zero word — the canonical zero is `INT_POS` with count 0; for `TUPLE`, one field-count word k followed by k field encodings in the signature's declared order, each a complete value encoding; for `ZOOM`, the mantissa value encoding followed by the exponent value encoding, each an `INT_POS`/`INT_NEG` encoding, in the normalized form of §2.3's N — a non-normalized zoom encoding is malformed. Structural bounds, and none semantic: a count must not exceed the remaining length of its enclosing artifact; every encoding is finite; no capacity constant is introduced anywhere (Obj 2). Worked encodings: zero = `0000000000000001 0000000000000000`; −1 = `0000000000000002 0000000000000001 0000000000000001`; 2^64 = `0000000000000001 0000000000000002 0000000000000001 0000000000000000`; the pair (1, −2) as a tuple = `0000000000000003 0000000000000002 0000000000000001 0000000000000001 0000000000000001 0000000000000002 0000000000000001 0000000000000002`.

**The instruction grammar.** An instruction is the opcode tag word, then its declared operand fields in declared order, then one uniform trailing `ext` word — the bitmask whose bit i set means the instruction carries side-table record i of the Intent's `EXT` table (the committed `EXT`-flag pattern's concrete home). The operand kinds are closed: `ref` (one word, a static value id), `blk` (one word, a block id), `addr` (one word, an index into the Intent's declared dependency list), `idx` (one word, a field index), `cc` (one word, a condition code), `ttype` (one word, a token type tag), `cnt` (one word, a declared count), `imm` (a complete value encoding — the literal), `bnd` (a result declaration: the type-tag word followed by one bound value encoding, an `INT_POS` upper bound), `rng` (two bound value encodings, lo then hi), `edge` (a `blk` word, an arity `cnt` word, then exactly arity `ref` words). The per-opcode declared sequences: `CONST` = `imm`, `bnd`; `CLOAD` = `addr`, `blk` (the declared fallback target), `bnd`; `TUPLE` = `cnt` (k), then k `bnd` field declarations in field order, then k `ref` component references in field order; `FIELD` = `ref`, `idx`; `ADD`, `SUB`, `MUL`, `DIV`, `MOD` = `ref`, `ref`, `bnd`; `CMP` = `ref`, `ref`, `rng`; `BR` = `cc`, `ref`, `edge` (true), `edge` (false); `JMP` = `edge`; `OBS` = `ttype`, `rng`; `PROMOTE` = (no operands); `EMIT` = `cnt` (the declared kind immediate), `cnt` (k), then k `ref` words; `HALT` = (no operands). An edge's inline arity must equal its target block's declared argument arity (the committed arity-closure rule, now concrete); a block-argument `bnd` in that signature position admits the container bound signature (`rtag = 2`, layout and admitted positions owned by `docs/qnir_calls.md` §8.2.1) alongside the scalar `INT_POS`/`TUPLE` forms, on blocks `>= 0` in entry and callee streams alike (v0.3.0-draft.8.5.4); the source grammar's textual form is the same sixteen mnemonics with the same operands in the same order, and the assembler's mapping between the two is one-to-one and deterministic. An unknown opcode tag, an operand that runs past its enclosing artifact, or a trailing partial instruction is malformed.

**Blocks, edges, and the `EXT` side table.** Block ids are dense from 0, and block 0 is the entry block. Each block is declared as: its id, its argument signature (an arity `cnt` word followed by exactly arity `bnd` declarations), its instruction `cnt`, and its instructions in order. An edge is identified by `(source block id, instruction index within the block, edge slot)`, slots declared as: 0 = the `JMP` edge, the `BR` false edge, and the `CLOAD` fallback edge; 1 = the `BR` true edge. A back-edge is declared by the graph itself (its target dominates its source); the declared trip ceiling rides the profile (committed), and the derived counters read the record sequence (§2.3). The Intent envelope is a deterministic CBOR map with the closed key assignment: 0 = the envelope domain tag (the byte string `QnIR-Intent`), 1 = the semantics version (text), 2 = the encoding version (text), 3 = the profile version (text), 4 = the dependency list (an array of content-address byte strings; `addr` indexes it), 5 = the block count, 6 = the instruction stream (a byte string, length a multiple of 8), 7 = the `EXT` side table (an array of records, each a two-element array of the record index word and the payload byte string, whose reading is the record's own declared type under the encoding version), 8 = the declared initial status pool (an array of token type tag words, at most one per type — a duplicate type in the declaration is statically illegal). An envelope carrying a key outside 0–8 is malformed — unknown-field rejection is total over every structure of this grammar: an unknown envelope key, an unknown opcode tag, an unknown type tag, an unknown condition code, an unknown token type tag, an unknown `EXT` index, each is malformed or statically illegal exactly as the committed rules of §2.1 and this section declare.

**Canonical maps, identifiers, and duplicate rules (F15 repaired).** The value store's canonical order is lexicographic over `(static value id, instance id)`; static value ids are dense words over the Intent, and instance ids are minted in transition order from 0 and never reused (§2.4), so the key is total; a duplicate key in any encoded artifact is malformed — redefinition mints, never overwrites. The receipt queue's canonical order is the emission order; emission ordinals are dense from 0 and unique, and a duplicate ordinal is malformed. Every token carries the **full token identifier** `(birth step index, block id, instruction index, token serial, declared type id)`: the birth site's position is the `(block id, instruction index)` pair of the birthing transition's program position — the declared initial pool's site (0, 0) is the pair (block 0, index 0) — and the **token serial** is the execution's monotone birth counter, allocated first to the declared initial pool in its declared order, then one per birthing transition; the serial is unique per execution by construction, so the identifier is total, and the token pool's canonical order is lexicographic over the full identifier — the withdrawn `(birth step index, type id)` key is superseded (F15). A duplicate token identifier in any encoded artifact is malformed. The profile and version encodings are the text strings of `V` under envelope keys 1–3: the versions ride every record and receipt as declared, and the dependency environment `D` is cited by content address exactly as §2.1 commits.

**The transition-record encoding and the commitment policy (F15 repaired).** The record is a deterministic CBOR array of fourteen `[domain tag, value]` pairs in the F5 field order, the domain tags declared as: prev root 1, program root 2, step index 3, PC 4, decoded word 5, input/output IDs 6, pre-state root 7, post-state root 8, work charged 9, work refunded 10, clock 11, status 12, receipt IDs 13, versions 14. The PC value is the pair `(block id, instruction index)`; the decoded-word field carries the full canonical bytes of the executed instruction — where any commitment field carries a hash, the full preimage bytes are retained in the same record or artifact, equality decisions between commitments are taken on the full canonical preimages and never on hash bytes alone, and equal hash commitments denote equal executions only under the declared collision-resistance assumption of the encoding version, with genuine-collision quarantine remaining Step 5's bucket (F6); equal canonical record bytes denote equal transitions by construction. The roots are byte strings whose algorithm and width are declared with the encoding version at the artifact wave (§4.3), exactly as committed. The `qir-enc-2` registration (v0.3.0-draft.32, F-G0-1) declares the concrete hash for this encoding version: the algorithm and width of the roots are the SHA-256 and 32 bytes of P1 — the corpus's fields 1/7/8 carry the digests of the canonical configuration encodings of P2 (the P2 pre-image retained per F15). The status value is the array of the transition's status events (possibly empty), each event a two-element array of the event tag (birth 1, consume 2, terminalize 3) and the event token's full identifier — every birth and consumption traced, as §2.5 commits. The terminal receipt is a deterministic CBOR map with the closed keys: 0 = the receipt domain tag (the byte string `QnIR-Terminal`), 1 = the terminal outcome tag, 2 = the token itemization (an array of entries, each the token's full identifier components, its tier word, and its state word — outstanding 1, consumed 2, terminalized 3), 3 = the selected token's identifier where the outcome is `NO_SOLUTION` or `DOMAIN_ERROR` (the committed itemization clause of §2.5), 4 = the versions. An unknown receipt key is malformed. The hand-derived encoding vectors — zero, signed values, multiword values, tuples, blocks, back-edges, `EXT`, and the malformed surface — are declared suite obligations of §4.4, and the worked encodings above are this grammar's own worked byte strings.

### II.11 QnIR Work Accounting (Excerpt) -- `docs/qnir_accounting.md`

## 3. Work Accounting (Repair Step 3)

This section discharges the third step of the repair sequence on the byte-unchanged freeze of §1 and the committed semantics of §2. The operative instruction is the Step-3 row of the sequence, preserved verbatim: action — "Repair work accounting"; acceptance condition — "One ledger equation; static operand bounds; sound control-flow budget admission; reserve/charge/refund invariants; no double billing." The inheritance register that headed this step in the forward map is fixed input and is preserved here verbatim so that the map of §5 can retire the row without losing it: "The F1 static-bounds discipline; the F2 single-ledger shape; the F4 bounded-path admission rule; the Abstract Compute Unit U as work unit under the declared envelopes." Each register item is consumed at a named subsection (§3.2, §3.1, §3.4, §3.1–§3.5), and none is re-adjudicated. The accounting is a declared discipline over the transition relation of §2.3 — the control row of that table already names this section as the owner of the F4 admission rule — and it amends no rule, no encoding, and no register of the committed increments; under the No Implicit Rule discipline, every movement of work below is a declared quantity, and nothing is metered by silence, convention, or implementation accident.

### 3.1 The Ledger Equation (F2 Discharged)

An execution's transitions divide into **completed transitions**, which take their declared effects and post their declared charge, and **rejection transitions**, which birth the fatal token and are final (§2.5). On posting, the two-class rule of the next paragraph governs: the core/pre-dispatch class posts `0 U` at the fatal transition, while the in-operation container class posts its site-stable charge before terminalization (`docs/qnir_containers.md` §7.3.1). The ledger bills the completed transitions together with any in-operation posting that class declares. The ledger of an execution `E` with completed transitions `t = 1 … n` is the single equation the acceptance condition requires:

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

**Amendment (v0.3.0-draft.8.3.3 — reducibility mandate and maximal-prefix `B_hat`; supersedes the clauses replaced here for the current context).** The baseline text above is preserved verbatim; two of its claims are withdrawn by this amendment. First, the clause importing no structural assumption is withdrawn: admission **mandates a reducible CFG** — every cyclic SCC has a single entry block and, equivalently, every cycle contains a dominator back-edge — and blocks of irreducible or multi-entry cyclic SCCs are refused before the DP allocates any table (the T124 gate, normatively claimed in `docs/qnir_bootstrap.md` §9.4). The baseline cycle claim holds only under this mandate. Second, the value definition is replaced for the current context: `B_hat(P) = g(P) + V(entry)`, where `V` maximizes summed site-stable charges over **maximal trip-bounded execution prefixes** rather than only over paths to an exit block. A prefix ends at an exit block (`HALT`/`OP_RET`, its charge included) or at an edge pruned by an exhausted trip budget, treated as a terminal sink with no further charge: a pruned back-edge latch (`JMP`/`BR`) terminates the prefix **before** the latch instruction's charge, with every completed transition preceding it priced; a pruned `CLOAD` miss edge terminates the prefix after the `CLOAD` charge. **Theorem (fuel backstop unfirability).** For every admitted `P` and every trip-bounded execution prefix `E` of `P` — including prefixes terminating in trip-ceiling rejection at a latch — `Work(E) <= B_hat(P) <= reserve`; the fuel backstop is therefore unreachable for admitted Intents, and its firing certifies a defect in the validator's DP or charge table (fixture `F27` is the deliberate injection witness, anchored at §4.4). Affected declared bounds under this pricing: `C1`/`C2` `94 -> 106 U` (`docs/qnir_containers.md` §7.6); all 51 X vectors, `K`, `B`, `F27`, and `F6` bounds are unchanged. Implementation of the maximal-prefix DP value in both artifacts is a follow-up code task; until it lands, the shipped DP remains the exit-only surrogate and this amendment is the normative reading. No charge value, opcode, encoding byte, or committed vector changes; the 84/84 corpus remains bit-identical and QnIR remains `[PENDING]`.

### 3.5 Soundness of the Accounting

The accounting's soundness is one argument with four declared faces, each tied to a register item rather than to taste.

**Never under-billed — scoped to the declared charge (F14, v0.3.0-draft.7).** The ledger bills exactly the declared charge: every completed transition posts its declared charge, and `Work(E)` is the execution's exact total declared charge in the Abstract Compute Unit U under the declared envelopes of the SIMEMP constraints — a policy charge over the declared metering, not a measure of all attempted physical work, and a rejection posts by the two-class rule of §3.1: the core/pre-dispatch class posts zero by declaration, while an in-operation container rejection (out-of-bounds index or unsorted batch) posts its site-stable charge before terminalization (`C4b` `68 U`, `C5` `54 U`; `docs/qnir_containers.md` §7.3.1). What the accounting withdraws is the domination claim the draft previously made here: a declared operand-transport bound does not bound the state-dependent work of an implementation (state-root computation, record encoding, dependency lookup, receipt construction, transition-record growth), so no domination of implementation work is claimed until Layer-0 calibration establishes it — `QO-17`'s chain, conditional — and a budget that covers `Work(E)` covers exactly the quantity the escrow decrements, the gates of §3.3–§3.4 check, and the backstop bounds. **Never over-admitted.** Admission takes a maximum over the same bounded paths the runtime can execute (§3.4), so an admitted execution's total charge is at most `B(P) ≤ W_budget` — the static certification and the dynamic escrow are two views of one quantity. **Never silent.** Every movement posts into a committed record (§2.6), the terminal receipt itemizes the closed ledger (§3.4), and the refusal case is itemized too; there is no exit from an execution that does not state its own accounting. **Never a capacity constant.** The only finiteness limits anywhere in the relation are declared ones — per-value type bounds, trip ceilings, and the declared budget — all profile parameters riding `V`; the accounting adds no core validity limit, which is the same Obj 2 discipline §2.7 declared for values, extended to executions: finiteness enters only by declaration.

Two closure statements follow. First, the ledger is deterministic: every movement is a declared function of static data and the fired rule, so equal executions have byte-equal ledgers, reconstructible from committed artifacts alone (§3.1) — which is what makes the promotion criterion's "independent differential execution" checkable over the ledger, not only over states. Second, the accounting is consistent with the fixed-width/exact stance of §2.7 rather than parallel to it: exact values over a fixed-width transport, exact work over a declared budget — in both cases the semantics is unbounded only where the text says it is, and finite everywhere else by declaration. This is the validity this section claims: internal consistency within declared finite boundaries, under computational consistency — no more, and deliberately no less.

### 3.6 Step-3 Acceptance Condition and Non-Discharge Register

The acceptance condition closes on five deliverables, each discharged at a named subsection: one ledger equation (§3.1); static operand bounds (§3.2); sound control-flow budget admission (§3.4 — the admission rule, the refusal, the fuel backstop, and, as of this version, the specified sound terminating surrogate `B_hat(P)`); reserve/charge/refund invariants (§3.3 — the conservation identities, as of this version); and no double billing (§3.1 — one declared charge per transition, the base included once, no separate dispatch deduction anywhere). The registers are consumed, not amended: the F1 row of §1.4 is discharged by §3.2 (the cost domain) on the Step-2 typing it cites; the F2 row by §3.1 (the single equation and the single-charge shape), with its per-class trace publication registered to Step 4 below; the F4 row by §3.4 (both arms taken, the simple-sum claim excluded, the four charge classes in scope, frame and proof-verification shapes owned by their extensions); and the forward reference of §2.1 — "how budget admission certifies that statically" — by the termination certification of §3.4, with the accumulator row of §2.2 consumed by §3.3.

What this section deliberately does not deliver: **no numeric charge table** — the charge coefficients, the gateway charge, the base quantity, and the budget are profile parameters; this file fixes their shape, domain, and discipline, and their values are declared with the profiles and conformance artifacts that carry them, under `QO-23`'s governance clause for coefficient ranges; **no implementation of `B_hat(P)`** — the sound, terminating surrogate and its complexity bound are specified at §3.4 as of this version (F16, v0.3.0-draft.7), but its implementation, its execution, and its adversarial tests remain Step-4 artifact-share deliverables, and `QO-17`'s calibration chain remains ordered after this discharge, with the poly-time question still open and conditional; **no published per-class ledger traces** (Step 4 — the equation here is their checking target); **no frame or proof-verification charge specification** (owning extensions, Steps 5–6 — the verbs they inherit are fixed at §3.3); **no trace roots, no artifact-lineage commitment, no collision bucket, no verbalizer or extractor identity binding** (Step 5 — unchanged from §2.8); **no extension admitted or specified** (Step 6 — unchanged). No opcode cost is declared anywhere in this section; no capacity constant is a validity limit of any rule (§3.5); the promotion criterion is untouched — "Candidate 1" is not styled a theorem, `R11'`, `R12'`, `R19`, and the `O(polylog)` statement remain conditional, the draft remains a Working Draft, and QnIR remains **[PENDING]** in the portal milestone. The standing-queue notes of §5 record what this increment does not fire: no queue trigger fires and no review loop opens by any increment of this draft, and the Steps 1–3 minimum that the Adversarial Review Program's gate names for submission candidacy is met as of this version — a recorded state, not an opened loop. Under computational-consistency, the validity claimed for this section is internal consistency within declared finite boundaries: the accounting is consistent with the frozen inventory of §1.2 and the declared semantics of §2, every declared choice cites its binding register row, and no canon file is contradicted or mutated.

---

### II.12 QnIR Containers (Excerpt) -- `docs/qnir_containers.md`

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

**Runtime representation (v0.3.0-draft.34.4).** Execution carries each governed container instance in a side map keyed by `(static value id, instance id)`, while the scalar store view holds the opaque integer handle `0` at the same key; P2 serialization emits the canonical word-sequence bytes above exactly when the key is governed, so the split is representational only and creates no configuration field (the P2 component count is unchanged). Two registration disciplines share that representation: **frame-boundary moves** (`OP_CALL`/`OP_RET`, §8.2.1) re-key the instance into the other frame and invalidate the source sid in the suspended context; **intra-frame edge binding** (`docs/qnir_semantics.md` §2.4 as amended) registers the same immutable body under the target block argument's fresh instance key and preserves the source instance — copy-on-write sharing with no invalidation, because versions are never mutated in place (`*_SET` mints a fresh version under a fresh binding). Binding a governed source to a scalar block-argument signature is a typed rejection, never a pass as scalar `0`.

### 7.4 The Five Binding Obligations

The Step-6 Containers row fixes five identical rules across the alternatives. All five are declared here once, binding both subtypes.

1. **Canonical Serialization (`qir-enc-3`).** The wire artifact of a container value is structure-independent: an `ARRAY_RRB16` serializes as a canonical ordered sequence of `(index, canonical_val_bytes)` pairs and a `TABLE_MBTREE16` as the canonical CBOR map `{u64 => canonical_val_bytes}`, in both cases alongside the declared subtype word and `cap_bnd`, exactly as the `[5, subtype, cap_bnd, elem_bnd, pairs]` layout of §7.2/§7.3.1 requires. Encoding is deterministic under §2.6's canonical rules; two containers with the same members, subtype, and declared ceilings have byte-equal artifacts regardless of their internal tree shape. The study's shared artifacts (9,195 / 151,275 bytes for dense `N = 256 / 4096`; 11,003 / 176,123 bytes for sparse `N = 256 / 4096`) are measured evidence, not encoding constants.

2. **Hash Function.** SHA-256, matching P1 and `qir-trace-root-1`: a content leaf commits `SHA-256(0x00 || key_le || val_bytes)`, where `key_le` is exactly the **8-byte little-endian encoding of the 64-bit unsigned key** (`u64::to_le_bytes()` in Rust, `to_bytes(8, "little")` in Python — key `0` is `0000000000000000`) and `val_bytes` is the §2.6 canonical value encoding with big-endian word order; each internal node commits `SHA-256(dom || meta || pairwise-root)` where the pairwise level is `SHA-256(0x20 || left || right)` with an odd final node **promoted unchanged** (never duplicated). The **empty root is `SHA-256(0x02)`**; a non-empty container with one member has the root equal to that member's `0x00` leaf, and larger containers fold pairwise with `0x20`. The root is a 32-byte string whose pre-image is retained per F15; equality decisions remain over canonical pre-images, and a genuine collision remains the Step-5 `qir-artifact-cmp-1` bucket's case. No new hash algorithm, width, or domain-separation rule is admitted.

**Amendment (v0.3.0-draft.34.3 — executed serialization and Merkle rules; supersedes the two clauses replaced here for the current context).** First, Obligation 1's `TABLE_MBTREE16` wording is superseded: **both subtypes serialize as the §7.3.1 word sequence** `[5, subtype, cap_bnd, elem_bnd, count, (k, v) pairs]` — a big-endian word count followed by `count` key/value word pairs — in both artifacts (`canonical_bytes` in `containers.rs` / `qnir_ref.py`, used for every P2 store segment). No CBOR-map serialization is executed anywhere; the earlier canonical-CBOR-map sentence and the §7.6 "(ordered sequence versus map)" parenthetical are superseded accordingly (the §7.6 note below records the same correction at the fixture). Second, Obligation 2's `SHA-256(dom || meta || pairwise-root)` clause is superseded: `dom` and `meta` are undefined and unimplemented. The executed Merkle rules, identical in both artifacts, are exactly: leaf `SHA-256(0x00 || key_le8 || enc_value(v))` with `key_le8` the 8-byte little-endian key; internal node `SHA-256(0x20 || left || right)`; an odd final node is promoted unchanged (never duplicated); the empty root is `SHA-256(0x02)`. The one-member root therefore equals its leaf, reproducing the C6 root `3874f4bb0de71f1135773da3d2f9fdf985c3f9862aa5ad6fbb689f7b9127c8d4`. No new hash algorithm, width, or domain-separation rule is admitted.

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

**Wire realization (v0.3.0-draft.34.4).** The listing above has a normative wire-stream realization under the intra-frame container block-argument amendment (`docs/qnir_semantics.md` §2.4; `docs/qnir_calls.md` §8.2.1 admitted positions): entry-stream blocks `B1`/`B2` declare container block arguments (`rtag = 2`, subtype `ARRAY_RRB16`, `cap_bnd = 16`, `elem_bnd = 255`) for `a0`/`b0`, and the container version produced at `B0:3` is carried across `B0 -> B1 -> B2 -> B1` edges by copy-on-write registration (source instances preserved), executing `ARR_GET` at `B2:0` exactly as simulated above — `Work(E) = 94 U`, `n = 16`, outcome `SUCCESS`, with the static bound `B_hat = 106 U` under maximal-prefix pricing (draft.34.2 note). The abstract simulation remains the conformance witness of record until a wire fixture lands with the implementation task; no fixture number, root, or digest changes.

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

**Amendment note (v0.3.0-draft.34.2 — maximal-prefix `B_hat` for `C1`/`C2`; supersedes the declared bounds above for the current context).** Under the maximal-prefix definition of `docs/qnir_accounting.md` §3.4 (draft.8.3.3), the declared static bounds of `C1` and `C2` are updated from `94 U` to `106 U`: the maximizing maximal trip-bounded prefix traverses the loop body once in full and a second entry up to the rejecting latch (`ARR_GET`/`TBL_AT`, `CONST`, and `ADD` priced; the latch `JMP` excluded), which is exactly §7.5's statement that the DP's maximizing path includes the body at most twice — priced under exit-only semantics the body appeared once, in tension with §7.5. `Work(E)`, `n`, outcomes, roots, and every other declared fixture figure (`C3`–`C6`) are unchanged; the `W_budget = 100 U` declarations above are superseded for `C1`/`C2` by any budget of at least `106 U` under the amended pricing. No opcode, charge formula, encoding byte, or digest changes; QnIR remains `[PENDING]`.

**Amendment note (v0.3.0-draft.34.3 — C6 serialization alignment; supersedes the parenthetical above for the current context).** The C6 sentence stating that the serialized P2 shapes differ as "ordered sequence versus map" is superseded: both subtypes serialize as the §7.3.1 word sequence (count word plus key/value pairs), identically in both artifacts, and the roots remain equal exactly as derived above (`3874f4bb0de71f1135773da3d2f9fdf985c3f9862aa5ad6fbb689f7b9127c8d4`, empty root `dbc1b4c900ffe48d575b5da5c638040125f65db0fe3e24494b76ea986457d986`). No fixture number, root, or digest changes.

### 7.7 Acceptance Condition and Non-Discharge Register

Share 1 is **DISCHARGED** when this section is committed: the extension version pair is declared, the five-row contract is filled for both admitted subtypes, the thirteen opcodes and the fifth value tag are closed with their exact §2.6 word grammar, the five binding obligations and the concrete profile bounds/`charge(t)` formulas are fixed, and `C1`–`C6` are hand-derived with exact sequences and numbers before any implementation. The register remains open:

- **Share 2 — artifact/validator share**: **DISCHARGED at v0.3.0-draft.34**. Both implementations accept `qir-enc-3`/`qir-prof-ext-containers-1`, emit the byte-identical `C1`–`C6` fixture block (SHA-256[:16] `2c96b152f38a7d44`), and reproduce every §7.6 expectation exactly; the corpus stays untouched. The verification record is [`docs/logs/qnir/step6-1-container-artifact-share.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/logs/qnir/step6-1-container-artifact-share.md).
- **Remaining Step-6 extensions**: FUTURE — Calls, Saturation, Fork–join, and Road proofs, each with its own owning study and evidence before admission.
- **`Q1` / `Q3`**: `QUEUED` — no long-term multi-tier retention/residency contract is declared here.
- **`Q6`**: `QUEUED` — this section introduces no term include for any unregistered slug; the only term includes used are `boc-policy`, `receipt`, and `computational-consistency`, all already in `docs/qnir.md`/`docs/qnir_semantics.md`.
- **Sealing / promotion**: not claimed. Under computational-consistency, the validity claimed here is internal consistency within the declared extension boundary: §7 is additive to §1–§6, its opcodes are closed and typed, its bindings repeat the Step-6.1 study's rules verbatim in substance, and nothing in it amends a canon file, a committed vector, or a glossary entry.

---

### II.13 QnIR Calls (Excerpt) -- `docs/qnir_calls.md`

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

**Frame binding is integer-only (T111 implementation-status note).** `OP_CALL` binds each declared callee argument as an exact integer: the interpreter reads `arg_values: Vec<i128>` through `ref_int` before replacing the caller's instance context and mints them into callee ids `0..argc-1` (`src/qnir/src/interp.rs:1854–1861`). The declared `bnd` operand carries a type tag plus an `INT_POS` upper bound and has no encoding for a `TAG_CONTAINER` subtype/capacity signature, so a container handle cannot be passed through a key-9 frame; `K5`'s table `t0` is the invocation's declared static `TABLE_MBTREE16` input (§8.6), present to the callee by declaration, and only the integer key `a0` crosses the frame. This records implementation status, not a new opcode rule: no container-argument convention is admitted by §8.2 and none is claimed.

### 8.2.1 Linear container arguments (`rtag = 2`; specified v0.3.0-draft.36.4, `[PENDING]` implementation)

This subsection specifies the additive convention by which a linear container (`ARRAY_RRB16`, subtype word `1`, or `TABLE_MBTREE16`, subtype word `2`, §7) crosses an `OP_CALL`/`OP_RET` frame boundary. It is **specified but not implemented**: both artifacts still bind integers only (the T111 note above records the pre-convention status and is preserved), and the QnLang checker still rejects container parameters/returns statically. Implementation is queued as T149 (QnIR Rust+Python) and T150 (QnLang); until T149 lands, every `rtag = 2` signature below rejects as an unknown result type tag exactly like any other undeclared tag. Nothing here changes any committed byte: the convention is reachable only under `allow_ext` (`qir-enc-4`/`qir-enc-5`) key-9 decoding, and the `qir-enc-2` corpus (`84/84`, K/C/B/F27/F6) is untouched.

**Signature encoding.** A container `bnd` signature is a `bnd` word sequence whose type-tag word (rtag) is `2`. The rtag namespace is the `bnd` type-tag position only and is distinct from the value-form tag namespace: `TAG_CONTAINER = 5` (§7) names the container value form inside the §2.2 dynamic store and its P2 canonical shape `[5, subtype, cap_bnd, elem_bnd, members]`, and never appears as an rtag; the two word positions have separate decoders and are never confused. Layout is positional and closed:

| Signature | Word layout |
|---|---|
| array | `rtag=2, subtype(=1), cap_bnd, elem_bnd` |
| table | `rtag=2, subtype(=2), cap_bnd, key_bnd, val_bnd` |

Each bound field is one §2.6 `INT_POS` value encoding (`cnt` word followed by `cnt` magnitude words, minimal big-endian), exactly as the bound operand of an ordinary `bnd`. `cap_bnd` is the declared static capacity ceiling (a declared `cap_bnd > max_cap` is statically illegal, as §7 `ARR_NEW`/`TBL_NEW`); `elem_bnd` (array) and `key_bnd`/`val_bnd` (table) are the declared element/key/value upper bounds, mirroring the §7 `cap_bnd`/`elem_bnd` metadata conventions. Admitted positions, and only these (as amended at draft.36.8, the last class is new): key-9 `arg_bnds` entries, callee block-0 `arg_bnds` entries, key-9 `ret_bnds` entries, `OP_CALL` `ret_bnds` entries, and **intra-frame block-argument signatures** (`arg_bnds` on blocks `>= 0` in entry and callee streams, bound by `bind_edge_args` under `docs/qnir_semantics.md` §2.4) — each under `allow_ext` decoding (`qir-enc-4`/`qir-enc-5`). An `rtag = 2` word in any other position (core streams, `qir-enc-2`/`qir-enc-3` decoding, ordinary instruction `bnd` operands) is malformed and rejects deterministically like any other undeclared tag. `OP_RET` itself carries bare refs (§8.3) and no signature words; a returned container is checked against the key-9 `ret_bnds` signature at the frame boundary.

**Move semantics and anti-aliasing.** Container arguments **move**; they do not copy.

- At `OP_CALL`, each container argument ref resolves in the caller's instance context to its live container instance `(sid, iid)`; that instance is rebound into the callee's block-0 parameter sid (positional, `0..argc-1`, §8.2) in the callee's fresh frame, and the caller's `sid` is **invalidated** in the saved caller context held by the suspended frame. Any post-call access to a moved caller `sid` (before any rebinding definition of that sid in the caller) fails deterministically with `EXPRESSION_TOO_COMPLEX`. Passing the same container `sid` twice in one `OP_CALL` likewise fails with `EXPRESSION_TOO_COMPLEX` (second move of an already-invalidated instance).
- Inside the callee the container is an ordinary linear value: `ARR_SET`/`TBL_SET` and friends mint fresh versions by the §7 COW rule and never mutate the incoming instance in place, so callee writes cannot corrupt the caller's suspended instance.
- At `OP_RET`, a returned container moves back: its live callee instance is checked against the declared `ret_bnds` signature (subtype, capacity, element bounds) and rebound to the caller's `OP_CALL` destination sid, transferring live ownership cleanly; the callee frame's binding dies with the frame. Scalar returns keep the existing `ref_int` discipline, and `retc >= 2` tuple packing (§8.2) applies to scalar/tuple members; a container member of a multi-return tuple moves by this same rule.
- **Mismatch rejection.** A subtype, capacity, or element-bound mismatch between a moved instance's declared signature and the signature at the boundary (argument position at `OP_CALL`, return position at `OP_RET`) rejects deterministically: statically (`REJECTION_BY_GATEWAY`, malformed Intent) when the signature words themselves are illegal (unknown subtype word, `cap_bnd > max_cap`, non-`INT_POS` bound encoding), and at the binding transition (`EXPRESSION_TOO_COMPLEX`) when a runtime instance does not satisfy its declared signature.

**Amendment (v0.3.0-draft.36.7 — sole-return restriction, `key_bnd` enumeration, and block-0 agreement; supersedes the clauses replaced here for the current context).** First, container returns are restricted to **sole returns (`retc == 1`)**: the baseline sentence stating that a container member of a multi-return tuple moves by the same rule is withdrawn for the current context. Both artifacts reject any container signature in a multi-return position at `OP_RET` with `EXPRESSION_TOO_COMPLEX` (`interp.rs` OP_RET arm; `qnir_ref.py` `do_OP_RET`), because the non-consuming `FIELD` unpacking of a `TAG_TUPLE` member would alias the handle; multi-return tuples continue to carry scalar/tuple members only. Lifting this restriction requires a specified container-in-tuple representation and affine `FIELD` semantics. Second, the mismatch enumeration above is corrected to **subtype, capacity, key-bound, or element-bound mismatch**: for `TABLE_MBTREE16` signatures `[rtag=2, subtype=2, cap_bnd, key_bnd, val_bnd]`, both artifacts enforce `key_bnd` at move boundaries by checking every existing key (`any(k > key_bnd)` fails the move; `check_container_sig` in both artifacts) — an `O(len)` boundary check against the §3.2 static cost domain. Tightening that check to `O(1)` metadata, or constraining `key_bnd` statically to `2^64 - 1`, is an open cost-domain item if tighter per-instance key bounds are ever admitted. Third, the block-0 agreement rule is normative here rather than only in the implementation-status paragraph below: for a container-bearing callee, the callee block-0 `arg_bnds` MUST equal the key-9 declared `arg_bnds` exactly (count and per-position signatures — subtype words and every bound value disagreeing in any position is a static reject at the gateway, `REJECTION_BY_GATEWAY`); No charge, opcode, fixture number, or digest changes; QnIR remains `[PENDING]`.

**Intra-frame edge binding vs frame-boundary moves (v0.3.0-draft.36.8).** The two container transfers are distinct disciplines over the same governed-instance representation (`docs/qnir_containers.md` §7.3.1): at a frame boundary (`OP_CALL`/`OP_RET`) the instance **moves** — re-keyed into the other frame, signature-checked, and the source sid invalidated in the suspended context; on an intra-frame edge (`BR`/`JMP` into a container-declaring block, entry or callee stream) the instance is **registered copy-on-write** under the target argument's fresh `(target_sid, new_iid)`, validated against the target signature (subtype, capacity, key-bound, element-bound), with the source instance preserved and no invalidation. Binding a governed container to a scalar block argument, or a scalar source to a container block argument, rejects typed at the binding transition. The sole-return restriction above and the `F_max` accounting below (one live value per handle) are unchanged by this widening.

**Accounting.** Each live container handle is one static value id and counts as exactly `1` live value in the draft.36.3 peak-liveness `F_max` quantity (counting is per static id; instance identity is not separately counted). `OP_CALL`/`OP_RET` charges are unchanged (`4 + 2·argc`, `4 + 2·retc`): transferring container references posts no extra per-container work surcharge, and the compositional interior fold (`B_callee_body + charge(OP_RET)`, §8.4) is unaffected. `depth <= C_max = 8` and the `C_max · F_max = 512` memory ceiling apply exactly as before.

**Implementation status (v0.3.0-draft.36.5; supersedes the specified-but-not-implemented framing above for the current context).** The convention is implemented identically in both QnIR artifacts (T149: signature decode at the four positions, affine move with caller-sid invalidation at `OP_CALL`, checked move-back at `OP_RET`, block-0 signature agreement for container-bearing callees; `src/qnir` 84/84 tests, `qnir_ref.py` 84/84 corpus, K/C/B/F27/F6 bit-identical) and wired in QnLang (T150: gates admit scalar-element containers by move, lowering emits exact `rtag = 2` signatures; `src/qnlangc` 157/157). This is candidate code only: QnIR remains `[PENDING]` and nothing here is promoted to canon.

**Implementation status (v0.3.0-draft.36.6 — `F_max` arity term extended to all blocks; supersedes the block-0 reading above for the current context).** The draft.36.3 metric `max(peak, argc)` is superseded by `max(peak, max_b arity(b))` over **all** blocks of the callee: the static gateway refuses a callee declaring any block with `arity(b) > f_max` (`REJECTION_BY_GATEWAY`), the runtime `OP_CALL` backstop folds the same maximum into `callee_live`, and block-entry binding (`bind_edge_args`) rejects any edge binding more than `f_max` arguments, so `active_args` can never exceed the profile ceiling on any execution path. This closes the non-entry-block bypass confirmed at T176 (a callee with `argc = 1` jumping to a block of arity 65 was admitted under `f_max = 64` with 65 bound arguments) in both artifacts identically (T177; parity fixtures `t177_*`; `src/qnir` 88/88, corpus and digests unchanged). No charge, opcode, fixture number, or digest changes; QnIR remains `[PENDING]`.

**Amendment (v0.3.0-draft.36.10 — tuple boundary values; zoom rejection; supersedes the integer-only reading of the §8.2 T111 note for tuple values).** A tuple value (`TAG_TUPLE`, scalar signature `rtag = 3`) may cross a frame boundary in either direction. At `OP_CALL`, an `rtag = 3` argument signature (key-9 `arg_bnds` and callee block-0 `arg_bnds`, each under the same `allow_ext` decoding as the container positions) binds the tuple value after the intra-frame validation (`check_arg_value`: a tuple value against an `rtag = 3` signature binds; any other value form rejects `EXPRESSION_TOO_COMPLEX` at the binding transition), minted into the callee's positional block-0 parameter sid exactly as edge arguments bind at block entry; an `rtag = 1` argument keeps the legacy `ref_int` discipline byte-for-byte, and a missing declared signature keeps the legacy integer-only tolerance. At `OP_RET`, a sole `rtag = 3` return binds the tuple value at the caller's destination sid under the same validation; `retc >= 2` packs each member — scalar members `rtag = 1` bound-checked, tuple members `rtag = 3` tuple-checked — into the single canonical `TAG_TUPLE` of §8.2's P10 rule; a sole `rtag = 1` return keeps the legacy mint-or-nothing bound discipline exactly, and the sole-container-return restriction above is unchanged (container signatures in multi-return positions still reject). Zoom signatures (`rtag = 4`) and container-form scalar signatures (`rtag = 5`) decode as scalar signatures but **reject at every `OP_CALL`/`OP_RET`/block-edge boundary** with `EXPRESSION_TOO_COMPLEX`; block-argument positions have always rejected `rtag = 4` identically, and no boundary admits a zoom value in either direction. No charge, opcode, tag, word sequence, bound, token, fixture number, or digest changes: no committed vector exercises tuple frame-boundary values before this amendment (they rejected), so the `84/84` corpus, `E`, the trace root, and the K/C/B/F27/F6 verdicts are unchanged; QnIR remains `[PENDING]`. Implemented symmetrically in both artifacts (T199); QnLang emission of tuple signatures is a follow-up task.

**Amendment (v0.3.0-draft.36.11 — O(1) `key_bnd` enforcement via the sorted tail; discharges the draft.36.7 open cost-domain item).** Container pairs are strictly ascending by construction at every mutation site in both artifacts (`§7.3.1` canonical order: array append/overwrite preserves index order; table insert and batch are binary-insertion into the sorted sequence), so the maximum key of a table instance is its last pair (`pairs.last()`), and `key_bnd` enforcement at every boundary — `OP_CALL` argument moves, sole-container `OP_RET` move-backs, and intra-frame edge registration, all through the one `check_container_sig` — is the single O(1) comparison `max_key > key_bnd` (an empty table has no tail and passes). This replaces the draft.36.7 `any(k > key_bnd)` scan with a verdict-identical check: no maintained metadata field is added, `canonical_bytes` (P2) is unchanged, charges are unchanged (the check posts no opcode charge before or after), and the mismatch enumeration, sole-return restriction, and block-0 agreement rule are unchanged. The draft.36.7 sentence leaving O(1) tightening open is superseded for the current context; constraining `key_bnd` statically to `2^64 - 1` remains unnecessary because tighter declared bounds now cost O(1) to enforce.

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

**`f_max` implementation status (T111).** The validator's `calls_ok_with_limits` checks `f_max` over the **declared callee `argc`** in `--eval-cbor` (`docs/logs/qnir/t93-profile-registry-parity.md`), not a full frame-live-value analysis; the interpreter additionally keeps hardcoded runtime backstops `depth >= 8` and `argc > 64` (`src/qnir/src/interp.rs:1837–1844`). Full frame-live-value enforcement against `F_max = 64` remains an open hardening item. The declared ceiling, the `C_max · F_max = 512` memory bound, the charges, and all `K1`–`K6` figures are unchanged by this note.

**Implementation status (v0.3.0-draft.36.7 — T127/T177/T180 landed; supersedes the open-hardening phrasing above for the current context).** The draft.36.3 record's "pending T127" framing and the T111 status paragraph above are superseded: exact backward-dataflow peak liveness is implemented identically in both artifacts (T127, superseding the T123 total-count surrogate), the arity term covers every block (T177, draft.36.6), and callee interiors fold inside the compositional DP per traversal (T180). Nested calls are admitted exactly under the acyclic rule already governing §8.2: `OP_CALL` inside callee `i` may target only `callee_id > i` (`K6a`), exercised by fixture K2's callee-to-callee call; the sentence above naming only entry `OP_CALL` and callee `OP_RET` as new control surfaces is clarified accordingly — the new control surfaces are `OP_CALL` at any admitted site (entry or inside a callee) and `OP_RET` in any callee. No charge, opcode, fixture number, or digest changes; QnIR remains `[PENDING]`.

### 8.4 Compositional `B_hat`, Sub-Budget Conservation, Failure and Token Rules

The profile `qir-prof-ext-calls-1` declares **`gateway = 20 U`, `trip_ceiling = 1`, `S_max = 4096`, `C_max = 8`, `F_max = 64` (so `C_max · F_max = 512`), `max_cap = 65536`, and `max_batch = 64`**. Core opcodes keep `4 U`; container opcodes keep their `qir-prof-ext-containers-1` charges under §7.5. The two new charges are **site-stable and positive**:

- `charge(OP_CALL) = 4 + 2 · argc` U
- `charge(OP_RET) = 4 + 2 · retc` U

**Compositional `B_hat`.** Compute `bhat(callee_id)` once per callee in reverse topological order of the key-9 DAG; each callee's own trip-ceiling DP must satisfy `dp_states(callee) <= S_max` and its state product `|B_callee| · Π_i(ceil_i + 1) <= S_max`. At each `OP_CALL` site in a caller, fold the callee's worst-case interior bound `B_callee_body` as one site-stable charge; the caller's DP therefore needs one state per call site rather than one copy of the callee's CFG per site. Under the Axiom 13 alignment with the §3.3 sub-budget paragraph below, the folded site-stable charge is **`B_callee_body + charge(OP_RET)`** — exactly the amount the escrow must cover before any effect posts, and the value folded at every `K1`–`K5` site — with `B_callee_body` **standardized to exclude `charge(OP_RET)`** in both §8.4 and §8.6: `4 + 6 = 10 U` in `K1`, and `40 + 6 = 46 U` in `K3` (the earlier `46 + 6 = 52 U` double-counted `OP_RET`; `B_hat(K3) = 356 U` is unchanged, since the formula already folded `8 + 46 U` per call site). `charge(OP_RET)` is not lost or billed twice: it is posted by the executing `OP_RET` out of that covered sub-budget, and any residue is refunded at settlement. The total DP stays `<= S_max` even when `m >= 5`: inline state product is `4m · 2^(2m)` and refuses at `m = 5` (20,480 > 4096), while compositional states are `Σ dp_states(callee) + #call_sites + caller_states` — 22 states at `m = 6` in the recorded study. `B_hat(P) = B_cfg(P) >= B_sem(P)` and `S_max` are otherwise unchanged; a `None` bound still refuses with `EXPRESSION_TOO_COMPLEX`. **Accounting convention clarification (v0.3.0-draft.36.7).** The `+ #call_sites` term in the compositional state sum above counts one caller-side DP state per emitted call site in the recorded study template (`22` states at `m = 6`); the canonical K3 derivation in §8.6 counts DP states only (`caller + callee DP states 1 + 16 = 17 <= 4096`), without a separate per-site state term, because each call site's folded charge is already priced in the caller's DP block charges. Both accountings admit the same fixtures; `17` is the canonical K3 figure and the `#call_sites` term is the study-template convention, not an additional admission requirement.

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

Declared `W_budget=400`. The callee's worst-case interior bound is `B_callee_body = 16 + 16 + 8 = 40 U` with `dp_states(C0) = 16` — **excluding** `charge(OP_RET) = 6 U`, per the standardized definition of §8.4, so the folded site-stable charge is `40 + 6 = 46 U` (`8 + 46 U` per call site). Inline state product `24 · 2^12 = 98,304 > 4096` → **refused**; compositional `B_hat(K3) = 20 + 4 + 4 + 6·(8 + 46) + 4 = 356 U` with caller + callee DP states `1 + 16 = 17 <= 4096` → **admitted**. On the fast non-looping runtime path (`8 + 8 + 8 + 6 = 30 U` per call), `Work(E) = 20 + 8 + 6·(8 + 30) + 4 = 260 U`, `n = 2 + 6·(1 + 7) + 1 = 51`, outcome `SUCCESS`. Ledger `reserved=356, charged=260, refunded=96` (`356 = 260 + 96`), using `charge(OP_CALL) = 4 + 2·2 = 8 U` and `charge(OP_RET) = 4 + 2·1 = 6 U` exactly. The first inline refusal remains `m = 5`.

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
- **Linear container convention (§8.2.1)**: SPECIFIED at v0.3.0-draft.36.4 (`rtag = 2` signatures, move semantics, unchanged accounting); implementation **QUEUED** — T149 (QnIR Rust+Python) then T150 (QnLang). Until T149 lands, both artifacts keep the integer-only frame binding of the T111 note, and every `rtag = 2` signature rejects as an unknown result type tag.
- **Linear container convention (§8.2.1)**: IMPLEMENTED in candidate code at v0.3.0-draft.36.5 — T149 (QnIR Rust+Python, `84/84` + `84/84`, corpus/digests bit-identical) and T150 (QnLang, `157/157`). The QUEUED bullet above is preserved as history and superseded for the current context; promotion remains `[PENDING]`.
- **Non-entry block arity (`F_max`)**: CLOSED at v0.3.0-draft.36.6 — T177 enforces `max_b arity(b) <= f_max` at the static gateway, the `OP_CALL` backstop (via `callee_live`), and block-entry binding in both artifacts; the T176 arity-65 bypass probe now rejects `REJECTION_BY_GATEWAY` identically in Rust and Python.
- **Intra-frame container edge transfer (§8.2.1)**: SPECIFIED at v0.3.0-draft.36.8 (`rtag = 2` admitted on intra-frame block arguments in entry and callee streams; copy-on-write edge registration preserving the source, distinct from frame-boundary move invalidation); implementation **QUEUED** — both artifacts currently bind only scalar edge arguments (a governed source into a scalar argument still passes as opaque `0` until the queued fix lands it as a typed rejection).
- **Intra-frame container edge transfer (§8.2.1)**: IMPLEMENTED in candidate code at v0.3.0-draft.36.9 — T188 (QnIR Rust+Python parity; wire C1 `SUCCESS` with `Work(E) = 94 U`, `B_hat = 106 U`). The QUEUED bullet above is preserved as history and superseded for the current context: decode admits `rtag = 2` on intra-frame block arguments, edge binding registers the governed instance copy-on-write, and a governed source into a scalar block argument rejects typed. Promotion remains `[PENDING]`.
- **Tuple boundary values (§8.2.1)**: IMPLEMENTED in candidate code at v0.3.0-draft.36.10 — T199 (QnIR Rust+Python parity: `rtag = 3` tuple arguments and sole/packed tuple returns bind and unpack; `rtag = 4` zoom boundaries and mismatched tuple signatures reject identically `EXPRESSION_TOO_COMPLEX`; corpus and digests unchanged). Promotion remains `[PENDING]`.
- **`key_bnd` O(1) enforcement (§8.2.1)**: IMPLEMENTED in candidate code at v0.3.0-draft.36.11 — T202 (QnIR Rust+Python parity: tail falsifier [5,200] vs 128 rejects, [5,100] passes, empty vs 0 passes; corpus and digests unchanged), discharging the draft.36.7 open cost-domain item. Promotion remains `[PENDING]`.
- **Remaining Step-6 extensions**: FUTURE — Saturation, Fork–join, and Road proofs, each with its own evidence.
- **`Q1` / `Q3`**: `QUEUED` — long-term multi-tier retention/residency remains deferred.
- **`Q6`**: `QUEUED` — this section introduces no term include for any unregistered slug; the only term includes used are `boc-policy`, `receipt`, and `computational-consistency`, all already in `docs/qnir.md`/`docs/qnir_semantics.md`.
- **Sealing / promotion**: not claimed. Under computational-consistency, the validity claimed here is internal consistency within the declared extension boundary: §8 is additive to §1–§7, its call graph is statically acyclic and depth-bounded, its sub-budgets inherit §3.3 exactly, and nothing in it amends a canon file, a committed vector, or a glossary entry.

---

### II.14 QnIR Bootstrap (Excerpt) -- `docs/qnir_bootstrap.md`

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

All five use §2.6's uniform trailing `ext` word. `ref` is one word, `bnd` is the canonical `INT_POS` bound sequence (type-tag word, count word, magnitude words), and `tag`, `ext` are one word each. Operand values are exact integers carried over a `w`-bit transport; **`bnd(w)` directly encodes the bit-width** `w ∈ {8, 16, 32, 64}` as decoded by `dec_bnd()` (`src/qnir/src/interp.rs:226–233`, read at the bitwise operand site `interp.rs:480`), not a value-magnitude bound in `1..=2^w-1`. Every operand value `val` satisfies `0 <= val <= 2^w - 1`; for `BSHL`/`BSHR` the shift amount satisfies `0 <= s < w`. The closed width set is re-checked at dispatch (`interp.rs:1891`), matching the `w = 128` refusal of `B6b`.

| Tag | Opcode | §2.6 64-bit word sequence | Result |
|---:|---|---|---|
| `32` | `BAND` | `32, ref(a), ref(b), bnd(w), ext` | bitwise AND of `a`, `b`, masked to `w` bits |
| `33` | `BOR` | `33, ref(a), ref(b), bnd(w), ext` | bitwise OR of `a`, `b`, masked to `w` bits |
| `34` | `BXOR` | `34, ref(a), ref(b), bnd(w), ext` | bitwise XOR of `a`, `b`, masked to `w` bits |
| `35` | `BSHL` | `35, ref(a), ref(s), bnd(w), ext` | `(a << s) & (2^w - 1)` |
| `36` | `BSHR` | `36, ref(a), ref(s), bnd(w), ext` | logical `a >> s` over `w` bits |

**Pre-dispatch rejection.** Before any effect posts, the validator checks (a) the decoded `bnd(w)` is in the closed width set `{8, 16, 32, 64}` — `bnd(w)` *is* the width, not a bound confined to `1..=2^w-1` — and (b) for `BAND`/`BOR`/`BXOR`, both operand values satisfy `0 <= val <= 2^w - 1`; for `BSHL`/`BSHR`, the shift amount satisfies `0 <= s < w` and the shifted operand satisfies `0 <= a <= 2^w - 1`. A negative operand, an operand outside `0..=2^w-1`, `s >= w`, or a width outside the closed set births `EXPRESSION_TOO_COMPLEX` fatally at that transition (§2.5); the rejecting transition is counted in `n` but posts **`0 U`** (§3.1), no value instance is bound, and no existing instruction or golden byte is re-versioned. No new token is born. The four choices of `w` are the **closed** width set: `w` outside that set is a static illegality at encode time where encoding is validated, and is re-checked as a typed fatal at dispatch (`interp.rs:1891`), never a runtime branch outside the four widths.

### 9.3 `Q_HASH` (Tag `37`)

| Tag | Opcode | §2.6 64-bit word sequence | Result |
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

**Composition with `qir-enc-4` key-9 callees (T111).** When an Intent carries the §8.2 `callees` table, `dp_states(callee)` for each callee is that callee's own **SCC-additive state sum** `Σ_j |SCC_j(callee)| · Π_{e ∈ SCC_j(callee)} (ceil_e + 1)`, not a single global product. Composition is additive over callees, call sites, and the caller's SCC states under **`Σ dp_states(callee) + #call_sites + caller_scc_states <= S_max`**: each callee is folded at its call sites without inlining its CFG, preserving §8.4's compositional shape and the `None → EXPRESSION_TOO_COMPLEX` refusal. **Open Step-6.3 hardening item:** a formal soundness proof of the SCC-additive surrogate and explicit gating of irreducible multi-entry SCCs are not yet discharged — the 51/51 parity evidence of this section and §9.7 is measurement evidence, not a proof, and no such proof or gating is claimed here. No opcode, charge, fixture number, or digest changes.

**Amendment (v0.3.0-draft.37.2 — T124 gate claimed; supersedes the open-item wording above for the current context).** The paragraph above is preserved verbatim; its gating clause is superseded: explicit gating of irreducible multi-entry SCCs **is claimed and implemented** — both DPs refuse any stream whose condensation contains a cyclic SCC with more than one distinct entry block, or a residual cycle after removing the declared dominator back-edges, before any DP table is allocated (Rust `has_irreducible_cyclic_scc` in `bhat.rs`; Python `_has_irreducible_cyclic_scc` in `qnir_ref.py`; parity fixtures `t124_*`). The formal soundness proof of the SCC-additive surrogate remains an open Step-6.3 hardening item; the parity evidence is measurement, not a proof. Under the maximal-prefix amendment of `docs/qnir_accounting.md` §3.4 (draft.8.3.3), the per-component DP prices pruned-edge prefixes identically, and `B_hat_scc(P) == B_hat_global(P)` is preserved on every admissible graph. No opcode, charge, fixture number, or digest changes.

### 9.5 Static Cost Domain (`qir-prof-ext-bootstrap-1`)

The profile declares: `gateway = 20 U`, `trip_ceiling = 1`, `S_max = 4096`, `C_max = 8`, `F_max = 64`, `max_cap = 65536`, `max_batch = 64`, and `max_hash_bytes = 65536`. Core opcodes keep their §3.2 `4 U` class; container opcodes keep their `qir-prof-ext-containers-1` charges; call opcodes keep their `qir-prof-ext-calls-1` charges. The new charges are site-stable, positive, and functions of declared data only:

- **Tags `32`–`36` (bitwise): `4 U` each.** This preserves the core minimum positive base of `docs/qnir_accounting.md` §3.2 while replacing a measured `388`–`418 U` + `24,576 B` arithmetic emulation with a `64 B` (or `72 B` for an immediate-shift candidate) native form — a ~100× work reduction on the recorded host. No operand value or runtime width enters the charge; the declared `w` selects admissibility, not price.
- **Tag `37` (`Q_HASH`): `160 + 130 * ceil(b_bnd / 64)` U.** Calibrated under F14 from the Step-6.3a measurements (`182/329/448/717/1211/2210 U` at `b_bnd = 32/64/128/256/512/1024`, fit intercept `160.3 U`, slope `129.2 U` per 64-byte block). The argument is the **declared** `b_bnd`, never the runtime byte length; a flat `4 U` hash charge is prohibited as under-billing. The digest's emitted identity is `sha-256:<hex>`.

**Anchor sensitivity (T111).** The declared charge is anchor-dependent: the Step-6.3a study measured `1 U = 2.05 ns` under the median-4U anchor versus `0.463 ns/U` under the fastest-op (`MUL`) anchor, a `2.05 / 0.463 ≈ 4.43×` ratio, so a profile publishing the latter anchor must re-price the hash class rather than reuse the median-anchor coefficients. This is single-host evidence and does **not** resolve portability: `P_gap` remains `UNRESOLVED` until a required target profile set `R` is declared with single-host-independent evidence (§9.5–§9.7). No declared number in this profile changes.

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

**Clarification (v0.3.0-draft.37.3).** `B2a`–`B2c` are abstract 3-instruction simulations, not wire streams: neither artifact's fixture definition contains a trailing `HALT`, and the bound prices the rejecting shift/bit operation itself as the terminal charge (`bootstrap.rs` derives `32 = GATEWAY + 2*4 + 4`; `--fixture B` reproduces `B_hat=32, Work(E)=28, n=3` identically in Rust and Python). They are thereby distinguished from sibling fixtures whose static success path ends in a priced `HALT` (for example `B1`, `B3`, and `B3b`, whose `B_hat = 318` includes it): had a `HALT` been appended and priced here, the bound would read `36 U` with `refunded=8`. No fixture number or digest changes.

**`B3` — `Q_HASH` on canonical `INT_POS 5`, plus exceedance `B3b`.**

```
B3  B0:0 CONST imm=5, bnd INT_POS<=2^64-1 -> v0
    B0:1 Q_HASH v0, b_bnd=64, ext -> v1
    B0:2 HALT
B3b B0:0 CONST imm=5, bnd INT_POS<=2^64-1 -> v0
    B0:1 Q_HASH v0, b_bnd=16, ext -> REJECT (24 bytes > 16)
    B0:2 HALT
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

---
## Part III -- Condensed Delta Evidence (T172–T214)

One row per sealed task (SHA from the CONTEXT_BOOT seal list; outcome from the receipt title). Flagship receipts are excerpted verbatim below the table (front matter stripped, includes rendered); all receipts remain sealed in the repository at the cited paths.

- **T172** (`e3d0656`):  — `None`
- **T173** (`48cdb62`):  — `None`
- **T174** (`6e9e9b7`):  — `None`
- **T175** (`fa4ea83`):  — `None`
- **T176** (`???????`):  — `None`
- **T177** (`43e6c78`): QnIR T177 max block arity F_max enforcement — `docs/logs/qnir/t177-max-block-arity-fmax.md`
- **T178** (`1abb698`):  — `None`
- **T179** (`8d89c36`): QnIR T179 maximal-prefix B_hat DP — `docs/logs/qnir/t179-maximal-prefix-bhat.md`
- **T180** (`f8989a8`): QnIR T180 in-DP OP_CALL interior folding — `docs/logs/qnir/t180-in-dp-call-folding.md`
- **T181** (`404750e`): QnLang T181 in-DP OP_CALL folding and maximal-prefix alignment in lower.rs — `docs/logs/qnlang/t181-in-dp-folding.md`
- **T182** (`ab0b2b6`): QnLang T182 Gate 14 alignment and affine container hardening in gates.rs — `docs/logs/qnlang/t182-gate14-affine.md`
- **T183** (`921d568`):  — `None`
- **T184** (`465f879`):  — `None`
- **T185** (`af84e33`):  — `None`
- **T186** (`d0718d1`):  — `None`
- **T187** (`1b010e4`): QnIR T187 intra-frame container edge-transfer specification — `docs/logs/qnir/t187-edge-container-spec.md`
- **T188** (`b26b274`): QnIR T188 intra-frame container edge-transfer implementation — `docs/logs/qnir/t188-edge-container-impl.md`
- **T189** (`???????`):  — `None`
- **T190** (`a8cae35`): QnIR T190 Python empty-refs fall-through, calls §8.7 status sync, and qnlangc Q3 parity check — `docs/logs/qnir/t190-empty-refs-and-status.md`
- **T191** (`7b0a561`): QnLang T191 intra-frame block-argument container signatures (rtag = 2) — `docs/logs/qnlang/t191-block-arg-containers.md`
- **T192** (`63db594`): QnLang T192 exact per-callee F_max peak-liveness parity in lower.rs — `docs/logs/qnlang/t192-fmax-peak-parity.md`
- **T193** (`3761a50`): QnLang T193 Stage-2 seed fail-closed hardening (sentinel + overflow) — `docs/logs/qnlang/t193-stage2-fail-closed.md`
- **T194** (`???????`): QnLang T194 EBNF stub repair and per-variant match namespaces — `docs/logs/qnlang/t194-stubs-and-match-ns.md`
- **T195** (`f783d9a`): QnLang T195 structured control (Q(2:if) lazy branch, Q(match) block arms and scalar cases) — `docs/logs/qnlang/t195-if-match-control.md`
- **T196** (`6f6a301`): QnLang T196 Two-Layer Duration Contract promotion — `docs/logs/qnlang/t196-two-layer-duration-contract.md`
- **T197** (`5bba374`): QnIR T197 OP_TUPLE / non-int trace-render parity (A4, Rust out=none) — `docs/logs/qnir/t197-tuple-trace-render-parity.md`
- **T198** (`b0ccc01`): QnLang T198 Q(break) loop early-exit and modules/exposer If/Break descent — `docs/logs/qnlang/t198-break-and-module-if.md`
- **T199** (`90e27e8`): QnIR T199 OP_CALL/OP_RET tuple boundary parity and Python sid-0 trace guard — `docs/logs/qnir/t199-call-tuple-parity.md`
- **T200** (`631b6e5`): QnLang T200 tuple boundary signatures (rtag=3 at OP_CALL/OP_RET) — `docs/logs/qnlang/t200-tuple-call-sigs.md`
- **T201** (`812bf82`): QnLang T201 dedicated portal sync (index.md v1.14.6) — `docs/logs/qnlang/t201-portal-sync.md`
- **T202** (`6cf6dfc`): QnIR T202 O(1) key_bnd tail check (sorted-pairs maximum) — `docs/logs/qnir/t202-keybnd-tail-check.md`
- **T203** (`db29a60`): QnLang T203 --check lowering parity and stage2 trace de-normalization — `docs/logs/qnlang/t203-check-parity-and-cleanup.md`
- **T204** (`47ce091`): QnLang T204 pipeline emit_program sentinel E2E coverage and A3 reachability — `docs/logs/qnlang/t204-pipeline-sentinel-e2e.md`
- **T205** (`48d4663`): QnLang T205 parse_all short-stream padding and via-stream sentinel parity — `docs/logs/qnlang/t205-parse-all-pad.md`
- **T206** (`8d8b79e`): QnLang T206 incomplete-bind fail-closed guards in pipeline and dynemit — `docs/logs/qnlang/t206-incomplete-bind-guards.md`
- **T207** (`bf416b2`): QnLang T207 Q(bypass) contraction coverage and doc alignment — `docs/logs/qnlang/t207-q-bypass-coverage.md`
- **T208** (`2645b45`): QnLang T208 may_emit bool lowering, value-position Q(drop) rejection, affine effective-name fix — `docs/logs/qnlang/t208-mayemit-drop-soundness.md`
- **T209** (`b76de49`): QnLang T209 AST-accurate Gate-8/11/13 enforcement in gates.rs — `docs/logs/qnlang/t209-gate13-ast.md`
- **T210** (`3cc482f`): QnLang T210 verbose deterministic telemetry, observation walls, and C1/C2 sub-shards — `docs/logs/qnlang/t210-verbose-telemetry-and-shards.md`
- **T211** (`6078c9f`): QnLang T211 per-exit LoopExit affine reconciliation — `docs/logs/qnlang/t211-loop-exit-affine.md`
- **T212** (`3a6c5bf`): QnLang T212 three-digit literal lane, overflow sentinel, and lv decode fix — `docs/logs/qnlang/t212-three-digit-and-ovf-sentinel.md`
- **T213** (`5410d81`): QnLang T213 dynemit wide-literal closure (harness word_len root cause) — `docs/logs/qnlang/t213-dynemit-wide-lit-len.md`
- **T214** (`9deae2a`): QnLang T214 full portal and root README sync at sealed T213 baseline — `docs/logs/qnlang/t214-full-docs-and-readme-sync.md`

### III.188 T188 flagship excerpt -- `docs/logs/qnir/t188-edge-container-impl.md`


# T188 — Intra-frame container block-edge transfer (implementation)

- Date: 2026-12-13.
- Baseline: `1b010e4ab3d752721e3eb244ffe62417e1540ace` (`main == origin/main`, clean; T187 sealed — committed and pushed at this task's pre-check, T187 having been left uncommitted for review).
- Scope (Tier-1 / F19 QnIR-only): `src/qnir/src/interp.rs`, `src/qnir/src/insn.rs`, `src/qnir-py/qnir_ref.py`, `src/qnir/tests/t188_edge_container_parity.rs`, `src/qnir/tests/fixtures/t188_*.cbor.b64` (9 fixtures), this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md` (≤ 40 lines). No `src/qnlangc*`, no `docs/qnir*.md` edits (spec frozen at T187), no glossary.
- Pre-read (linchpin lineage): receipts `t115` (edge binding), `t118` (multiblock callee), `t121` (frame indexing), `t148`/`t149` (boundary moves), `t177` (bind backstop), `t179`/`t180` (maximal-prefix DP + in-DP folding), `t187` (this feature's specification), the Candidate-1 read-only preflight and targeted check (bind/P2/T166/F_max/run_c1), `docs/chronosa.md` v0.3.1 (differential-oracle parity: both references change together; corpus unchanged because no committed program declares a container block argument).

## Finding closed

[... excerpt truncated in this dossier; full receipt at the cited path ...]

### III.193 T193 flagship excerpt -- `docs/logs/qnlang/t193-stage2-fail-closed.md`


# T193 — Stage-2 Seed Fail-Closed Hardening

- Date: 2026-12-14.
- Baseline: `63db594efe4c2d9f3cb77caa50067157ea08727a` (`main == origin/main`, clean; T192 sealed).
- Scope (Tier-1 / F19 QnLang-only): `src/qnlangc-stage1/{parser,dynemit,pipeline}.qnl`, `src/qnlangc/tests/{stage1_parser,stage1_emit,stage2_dynemit,stage2_pipeline_seed}.rs`, fixture `Q(use)` pin lines (13 files), `docs/qnlang.md` (draft.16), `docs/logs/OPENCODE_RUNBOOK.md` (§4 dynemit row), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc/src/*` (compiler unchanged — seeds are programs it compiles), `src/qnlangc-stage1/{types,lexer,cbor,emit,driver_test}.qnl` contents, `src/qnir*`, other specs, glossary. Zero new glossary slugs or `term.html` tags (qnlang bijection 50/50 preserved). **Stopped before commit for review** (per task terms).
- Pre-read (linchpin lineage): `t128`/`t134`/`t145` (parser increments and the ninv silent-clear origin), `t155` (two-bind emission), `t158` (pipeline stages + bind_b dead-bit finding), `t162`/`t168`/`t169` (dynemit pad-44/52/64 evolution), `t165` (coverage/cap discipline), `qnlang.md` §7.2 boundary paragraph; full reads of `types/parser/dynemit/pipeline.qnl` relevant regions and the four test harnesses. (T170 has no receipt file — docs-sync sealed as `b175d52`; evidence is the draft.12 record itself.)

[... excerpt truncated in this dossier; full receipt at the cited path ...]

### III.195 T195 flagship excerpt -- `docs/logs/qnlang/t195-if-match-control.md`


# T195 — Structured control: `Q(2:if)`, `Q(match)` block/scalar arms

- Date: 2026-12-14.
- Baseline: `5bba37407ca7cda1b596f173beef4f4fc6fcb6d7` (`main == origin/main`, clean; T197 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc/src/{ast,parser,gates,lower}.rs`, new `src/qnlangc/tests/t195_if_match_control.rs`, `docs/qnlang.md` (draft.18), `docs/logs/OPENCODE_RUNBOOK.md` (§4 row recalibration), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc-stage1/*` (disk-only LF normalization of lexer/parser/emit during the final gate, types.qnl kept CRLF, restored afterwards), `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary. Zero new glossary slugs or term includes (qnlang bijection 50/50 preserved). **Stopped uncommitted for review.** `Q(break)` is queued as **T198**, not admitted here.
[... excerpt truncated in this dossier; full receipt at the cited path ...]

### III.196 T196 flagship excerpt -- `docs/logs/qnlang/t196-two-layer-duration-contract.md`


# T196 — Two-Layer Duration Contract (docs-only promotion)

- Date: 2026-12-14.
- Baseline: `87a51220b8cd2e0bf8d10efba5a5a2a6103f44e4` (`main == origin/main`, clean; T194 sealed at `62180d5`, roadmap+boot commit `87a5122` on top).
- Scope (Tier-1 / F19): `docs/simemp.md` (1.4.4 -> 1.5.0), `docs/boc.md` (0.4.5 -> 0.4.6, version sync only), `docs/dcc_profile.md` (`v0.1.0-draft.7` -> `v0.1.0-draft.8`), `docs/qphy.md` (1.1.3 -> 1.1.4), `docs/logs/boc-u-guided-discovery-roadmap.md`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/*`, `docs/qnlang.md`, `docs/qnPrimitive.md`, `docs/qnir*`, `docs/qlog.md`, `docs/qm*.md`, `docs/index.md`, `docs/navigation.yml`, `docs/abstractionLayers.md`, `docs/AiReviews/*`, `docs/_data/glossary*`. Zero new glossary slugs, zero new `` tags. **Stopped before commit for review.**
- Pre-read (read-only D(Task) preflight, completed before any edit): SIMEMP §1/§2.2/§4.1/§4.3/§4.4/§5.3/§7 and all eight version records; BOC §2.3/§7.2/§9.10/§14 and all revision records; the whole of `docs/dcc_profile.md`; Qphy §4.1-§4.3/§5.1/§6.2/§7.1; QnPrimitive §1.15/§1.16/§5.9; QnLang §2.3 unit grammar, §6.2 Gate 9, §7.1; `src/qnlangc/src/dcc.rs`, `src/qnir/src/bhat.rs`, `src/qnir-py/qnir_ref.py`, `src/qnlangc/src/gates.rs` (telemetry mirroring and unit-string equality). Both log indexes for task-ID collisions.

[... excerpt truncated in this dossier; full receipt at the cited path ...]

### III.199 T199 flagship excerpt -- `docs/logs/qnir/t199-call-tuple-parity.md`


# T199 — OP_CALL/OP_RET tuple boundary parity (Option A)

- Date: 2026-12-14.
- Baseline: `b0ccc010affae4cd5da283d0a3d2fb5d2fb43038` (`main == origin/main`, clean; T198 sealed).
- Scope (Tier-1 / F19 strict): `docs/qnir_calls.md` (draft.36.10), `src/qnir/src/interp.rs`, `src/qnir-py/qnir_ref.py`, new `src/qnir/tests/t199_call_tuple_and_sid0.rs`, new `src/qnir/tests/fixtures/t199_*.cbor.b64` (9 fixtures), this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc*` (read-only stage2 sanity runs only), `docs/qnlang*`, `docs/qnir_goldens.md`, `docs/index.md`, glossary. **Stopped uncommitted for review.**
- Pre-read: `docs/qnir_calls.md` §8.2/§8.2.1/§8.7; Rust `dec_bound_sig`/`check_arg_value`/`Exec::Call`/`Exec::Ret`/`Transfer::Ret`; Python mirrors (`dec_bound_sig`, `do_OP_CALL`, `do_OP_RET`, step-loop ret handling, `_out_summary`); qnlangc call-site sig emission (read-only, follow-up T200).

## Design

[... excerpt truncated in this dossier; full receipt at the cited path ...]

### III.202 T202 flagship excerpt -- `docs/logs/qnir/t202-keybnd-tail-check.md`


# T202 — O(1) `key_bnd` tail check

- Date: 2026-12-15.
- Baseline: `812bf82cdaf20ef767442a48fa55334bf7b08b0e` (`main == origin/main`, clean; T201 sealed).
- Scope (Tier-1 / F19 strict): `src/qnir/src/interp.rs` (one line), `src/qnir-py/qnir_ref.py` (one line), new `src/qnir/tests/t202_keybnd_o1.rs`, new `src/qnir/tests/fixtures/t202_*.cbor.b64` (3 fixtures), `docs/qnir_calls.md` (draft.36.11), this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc*`, `docs/qnlang*`, `docs/qnir_containers.md`, `docs/qnir_goldens.md`, `docs/index.md`, glossary. **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): draft.36.7 amendment text (the open item), AiReview v0.8 Q-4 (lines 187–191: constrain statically to `2^64-1` **or** specify an O(1) metadata mechanism), receipts t148 (convention specified), t149 (boundary moves implemented; `key_bnd` checked by scan), t188 (intra-frame edges through the same check; residual recorded), T184 docs-reconcile commit `465f879` (no standalone receipt exists), `containers.rs`/`Container` (Rust+Python) mutators, `canonical_bytes`, and every `check_container_sig` call site.

## Design (Option 1 from preflight; Options 2a/2b rejected there)

[... excerpt truncated in this dossier; full receipt at the cited path ...]

### III.206 T206 flagship excerpt -- `docs/logs/qnlang/t206-incomplete-bind-guards.md`


# T206 — incomplete-bind fail-closed guards (`pipeline.qnl`, `dynemit.qnl`)

- Date: 2026-12-15.
- Baseline: `48d4663a2867a78230b62c59650e11bdd7227224` (`main == origin/main`, clean; T205 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc-stage1/pipeline.qnl` and `src/qnlangc-stage1/dynemit.qnl` (guards + safe-word select; both LF, pins re-harvested), `src/qnlangc/tests/stage2_pipeline_seed.rs` (two additive tests, `B_hat` comment refresh, one superseded residual comment), `src/qnlangc/tests/stage2_dynemit.rs` (`PIN_PIPELINE_LF`, `dp_cap` comment refresh, one additive test), `docs/qnlang.md` (draft.24), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`, and `docs/logs/OPENCODE_RUNBOOK.md` (the `300s` hard ceiling and §4.1 shard protocol, added by explicit instruction). Forbidden untouched: `src/qnlangc/src/*`, `src/qnlangc-stage1/{types,lexer,parser,emit,cbor,driver_test}.qnl` (disk-only LF normalization of lexer/parser/emit during the gate, `types.qnl` kept CRLF, restored afterwards), `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary. Zero new glossary slugs or `term.html` includes (qnlang 50/50 preserved). **Stopped uncommitted for review.**
[... excerpt truncated in this dossier; full receipt at the cited path ...]

### III.209 T209 flagship excerpt -- `docs/logs/qnlang/t209-gate13-ast.md`


# T209 — AST-accurate Gate-8/11/13 enforcement (`gates.rs`)

- Date: 2026-12-15.
- Baseline: `2645b45ba2fd53268b757b209cdf6f2d5b7723b6` (`main == origin/main`, clean; T208 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc/src/gates.rs` only in `src/`, plus `src/qnlangc/tests/t209_gate13_ast.rs` (new Shard-B suite, 5 tests), `docs/qnlang.md` (draft.27), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc/src/{parser,ast,lower,modules,exposer,main}.rs`, `src/qnlangc-stage1/*` (disk-only LF normalization of lexer/parser/emit during the gate, `types.qnl` kept CRLF, restored afterwards), `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary, and `docs/logs/OPENCODE_RUNBOOK.md` (see the C-shard timing note below). Zero new glossary slugs or `term.html` includes (qnlang 54/50 preserved). **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): T209 read-only `D(Task)` preflight (complete `source.contains` inventory, Facts collection paths, Gate-13/falsify/emit interactions, existing-test impact scan); T208 receipt residuals queueing this task.

## Root cause (source-verified inventory)

Four raw-text scans existed in `gates.rs`; three were authorization/genesis predicates a string literal could satisfy or trigger, and one is a deliberate lexical gate:

[... excerpt truncated in this dossier; full receipt at the cited path ...]

### III.210 T210 flagship excerpt -- `docs/logs/qnlang/t210-verbose-telemetry-and-shards.md`


# T210 — `--verbose` telemetry, observation walls, and balanced C1/C2 sub-shards

- Date: 2026-12-15.
- Baseline: `b76de49d865a0ea462025a4ad604a14eb90be4f5` (`main == origin/main`, clean; T209 sealed).
[... excerpt truncated in this dossier; full receipt at the cited path ...]

### III.211 T211 flagship excerpt -- `docs/logs/qnlang/t211-loop-exit-affine.md`


# T211 — per-exit LoopExit affine reconciliation (`gates.rs`)

- Date: 2026-12-15.
- Baseline: `3cc482fbb01c5dddeb7435b03c309f72dc392b64` (`main == origin/main`, clean; T210 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc/src/gates.rs` only in `src/`, `src/qnlangc/tests/t211_loop_exit_affine.rs` (new Shard-B suite, 8 tests), `src/qnlangc/tests/t198_break_and_module_if.rs` (the one v1-ban expectation flipped to the admitted per-exit shape, executed), `docs/qnlang.md` (draft.29), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc/src/{parser,ast,lower,modules,exposer,main,dcc}.rs`, `src/qnlangc-stage1/*` (disk-only LF normalization of lexer/parser/emit during the gate, `types.qnl` kept CRLF, restored afterwards), `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary. Zero new glossary slugs or `term.html` includes (qnlang 54/50 preserved). **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): D(T211) three-track preflight (Track Z selected: gates-only, envelope-neutral); T198 receipt/affine-v1 deferral.

## Design

- **Break events:** the walk `Break` arm now records a synthetic `break-event` call (mirroring the `wallclock` synthetics) only on the admitted path (innermost loop, not fold/split, `trip_ceiling > 1`), attributed by the call's recorded `CtxFrame` path to its innermost loop.
[... excerpt truncated in this dossier; full receipt at the cited path ...]

### III.212 T212 flagship excerpt -- `docs/logs/qnlang/t212-three-digit-and-ovf-sentinel.md`


# T212 — three-digit literal lane, overflow sentinel, `lv` decode fix

- Date: 2026-12-15.
- Baseline: `6078c9f0bbe1894719af48d8eed6b732dab9c5d7` (`main == origin/main`, clean; T211 sealed).
- Scope (Tier-1 / F19 strict, Option-A amendment approved after probes): `src/qnlangc-stage1/parser.qnl` (accumulator overflow guard), `emit.qnl`/`pipeline.qnl`/`dynemit.qnl` (`lv` decode lanes only, plus pipeline pin lines), the 13 fixture `Q(use)` pin lines (`stage1_parser.qnl` + 12 `stage1_emit*.qnl`, CRLF preserved), `stage1_parser.rs`/`stage1_emit.rs`/`stage2_pipeline_seed.rs`/`stage2_dynemit.rs` (pins, measured `B_hat` recalibrations, new tests), `docs/qnlang.md` (draft.30), `docs/logs/OPENCODE_RUNBOOK.md` (§4.1 fn lists for the new tests), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `lexer.qnl`/`types.qnl`/`cbor.qnl`/`driver_test.qnl` bytes, `src/qnlangc/src/*`, `src/qnir*`, glossary. Zero new glossary slugs or `term.html` includes (qnlang 54/50 preserved). **Stopped uncommitted for review.**
[... excerpt truncated in this dossier; full receipt at the cited path ...]

### III.213 T213 flagship excerpt -- `docs/logs/qnlang/t213-dynemit-wide-lit-len.md`


# T213 — dynemit wide-literal closure (harness `word_len` root cause)

- Date: 2026-12-15.
- Baseline: `3a6c5bf617071fcee9659490e17e00a3c14fd336` (`main == origin/main`, clean; T212 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc/tests/stage2_dynemit.rs` only in `src/` (restored `dynemit_lit200_byte_exact`, added `dynemit_lit255_byte_exact`, comments corrected), `docs/logs/OPENCODE_RUNBOOK.md` (§4.1 C2c filter list only), `docs/qnlang.md` (draft.31), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. `src/qnlangc-stage1/dynemit.qnl` was scoped for a possible lane fix but is **byte-unchanged** (probe proved the seed correct — see Root cause). Forbidden untouched: all other seeds, `src/qnlangc/src/*`, `src/qnir*`, `docs/index.md`, `README.md`, glossary. Zero new glossary slugs or `term.html` includes (qnlang 54/50 preserved). **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): D(T213) preflight (frame/length analysis, zero downstream dynemit imports confirmed); T212 receipt residual queueing this task.

## Root cause (probe-verified)

[... excerpt truncated in this dossier; full receipt at the cited path ...]

### III.214 T214 flagship excerpt -- `docs/logs/qnlang/t214-full-docs-and-readme-sync.md`


# T214 — full portal and root README sync at sealed T213 baseline

- Date: 2026-12-15.
- Baseline: `5410d817fdb776f8339784ad28dfde623c17fa97` (`main == origin/main`, clean; T213 sealed).
- Scope (Tier-1 / F19 strict, docs-only): `README.md` (repo root), `docs/index.md` (v1.14.7), `docs/_data/navigation.yml` (header comments only), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/*`, `docs/simemp.md`, `docs/boc.md`, `docs/qnlang.md`, `docs/qnir*.md`, `docs/dcc_profile.md`, `docs/qphy.md`, `docs/qm.md`, `docs/qs.md`, `docs/qlog.md`, `docs/_data/glossary*`. Zero new glossary slugs or `term.html` includes; QnIR and QnLang remain `[PENDING]` everywhere. **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): D(T213) preflight inventory (README/index/navigation staleness list); T201 portal-sync pattern (v1.14.6 additive record + in-place §2 evidence refresh, navigation header date bump).

## Inventory found (pre-edit, verified by complete reads)

- **README.md:** QnIR count `84/84` Rust tests (actual 120/120; corpus 84/84 correct); QnLang `181/181` at stale baseline `b175d528…` with monolithic `384.63 s` (actual 290/290 at `5410d81`, shard-run); compiler highlights ending at T164; seed literals `0..99` / `-Q(42)`; open-gaps line still listing wider literals.
[... excerpt truncated in this dossier; full receipt at the cited path ...]

---
## Part IV -- Traceability Matrix

Baseline `9deae2ac9da43c1efbc02fb192dbd9a49f6b122d`. Token estimates are chars/4 over this dossier's own copy (front matter stripped, includes rendered); words×1.35 estimates are reported in the T215 receipt.

| Part | Source | Bytes in this dossier |
|---|---|---:|
| II.1 | `docs/simemp.md` | 63138 |
| II.2 | `docs/boc.md` | 77681 |
| II.3 | `docs/dcc_profile.md` | 39485 |
| II.4 | `docs/qm.md` | 77852 |
| II.5 | `docs/qs.md` | 59560 |
| II.6 | `docs/qlog.md` | 44593 |
| II.7 | `docs/qphy.md` | 44410 |
| II.8 | `docs/qnlang.md` | 115058 |
| II.9 | `docs/logs/boc-u-guided-discovery-roadmap.md` | 22572 |
| II.10 | `docs/qnir_semantics.md` | 22011 |
| II.11 | `docs/qnir_accounting.md` | 34043 |
| II.12 | `docs/qnir_containers.md` | 33609 |
| II.13 | `docs/qnir_calls.md` | 45815 |
| II.14 | `docs/qnir_bootstrap.md` | 23148 |

Excluded by citation (full text at the baseline commit; digest/size/line anchors below):

| Document | SHA-256 (file bytes at baseline) | Lines | Bytes |
|---|---|---:|---:|
| `docs/qnir_goldens.md` | `246bc01c3337afb8ba930e3738650e05f1aa412b4d8d495c9b27f05c6bcc1d92` | 14477 | 659880 |
| `docs/qnir.md` | `246db4b574d45a4facd99e22d6edf33de9e408f4bf9e30bb72ed46cbc43bbdf6` | 277 | 170604 |
| `docs/qnir_commitments.md` | `65dfbf54616b76e67c66a0fce08f5326f9135384f30f179301a39824a1f642eb` | 203 | 35881 |
| `docs/qnir_conformance.md` | `9bb73108feea8e33f0716f61b61088aa0987668b815cd3e8ef8c9977fdb623cd` | 105 | 54017 |
| `docs/abstractionLayers.md` | `663522587b5ca2db592e6da3388dd1a795e7f351bf896bd04a887f63aa476ad9` | 548 | 57942 |
| `docs/qm_geometry.md` | `3c88ff48ec7d7c75ae1f653a2f72c150f8c2e510b09d775b9cdd8d7e689e87c8` | 426 | 32958 |
| `docs/qm_calculus.md` | `869964ef251c45e6f59e2cc5aed46f9ac50229ffb6bcb9eb3cbd032dfa3e0026` | 358 | 25658 |
| `docs/qnPrimitive.md` | `447fdb42e372b73a57a92714b6449b45345f8144e753937331c4cf9b7c40aa15` | 582 | 57164 |
| `docs/chronosa.md` | `cd83aa57954f196c2ee53cd75f7ab63d2a562671a34f181d1754285b28b2116f` | 306 | 31685 |
| `docs/qstructures.md` | `5f401506afee991129503a33b8bc00cfe7d359f4e619c596346483f8cd519da8` | 288 | 48018 |
| `README.md` | `26067ab643bb65c29aca09eca1485e8d3f4d8f95ab6402d8b5c715966c7fc3fd` | 95 | 13479 |
| `docs/index.md` | `3d3ccdbf1faa9039fba8a84935928d41e39ca8bea67528a067e4281b0777d4a5` | 380 | 45738 |
