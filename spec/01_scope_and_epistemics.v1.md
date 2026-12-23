# Spec 01 — Scope Boundary & Epistemic Evidence Model

- **File:** `spec/01_scope_and_epistemics.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~900` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v1.md`

## 1. Three Domains (Strict Separation)

| Domain | Covers | Validity Standard |
| :--- | :--- | :--- |
| **Formal Code** | Exact discrete ops (`Bit[n]`, `UInt[n]`, `Int[n]`, `Scaled`, `Rat`), halting/fuel, `Caps`, linear `τ`, endpoints, memory/wire isolation, `r == 0`, zero-panic lowering. | **`Proved`** — kernel-checked deductive witness (holds `∀x` inside the model). |
| **Applied Maths (`Qm`)** | Metric/diversity spaces `(S, d, γ)`, spectral/price functionals `φ` (requires proved existence + `⊕`/`⊗` laws, not bare cut averages), dual places `(\|·\|_∞, \|·\|_p)`, `ExactReal`, empirical intervals `[min, max]`. | **`Proved`** (theorems/inequalities) or **`Measured`** (empirical intervals). |
| **Empirical Grounding** | Pinned hardware runs (`*.qnl.receipt`): cycles, PMU/cache misses, wall `T`, energy `J`, peak `b`, fuel `F_spent`, thermal/OS context. | **`Measured`** — statistical distribution over `N` signed runs; falsifiable by one breach. |

## 2. Evidence Tags (Unforgeable Metadata in `qir`)
Every claim, bound, or anchor in `qir` carries one explicit tag:
- `Proved(witness_hash)` — deductive derivation verified by the deterministic kernel under stated axioms.
- `Measured(receipt_hash, N, [min, max], p50, p99)` — backed by `N` signed runs bound to `(qir_hash, profile_digest, input_digest)`.
- `Grounded(Proved(w) ∧ Measured(r))` — same-claim reconciliation: a proved model upper bound `B` holds empirically across `[min, max] ⊆ [0, B]`.
- `Unproved` / `TrustedRoot(id)` — unverified boundary (e.g., `raw_asm`, external FFI, unproved assumption).

## 3. Epistemic Composition Algebra
- **Sequential / combined claims (weakest link wins):**
  - `Proved ∘ Proved → Proved`
  - `Proved ∘ Measured → Measured`
  - `Any ∘ Unproved → Unproved` (or `TrustedRoot` taint)
- **Same-claim reconciliation (parallel check):**
  - `Proved(bound ≤ B)` + `Measured([min, max] ⊆ [0, B])` → **`Grounded`**
  - `Proved(bound ≤ B)` + `Measured(max > B)` → **Refuted** (hardware anchor marked stale; invalidate only its `Down_dep` cone).
- **Hard invariant:** No composition or wrapper rule may promote `Measured` or `Unproved` into `Proved`.

## 4. Scope vs. Deductive Provers (e.g., Lean 4)
- Deductive provers excel at universal `∀n` theorems, asymptotic spectrum existence, and algebraic identities, but have **no native link to physical silicon** (a model can pass proof while throttling, cache misses, or wrong cost tables break reality).
- Empirical receipts verify real silicon behavior for tested inputs and environments, but **cannot prove `∀x` statements**, asymptotic theorems, or cryptographic non-leakage.
- `qnlangc` is **not** a drop-in pure-math replacement for Lean 4 via laptop receipts alone; it combines kernel-checked deduction with signed empirical receipts for closed-loop model-vs-silicon verification.

## 5. Deferred Scope (Out of Baseline Until `Qnn`)
LLM skill files, automated neural provers, and neural UI explainers are explicitly out of scope until `Qnn` (Quang Neural Network). Human inspection relies on deterministic pretty-printing from `qir`.

## Why We Do It This Way
- **Prevent silent `Measured → Proved` escalation:** A noisy laptop run or single test passing never establishes a universal theorem or security property; strict weakest-link typing prevents false confidence.
- **Close the model-to-silicon gap:** Deductive proofs alone silently drift from real hardware behavior. `Grounded` makes that drift explicit and triggers targeted `Down_dep` invalidation on refutation.
- **Respect `Qm` math rigor (ETG/ATG lesson):** Naive geometric cut averages fail additivity on direct sums (e.g., square counterexample: `3` vs. `2√2`). Marking `φ` existence laws as `Proved` rather than assumed axioms prevents unsound cost math.
- **Single-laptop honesty:** One laptop grounds local SoC tiers (registers → L1/L2/L3 → RAM → SSD); distributed `γ(A)` and network claims require multi-host (or explicitly labeled emulated) receipts.
- **Explicit `Unproved` taint:** Matches the `raw_asm`/FFI lesson from verified compilers so unverified islands can never masquerade as proved code.
