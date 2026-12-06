---
layout: page
title: T94 DCC profile registry, attenuation and gates in qnlangc
description: Enforce the closed Q(dcc) registry, P_eff = P_inner ⊓ P_ctx across Q(use), may_emit/s_max/c_max/f_max gates, and key-3 V.prof emission; no src/qnir change.
nav_exclude: true
---

# QnLang T94 — DCC registry, monotonic attenuation and gates

- Date: 2026-12-06
- HEAD before work: `5518fb3135110de19981c8ecb2af7dbd1f40abcc` (`main == origin/main`, `git diff HEAD --stat` empty; verified; `src/qnlangc-stage1` tracked untouched).
- Scope (F19 strict): edit/create ONLY `src/qnlangc/src/{lib,gates,modules,lower}.rs`, new `src/qnlangc/src/dcc.rs`, `src/qnlangc/tests/dcc_profile.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/dcc_profile.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1/`, `src/qnlangc/tests/fixtures/`. 2-try STOP not triggered. No `UNDECIDABLE`.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `docs/dcc_profile.md`, `docs/logs/qnlang/index`, `docs/logs/qnir/t93-profile-registry-parity`, `src/qnlangc/src/{lib,gates,modules,lower}.rs`.

## Step 1 — implementation
### `src/qnlangc/src/dcc.rs` (new; `lib.rs` exports it)
- `DccProfile { ident, enc_max, may_emit, s_max, trip_ceiling, c_max, f_max, work_budget }`.
- `for_ident`: `d`,`dc`,`dcc0..dcc4` -> baseline (`enc_max=5`, `may_emit=true`, `s_max=4096`, `trip=1`, `c_max=8`, `f_max=64`); `dcc_pure_1` -> (`enc_max=5`, `may_emit=false`, `s_max=1024`, `c_max=4`, `f_max=32`); `dcc_strict_1` -> (`enc_max=4`, `may_emit=true`, `s_max=1024`, `c_max=4`, `f_max=32`); else `None`.
- `enc_rank` (`qir-enc-1..5` -> 1..5), `dcc_ident`/`profile_of`/`set_profile` over `Program.headers`, `attenuate` (`enc_max/s_max/trip/c/f = min`, `may_emit` stays the inner/root's, `work_budget` min of declared), `canonical_ident`, `qnir_name` (pure/strict names, else target-selected calls/bootstrap).

### `src/qnlangc/src/gates.rs`
- `Facts` carries the resolved `dcc`, unconditional `emit_sites`, call-graph `call_edges` with the enclosing `current_callee`.
- **G10:** an unregistered `Q(dcc)` identifier -> `E_GROUNDING_VIOLATION` (ends silent erasure).
- **G13:** `may_emit=false` rejects `emit`, `Q(halt_with)` and `![may_emit(...)]` -> `E_UNDECLARED_TERMINAL_STATUS`.
- **G14:** `S_max` is the profile's value (`1024`/`4096`) for `![budget]`, `trip(K)` and the declared Cartesian loop product `∏(trip_i+1) <= s_max` (the `12`-loop `2^12` case passes at 4096 and rejects at 1024). Call-chain depth is the longest `OP_CALL` chain (NOT the callee count) and `argc` the largest callee parameter count; `depth > c_max` or `argc > f_max` -> `E_SMAX_OR_BUDGET`.
- **Pre-existing gap fixed:** `Facts.loops` was never populated (`NodeKind::Loop` ignored `trip`), so the trip/product ceilings were dead; it is now recorded.

### `src/qnlangc/src/modules.rs`
- `P_eff = P_inner ⊓ P_ctx` across root + all transitive `Q(use)` imports; diamond-cached profile (the `loaded` map now stores `(alias, profile)`).
- The in-memory root header is rewritten to the canonical effective identifier only when attenuation changes it (source text untouched); the importing root keeps its own `may_emit`.
- Imported libraries were already gate-checked before linking, so their `Q(dcc)` registry entry and a `may_emit=false` library's own `![may_emit]`/`Q(halt_with)` are rejected there.

### `src/qnlangc/src/lower.rs`
- Reads the resolved `Q(dcc)` (previously never read) and emits CBOR key 3 from it: baseline keeps `qir-prof-ext-calls-1` (`qir-enc-4`) / `qir-prof-ext-bootstrap-1` (`qir-enc-5`), `dcc_pure_1` -> `qir-prof-pure-1`, `dcc_strict_1` -> `qir-prof-strict-1`.
- `enc_rank(target) > enc_max` -> `E_TARGET_MISMATCH` (strict rejects `qir-enc-5`).

## Step 2 — `src/qnlangc/tests/dcc_profile.rs` (5 tests; existing binaries untouched)
1. `unregistered_dcc_is_rejected` (`Q(dcc) bogus` -> `E_GROUNDING_VIOLATION`).
2. `pure_profile_compiles_without_emit_and_runs` (key 3 `qir-prof-pure-1`, Rust==Python `SUCCESS`, `r.b_hat == qnir B_hat`, identical `key_lines`/`P1`).
3. `pure_profile_rejects_emission` (`emit`, `Q(halt_with)`, `![may_emit(...)]` -> `E_UNDECLARED_TERMINAL_STATUS`).
4. `strict_profile_limits` (key 3 `qir-prof-strict-1` + parity; `qir-enc-5` -> `E_TARGET_MISMATCH`; depth-5 chain -> `E_SMAX_OR_BUDGET`; `2^12` loops -> `E_SMAX_OR_BUDGET`).
5. `use_attenuation_meet` (temp `.qnl` files deleted after; root `d` importing `dcc_strict_1` attenuates: `qir-enc-5` rejected, depth-5 rejected, valid `qir-enc-4` depth-2 succeeds with Rust==Python parity and key 3 `qir-prof-strict-1`).

### Observed pins (read-only scratch, `qir-enc-4`, `--budget 200000`, Rust==Python)
- `dcc_pure_1` without emit: `B_hat=40`, `Work(E)=40 U`, `n=5`, `final P1=d94b476413b7da0f8c705a776198cf6ef672a67c32bc4e21692b7d291cd92cbd`.
- `dcc_strict_1` valid: `B_hat=44`, `Work(E)=44 U`, `n=6`, `final P1=cc66eac04dfcac1816cfa8b8b0004a41234bd58a215503c9084efad162d0e300`.
- Use-attenuated success: parity asserted in-test (`r.b_hat`, `key_lines`, `P1`), no hardcoded numeric pin.

## Step 3 — verification (all awaited; real exit codes; no UNDECIDABLE)
1. `--test dcc_profile` (90s): **5/5, EXIT=0**.
2. `--test modules` (90s): **9/9**; `--test t56_safety_gates`: **4/4**; `--test bootstrap`: **9/9**; all EXIT=0.
3. Full `src/qnlangc/` ONCE (540s): **96/96 `SUCCESS`, EXIT=0** (~379.1s; 91 + 5).
4. `src/qnir` (90s): **44/44**, EXIT=0. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`.
5. `git diff --check`: EXIT=0 (`core.whitespace=cr-at-eol`; CRLF files preserved; new text LF, no BOM).

## Frozen artifacts (unchanged)
`84/84`, K/C/B/F27/F6, `44/44` `src/qnir`. No `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/dcc_profile.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1`, fixture edits.

## Step 4 — sync
Push via MCP `tools.github.push_files` if available, else authenticated `git push`; `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD == origin/main` + `git diff HEAD --stat` empty.

## Remaining nuance (honest)
- The in-memory header rewrite communicates `P_eff`; a mixed attenuation that matches neither pure nor strict canonicalizes to `d` (limits then re-derived at the root). Not exercised by the committed tests.
- `f_max` is enforced on the declared callee parameter count, not a full live-value analysis; `QnIR` keeps its runtime backstop.
- `Q(match)` eager arm evaluation / no payload binding, `Q(metric_dot)` Pair, `Q(2:chirality)`, `BR/JMP`, Python big-int overflow, Stage-1 emit remain deferred.
