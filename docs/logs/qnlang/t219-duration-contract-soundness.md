---
layout: page
title: T219 duration-contract bound-direction and projection repairs
description: SIMEMP v1.5.1 and Qphy v1.1.5 amendments repairing the Two-Layer Duration Contract - thermal leash redeclared against a lower duration bound, U_crit/T_phys projections separated by path maximization, L_exec read as 1 along a single path, Pi_D binding extended to tau_compute, and bus power bound at the maximum clock; docs-only, no code or charge changes
nav_exclude: true
---

# T219 — Duration-contract bound-direction and projection repairs

- Date: 2026-12-16.
- Baseline: `b9bd71b35fd7961cb2c99cea1143c0f174020e66` (`main == origin/main`, clean; T218 sealed first under the standing check-last-sealing rule).
- Scope (F19 strict, docs-only): `docs/simemp.md` (v1.5.1), `docs/qphy.md` (v1.1.5), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer-level updates only). Forbidden untouched: all `src/*`, `docs/qnlang.md`, `docs/dcc_profile.md`, `docs/boc.md`, `docs/qnir*.md`, `docs/qnir_goldens.md`, `docs/index.md`, `README.md`, glossary. **Stopped uncommitted for review.**
- BOC draft rationale: after T217 (R3) and T218 (Q5) closed the code-side Tier-1 defects, the remaining A-class items on the verified T216 matrix are the I_Met duration-contract defects C1/C2/D2 (severity Tier-1, coupling low because no code enforces the duration contract today, ΔW = 0). B-class spec items Q1-Q3 rank below them two-stage.

## Verified findings (pre-read against sealed T218 baseline)

- C1 (A): `docs/simemp.md` condition 5 checks `E_phys · 1 ≤ P_thermal · T_phys` with `T_phys` an upper bound; `docs/qphy.md` §6.2 rate coupling repeats it. Faster-than-worst-case execution violates the cap undetected. No code enforces the leash (telemetry metadata only).
- C2 (A, latent at Alpha): condition 1 declares one critical-path record projecting both `U_crit` and `T_phys`; the reviewer's branch counterexample is arithmetically correct (work-maximizing and cycle-maximizing paths differ). Condition 4's `U_crit ≤ ΔW_worst(c)` claim lacked the partition scope that makes it provable once tier hits are nonzero.
- C3a (B): Layer-2 formula divides by `L_exec` while condition 2 itself declares dividing a critical-path bound by lanes unsound; masked by `L_exec = 1` at Alpha.
- C3b (B): the §4.4 `Π_D` binding sentence binds only `(τ_U, τ_t)`; `τ_compute` feeds `Admit(Q(reuse))` (condition 4) without a binding sentence, and condition 5's never-feeds-back scope was ambiguous against the v1.4.3 refinement.
- D2 (A with C1): `docs/qphy.md` §4.3 binds bus-power frequency to the minimum clock `f_clk_ref`; `P_bus` grows with `f`, so worst-case dissipation is under-bounded.

## Amendments applied (Axiom 13, additive, baseline verbatim)

- `docs/simemp.md` v1.5.1 (Alignment Record (v1.5.1) + §4.4 Amendment [v1.5.1]): thermal leash redeclared against a declared lower duration bound `T_phys_min` (best-case floors over the least-cost path, cross-multiplied) or an enforced pacing window, with no admissible rate claim from the upper bound alone; `U_crit`/`T_phys` projections maximize over paths separately (componentwise mixing forbidden), `hits_tier` scoped to `Q(reuse)` lookups with all other work compute-class; condition 4 restated under that partition; `L_exec` read as 1 along any single causal path; `Π_D` binding extended to `(τ_U, τ_t, τ_compute)` and never-feeds-back scoped to runtime-sampled values (static tables may govern admission; projections remain telemetry read by no predicate).
- `docs/qphy.md` v1.1.5 (Revision Record (v1.1.5) + §4.3/§6.2 amendments): bus dissipation binds `f_clk_max` (ceiling clock for power) while `f_clk_ref` remains the cycle-bound reference for duration; rate coupling checked against `T_phys_min` or the pacing window, superseding the upper-bound reading. `f_clk_ref` declarations elsewhere (duration dual) are unchanged in role.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Seal check: verify T218 9-path diff + `git diff --check`, commit, push (ASKPASS shim retry, shim deleted, token never printed), fetch + empty `diff -w` + `reset --hard` | T218 sealed `b9bd71b35fd7961cb2c99cea1143c0f174020e66` | 0 | <300 s |
| SUCCESS | D(T219) preflight reads (T216 matrix C1/C2/C3a/C3b/D2, simemp §4.4 conditions 1-5 verbatim, qphy §4.2/§4.3/§6.2, version sites) | findings confirmed against sealed baseline | 0 | read-only |
| SUCCESS | Hygiene: `git diff --check`; `terms_used` bijections preserved on simemp/qphy (no include changes); simemp dollar 0; qphy dollar parity unchanged (no new dollar sign added); backticks even; no BOM; boot at most 40 lines | EXIT=0 | 0 | — |

No test runs: docs-only constitutional amendment, no code, charge, opcode, or fixture surface exists for the duration contract (CANDIDATE telemetry metadata under Axiom 14). No `FAILURE` or `UNDECIDABLE` events.

## Residuals carried

- `T_phys_min` best-case floor tables (`τ_compute` minimum, per-tier `τ_t` minima, `f_clk_max`) are declared by this amendment as onboarding-qualified static bounds; their concrete profile values land with the DCC profile declarations (no profile editor in this task).
- C4 (DCC unset spec text; code already top semantics), C5 (BOC pairwise skipping), C6-C9, domain items D1/D3-D12 (including qphy §6.2 kinetic/potential formula omission D1 and §5 table widths D12), and Q1-Q3 (QnLang spec wave) remain for their ranked waves. D1 is adjacent to §6.2 but was not folded in: it needs its own formula/prose reconciliation.
- QnIR and QnLang remain `[PENDING]`; SIMEMP/Qphy remain CANDIDATE absence-of-promotion unchanged in status wording.
