---
layout: page
title: QnLang T78 Q(2:split) and tuple projection Rust==Python parity closure
description: Add Rust==Python execution parity tests for Q(2:split) T/F paths and tuple projections .0/.1/.0.1/.1.0 under qir-enc-4 and qir-enc-5; no qnlangc src changes.
nav_exclude: true
---

# QnLang T78 — Q(2:split) / tuple projection parity closure

- Date: 2026-12-03
- HEAD before work: `069fe42967a06eb2051c1fa28f94ddb4b7ea32c3`
- Scope (F19): `src/qnlangc/tests/split.rs`, `docs/logs/qnlang/t78-split-tuple-parity.md`, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` only. No `src/qnlangc/src/`, `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`.

## STOP gate

Chained `.0.1`/`.1.0` and `Q(2:split)` T/F lowered, verified, and executed with Rust==Python parity under `qir-enc-4` and `qir-enc-5`. No `src/qnlangc/src/` change required.

## Changes

- `src/qnlangc/tests/split.rs`: kept 4 existing tests intact; added parity helpers (`qnir_cmd`, `python_cmd`, `key_lines`, `parse_bhat`, `parse_p1`, `run_qnir`, `run_py`, `lower_src`, `eval_parity`).
- Added `q2split_t_and_f_paths_rust_python_parity`: compiles Q(2:split) with scrut `Q(1)` and `Q(0)` returning distinct values under `qir-enc-4` and `qir-enc-5`; executes in Rust `qnir` and Python `qnir_ref.py` (`--eval-cbor ... --budget 200000`); asserts `outcome: SUCCESS`, `r.b_hat == Some(qnir_bhat)`, identical `key_lines` Rust==Python, and distinct final `P1` between T/F.
- Added `tuple_projection_0_1_chained_rust_python_parity`: compiles `.0`, `.1`, chained `.0.1`, `.1.0` nested Q(2:cons) projections under `qir-enc-4` and `qir-enc-5`; same parity assertions; asserts distinct `P1` commitments across distinct projected leaves.

## Observed pins (Rust qnir)

| case | target | B_hat | Work(E) | n | final P1 |
|---|---|---:|---:|---:|---|
| split T | qir-enc-4 | 72 | 72 U | 13 | `f949700242e79b7b222dae68bcd2e8df6be07b87b2424d936023f28f00467888` |
| split F | qir-enc-4 | 72 | 72 U | 13 | `59dacfc124945dff84ded976e728ec7c1301d4f5d6dce8cb30597ec43b22e859` |
| split T | qir-enc-5 | 72 | 72 U | 13 | `ac4f6a20a2946bf90a21d0ba303db61d25a2e1ad138a00c43990bc16376a1a58` |
| split F | qir-enc-5 | 72 | 72 U | 13 | `83330b5da6bf598ac0b9d3b43ebcfd9edfc7ce7a8d154c1fbbb798c526bc30ab` |
| proj `.0` | qir-enc-4 | 48 | 48 U | 7 | `28600f5cabc0f79b5e73eac4a7f43173a598256114ff10963cfbddf4ff19fe1f` |
| proj `.1` | qir-enc-4 | 48 | 48 U | 7 | `30ccf054d990ac509fea7dafe8f95fa0bd1796c482d2e5a0cca255cd90a19535` |
| proj `.0.1` | qir-enc-4 | 60 | 60 U | 10 | `79a9ed0e9313506c801dbbc4b28eb7f28626271813524076c51c1a8c1bc455a5` |
| proj `.1.0` | qir-enc-4 | 60 | 60 U | 10 | `073e7500baebe2a0aaf0000c747fc6b440566412b0c482ad68f174f4fcf1877e` |
| proj `.0` | qir-enc-5 | 48 | 48 U | 7 | `a04eb8b275792b6b1734b258b3a6ae8e546948023bed29c8c6702f971bcdffa7` |
| proj `.1` | qir-enc-5 | 48 | 48 U | 7 | `fc823568cbf11e19641a9774f63c57d5207d95f99e7ce2169652246801639dea` |
| proj `.0.1` | qir-enc-5 | 60 | 60 U | 10 | `8385ed8f1a68b26df167b2a4727f04899a066d7966536dd9e4919b823b240dbd` |
| proj `.1.0` | qir-enc-5 | 60 | 60 U | 10 | `320159dcc5368e0b66a701cc7be4dd56ff84a1c081b194087d0a01292b4f0639` |

For each case: Rust `qnir` and Python `qnir_ref.py` produced identical `key_lines` (`B_hat`, `outcome`, `Work(E)`, `n`, `final P1`), and `qnlangc r.b_hat == Some(qnir_bhat)`.

## Verification

- `src/qnlangc`: `CARGO_INCREMENTAL=0 cargo test --offline -q` ×3 → **82/82 PASS, EXIT=0** (run1: 82, run2: 82, run3: 82; 0 failed).
- `src/qnir`: `CARGO_INCREMENTAL=0 cargo test --offline -q` → **31/31 PASS, EXIT=0** (25+2+2+2).
- `python src/qnir-py/qnir_ref.py` → usage printed, EXIT=2 (expected usage check).
- `git diff --check` → EXIT=0.

## Deferred

- `.2+` tuple field lowering remains deferred: `src/qnlangc/src/lower.rs` currently accepts only single-op `.0/.1` and emits `E_LOWERING_AMBIGUOUS` for other postfix projections. QnIR `FIELD` supports arbitrary index; this is a qnlangc lowering restriction, not a QnIR limit.
