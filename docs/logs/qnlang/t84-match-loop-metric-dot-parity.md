---
layout: page
title: QnLang T84 Q(match)/Q(loop)/Q(metric_dot) Rust==Python execution parity
description: Add qnir vs qnir_ref.py execution-parity tests for Q(match), Q(loop), Q(metric_dot) under qir-enc-4/qir-enc-5; parity-only, no src changes.
nav_exclude: true
---

# QnLang T84 — `Q(match)` / `Q(loop)` / `Q(metric_dot)` Rust==Python execution parity

- Date: 2026-12-05
- HEAD before work: `8f2538a830c882de4ac30fbcaae42aad2a93ba0d` (verified `main == origin/main`, `git diff HEAD --stat` empty)
- Scope (F19 strict + STOP): edits ONLY `src/qnlangc/tests/bootstrap.rs`, `src/qnlangc/tests/worked.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. NO `src/qnlangc/src/`, NO `src/qnlangc-stage1/` tracked content, NO `src/qnir*`, NO `docs/qnir*`, NO `docs/qnir_goldens.md`, NO `src/qnlangc/tests/fixtures/`, NO `docs/index.md`, NO `docs/_data/glossary`. Keep all existing tests intact. No `Q(variant)` constructor / payload-binding / arm-exhaustiveness / `BR/JMP` work.
- Reuse `eval_parity` pattern from `src/qnlangc/tests/split.rs` (parallel copy per test binary; split.rs not editable): `lower::lower_with_target` + `gates::check`, `qnir --eval-cbor ... --budget 200000`, `python src/qnir-py/qnir_ref.py --eval-cbor ... --budget 200000`, `key_lines`, `parse_bhat`, `parse_p1`.

## STOP gate result

SUCCESS. None of `Q(match)`, `Q(loop)`, `Q(metric_dot)` fails Rust==Python parity. No `src/qnlangc/src/` edit. No `src/qnir*` / `src/qnir-py` edit. 2-try STOP gate not triggered.

- `Q(match)`: tagged `TUPLE [tag,payload]`, `OP_FIELD tag` + `OP_CMP` + `OP_MUL` + `OP_ADD`; arm names unused; tag `Q(2:cons)` field-0 selects arm index (`arms.iter().enumerate()`); no payload binding, no exhaustiveness check. Both arms reached.
- `Q(loop)` `@[trip(3)]`: straight-line unrolled block-0; no `BR/JMP`; `S_max=4096`.
- `Q(metric_dot)(pa,pb)=zero`: `OP_MUL pa,pb` + enclosing `=` -> `OP_CMP` `rng=[-1..1]`, `bnd bool <=1`; `QnIR OP_MUL` integer-only; `pa`,`pb` scalar `Qd` (docs/qnlang.md `Q(metric_dot)(a:Qd,b:Qd)->Qm`). orthogonal (dot==0 -> balanced) vs non-orthogonal (dot!=0 -> not balanced).
  - Honest note (not a T84 requirement, NOT a regression, NOT fixed per no-`src` rule): `Q(metric_dot)` on `Q(2:cons)` Pair/tuple operands (e.g. `qchem.qnl` `pa`/`pb`) currently is NOT execution-parity — QnIR Rust rejects non-integer `OP_MUL` (`EXPRESSION_TOO_COMPLEX`, `ref_int`/`value_as_i128` integer-only) while `qnir_ref.py` `_int_at` coerces non-int to `0`; `qchem` uses only gate checks, no execution. `Q(metric_dot)` scalar form is the parity-clean construction here. qchem `Q(metric_dot)` Pair-form left untouched.

## Added tests (existing tests untouched)

`src/qnlangc/tests/bootstrap.rs` (`qir-enc-4` + `qir-enc-5` where valid):
- `qloop_qmatch_rust_python_execution_parity`: `Q(loop) @[trip(3)] { Q(2:cons)(tag,Q(1)) -> v; Q(match)(v){Hit->Q(1);Miss->Q(2);}->r; -> r } -> out; emit receipt;` with `Q(variant) Step{Hit(o:T),Miss(o:T)}`; `Q(2:cons)` tag `Q(0)` (arm Hit) vs `Q(1)` (arm Miss). Assert `outcome: SUCCESS`, `r.b_hat == Some(qnir_bhat)`, identical `key_lines`, distinct `P1`. bootstrap `7/7`.

`src/qnlangc/tests/worked.rs` (`qir-enc-4` + `qir-enc-5`):
- `qmetric_dot_rust_python_execution_parity`: `Q(metric_dot)(pa,pb)=zero -> balanced; emit receipt;`, scalar `Qm` `pa`,`pb`. orthogonal `Q(0)->pa;Q(1)->pb` vs non-orthogonal `Q(1)->pa;Q(1)->pb`. Assert `outcome: SUCCESS`, `r.b_hat == Some(qnir_bhat)`, identical `key_lines`, distinct `P1`. worked `16/16`.

## Verification (run once full after targeted passes; `UNDECIDABLE`/timeout => abort)

- `CARGO_INCREMENTAL=0 cargo test --offline -q --test bootstrap` (90s): `7 passed; 0 failed`. EXIT=0.
- `CARGO_INCREMENTAL=0 cargo test --offline -q --test worked` (90s): `16 passed; 0 failed`. EXIT=0.
- `CARGO_INCREMENTAL=0 cargo test --offline -q` `src/qnlangc` (480s): `87/87` total; EXIT=0. (baseline `85/85` + 2 T84 tests.)
- `CARGO_INCREMENTAL=0 cargo test --offline -q` `src/qnir` (90s): `31/31`; EXIT=0.
- `python src/qnir-py/qnir_ref.py`: usage OK (exit 2, no args); `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md`: EXIT=0; frozen digests unchanged.
- `git diff --check`: EXIT=0. New/edited text LF, no BOM.
- All shell/test/background processes awaited. Honest SUCCESS; no UNDECIDABLE; no FAILURE.

## Frozen artifacts (unchanged)

14-field CBOR `Rec`, `E`, `trace_root`, 84/84 corpus, K/C/B/F27/F6 blocks+digests; `E=5a438424...15da`, trace `369ada2b...5866`, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`. `src/qnlangc-stage1` `emit.qnl` `PIN_EMIT=89106f59`, `PIN_TYPES=be1e5d89`, `PIN_CBOR=52d7756d`, `PIN_LEXER=172b2f86`, `PIN_PARSER=022b8434`. No `src/qnir*`, `src/qnir-py*`, `src/qnlangc/src`, `src/qnlangc-stage1`, `tests/fixtures`, `docs/qnir*` tracked-content edits. `git diff HEAD --stat` (tracked content) lists only `src/qnlangc/tests/bootstrap.rs`, `src/qnlangc/tests/worked.rs` + allowed docs on push.

## Line-ending note (no tracked-content change)

Environment `core.autocrlf=true`. `stage1_emit` sha256-pinned `PIN_*` require working-tree line endings; baseline `8f2538a` `stage1_emit` fails under `w/crlf` in this env (`E_DIGEST_MISMATCH`, e.g. lexer `4ce46403...` vs `PIN_LEXER=172b2f86...`, types `50c1960d...` vs `PIN_TYPES=be1e5d89...`). No `src/qnlangc-stage1` source content edited; `git diff HEAD` empty for `src/qnlangc-stage1`. `git diff HEAD --stat` empty after sync. `git diff --check` EXIT=0.

## Env note (honest, unrelated to T84 edits)

Independently, `Q(metric_dot)` on tuple operands and `Q(2:cons)`-pair forms were probed read-only in a scratch binary outside the repo; no repo edits from probing. Deferred (not T84): `Q(variant)` constructors/unit payload, `Q(match)` payload binding + exhaustiveness, `Q(3:cmp)`, `Q(4:zoom_cmp)`, `Q(2:chirality)`, `BR/JMP` CFG, `OP_CALL` containers, T82 `-Q(3)` UNDECIDABLE, Stage-1 emit negation/multi-digit/arithmetic, G1/G2.
