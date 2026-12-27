# Spec 19 — `Qm` Modular Place (`Mod[p,k]`), `p`-adic Valuation & `(z, p^k)` Coupling

- **File:** `spec/19_qm_mod_pk_and_coupling.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,150` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v2.md`, `spec/02_artifacts_and_qexpr.v4.md`, `spec/03_carrier_and_numerics.v2.md`, `spec/04_types_and_axioms.v3.md`, `spec/12_symexpr_and_constructive_reals.v1.md`, `spec/13_spec_logic_and_qm_rules.v1.md`, `spec/18_wtc_proof_terms.v1.md`

## 1. Scope & Root Anchoring
- Builds strictly upward from `Spec 03 v2` roots (`u₀ = 1`, `u_z = β^(-z)·u₀`, `Scaled[β,z]`, and `Mod[p,k]`) without modifying frozen `Spec 03`.
- **v1 scope:** exact finite residue rings `ℤ/p^kℤ`, truncated `p`-adic valuation `v_p`, ultrametric `|·|_p`, constructive Hensel lifting, CRT reconstruction, and `(z, p^k)` coupling invariants.
- **Explicitly deferred (out of v1):** infinite `ℚ_p` series/truncation `O(p^k)` arithmetic, spectral `φ` existence (`Spec 13` §5), and undefined external labels omitted from `Spec 03:43`.
- **Naming rule:** `Anchor` denotes only `A7` DAG dependency dominance (`Spec 04 v3` §2.A.2). Do not introduce competing `anchor` names in `Qm`.

## 2. Residue Ring `Mod[p,k]` (`ℤ/p^kℤ`)
Per `Spec 13 v1` §4, `p ∈ ℕ` is a positive rational prime and `k ∈ ℕ`, `k ≥ 1`, modulus `M = p^k`.
- **Canonical representative:** `r ∈ {0, 1, …, p^k - 1}`. Zero implicit cross-tier casts to/from `Int`, `Scaled`, `Rat`, or `ExactReal`.
- **Ring operations (closed, fuel-bounded, deterministic):**
  - `mod_add(a, b) = (a + b) mod M`, `mod_sub(a, b) = (a - b) mod M`, `mod_neg(a) = (M - a) mod M`, `mod_mul(a, b) = (a · b) mod M`.
  - `mod_pow(a, e)`: binary exponentiation mod `M`; fuel charged linearly in bit-length of `e`.
  - `mod_inv(a)`: returns `x ∈ [0, M-1]` with `a·x ≡ 1 (mod M)` **iff** `gcd(a, p) = 1`; otherwise halts deterministically (`Halted(NonInvertible(p))`).
- **Balanced signed lift:** `bal(r) = r` if `2r < M`, else `r - M`, mapping `[0, M-1]` into `(-M/2, M/2]`.

## 3. Truncated `p`-adic Valuation & Ultrametric Place
For `a ∈ ℤ`, let `v_p(a) = max { t ∈ ℕ : p^t ∣ a }` (`v_p(0) = +∞`).
Inside `Mod[p,k]`, define `v_p^k(r) = min(v_p(r), k) ∈ {0, …, k}` (so `v_p^k(0) = k`).
- **Valuation laws:**
  1. `v_p^k(a · b) = min(v_p^k(a) + v_p^k(b), k)`.
  2. **Strong triangle (ultrametric) inequality:** `v_p^k(a + b) ≥ min(v_p^k(a), v_p^k(b))`, with equality when `v_p^k(a) ≠ v_p^k(b)`.
- **Associated place:** `|r|_p = p^(-v_p^k(r))` for `r ≠ 0`, and `|0|_p = 0`. Satisfies `|a + b|_p ≤ max(|a|_p, |b|_p)` and `|a · b|_p ≤ |a|_p · |b|_p` (exact equality when `v_p(a) + v_p(b) < k`).

## 4. Constructive Hensel Lift & CRT
- **Hensel step (simple root):** Given polynomial `f ∈ ℤ[X]`, `r ∈ Mod[p,k]`, `f(r) ≡ 0 (mod p^k)`, and `f'(r) ≢ 0 (mod p)`:
  `r' = (r - f(r) · mod_inv(f'(r), p^{k+1})) mod p^{k+1}`
  is the **unique** lift in `Mod[p,k+1]` with `r' ≡ r (mod p^k)` and `f(r') ≡ 0 (mod p^{k+1})`.
  If `f'(r) ≡ 0 (mod p)`, halt deterministically (`Halted(SingularLift(p))`).
- **CRT reconstruction:** Given distinct primes `p₁, …, p_t` (pairwise coprime moduli `M_i = p_i^{k_i}`, `M = Π M_i`), residues `r_i ∈ Mod[p_i, k_i]` determine a **unique** `r ∈ [0, M-1]` with `r ≡ r_i (mod M_i)`.

## 5. `(z, p^k)` Archimedean–Modular Coupling Invariant
No new carrier field is added to frozen `Spec 03 v2`. Coupling is an explicit `Spec`-layer invariant pairing `Scaled[β, z]` (`val = n · β^(-z)`, `|n| ≤ B_n`) with `Mod[p, k]` (`M = p^k`):
1. **Exact integer transfer:** `bal(n mod M) = n` holds **iff** `2|n| < p^k` (strict bound avoids sign ambiguity at `p = 2`, `n = -M/2`).
2. **Exact scaled transfer:** A `Scaled[β, z]` value with `|val| ≤ B` transfers losslessly to `Mod[p, k]` via `n = val · β^z` **iff** `2 · B · β^z < p^k` (and `z ≥ 0`).
3. **Coprime scaling requirement:** Division by `β^z` inside `Mod[p, k]` is valid **iff** `gcd(β, p) = 1`; when `p ∣ β` (e.g., `β = 2, p = 2`), keep the integer numerator `n` and exponent `z` explicit rather than inverting `β`.

## 6. Reserved `WTC` Proof-Term Tags (Requires `Spec 18 v2` Before Binary Use)
Non-colliding constructive tags reserved for future `Spec 18 v2` (`Spec 18 v1` uses `0x01–0x14` and `[classical] 0x80–0x82`):
- `0x15 mod_ring_eq` (canonical residue ring equality)
- `0x16 hensel_lift` (simple-root Hensel step with `f'(r) ≢ 0 (mod p)`)
- `0x17 crt_recon` (pairwise-coprime CRT uniqueness/reconstruction)
- `0x18 vp_ultrametric` (`v_p^k` / `|·|_p` strong triangle bound)

## Why We Do It This Way
- **Pure `ℤ/p^kℤ` v1 before infinite `ℚ_p`:** Keeps every operation finite, exact, fuel-bounded, and directly verifiable in pure Lean 4 `Init` without unproved series axioms.
- **Coupling as invariant, not a new `Spec 03` field:** Preserves frozen `Spec 03 v2` and bijective 1:1 `Qexpr` syntax while still capturing the exact lossless transfer bound `2·B·β^z < p^k`.
- **Deterministic halting on non-invertible / singular lift:** Avoids silent partial inverses or ambiguous Hensel branches.
- **Strict `2|n| < p^k` bound:** Eliminates the `p = 2` boundary collision at `±2^{k-1}`.
- **Reserved tags `0x15–0x18`:** Prevents opcode collisions with `Spec 18 v1` while staying constructive (`0x01–0x7F`).
