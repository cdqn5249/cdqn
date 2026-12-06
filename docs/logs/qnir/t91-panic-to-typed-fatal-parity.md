---
layout: page
title: QnIR T91 execution-path panics to typed EXPRESSION_TOO_COMPLEX
description: Replace Exec::Const/DIV/MOD/FIELD/zoom_pair panics with typed fatal in Rust and matching Rejection in qnir_ref.py; Rust==Python parity; no golden/test regression.
nav_exclude: true
---

# QnIR T91 — panics/crashes → typed `EXPRESSION_TOO_COMPLEX`

- Date: 2026-12-06
- HEAD before work: `eff3dc5712b1f6852a021ddf6bb87fad9cee8ffc` (`main == origin/main`, `git diff HEAD --stat` empty; verified). Read-only T91 `D(Task)` preflight completed first.
- Scope (F19 strict): edit/create ONLY `src/qnir/src/interp.rs`, `src/qnir-py/qnir_ref.py`, `src/qnir/tests/t91_panic_to_typed_fatal_parity.rs`, text `.cbor.b64` fixtures under `src/qnir/tests/fixtures/`, `docs/logs/qnir/t91-panic-to-typed-fatal-parity.md`, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`. 2-try STOP not triggered. No `UNDECIDABLE`.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `docs/logs/qnir/index`, `t90-arith-i128-div-mod-parity`, `interp.rs` (`zoom_pair`, `Exec::Const`, `Exec::Field`, `Exec::Arith`), `qnir_ref.py` (`do_*`, `zoom_pair`).

## Step 1 — Rust + Python hardening (canonical cause `EXPRESSION_TOO_COMPLEX`)
### `src/qnir/src/interp.rs` (CRLF-preserved)
- `zoom_pair(v) -> Result<(i128,i128), FatalErr>`: `Value::Zoom`/`Value::Int` → `Ok(...)`; `_` (e.g. `Value::Tuple`) → `Err(FatalErr{TT_EXPRESSION_TOO_COMPLEX, "EXPRESSION_TOO_COMPLEX"})` instead of `panic!`. `cmp_under_n(a,b) -> Result<i128,FatalErr>` propagates `?`; `Exec::Cmp` uses `cmp_under_n(&x,&y)?`. 
- `Exec::Const`: when `value_as_i128(imm,"immediate")` fails and `imm` is `Value::Int` (over-magnitude, e.g. `i128::MIN` mag `2^127`), replace `unreachable!()` with `return Err(etc())`. 
- `Exec::Field`: `Value::Tuple(fs) => fs.get(idx).cloned().ok_or_else(|| etc())?`, `_ => return Err(etc())` (OOB index and non-tuple typed fatal). 
- `Exec::Arith` OP_DIV: `x.checked_div(y).ok_or_else(|| etc())?`; OP_MOD: `x.checked_rem(y).and_then(|r| r.checked_abs()).ok_or_else(|| etc())?`. Zero-divisor `STATUS_DOMAIN_ERROR` `"DIV by zero"`/`"MOD by zero"` unchanged and still first. 

### `src/qnir-py/qnir_ref.py` (CRLF-preserved)
- `zoom_pair`: `_is_zoom`→`v[1]`, `isinstance(v,int)`→`zoom_normalized(v,0)`, else `raise Rejection("EXPRESSION_TOO_COMPLEX","EXPRESSION_TOO_COMPLEX")`. 
- `do_CONST`: before `rbnd`, `elif imm <= I128_MIN or imm > I128_MAX: Rejection(...)` (include equality: Rust rejects `i128::MIN` magnitude `2^127 > i128::MAX`). 
- `do_FIELD`: requires Python `("tuple", elems)` representation (`len==2 and v[0]=="tuple"`), index bounds `0 <= idx < len(elems)`; else typed `Rejection` (no `TypeError`/`IndexError`). 
- `do_MOD`: explicit `if a == I128_MIN and b == -1: raise Rejection(...)` to match Rust `checked_rem(MIN,-1) == None`. `do_DIV` already rejects `2^127 > I128_MAX`. 

## Step 2 — `t91_panic_to_typed_fatal_parity.rs` + 6 text `.cbor.b64` fixtures
`qnir --eval-cbor --budget 200000` vs `python qnir_ref.py --eval-cbor --budget 200000`. Assert identical `outcome`, `cause`, `B_hat`, `Work(E)`, `n`, `final P1`, `qir-trace-root-1`; no `panicked`/`Traceback`/`TypeError`/`IndexError`/`EVAL_FAIL`. Fixtures generated read-only via scratch `qnir/src` copy (`SrcInsn`,`enc_insn`,`enc_envelope`) in `/tmp`, base64 text. 
1. `const_min`: `CONST imm i128::MIN`. 
2. `div_min`/`mod_min`: `-i128::MAX - 1` (checked_sub → MIN) then `/(%)-1`. 
3. `field_oob`: `.2` on 2-tuple; `field_nontuple`: FIELD on scalar. 
4. `cmp_zoom_tuple`: ZOOM + TUPLE operands → non-dyadic `zoom_pair`. 

### Observed pins (Rust==Python; `B_hat`/`Work(E)`/`n`/`final P1`/root)
- `const_min`: 28 / 0 U / 1 / `9b6930acce53b3f280c198f32a3c26c2be29707352124c0afc31a0f827d85885`. 
- `div_min`: 44 / 36 U / 5 / `d1fc3f183428962b077adaa9b11f39f295d43b5c50275baa1d4f597926696c46`. 
- `mod_min`: 44 / 36 U / 5 / same P1 (different trace root). 
- `field_oob`: 40 / 32 U / 4 / `05557fcb8c1a74c927574af0bce1bd7cac6efe2646af94f6e28c4eb88fb7ca72`. 
- `field_nontuple`: 32 / 24 U / 2 / `04d4b9a6277096b0943e799b6652ae5d9896afdef35bbd2b38ca42e842f9f985`. 
- `cmp_zoom_tuple`: 44 / 36 U / 5 / `04304de36dc6c39c026eecd998d5a407dc997cdde71613a5203df21e49467710`. 

## Step 3 — staged verification (all waited; real exit codes; hard limits; no UNDECIDABLE)
1. `CARGO_INCREMENTAL=0 cargo test --offline -q` `src/qnir` (90s): **41/41 `SUCCESS`, EXIT=0** (37 + 4 T91). ~2.8s. 
2. `cargo build --release --offline` `src/qnir` (90s): EXIT=0. 
3. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`. 
4. Read-only `src/qnlangc/` `CARGO_INCREMENTAL=0 cargo test --offline -q` ONCE (480s): **91/91 `SUCCESS`, EXIT=0**. ~470.6s (under limit). 
5. `git diff --check`: EXIT=0. 

## Frozen artifacts (unchanged)
14-field CBOR `Rec`, `E`, `trace_root`, **84/84**, K/C/B/F27/F6. No `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md` edits. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 4 — sync
Push via MCP `tools.github.push_files` if available, else authenticated `git push` (`GITHUB_PERSONAL_ACCESS_TOKEN`). `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD==origin/main` + `git diff HEAD --stat` empty.

## Remaining nuance (honest; not T91; no `src/qnlangc*`)
- Non-execution-path `panic!/unreachable!` in `main.rs` corpus parsing/admission helpers, `bhat.rs` `unreachable!("block without terminator")`, `containers.rs`, and `zoom_pair` range (`ZOOM_MAN_HI`) checks remain; only the four named execution-path crash classes were made typed. 
- Python `bool` subclass excluded by T85 `_int_at`; container `0` opaque handle accepted in both.
