# Spec 03 — Carrier, Metric, Dual Edges & Exact Numeric Model

- **File:** `spec/03_carrier_and_numerics.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,050` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v1.md`, `spec/02_artifacts_and_qexpr.v1.md`

## 1. Metric Space & Base Unit
- Fix a set of sites `S`, a **symmetric metric** `d : S × S → ℝ≥0` (`d(x,x)=0`, `d(x,y)=d(y,x)`, triangle inequality), and a **monotone sharing function** `γ : 2^S → ℝ≥0` (`γ({x})=0`, `γ({x,y})=d(x,y)`, `A ⊆ B ⇒ γ(A) ≤ γ(B)`).
- Effective link cost `W(e)` is distinct from `b · d`, allowing congestion, batching, and link asymmetry without breaking symmetry in `d`.
- **Base unit `u₀ = 1`:** Pinned to a defined reference quantum in `*.qnl.profile` (e.g., 1 bit × 1 reference hop), never overloaded onto a mutable hardware node ID `id_a`.

## 2. Carrier `𝒬` & Sign Separation
- **Unit `I` (explicit exception):** `supp(I) = ∅`, `b = H = W = T = 0`, no endpoints, no `τ`.
- **Non-empty entity `X ∈ 𝒬`:**
  - `supp(X) ⊆ S` (non-empty).
  - `(src, dst) ∈ S²` bound to hardware identity anchors `id_a`.
  - Logical causal timestamp `τ = (epoch, seq) ∈ ℕ × ℕ` (strictly lexicographic per node).
  - Raw size `b(X) ∈ ℕ` and incompressible entropy `H(X) ≤ b(X)`.
  - Cost valuation `(W(X), T(X)) ∈ ℝ≥0²` (work and critical-path span).
  - Value payload `val(X)` (distinct from costs).
- **Strict sign rule:**
  - `val(X)` **may** be signed or symbolic (integers, debt, phase).
  - `b, H, W, T, d, γ, fuel` are **strictly non-negative (`≥ 0`)**. Credits, compression savings, and deadline slack exist only as bounded deltas keeping cumulative totals `≥ 0`.

## 3. Two Distinct `qir` Edges
- **`≺` (causal order):** Strict lexicographic increase of `(epoch, seq)` per node. Enforces DAG acyclicity and replay ordering.
- **`→_dep` (data dependency):** Explicit value reads/derivations declared by `Qexpr` arguments. Drives `Anchor` dominance and stale-cone invalidation (`Down_dep`).

## 4. Exact Numeric Model (3-Tier `Scale(β, z)` + Modular Place)
Define unit quantum `u_z = β^(-z) · u₀`. Default radix is **`β = 2`** internally (so `+1` zoom step = `+1` bit in `b` and exact ALU shifts); **`β = 10`** is reserved for SI/human display.

1. **`Scaled[β, z]` (exact fixed-point / integer ticks):**
   - `val = k · β^(-z)` with `k ∈ ℤ` and `|z| ≤ z_max` (`z = 0` base units; `z > 0` fractions; `z < 0` macro units).
   - `add/sub` lifts to `max(z₁, z₂)`; `mul` lands at `z₁ + z₂` (bounded by `z_max` and `b_max`; otherwise halt or bracket into Tier 3).
2. **`Rat` (arbitrary exact rational):**
   - `val = p / q` with `q > 0`, `gcd(|p|, q) = 1`.
   - Captures `1/3`, `1/7`, etc. at `O(1)` zoom. Inside `ℚ`, integer membership holds **iff** `q == 1` (`remainder == 0`).
3. **`ExactReal` (symbolic + zoom bracket):**
   - `val = (SymExpr, z ∈ 0..z_max, k_lo, k_hi)` where `k_lo · β^(-z) ≤ SymExpr ≤ k_hi · β^(-z)` and `k_hi - k_lo ≤ 1` (width `≤ β^(-z)`).
   - Zero-tests/comparisons return tri-state `Bool3 = True | False | Indeterminate([k_lo, k_hi] · β^(-z))`. If `z` reaches `z_max` before intervals separate, execution halts cleanly with `Indeterminate` (never silently rounding).
4. **Optional `Mod[p, k]` (non-Archimedean place `|·|_p`):**
   - Exact congruence mod `p^k` (e.g., `2^k`), enabling ATG-style dual-error `(z, k)` `Qm` specifications.

## Why We Do It This Way
- **Exempt unit `I` from `supp`/`src`/`dst`/`τ`:** A universal empty identity cannot be tied to one fixed site without breaking `I ▷ X = X` across different sites.
- **Separate `val` from `b, H, W, T, d, γ`:** Allowing negative `W` creates negative-weight cycles that break routing and defeat halting fuel; negative `T` breaks causality; negative `b`/`d` are meaningless as sizes/distances.
- **Separate `≺` from `→_dep`:** Using bare causal order `≺+` for invalidation conflates unrelated traffic passing through a relay after `X` with actual data dependencies on `X`.
- **Keep `H(X)` separate from raw `b(X)`:** Closes the loophole where local compression shrinks raw payload bytes `b` while appearing to violate sharing lower bounds.
- **3-tier `Scale(β, z)` + `Rat` + `ExactReal`:** Terminating fractions stay exact integer ticks on SoC ALUs; `1/3` avoids blowing up `z_max`; irrationals/transcendentals stay bracketed without silent IEEE-754 rounding.
- **Tri-state `Bool3`:** By Richardson's theorem, exact symbolic equality/simplification for arbitrary transcendentals is undecidable; `Indeterminate` preserves both mathematical honesty and guaranteed halting under `z_max`.
