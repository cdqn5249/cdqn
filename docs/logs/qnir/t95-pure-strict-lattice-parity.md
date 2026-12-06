---
layout: page
title: QnIR T95 qir-prof-pure-strict-1 DCC meet closure
description: Add qir-prof-pure-strict-1 (enc_max=qir-enc-4, may_emit=false, s_max=1024, trip=1, c_max=4, f_max=32) to the DCC spec and both QnIR artifacts; parity tests for emit/enc5/depth5 rejection and valid enc4 success.
nav_exclude: true
---

# QnIR T95 — `qir-prof-pure-strict-1` DCC meet closure

- Date: 2026-12-06
- HEAD before work: `8f21d68eacb9f8aa72f4dbcee93f438b9d0aab25` (`main == origin/main`, `git diff HEAD --stat` empty; verified).
- Scope (F19 strict): edit ONLY `docs/dcc_profile.md`, `src/qnir/src/bhat.rs`, `src/qnir-py/qnir_ref.py`, `src/qnir/tests/t95_pure_strict_lattice_parity.rs`, 4 text `.cbor.b64` fixtures, this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`. No `src/qnlangc*` change. 2-try STOP not triggered. No `UNDECIDABLE`.

## Step 1 — spec + both artifacts
### `docs/dcc_profile.md`
- Registry row `qir-prof-pure-strict-1` (additive candidate): `enc_max=qir-enc-4`, `may_emit=false`, `domains={Qm}`, `opt_cap={}`, `s_max=1024`, `trip_ceiling=1`, `c_max=4`, `f_max=32`, `gateway=20`.
- `Q(dcc)` mapping row `dcc_pure_strict_1` -> `qir-prof-pure-strict-1`.
- **Meet closure note:** `{baseline, qir-prof-pure-1, qir-prof-strict-1, qir-prof-pure-strict-1}` is closed under `⊓` (`baseline ⊓ X = X`; `pure-1 ⊓ strict-1 = pure-strict-1`; `pure-1 ⊓ pure-strict-1 = pure-strict-1`; `strict-1 ⊓ pure-strict-1 = pure-strict-1`).

### `src/qnir/src/bhat.rs` `profile_for_name`
`"qir-prof-pure-strict-1" => (4, false, 1024, 4, 32, "qir-prof-pure-strict-1")` (same `base_charge()` 4 U and `gateway=20`, `trip_ceiling=1`).

### `src/qnir-py/qnir_ref.py` `profile_for_name`
`"qir-prof-pure-strict-1": ("qir-prof-pure-strict-1", 4, False, 1024, 4, 32)`.

## Tests `src/qnir/tests/t95_pure_strict_lattice_parity.rs` + 4 `.cbor.b64` fixtures
`qnir --eval-cbor --budget 100000` vs `python qnir_ref.py --eval-cbor --budget 100000`; identical `outcome`/`cause` and key lines. Fixtures are `qnlangc`-emitted envelopes with the key-3 profile text swapped to `qir-prof-pure-strict-1` (read-only scratch re-encoder outside the repo).
1. `t95_pure_strict_emit.cbor`: `OP_EMIT` -> `REJECTION_BY_GATEWAY` both.
2. `t95_pure_strict_enc5.cbor`: `qir-enc-5` envelope -> `REJECTION_BY_GATEWAY` both.
3. `t95_pure_strict_depth5.cbor`: 5-callee `OP_CALL` chain -> `REJECTION_BY_GATEWAY` both.
4. `t95_pure_strict_ok.cbor`: valid pure `qir-enc-4` -> `SUCCESS` both, `B_hat=32`, `Work(E)=32 U`, `n=3`, `final P1=9844dbee2769d78792189660c600cd2af14fecff9380261eda70f0ba16093fe7`, trace root `fcd2c1eb...7ae2de`.

## Step 2 — verification (all waited; real exit codes; no UNDECIDABLE)
1. `src/qnir` `CARGO_INCREMENTAL=0 cargo test --offline -q` (90s): **48/48 `SUCCESS`, EXIT=0** (44 + 4 T95). ~6.8s. `cargo build --release --offline` (90s): EXIT=0.
2. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`.
3. Read-only `src/qnlangc/` full suite ONCE (540s): **96/96 `SUCCESS`, EXIT=0**. ~369.8s. (First run hit the known `src/qnlangc-stage1` working-tree line-ending pin drift after the T94 `git reset --hard` restored CRLF; restoring the sha-pinned working-tree endings without any tracked-content change made the rerun pass 96/96. Not a T95 regression.)
4. `git diff --check`: EXIT=0.

## Frozen artifacts (unchanged)
14-field CBOR `Rec`, `E`, `trace_root`, **84/84**, K/C/B/F27/F6. No `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md` edits. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 3 — sync
Push via MCP `tools.github.push_files` if available, else authenticated `git push` (`GITHUB_PERSONAL_ACCESS_TOKEN`). `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD==origin/main` + `git diff HEAD --stat` empty.

## Remaining nuance (honest; not T95)
- The meet closure is declared over the four named profiles; other `Q(dcc)` identifiers (`dc`, `dcc0..dcc4`) are baseline aliases and `dcc_pure_strict_1` is registered in the spec/QnIR registry but not yet mapped by `src/qnlangc` (T94's `dcc.rs` maps only `d`..`dcc4`, `dcc_pure_1`, `dcc_strict_1`) — a forward `src/qnlangc` task.
- Rust `Exec::Const` `i128::MIN` immediate and raw `DIV/MOD i128::MIN / -1` panic corners remain (T91 scope; no fixture exercises them).
