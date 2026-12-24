# Spec 12 — `SymExpr` AST & Constructive Real Enclosures (`ExactReal`)

- **File:** `spec/12_symexpr_and_constructive_reals.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,250` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v2.md`, `spec/01_scope_and_epistemics.v2.md`, `spec/03_carrier_and_numerics.v2.md`, `spec/09_qir_primitives_and_explicitness.v1.md`, `spec/11_qir_opcodes_and_widths.v2.md`

## 1. Closed `SymExpr` Grammar (No Unparsed Strings)
Every `ExactReal` holds a typed DAG `SymExpr` (never free-form text):
- **Leaves:** `LitRat(p, q)` (`q > 0`), `LitScaled(β, z, k)`, `Const(id ∈ {e, pi})`.
- **Unary / binary ops:** `Neg(a)`, `Add(a, b)`, `Sub(a, b)`, `Mul(a, b)`, `Div(a, b)`, `Sqrt(a)` (`a ≥ 0`).
- **Extensible constructive definition:** `SeriesDef(id, @term_fn, @tail_bound_fn, witness_hash)` — accepted **only** when the kernel verifies `Proved` convergence + tail error bound `|x - S_n| ≤ tail(n)`.

## 2. Enclosure Invariant & Explicit `refine` Contract
An `ExactReal` state is `(expr, z ∈ 0..z_max, k_lo, k_hi)` (`β = 2` default):
- **Soundness:** `k_lo · β^(-z) ≤ ⟦expr⟧ ≤ k_hi · β^(-z)`.
- **Width bound:** `k_hi - k_lo ≤ 2` (overlapping dyadic ticks; always decidable per Spec 03 v2 / Lean 4 check).
- **`refine(%x, target_z, %f_in) → (%x', %f_out)`:**
  - Rejects `target_z > z_max` (`Halted(Exhausted(z_max))`) or `target_z < x.z` (no silent precision drop).
  - Strictly debits consumable fuel (`steps`, `W`, `T`) and checks `b_max` on intermediate `Rat` / `Int` denominators.
  - Refines inputs deeper explicitly until the target width `≤ 2 · β^(-target_z)` is achieved; otherwise halts cleanly with the tightest valid bracket.

## 3. Baseline Proved Constructive Constants
All mathematical constant brackets are **`Proved`** (never empirical `Measured` receipts):
1. **`e` (`Σ_{k=0}^{n} 1/k!`):** For `n ≥ 1`, tail error satisfies `0 < e - S_n < 1 / (n · n!)`.
2. **`π` (Machin formula `π/4 = 4·arctan(1/5) − arctan(1/239)`):** For alternating decreasing `arctan(1/m)` (`m ≥ 2`), truncation after term `n` obeys `|R_n| ≤ 1 / ((2n+3) · m^(2n+3))`.
3. **`Sqrt(a)` (`a ∈ ℚ, a ≥ 0`):** `a = 0 → [0, 0]`; `a > 0` maintains exact rational bracket `[lo, hi]` certified by `lo² ≤ a ≤ hi²` (self-verifying residual check).

## 4. Sound Interval Arithmetic & Safe Division
For `a ∈ [a_lo, a_hi]` and `b ∈ [b_lo, b_hi]` (rational or scaled endpoints before re-bracketing to width `≤ 2`):
- `Neg`: `[-a_hi, -a_lo]`.
- `Add`: `[a_lo + b_lo, a_hi + b_hi]`.
- `Sub`: `[a_lo - b_hi, a_hi - b_lo]`.
- `Mul`: `[min(C), max(C)]`, `C = {a_lo·b_lo, a_lo·b_hi, a_hi·b_lo, a_hi·b_hi}`.
- `Div`: **Requires `0 ∉ [b_lo, b_hi]`** (tested explicitly via `Bool3`). If `0 ∈ [b_lo, b_hi]`:
  - If `b` is identically `0` → `Halted(Trap(DivByZero))`.
  - Otherwise return `Variant::Indeterminate([b_lo, b_hi])` (caller must explicitly `refine` `b` or handle the branch — never divide across zero silently).
- **Re-bracketing:** If an arithmetic step widens an enclosure past `2` ticks at `z`, widen `z` or explicitly `refine` operands (never silently drop the outer bound).

## 5. Anti-Wrapping Note (PDEs & Long Loops)
Naive step-by-step `ExactReal` propagation causes exponential bracket growth (**wrapping effect**) across deep loops/PDE time steps. Long-horizon solvers should stay in `Scaled[2, z]` with explicit `contract` local-truncation + stability proofs (`Spec`) rather than unguarded per-step interval chaining.

## Why We Do It This Way
- **Closed `SymExpr` + `Proved` `SeriesDef`:** Eliminates unparsed string math and guarantees every new transcendental constant carries a checked tail error bound before entering `ExactReal`.
- **Elementary proved tail bounds (`1/(n·n!)`, alternating `arctan`):** Short, exact, and trivial to verify inside Qn's future witness kernel without external CAS trust.
- **Self-certifying `Sqrt` (`lo² ≤ a ≤ hi²`):** Avoids trusting Newton/bisection heuristics—only the checked square inequalities enter the proof.
- **Zero-crossing guard on `Div`:** Prevents silent division-by-zero or infinite intervals inside real arithmetic, aligning strictly with Spec 09 zero implicity.
- **Explicit anti-wrapping guidance:** Prevents naive interval chaining from collapsing PDE/iterative solvers into useless `Indeterminate` bounds.
