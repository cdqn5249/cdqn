---
layout: page
title: QnLang T86 Q(3:cmp) lowering to OP_CMP (-1/0/1)
description: Lower Q(3:cmp)(a,b) to raw trivalent OP_CMP (tag 10) `-1/0/1`, rng=[-1..1], bnd=1; Rust==Python parity under qir-enc-4 and qir-enc-5; no src/qnir change.
nav_exclude: true
---

# QnLang T86 — `Q(3:cmp)` lowering to `OP_CMP` (`-1/0/1`)

- Date: 2026-12-05
- HEAD before work: `97b683b65fe2bdcc8da17a15176d6358ed96ce7f` (`main == origin/main`, `git diff HEAD --stat` empty; verified; `src/qnlangc-stage1` tracked content untouched)
- Scope (F19 strict): edit ONLY `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/t60_cmp_ops.rs`, `docs/logs/qnlang/t86-q3-cmp-lowering.md`, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1`, `src/qnlangc/src/gates.rs`, `src/qnlangc/src/parser.rs`. Keep all existing tests intact. No `src/qnir/src` change. 2-try STOP gate not triggered. No `UNDECIDABLE`.
- Read-only pre-read (Step 0): `docs/logs/OPENCODE_RUNBOOK.md`, `docs/logs/CONTEXT_BOOT.md`, `docs/logs/qnlang/index.md`, `docs/logs/qnlang/t84-match-loop-metric-dot-parity.md`, `docs/qnlang.md` (§3.2 `Q(3:cmp)`, §4 `builtin_call`, §7.1 `OP_CMP`), `src/qnlangc/src/lower.rs` (`emit_signed_cmp` L309, `NodeKind::Call`, `metric_dot`), `src/qnlangc/tests/t60_cmp_ops.rs`, `src/qnlangc/tests/lower.rs`.

## Step 1 — `Q(3:cmp)` lowering (`src/qnlangc/src/lower.rs`, +7, nothing else in `src/qnir*`)
In `NodeKind::Call` builtin handling, added:
```
if name == "3:cmp" && args.len() == 2 {
    // T86: Q(3:cmp)(a,b) -> raw trivalent OP_CMP (tag 10) `-1/0/1`, rng=[-1..1], bnd=1; same as `emit_signed_cmp`.
    let a = self.value(args[0], None)?;
    let b = self.value(args[1], None)?;
    return Some(self.emit_signed_cmp(a, b));
}
```
- `emit_signed_cmp(a,b)` (unchanged, L309-314): `OP_CMP` tag10, `ops=[a, b]`, `+int_pos(0)`, `+int_pos(1)`. `rng=[-1..1]`, `bnd=1`, raw `-1/0/1`, NOT clamped. `Q(3:cmp)` previously `E_LOWERING_AMBIGUOUS`; `Q(3:cmp)` already `BUILTINS_BINARY` + `gates` arity `Some(2)`. No `gates.rs`/`parser.rs` change. 
- `Q(3:cmp)` is NOT boolean-folded (no `OP_MUL(s,s)`+`OP_SUB`, unlike `=`-family). Output `Qm[-1..1]`. `Q(3:cmp)` NOT bootstrap-gated; `qir-enc-4` + `qir-enc-5`. 
- **`qir-enc-4` byte stability**: `qir_enc4_existing_program_stays_byte_stable` passed; only new `3:cmp` name match added; scalar/`=`/`Q(metric_dot)` paths untouched; non-`Q(3:cmp)` programs byte-identical.

## Step 2 — parity test `src/qnlangc/tests/t60_cmp_ops.rs::q3_cmp_returns_exact_trivalent_rust_python_parity` (+103, all existing intact)
`Q(3:cmp)(a, b) -> out : Qm[-1..1];` (+ `emit receipt;`), both `qir-enc-4`+`qir-enc-5`. `lower::lower_with_target`, `gates::check`, `qnir.exe --eval-cbor`, `python src/qnir-py/qnir_ref.py --eval-cbor`. 
- **a<b:** `-Q(3) -> a`, `Q(2) -> b` -> `OP_CMP(10) out=-1`. 
- **a=b:** `Q(5) -> a`, `Q(5) -> b` -> `OP_CMP(10) out=0`. 
- **a>b:** `Q(7) -> a`, `-Q(2) -> b` -> `OP_CMP(10) out=1`. 
- Assert `outcome: SUCCESS`, `r.b_hat == Some(qnir_bhat)`, `qnir.b_hat == qnlangc.b_hat`, identical `key_lines` (`B_hat`,`Work(E)`,`outcome`,`n`,`final P1`), `op=CMP(10)` `out=-1/0/1` in BOTH Rust & Python, `final P1` Rust==Python, distinct `P1` across `<`/`=`/`>`, per target. 
- **non-integer tuple operand:** `Q(3:cmp)(pa, pa)`, `pa : Q(tuple)<Qm[-255..255],Qm[-255..255>`, `Q(2:cons)(Q(1),Q(2))->pa`; gates pass, lowering `ok=true`, execution `outcome: EXPRESSION_TOO_COMPLEX` in BOTH Rust & Python (T85 `_int_at` + non-zoom `do_CMP`, `ref_int`/`value_as_i128` integer-only; `Value::Tuple` rejected); no `TypeError`/`EVAL_FAIL`; identical `key_lines`. (`Q(3:cmp)` on tuple -> `OP_CMP` fatal; `_int_at` `type(v) is int`.) 
- Reused `t60_cmp_ops.rs` `key`/`p1`/`outcome_of`/`python_cmd`/`repo_path`.

## Observed pins (read-only scratch matching test construction; `qir-enc-4`; `--budget 200000`; SUCCESS; Rust==Python identical `key_lines`+`final P1`; no claim beyond test)
- a<b `-Q(3)` vs `Q(2)`: `B_hat=44`, `Work(E)=44 U`, `n=6`, `OP_CMP(10) out=-1`, `final P1=6f418488a40b24afee8ad81654e999c50ed3e975801476cdadd45dd7bd4c5721`, `qir-trace-root-1 n=6 root=c917c3052a5d21fdeb25a56be6dfa5ba2c3321e6243b523d52c1bba8b15a10ba`. 
- a=b `Q(5)`=`Q(5)`: `B_hat=44`, `Work(E)=44 U`, `n=6`, `OP_CMP(10) out=0`, `final P1=9982320f86a83fc1deffb8582a58aee3774afe0bc64af976cd06aa9f47715d2a`, `root=73e96f7e18fc14c0ec495edcda620d6d0447f19d26f0b60a2f5f4ad7327941c3`. 
- a>b `Q(7)` vs `-Q(2)`: `B_hat=44`, `Work(E)=44 U`, `n=6`, `OP_CMP(10) out=1`, `final P1=fe5e7353b067621eb372c899e9f23cd999df095a0bd03a4065a67fd83a3a6b82`, `root=b4b2ed78e49f2d5f568405e17f286dbe6b41515a614df990ff44406560380b2f`. 
- tuple reject `Q(3:cmp)(pa,pa)`: `EXPRESSION_TOO_COMPLEX`, both. (qir-enc-4 + qir-enc-5.) 
(The test itself asserts `r.b_hat==Some(qnir_bhat)` + identical `key_lines`, not a hardcoded numeric `P1`; pins above are observed read-only.)

## Step 3 — staged verification (all waited to completion; real exit codes; hard limits; no UNDECIDABLE)
1. `CARGO_INCREMENTAL=0 cargo test --offline -q --test t60_cmp_ops` (90s): **2/2 `SUCCESS`, EXIT=0.** (existing `every_comparison_operator_returns_exact_boolean_value` 56 + `q3_cmp_returns_exact_trivalent_rust_python_parity`.) ~7.8s.
2. `CARGO_INCREMENTAL=0 cargo test --offline -q --test lower` (90s): **3/3**, EXIT=0. ~0.8s.
3. `CARGO_INCREMENTAL=0 cargo test --offline -q --test bootstrap` (90s): **7/7** (incl. `qir_enc4_existing_program_stays_byte_stable`), EXIT=0. ~1.5s.
4. Full `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc/` ONCE (480s): **88/88 `SUCCESS`, EXIT=0.** (87 + T86; no regression; `src/qnlangc-stage1` tracked unchanged; sha-pinned `PIN_*` working-tree line endings restored, `git diff HEAD` empty.) ~365.5s.
5. `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnir/` (90s): **33/33**, EXIT=0. ~0.9s. (`src/qnir*` read-only; no change.)
6. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`. EXIT=0.
7. `git diff --check`: EXIT=0. (`core.whitespace=cr-at-eol`; new/edited `lower.rs`/`t60_cmp_ops.rs`/docs LF no BOM; nothing re-normalized; `src/qnlangc-stage1` not tracked-edited.)

## Frozen artifacts (unchanged)
14-field CBOR `Rec`, `E`, `trace_root`, **84/84**, K/C/B/F27/F6; `E=5a438424...15da`, `369ada2b...5866`, `e83189cb00a56497`, `2c96b152f38a7d44`, `b6e8626488aa936a`. No `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1`, `src/qnlangc/src/gates.rs`, `src/qnlangc/src/parser.rs`. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 4 — sync
Push/sync `origin/main`. **GitHub MCP `github` namespace removed at runtime (system-update); `tools.github.push_files` unavailable.** Per task, "push text via MCP `tools.github.push_files` or authenticated push if MCP inline content is constrained" -> authenticated `git push` with `GITHUB_PERSONAL_ACCESS_TOKEN` (not `git push` w/o credentials on HTTPS). `git fetch origin`; verify `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; confirm `HEAD == origin/main` + `git diff HEAD --stat` empty + `git status -s` clean + `git diff --check` EXIT=0.

## Remaining nuance (honest; not T86; no `src/qnir/src`; no `gates.rs`/`parser.rs` change; not `UNDECIDABLE`)
- `Q(3:cmp)` on non-integer `Value::Tuple` operand -> `EXPRESSION_TOO_COMPLEX` both (T85); no silent-0. Raw `OP_CMP` `-1/0/1`; `=`-family separately folds `{0,1}`. 
- `Q(3:cmp)` output type `Qm[-1..1]`. `Q(3:cmp)` does NOT read metric `eta`. No `Q(3:cmp)` `OP_*` beyond `OP_CMP`. 
- Not in T86 (deferred): `Q(metric_dot)` Pair/tuple `OP_MUL`->`EXPRESSION_TOO_COMPLEX` (T85 Pair-form Rust==Python reject, not `SUCCESS`; scalar `Q(metric_dot)` T84 parity); `Q(4:zoom_cmp)` not lowered; `Q(2:chirality)` undecidable; `Q(variant)` constructors; `BR/JMP`; `OP_CALL` containers; Python big-int vs Rust `checked_*` i128.
