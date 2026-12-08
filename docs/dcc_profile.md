---
layout: page
title: DCC Profile Registry & Monotonic Attenuation (Candidate Specification)
description: Candidate (not promoted) named DCC profile registry, profile composition by meet, Q(dcc) header mapping, contract_tag binding, and Q(rsi) OptCap boundary.
nav_exclude: true
version: v0.1.0-draft.3
updated: 2026-12-08
---

# DCC Profile Registry & Monotonic Attenuation

- **Version:** `v0.1.0-draft.3`
- **Status:** **Candidate Specification — Not Promoted**; QnLang `[PENDING]`, QnIR `[PENDING]`.
- **Date:** 2026-12-08
- **Authority:** `docs/simemp.md` §1 (Dependencies Determinism `H(S_t | D(S_t)) = 0`), §4.3 (DCC = Dependencies, Constraints, Capabilities; structural indirection; telemetry schema), §4.4 (Layer-0 Hardware Telemetry Envelope, two-axis consequentiality), §7 (BOC two-stage); `docs/boc.md` §1.1 (provisional status / Qn artefact precedence), §2 (invocation domain), §7 (Tier-2 metrics, `ImplicitDeps = 0` at sealed gateway); `docs/qnlang.md` §2.1, §4 (`Q(dcc)`, `contract_tag`), §6.2 Gates 1–14, §7.1–§7.3; `docs/qnPrimitive.md` §1.15/§5.9 (`κ_dcc`, `κ_t`, Axiom 13/14).

This page is a **new versioned artifact** under Axiom 13 (versioning creates a new immutable artifact; no in-place mutation of predecessors) and Axiom 14 (unverified candidates are explicitly tagged and cannot cross a SIMEMP gateway or achieve sealed execution without deterministic validation). It is **not** a change to any frozen source, corpus, glossary, or canonical spec. It defines the *shape* of a conformance contract; concrete parser/gate/validator enforcement is scoped to T93/T94 and later tasks.

## Revision Record (v0.1.0-draft.2)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.1 text and every record are preserved verbatim. This amendment documents the implemented fail-closed lattice and the verified `Q(use)` mixed-meet asymmetry (§3.1/§4), and updates the scoped follow-ups to their current candidate-code status (§6): T93, T94, T95, T96 and T98 are implemented in candidate code with `48/48` `src/qnir`, `84/84` `qnir_ref.py`, and `107/107` `src/qnlangc` at `7644923`. Promotion remains `[PENDING]`, and `Q(rsi)` OptCap admission plus runtime calibration remain unpromoted (not exercised). No new glossary slug or term include is introduced.

## Revision Record (v0.1.0-draft.3)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.2 text and its record are preserved verbatim. This amendment separates the **symmetric, commutative four-state meet semilattice `⊓`** (same-scope constraint intersection, `may_emit = ∧`) from the **asymmetric, non-commutative module-import attenuation `P_root ◁ P_lib`** (`T107`): `Q(use)` inherits the importing root's `may_emit`, minimizes `enc_max`/ceilings, and fails closed `E_GROUNDING_VIOLATION` on an unregistered result. The contradictory draft.2 bullet-3 clause that forced `may_emit(P_ctx) = false` under `∧` is replaced by the `◁` rule; the non-monotonicity of `◁` is recorded (`d ◁ pure-strict-1 → strict-1`, while `d ◁ pure-1` is rejected because no `(enc=5, emit=true, tight)` profile is registered). §5 clarifies Gate 14's `work_budget` (`U`) versus `S_max` (state cardinality) under `T112` and records QnIR's `argc`-only `f_max` parity. §6 refreshes the verified baseline to `48/48` `src/qnir`, `84/84` `qnir_ref.py`, and `116/116` `src/qnlangc` at `eed3a1f`, and adds `T107`/`T112` status. Promotion remains `[PENDING]`; `Q(rsi)` OptCap and runtime calibration remain unexercised. No new glossary slug or term include is introduced.

## 1. Epistemic status, isolation, and frozen-core preservation

- **Candidate only.** No clause below is native or canonical Qn semantics until promoted by the governing Qn policy. `boc.md` §1.1 applies: where a Qn artefact already covers a concern, that artefact remains authoritative; this page contains no conflicting semantics, only a provisional registry/contract surface.
- **Frozen-core preservation (bit-for-bit).** `qir-prof-golden-2` and the `84/84` corpus, K/C/B/F27/F6 blocks and digests are unchanged: `E = 5a438424...15da`, trace `369ada2b...5866`, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`. `qir-prof-golden-2` declares `gateway = 20 U`, `charge[1..16] = 4 U`, `trip_ceiling = 1`, `s_max = 4096`, `c_max = 8`, `f_max = 64`, under encoding `qir-enc-2`. `c_max`/`f_max` are the declared call-extension ceilings registered alongside the core profile record; they do not modify the frozen core bytes.
- **F19 isolation.** This spec lives at `docs/dcc_profile.md`; no `src/*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/qnlang.md`, `docs/qnPrimitive.md`, `docs/simemp.md`, `docs/boc.md`, `docs/_data/glossary`, or `docs/index.md` is edited. No new glossary slug or `{% include term.html %}` tag is introduced (plain Markdown/backticks only).
- **Uncalibrated profiles** are marked `calibrated = false` and **may not claim** `reuse`/`bypass` lookup-advantage admission (Axiom 14; `simemp.md` §4.3/§4.4).

## 2. Canonical DCC Profile Record `P`

A profile is an immutable, content-addressed record with exactly these fields. All values are declared, never inferred; absent optional values are `unset` and **must not** be defaulted.

| field | type | declaration rule |
|---|---|---|
| `profile_id` | string | Closed-registry key; stable, lowercase hyphenated `qir-prof-*`. |
| **`dependencies`** | set of `{alias, path, sha-256}` | Explicit `Q(use)` content commitments (T44 `E_DIGEST_MISMATCH`), `deps` count and declared dependency projection `Π_D`. At a sealed SIMEMP gateway `ImplicitDeps = 0` (Tier-1 `I_Id`/`I_Sec`); any nonzero value is pre-gateway synthesis/repair only. |
| **`capabilities`** | record | `enc_max ∈ {qir-enc-2, qir-enc-3, qir-enc-4, qir-enc-5}`; `may_emit : bool`; `domains ⊆ {Qm, Qs, Qlog, Qphy, Qchem, Qbio}` with `Qchem ∩ {Qs} = ∅`; `opt_cap ⊆ {linear, cow, z_min, reuse, bypass}` (Step-6.3 `Q(rsi)` optimization rights). |
| **`constraints`** | record | `gateway ≥ 20 U`; `s_max ∈ 1..=4096`; `trip_ceiling ∈ 1..=4096`; `c_max ∈ 1..=8`; `f_max ∈ 1..=64`; optional `work_budget`, `leash_max`, `metabolic_cap` — each finite, declared in `U` or a declared unit, never a runtime sample. |
| **`telemetry_schema`** | record | `calibrated : bool`; `(α_compute, β_bus)` worst-case per-unit energy coefficients; `τ_t = {τ_reg, τ_L1, τ_L2, τ_L3, τ_DRAM, τ_storage, τ_remote}` cycles against a declared reference clock; `(κ_dcc, κ_t) ∈ [1, 64]` (recommended presets `2`, `4`). When `calibrated = false`, `α_compute`, `β_bus`, `τ_t` are conservative static bounds and no advantage claim is admitted. |

`U` is the platform-invariant logical work quantum (`simemp.md` §4.4); telemetry never feeds back into logical budgets, preserving `H(S_t | D(S_t)) = 0`.

## 3. Closed profile registry

The registry is **closed**: a `profile_id` not listed here is unregistered and must be rejected. Entries marked *frozen* are protected by Axiom 13; entries marked *additive* are new candidates in this spec.

| `profile_id` | status | `enc_max` | `may_emit` | `domains` | `opt_cap` | ceilings |
|---|---|---|---|---|---|---|
| `qir-prof-golden-2` | frozen | `qir-enc-2` | `true` (corpus EMIT) | `{Qm}` | `{}` | `gateway=20`, `charge[1..16]=4`, `trip_ceiling=1`, `s_max=4096`, `c_max=8`, `f_max=64` |
| `qir-prof-ext-containers-1` | frozen | `qir-enc-3` | inherited | `{Qm}` | `{cow, z_min}` | `cap_bnd`/`elem_bnd`, `depth_16(cap_bnd)` charges; core ceilings unchanged |
| `qir-prof-ext-calls-1` | frozen | `qir-enc-4` | inherited | `{Qm}` | `{}` | `c_max=8`, `f_max=64`, `c_max×f_max=512`, core ceilings unchanged |
| `qir-prof-ext-bootstrap-1` | frozen | `qir-enc-5` | inherited | `{Qm}` | `{}` | SCC-additive `B_hat`, fixed-width bitwise, governed `Q(hash)`; core ceilings unchanged |
| `qir-prof-pure-1` | additive candidate | `qir-enc-5` | `false` | `{Qm}` | `{}` | `s_max=1024`, `trip_ceiling=1`, `c_max=4`, `f_max=32`, `gateway=20` |
| `qir-prof-strict-1` | additive candidate | `qir-enc-4` | `true` | `{Qm}` | `{}` | `s_max=1024`, `trip_ceiling=1`, `c_max=4`, `f_max=32`, `gateway=20` |
| `qir-prof-pure-strict-1` | additive candidate | `qir-enc-4` | `false` | `{Qm}` | `{}` | `s_max=1024`, `trip_ceiling=1`, `c_max=4`, `f_max=32`, `gateway=20` |

**Meet closure (T95).** The four profiles `{baseline, qir-prof-pure-1, qir-prof-strict-1, qir-prof-pure-strict-1}` are closed under `⊓`: `baseline ⊓ X = X`; `pure-1 ⊓ strict-1 = pure-strict-1` (the fieldwise meet takes `enc_max=min(5,4)=4`, `may_emit=false ∧ true=false`, and the equal tight ceilings); `pure-1 ⊓ pure-strict-1 = pure-strict-1`; `strict-1 ⊓ pure-strict-1 = pure-strict-1`. This closes the DCC meet-semilattice over the declared candidate profiles so any composition of them resolves to a registered member. `⊓` is **symmetric and commutative** and applies only to same-scope constraint intersection; it is distinct from the asymmetric module-import operator `◁` of §4.

`T93` looks a profile up by `V.prof` (envelope key 3) and must resolve it to exactly one record above; unknown IDs are `REJECTION_BY_GATEWAY`. `qir-prof-golden-2` must remain the default for the frozen corpus so `84/84` and all fixtures stay byte-identical.

### 3.1 Backward-compatible `Q(dcc) <ident>;` surface mapping (`T94` grammar/registry pass)

Existing identifiers are **preserved verbatim**; new ones are additive:

| `Q(dcc) <ident>;` | mapped `profile_id` (target-dependent) |
|---|---|
| `d`, `dc`, `dcc0`, `dcc1`, `dcc2`, `dcc3`, `dcc4` | `--target qir-enc-4` → `qir-prof-ext-calls-1`; `--target qir-enc-5` → `qir-prof-ext-bootstrap-1` (target baseline, preserving all current fixtures/tests byte-for-byte) |
| `dcc_pure_1` | `qir-prof-pure-1` |
| `dcc_strict_1` | `qir-prof-strict-1` |
| `dcc_pure_strict_1` | `qir-prof-pure-strict-1` |

Any other `Q(dcc) <ident>;` is **unregistered** and must be rejected at Gate 10 with `E_GROUNDING_VIOLATION` (`docs/qnlang.md` §6.2 row 10), ending today's silent parse-and-discard. This mapping changes no `.qnl` fixture: every existing identifier already maps to the profile its target emits.

**Fail-closed resolution (`T96`, implemented in candidate code).** `canonical_ident` and `qnir_name` are total over the four closed lattice states `{baseline, qir-prof-pure-1, qir-prof-strict-1, qir-prof-pure-strict-1}` and yield **no** identifier for any other combination. An unclosed meet (for example `baseline ⊓ pure`, whose ceilings are tight but whose `enc_max` is `5` and `may_emit` is `true`) fails closed with `E_GROUNDING_VIOLATION`; it is never rounded to the baseline `d`, and it never escalates `may_emit` or `enc_max`. `T98` added the fixture coverage: a CLI `--check`/`--emit-qir` on an unregistered identifier rejects with no envelope written, and the module loader rejects the unclosed meet.

## 4. Same-scope meet `⊓` vs module-import attenuation `P_root ◁ P_lib`

Composing a Qn in a context (`Q(use)`, `Q(pattern)`, `Q(workflow)`, `modal_as`) derives a **new immutable** effective profile `(Qn, P_eff)`; operands are **never mutated in place** (Axiom 13). Two distinct operators are declared:

- **`⊓` (symmetric, commutative).** The same-scope lattice meet over the closed four-state registry (§3), applied fieldwise below. It requires `may_emit = ∧` and a registered result; it is **not** used for `Q(use)` imports.
- **`◁` (asymmetric, non-commutative).** `dcc::attenuate` for `Q(use)`: `P_eff = P_root ◁ P_lib` inherits the **importing root's** `may_emit`, takes `min` of `enc_max` and every declared ceiling, and fails closed `E_GROUNDING_VIOLATION` when the result is unregistered. It is non-monotonic over the registry: `d ◁ pure-strict-1 → strict-1` (tight ceilings, `enc=4`, root `may_emit = true`), while `d ◁ pure-1` is **rejected** because no `(enc=5, emit=true, tight)` profile is registered in QnIR.

The fieldwise rules below describe `⊓`; under `◁` the `may_emit` rule is replaced as stated above:

- `Deps(P_eff) = Deps(P_inner) ∪ Deps(P_ctx)` (union: a composed program inherits all commitments; `ImplicitDeps = 0` at the sealed gateway still requires every used dependency declared).
- `enc_max(P_eff) = min(enc_max(P_inner), enc_max(P_ctx))`.
- `may_emit(P_eff) = may_emit(P_inner) ∧ may_emit(P_ctx)` under `⊓`; under `Q(use)` attenuation the rule is **`may_emit(P_eff) = may_emit(P_root)`** — a pure library never disables the importing root's emission authority (`T107`). The draft.2 `may_emit(P_ctx) = false` clause is superseded for import composition; it remains true only for the library's own profile.
- `domains(P_eff) = domains(P_inner) ∩ domains(P_ctx)`; `Qchem ∩ {Qs} = ∅` is preserved.
- `opt_cap(P_eff) = opt_cap(P_inner) ∩ opt_cap(P_ctx)`.
- `s_max`, `trip_ceiling`, `c_max`, `f_max`, `work_budget`, `leash_max`, `metabolic_cap`: `min` of declared ceilings (unset on either side remains unset; explicit `unset` never defaults upward).
- `gateway`, `κ_dcc`, `κ_t`: `max` of declared values (gateway charge is additive at the boundary; margins must not be weakened by composition).
- `calibrated(P_eff) = calibrated(P_inner) ∧ calibrated(P_ctx)`; `false` forbids `reuse`/`bypass` advantage claims.

**Cross-module enforcement (`T107`).** `src/qnlangc/src/modules.rs` first checks every imported library under its own `Q(dcc)` profile, then — after `P_eff = P_root ◁ P_lib` is written onto the canonical root header — **re-checks every retained imported declaration with `gates::check` under `P_eff`**. A `dcc_pure_1` root importing a `d`/`dcc_strict_1` library that declares `![may_emit(...)]`, `emit`, or `Q(halt_with)` is rejected statically at Gate 13 with `E_UNDECLARED_TERMINAL_STATUS`, and no `.cbor` envelope is written; roots that own `may_emit` (`d ◁ d`, `d ◁ dcc_strict_1`, `dcc_strict_1 ◁ d`, `dcc_strict_1 ◁ dcc_strict_1`) remain accepted. An unclosed meet still fails closed `E_GROUNDING_VIOLATION`, never escalating to `d`.

### 4.1 Static / gateway rejection

- If any operation in `Qn` requires `enc > enc_max(P_eff)`, `may_emit = true` while `P_eff.may_emit = false`, a domain not in `domains(P_eff)`, or `opt_cap` not in `opt_cap(P_eff)`, the composition is **rejected statically** before lowering: `E_MODAL_OR_DOMAIN_LEAK` (domain/modal), `E_UNDECLARED_TERMINAL_STATUS` (emission), or `E_LOWERING_AMBIGUOUS`/target mismatch (encoding/opt-cap).
- If any declared ceiling in `Qn` exceeds the corresponding `min` in `P_eff`, reject with `E_SMAX_OR_BUDGET` (Gate 14); an unregistered/unknown `P_ctx` is `E_GROUNDING_VIOLATION` (Gate 10).
- At a sealed SIMEMP gateway, any discoverable undeclared dependency yields `ImplicitDeps > 0`; under `boc.md` §7 that is a Tier-1 `I_Id`/`I_Sec` failure → terminal status `REJECTION_BY_GATEWAY`, never a Tier-2 ranking burden. Tier-1 evidence uses `PASS`/`FAIL`/`UNRESOLVED`; `UNRESOLVED` that could change admission prevents a definitive `NO_ADMISSIBLE_CANDIDATE`.

**Verified `Q(use)` attenuation asymmetry (`T96`/`T98` fixtures).** A pure library import never disables the importing root's `may_emit`: `dcc_pure_1 ◁ dcc_strict_1` resolves to `dcc_pure_strict_1` (the pure root's `may_emit = false` is inherited while `◁` takes the minimum `enc_max`/`s_max`/`c_max`/`f_max`), whereas `dcc_strict_1 ◁ dcc_pure_1` resolves to `dcc_strict_1` (the strict root keeps `may_emit = true`, so its own `emit` remains authorized). A `dcc_pure_1` library that itself declares `![may_emit(...)]` is rejected by its own gates as `E_UNDECLARED_TERMINAL_STATUS`. This is the root-`may_emit` rule of §4, not an escalation.

## 5. `contract_tag` binding & Step-6.3 `Q(rsi)` boundary

`contract_tag := "![" contract_item { "," contract_item } "]"` (`docs/qnlang.md` §4). Each item binds into `P_ctx`; nothing is silently dropped:

| contract item | bound field in `P_ctx` |
|---|---|
| `Qs(a, b)` | `domains += {Qs}`; dependency/capability contract for the step's symbolic domain |
| `Qphy(unit)` | `domains += {Qphy}`; unit identity for Gate 9 (`E_UNIT_MISMATCH`) |
| `Qchem` | `domains += {Qchem}`; abiotic isolation: `Qs ∉ domains` |
| `Qbio(x)` | `domains += {Qbio}` |
| `Qlog` | `domains += {Qlog}`; requires `may_emit(...)` (Gates 10/13) |
| `budget(W U)` | `work_budget = min(work_budget, W)`; finite declared work in `U`. Under **T112**, Gate 14 checks it against `P.work_budget` **only when `Some`**, never against `S_max` (a state cardinality); `lower.rs` separately checks `B_hat <= declared budget` and reports `E_SMAX_OR_BUDGET` |
| `leash(x : N u)` | `leash_max = N` (thermal/power leash at Layer-0 boundary; telemetry, never a logical budget) |
| `metabolic_cap(x)` | `metabolic_cap` from declared node envelope |
| `may_emit(id, ...)` | `may_emit = true` for the named terminal receipt ids; otherwise `false` |

**Gate-14 ceiling separation (`T112`).** `s_max` bounds declared structural loop states (Cartesian `∏(trip+1)` under `qir-enc-4`, SCC-additive sum under `--target qir-enc-5`), never work in `U`; `work_budget` is the optional declared work ceiling in `U`, and `lower.rs` owns `B_hat <= declared budget`. **`f_max`** currently bounds the declared callee `argc`, in parity with the implemented QnIR call extension (`docs/qnir_calls.md` `draft.36.2`), plus the hardcoded runtime backstops (`depth >= 8`, `argc > 64`); full frame-live-value enforcement remains an open hardening item.

**`Q(rsi)` admissibility (Step-6.3 OptCap boundary).** A candidate implementation `c` is admissible **only if all** of:

1. `strategy(c) ∈ opt_cap(P_eff)`;
2. `calibrated(P_eff) = true` **when** `strategy(c) ∈ {reuse, bypass}` (Axiom 14: an uncalibrated profile may not claim lookup advantage; `κ_dcc`/`κ_t` and `τ_t` must come from a Historical Calibration Benchmark receipt);
3. `ImplicitDeps(c) = 0` at the sealed gateway;
4. `ΔW_worst(c) <= work_budget(P_eff)` under `boc.md` §7 (`ΔW_worst` is a declared worst-case bound in `U`, not a runtime sample).

Otherwise the candidate is discarded at Tier 1 (`REJECTION_BY_GATEWAY`) or, where admissible but not selected, ranked by `LexKey(c) = (ImplicitDeps(c), perm_π(ΔW_worst(c), M_coupling(c), P_gap(c)))`. The two-axis reuse predicate of `qnPrimitive.md` §1.15/§5.9 remains the governing advantage declaration: `Admit(Q(reuse)) ⟺ (ΔW_compute > κ_dcc·(τ_U[tier(h)] + ε_U)) ∧ (Δt_compute_bound > κ_t·(τ_t[tier(h)] + ε_t))`, with undeclared quantities forcing the safe Direct-Compute fallback.

## 6. Scoped follow-ups

**Implemented in candidate code (not promoted; `[PENDING]`):**
- **T93:** registry lookup by `V.prof`; `qir-prof-golden-2` default; unknown IDs reject as `REJECTION_BY_GATEWAY` (`src/qnir` `48/48`; `qnir_ref.py` `84/84`).
- **T94:** `Q(dcc) <ident>;` registry mapping, Gate 10 rejection of unregistered identifiers, `Q(dcc)`-selected key-3 `V.prof`, and the `may_emit`/`s_max`/`c_max`/`f_max` gates.
- **T95:** `qir-prof-pure-strict-1` meet closure.
- **T96:** fail-closed `canonical_ident`/`qnir_name` with no `d` fallback.
- **T98:** fail-closed fixture coverage (`src/qnlangc` `107/107` at `7644923`).
- **T107:** `modules.rs` re-checks every imported declaration under the canonical attenuated `P_eff = P_root ◁ P_lib`, rejecting `![may_emit]`/`emit`/`Q(halt_with)` statically at Gate 13 with no envelope written.
- **T112:** `QType::Contract` delegates `bound_hi`/`range`/`is_known_scalar` to its base with alias-resolution recursion; Gate 14 is target-aware (`qir-enc-4` Cartesian, `--target qir-enc-5` SCC-additive) and compares `![budget(W U)]` only with `work_budget`, never `S_max`.

**Still open / unpromoted:**
- `contract_tag` → `P_ctx` binding is declared here and gate-checked in part (`may_emit`, `budget`), but `leash`/`metabolic_cap` remain pass-through in lowering.
- `Q(rsi)` OptCap admission and runtime calibration remain **unpromoted and not exercised**: no committed vector drives `opt_cap` or a calibrated `reuse`/`bypass` advantage.
- Promotion of this candidate to native Qn semantics remains `[PENDING]` under `boc.md` §1.1.
- No `src/*` change is made here; `84/84` and K/C/B/F27/F6 (`E = 5a438424…15da`, trace `369ada2b…5866`), `48/48` (`src/qnir`), and `116/116` (`src/qnlangc` at `eed3a1f`) remain the verified baseline. QnLang `[PENDING]` and QnIR `[PENDING]` stand; promotion of this candidate remains `[PENDING]` under `boc.md` §1.1.
