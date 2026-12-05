---
layout: page
title: QnLang T88b Q(variant) constructor lowering (0-arg/1-arg/multi-arg/V::Arm)
description: Lower Q(variant) constructors to OP_TUPLE k=2 [arm_idx, payload] in lower.rs; `name=="call" && !args.is_empty()`; Rust==Python parity qir-enc-4/5; no src/qnir change.
nav_exclude: true
---

# QnLang T88b — `Q(variant)` constructor lowering (`0-arg`, `1-arg`, `multi-arg`, `V::Arm`)

- Date: 2026-12-05
- HEAD before work: `634374254fce2d147d9a16c72e298ac4a38e29d1` (`main == origin/main`, `git diff HEAD --stat` empty; verified; `src/qnlangc-stage1` tracked untouched). (Read-only `D(Task)` G2 + `"built-in call"` diagnostic completed first; earlier T88 attempt reverted.)
- Scope (F19 strict): edit ONLY `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/bootstrap.rs`, `docs/logs/qnlang/t88-variant-constructors.md`, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`, `src/qnlangc-stage1`, `src/qnlangc/src/parser.rs`, `src/qnlangc/src/ast.rs`, `src/qnlangc/src/gates.rs`. Keep all existing tests intact (`bootstrap` 7 → +1 = 8). No `src/qnir/src` change. No `Q(match)` change. No `Q(2:cons)` change. 2-try STOP not triggered. No `UNDECIDABLE`.
- Read-only pre-read (Step 0): `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `docs/logs/qnlang/index`, `t87-q4-zoom-cmp-lowering`, `lower.rs`, `bootstrap.rs`.

## Step 1 — `Q(variant)` constructor lowering (`src/qnlangc/src/lower.rs`)
- `Q(match)`.scrut `v`. `Q(match)`. `name=="call"`. 
- **`name == "call" && args.len() >= 2` → `name == "call" && !args.is_empty()`.** (CRITICAL.) **Fixes `Empty()` / `Msg::Empty()` / `Msg::Pair::...()`.** `args[0]` callee `NodeKind::Ident`. Now `args.len()==1`. 
- **`NodeKind::Ident(s)`**: existing `self.refs` → blanket; then **`resolve_variant_arm(s)`.** `arity==0`→`OP_TUPLE k=2 [CONST arm_idx, CONST 0]`; `arity>0`→`E_LOWERING_AMBIGUOUS`. 
- **`NodeKind::Call name=="call"`** `args[0]=Ident(fname)`: **AFTER** `scale_leaf|align|...`,`zoom`,`callee_ids`. `rest=args[1..]`. `c=args.len()-1`. `c!=arity`→`E_LOWERING_AMBIGUOUS`. 
  - `arity==0` (`A()`/`Msg::A()`): `OP_TUPLE k=2 [arm_idx, CONST 0]`. 
  - `arity==1` (`A(e)`/`Msg::A(e)`): `OP_TUPLE k=2 [arm_idx, e_val]`. 
  - `arity>=2` (`A(e1..ek)`): `inner=OP_TUPLE k=k [e1_val..ek_val]`, `OP_TUPLE k=2 [arm_idx, inner]`. 
- **`CONST arm_idx` `bnd >= arm_idx.max(1)`. `OP_TUPLE` `bnd(hi)`.** `emit_arm_idx_const`,`emit_tuple`,`emit_tuple2`. 
- **Registry on `Emitter`, read from `em.p.tops`, NOT `self.refs`** (so callee `mem::take`/restore can't drop it; callee lowering `Q(pattern)/Q(workflow)/Q(falsify)` uses same `em`; no `variants` field needed but read `self.p.tops` each time). NOT in `self.refs`. 
- **`arm_idx` = 0-based declaration order** in `TopKind::Variant`. `arity` = `arm_name_arity` (`A`/`A()`→0, `A(x:T)`→1, `A(x:T,y:U)`→k; top-level-comma, nested `Q(tuple)<..>` counted one). 
- **`V::Arm`** (`qualified_ident` `V::A`): resolves to `(V,Arm)`. `V::A(...)`. **unqualified `Arm` only if unique across all `Q(variant)`s; duplicate unqualified→`E_LOWERING_AMBIGUOUS`; `V::Arm` disambiguates.** 
- `Q(match)`.scrut `v`. `Q(match)`. `name=="match"`. NOT `name=="call"`. `Q(match)`. `NodeKind::Match` arm tag uses match-order today; unchanged. NOT payload-binding. NOT exhaustiveness. 

## Step 2 — `bootstrap.rs::qvariant_constructors_0_1_multi_arg_rust_python_parity` (+1; keep 7 intact)
`Q(variant) Msg { Empty, One(x : u64), Pair(a : u64, b : u64) }`. both `qir-enc-4`+`qir-enc-5`. `Q(match)`. `key_lines`. `eval_parity`. 
- **0-arg:** `Empty`,`Empty()`,`Msg::Empty`,`Msg::Empty()`. 
- **1-arg:** `One(Q(7))`,`Msg::One(Q(7))`; payload `v.1`. 
- **multi-arg:** `Pair(Q(1),Q(2))`,`Msg::Pair(Q(1),Q(2))`; `v.1.0`,`v.1.1`. 
- `Q(match)` per-case minimal arms (Q(match) always evaluates all arm bodies; `v.1.0` on non-Pair panics postulate-v; `Q(match)` unchanged). 
- `SUCCESS`, `r.b_hat==Some(qnir_bhat)`, `qnir B_hat==qnlangc`, identical `key_lines`, distinct `P1`. 
- **arity mismatch:** `Empty(Q(1))`,`One()`,`Pair(Q(1))`→`E_LOWERING_AMBIGUOUS`, `ok==false`, both targets. 

## Observed pins (read-only scratch matching test; `qir-enc-4`,`--budget 200000`,`SUCCESS`,Rust==Python; test asserts `r.b_hat`+parity not hardcoded P1)
- `Empty`+`Q(match){Empty->Q(11);One->Q(1);Pair->Q(2);}`->`Q(11)`: `B_hat=104`,`Work(E)=104 U`,`n=21`,`P1=1c6cfc9b742466be2724dcdd9743559ce8ae5c2e09e6492f9e133796bdfe362c`. 
- `One(Q(7))`+`One->v.1`->`Q(7)`: `B_hat=104`,`n=21`,`P1=0233b5578008d269eae6be511b7b58cf448164e99f7b27cb4c8ea7d1c39c99e3`. 
- `Pair(Q(1),Q(2))`+`Pair->v.1.0+v.1.1`->`Q(3)`: `B_hat=128`,`Work(E)=128 U`,`n=27`,`P1=0d781e429c4ba32742edfe5b842716a33d42d6e56f50b520cc7028420c453205`. 
- `qir-enc-4`+`qir-enc-5`. `boot_loop` `b_hat=222` intact. `qir_enc4_existing_program_stays_byte_stable`. 

## Step 3 — staged verification (all waited; real exit codes; hard limits; no UNDECIDABLE)
1. `CARGO_INCREMENTAL=0 cargo test --offline -q --test bootstrap` (90s): **8/8 `SUCCESS`, EXIT=0** (7 + T88b). 
2. `--test lower` (90s): **3/3**, EXIT=0. `--test split` (90s): **9/9**, EXIT=0. 
3. Full `src/qnlangc/` ONCE (480s): **90/90 `SUCCESS`, EXIT=0** (89 + T88b). ~391.1s. (`src/qnlangc-stage1` tracked unchanged; `PIN_*` working-tree line endings restored.) 
4. `src/qnir` (90s): **33/33**, EXIT=0. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`. 
5. `git diff --check`: EXIT=0. (`core.whitespace=cr-at-eol`; `lower.rs`/`bootstrap.rs`/docs LF no BOM; nothing re-normalized; `src/qnlangc-stage1` not tracked-edited.) 

## Frozen artifacts (unchanged)
14-field CBOR `Rec`,`E`,`trace_root`,**84/84**,K/C/B/F27/F6. No `src/qnir*`,`docs/qnir*`,`docs/qnir_goldens.md`,`docs/_data/glossary`,`docs/index.md`,`src/qnlangc-stage1`,`src/qnlangc/src/parser.rs`,`src/qnlangc/src/ast.rs`,`src/qnlangc/src/gates.rs`. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 4 — sync
Push via MCP `tools.github.push_files` if available, else authenticated `git push` (`GITHUB_PERSONAL_ACCESS_TOKEN`). `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD==origin/main` + `git diff HEAD --stat` empty.

## Deferred `T89` + remaining nuance (honest; not T88b; no `src/qnir*`; no `Q(match)` change; not `UNDECIDABLE`)
- **T89 `Q(match)`:** `Q(variant)` **declaration-index** `arm_idx` (not match-order); arm reordering; **exhaustiveness**; unknown/duplicate/missing arm rejection; **`Q(match)` payload binding** (`A(x) -> ...`, `v.1`...); `V::Arm` arm names; keep `Q(match)` currently `Q(match)`.scrut `NodeKind::Ident`. 
- `Q(variant)` `Q(match)`. `Q(variant)`. `Q(2:cons)`. 
- Python big-int vs Rust `checked_*` i128; `Q(metric_dot)` Pair; `Q(2:chirality)`; `BR/JMP`; `OP_CALL` containers; Stage-1 emit.
