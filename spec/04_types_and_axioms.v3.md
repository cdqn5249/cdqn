# Spec 04 — Type System, Classified Core Laws (`A1–A9`) & Derived Bounds

- **File:** `spec/04_types_and_axioms.v3.md`
- **Version:** `v3`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,350` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/04_types_and_axioms.v2.md`
- **Depends On:** `spec/00_index.v2.md`, `spec/01_scope_and_epistemics.v2.md`, `spec/03_carrier_and_numerics.v2.md`

## 1. 5-Axis Graded Linear Capability Type
Every `qir` card carries `%v : Val @ Supp [Caps] { Fuel, Dep, τ, Spec, Ev }`:
1. **`Val`:** `Bit<n>`, `UInt<n>`, `Int<n>`, `Scaled<β,z>`, `Rat`, `Mod<p,k>`, `ExactReal`, `Bool3`, structs, `Variant`, `Tensor`.
2. **`Supp`:** `supp ⊆ S`, `src, dst : NodeID` (mapped via `site : NodeID → S`; exempt for unit `I`).
3. **`Fuel`:** Consumable budgets `(steps_max, W_max, T_max, recovery_max)` + high-water ceilings `(b_max, z_max)` + durable `F_total`.
4. **`Caps / Dep / τ`:** permitted ops (`Fuse`, `Share`, `RelaySign`, `ThresholdOp`, target caps), `AnchorID` set via `→_dep`, and relay-hop token `τ = (epoch, seq)` (affine on wire/relay hops only; local `→_dep` fan-out and `Share` mint fresh tokens).
5. **`Spec` & `Ev`:** optional `[min, max]`, `r == 0`, `W(n) ≤ g(n)`, `φ` laws; `Ev ∈ {Proved, Measured, Grounded, TrustedRoot(id_set), Unproved, Refuted}` (never trusted from `QNL:SRC:1`).

- **Decidability & erasure:** Axes 1–4 are decidable every compile; Axis 5 requires kernel witnesses and/or `*.qnl.receipt`. Inside trusted cores, types erase to untyped `Bit<n>`; thin tags survive only at trust, DMA/NoC, isolation, and wire boundaries.

## 2. Core Laws (`A1–A9` — True Epistemic Classification)
Stable IDs `A1–A9` are preserved for cross-spec references; **not all are pure axioms**:

### A. Pure Algebraic Axioms & Definitions *(coherence check only)*
1. **`A1` — Unit Law `[AXIOM]`:** `I ▷ X = X ▷ I = X ⊗ I = I ⊗ X = X`.
2. **`A7` — Dependency Anchor `[DEF]`:** `Anchor(%a)` iff `Down_dep(%a) = { %v : %a →_dep+ %v }` has `|Down_dep(%a)| ≥ m (m ≥ 2)` and removing `%a` breaks a required input of every `%v ∈ Down_dep(%a)`. Refresh invalidates only `Down_dep(%a)`.

### B. Provable Theorems *(must be derived, never assumed free)*
3. **`A5` — Local Transform Bounds `[THEOREM]`:** For `f` confined to `{s}`: (i) Data Processing `H(f(X)) ≤ H(X)`; (ii) if `f` is invertible/lossless, `H(f(X)) = H(X)` and `f` cannot shrink `γ(A)`.
4. **`A8` — Capability Non-Expansion `[THEOREM]`:** Composition only preserves or narrows `Caps`; only `*.qnl.profile`/hardware roots mint initial caps. Must be **proved by induction** over every `qir:v1` opcode rule and enforced in `qnlangc`.

### C. Empirical Cost Hypotheses *(must be reconciled via `*.qnl.receipt`)*
5. **`A2` — Subadditive Work `[HYPOTHESIS]`:** `W(X ▷ Y) ≤ W(X) + W(Y)` and `W(X ⊗ Y) ≤ W(X) + W(Y)`. Real silicon can violate this (cache thrashing, page faults, allocation spikes); breaches mark the anchor `Refuted`.
6. **`A3` — Contention-Safe Span `[HYPOTHESIS]`:** `T(X ▷ Y) ≤ T(X) + T(Y)` and `max(T(X), T(Y)) ≤ T(X ⊗ Y) ≤ T(X) + T(Y)` (`max` only when contention-free). Lock spin, throttling, or preemption breaches mark the anchor `Refuted`.
7. **`A4` — Single-Source Sharing Floor `[HYPOTHESIS]`:** For `supp(X) = {s₀}`, `W(Δ_A(X)) ≥ H(X) · γ(A ∪ {s₀})` (no-op if `A ⊆ supp(X)`). Requires true incompressible `H` and `W(e) ≥ H · d(e)`.

### D. Protocol & Implementation Rules *(enforced by code + tests)*
8. **`A6` — Endpoint, Epoch & Routing `[RULE]`:** Snapping `X ▷ Y` at relay `r` requires `dst(X) = r = src(Y)` and `τ_in(X, r) ≺ τ_out(Y, r)` on `r`'s clock. Stale epochs rejected/isolated in labeled union merges (`G₁ ∪ G₂` merges matching `id_a` iff key & `site(id_a)` agree). Hub choice checks `W(a→h)+W(h→b) ≤ W(a→b)` within `T_max`, subject to `W(e) ≥ H · d(site(u), site(v))`.
9. **`A9a` — Wire Split & Stripping `[RULE]`:** Local `qir` checks plain `τ`; public wire strips cards, quantizes envelopes, and sends epoch-scoped blinded tags with bounded dedup windows (blind relays never claim to check `≺`).

### E. Falsifiable Security Assumptions *(never axioms)*
10. **`A9b` — Secrecy & Hardness `[ASSUMPTION]`:** IT secrecy holds strictly for `< k` threshold shares (counting theorem over private authenticated channels). PUF stability, `PRF`, hybrid KDF, and inversion hardness (`λ`) are falsifiable computational assumptions, decoupled from linear cut floors. *(Optional extended wire/crypto specs live outside this `PUBLIC` core.)*

## 3. Derived Results (Conditional on Class C Hypotheses + Preconditions)
- **Idealized Multicast:** Under `H(X) > 0`, tight `A4` equality, and `W(s₀→s_i) = H(X)·d(site(s₀), site(s_i))`, sharing across `k` sites beats unicast **iff** `γ({s₀,…,s_k}) < Σ d(site(s₀), site(s_i))`.
- **Work–Span Envelope:** `W(G) ≤ Σ W(%v)`; `max_π Σ_{v∈π} T(%v) ≤ T(G) ≤ Σ_{v∈V(G)} T(%v)` (`max_π` upper bound holds only when contention-free).
- **Cut Floor:** Across any cut separating single source `s₀` from `A` (no site on `A`'s side initially holding the `B` bits), `W(G) ≥ B · γ(A ∪ {s₀})`.

## Why We Do It This Way
- **Explicit `[AXIOM]`/`[DEF]`/`[THEOREM]`/`[HYPOTHESIS]`/`[RULE]`/`[ASSUMPTION]` tags (`v3` fix):** Calling `A1–A9` bare "axioms" blurred pure definitions, provable type theorems (`A5`, `A8`), silicon-falsifiable cost hypotheses (`A2`–`A4`), protocol rules (`A6`, `A9a`), and crypto conjectures (`A9b`). Explicit tagging stops hidden unproved obligations or unmeasured hardware assumptions.
- **Stable `A1–A9` IDs preserved:** Avoids breaking cross-references across Specs `00`–`15`.
- **Retains all `v2` fixes:** `I ⊗ X = X`, single-source `A4`/Cut Floor, lossless `A5`, contention-safe `A3`/Span, ideal multicast `iff`, affine wire `τ`, `PUBLIC` self-containment.
