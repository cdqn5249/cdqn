---
layout: page
title: QnLang T87 Q(4:zoom_cmp) lowering to OP_CMP (emit_signed_cmp)
description: Lower Q(4:zoom_cmp)(a,b) to raw trivalent OP_CMP (tag 10) `-1/0/1`, rng=[-1..1], bnd=1 via emit_signed_cmp; QnIR Zoom/cmp_under_n; Rust==Python parity qir-enc-4/5; no src/qnir change.
nav_exclude: true
---

# QnLang T87 — `Q(4:zoom_cmp)` lowering to `OP_CMP` (`emit_signed_cmp`)

- Date: 2026-12-05
- HEAD before work: `d6df2e2d9bd8b4d3d28a6ab616b59e71412bd5b3` (`main == origin/main`, `git diff HEAD --stat` empty; verified; `src/qnlangc-stage1` tracked content untouched)
- Scope (F19 strict): edit ONLY `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/t60_cmp_ops.rs`, `docs/logs/qnlang/t87-q4-zoom-cmp-lowering.md`, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1`, `src/qnlangc/src/gates.rs`, `src/qnlangc/src/parser.rs`. Keep all existing tests intact. No `src/qnir/src` change. 2-try STOP gate not triggered. No `UNDECIDABLE`.
- Read-only pre-read (Step 0): `docs/logs/OPENCODE_RUNBOOK.md`, `docs/logs/CONTEXT_BOOT.md`, `docs/logs/qnlang/index.md`, `docs/logs/qnlang/t86-q3-cmp-lowering.md`, `src/qnlangc/src/lower.rs` (`3:cmp`, `emit_signed_cmp`, `zoom`, `scale_leaf`/`align`, `TT_ZOOM`,`frozen_zoom`), `src/qnlangc/tests/t60_cmp_ops.rs`.

## Step 1 — `Q(4:zoom_cmp)` lowering (`src/qnlangc/src/lower.rs`, extend T86 `3:cmp` arm; NOT `gates.rs`/`parser.rs`; no `src/qnir*`)
Changed `if name == "3:cmp" && args.len() == 2` to `if matches!(name.as_str(), "3:cmp" | "4:zoom_cmp") && args.len() == 2`, same body:
```
let a = self.value(args[0], None)?;
let b = self.value(args[1], None)?;
return Some(self.emit_signed_cmp(a, b));
```
- `emit_signed_cmp(a,b)` unchanged: **`OP_CMP` tag10 `[a, b, int_pos(0), int_pos(1)]`, `rng=[-1..1]`, `bnd=1`, raw `-1/0/1`, NOT clamped.** `Q(4:zoom_cmp)` previously `E_LOWERING_AMBIGUOUS`; already `BUILTINS_BINARY` + `gates` arity `Some(2)`. 
- **`Q(4:zoom_cmp)` "comparison under minimal-zoom normal form" (docs/qnlang.md §3.2).** QnIR `Exec::Cmp` Zoom branch (`matches!(x,Zoom)||matches!(y,Zoom)`; pre-dispatch `ZOOM_EXP_LO=-4`,`ZOOM_EXP_HI=4`,`ZOOM_MAN_HI=1<<64`, `0<=m`,`m<1<<64`; else `EXPRESSION_TOO_COMPLEX`) + `cmp_under_n` + `zoom_pair` + `normalize_zoom`/`zoom_normalized` `N`. `qnir` Rust == `qnir_ref.py` (`do_CMP`,`_is_zoom`,`cmp_under_n`,`zoom_pair`,`zoom_normalized`). Mixed `Value::Zoom`+`Value::Int` (int→`(v,0)`), two `Value::Zoom`, two `Value::Int`. 
- **`Q(4:zoom_cmp)` not bootstrap-gated; `qir-enc-4` + `qir-enc-5`.** No `src/qnir*` change. No QnLang `Value::Zoom` normalization in `lower.rs` (QnIR applies N). 
- **`zoom(al, z_min)` emits `m=0`.** `zoom` (`NodeKind::Call`, `frozen_zoom`): `args[1]` `z_min`→`z=0`, `QPrim→z=±`, else `0`; `frozen_zoom.insert(id,(0,-z))`; emits `OP_CONST TT_ZOOM m=0 z=-z bnd`. `args[0]` NOT read for mantissa. `m=0 → N(0,z)=(0,0)`. **`scale_leaf`/`align` no-op passthrough.** Pure QnLang `Q(4:zoom_cmp)` can construct `Value::Zoom(0,z)` + `Value::Int`, NOT arbitrary nonzero-`m`/out-of-range zooms (those reject identically at QnIR level; mixed `Value::Zoom`+`Value::Tuple` not QnLang-constructible). 
- **`qir-enc-4` byte stability**: `qir_enc4_existing_program_stays_byte_stable` passed; only added `4:zoom_cmp` to a match; all existing programs byte-identical.

## Step 2 — `t60_cmp_ops.rs::q4_zoom_cmp_returns_exact_trivalent_rust_python_parity` (+122; keep all intact)
`Q(4:zoom_cmp)(a, b) -> out : Qm[-1..1];` (+`emit receipt;`), both `qir-enc-4`+`qir-enc-5`. `lower::lower_with_target`, `gates::check`, `qnir.exe --eval-cbor`, `python src/qnir-py/qnir_ref.py --eval-cbor`. 
1. **two `Value::Zoom`** `zoom(a,z_min)->za`,`zoom(b,z_min)->zb` -> `OP_CMP(10) out=0`. 
2. **mixed `Value::Zoom`+`Value::Int`**: `za` vs `Q(1)`->`-1`; `za` vs `Q(0)`->`0`; `za` vs `-Q(1)`->`1`. 
3. **two `Value::Int`**: `-Q(2)` vs `Q(3)`->`-1`; `Q(4)` vs `-Q(1)`->`1`. 
4. **non-integer `Value::Tuple`**: `Q(4:zoom_cmp)(pa, pa)`, `pa : Q(tuple)<T,T>`, `Q(2:cons)(Q(1),Q(2))->pa`; gates pass + `ok=true`; `EXPRESSION_TOO_COMPLEX` BOTH; no `TypeError`/`EVAL_FAIL`; identical `key_lines`. 
Assert `outcome: SUCCESS` (and `EXPRESSION_TOO_COMPLEX` tuple), `r.b_hat==Some(qnir_bhat)`, `qnir B_hat==qnlangc b_hat`, identical `key_lines` (`B_hat`,`Work(E)`,`outcome`,`n`,`final P1`), `op=CMP(10) out=-1/0/1` in BOTH Rust & Python, `final P1` Rust==Python, **distinct `P1` across `<`,`=`,`>`.** Reused `key`/`p1`/`outcome_of`/`python_cmd`/`repo_path`. 

## Observed pins (read-only scratch matching test; `qir-enc-4`, `--budget 200000`, `SUCCESS`, `qir-enc-4/5`; `Q(4:zoom_cmp)`; Rust==Python; test asserts `r.b_hat`+parity not hardcoded P1)
- two `Value::Zoom` `zoom(a,z_min)`+`zoom(b,z_min)`->`out=0`: `B_hat=52`,`Work(E)=52 U`,`n=8`,`P1=2f34a61783823d6d00b09fe23cfd95572ebd7550dc68d20cd2ecd8888d1d8e40`. 
- `za(0,0)`+`Q(1)`->`-1`: `B_hat=48`,`Work(E)=48 U`,`n=7`,`P1=edb008845d4a134e251cb335ae21a1d0d40fe84dc62329958ed117c959750eb6`. 
- `za(0,0)`+`Q(0)`->`0`: `B_hat=48`,`n=7`,`P1=a0b17e66e00196dc8ff97d3f878066a1f3da42a4baf7f759e1df5920e4c979bf`. 
- `za(0,0)`+`-Q(1)`->`1`: `B_hat=48`,`n=7`,`P1=f5f51262435bd4633dbfed1235f7e8d47508c2fdae7e90fd1d98a4cb9c28c098`. 
- `-Q(2)`+`Q(3)`->`-1`: `B_hat=44`,`n=6`,`P1=c91d5ac96f16dcb0032324589f3b20368ee449c6b48fea8b7a7a862a9a74a413`. 
- `Q(4)`+`-Q(1)`->`1`: `B_hat=44`,`n=6`,`P1=e6ebedfe4ae7c021ffd928649113d4e3f10f26d60be8c4e8413094cc251e93d7`. 
- tuple `Q(4:zoom_cmp)(pa,pa)`->`EXPRESSION_TOO_COMPLEX`, both, `qir-enc-4`+`qir-enc-5`. 
**`zoom(al, z_min)` emits `OP_CONST TT_ZOOM m=0 z=-z`; `m=0`; `N(0,z)=(0,0)`.** 

## Step 3 — staged verification (all waited; real exit codes; hard limits; no UNDECIDABLE)
1. `CARGO_INCREMENTAL=0 cargo test --offline -q --test t60_cmp_ops` (90s): **3/3 `SUCCESS`, EXIT=0** (56 `=`-family + T86 `q3_cmp...` + T87 `q4_zoom_cmp...`). ~11.2s.
2. `--test lower` (90s): **3/3**, EXIT=0. `--test bootstrap` (90s): **7/7** (incl. `qir_enc4_existing_program_stays_byte_stable`), EXIT=0. ~1.5s.
3. Full `CARGO_INCREMENTAL=0 cargo test --offline -q` `src/qnlangc/` ONCE (480s): **89/89 `SUCCESS`, EXIT=0** (88 + T87). ~383.4s. (`src/qnlangc-stage1` tracked unchanged; `PIN_*` working-tree line endings restored; `git diff HEAD` empty.)
4. `src/qnir` (90s): **33/33**, EXIT=0. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`. 
5. `git diff --check`: EXIT=0. (`core.whitespace=cr-at-eol`; `lower.rs`/`t60_cmp_ops.rs`/docs LF no BOM; nothing re-normalized; `src/qnlangc-stage1` not tracked-edited.)

## Frozen artifacts (unchanged)
14-field CBOR `Rec`, `E`, `trace_root`, **84/84**, K/C/B/F27/F6. No `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1`, `src/qnlangc/src/gates.rs`, `src/qnlangc/src/parser.rs`. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 4 — sync
Push text via **MCP `tools.github.push_files`** (GitHub MCP `github` namespace restored at runtime; `cdqn5249`/`cdqn`/`main`); fallback authenticated `git push` with `GITHUB_PERSONAL_ACCESS_TOKEN`. `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD==origin/main` + `git diff HEAD --stat` empty + `git status -s` clean + `git diff --check` EXIT=0.

## Remaining nuance (honest; not T87; no `src/qnir/src`; no `gates.rs`/`parser.rs`; not `UNDECIDABLE`)
- `Q(4:zoom_cmp)` on non-integer `Value::Tuple` -> `EXPRESSION_TOO_COMPLEX` both; no silent-0. Raw `OP_CMP -1/0/1`. Not bool-folded. Out `Qm[-1..1]`. `Q(4:zoom_cmp)` doesn't read `eta`. 
- `Value::Zoom` `m=0` from QnLang `zoom`. Nonzero-`m`/odd/`m<0`/`m>=1<<64`/`z∉[-4,4]` `Value::Zoom` -> `EXPRESSION_TOO_COMPLEX` both (QnIR checks; not pure-QnLang-constructible; not changed). Mixed `Value::Zoom`+`Value::Tuple`: Rust `zoom_pair` panic vs Python; not QnLang-constructible; not T87. 
- Not in T87 (deferred): `Q(metric_dot)` Pair; `Q(2:chirality)` undecidable; `Q(variant)` constructors; `BR/JMP`; `OP_CALL` containers; Python big-int vs Rust `checked_*` i128; Stage-1 emit.
