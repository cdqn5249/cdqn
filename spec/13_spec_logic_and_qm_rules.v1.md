# Spec 13 — `Spec` Deduction Layer, Proof Rules & `Qm` Theorem Obligations

- **File:** `spec/13_spec_logic_and_qm_rules.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,250` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v2.md`, `spec/01_scope_and_epistemics.v2.md`, `spec/04_types_and_axioms.v2.md`, `spec/09_qir_primitives_and_explicitness.v1.md`, `spec/10_exposer_contract.v1.md`, `spec/12_symexpr_and_constructive_reals.v1.md`

## 1. Constructive Default vs. Tagged Classical Rules
The `Spec` proof layer stays **strictly outside runtime `qir:v1`** (never runs on MCUs).
- **Default (`constructive`):** Natural deduction (`→`, `∧`, `∨`, `¬`, `∀`, `∃`, `=`, `λ`), required for any proof that produces a **computable/runtime witness** (`SeriesDef`, `refine`, `Qbypass`, elided `checked` ops).
- **Explicit `[classical]` tag:** Law of Excluded Middle (`LEM`), proof by contradiction (`by_contra`), and non-constructive choice/duality (e.g., Hahn–Banach / compactness) are allowed **only** when explicitly tagged `[classical]` inside pure `Prop` proofs. `[classical]` dependencies propagate in `Up_dep` and show explicitly in the `exposer` Honest Boundaries block (Spec 10).

## 2. Allowed Explicit Proof Strategies (Named `rule_id`s)
1. **Direct deduction:** intro/elim rules + congruence/substitution.
2. **Induction:** structural (lists, `qir` DAGs, `Tensor`), mathematical (`ℕ`), and well-founded (lexicographic/ordinal measures for complex bounds).
3. **Finite exhaustion (bounded brute force):** legal **only** over declared finite types (`Ev`, `Caps`, `Bool3`, `Fin n`, finite bitfields). Emits an explicit finite check witness; unbounded search is rejected.
4. **Combinatorial & analytic tools:** counting/pigeonhole, extremal/potential invariants (amortized `W`, PDE stability), and coinduction (for infinite `reactor` traces).
5. **Equivalence quotients (`Quot[T, ~]`):** identifies `p/q ~ 2p/2q`, tensor isomorphisms, and ring associates strictly in `Spec` proofs (runtime uses canonical forms).

## 3. Finite-to-Infinite & Limit Rules
- Testing finitely many values (`n = 1..K`) **never** proves `∀n` or `lim_{n→∞}`; it yields `Measured` / finite checks only.
- **Constructive limits (`lim`, `Σ`, `Π`):** require an explicit modulus `N(z)` proving `∀n ≥ N(z). |x_n - L| ≤ β^(-z)` (matches Spec 12 tail bounds).
- **Asymptotic bounds:** e.g., `lim_{n→∞} f(n)^(1/n)` require explicit existence/submultiplicativity proofs (Fekete-style lemma) in `Spec`.

## 4. Standard Algebra Conventions (Primes & Units)
- **`Mod[p, k]` / `p`-adic places (`|·|_p`):** use positive rational primes `p ∈ ℕ` (canonical representative; `|-p|_p = |p|_p`).
- **Signed/general commutative rings (e.g., `ℤ`, `ℤ[i]`):** use standard **prime elements** (`p ≠ 0`, non-unit, `p ∣ ab ⇒ p ∣ a ∨ p ∣ b`), recognizing negative/unit associates (`±p`, `ip`, …) via `Quot` rather than inventing non-standard prime definitions.

## 5. `Qm` Spectral / Price Theorem Obligation Template
Any `Qm` cost functional `φ` claiming ETG/ATG-style asymptotic tensor/diversity laws **must** state and prove (never assume bare cut averages):
1. **Direct-sum additivity:** `φ(X ⊕ Y) = φ(X) + φ(Y)`.
2. **Tensor multiplicativity:** `φ(X ⊗ Y) = φ(X) · φ(Y)`.
3. **Monotonicity under restriction:** `X ≤ Y ⇒ φ(X) ≤ φ(Y)`.
4. **Normalization on wires / unit:** `φ(E_{x,y}(n))` and `φ(Δ_A(X))` match `(S, d, γ)` (citing existence proof explicitly, tagging `[classical]` if Hahn–Banach/compactness is used).

## 6. Consistency Boundary
Consistency of this `Spec` logic is strictly **relative to its meta-theory** (e.g., Peano Arithmetic / Lean 4 / Rocq); by Gödel's Second Incompleteness Theorem, the kernel cannot prove its own consistency internally.

## Why We Do It This Way
- **Constructive default + explicit `[classical]`:** Prevents non-constructive `¬¬∃` proofs from masquerading as executable algorithms while still allowing real mathematics (ETG/ATG duality, compactness) when explicitly marked.
- **Allow brute-force only on finite types:** Soundly automates small checks (`Ev`, `Caps`, `Fin n`) without ever pretending finite tests prove `∀n`.
- **Standard prime elements up to units:** Reuses established algebra instead of inventing incompatible terminology.
- **Explicit `φ` obligation template:** Prevents repeating the naive cut-average error that breaks direct-sum additivity (`⊕`).
- **Relative consistency note:** Keeps the proof-layer trust story honest under Gödel II.
