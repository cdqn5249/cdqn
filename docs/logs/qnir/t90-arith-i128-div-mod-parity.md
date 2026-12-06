---
layout: page
title: QnIR T90 Python i128 ADD/SUB/MUL overflow + DIV/MOD parity with Rust
description: Align qnir_ref.py do_ADD/SUB/MUL i128 overflow and do_DIV/MOD _int_at/order/zero/negative semantics with Rust Exec::Arith; add Rust==Python parity tests; no src/qnir/src change.
nav_exclude: true
---

# QnIR T90 — Python `qnir_ref.py` i128 ADD/SUB/MUL + DIV/MOD parity

- Date: 2026-12-06
- HEAD before work: `778f6061d1ee6235f2d55e8784a98a1edae2a537` (`main == origin/main`, `git diff HEAD --stat` empty; verified). (Read-only T90 `D(Task)` preflight completed first.)
- Scope (F19 strict): edit/create ONLY `src/qnir-py/qnir_ref.py`, `src/qnir/tests/t90_arith_i128_div_mod_parity.rs`, text `.cbor.b64` fixtures under `src/qnir/tests/fixtures/`, `docs/logs/qnir/t90-arith-i128-div-mod-parity.md`, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnir/src/`, `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`. No `src/qnir/src` change. No golden change. 2-try STOP not triggered. No `UNDECIDABLE`.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `docs/logs/qnir/index`, `t85-non-int-parity`, `interp.rs` (`Exec::Arith`, `value_as_i128`, `CONST`/`dec_bnd`, `FatalErr` cause), `t85_non_int_rejection_parity.rs`, `qnir_ref.py` (`do_*`,`_int_at`).

## Step 1 — `src/qnir-py/qnir_ref.py` (CRLF-preserved; `i/crlf`)
- `I128_MIN = -(1 << 127)`, `I128_MAX = (1 << 127) - 1` (module constants before `Rejection`). 
- `do_ADD`/`do_SUB`/`do_MUL`: after `r = _int_at(a) op _int_at(b)`, **before `rbnd`**, `if r < I128_MIN or r > I128_MAX: raise Rejection("EXPRESSION_TOO_COMPLEX","EXPRESSION_TOO_COMPLEX")`. Matches Rust `checked_add/sub/mul`→`etc()` overflow-first order + cause string. 
- `do_DIV`: **`b = self._int_at(ins["b"])` FIRST** (non-int divisor→`Rejection("EXPRESSION_TOO_COMPLEX")` like Rust `ref_int(b)?`); `b == 0`→`Rejection("STATUS_DOMAIN_ERROR","DIV by zero")`; **`a = self._int_at(ins["a"])`**; `q = abs(a)//abs(b)` with sign fix (trunc toward zero); `I128_MIN <= q <= I128_MAX` before `rbnd`; `mint`. 
- `do_MOD`: same `_int_at(b)` first + `"MOD by zero"`, `_int_at(a)`, `r=abs(a)%abs(b)` (non-negative), i128 bound, `rbnd`, `mint`. 
- `T85` `_int_at` (`type(v) is int`, else `Rejection("EXPRESSION_TOO_COMPLEX","EXPRESSION_TOO_COMPLEX")`) preserved; no silent-0. `do_CMP` zoom branch untouched. 

## Step 2 — `t90_arith_i128_div_mod_parity.rs` + 9 `.cbor.b64` fixtures
`qnir --eval-cbor --budget 200000` vs `python qnir_ref.py --eval-cbor --budget 200000`. Assert identical `outcome`, `cause`, `B_hat`, `Work(E)`, `n`, `final P1`, `qir-trace-root-1`; no `EVAL_FAIL`/`TypeError`. Fixtures generated read-only via a scratch copy of `qnir/src` (`insn::SrcInsn`,`enc_insn`,`enc_envelope`) in `/tmp`, encoded as **text base64** (no raw binary fixtures). 
1. `add_overflow` (`2^126+2^126`), `sub_underflow` (`-(2^127-1)-2`), `mul_overflow` (`2^100*2^100`) -> `EXPRESSION_TOO_COMPLEX` BOTH. 
2. `div_tuple` / `mod_tuple` (`Value::Tuple` operand) -> `EXPRESSION_TOO_COMPLEX` BOTH, no `TypeError`. 
3. `div_zero` / `mod_zero` -> `DOMAIN_ERROR` + `"DIV by zero"`/`"MOD by zero"` BOTH. 
4. `div_neg`/`mod_neg` (-7/3=-2, -7%3=1) -> `SUCCESS` BOTH; assert `op=DIV(8) out=-2` / `op=MOD(9) out=1`, identical `P1`. 

### Observed pins (Rust==Python; `B_hat`/`Work(E)`/`n`/`final P1`/root)
- `add_overflow`: 36 / 28 U / 3 / `f68bb3d3cff0c683fcbf7b1eaa34f1f7b2c9f4cd0cf11eb171faf20297774ea7`. 
- `sub_underflow`: 36 / 28 U / 3 / `11e895807f5068548062cf182d8770bf71ec2ca2148daa632fe843cf2b0837b0`. 
- `mul_overflow`: 36 / 28 U / 3 / `f4962e6ed8339094a733216e873bdfe590879f4053847a0101d4fa3487930d3b`. 
- `div_tuple`: 44 / 36 U / 5 / `11ae2702322ab31faddf09f89f1431302051042329456b373a8805a6e0e0dfe9`; `mod_tuple`: same P1, different trace root. 
- `div_zero`: 36 / 28 U / 3 / `f19091e68a92b20176d280f8e6cec607551983429d719c3423dd1fdba3bb6e78`; `mod_zero`: same P1. 
- `div_neg`: 36 / 36 U / 4 / `bce4008bee004e5a97867f3e85e5f33d9069b218b686ae48895291a665684171`. 
- `mod_neg`: 36 / 36 U / 4 / `205550b113c7158a8956394604d5202453596f3bc7366b988fb0e8611a790211`. 

## Step 3 — staged verification (all waited; real exit codes; hard limits; no UNDECIDABLE)
1. `CARGO_INCREMENTAL=0 cargo test --offline -q` `src/qnir` (90s): **37/37 `SUCCESS`, EXIT=0** (33 + 4 T90). ~1.3s. 
2. `cargo build --release --offline` `src/qnir` (90s): EXIT=0. 
3. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`. 
4. Read-only `CARGO_INCREMENTAL=0 cargo test --offline -q` `src/qnlangc` ONCE (480s): **91/91 `SUCCESS`, EXIT=0**. ~368.2s. 
5. `git diff --check`: EXIT=0. (`core.whitespace=cr-at-eol`; `qnir_ref.py` CRLF-preserve; new `.rs`/`.b64`/docs LF no BOM; `src/qnlangc-stage1` not tracked-edited.) 

## Frozen artifacts (unchanged)
14-field CBOR `Rec`, `E`, `trace_root`, **84/84**, K/C/B/F27/F6. No `src/qnir/src`, `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md` edits. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 4 — sync
Push via MCP `tools.github.push_files` if available, else authenticated `git push` (`GITHUB_PERSONAL_ACCESS_TOKEN`). `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD==origin/main` + `git diff HEAD --stat` empty.

## Remaining nuance (honest; not T90; per F19 no `src/qnir/src` change)
- **Rust `Exec::Const` `i128::MIN` immediate panic corner** (`value_as_i128` rejects `m=2^127`; `match imm { Value::Int{..}=>unreachable!() }`) untouched. 
- **Rust raw unchecked `DIV` overflow `i128::MIN / -1`** panics; Python now rejects via `I128_MAX` bound. Untouched (Rust `src` read-only); no committed fixture exercises it. 
- Python `bool` subclass excluded by T85 `_int_at`; container `0` opaque handle accepted in both. `OP_MOD` result non-negative in both.
