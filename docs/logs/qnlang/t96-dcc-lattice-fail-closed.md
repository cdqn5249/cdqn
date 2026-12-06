---
layout: page
title: T96 dcc_pure_strict_1 wiring and fail-closed DCC lattice
description: Wire dcc_pure_strict_1 to qir-prof-pure-strict-1, make canonical_ident/qnir_name total over the 4 closed lattice states (no d fallback), add mixed-meet Rust==Python parity tests.
nav_exclude: true
---

# QnLang T96 — `dcc_pure_strict_1` wiring and fail-closed DCC lattice

- Date: 2026-12-06
- HEAD before work: `6503495fc2733971a6d926e9b0bd893643c0efe0` (`main == origin/main`, `git diff HEAD --stat` empty; verified; `src/qnlangc-stage1` tracked untouched).
- Scope (F19 strict): edit ONLY `src/qnlangc/src/{dcc,modules,lower}.rs`, `src/qnlangc/tests/dcc_profile.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/dcc_profile.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1/`, fixtures. No `gates.rs` change needed. 2-try STOP not triggered. No `UNDECIDABLE`.

## Step 1 — code
### `src/qnlangc/src/dcc.rs`
- `for_ident("dcc_pure_strict_1")` -> `DccProfile::pure_strict()` (`enc_max=4`, `may_emit=false`, `s_max=1024`, `trip_ceiling=1`, `c_max=4`, `f_max=32`).
- `canonical_ident -> Option<&'static str>` over the four closed states:
  - tight + `!may_emit` + `enc_max==4` -> `dcc_pure_strict_1`
  - tight + `!may_emit` + `enc_max>=5` -> `dcc_pure_1`
  - tight + `may_emit` + `enc_max==4` -> `dcc_strict_1`
  - `may_emit` + `enc_max>=5` + `s_max=4096` + `c_max=8` + `f_max=64` -> baseline `d`
  - else `None`.
- `qnir_name -> Option<&'static str>`; the `d` fallback is removed. `d..dcc4` baseline and standalone `dcc_pure_1` (both targets -> `qir-prof-pure-1`) are unchanged.
### `src/qnlangc/src/modules.rs`
- After attenuation, only rewrite the in-memory header when `eff != own_prof`; an unclosed meet returns `E_GROUNDING_VIOLATION` instead of escalating to `d`.
### `src/qnlangc/src/lower.rs`
- Key 3 uses `qnir_name(...)`; an unclosed meet pushes `E_GROUNDING_VIOLATION` (`unclosed DCC profile meet`) and `ok=false` (no CBOR), so no fallback envelope is ever emitted.

## Step 2 — `src/qnlangc/tests/dcc_profile.rs` (+2; existing 5 intact)
1. `pure_strict_standalone_lattice`: key 3 `qir-prof-pure-strict-1` + Rust==Python execution parity; `qir-enc-5` -> `E_TARGET_MISMATCH`; `emit`/`Q(halt_with)`/`![may_emit]` -> `E_UNDECLARED_TERMINAL_STATUS`; depth-5 -> `E_SMAX_OR_BUDGET`; `2^12` loops -> `E_SMAX_OR_BUDGET`.
2. `mixed_meet_fails_closed` (temp `.qnl` deleted after):
   - root `dcc_pure_1` imports `dcc_strict_1` -> key 3 `qir-prof-pure-strict-1` (NOT `d`) with parity success; rejects `emit`, `qir-enc-5`, depth-5, `2^12` loops.
   - root `dcc_strict_1` imports `dcc_pure_1` -> key 3 `qir-prof-strict-1` with parity success (root `emit` preserved); a pure library declaring `![may_emit]` is rejected `E_UNDECLARED_TERMINAL_STATUS`.

### Observed pins (read-only scratch, `qir-enc-4`, `--budget 200000`, Rust==Python)
- `dcc_pure_strict_1` standalone (`Q(1)->a; a+Q(1)->c;`): `B_hat=40`, `Work(E)=40 U`, `n=5`, `final P1=4add528685dec2df0da7472a250c9c0922daec46168b428be541be46be1f23f0`, trace root `04ac75b7...627a9e`.
- Mixed-meet successes are asserted by the parity helper (`r.b_hat`, `key_lines`, `P1`) rather than hardcoded numeric pins.

## Step 3 — verification (all waited; real exit codes; no UNDECIDABLE)
1. `--test dcc_profile` (90s): **7/7, EXIT=0**.
2. `--test modules` (90s): **9/9**; `--test t56_safety_gates`: **4/4**; `--test bootstrap`: **9/9**; all EXIT=0.
3. Full `src/qnlangc/` ONCE (540s): **98/98 `SUCCESS`, EXIT=0** (~523.7s; 96 + 2; under the 540s limit but close).
4. `src/qnir` (90s): **48/48**, EXIT=0. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`.
5. `git diff --check`: EXIT=0.

## Frozen artifacts (unchanged)
`84/84`, K/C/B/F27/F6, `src/qnir` 48/48. No `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/dcc_profile.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1` or fixture edits.

## Step 4 — sync
Push via MCP `tools.github.push_files` if available, else authenticated `git push`; `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD == origin/main` + `git diff HEAD --stat` empty.

## Remaining nuance (honest)
- The fail-closed path is a guard: the four registered profiles are meet-closed, so `E_GROUNDING_VIOLATION` for an unclosed meet is not exercised by a committed test (it would need an out-of-registry profile combination).
- `Q(match)` eager arm evaluation / no payload binding, `Q(metric_dot)` Pair, `Q(2:chirality)`, `BR/JMP`, Python big-int overflow, Stage-1 emit, and the Rust `CONST`/`DIV(MIN/-1)` panic corners remain deferred.
