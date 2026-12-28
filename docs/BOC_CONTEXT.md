# BOC Policy & Overall Project Context Complement

- **Visibility:** `PUBLIC` (zero local paths, secrets, or gitignored data)
- **Updated:** `2026-12-28`
- **Purpose:** Durable context complement for contributors and AI agent sessions working on `cdqn` (`Qn` / `Qm`).

## 1. Best of Choices (`BOC`) Policy
When choosing between valid implementation or specification options:
1. Choose the option that best preserves or improves **`Qn` universe consistency**.
2. Among those, choose the **most explicit** option (zero implicit casts, zero hidden assumptions, deterministic traps/halting).
3. If still undecidable, choose by **dependency priority** (specs before proofs/implementations; foundation layers before extensions).

## 2. Verified `Qn` Universe Roots
- **Spec depth-0 roots (`Spec 03 v2`, `Spec 04 v3`):**
  1. Metric/unit structure `(S, d, γ, u₀ = 1)` with `site : NodeID → S`.
  2. Unit entity `I` (`supp = ∅`, `b = H = W = T = 0`, no `τ`) and `A1 [AXIOM]` (`I ▷ X = X ▷ I = X ⊗ I = I ⊗ X = X`).
  3. Scale quantum `u_z = β^(-z)·u₀` (`β = 2` internal, `10` display) generating `Scaled[β,z]`, `Rat`, `ExactReal` (`k_hi - k_lo ≤ 2`, `Bool3`), and `Mod[p,k]` (`Spec 19 v1`).
- **Lean 4 (`proofs/`):** Pure `Init` (zero `axiom` declarations, checked externally on `live.lean-lang.org` v4.38.0-rc2; Lean not required locally). Zero-dependency roots: `Ev`, `Cost`, `Caps`, `Cap`, `Opcode`, `SpGraph`, `PureExpr`, `Reach`.

## 3. Architectural & Terminology Decisions
- **`Anchor` = `A7` only:** Data-dependency dominance node (`Down_dep(%a)`, `|Down_dep(%a)| ≥ m ≥ 2`, `Spec 04 v3` §2.A.2). Competing `anchor` term discarded for future `Qnn`.
- **Human UI deferred (pure `qnlang` only):** No HTML/JS/browser renderer. Once `qnlangc` matures, UI layout/rendering will be pure `Qn → Qn` code; only a minimal `Caps`-gated sink (`Spec 16 v2` host I/O `0x30–0x33`) touches TTY/framebuffer.
- **Built-in agent docs in `exposer`:** Offline `guide` and `op-sig [name]` plain text live in `exposer.rs` (not `checker`, no separate `archivist` tool).
- **Non-replayable `(τ, steps, W, T)` (`Spec 20 v1`):** Security target is unforgeable monotonic accounting and anti-replay freshness—not deterministic aperiodicity as crypto. Silicon timing/cache/DVFS leaks stay empirical via `*.qnl.receipt` (`A2`/`A3` `[HYPOTHESIS]`, `A9b` `[ASSUMPTION]`).
- **`qir` & `qnlangc` maturity:** Neither frozen nor self-bootstrapping yet (Stage-0 is Rust `1.100.0`, zero external crates, `#![forbid(unsafe_code)]`).
- **Immutability, caps & visibility:** Never edit published `spec/*.v<M>.md` in place; supersede with `.v<M+1>.md` and update `spec/00_index.v2.md`. Every `spec/` file stays `≤ 1,500` tokens (`≤ 6,000` chars / `≤ 180` lines). Never add normative `PUBLIC → LOCAL` dependencies.
- **Known stale `Depends On` pins (future v-bumps):** `spec/02.v4` (`10.v1`→`v2`), `spec/03.v2` (`02.v2`→`v4`), `spec/13.v1` (`04.v2`/`10.v1`→`v3`/`v2`).

## 4. Compute-Efficiency Principles (Real Measurements Only)
1. **Amortize data movement & sharing** (`γ(A)`, `Up_dep` cache reuse, link floor `W(e) ≥ H(X)·d(e)`) before micro-optimizing scalar ops.
2. **Keep local places separate from global size** (`Mod[p,k]` / `v_p^k` vs `Scaled[β,z]` via explicit coupling invariants; avoid naive averages that break additivity).
3. **Approximate/modular work → exact O(k) recovery** (`ExactReal` zoom, CRT, Hensel lift, `lin_arith_cert`) measured on real hardware via `*.qnl.receipt`, not unverified asymptotic exponents.

## 5. Current Verified Baseline (as of `2026-12-28`)
- **Specs:** `00`–`20` active (`08` local-only), including:
  - `11_qir_opcodes_and_widths.v3.md`, `16_qir_binary_and_host_io.v2.md`, `17_opcode_type_signatures.v2.md` (`d3cac0a`, codifying `0x15 proj`, `0x22–0x2B Mod[p,k]`, `div_qr` `Overflow`, `Mod` `const_pool` prime ref, non-replay parity).
  - `18_wtc_proof_terms.v2.md` (`3d0dcfd`, `0x01–0x18`, `0x82` schema check).
  - `19_qm_mod_pk_and_coupling.v1.md` (`81cb236`).
  - `20_non_replayable_temporal_fuel.v1.md` (`413b252`).
- **Lean 4 (`proofs/`):** `qn_axioms_check.lean`, `qn_core_theorems_part1.lean`, `qn_core_theorems_part2.lean`, `qn_qm_mod_pk.lean` (`8b7a2a8`, 6 theorems verified clean on `live.lean-lang.org`; general CRT/full Hensel existence/primality not yet Lean-proved).
- **Stage-0 `src/` (`57/57` tests pass, `0 warnings` test & release):**
  - `M13a` (`699c72e`): `wtc.rs` + `expose_full.rs` synced to `Spec 18 v2`.
  - `M13b` (`0d94196`): `expose-full-demo [--receipt <path>]` disk receipt verification.
  - `M13c` (`264731b`): `runner.rs` `exec_qnl_structured` + `qm-demo` runs `examples/02` and `03` from disk.
  - `M14` (`73a332e`): `mod_pk.rs` + `mod-pk-demo` (`Spec 19` exact ops, Hensel, CRT, coupling checks).
  - `M15` (`6815d67`): `examples/04_mod_pk_hensel.qnl` wired through `runner.rs` via `crate::mod_pk` (`qm-demo` runs `ex02`–`ex04`).
  - `M16` (`55da29d`): offline `guide` (12 lines) and `op-sig [name]` inside `exposer.rs`.
  - `M17` (`982a9c9`): soundness fixes (`div_qr` `MIN/-1` `Trap::Overflow`, safe `eval_const`, `0 <= z <= 24`, `examples/03` `lit(16, z=4)`, checked `mul_one_scaled` equality).
  - `M18` (`d7b41df`): hardened `qir_bin.rs` (`Spec 11.v3/16.v2/17.v2`, `checked_count` OOM DoS cap, `MAX_REGION_DEPTH=32`, `Mod<p,k>` prime check, `OP_LOOP` `sub_region` validation).
- **Next candidates:** `M19` (`Spec 20` enforcement: `rule_revoked` + `cap=`/`fuel=`/`match` debit in `runner.rs`), Stage-1 `Bytes<N>` + `0x30–0x33` runtime ops, Lean CRT/full Hensel/Machin `π` proofs.
