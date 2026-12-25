# Spec 14 — General `Qfootprint` Chain Signatures & Proof-Path Metrics

- **File:** `spec/14_qfootprint_and_proof_metrics.v2.md`
- **Version:** `v2`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,300` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/14_qfootprint_and_proof_metrics.v1.md`
- **Depends On:** `spec/00_index.v2.md`, `spec/04_types_and_axioms.v2.md`, `spec/06_compiler_kernel_receipts.v2.md`, `spec/09_qir_primitives_and_explicitness.v1.md`, `spec/10_exposer_contract.v1.md`, `spec/13_spec_logic_and_qm_rules.v1.md`

## 1. Purpose (Domain-General `Qn` Signatures + Proof Metrics)
Every `Qn` chain (`qir` DAG, compute pipeline, PDE/tensor solver, hardware workload, or proof witness) emits structural and resource patterns. `Qfootprint` provides one uniform, zero-new-opcode descriptor across **all** `Qn` domains, while §4 adds quantitative comparison across competing proofs `P₁, P₂` of the same claim.

## 2. `Qfootprint` (3-Part Local Chain Signature)
Computed over any local `qir` DAG `G = (V, →_dep, ≺)` and its `Qm` payload/cost trace:
1. **Canonical digest:** Cryptographic hash (`alg_id ∥ digest`) after alpha-renaming `%id` vertices and normalizing commutative/`Qbypass` forms (e-graph saturation).
2. **Structural/spectral sketch:** Weisfeiler–Lehman (WL) neighborhood histogram, `Up_dep`/`Down_dep` motif frequencies, and graph-Laplacian eigenvalue / heat-kernel summary quantized into non-cryptographic LSH buckets.
3. **Resource & `Qm` wave vector:** `(H, γ, W, T, b, φ)` profile along chain depth/steps (captures memory, bandwidth, and compute oscillation waves).

## 3. Four Supported Domain Usages (Beyond Proofs)
1. **Optimization & proof lookup (`Qreuse` / `Qbypass`):** `O(1)` retrieval of candidate lemmas, memoized subgraphs, or rewrite patterns.
2. **Workflow & scientific domain classification:** View-invariant indexing over `Down_dep` cones, tensor contraction shapes, and PDE stencil topologies without scanning surface names.
3. **Hardware & SoC workload matching (`*.qnl.profile` / `*.qnl.receipt`):** Matches `(W, T, b, H, γ)` resource waves to CPU/GPU/NPU/MCU tiers and detects runtime drift or tail spikes against historical baselines.
4. **Future `Qnn` structural feature interface (architecture-neutral):** Exports `(spectral_sketch, resource_wave, cone_shape)` as a clean, noise-structured feature input to future `Qnn` encoders/alignment packs — **without** committing to `Qnn`'s neural architecture or adding neural primitives to `qir:v1`.

### Hard Safety & Visibility Rules for `Qfootprint`
- **Candidate/feature index only (Rice's theorem):** Matching `Qfootprint` values propose candidates or features; they **never** prove semantic equivalence or replace kernel verification.
- **Strictly local (`A9` wire stripping):** `Qfootprint` stays in local indices (`*.qnl.ir`, `*.qnl.proof`, `*.qnl.receipt`) and **must be stripped** from public wire packets to prevent topology leakage.

## 4. Quantitative Proof-Path Metrics
Given multiple verified proofs `P₁, P₂, …, P_m` of the same claim `G`, `qnlangc` compares each `P` along four axes:
1. **Verification cost:** `(b(P), steps(P), W_check(P), T_check(P))`.
2. **Extracted runtime cost (`constructive` only):** `(W_extract, T_extract, z_max_needed, b_max_needed)` (undefined when `[classical]`).
3. **Assumption footprint:** Axiom count, `[classical]` tags (`0` preferred), `|Up_dep|`, and `Ev` tag.
4. **Exposition clarity (`exposer`):** Step count, `why:` notes, linked counterexamples.
- **Explicit Pareto selection:** Callers/dialects state preference explicitly (`prefer: min_W_extract` for `mcu`/`contract` runtime vs. `prefer: min_steps_with_why` for `exposer`).

## 5. Impossibility Boundaries
- `Qfootprint` + proof metrics do **not** bypass Rice's theorem, Gödel's incompleteness theorems, Richardson's zero-test limit, or the need for learned cross-modal alignment in future `Qnn` (raw wave/shape sketches alone cannot align unrelated modalities like arbitrary text vs. images).

## Why We Do It This Way
- **One descriptor across proofs, workflows, hardware, and future `Qnn` (`v2` fix):** Prevents reinventing separate fingerprinting schemes for compiler caching, SoC scheduling, and `Qnn` structural inputs.
- **Keep `Qnn` interface decoupled from `Qnn` internals:** Lets `qir:v1` expose stable structural features today without prematurely locking neural architectures.
- **Keep candidate search separate from kernel truth + wire stripping:** Respects Rice's theorem and `A9` topology privacy.
