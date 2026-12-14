---
layout: page
title: QnLang T196 Two-Layer Duration Contract promotion
description: Docs-only Axiom-13 promotion of U_crit (logical critical-path work in U) and T_phys (node-projected exact rational SI-seconds bound) into SIMEMP 1.5.0 §4.3/§4.4, dcc_profile draft.8, qphy 1.1.4, and the BOC 0.4.6 specification-version sync; no src/* change, no glossary slug, no term.html include
nav_exclude: true
---

# T196 — Two-Layer Duration Contract (docs-only promotion)

- Date: 2026-12-14.
- Baseline: `87a51220b8cd2e0bf8d10efba5a5a2a6103f44e4` (`main == origin/main`, clean; T194 sealed at `62180d5`, roadmap+boot commit `87a5122` on top).
- Scope (Tier-1 / F19): `docs/simemp.md` (1.4.4 -> 1.5.0), `docs/boc.md` (0.4.5 -> 0.4.6, version sync only), `docs/dcc_profile.md` (`v0.1.0-draft.7` -> `v0.1.0-draft.8`), `docs/qphy.md` (1.1.3 -> 1.1.4), `docs/logs/boc-u-guided-discovery-roadmap.md`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/*`, `docs/qnlang.md`, `docs/qnPrimitive.md`, `docs/qnir*`, `docs/qlog.md`, `docs/qm*.md`, `docs/index.md`, `docs/navigation.yml`, `docs/abstractionLayers.md`, `docs/AiReviews/*`, `docs/_data/glossary*`. Zero new glossary slugs, zero new `{% include term.html %}` tags. **Stopped before commit for review.**
- Pre-read (read-only D(Task) preflight, completed before any edit): SIMEMP §1/§2.2/§4.1/§4.3/§4.4/§5.3/§7 and all eight version records; BOC §2.3/§7.2/§9.10/§14 and all revision records; the whole of `docs/dcc_profile.md`; Qphy §4.1-§4.3/§5.1/§6.2/§7.1; QnPrimitive §1.15/§1.16/§5.9; QnLang §2.3 unit grammar, §6.2 Gate 9, §7.1; `src/qnlangc/src/dcc.rs`, `src/qnir/src/bhat.rs`, `src/qnir-py/qnir_ref.py`, `src/qnlangc/src/gates.rs` (telemetry mirroring and unit-string equality). Both log indexes for task-ID collisions.

## Design (what was promoted, and why it is a factorization)

- **`U_crit` replaces `D_crit`/`τ_ref`.** The roadmap's earlier proposal denominated the logical reference duration in a new work unit `τ_ref`. That would have created a second work quantum beside `U`, which SIMEMP §4.4 declares as *the* unit for static instruction costs and cross-node receipt verification, and it reused the `τ` prefix that means time everywhere else (`τ_t`, `τ_U`, `τ_compute`). The promoted symbol is `U_crit`, in `U`, and `τ_ref` is not introduced. `D_crit` survives only as the superseded spelling named once in the SIMEMP v1.5.0 alignment record.
- **One critical-path record, two projections.** `(U_op_crit, {hits_tier})` is the single declared record; `U_crit = U_op_crit + Σ_tier hits_tier · τ_U[tier]` (in `U`) and `T_phys <= ( τ_compute · U_op_crit + Σ_tier hits_tier · τ_t[tier] ) / ( f_clk_ref · L_exec )` (in `s`) are its logical and physical projections. Without that decomposition a scalar duration is not a function of anything declared, and "replayable from static tables" would be false.
- **`L_exec` constrained to `1` at Alpha.** Dividing a critical-path cycle bound by a lane count claims parallelism on work that is by definition not parallelisable. `L_exec > 1` is reserved strictly for Step 6.4 independent fork arms; within one causal path the lane floor is `1`. The roadmap, SIMEMP §4.4, and `dcc_profile` §2/§4 all state the constraint.
- **`τ_compute` is a factorization, not a new axis.** `Δt_compute_bound ≡ τ_compute · U_op_crit` ties the new per-profile coefficient to the existing per-candidate cycle bound of QnPrimitive §1.15, so `Admit(Q(reuse))` is unchanged and QnPrimitive needs no edit.
- **Bounds direction made explicit.** `τ_compute`, `τ_t`, `hits_tier`, `α_compute`, `β_bus` are upper bounds; `f_clk_ref` and `L_exec` are *floors*. Dividing ceilings by declared floors is what makes `T_phys` an upper bound rather than an estimate.
- **Exactness.** `T_phys` is an exact rational (`num`/`den`, the `rat`/`Qleaf` discipline); `1 / f_clk_ref` is never formed in floating point. The thermal leash is cross-multiplied as `E_phys · 1 <= P_thermal · T_phys`, so `unit(J/s) · unit(s) = unit(J)` holds by construction.
- **Qphy gains the rate coupling it was missing.** `P_thermal` was declared in Watts in SIMEMP §4.4 but appeared in no inequality, so the thermal leash was unenforceable: a rate needs a duration. Qphy §6.2 now carries the cross-multiplied rate form, and Qphy §5.1 types duration as `Qphy<unit(s), T>` and power as `Qphy<unit(J/s), T>`.
- **BOC scope held to the version sync.** `U_crit`/`T_phys` are **not** `LexKey` components and **not** receipt fields. BOC §9.10 gains no duration field, because adding one is a receipt-field change requiring its own versioned artifact under §14. This keeps the T196 diff to the synchronized `boc`/`simemp` version strings and one §14 sentence.

## Verification (docs-only; no tests executed)

| Event | Command | Result | Exit |
|---|---|---|---|
| SUCCESS | `git rev-parse HEAD` / `origin/main` / `git status --porcelain` | `87a5122` both, empty status | 0 |
| SUCCESS | Baseline hygiene before edits | simemp 24/24, boc 6/0, dcc 0/0, qphy 32/32; backticks even; dollar counts 0/0/0/176; no BOM; CRLF on all four | 0 |
| SUCCESS | `git diff --check` after edits | no whitespace errors (one expected LF->CRLF notice on the LF roadmap) | 0 |
| SUCCESS | Hygiene after edits | simemp 24/24 (`$` 0, bt 736 even), boc 6/0 (`$` 0, bt 836 even), dcc 0/0 (`$` 0, bt 1778 even), qphy 32/32 (`$` 180 even, bt 472 even) | 0 |
| SUCCESS | `grep` for `D_crit`/`τ_ref` across the five docs | none in boc/dcc/qphy/roadmap; one supersession sentence in simemp | 0 |
| SUCCESS | `git status --porcelain` scope check | only the 5 spec/roadmap files modified at this point | 0 |

No `UNDECIDABLE` events. No Rust, Python, fixture, pin, or envelope byte was touched, so no test run was warranted or performed.

## Frozen artifacts

`src/qnir` remains **106/106** and `src/qnlangc` **218/218** by construction: `dcc.rs::DccProfile` and `bhat.rs::Profile` carry no telemetry field, `qnir_ref.py` has no telemetry token, QnLang erases `unit(...)` into the bound at lowering, and Gate 9 only compares unit strings on `+`/`-`. `s` is already a declared `unit_atom` and `J/s` a declared `unit_expr` ratio, so the new `Qphy<unit(s), T>`/`Qphy<unit(J/s), T>` anchors need no grammar or gate change. K/C/B/F27/F6 digests, `qir-prof-golden-2`, and the 84/84 corpus are untouched. QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried (out of T196 scope)

- `T_phys` is declarable and replayable from static tables but **not receipted**: BOC §9.10 has no duration field and Alpha does not add one. Promoting it into the receipt is a separate versioned artifact.
- `U_crit`/`T_phys` are not `LexKey` components. `U_crit` is a longest-path work bound and `ΔW_worst` a total work bound; ordering on `U_crit` would change Tier-2 semantics, so it needs its own review.
- `L_exec > 1` stays deferred to Step 6.4 and is meaningful only across independent fork arms.
- No runtime vector exercises a `T_phys` bound or a `P_thermal` leash; `dcc_profile` §6 records this.
- `docs/AiReviews/*` dossiers embed stale pre-1.4.4 SIMEMP/BOC copies; they are historical review snapshots and were deliberately not updated.
- **T195 remains reserved** for `Q(2:if)`/`Q(match)`/`Q(break)` structured-control completion; T196 is a distinct docs-only ID, so the roadmap's four T195 dependency citations stay intact.
