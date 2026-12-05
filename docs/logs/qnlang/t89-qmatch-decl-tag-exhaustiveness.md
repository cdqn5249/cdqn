---
layout: page
title: QnLang T89 Q(match) declaration-index tag dispatch + exhaustiveness
description: Enforce Q(match) arm name validity/uniqueness/same-variant/exhaustiveness and declaration-index CONST arm_idx in lower.rs; Rust==Python parity qir-enc-4/5; no src/qnir change.
nav_exclude: true
---

# QnLang T89 — `Q(match)` declaration-index tag dispatch & exhaustiveness

- Date: 2026-12-06
- HEAD before work: `1be5a53b6e005125b5f4b62fea62a71f96e84c4e` (`main == origin/main`, `git diff HEAD --stat` empty; verified; `src/qnlangc-stage1` tracked untouched). (Read-only `D(Task)` T89 preflight completed first.)
- Scope (F19 strict): edit ONLY `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/bootstrap.rs`, `docs/logs/qnlang/t89-qmatch-decl-tag-exhaustiveness.md`, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1`, `src/qnlangc/src/parser.rs`, `src/qnlangc/src/ast.rs`, `src/qnlangc/src/gates.rs`. Keep all existing tests (`bootstrap` 8 → +1 = 9). No `src/qnir/src` change. 2-try STOP not triggered. No `UNDECIDABLE`.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `docs/logs/qnlang/index`, `t88-variant-constructors`, `lower.rs` (`NodeKind::Match`, `resolve_variant_arm`, `self.types`, `declared_ty`), `bootstrap.rs`.

## Step 1 — `NodeKind::Match` in `src/qnlangc/src/lower.rs`
Variant registry read from `em.p.tops` (`TopKind::Variant`), NOT `self.refs` (callee `mem::take`/restore safe). Helpers `resolve_variant_arm_info(fname)->Option<(variant_name, decl_idx, arity)>`, `variant_arity(name)->Option<usize>` (0-based declared arm order). T88b's `resolve_variant_arm` (ctors) unchanged. 
- **Empty `arms`** → `E_LOWERING_AMBIGUOUS`. 
- **Unknown arm name** (not in any `Q(variant)`) → `E_LOWERING_AMBIGUOUS`. 
- **Duplicate arm name** in same `Q(match)` → `E_LOWERING_AMBIGUOUS`. 
- **Cross-variant arms** (different `Q(variant)`) → `E_LOWERING_AMBIGUOUS`. 
- **Scrut declared-variant mismatch:** `NodeKind::Ident(sname)` + `self.types[sname]` alias-resolved name of a declared `Q(variant)` `S_V` → require `V == S_V`, else `E_LOWERING_AMBIGUOUS`. If scrut is `Q(2:cons)`/`Q(tuple)<...>`/untyped, V inferred from match arms (preserving `boot_loop.qnl` T84). 
- **Exhaustiveness:** `arms.len() == V.arms.len()`; missing arm → `E_LOWERING_AMBIGUOUS`. 
- **`CONST arm_idx` uses `V` DECLARATION index (`decl_idx`)**, NOT `arms.iter().enumerate()`. Raw `OP_CMP(tag == decl_idx, rng=[0..0])`, `MUL(cmp, arm)`, `ADD` guarded results. 
- Existing **all `Q(match)` arms already in declaration order** (`boot_loop`, T84, T88b) → decl_idx == positional idx → **byte-identical**, `boot_loop b_hat=222`, `qir_enc4_existing_program_stays_byte_stable`. 
- No `gates.rs`/`parser.rs` change. `Q(match)` arm grammar still `ident` (no `V::Arm`). 

## Step 2 — `bootstrap.rs::qmatch_reordered_arms_and_exhaustiveness_rust_python_parity` (+1; 8 intact)
`qir-enc-4`/`qir-enc-5`. `eval_parity`, `key_lines`. 
1. **Reordered arms:** `Q(variant) Msg{Empty,One(x:u64),Pair(a,b:u64)}`; `Q(match)(v){Pair->Q(30);Empty->Q(10);One->Q(20);}`; construct `Empty`,`One(Q(7))`,`Pair(Q(1),Q(2))`. Assert `SUCCESS`, `r.b_hat==Some(qnir_bhat)`, identical `key_lines`, **distinct P1** (declaration-tag dispatch, not positional). Also `Q(variant) Step{Hit(o:u64),Miss(o:u64)}` reordered `{Miss->v.1+Q(10);Hit->v.1;}` with both arms `v.1` (no `OP_FIELD` panic on scalar). 
2. **Negative** `E_LOWERING_AMBIGUOUS`, `ok==false`: empty arms; missing arm `{Empty;One}`; duplicate `{Empty;Empty;One;Pair}`; unknown `{Bogus}`; invalid arm count `{Empty;One;Pair;Extra}`; cross-variant `{Empty;Hit}`; scrutinee variant mismatch (`v : Msg` matched with `{Hit;Miss}`). 

## Observed pins (read-only scratch matching test; `qir-enc-4`,`--budget 200000`,`SUCCESS`,Rust==Python; test asserts `r.b_hat`+parity not hardcoded P1)
Reordered `{Pair->Q(30);Empty->Q(10);One->Q(20);}`:
- `Empty`→`Q(10)`: `B_hat=104`,`Work(E)=104 U`,`n=21`,`P1=79aab4984dd59b8a4a8cde59e8a4a51276a5b082ea53f10784e3de7fb00ce3b6`. 
- `One(Q(7))`→`Q(20)`: `B_hat=104`,`n=21`,`P1=3468e708e28e579a20080f4b60b3b29af8d46a738a9e05eda00410cc9e56e0c7`. 
- `Pair(Q(1),Q(2))`→`Q(30)`: `B_hat=112`,`Work(E)=112 U`,`n=23`,`P1=634fe8de6243725e1996bf8b1a684cefc3d804fb896ebadd6ced0efd90e3524d`. 
`boot_loop b_hat=222`. 

## Step 3 — staged verification (all waited; real exit codes; hard limits; no UNDECIDABLE)
1. `CARGO_INCREMENTAL=0 cargo test --offline -q --test bootstrap` (90s): **9/9 `SUCCESS`, EXIT=0** (8+T89). 
2. `--test lower` (90s): **3/3**, EXIT=0. `--test split` (90s): **9/9**, EXIT=0. 
3. Full `src/qnlangc/` ONCE (480s): **91/91 `SUCCESS`, EXIT=0** (90+T89). ~376.1s. 
4. `src/qnir` (90s): **33/33**, EXIT=0. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`. 
5. `git diff --check`: EXIT=0. (`core.whitespace=cr-at-eol`; `lower.rs`/`bootstrap.rs`/docs LF no BOM; nothing re-normalized; `src/qnlangc-stage1` not tracked-edited.)

## Frozen artifacts (unchanged)
14-field CBOR `Rec`,`E`,`trace_root`,**84/84**,K/C/B/F27/F6. No `src/qnir*`,`docs/qnir*`,`docs/qnir_goldens.md`,`docs/_data/glossary`,`docs/index.md`,`src/qnlangc-stage1`,`parser.rs`,`ast.rs`,`gates.rs`. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 4 — sync
Push via MCP `tools.github.push_files` if available, else authenticated `git push` (`GITHUB_PERSONAL_ACCESS_TOKEN`). `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD==origin/main` + `git diff HEAD --stat` empty.

## Remaining nuance (honest; not T89; no `src/qnir*`; not `UNDECIDABLE`)
- `Q(match)` still evaluates ALL arm bodies eagerly (guarded `MUL`/`ADD`); payload binding (`A(x) ->` syntax) not added; `V::Arm` match arms not parsed (`ident` only). `Q(match)` on non-tuple scrut + `v.1.0` can still hit QnIR `FIELD` postulate-v panic (not a `Rejection`). 
- Python big-int vs Rust `checked_*` i128; `Q(metric_dot)` Pair; `Q(2:chirality)`; `BR/JMP`; `OP_CALL` containers; Stage-1 emit.
