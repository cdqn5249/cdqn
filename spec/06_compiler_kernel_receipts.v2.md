# Spec 06 — Compiler, Witness Kernel, Caching, Dialects & Receipts

- **File:** `spec/06_compiler_kernel_receipts.v2.md`
- **Version:** `v2`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,250` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/06_compiler_kernel_receipts.v1.md`
- **Depends On:** `spec/00_index.v2.md`, `spec/01_scope_and_epistemics.v2.md`, `spec/02_artifacts_and_qexpr.v2.md`, `spec/04_types_and_axioms.v2.md`

## 1. Pipeline & Trust Split
`*.qnl` (`Qexpr`) ⇄ `qir` (sole semantic core, opaque by default) → zero-`libc` native / accelerator / **wire-stripping backend** + `*.qnl.receipt` runner.

- **Fast decidable front check (`qnlangc`, every compile):** Checks Axes 1–4 directly on `qir` (`Val` widths, `Supp`, `Fuel`, `Caps`, `→_dep` cones, relay-hop `τ`). Rejects with 1-hop diagnostics to `*.qnl`.
- **Witness kernel (`*.qnl.proof`, magic `QNL\0WTC`):** `qnlangc`'s optimizer/fusion (`A2`), scheduler, and external provers are **untrusted** and emit witnesses checked by the small deterministic kernel against `qir` rules and `A1–A9`.

## 2. Opaque-by-Default Content-Addressed Caching (`Up_dep` Fix)
- Declarations stay **opaque by default** (controlled unfolding only).
- **`Up_dep` goes into the cache key; `Down_dep` drives invalidation/early cutoff.**
- **Cache key (length-prefixed framing, `alg_id ∥ digest`):**
  `H(len+decl_qir | len+Up_dep_hashes | len+unfolding_flags | len+dialect | len+kernel_version | len+profile_digest | len+evidence_or_receipt_tag)`
  - `Up_dep(decl) = { %u : %u →_dep+ decl }` (canonical sorted upstream transitive digests).
- Any field mismatch forces re-checking.

## 3. Three Opt-In Dialects & Explicit TCB

| Dialect | Checks & Obligations | Lowering / Elision | Explicit TCB |
| :--- | :--- | :--- | :--- |
| **`local`** *(default)* | Decidable Axes 1–4 only. | Erases metadata to `Bit[n]`; keeps runtime bounds/fuel checks where unproved. | `qnlangc` Axes 1–4 checker + lowering backend. |
| **`contract`** | Adds kernel-checked `Spec` (`r == 0`, `[min, max]`, `W(n) ≤ g(n)`) + optional receipt grounding. | Elides **discrete model-intrinsic** checks when `Proved`. Hardware-cost (`W`/`T`) elision invalidates if its profile anchor is `Refuted`; never elide durable `F_spent` debits. | Witness kernel + lowering backend. |
| **`total`** | Enforces zero-panic, **fuel-sufficient normal termination** (no `Halted(Exhausted)`/`Indeterminate`), and backend/wire preservation. | Adds **target-lowering / translation-validation verifier** (ISA/ABI/codec semantics) beyond the `qir`-only kernel. | Witness kernel + target verifier. |

## 4. Empirical Baseline Receipt (`*.qnl.receipt`)
Magic header `QNL:RCP:1\n`, append-only per-record hash-chain + signature (Spec 02 §1).
- **Reproducibility & build identity:** `qir_hash`, **`binary_hash`**, **`dialect`**, optimization/unfolding/target flags, `profile_digest`, `input_digest`, compiler version, CPU/stepping, pinned core affinity, governor/freq lock, power/thermal state, OS/kernel.
- **Measured counters:** `cycles`/PMU, L1/L2/L3/DRAM misses, wall `T`, energy `J`, peak `b`, `F_spent`, outcome (`Val | Indeterminate | Halted`).
- **Sampling & uniformity rule:** Record `warmup_count` (discarded) and **`N ≥ 1`** (`N ≥ 2` for variance) → `[min, max]`, `p50`, `p99`, variance. **All `N` runs must share the same outcome** (never mix `Halted` runs into `Val` timing distributions).
- **Trust binding:** Both `*.qnl.receipt` and `*.qnl.profile` carry signer identity (`id_a` / `pk_a`), `suite_id`, `alg_id`, trust-root chain, and timestamp/freshness binding.
- **Scope rule:** One laptop grounds local SoC tiers (registers → L1/L2/L3 → RAM → SSD); multi-host `γ(A)` requires multi-host (or explicitly labeled emulated) receipts.

## 5. Swappable Context Packs (`*.qnl.profile`)
Magic `QNL:PRF:1 alg=<id> sig=<hex>\n`: non-Euclidean metrics, SoC cost tables, sparse-attention radii, alignment maps, empirical `[min, max]` anchors, and root capabilities (`A8`).

## Why We Do It This Way
- **Hash `Up_dep`, not `Down_dep` (`v2` fix):** `v1` hashed consumers instead of inputs, allowing stale proofs to survive upstream edits while spuriously invalidating unchanged code. Adding `dialect`, `kernel_version`, and length-prefixed framing prevents cross-dialect collisions and ambiguity.
- **Explicit TCB per dialect + target verifier for `total` (`v2` fix):** A `qir`-only kernel lacks ISA/ABI/codec semantics and cannot alone verify native lowering or wire stripping.
- **Clarify `total` termination + restrict cost elision (`v2` fix):** Fueled halting already holds everywhere, so `total` proves fuel-sufficient normal completion; empirical drift invalidates `W`/`T` cost elision without affecting pure logical proofs.
- **Add `binary_hash`, `dialect`, uniform outcomes & trust binding (`v2` fix):** Untrusted optimizer flags change machine code even for identical `qir`; mixing `Halted` and `Val` runs corrupts quantiles; signed profiles mint root capabilities (`A8`).
- **Rename `C4 backend` → wire-stripping backend (`v2` fix):** Removes dangling `PUBLIC → LOCAL` reference to draft Spec 08.
