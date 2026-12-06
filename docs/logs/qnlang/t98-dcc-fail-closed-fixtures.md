---
layout: page
title: T98 fail-closed DCC lattice fixtures
description: Fixture-level tests for the T96 fail-closed DCC guard (Gate 10 on unknown Q(dcc), E_GROUNDING_VIOLATION on an unclosed meet, mixed-meet Q(use) closure and no escalation).
nav_exclude: true
---

# QnLang T98 — fail-closed DCC lattice fixtures

- Date: 2026-12-06
- HEAD before work: `b0dec9c5d36bf9acc43fe580f80ddcbf88f92756` (`main == origin/main`, clean; verified).
- Scope (F19): edit ONLY `src/qnlangc/tests/dcc_profile.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc/src/` change (no fail-closed bug found), no `src/qnlangc-stage1`, `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/dcc_profile.md`, glossary or `docs/index.md`. No commit/push (per task). 2-try STOP not triggered. No `UNDECIDABLE`.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `docs/dcc_profile.md` §3/§3.1/§4/§4.1, `t96-dcc-lattice-fail-closed`, QnLang index, `dcc_profile.rs`, `dcc.rs`/`modules.rs`/`gates.rs`/`lower.rs`.

## Added tests (`src/qnlangc/tests/dcc_profile.rs`, +3; existing 7 intact)
### `unclosed_meet_and_unknown_dcc_fail_closed`
- Unknown `Q(dcc)` identifiers `bogus`, `DCC_PURE_1`, `dcc_pure_strict_2`, `dcc5`: `dcc::for_ident == None`; Gate 10 `E_GROUNDING_VIOLATION`; the real CLI `--check` exits non-zero and prints `E_GROUNDING_VIOLATION`; `--emit-qir` exits non-zero and **creates no `.cbor`** (never a `d` fallback envelope).
- Unclosed meet `attenuate(baseline, dcc_pure_1)` (root `d` importing a pure library): `modules::load_program` returns `E_GROUNDING_VIOLATION` (no canonical lattice member), never `d`.
### `use_meet_table_matches_declared_lattice`
Mixed-meet `Q(use)` compositions over `{baseline, dcc_pure_1, dcc_strict_1, dcc_pure_strict_1}`; each case asserts the effective header ident and the resolved `may_emit`/`enc_max` (falsifiable, no escalation):
| root ⊓ lib | effective | may_emit | enc_max |
|---|---|---|---|
| d ⊓ d | d | true | 5 |
| d ⊓ strict | dcc_strict_1 | true | 4 |
| d ⊓ pure | **E_GROUNDING_VIOLATION** (unclosed) | — | — |
| d ⊓ pure-strict | dcc_strict_1 | true | 4 |
| pure ⊓ strict | **dcc_pure_strict_1** | false | 4 |
| strict ⊓ pure | dcc_strict_1 | true | 4 |
| pure ⊓ pure | dcc_pure_1 | false | 5 |
| pure-strict ⊓ pure | dcc_pure_strict_1 | false | 4 |
| pure-strict ⊓ strict | dcc_pure_strict_1 | false | 4 |
| pure ⊓ pure-strict | dcc_pure_strict_1 | false | 4 |
| strict ⊓ strict | dcc_strict_1 | true | 4 |
### `pure_library_with_may_emit_rejects_cleanly`
A `dcc_pure_1` library declaring `![may_emit(receipt)]` is rejected by its own gates with `E_UNDECLARED_TERMINAL_STATUS` (importing root is `dcc_strict_1`).

Every assertion names a specific diagnostic code or a specific rejected/effective state; none is merely "does not panic".

## Verification (all waited; real exit codes; hard limits)
- `--test dcc_profile` (90s): **10/10**, EXIT=0 (~0.5s).
- Full `src/qnlangc/` ONCE (600s): **107/107 `SUCCESS`, EXIT=0 (~378.5s)** (104 + 3).
- Read-only `src/qnir` (90s): **48/48**, EXIT=0. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`.
- `git diff --check`: EXIT=0.

## Frozen artifacts (unchanged)
`84/84`, K/C/B/F27/F6, `src/qnir` 48/48. No `src/qnlangc/src` edit, no `src/qnir*`, no frozen-spec edit.

## Remaining nuance (honest)
- The lower-level defensive `E_GROUNDING_VIOLATION` branch (an unclosed profile reaching `lower`) is not reachable through a registered `Q(dcc)` ident; the unclosed-meet path is exercised at the `modules` boundary instead.
- `Q(match)` eager arm evaluation, `Q(metric_dot)` Pair, `Q(2:chirality)`, `BR/JMP`, Rust `CONST`/`DIV(MIN/-1)` panic corners, Stage-1 emit remain deferred.
