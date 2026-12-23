# Spec 04 — Type System, Axioms (`A1–A9`) & Derived Bounds

- **File:** `spec/04_types_and_axioms.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,150` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v1.md`, `spec/01_scope_and_epistemics.v1.md`, `spec/03_carrier_and_numerics.v1.md`

## 1. 5-Axis Graded Linear Capability Type
Every `qir` card carries an inline type (never a separate abstraction layer):

`%v : Val @ Supp [Caps] { Fuel, Dep, τ, Spec, Ev }`

1. **`Val`:** `Bit[n]`, `UInt[n]`, `Int[n]`, `Scaled[β, z]`, `Rat`, `Mod[p, k]`, `ExactReal`, `Bool3`, structs.
2. **`Supp`:** `supp ⊆ S`, `src, dst : NodeID` (exempt for unit `I`).
3. **`Fuel`:** `(steps_max, W_max, T_max, b_max, z_max) ∈ ℕ⁵` (plus cumulative `F_total` for durable flows).
4. **`Caps / Dep / τ`:** permitted ops (`Fuse`, `Share`, `RelaySign`, `ThresholdOp`, target caps), `AnchorID` set via `→_dep`, affine/linear token `τ = (epoch, seq)` (consumed at most once per relay step).
5. **`Spec` & `Ev`:** optional `[min, max]`, `r == 0`, `W(n) ≤ g(n)`, `φ` laws, tagged `Proved | Measured | Grounded | Unproved`.

- **Decidability split:** Axes 1–4 are strictly decidable and checked on every compile by `qnlangc`. Axis 5 requires explicit proof witnesses (deterministic kernel) and/or signed receipts (`*.qnl.receipt`).
- **Hardware erasure:** Inside trusted cores, full Qn types erase down to untyped `Bit[n]` register/ALU ops. Thin metadata tags survive only at trust, DMA/NoC, memory-isolation, and wire boundaries.

## 2. Core Axioms (`A1–A9`)
1. **A1 (Unit):** `I ▷ X = X ▷ I = X ⊗ I = X`.
2. **A2 (Subadditive Work):** `W(X ▷ Y) ≤ W(X) + W(Y)` and `W(X ⊗ Y) ≤ W(X) + W(Y)`.
3. **A3 (Contention-Safe Span):** `T(X ▷ Y) ≤ T(X) + T(Y)` and `max(T(X), T(Y)) ≤ T(X ⊗ Y) ≤ T(X) + T(Y)` (equals `max` only when contention-free).
4. **A4 (Single-Source Sharing Floor):** Disseminating `X` from `{s₀}` across `A ⊆ S` obeys `W(Δ_A(X)) ≥ H(X) · γ(A ∪ {s₀})` (no-op if `A ⊆ supp(X)`).
5. **A5 (Local Non-Expansion):** Any transform confined to `{s}` cannot shrink `γ(A)` or incompressible entropy `H(X)` (compression removes only redundant `b(X) - H(X)`).
6. **A6 (Endpoint, Epoch & Routing):** Snapping `X ▷ Y` at relay `r` requires `dst(X) = r = src(Y)` and `τ_in(X, r) ≺ τ_out(Y, r)`. Stale or pre-reboot epochs are rejected/isolated during labeled union merges. Relay choice uses effective link cost `W(a→h) + W(h→b) ≤ W(a→b)` within `T_max` and empirical betweenness/frequency.
7. **A7 (Dependency Anchors):** `Anchor(%a)` iff `Down_dep(%a) = { %v : %a →_dep+ %v }` has size `≥ m (m ≥ 2)` and removing `%a` breaks a required input of every `%v ∈ Down_dep(%a)`. Anchor refresh invalidates only its `Down_dep` cone.
8. **A8 (Capability Non-Expansion):** Composition may only preserve or narrow `Caps`; only `*.qnl.profile` / trusted hardware roots mint initial capabilities.
9. **A9 (Wire Split & Security Boundary):** Local `qir` verifies plain `τ`; public wire strips cards, quantizes envelopes, and carries epoch-scoped blinded tags with bounded dedup windows (details in `08_security_and_wire.v1.md`). Information-theoretic secrecy applies strictly to threshold shares (`< k`); PUF, `PRF`, hybrid KDF keys, and inversion hardness (`λ`) are explicit computational assumptions, separate from linear cut floors.

## 3. Core Derived Results
- **Multicast Condition:** Sharing from `s₀` across `k` sites beats unicast iff `γ({s₀, s₁, …, s_k}) < Σ d(s₀, s_i)`.
- **Work–Span Envelope:** `W(G) ≤ Σ W(%v)` and `T(G) ≤ max_π Σ_{v∈π} T(%v)`. Strict work savings come from proven fusion (`A2`) or multicast (`γ < Σ d`), never from `A4` itself.
- **Cut Floor:** Across any cut separating producer `s₀` from consumer set `A` all needing `B` shared incompressible bits, `W(G) ≥ B · γ(A ∪ {s₀})`.

## Why We Do It This Way
- **Erase types inside cores:** Silicon registers are untyped `Bit[n]` flip-flops; keeping high-level tags on every ALU op wastes area and power. Only trust boundaries need runtime tags (like CHERI capabilities / MMU bits).
- **Contention-safe `A3`:** Writing `T(X ⊗ Y) = max(...)` falsely assumes infinite bus/link bandwidth; adding `≤ T(X) + T(Y)` makes `A3` sound on real contended SoCs and networks.
- **Drop Union-Closed Sets hub heuristic from `A6`:** The ~38.2% bound guarantees *some node* (often a popular endpoint), not necessarily a *relay*, and real route caches are not union-closed.
- **Decouple `W` from symmetric `d` in `A6`:** Under the triangle inequality, `d(a,h) + d(h,b) ≥ d(a,b)`, so hub routing only triggers when effective `W` (congestion/batching/asymmetry) differs from raw `d`.
- **Root capability exemption in `A8`:** Without letting `*.qnl.profile`/hardware roots mint initial caps, zero-input programs could never acquire capabilities.
- **Separate linear cut floor from crypto hardness (`A9`):** A communication lower bound `B · γ(A)` is linear in `B`, not exponential in security parameter `λ`, so it cannot prove cryptographic inversion hardness.
