# Spec 09 — Core `qir:v1` Primitives, Zero-Implicity Rule & Extensible Optimization Contracts

- **File:** `spec/09_qir_primitives_and_explicitness.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,250` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none` *(tightens `spec/02_artifacts_and_qexpr.v2.md` §2 on omitted defaults and ambient tokens)*
- **Depends On:** `spec/00_index.v2.md`, `spec/02_artifacts_and_qexpr.v2.md`, `spec/03_carrier_and_numerics.v2.md`, `spec/04_types_and_axioms.v2.md`, `spec/06_compiler_kernel_receipts.v2.md`

## 1. Strict Zero-Implicity Rule (`qnlangc`)
Verbosity is preferred over hidden compiler behavior. Every `qir` node and `*.qnl` statement MUST satisfy:
1. **No silent default inheritance:** Required card fields (`val`, `supp`, `cap`, `fuel`) may not be omitted to inherit ambient `scope` defaults. Reuse defaults only via an **explicit** template reference (`use: @tpl_id`), materialized explicitly in `qir`.
2. **No ambient state tokens:** Device tokens (`δ`), relay-hop causal tokens (`τ`), capabilities (`Caps`), and fuel budgets (`F`) are passed and returned **explicitly** in op signatures (e.g., `%v, %d2 = mmio_read(%h, %d1)`).
3. **No implicit casts, promotions, overflow modes, or error handling:** Every conversion (`to_rat`, `to_exact_real`), integer mode (`wrap | sat | checked`), and `Bool3` / `Variant` arm must be written explicitly.

## 2. Four Irreducible Primitives Added to `qir:v1`
1. **`Variant` (`⊕` / `match`):** Tagged sum type with exhaustive explicit `match` arms. Supports `Bool3` (with explicit `Indeterminate` arm), `Result<T, Halted>`, piecewise math, and `Qm` direct sums `X ⊕ Y`.
2. **`fn` / `call`:** Opaque, independently typed callable declaration boundary (matches Spec 06 v2 `Up_dep` caching and early cutoff). Mutual/unbounded recursion is banned unless fuel-bounded.
3. **`Tensor[T, shape]` (`index`, `slice`, `contract` / `fold`):** Fixed/bounded multi-dimensional indexed array (statically bounded by `b_max`). Supports arbitrary-rank `Qm` / ETG / ATG tensors, metric matrices `d`, and DSP/matrix workloads.
4. **`refine(%x, target_z)`:** Explicit, fuel-billed step refining `ExactReal` from `z` to `target_z ≤ z_max` (forbids hidden precision loops inside comparisons).

### Kept Out of Runtime `qir:v1`
- **Proof/`Spec` layer only:** Quantifiers/binders (`∀`, `∃`, `λ`, `Σ`, `Π`, `lim`) and equivalence quotients (`Quot[T, ~]`) — keeps runtime first-order and `tier: mcu`-safe.
- **Deferred (post-`v1` / `Qnn`):** Probabilistic `Dist[T]`/`sample` (use explicit deterministic PRNG seed in `v1`), runtime closures/heap, neural/natural-language semantic anchors (belong in optional future `*.qnl.profile` / `Qnn` packs).

## 3. Open Extensible Contracts (Not New Core Primitives)
Both catalogs below are **intentionally open** (examples and rules grow over time across arbitrary dimensions and phases) and run strictly under explicit witness checking:

### `Qbypass` (Identity / Symmetry / Algebraic Shortcut Registry)
- **Contract per rule:** `(rule_id, domain, dim_or_type, preconditions, phase: compile | proof | runtime, witness_id)`.
- **Mandatory soundness preconditions:** Rule must prove purity (no `δ` MMIO / `τ` side effects), trap-freedom (e.g., `0 · x → 0` forbids `DivByZero` or unbounded `Indeterminate`), and exact domain validity (e.g., exact complex/group rotations, not approximate floats).
- **Explicit trace:** Every applied shortcut emits an explicit witness node `rewrite(rule_id, %old → %new)` checked by the deterministic kernel (Spec 06 v2).

### `Qreuse` (Memoization / Lemma / Checkpoint Reuse Registry)
- **Kinds (open):** exact computation memoization (e.g., reusing `3!` inside `4!`), parameterized theorem/lemma instantiation (e.g., applying a proved theorem to new parameters), durable checkpoint reuse (`*.qnl.wal`), and future domain patterns.
- **Mandatory soundness key:** Pure inputs only (no `δ` or relay `τ` reuse) + matching Spec 06 v2 `Up_dep` cache key (`decl`, `Up_dep`, `unfolding_flags`, `dialect`, `kernel_version`, `profile_digest`).
- **Explicit trace:** Recorded explicitly via `call @cached_fn(...)` or `apply_lemma(@id, args...)` with witness verification.

## Why We Do It This Way
- **Strict zero implicity:** Hidden `scope` defaults, ambient `δ`/`τ` tokens, or silent casts create hard-to-audit semantic gaps; explicit verbosity keeps `*.qnl ⇄ qir` transparent and predictable.
- **Only 4 new primitives:** `Variant`, `fn`/`call`, `Tensor`, and `refine` are already implied by Specs 02–06 and `Qm` tensors; keeping binders in `Spec` and deferring `Dist`/`Qnn` prevents kernel bloat and preserves `tier: mcu`.
- **`Qbypass` & `Qreuse` as open contracts instead of core primitives:** Lets algebraic/higher-dimensional shortcut catalogs and reuse patterns evolve indefinitely at any phase (compile, proof, runtime) without bumping `qir` or risking unsound silent optimizations.
- **Defer semantic anchors out of `qir:v1`:** Keeps systems/MCU cores free of polysemous natural-language fields and avoids neural symmetry-collapse assumptions inside the core IR.
