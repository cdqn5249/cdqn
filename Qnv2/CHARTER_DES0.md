# `cdqn des0` v0.1 — Theory Charter (Language-Neutral)

| Field | Value |
|---|---|
| Identity | `cdqn des0` v0.1 |
| Status | `CANDIDATE` working hypothesis under **Axiom 13** |
| Baseline | Qnv1 frozen at annotated tag `qnv1-archive`, commit `8230484d1660f67b7ce52e2b840a0a47cf294325` |
| Normative references | `docs/simemp.md` v1.5.1 and `docs/boc.md` v0.4.8 |
| Implementation language | **`TBD / UNRESOLVED`** — not locked to Rust, Python, or any other language |
| First portable target candidate | `Wasm` (candidate, not yet normative) |
| Network candidate | `UDP` / `QUIC` semantics in place of `HTTP` / `HTTPS` semantics (candidate, not yet normative) |

This charter is a language-neutral theory artifact. It adds no code, no build system, and no new glossary entries. Under Axiom 13 it is a new versioned artifact; it does not mutate Qnv1, `docs/simemp.md`, `docs/boc.md`, or any earlier receipt or table.

## 1. Core paradigm: IR-as-Law, not IR-as-Pipeline

`des0` treats an intermediate representation as a **law to be verified**, not as a compiler pipeline stage that is trusted because it was produced by an accepted front end. The semantic core is a small, canonical, deterministic verifier and its finite datum law; lowering, optimization, and transport are unverified transformations whose outputs must still satisfy the law.

The candidate architecture has five layers, `L0`–`L4`:

| Layer | Candidate scope | Verification posture |
|---|---|---|
| `L0` | Physical and substrate model: finite widths, ordered memory tiers, barriers, bounded channels, hardware entropy sources | Measured/local parameters, never silently promoted into `H_pub` |
| `L1` | Datum and arithmetic law: the `Qn` datum, finite widths and scales, Euclidean division witness, commitments | Deterministic, checked, fail-closed |
| `L2` | Minimal instruction/verifier law: roughly 21 operations, a **single tiny deterministic verifier** | The trust anchor; verifier language **`TBD / UNRESOLVED`** |
| `L3` | Refinement and temporal law: `z -> z+1` zoom refinement, explicit-frame logical epochs, DCC profiles | Refusals over implicit accommodation |
| `L4` | System integration: causal frames, fences, receipts, replay, transport and durability profiles | Measured cost receipts plus exact semantic replay |

The single L2 verifier is deliberately language-neutral at this stage. Its implementation language is explicitly **`TBD / UNRESOLVED`**; no assumption is made that it will be Rust, Python, C, WebAssembly, or any other language. `Wasm` is recorded only as the first portable **target candidate**. Likewise, `UDP`/`QUIC` is a **network candidate** for replacing `HTTP`/`HTTPS` semantics, not a frozen binding.

## 2. Six physics-grounded post-CMOS axes

The six axes are finite, explicit, and locally adaptable. Native local adaptation is bound through the triple `(contract_id, binding_version, tagged_ref)`, so a local choice is identified by contract identity, binding version, and a tagged reference rather than by hidden global state.

| Axis | Post-CMOS physical constraint | `des0` law | Local adaptation |
|---|---|---|---|
| 1 | Finite storage and precision | Finite state `(bits, scale=(z, r))`: width `w` bounds values, `z` is explicit zoom level, `r` is bounded residual/remainder | `(contract_id, binding_version, tagged_ref)` selects declared widths/scales |
| 2 | Bounded control and termination | Bounded control `(steps, halt)`: every execution has a declared step bound and explicit halt/return; no unbounded control is admitted | Contract binds step ceilings and halt obligations |
| 3 | Costly, ordered memory hierarchy | Ordered tiers `T0..Tk`; transfers are **software-visible** on opaque-cache CPUs and charged by explicit tier rules | Binding names tier set and move-cost table |
| 4 | Causal persistence is expensive and ordered | Append-only causal frames plus explicit `fence`; no implicit reordering or in-place mutation of history | Binding selects frame boundary and fence placement |
| 5 | Communication is bounded and noisy | Bounded noisy channels: finite message bounds, explicit loss/retry/timeout treatment; `UDP`/`QUIC` are the candidate transport basis | Binding declares channel bounds and retry/error policy |
| 6 | Cryptographic agility after quantum risk | Commitments carry `alg_tag` (PQC-agile); algorithm selection is explicit and versioned | Binding fixes accepted `alg_tag` set via `tagged_ref` |

## 3. Two-role hashing rule (`arXiv:2612.15100`)

`des0` separates public canonical history from local dynamic reuse:

1. **Canonical role — `H_pub` and lineage.** The canonical commitment `H_pub` and all `lineage` links are deterministic and computed from canonical bytes only. There is **no random seed**, no wall-clock timestamp, and no local hardware state in `H_pub`.
2. **Dynamic local role — `Q(reuse)`.** Dynamic reuse tables `Q(reuse)` are hardware-seeded using `RDRAND`/`RDSEED` where available (or another explicitly declared local source). They are **quarantined** from `H_pub` and from the work account `U`: a local reuse-table hit may not change public semantic identity or silently reduce charged work.

**No `ETH`/`SETH` asymptotic dependence.** The security and cost arguments are finite and explicit; they do not rely on asymptotic expected-time or super-polynomial/exponential hardness assumptions. Finite bounds are stated directly and checked fail-closed.

## 4. The `Qn` datum (`des0-math-0`)

The minimal four-dimensional core of a `Qn` value is:

| Dimension | Components | Meaning |
|---|---|---|
| Value | `(v, w)` | Signed/unsigned finite value `v` in a declared bit width `w`; validity is the union `[-2^(w-1), 2^w - 1]` for `w` in `1..=127` |
| Precision/scale | `(z, r)` | Explicit zoom level `z` and bounded remainder/scale residual `r` |
| Tier | `T_i` | Ordered memory tier index (`0..=5` in the `des0-ref-0` baseline) |
| Accounting | `(U, tau)` | Work `U` and span `tau` are separate quantities; `U` need not equal `tau` (parallel join sums work and takes max span) |

A concrete datum also carries a composed `shape` (width, zoom, tier, structural tags) and a **boundary-only** `lineage` reference. Only boundary events may create lineage entries; interior arithmetic does not mint implicit lineage.

Additional laws:

- **Static erasure rule.** A component that is declared erased/absent is fixed statically; it cannot be resurrected at runtime or inferred implicitly. Erasure is recorded, never silently defaulted.
- **Span-vs-work split.** `U` and `tau` are both tracked and never conflated: sequential operations add to both; parallel join sums `U` and takes `max(tau)`.
- **Reuse and bypass.** `Q(bypass)` performs the direct computation; `Q(reuse)` is **handle-gated** (a valid handle is required before reuse) and witness-checked, never an unchecked cache read.
- **Witness-checked `DIV_EUC`.** Euclidean division accepts only a witness `(a, b, c, r)` with `b != 0`, `r < |b|`, and `a == b*c + r` (checked arithmetic); invalid witnesses, division by zero, and width overflow reject fail-closed with typed errors.
- **Frame/commit batching.** Multiple mutations may be batched into one explicit frame/commitment, but the batching boundary is visible and charged; no hidden coalescing changes semantic results.
- **Falsifiable `Price_tier` conjecture (`des0-math`).** The candidate `Price_tier` conjecture states that declared tier prices bound the observed work/span trade-off under the stated finite profile. It is intentionally falsifiable by measured receipts. `U_rev` (reverse/uncompute work) and `U_erase` (erasure work) are deferred to a later version and are not assumed in v0.1.
- **Optional future `L1` adapter.** Ozaki-II and CRT (Chinese Remainder Theorem) are noted only as optional future `L1` arithmetic adapters. No hardcoded `FP64` representation is assumed by the core law.

## 5. Minimal L2 reference law (~21 operations)

The candidate L2 instruction law is closed at **21 operations** in five groups:

| Group | Operations | Count |
|---|---|---:|
| Arithmetic/bitwise | `CONST`, `ADD`, `SUB`, `MUL`, `DIV_EUC`, `AND`, `OR`, `XOR`, `SHIFT`, `CMP` | 10 |
| Control | `BR`, `JMP`, `HALT/RET` | 3 |
| Frame/memory | `ALLOC_FRAME`, `LOAD`, `STORE`, `MOVE` | 4 |
| Communication/commitment | `HASH`, `SEND`, `RECV` | 3 |
| Contract assertion | `ASSERT_CONTRACT` | 1 |
| **Total** | | **21** |

Pre-reserved law outside the 21 ordinary operations:

- **Receipt sealing** is pre-reserved: canonical receipt payload construction and `H_pub` sealing are fixed law, not ad-hoc extension opcodes.
- **`op_id` idempotency** is pre-reserved for recovery and reservation checkpoints: replaying an operation with the same `op_id` must not double-charge work or re-debit a budget. This follows the BOC atomic reservation discipline.

`MOVE` is explicitly charged by the symmetric tier matrix `MOVE_COST[from][to] = max(latency[from], latency[to])` over the declared tier latency table. **`qn_move` accumulation rule:** **a move MUST add `move_delta` to the prior `u_work` and `tau_span`; it must NEVER reset either accumulator.** The M0 receipt confirms this on `PASS1_ADD_MUL_MOVE`, where the moved state has `U = 0 + 158 = 158` and `tau = 0 + 158 = 158`. Future verifier implementations are bound by this accumulation rule.

## 6. Two-level DCC profiles

A DCC profile is two-level:

1. **Contract-level profile** — the declared, contract-owned constraints (`contract_id`).
2. **Binding-level profile** — the locally bound adaptation (`binding_version`, `tagged_ref`).

Profile composition is the **monotone meet** on the constraint lattice. **`unset` is the top element** (no constraint); combining profiles can only add constraints or keep them, never weaken or silently widen them. The effective profile is the meet of the contract and binding levels, and every effective parameter is traceable to its binding. Conflicts reject fail-closed rather than choosing a permissive default.

## 7. Five explicit-frame logical-epoch temporal patterns

All temporal patterns are driven by an **explicitly stored logical epoch in the frame**. They do not rely on hidden wall-clock timers, ambient mutable state, or implicit retries. A transition without a committed frame/epoch is not a transition.

| Pattern | Explicit-frame logical-epoch law (candidate) | Fail-closed posture |
|---|---|---|
| **Circuit Breaker** | Frames carry `(state, epoch, failure_count)`; open/half-open/closed transitions require an explicit commit and epoch increment | Unknown or stale epoch remains open/rejects; no implicit reset |
| **Hysteresis** | Threshold comparisons use declared finite bounds in the frame; both trip and release thresholds are explicit | Missing threshold or ambiguous boundary rejects; no silent default threshold |
| **Bulkhead + Lease** | Each bulkhead has a bounded slot count; every lease carries `(lease_id, epoch, expiry_bound)` in the frame | Expired/unknown/stale lease rejects; lease never silently auto-renews |
| **Fallback Staircase** | Ordered fallback levels are declared in the profile; a fallback step is legal only in the same or higher committed epoch and only downward | Unauthorized or cyclic fallback rejects; no unbounded retry loop |
| **Shadow Switch** | Shadow and primary paths are explicitly tagged; promotion/suppression occurs only by a committed frame transition with an `op_id` | Split/ambiguous mode rejects; shadow output cannot silently become canonical |

## 8. Layered SIMEMP Tier-1 + BOC Tier-2 and two-channel falsifiability

- **SIMEMP Tier-1 (semantic channel).** Deterministic exactness is checked by reproducing the canonical payload bytes and `H_pub` (for M0, SHA-256 over the canonical 1792-byte UTF-8 payload). This channel is exact equality, not statistical sampling.
- **BOC Tier-2 (cost/accounting channel).** Costs are declared as one-sided bounds under the stated profile: operations, tier latencies, move costs, work `U`, and span `tau` must satisfy the declared bound constraints. A candidate receipt is falsified if an observed lower bound exceeds an asserted upper bound, or if an asserted lower bound is contradicted by observation; wall-clock timings may be recorded for evidence but are excluded from `H_pub`.

A receipt passes only when both channels pass. Community submissions use the language-neutral schema in `receipts/community/README.md`; any language or host may submit, and an independent replay can falsify a receipt.

## 9. Concordance with established science

| Established body of work | Role in `des0` | Finite-bound / law constraint |
|---|---|---|
| Finite rings and Euclidean division, CRT | `DIV_EUC` witness (`a = b*c + r`, `0 <= r < |b|`), bounded widths `(v,w)`; CRT is an optional future L1 adapter | All arithmetic finite and checked; no unbounded integer model |
| Interval arithmetic | Sound enclosure in `(z, r)` scale/remainder and explicit finite bounds | Refinement requires positive `delta_u`; no free precision gain |
| Hong–Kung, BSP, ATG scheduling/communication lower bounds | Justifies explicit tier/move costs, communication bounds, and `(U, tau)` accounting | Bounds are profile-relative and falsifiable by receipts |
| Work–span and graded coeffects | `(U, tau)` tracking, sequential accumulation, parallel join (`U = U_a + U_b`, `tau = max(tau_a, tau_b)`) | No implicit effect hiding; spans and work are both explicit |
| Shannon information bounds, Merkle commitments, Proof-Carrying Code (PCC) | Bounded frame/channel capacity, lineage commitment structure, and a tiny verifier that checks proofs/contract assertions | Finite message bounds and explicit `alg_tag`; no asymptotic hardness dependence |
| Control theory | Bounded control `(steps, halt)`, liveness/temporal patterns with explicit logical epochs (breaker, hysteresis, leases, fallback, shadow) | Stability/safety by explicit state and committed transitions, not ambient timers |

## 10. M0 receipt status and open items

- Canonical M0 payload: `Qnv2/receipts/m0-des0-math-0.json` (1792 bytes, UTF-8, no trailing newline).
- `H_pub = sha-256:efc34e6ec67424daa24a4821dba3cf27154fc3c1b45a9ad929ce6c9a0d479b43`.
- All 9 M0 cases pass (5 positive, 4 fail-closed).
- Open items: `T_vram` is `UNRESOLVED`, `wifi_rtt_loss` is `UNRESOLVED`, and the verifier implementation language remains **`TBD / UNRESOLVED`**. Future verifier implementations must preserve the `qn_move` accumulation rule above.
