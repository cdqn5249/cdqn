# Spec 04 — Type System, Axioms (`A1–A9`) & Derived Bounds

- **File:** `spec/04_types_and_axioms.v2.md`
- **Version:** `v2`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,300` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/04_types_and_axioms.v1.md`
- **Depends On:** `spec/00_index.v2.md`, `spec/01_scope_and_epistemics.v2.md`, `spec/03_carrier_and_numerics.v2.md`

## 1. 5-Axis Graded Linear Capability Type
Every `qir` card carries an inline type: `%v : Val @ Supp [Caps] { Fuel, Dep, τ, Spec, Ev }`.

1. **`Val`:** `Bit[n]`, `UInt[n]`, `Int[n]`, `Scaled[β, z]`, `Rat`, `Mod[p, k]`, `ExactReal`, `Bool3`, structs.
2. **`Supp`:** `supp ⊆ S`, `src, dst : NodeID` (mapped via `site : NodeID → S`; exempt for unit `I`).
3. **`Fuel`:** Split into **consumable budgets** `(steps_max, W_max, T_max, recovery_max)` and **high-water ceilings** `(b_max, z_max)` (plus durable outer ceiling `F_total`).
4. **`Caps / Dep / τ`:** permitted ops (`Fuse`, `Share`, `RelaySign`, `ThresholdOp`, target caps), `AnchorID` set via `→_dep`, and relay-hop token `τ = (epoch, seq)` (affine on wire/relay hops only; local `→_dep` fan-out and `Share` mint fresh per-hop tokens).
5. **`Spec` & `Ev`:** optional `[min, max]`, `r == 0`, `W(n) ≤ g(n)`, `φ` laws, tagged `Proved | Measured | Grounded | TrustedRoot(id_set) | Unproved | Refuted` (never trusted from raw `*.qnl`).

- **Decidability & erasure:** Axes 1–4 are decidable and checked every compile by `qnlangc`; Axis 5 requires kernel witnesses and/or `*.qnl.receipt`. Inside trusted cores, full types erase to untyped `Bit[n]` ops; thin tags survive only at trust, DMA/NoC, memory-isolation, and wire boundaries.

## 2. Core Axioms (`A1–A9`)
1. **A1 (Unit):** `I ▷ X = X ▷ I = X ⊗ I = I ⊗ X = X`.
2. **A2 (Subadditive Work):** `W(X ▷ Y) ≤ W(X) + W(Y)` and `W(X ⊗ Y) ≤ W(X) + W(Y)`.
3. **A3 (Contention-Safe Span):** `T(X ▷ Y) ≤ T(X) + T(Y)` and `max(T(X), T(Y)) ≤ T(X ⊗ Y) ≤ T(X) + T(Y)` (equals `max` only when contention-free).
4. **A4 (Single-Source Sharing Floor):** When **`supp(X) = {s₀}`**, disseminating `X` across `A ⊆ S` obeys `W(Δ_A(X)) ≥ H(X) · γ(A ∪ {s₀})` (no-op if `A ⊆ supp(X)`).
5. **A5 (Local Transform Bounds):** For any transform `f` confined to `{s}`: (i) **non-expansion** (data processing): `H(f(X)) ≤ H(X)`; (ii) **lossless non-contraction**: if `f` is invertible/information-preserving, `H(f(X)) = H(X)` and `f` cannot shrink `γ(A)`.
6. **A6 (Endpoint, Epoch & Routing):** Snapping `X ▷ Y` at relay `r` requires `dst(X) = r = src(Y)` and `τ_in(X, r) ≺ τ_out(Y, r)` on `r`'s clock (Spec 03 §3). Stale/pre-reboot epochs are rejected/isolated during **labeled union merges** (`G₁ ∪ G₂` merges matching `id_a` nodes iff public key and `site(id_a)` match; conflicting edges are rejected; disjoint partitions form disjoint unions). Hub routing uses `W(a→h) + W(h→b) ≤ W(a→b)` within `T_max`, subject to `W(e) ≥ H(X) · d(site(u), site(v))`.
7. **A7 (Dependency Anchors):** `Anchor(%a)` iff `Down_dep(%a) = { %v : %a →_dep+ %v }` has size `≥ m (m ≥ 2)` and removing `%a` breaks a required input of every `%v ∈ Down_dep(%a)`. Anchor refresh invalidates only its `Down_dep` cone.
8. **A8 (Capability Non-Expansion):** Composition only preserves or narrows `Caps`; only `*.qnl.profile` / trusted hardware roots mint initial capabilities.
9. **A9 (Wire Split & Security Boundary):** Local `qir` verifies plain `τ`; public wire strips cards, quantizes envelopes, and carries epoch-scoped blinded tags with bounded dedup windows (blind relays never claim to verify `≺`). Information-theoretic secrecy applies strictly to threshold shares (`< k`); PUF, `PRF`, hybrid KDF keys, and inversion hardness (`λ`) are explicit computational assumptions, separate from linear cut floors. *(Optional extended wire/crypto profiles live outside this `PUBLIC` core.)*

## 3. Core Derived Results (Explicit Preconditions)
- **Idealized Multicast Condition:** Under ideal metric costs (`H(X) > 0`, tight `A4` equality `W(Δ_A(X)) = H(X) · γ(A ∪ {s₀})`, and `W(s₀→s_i) = H(X) · d(site(s₀), site(s_i))`), sharing across `k` sites beats unicast **iff** `γ({s₀, s₁, …, s_k}) < Σ d(site(s₀), site(s_i))`.
- **Work–Span Envelope:** `W(G) ≤ Σ W(%v)`. Span obeys `max_π Σ_{v∈π} T(%v) ≤ T(G) ≤ Σ_{v∈V(G)} T(%v)` (equals the critical-path `max_π` upper bound **only when contention-free**). Savings come from `A2` fusion or multicast, never `A4` itself.
- **Cut Floor:** Across any cut separating single source `s₀` from consumer set `A` where **no site on `A`'s side initially holds the `B` shared incompressible bits**, `W(G) ≥ B · γ(A ∪ {s₀})`.

## Why We Do It This Way
- **Left parallel unit `I ⊗ X = X` (`v2` fix):** Completes the monoidal identity law without silently assuming `⊗` is commutative.
- **Single-source `A4`/Cut Floor + lossless `A5` (`v2` fix):** Partial overlap `A ∩ supp(X) ≠ ∅` lets a nearer holder relay below `γ(A ∪ {s₀})`, and lossy transforms legitimately shrink `H(X)`.
- **Contention-safe Work–Span + ideal multicast `iff` (`v2` fix):** Removes `v1` contradictions with `A3` contention and decoupled link costs `W(e)`.
- **Define labeled union merge & affine `τ` scope (`v2` fix):** Makes `A6` self-contained and allows `Anchor` `→_dep` fan-out without violating relay-hop `τ` linearity.
- **Keep `A9` self-contained (`v2` fix):** Avoids a hard `PUBLIC → LOCAL` dependency on draft Spec 08.
