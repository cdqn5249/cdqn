---
layout: page
title: T92 DCC Profile Registry & Monotonic Attenuation candidate spec
description: Add docs/dcc_profile.md candidate spec (Axiom 13/14), calibrate full-suite timeout 480s -> 540s, receipt and boot refresh; no source/frozen-spec edits.
nav_exclude: true
---

# QnLang T92 — DCC Profile & Monotonic Attenuation candidate spec

- Date: 2026-12-06
- HEAD before work: `1f28e1195f8305f6434e019e0815134ec00d9bd7` (`main == origin/main`, `git diff HEAD --stat` empty; verified). Read-only `D(Task)` preflight completed first (Q(dcc) identifiers `d`, `dc`, `dcc0`–`dcc4`; `qir-prof-*` IDs: `golden-1/2`, `ext-containers-1`, `ext-calls-1`, `ext-bootstrap-1`; no existing attenuation/capability-mask convention).
- Status: **Candidate Specification — Not Promoted**; QnLang `[PENDING]`, QnIR `[PENDING]`.

## Strict F19 / allowed edits
Edit/create ONLY `docs/dcc_profile.md`, `docs/logs/OPENCODE_RUNBOOK.md`, `docs/logs/qnlang/t92-dcc-profile-attenuation-spec.md`, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/qnlang.md`, `docs/qnPrimitive.md`, `docs/simemp.md`, `docs/boc.md`, `docs/_data/glossary`, `docs/index.md`. No glossary slugs or `{% include term.html %}` tags in the new spec (plain Markdown/backticks). No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 1 — `docs/dcc_profile.md` (`v0.1.0-draft.1`)
- **Axiom 13/14 + `boc.md` §1.1:** new immutable versioned artifact; candidate explicitly tagged; uncalibrated profiles may not cross a SIMEMP gateway or claim `reuse`/`bypass` advantage. No in-place mutation of predecessors.
- **Frozen-core preservation:** `qir-prof-golden-2` bit-for-bit (`gateway=20 U`, `charge[1..16]=4 U`, `trip_ceiling=1`, `s_max=4096`, `c_max=8`, `f_max=64`, `qir-enc-2`); `84/84`, `E=5a438424...15da`, trace `369ada2b...5866`, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a` unchanged.
- **Canonical `P` fields:** `profile_id`; `dependencies` (`Q(use)` sha-256, `deps`/`Π_D`, `ImplicitDeps=0` at sealed gateway); `capabilities` (`enc_max`, `may_emit`, `domains` with `Qchem ∩ {Qs}=∅`, `opt_cap ⊆ {linear,cow,z_min,reuse,bypass}`); `constraints` (`gateway>=20`, `s_max 1..=4096`, `trip_ceiling 1..=4096`, `c_max 1..=8`, `f_max 1..=64`, optional `work_budget`/`leash_max`/`metabolic_cap`); `telemetry_schema` (`calibrated`, `(α_compute,β_bus)`, `τ_t`, `(κ_dcc,κ_t)∈[1,64]`, presets 2/4).
- **Closed registry:** frozen `golden-2`, `ext-containers-1`, `ext-calls-1`, `ext-bootstrap-1` at existing canon bounds; additive `qir-prof-pure-1` (`enc_max=qir-enc-5`, `may_emit=false`, `s_max=1024`, `trip=1`, `c_max=4`, `f_max=32`, `gateway=20`, `opt_cap={}`) and `qir-prof-strict-1` (`enc_max=qir-enc-4`, `may_emit=true`, same ceilings, `opt_cap={}`). Unknown IDs → `REJECTION_BY_GATEWAY` (T93).
- **`Q(dcc)` mapping (T94):** preserve `d`, `dc`, `dcc0`–`dcc4` → target baseline (`qir-enc-4`→`qir-prof-ext-calls-1`; `qir-enc-5`→`qir-prof-ext-bootstrap-1`) so existing fixtures/tests byte-identical; add `dcc_pure_1`→`qir-prof-pure-1`, `dcc_strict_1`→`qir-prof-strict-1`; unregistered ident → Gate 10 `E_GROUNDING_VIOLATION` (ends silent erasure).
- **Monotonic attenuation `P_eff = P_inner ⊓ P_ctx`:** no in-place mutation of `P_inner`. `Deps` union; `enc_max = min`; `may_emit = and` (pure `Library` forces false); `domains = ∩`; `opt_cap = ∩`; `s_max/trip_ceiling/c_max/f_max/work_budget/leash_max/metabolic_cap = min`; `gateway/κ_dcc/κ_t = max`; `calibrated = and`. Rejections: `E_MODAL_OR_DOMAIN_LEAK`, `E_UNDECLARED_TERMINAL_STATUS`, `E_LOWERING_AMBIGUOUS`, `E_SMAX_OR_BUDGET`, `E_GROUNDING_VIOLATION`, `REJECTION_BY_GATEWAY` at sealed gateway with `ImplicitDeps > 0`.
- **`contract_tag` binding:** `Qs/Qphy/Qchem/Qbio/Qlog/budget/leash/metabolic_cap/may_emit` → `P_ctx` fields; no silent drop. **`Q(rsi)` rule:** `strategy(c) ∈ opt_cap(P_eff)`, `calibrated` when `reuse`/`bypass`, `ImplicitDeps=0`, `ΔW_worst(c) <= work_budget(P_eff)` (`boc.md` §7); two-axis `κ_dcc`/`κ_t` predicate from `qnPrimitive.md` §1.15/§5.9 preserved.

## Step 2 — runbook calibration
`docs/logs/OPENCODE_RUNBOOK.md`: full `src/qnlangc` `1x` final gate **`480s` → `540s`**, with measured note: T91 `470.6s` (only `9.4s` margin under old cap); earlier T88b `391.1s`, T89 `376.1s`, T90 `368.2s`, T87 `383.4s`. Re-calibrate if host changes.

## Step 3 — verification
- `git diff --check`: EXIT=0. New/edited docs LF, no BOM; `CONTEXT_BOOT.md` `<= 40` lines UTF-8, no self-hash amend loops.
- No `cargo test` run: doc/spec-only task. Verified baseline at `1f28e11` preserved: `src/qnir` **41/41**, `84/84` goldens + K/C/B/F27/F6, read-only `src/qnlangc` **91/91** (T91).
- Push/sync via MCP `tools.github.push_files` if available, else authenticated `git push` (`GITHUB_PERSONAL_ACCESS_TOKEN`); `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD == origin/main`, `git diff HEAD --stat` empty.

## Deferred
T93 (registry lookup by `V.prof`), T94 (`Q(dcc)` mapping + Gate 10 + `contract_tag` binding), T95+ (monotonic meet + `Q(rsi)` OptCap/calibration enforcement). No source change here.
