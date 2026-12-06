---
layout: page
title: T97 structural QType and runbook 600s calibration
description: Replace string type maps with a structural QType in qnlangc (gates/lower), add differential equivalence tests, and calibrate the full-suite timeout 540s -> 600s.
nav_exclude: true
---

# QnLang T97 — structural `QType` + calibrated full-suite timeout

- Date: 2026-12-06
- HEAD before work: `5768fd7e3bad277cf01fd8da02a2914b1de8b8be` (`main == origin/main`, `git diff HEAD --stat` empty; verified). Read-only `D(Session)` + `D(Task)` preflight completed first.
- Scope (F19): edit ONLY `src/qnlangc/src/{qtype,lib,gates,lower}.rs`, `src/qnlangc/tests/qtype.rs`, `docs/logs/OPENCODE_RUNBOOK.md`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnir*`, no `src/qnlangc-stage1` tracked content, no `parser.rs`/`ast.rs`/`modules.rs`/`exposer.rs`. No commit/push (per task). 2-try STOP not triggered. No `UNDECIDABLE`.

## Step 1 — `src/qnlangc/src/qtype.rs` (new; `lib.rs` exports `qtype`)
`pub enum QType`: `UInt{bits}`, `Bool`, `Qm{lo,hi}`, `Qd{lo,hi,scale}`, `Rat{num,den}`, `QLeaf{kappa,z,q,axis}`, `Tuple(Vec)`, `Array{elem,cap}`, `Table{key,val,cap}`, `Blade{axes,elem}`, `Qphy{unit,elem}`, `Sim{a,b}`, `Alias(String)`, `Contract{base,items}`, `Unknown(String)`.
Methods (only the needed set): `parse` (total; `Unknown` on unrecognized syntax; balances `<>`/`()`/`[]`), `resolve` (visited-set alias chase; cycles fail closed to an `Alias`), `bound_hi`, `range`, `tuple_fields`, `array_parts`, `is_known_scalar`.
Legacy semantics preserved exactly, including the quirky `Contract` (`T![...]`) behavior: `bound_hi` keeps only `Qd`/`rat` prefix bounds, `range` is always `None`, `tuple_fields`/`array_parts` delegate to the base (the legacy `strip_prefix` ignored the suffix), and `is_known_scalar` keeps only the prefix-class bases (`Qm`,`Qd`,`rat`,`Qleaf`,`Qphy`,`sim`,`Q(blade)`), never `u64`/`bool`.

## Step 2 — migration
- `gates.rs`: `Facts.types: HashMap<String, QType>`; `resolve_type` = `QType::parse(ty).resolve(types)`; `shape_of_type`/`static_proj_base` resolve structurally; `type_range` = `QType::range`; `is_container_ty` = recursive `has_container`; unit text moved to `Facts.units` (kept out of the structural map); the `qm_bounds`/`tuple_fields`/`is_known_scalar`/`array_parts` string helpers were removed; `width_of` replaced by a `QType::UInt{bits}` match.
- `lower.rs`: `Erased.type_defs: HashMap<String, QType>`; `Emitter.types: HashMap<String, QType>`; `bound_hi` delegates to `QType::bound_hi`; duplicated `cap_of`/`array_parts` removed (`array_parts_of` uses `QType::array_parts`; `cap_any`/`ctor_cap` cover the legacy text-scan uses); `resolve_ty` operates on `QType`.

## Step 3 — `src/qnlangc/tests/qtype.rs` (6 tests)
Differential equivalence against the reproduced legacy oracle over 31 qtype forms (fixtures/spec forms, nested tuples/arrays, `Qd` negative bounds, `Unknown`), plus alias chain, alias cycle (terminates, fails closed), `Contract` suffix preservation (every method vs the oracle), `Qd` negative bounds and `Unknown` totality.

## Verification (all waited; real exit codes; hard limits)
- `--test qtype` (90s): **6/6**, EXIT=0 (~0.7s).
- `--test dcc_profile` (90s): **7/7**, EXIT=0 (~1.2s).
- `--test stage1_emit` (330s): **2/2**, EXIT=0 (~233.8s).
- Full `src/qnlangc/` ONCE (600s): **104/104 `SUCCESS`, EXIT=0 (~385.8s)** (98 + 6 `qtype`).
- Read-only `src/qnir` (90s): **48/48**, EXIT=0 (~2.6s); `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` -> `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS` (~0.7s).
- `git diff --check`: EXIT=0.

Two full-suite regressions were caught and fixed during the migration (honest record): (1) `split::gate_rejects_static_tuple_arity_and_non_tuple_projections` because `shape_of_type` no longer resolved `Q(type)` aliases before reading tuple fields; (2) `t74_nested_call_bhat::nonzero_entry_arg_nested_call_value_and_parity` because a contract-suffixed `Q(array)<...>![...]` lost its legacy `array_parts`. Both targeted reruns pass.

## Runbook calibration
`docs/logs/OPENCODE_RUNBOOK.md`: full `src/qnlangc` `1x` gate **`540s -> 600s`**, recording T96's `523.7s` at `5768fd7` (`16.3s` margin) and the earlier T92 `480s -> 540s` calibration (T91 `470.6s`).

## Frozen artifacts (unchanged)
`84/84`, K/C/B/F27/F6, `src/qnir` 48/48. No `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/qnlang.md`, `docs/dcc_profile.md`, glossary or `docs/index.md` edits.

## Remaining nuance (honest)
- The legacy `Contract` quirks are preserved (not fixed); correcting them would be a versioned semantic change.
- `cap_any` reproduces the legacy first-`cap(` scan order; `ctor_cap` covers the `T|cap(N)` ctor text.
- No commit/push was made (per task); the working tree carries the T97 edits.
