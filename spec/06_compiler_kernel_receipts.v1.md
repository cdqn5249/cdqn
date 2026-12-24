# Spec 06 — Compiler, Witness Kernel, Caching, Dialects & Receipts

- **File:** `spec/06_compiler_kernel_receipts.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,100` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v1.md`, `spec/01_scope_and_epistemics.v1.md`, `spec/02_artifacts_and_qexpr.v1.md`, `spec/04_types_and_axioms.v1.md`

## 1. Pipeline & Trust Split
`*.qnl` (`Qexpr`) ⇄ `qir` (sole semantic core, opaque by default) → zero-`libc` native / accelerator / C4 backend + `*.qnl.receipt` runner.

- **Fast decidable front check (`qnlangc`, every compile):** Checks Axes 1–4 directly on `qir` (`Val` widths, `Supp`, `Fuel`, `Caps`, `→_dep` cones, linear `τ`). No manual proofs required; rejects with 1-hop diagnostics to `*.qnl`.
- **Untrusted generator, trusted kernel:** `qnlangc`'s optimizer/fusion (`A2`), scheduler, and any external prover are **untrusted**. They emit compact witnesses (`*.qnl.proof`, magic `QNL\0WTC`) verified by the small deterministic proof kernel strictly against `qir` rules and `A1–A9`.

## 2. Opaque-by-Default Content-Addressed Caching
- Declarations in `qir` stay **opaque by default** (controlled unfolding only when needed).
- `Down_dep` defines the exact invalidation and early-cutoff boundary.
- **Cache key (all required):**
  `H(decl_qir) ∥ H(Down_dep_hashes) ∥ unfolding_flags ∥ profile_digest ∥ evidence_or_receipt_tag`
- Any mismatch forces re-checking; stale cached proofs must never satisfy a changed declaration, flag, or calibration profile.

## 3. Three Opt-In Dialect Levels

| Dialect | Checks Required | Lowering Behavior |
| :--- | :--- | :--- |
| **`local`** *(default)* | Decidable Axes 1–4 in `qnlangc` only. | Erases metadata to native `Bit[n]` ops; retains minimal runtime bounds/fuel checks where unproved. |
| **`contract`** | Adds kernel-checked `Spec` (`r == 0`, `[min, max]`, `W(n) ≤ g(n)`) and optional `*.qnl.receipt` grounding. | Elides runtime bounds/fuel branches when `Proved` safe. |
| **`total`** | Enforces zero-panic, termination, and backend/wire-envelope preservation proofs. | Reserved for security seams, codecs, crypto kernels, and anchor roots. |

## 4. Empirical Baseline Receipt (`*.qnl.receipt`)
Magic header `QNL\0RCP`, signed UTF-8 `Qexpr` record. Never treat a single noisy laptop run as proof; pin conditions and record distributions:

- **Reproducibility context:** `qir_hash`, `profile_digest`, `input_digest`, compiler version, CPU model/stepping, pinned core affinity, governor/frequency lock, power/thermal state, OS/kernel.
- **Measured counters:** `cycles` / PMU counters, L1/L2/L3/DRAM cache misses, wall-clock span `T`, energy `J` (RAPL / powermetrics where exposed), peak bytes `b`, fuel `F_spent`, outcome (`Val | Indeterminate | Halted`).
- **Statistics:** Warmup discarded, `N` repeated runs → `[min, max]`, `p50`, `p99`, variance, and cryptographic signature.
- **Scope rule:** One laptop cleanly grounds local SoC tiers (registers → L1 → L2 → L3 → RAM → SSD). Multi-host `γ(A)` and network claims require multi-host (or explicitly labeled emulated) receipts.

## 5. Swappable Context Packs (`*.qnl.profile`)
Magic header `QNL\0PRF` (loaded once per boot/epoch; contains hardware/metric data without changing `A1–A9` or `Qexpr` syntax):
- Non-Euclidean metrics (Euclidean/Hilbert, hyperbolic, spherical, ultrametric/`p`-adic), SoC/cluster cost tables, bounded sparse-attention radii, alignment maps, and empirical interval anchors `[min, max]`.

## Why We Do It This Way
- **Define semantics at `qir` with 1:1 `Qexpr` parsing:** Rattle's real-world audit showed bugs concentrated in its unverified source→MIR front end while its verified backend held solid. Keeping `*.qnl ⇄ qir` purely syntactic shrinks the front-end trust gap.
- **Untrusted optimizer + witness kernel:** Avoids trusting complex fusion/scheduling passes (or future provers) while keeping ordinary compiles fast via decidable Axes 1–4 checking.
- **Strict content-addressed cache keys:** Directly prevents the stale-proof-cache soundness hole seen in proof-carrying compilers where changed dependencies or unfolding flags reused invalid proofs.
- **Three opt-in dialects:** Balances Rust-like compile speed (`local`) with proof-carrying elision (`contract`) and full critical-path assurance (`total`) without paying full formal cost everywhere.
- **Pinned statistical receipts:** Laptops exhibit turbo boost, thermal throttling, P/E-core asymmetry, and OS jitter; recording `[min, max]` + `p50`/`p99` over `N` pinned runs makes `Measured` / `Grounded` checks honest and reproducible.
