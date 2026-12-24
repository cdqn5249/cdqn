# Spec 01 — Scope Boundary & Epistemic Evidence Model

- **File:** `spec/01_scope_and_epistemics.v2.md`
- **Version:** `v2`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,150` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/01_scope_and_epistemics.v1.md`
- **Depends On:** `spec/00_index.v2.md`

## 1. Three Domains (Strict Separation)

| Domain | Covers | Validity Standard |
| :--- | :--- | :--- |
| **Formal Code** | Exact discrete ops (`Bit[n]`, `UInt[n]`, `Int[n]`, `Scaled`, `Rat`), halting/fuel, `Caps`, linear `τ`, endpoints, memory/wire isolation, `r == 0`, zero-panic lowering. | **`Proved`** — kernel-checked deductive witness (`∀x` inside the model). |
| **Applied Maths (`Qm`)** | Metric/diversity spaces `(S, d, γ)`, spectral/price functionals `φ` (requires proved existence + `⊕`/`⊗` laws, not bare cut averages), dual places `(\|·\|_∞, \|·\|_p)`, `ExactReal`, empirical intervals `[min, max]`. | **`Proved`** (theorems/inequalities) or **`Measured`** (empirical intervals). |
| **Empirical Grounding** | Pinned hardware runs (`*.qnl.receipt`): cycles, PMU/cache misses, wall `T`, energy `J`, peak `b`, fuel `F_spent`, thermal/OS context. | **`Measured`** — distribution over `N ≥ 1` signed runs; falsifiable by one breach. |

## 2. Complete Evidence Tag Set (Unforgeable Metadata in `qir`)
Every claim, bound, or anchor in `qir` carries exactly one tag (never trusted from raw `*.qnl` source files):
- `Proved(witness_hash)` — deductive derivation verified by the deterministic kernel under stated axioms.
- `Measured(receipt_hash, N, [min, max], p50, p99)` — requires **`N ≥ 1`** (`N ≥ 2` for variance); bound to `(qir_hash, profile_digest, input_digest)`. Empty samples are rejected.
- `Grounded(Proved(w) ∧ Measured(r))` — same-claim reconciliation where a proved bound matches a valid receipt on the same target.
- `TrustedRoot(id_set)` — unverified trusted boundary (e.g., `raw_asm`, FFI) tracking the accumulated set of root IDs.
- `Unproved` — lacks either valid deductive witness or required composite receipt.
- `Refuted(claim_ref, receipt_hash)` — a proved claim contradicted by at least one valid `Measured` run.

## 3. Total Binary Composition Table (Commutative, Weakest-Link)
Composition combines distinct nodes `A ∘ B` (it never synthesizes a composite receipt):

- `Refuted ∘ Any → Refuted` *(absorbing failure)*
- `Unproved ∘ Any (except Refuted) → Unproved` *(preserving any `TrustedRoot(id_set)` metadata alongside)*
- `TrustedRoot(S₁) ∘ TrustedRoot(S₂) → TrustedRoot(S₁ ∪ S₂)`
- `TrustedRoot(S) ∘ {Proved, Measured, Grounded} → TrustedRoot(S)` *(`Measured` never clears `TrustedRoot`!)*
- `Proved ∘ Proved → Proved` *(assuming consistent axioms)*
- `Grounded ∘ Grounded → Proved` *(drops empirical grounding until a **new composite receipt** runs!)*
- `Grounded ∘ Proved → Proved`
- `Measured ∘ Measured → Measured(composite_pending)` *(cannot algebraically merge separate `p50`/`p99` quantiles or hashes!)*
- `Proved ∘ Measured → Measured(composite_pending)`
- **Hard invariant:** No composition or receipt may promote `Measured`, `TrustedRoot`, or `Unproved` into `Proved`.

## 4. Generalized Reconciliation & Refutation Invalidation
Same-claim reconciliation (`Grounded` vs. `Refuted`) applies to all claim shapes:
- **Upper bound (`x ≤ U`):** `[min, max] ⊆ [0, U]` → `Grounded`; `max > U` → `Refuted`.
- **Lower bound (`x ≥ L`, e.g., `A4`/Cut Floor):** `min ≥ L` → `Grounded`; `min < L` → `Refuted`.
- **Two-sided interval (`x ∈ [L, U]`):** `[min, max] ⊆ [L, U]` → `Grounded`; otherwise → `Refuted`.
- **Exact value (`x == v`, e.g., `r == 0`):** `min == max == v` → `Grounded` *(tested inputs only, never `∀x`!)*.

**Refutation invalidation scope (fixes under-invalidation):** On `Refuted`:
1. Mark the refuted node `%a` itself as `Refuted`.
2. Invalidate `%a`'s `Down_dep(%a)` cone.
3. If the claim relied on a `*.qnl.profile` entry `p_k`, mark `p_k` stale and invalidate **all** `Proved`/`Grounded` nodes referencing `p_k` (even without a `→_dep` path from `%a`).
- Re-entry requires updating the model/profile entry and re-checking (plus a fresh receipt for `Grounded`).

## 5. Scope vs. Deductive Provers & Deferred Scope
- Deductive provers (e.g., Lean 4) prove `∀n` theorems but lack native silicon feedback. Receipts test real hardware but never prove `∀x`. `qnlangc` combines both for closed-loop model-vs-silicon checks.
- Deferred until `Qnn`: LLM skill files, automated neural provers, neural UI explainers. Human UI uses deterministic pretty-printing from `qir`.

## Why We Do It This Way
- **Complete composition table (`v2` fix):** `v1` omitted `Grounded`, `Refuted`, `Measured ∘ Measured`, and `TrustedRoot` set merging. Composing isolated `Grounded` receipts without a new run is unsound under contention, caching, and thermal throttling.
- **Explicit `Measured` never clears `TrustedRoot` (`v2` fix):** Resolves the `v1` contradiction with `raw_asm` in Spec 07; finite tests cannot verify privileged assembly safety across untested paths.
- **Generalized bounds + `N ≥ 1` + profile-level invalidation (`v2` fix):** Covers lower bounds (`A4`/Cut Floor), intervals, and equalities, rejects empty samples, and prevents stale profile entries from leaving sibling nodes falsely `Grounded`.
