# Spec 14 — `Qfootprint` Chain Signatures & Proof-Path Metrics

- **File:** `spec/14_qfootprint_and_proof_metrics.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,200` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v2.md`, `spec/04_types_and_axioms.v2.md`, `spec/06_compiler_kernel_receipts.v2.md`, `spec/09_qir_primitives_and_explicitness.v1.md`, `spec/10_exposer_contract.v1.md`, `spec/13_spec_logic_and_qm_rules.v1.md`

## 1. Purpose (Paths Matter, Not Just Endpoints)
Different `Qn` chains or proofs `P₁, P₂` reaching the same theorem or goal can differ sharply in runtime cost, verification cost, assumptions, and mathematical insight. Treating proof witnesses as measured `Qn` DAGs adds **zero new `qir:v1` opcodes** while enabling structural lookup (`Qfootprint`) and quantitative proof comparison.

## 2. `Qfootprint` (3-Part Local Chain Signature)
A `Qfootprint` summarizes the structure of a local `qir` DAG `G = (V, →_dep, ≺)` and its `Qm` payload profile:
1. **Canonical digest:** Cryptographic hash (`alg_id ∥ digest`) after alpha-renaming `%id` vertices and sorting commutative/normalized `Qbypass` forms (e-graph saturation).
2. **Structural/spectral sketch:** Weisfeiler–Lehman (WL) neighborhood histogram, `Up_dep`/`Down_dep` motif frequencies, or graph-Laplacian eigenvalue / heat-kernel summary quantized into non-cryptographic LSH buckets.
3. **`Qm` resource vector:** `(H, γ, W_min, T_min, φ)` footprint across the subgraph.

### Hard Safety & Visibility Rules for `Qfootprint`
- **Candidate index only (Rice's theorem):** Matching `Qfootprint` values may propose `Qreuse` lemmas, `Qbypass` rewrites, or workflow classifications; they **never** prove semantic equivalence or bypass deterministic kernel verification.
- **Strictly local (`A9` wire stripping):** `Qfootprint` stays inside local `qnlangc` / `*.qnl.ir` / `*.qnl.proof` indices and **must be stripped** from public wire packets to prevent topology leakage.

## 3. Quantitative Proof-Path Metrics
Given multiple verified proofs `P₁, P₂, …, P_m` of the same claim `G`, `qnlangc` records and compares each proof `P` along four axes:
1. **Verification cost:** `(b(P), steps(P), W_check(P), T_check(P))` — size and work for the kernel to re-check `P`.
2. **Extracted runtime cost (`constructive` only):** `(W_extract, T_extract, z_max_needed, b_max_needed)` of the algorithm/witness extracted from `P` (undefined when `[classical]`).
3. **Assumption footprint:** Count of axioms used, `[classical]` tags (`0` preferred), `|Up_dep|`, and resulting `Ev` tag.
4. **Exposition clarity (`exposer`):** Step count, presence of `why:` notes, and linked counterexamples.

- **Explicit Pareto selection (no hidden heuristic):** Callers/dialects declare selection preference explicitly (e.g., `prefer: min_W_extract` for `mcu`/`contract` runtime vs. `prefer: min_steps_with_why` for `exposer` views).

## 4. Explicit Impossibility Boundaries
- `Qfootprint` + proof metrics do **not** circumvent Rice's theorem, Gödel's incompleteness theorems, or Richardson's transcendental equality limit.
- They strictly optimize **discovery, reuse, extracted runtime efficiency, and human exposition** over valid, kernel-checked proofs.

## Why We Do It This Way
- **Compare proof paths (`P₁` vs `P₂`), not just boolean truth:** In real math and applied computing, knowing *which* constructive proof yields `O(n log n)` vs `O(n²)` work (or which proof exposes the cleanest intuition) matters as much as truth itself.
- **Zero new `qir:v1` primitives:** Uses existing `qir` DAGs, `Tensor`/numeric tools, `Up_dep` hashes, and witness structures without enlarging the core compiler or MCU TCB.
- **Separate candidate hashing from equivalence proofs:** Respects Rice's theorem—LSH/WL/spectral sketches accelerate search (`O(1)` lookup), while the deterministic kernel stays the sole truth gate.
- **Strip `Qfootprint` on wire:** Avoids reopening the topology-leakage hole closed by `A9` wire stripping.
