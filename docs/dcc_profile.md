---
layout: page
title: DCC Profile Registry & Monotonic Attenuation (Candidate Specification)
description: Candidate (not promoted) named DCC profile registry, profile composition by meet, Q(dcc) header mapping, contract_tag binding, and Q(rsi) OptCap boundary.
nav_exclude: true
version: v0.1.0-draft.10
updated: 2026-12-16
---

# DCC Profile Registry & Monotonic Attenuation

- **Version:** `v0.1.0-draft.10`
- **Status:** **Candidate Specification — Not Promoted**; QnLang `[PENDING]`, QnIR `[PENDING]`.
- **Date:** 2026-12-16
- **Authority:** `docs/simemp.md` §1 (Dependencies Determinism `H(S_t | D(S_t)) = 0`), §4.3 (DCC = Dependencies, Constraints, Capabilities; structural indirection; telemetry schema), §4.4 (Layer-0 Hardware Telemetry Envelope, two-axis consequentiality), §7 (BOC two-stage); `docs/boc.md` §1.1 (provisional status / Qn artefact precedence), §2 (invocation domain), §7 (Tier-2 metrics, `ImplicitDeps = 0` at sealed gateway); `docs/qnlang.md` §2.1, §4 (`Q(dcc)`, `contract_tag`), §6.2 Gates 1–14, §7.1–§7.3; `docs/qnPrimitive.md` §1.15/§5.9 (`κ_dcc`, `κ_t`, Axiom 13/14).

This page is a **new versioned artifact** under Axiom 13 (versioning creates a new immutable artifact; no in-place mutation of predecessors) and Axiom 14 (unverified candidates are explicitly tagged and cannot cross a SIMEMP gateway or achieve sealed execution without deterministic validation). It is **not** a change to any frozen source, corpus, glossary, or canonical spec. It defines the *shape* of a conformance contract; concrete parser/gate/validator enforcement is scoped to T93/T94 and later tasks.

## Revision Record (v0.1.0-draft.2)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.1 text and every record are preserved verbatim. This amendment documents the implemented fail-closed lattice and the verified `Q(use)` mixed-meet asymmetry (§3.1/§4), and updates the scoped follow-ups to their current candidate-code status (§6): T93, T94, T95, T96 and T98 are implemented in candidate code with `48/48` `src/qnir`, `84/84` `qnir_ref.py`, and `107/107` `src/qnlangc` at `7644923`. Promotion remains `[PENDING]`, and `Q(rsi)` OptCap admission plus runtime calibration remain unpromoted (not exercised). No new glossary slug or term include is introduced.

## Revision Record (v0.1.0-draft.3)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.2 text and its record are preserved verbatim. This amendment separates the **symmetric, commutative four-state meet semilattice `⊓`** (same-scope constraint intersection, `may_emit = ∧`) from the **asymmetric, non-commutative module-import attenuation `P_root ◁ P_lib`** (`T107`): `Q(use)` inherits the importing root's `may_emit`, minimizes `enc_max`/ceilings, and fails closed `E_GROUNDING_VIOLATION` on an unregistered result. The contradictory draft.2 bullet-3 clause that forced `may_emit(P_ctx) = false` under `∧` is replaced by the `◁` rule; the non-monotonicity of `◁` is recorded (`d ◁ pure-strict-1 → strict-1`, while `d ◁ pure-1` is rejected because no `(enc=5, emit=true, tight)` profile is registered). §5 clarifies Gate 14's `work_budget` (`U`) versus `S_max` (state cardinality) under `T112` and records QnIR's `argc`-only `f_max` parity. §6 refreshes the verified baseline to `48/48` `src/qnir`, `84/84` `qnir_ref.py`, and `116/116` `src/qnlangc` at `eed3a1f`, and adds `T107`/`T112` status. Promotion remains `[PENDING]`; `Q(rsi)` OptCap and runtime calibration remain unexercised. No new glossary slug or term include is introduced.

## Revision Record (v0.1.0-draft.4)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.3 text and its records are preserved verbatim. This amendment specifies **one additive candidate profile**, `qir-prof-loop-1` (`Q(dcc) dcc_loop_1;`), identical to the baseline tuple (`enc_max = qir-enc-5`, `may_emit = true`, `domains = {Qm}`, `opt_cap = {}`, `s_max = 4096`, `c_max = 8`, `f_max = 64`, `gateway = 20`) except `trip_ceiling = 8`, enabling bounded multi-iteration loops without mutating any frozen profile. `K = 8` is chosen against `s_max = 4096`: `(K+1)^k` admits `k <= 3` back-edges per SCC (`9^3 = 729`; `9^4 = 6561` refuses fail-closed pre-DP), while `K = 16` would refuse `k = 3` (`17^3 = 4913`) and inflate per-level worst-case traversal bounds with no added nesting depth. Closure: under `⊓` the five-state set is closed (`loop-1 ⊓ baseline = baseline` via `min(8,1) = 1`; `loop-1 ⊓ loop-1 = loop-1`; meets with `pure-1`/`strict-1`/`pure-strict-1` resolve to those states); under `◁`, `loop-1 ◁ pure-1` fails closed `E_GROUNDING_VIOLATION` (no `(enc=5, emit=true, tight)` member) while `loop-1 ◁ strict-1` and `loop-1 ◁ pure-strict-1` resolve to `strict-1`, and every `X ◁ loop-1` resolves to `X` (full analysis in §3/§4). This record is **spec-only**: no registry code changes here; T137 registers the profile in QnIR (`bhat.rs`/`qnir_ref.py`), T138 wires QnLang (`dcc.rs`/`canonical_ident`/Gate 14, including the required `trip_ceiling` discrimination so a trip-8 tuple cannot canonicalize to `d`), and `Q(loop)`/`Q(fold)` multi-block lowering follows T138. QnLang `[PENDING]` and QnIR `[PENDING]` stand; no new glossary slug or term include is introduced.

## Revision Record (v0.1.0-draft.5)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.4 text and its records are preserved verbatim (including the draft.4 `spec-only` annotations in §3/§4 and the §6 follow-up bullet, which now read as history). This amendment records the candidate-code implementation of the loop-1 profile chain: `T137` registers `qir-prof-loop-1` (`trip_ceiling = 8`) identically in QnIR Rust and Python (`76/76`, `84/84`); `T138` wires `dcc_loop_1` in QnLang with the `trip_ceiling` discrimination in `canonical_ident` and the full fieldwise `meet` beside `attenuate`; `T139`/`T140` lower `Q(loop)`/`Q(fold)` to multi-block `BR`/`JMP` loops under `trip_ceiling > 1` with Gate-14 ceiling checks, keeping trip-1 profiles on the unrolled path bit-for-bit; `T142` extends the lazy `Q(load)` `or_else` lowering to callees (`src/qnlangc` and `146/146`). §6 gains the implemented bullets and a supersession note for the draft.4 follow-up bullet. `leash`/`metabolic_cap` lowering and `Q(rsi)` OptCap / runtime calibration remain open and unpromoted; promotion remains `[PENDING]`. No new glossary slug or term include is introduced.

## Revision Record (v0.1.0-draft.6)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.5 text and its records are preserved verbatim except the specification-version fields and the corrections this record explicitly owns. This amendment resolves the verified open findings of `AiReviews/AiReviewQnIRv0.8_DeepReview.md` (Part II.12): §2's `telemetry_schema` gains the `τ_U` work-bound table and the `(ε_U, ε_t)` gateway slacks, matching `docs/simemp.md` v1.4.4 §4.3/§4.4; §3's `domains` column is reconciled with candidate code (no profile-carried domain restriction; program domains enter via §5 contract items, `Qchem` isolation preserved); §3.1's fail-closed example is corrected from `baseline ⊓ pure` to the asymmetric attenuation `d ◁ pure-1`; §5 records the landed T127/T177 `f_max` enforcement in QnIR against the still-open qnlangc Gate-14 `argc`-only gap, and scopes the `calibrated = true` admissibility condition strictly to `Q(reuse)` (`Q(bypass)` decoupled per `simemp.md` v1.4.4); §6 records T180–T182 (`src/qnir` `96/96`, `qnir_ref.py` `84/84`, `src/qnlangc` `201/201`) and refreshes the stale baseline counts. `Q(rsi)` OptCap and runtime calibration remain unpromoted and unexercised; no new glossary slug or term include is introduced.

## Revision Record (v0.1.0-draft.7)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.6 text and its records are preserved verbatim except the specification-version fields this record explicitly owns. This amendment closes the draft.6 residual `f_max` compiler gap (§5 amendment below): the emitted-envelope path now enforces QnIR's exact `max(peak, max_b arity(b)) <= f_max` metric per callee in `lower_with_target` (T192), while Gate 14 retains its pre-lowering `argc` conjunct and gates-only `--check` remains `argc`-only. No profile value, ceiling, charge, or fixture number changes; no new glossary slug or `term.html` include is introduced.

## Revision Record (v0.1.0-draft.8)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.7 text and its records are preserved verbatim except the specification-version fields this record explicitly owns. This amendment is the `dcc_profile.md` leg of the coordinated **Two-Layer Duration Contract** package (`docs/simemp.md` v1.5.0 §4.3/§4.4; `docs/boc.md` v0.4.6 version sync; `docs/qphy.md` v1.1.4). §2's `telemetry_schema` gains the stored compute-side and clock-side fields `τ_compute` (cycles per `U` on the critical path), `f_clk_ref` (minimum sustained reference clock in hertz), and `L_exec` (execution-lane floor, constrained to `1` in Alpha), and records that `U_crit` and `T_phys` are *derived* from the declared critical-path record and never stored. §4 gains the fieldwise composition rules for the whole telemetry schema, which draft.7 left undeclared even though §5 evaluates `Admit(Q(reuse))` over `P_eff`. §1/§2/§5 extend the uncalibrated bar from `reuse` lookup advantage to `T_phys` duration claims, leaving the platform-invariant `U_crit` available. §6 records that no `T_phys` receipt vector exists. No profile value, ceiling, charge, fixture, digest, or registry row changes; no new glossary slug or `term.html` include is introduced.

## Revision Record (v0.1.0-draft.9)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.8 text and its records are preserved verbatim except the specification-version fields this record explicitly owns. This amendment closes the draft.7 residual recorded in §5: gates-only `--check` no longer remains `argc`-only — `qnlangc --check` now runs the same non-committing lowering analysis as `--expose` on gate-clean programs, so the exact `max(peak, max_b arity(b)) <= f_max` metric (T192) and declared-budget checks reject `--check` identically to the emission path, while gate-dirty programs short-circuit unchanged (T203). No profile value, ceiling, charge, or fixture number changes; no new glossary slug or `term.html` include is introduced.

## Revision Record (v0.1.0-draft.10)

Under Axiom 13 this is a new versioned artifact; the v0.1.0-draft.9 text and its records are preserved verbatim except the specification-version fields and the three corrections this record explicitly owns. This amendment resolves the verified spec-text findings C4/C7/C9 of `AiReviews/AiReviewQnIRv0.9_DeepReview.md` (Part II.3), aligning the text with candidate code that already implements the corrected readings: §4's ceiling composition now declares **`unset` as the top element** under `min` (`min(unset, x) = x`; unset only when unset on both sides), matching `dcc.rs` meet/attenuate — the earlier either-side-unset reading would have let an unconstrained operand erase the other side's `work_budget`/`leash_max`/`metabolic_cap` ceiling; §4's calibrated composition now scopes `false` to `Q(reuse)` lookup-advantage and `T_phys` claims only (`Q(bypass)` decoupled per `simemp.md` §4.4); and §3.1/§4 now count the **five** closed lattice states including `qir-prof-loop-1` (draft.4/T138), replacing the stale four-state wording. The §1 empty-span item (C8) was checked against this source: no empty inline code span exists in `dcc_profile.md` — the artifact was introduced by the dossier renderer, not by this text — so no source change is made for C8. No profile value, ceiling computation, charge, fixture, or registry row changes; no new glossary slug or `term.html` include is introduced.

## 1. Epistemic status, isolation, and frozen-core preservation

- **Candidate only.** No clause below is native or canonical Qn semantics until promoted by the governing Qn policy. `boc.md` §1.1 applies: where a Qn artefact already covers a concern, that artefact remains authoritative; this page contains no conflicting semantics, only a provisional registry/contract surface.
- **Frozen-core preservation (bit-for-bit).** `qir-prof-golden-2` and the `84/84` corpus, K/C/B/F27/F6 blocks and digests are unchanged: `E = 5a438424...15da`, trace `369ada2b...5866`, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`. `qir-prof-golden-2` declares `gateway = 20 U`, `charge[1..16] = 4 U`, `trip_ceiling = 1`, `s_max = 4096`, `c_max = 8`, `f_max = 64`, under encoding `qir-enc-2`. `c_max`/`f_max` are the declared call-extension ceilings registered alongside the core profile record; they do not modify the frozen core bytes.
- **F19 isolation.** This spec lives at `docs/dcc_profile.md`; no `src/*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/qnlang.md`, `docs/qnPrimitive.md`, `docs/simemp.md`, `docs/boc.md`, `docs/_data/glossary`, or `docs/index.md` is edited. No new glossary slug or `{% include term.html %}` tag is introduced (plain Markdown/backticks only).
- **Uncalibrated profiles** are marked `calibrated = false` and **may not claim** `reuse` lookup-advantage admission (Axiom 14; `simemp.md` §4.3/§4.4 as amended at v1.5.0 — `Q(bypass)` is decoupled from calibration and governed solely by its `O(1)` algebraic identity preconditions). They also **may not claim** a `T_phys` duration bound (draft.8): an uncalibrated profile reports the platform-invariant `U_crit` only, because the clock and lane floors `(f_clk_ref, L_exec)` and the cycle bounds `(τ_compute, τ_t)` would otherwise be fabricated quantities.
- **Coordinated package (draft.8).** The F19 isolation bullet above scopes *this artifact's own* edit set: this page edits only `docs/dcc_profile.md`. The v1.5.0 SIMEMP amendment and the v0.1.0-draft.8 text here are one coordinated Axiom-13 package; the companion edits to `docs/simemp.md`, `docs/boc.md`, and `docs/qphy.md` are made in their own versioned artifacts, never from this page.

## 2. Canonical DCC Profile Record `P`

A profile is an immutable, content-addressed record with exactly these fields. All values are declared, never inferred; absent optional values are `unset` and **must not** be defaulted.

| field | type | declaration rule |
|---|---|---|
| `profile_id` | string | Closed-registry key; stable, lowercase hyphenated `qir-prof-*`. |
| **`dependencies`** | set of `{alias, path, sha-256}` | Explicit `Q(use)` content commitments (T44 `E_DIGEST_MISMATCH`), `deps` count and declared dependency projection `Π_D`. At a sealed SIMEMP gateway `ImplicitDeps = 0` (Tier-1 `I_Id`/`I_Sec`); any nonzero value is pre-gateway synthesis/repair only. |
| **`capabilities`** | record | `enc_max ∈ {qir-enc-2, qir-enc-3, qir-enc-4, qir-enc-5}`; `may_emit : bool`; `domains ⊆ {Qm, Qs, Qlog, Qphy, Qchem, Qbio}` with `Qchem ∩ {Qs} = ∅`; `opt_cap ⊆ {linear, cow, z_min, reuse, bypass}` (Step-6.3 `Q(rsi)` optimization rights). |
| **`constraints`** | record | `gateway ≥ 20 U`; `s_max ∈ 1..=4096`; `trip_ceiling ∈ 1..=4096`; `c_max ∈ 1..=8`; `f_max ∈ 1..=64`; optional `work_budget`, `leash_max`, `metabolic_cap` — each finite, declared in `U` or a declared unit, never a runtime sample. |
| **`telemetry_schema`** | record | `calibrated : bool`; `(α_compute, β_bus)` worst-case per-unit energy coefficients; `τ_U = {τ_U[reg], τ_U[L1], τ_U[L2], τ_U[L3], τ_U[DRAM], τ_U[storage], τ_U[remote]}` per-tier worst-case lookup **work** bounds in `U` (draft.6, matching `simemp.md` v1.4.4 §4.3/§4.4, refreshed to v1.5.0 at draft.8); `τ_t = {τ_reg, τ_L1, τ_L2, τ_L3, τ_DRAM, τ_storage, τ_remote}` cycles against a declared reference clock; `(ε_U, ε_t)` declared gateway overhead slacks (draft.6); `(κ_dcc, κ_t) ∈ [1, 64]` (recommended presets `2`, `4`); `τ_compute` declared worst-case compute cycles per `U` on the critical path (draft.8); `f_clk_ref` declared minimum sustained reference clock in hertz, against which every declared cycle bound is expressed (draft.8); `L_exec` declared execution-lane floor, dimensionless and constrained to `1` in Alpha (draft.8); `U_crit` and `T_phys` are **derived** from the declared critical-path record `(U_op_crit, {hits_tier})` and these fields and are **never stored** (draft.8, `simemp.md` v1.5.0 §4.4). When `calibrated = false`, `(α_compute, β_bus)`, `τ_U`, `τ_t`, `τ_compute`, `f_clk_ref`, and `L_exec` are conservative static bounds, no `Q(reuse)` advantage claim is admitted, and no `T_phys` bound is claimed. |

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
| `qir-prof-loop-1` | additive candidate (draft.4, spec-only) | `qir-enc-5` | `true` | `{Qm}` | `{}` | `s_max=4096`, `trip_ceiling=8`, `c_max=8`, `f_max=64`, `gateway=20` |

**`domains` column reconciliation (draft.6).** The `domains` column above records each profile's declared substrate domain set, **not** a restriction on the domains a program may contract: the candidate `DccProfile` record in `dcc.rs` carries no `domains` field at all, and no gate rejects a program for declaring `Qphy`, `Qchem`, `Qbio`, `Qs`, or `Qlog` contract items under a baseline profile. Program domains enter exclusively through the §5 `contract_tag` bindings (`Qs`/`Qphy`/`Qchem`/`Qbio`/`Qlog` items each add their domain; `Qchem ∩ {Qs} = ∅` isolation is enforced at Gate 8), and the §6.4 worked programs under baseline profiles (`Qphy`, `Qchem`, `Qbio`, `Qs + Qlog`) are admitted on exactly that basis. The `{Qm}` entries are therefore read as the substrate declaration of the frozen/additive tuples themselves (their declared arithmetic substrate is `Qm`), superseding any reading of the column as a program-domain allowlist.

**Meet closure (T95).** The four profiles `{baseline, qir-prof-pure-1, qir-prof-strict-1, qir-prof-pure-strict-1}` are closed under `⊓`: `baseline ⊓ X = X`; `pure-1 ⊓ strict-1 = pure-strict-1` (the fieldwise meet takes `enc_max=min(5,4)=4`, `may_emit=false ∧ true=false`, and the equal tight ceilings); `pure-1 ⊓ pure-strict-1 = pure-strict-1`; `strict-1 ⊓ pure-strict-1 = pure-strict-1`. This closes the DCC meet-semilattice over the declared candidate profiles so any composition of them resolves to a registered member. `⊓` is **symmetric and commutative** and applies only to same-scope constraint intersection; it is distinct from the asymmetric module-import operator `◁` of §4.

**Loop-1 meet closure (draft.4, spec-only).** Adding `qir-prof-loop-1` (baseline tuple with `trip_ceiling = 8`) keeps the set closed under `⊓`: `loop-1 ⊓ loop-1 = loop-1`; `loop-1 ⊓ baseline = baseline` (every field equal except `trip_ceiling = min(8,1) = 1`); `loop-1 ⊓ pure-1 = pure-1`, `loop-1 ⊓ strict-1 = strict-1`, and `loop-1 ⊓ pure-strict-1 = pure-strict-1` (minima on both sides reproduce the tight tuples, `trip_ceiling = min(8,1) = 1`). No meet with `loop-1` produces an unregistered combination, because `loop-1` differs from `baseline` only in `trip_ceiling` and every other profile has `trip_ceiling = 1`. The choice `K = 8` is justified against `s_max = 4096` in §2/§3.4 terms: the pre-DP structural bound `(K+1)^k <= s_max` per SCC admits `k <= 3` back-edges (`9^3 = 729`; `9^4 = 6561` refuses fail-closed), the SCC-additive sum charges `9 x |SCC|` per single-loop SCC so sequential loops accumulate linearly, and `K = 16` would refuse `k = 3` outright (`17^3 = 4913`). Registration in code is T137 (QnIR) / T138 (QnLang); until then `qir-prof-loop-1` is unregistered in artifacts and lookup of it must reject.

`T93` looks a profile up by `V.prof` (envelope key 3) and must resolve it to exactly one record above; unknown IDs are `REJECTION_BY_GATEWAY`. `qir-prof-golden-2` must remain the default for the frozen corpus so `84/84` and all fixtures stay byte-identical.

### 3.1 Backward-compatible `Q(dcc) <ident>;` surface mapping (`T94` grammar/registry pass)

Existing identifiers are **preserved verbatim**; new ones are additive:

| `Q(dcc) <ident>;` | mapped `profile_id` (target-dependent) |
|---|---|
| `d`, `dc`, `dcc0`, `dcc1`, `dcc2`, `dcc3`, `dcc4` | `--target qir-enc-4` → `qir-prof-ext-calls-1`; `--target qir-enc-5` → `qir-prof-ext-bootstrap-1` (target baseline, preserving all current fixtures/tests byte-for-byte) |
| `dcc_pure_1` | `qir-prof-pure-1` |
| `dcc_strict_1` | `qir-prof-strict-1` |
| `dcc_pure_strict_1` | `qir-prof-pure-strict-1` |
| `dcc_loop_1` | `qir-prof-loop-1` (draft.4 additive; resolves only after T137/T138 land) |

Any other `Q(dcc) <ident>;` is **unregistered** and must be rejected at Gate 10 with `E_GROUNDING_VIOLATION` (`docs/qnlang.md` §6.2 row 10), ending today's silent parse-and-discard. This mapping changes no `.qnl` fixture: every existing identifier already maps to the profile its target emits.

**Fail-closed resolution (`T96`, implemented in candidate code).** `canonical_ident` and `qnir_name` are total over the five closed lattice states `{baseline, qir-prof-loop-1, qir-prof-pure-1, qir-prof-strict-1, qir-prof-pure-strict-1}` (draft.10 correction; `loop-1` added at draft.4/T138) and yield **no** identifier for any other combination. An unclosed composition (for example the asymmetric attenuation `d ◁ pure-1`, whose tight ceilings inherit the root `may_emit = true` at `enc_max = 5` — a tuple no registry profile has — fails closed with `E_GROUNDING_VIOLATION`; it is never rounded to the baseline `d`, and it never escalates `may_emit` or `enc_max`. (Draft.6 correction: the unclosed shape is produced by `◁` import attenuation, not by the symmetric meet, which is closed over the registry by §3.) `T98` added the fixture coverage: a CLI `--check`/`--emit-qir` on an unregistered identifier rejects with no envelope written, and the module loader rejects the unclosed meet. Draft.4 adds one required discrimination (T138): today's `canonical_ident` branches test only `s_max`/`c_max`/`f_max`/`enc_max`/`may_emit` and never `trip_ceiling`, so a `trip_ceiling = 8` baseline tuple would wrongly canonicalize to `d`; T138 must add the `dcc_loop_1` branch (`trip_ceiling = 8` at baseline ceilings, `enc_max >= 5`, `may_emit = true`) ahead of the baseline branch and require `trip_ceiling = 1` in the baseline branch explicitly.

## 4. Same-scope meet `⊓` vs module-import attenuation `P_root ◁ P_lib`

Composing a Qn in a context (`Q(use)`, `Q(pattern)`, `Q(workflow)`, `modal_as`) derives a **new immutable** effective profile `(Qn, P_eff)`; operands are **never mutated in place** (Axiom 13). Two distinct operators are declared:

- **`⊓` (symmetric, commutative).** The same-scope lattice meet over the closed five-state registry (§3, draft.10 correction), applied fieldwise below. It requires `may_emit = ∧` and a registered result; it is **not** used for `Q(use)` imports.
- **`◁` (asymmetric, non-commutative).** `dcc::attenuate` for `Q(use)`: `P_eff = P_root ◁ P_lib` inherits the **importing root's** `may_emit`, takes `min` of `enc_max` and every declared ceiling, and fails closed `E_GROUNDING_VIOLATION` when the result is unregistered. It is non-monotonic over the registry: `d ◁ pure-strict-1 → strict-1` (tight ceilings, `enc=4`, root `may_emit = true`), while `d ◁ pure-1` is **rejected** because no `(enc=5, emit=true, tight)` profile is registered in QnIR.

The fieldwise rules below describe `⊓`; under `◁` the `may_emit` rule is replaced as stated above:

- `Deps(P_eff) = Deps(P_inner) ∪ Deps(P_ctx)` (union: a composed program inherits all commitments; `ImplicitDeps = 0` at the sealed gateway still requires every used dependency declared).
- `enc_max(P_eff) = min(enc_max(P_inner), enc_max(P_ctx))`.
- `may_emit(P_eff) = may_emit(P_inner) ∧ may_emit(P_ctx)` under `⊓`; under `Q(use)` attenuation the rule is **`may_emit(P_eff) = may_emit(P_root)`** — a pure library never disables the importing root's emission authority (`T107`). The draft.2 `may_emit(P_ctx) = false` clause is superseded for import composition; it remains true only for the library's own profile.
- `domains(P_eff) = domains(P_inner) ∩ domains(P_ctx)`; `Qchem ∩ {Qs} = ∅` is preserved.
- `opt_cap(P_eff) = opt_cap(P_inner) ∩ opt_cap(P_ctx)`.
- `s_max`, `trip_ceiling`, `c_max`, `f_max`, `work_budget`, `leash_max`, `metabolic_cap`: `min` of declared ceilings, with **`unset` acting as the top element** (draft.10): `min(unset, x) = x` and `min(x, unset) = x` — a declared ceiling on either side governs, and the composed field is `unset` only when unset on both sides, so an unconstrained operand never erases the other side's ceiling (matching `dcc.rs` meet/attenuate).
- `gateway`, `κ_dcc`, `κ_t`: `max` of declared values (gateway charge is additive at the boundary; margins must not be weakened by composition).
- `τ_U`, `τ_t`, `τ_compute`, `α_compute`, `β_bus`, `ε_U`, `ε_t`: `max` of declared bounds (draft.8). A composition must not narrow a declared ceiling, so the widest bound governs every derived duration; `τ_U` and `τ_t` were already read by §5 under `P_eff` but their composition rule is stated only here.
- `f_clk_ref`, `L_exec`: `min` of declared floors (draft.8) — the slowest reference clock and the fewest execution lanes govern, so a composed profile can never claim a shorter `T_phys` than either operand alone.
- A telemetry field unset on either side remains `unset` and never defaults to a bound; any unset field forbids a `T_phys` claim for the composed profile, exactly as `calibrated(P_eff) = false` does.
- `calibrated(P_eff) = calibrated(P_inner) ∧ calibrated(P_ctx)`; `false` forbids `Q(reuse)` lookup-advantage and `T_phys` duration claims (`Q(bypass)` is decoupled from calibration per `simemp.md` §4.4 and needs no calibrated profile).

**Cross-module enforcement (`T107`).** `src/qnlangc/src/modules.rs` first checks every imported library under its own `Q(dcc)` profile, then — after `P_eff = P_root ◁ P_lib` is written onto the canonical root header — **re-checks every retained imported declaration with `gates::check` under `P_eff`**. A `dcc_pure_1` root importing a `d`/`dcc_strict_1` library that declares `![may_emit(...)]`, `emit`, or `Q(halt_with)` is rejected statically at Gate 13 with `E_UNDECLARED_TERMINAL_STATUS`, and no `.cbor` envelope is written; roots that own `may_emit` (`d ◁ d`, `d ◁ dcc_strict_1`, `dcc_strict_1 ◁ d`, `dcc_strict_1 ◁ dcc_strict_1`) remain accepted. An unclosed meet still fails closed `E_GROUNDING_VIOLATION`, never escalating to `d`.

### 4.1 Static / gateway rejection

- If any operation in `Qn` requires `enc > enc_max(P_eff)`, `may_emit = true` while `P_eff.may_emit = false`, a domain not in `domains(P_eff)`, or `opt_cap` not in `opt_cap(P_eff)`, the composition is **rejected statically** before lowering: `E_MODAL_OR_DOMAIN_LEAK` (domain/modal), `E_UNDECLARED_TERMINAL_STATUS` (emission), or `E_LOWERING_AMBIGUOUS`/target mismatch (encoding/opt-cap).
- If any declared ceiling in `Qn` exceeds the corresponding `min` in `P_eff`, reject with `E_SMAX_OR_BUDGET` (Gate 14); an unregistered/unknown `P_ctx` is `E_GROUNDING_VIOLATION` (Gate 10).
- At a sealed SIMEMP gateway, any discoverable undeclared dependency yields `ImplicitDeps > 0`; under `boc.md` §7 that is a Tier-1 `I_Id`/`I_Sec` failure → terminal status `REJECTION_BY_GATEWAY`, never a Tier-2 ranking burden. Tier-1 evidence uses `PASS`/`FAIL`/`UNRESOLVED`; `UNRESOLVED` that could change admission prevents a definitive `NO_ADMISSIBLE_CANDIDATE`.

**Verified `Q(use)` attenuation asymmetry (`T96`/`T98` fixtures).** A pure library import never disables the importing root's `may_emit`: `dcc_pure_1 ◁ dcc_strict_1` resolves to `dcc_pure_strict_1` (the pure root's `may_emit = false` is inherited while `◁` takes the minimum `enc_max`/`s_max`/`c_max`/`f_max`), whereas `dcc_strict_1 ◁ dcc_pure_1` resolves to `dcc_strict_1` (the strict root keeps `may_emit = true`, so its own `emit` remains authorized). A `dcc_pure_1` library that itself declares `![may_emit(...)]` is rejected by its own gates as `E_UNDECLARED_TERMINAL_STATUS`. This is the root-`may_emit` rule of §4, not an escalation.

**Loop-1 attenuation (draft.4, spec-only; T138 implements).** With `◁` = root-`may_emit` inheritance plus fieldwise minima (including `trip_ceiling`), every pair involving `loop-1` either resolves to a registered member or fails closed: `loop-1 ◁ baseline -> baseline` and `loop-1 ◁ loop-1 -> loop-1` (minima are the baseline tuple, `trip_ceiling = min(8,1) = 1` resp. `8`); **`loop-1 ◁ pure-1` is rejected** (`E_GROUNDING_VIOLATION`) — root-emit inheritance yields `(enc=5, emit=true, s_max=1024, trip=1, c_max=4, f_max=32)`, for which no profile is registered (the same shape as `d ◁ pure-1`); **`loop-1 ◁ strict-1 -> strict-1`** and **`loop-1 ◁ pure-strict-1 -> strict-1`** (root `may_emit = true` inherited, tight minima, `trip_ceiling = 1`). In the reverse direction every `X ◁ loop-1` resolves to `X` (`baseline`, `pure-1`, `strict-1`, `pure-strict-1` in turn): the library's `trip_ceiling = 8` never raises the result above the root's `trip_ceiling = 1`, so importing a loop-profile library into a trip-1 root yields the root's own profile (loop iterations inside the library remain bounded by the attenuated `1` — a library needing `trip > 1` must be imported only by a `loop-1` root, where `loop-1 ◁ loop-1 -> loop-1` preserves it). No pair escalates `enc_max`, `may_emit`, or any ceiling.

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

**Amendment (draft.6 — `f_max` status and `Q(bypass)` decoupling).** The baseline `f_max` sentence above is superseded for the current context: QnIR now enforces exact simultaneous-liveness `F_max` (T127) extended to every block's arity (`max(peak, max_b arity(b))`, T177) at the static gateway and runtime backstops in both artifacts. Honestly recorded residual gap: **qnlangc Gate 14 still checks callee `argc` only** — a callee whose peak simultaneous liveness (or non-entry block arity) exceeds `f_max` can pass Gate 14 and emit an envelope QnIR then rejects; compiler-side peak-liveness parity remains open. Separately, `Q(bypass)` admissibility no longer requires `calibrated = true` (decoupled per `simemp.md` v1.4.4 §4.4: governed solely by its `O(1)` algebraic identity preconditions); item 2 below is scoped accordingly.

**Amendment (draft.7 — exact `f_max` peak-liveness parity landed; `T192`).** The residual gap recorded above is closed for the emission path: `lower_with_target` computes the exact QnIR gateway metric `max(peak, max_b arity(b))` per callee over the emitted blocks (backward liveness mirroring QnIR T127, arity term T177) and rejects with `E_SMAX_OR_BUDGET` — no envelope — when it exceeds the resolved profile's `f_max`. Gate 14's pre-lowering `argc` conjunct is retained; the gates-only `--check` mode remains `argc`-only (documented residual). No profile value, charge, or fixture number changes.

**Amendment (draft.9 — `--check` lowering parity landed; `T203`).** The residual recorded above is closed for the CLI check path: `qnlangc --check` runs `analyze_with_target` on gate-clean programs and merges its diagnostics, so exact `F_max` peak-liveness and declared-budget exceedances reject `--check` with `E_SMAX_OR_BUDGET` identically to emission; Gate 14's pre-lowering `argc` conjunct is retained and gate-dirty programs short-circuit without lowering. No profile value, charge, or fixture number changes.

**`Q(rsi)` admissibility (Step-6.3 OptCap boundary).** A candidate implementation `c` is admissible **only if all** of:

1. `strategy(c) ∈ opt_cap(P_eff)`;
2. `calibrated(P_eff) = true` **when** `strategy(c) = reuse` (Axiom 14: an uncalibrated profile may not claim lookup advantage; `κ_dcc`/`κ_t`, `τ_U`, and `τ_t` must come from a Historical Calibration Benchmark receipt; `Q(bypass)` is decoupled from calibration per `simemp.md` v1.4.4 and needs no calibrated profile); a `T_phys` duration claim requires `calibrated(P_eff) = true` for the same reason (draft.8), and an uncalibrated profile reports the platform-invariant `U_crit` only;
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
- **T137:** `qir-prof-loop-1` (`trip_ceiling = 8`) registered in QnIR Rust (`bhat.rs` registry tuple) and Python (`qnir_ref.py`) with identical trip-traversal and pre-DP refusal parity fixtures (`src/qnir` `76/76`; `qnir_ref.py` `84/84`).
- **T138:** `dcc_loop_1` wired in QnLang (`dcc.rs`): `canonical_ident` loop branch ahead of baseline (tight/baseline require `trip_ceiling = 1`), `qnir_name` emits `qir-prof-loop-1` under both targets (`enc_max` is a ceiling), and a fieldwise `meet()` implements §4 beside the existing `attenuate()`; the full draft.4 closure table is test-asserted.
- **T139:** `Q(loop)` lowers to a reducible single-header multi-block `BR`/`JMP` loop under `trip_ceiling > 1` (trip-1 profiles keep the legacy unrolled path bit-for-bit); `max_path_charge` is a trip-aware `(block, remaining)` DP over dominator back-edges; Gate 14 rejects `trip(K)` above the profile ceiling.
- **T140:** `Q(fold)` likewise lowers to multi-block `BR`/`JMP` under `trip_ceiling > 1` (`ARR_LEN` once pre-loop, `(acc, i)` carried, empty ranges return `init`); Gate 14 counts literal fold iterations (`fold_iters`) and rejects ranges above the ceiling, counting folds in the SCC-additive sum only under `trip > 1` (dynamic endpoints uncounted statically).
- **T142:** lazy multi-block `Q(load)` `or_else` enabled inside callees (the T121 QnIR frame fix removed the blocker); fixture budgets re-adjudicated to measured `B_hat` (`qs_qlog` step `92 U` / route `176 U`, `call_worked` step `80 U`, envelope `1320` bytes); `src/qnlangc` `146/146`.
- **T180:** QnIR folds `OP_CALL` interiors inside the `B_hat`/`bhat_scc` DP per traversal in both artifacts (bottom-up; flat post-DP summation removed) with per-program runtime trip ceilings (`src/qnir` `96/96`; `qnir_ref.py` `84/84`).
- **T181:** `lower.rs` mirrors T180/T179 exactly (`dp_charge` in-DP folding + maximal-prefix latch terminals; emitted bytes unchanged; pins `20272`/`35956`/`40710`/`43672` intact).
- **T182:** Gate 14 uniform `(trip_ceiling+1)` pricing for every back-edge (loops and literal/dynamic folds) under `trip_ceiling > 1`, and path-sensitive affine evaluation in `gates.rs` (branch snapshots reconciled at joins, sequential `Q(2:split)` arms, loop-capture ban with carried-version exemptions, bare-expression drops); `src/qnlangc` `201/201`.

**Still open / unpromoted:**
- **T136 (this spec, draft.4):** `qir-prof-loop-1` / `dcc_loop_1` (`trip_ceiling = 8`) is specified candidate-only above; no code registers it yet. **T137 (QnIR):** register the tuple in `bhat.rs::profile_for_name` and the Python mirror with Rust==Python parity fixtures. **T138 (QnLang):** `dcc.rs` profile + `canonical_ident` `trip_ceiling` discrimination (§3.1) + Gate 14 trip accounting. **`Q(loop)`/`Q(fold)` multi-block lowering** under a `trip_ceiling > 1` profile follows T138. Until T137/T138 land, `qir-prof-loop-1` lookup rejects as unregistered. **Draft.5 supersession:** T137–T142 have since landed as recorded in the Implemented list above; the `leash`/`metabolic_cap` lowering and `Q(rsi)` OptCap / runtime-calibration items below remain open.
- `contract_tag` → `P_ctx` binding is declared here and gate-checked in part (`may_emit`, `budget`), but `leash`/`metabolic_cap` remain pass-through in lowering.
- `Q(rsi)` OptCap admission and runtime calibration remain **unpromoted and not exercised**: no committed vector drives `opt_cap` or a calibrated `reuse`/`bypass` advantage.
- **`T_phys` receipt vector (draft.8):** no committed vector exercises a `T_phys` bound, a `P_thermal` leash, or a duration receipt field. `docs/boc.md` §9.10 carries no duration field and Alpha does not add one, so `T_phys` is declarable and replayable from static tables but not yet receipted; promoting it into the receipt is a separate versioned artifact under `docs/boc.md` §14.
- Promotion of this candidate to native Qn semantics remains `[PENDING]` under `boc.md` §1.1.
- No `src/*` change is made here; `84/84` and K/C/B/F27/F6 (`E = 5a438424…15da`, trace `369ada2b…5866`) remain the verified baseline, now at `96/96` (`src/qnir`), `84/84` (`qnir_ref.py`), and `201/201` (`src/qnlangc`) after T180–T182 (the draft.3-era `48/48` and `116/116` figures above remain as their historical snapshots). QnLang `[PENDING]` and QnIR `[PENDING]` stand; promotion of this candidate remains `[PENDING]` under `boc.md` §1.1.
