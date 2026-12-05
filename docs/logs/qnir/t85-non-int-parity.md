---
layout: page
title: QnIR T85 Python _int_at + non-zoom do_CMP match Rust ref_int / Exec::Cmp on non-integers
description: Align qnir_ref.py _int_at and non-zoom do_CMP with Rust ref_int/Exec::Cmp; add Rust==Python parity tests for OP_MUL/OP_CMP on Value::Tuple; no src/qnir/src change; frozen corpus unchanged.
nav_exclude: true
---

# QnIR T85 — non-integer rejection parity (`_int_at` + non-zoom `do_CMP`)

- Date: 2026-12-05
- HEAD before work: `7f30624923a8cb6ebb92d470b63af147a1893c5d` (`main == origin/main`, `git diff HEAD --stat` empty; verified)
- Scope (F19 strict): edit ONLY `src/qnir-py/qnir_ref.py`, `src/qnir/tests/t85_non_int_rejection_parity.rs`, text `.cbor.b64` fixtures under `src/qnir/tests/fixtures/`, `docs/logs/qnir/t85-non-int-parity.md`, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. NO `src/qnir/src/`, NO `src/qnlangc*`, NO `docs/qnir*`, NO `docs/qnir_goldens.md`, NO `docs/_data/glossary`, NO `docs/index.md`. No `src/qnir/src` change. 2-try STOP gate not triggered. No `UNDECIDABLE`.
- Read-only pre-read: `docs/logs/OPENCODE_RUNBOOK.md`, `docs/logs/CONTEXT_BOOT.md`, `docs/logs/qnir/index.md`, `docs/logs/qnir/t77-undefined-sid-cause-preservation.md`, `src/qnir/src/interp.rs` (`value_as_i128`, `ref_int`, `Exec::Cmp`, `TT_EXPRESSION_TOO_COMPLEX`), `src/qnir/tests/t77_undefined_sid_and_container_cause.rs`, `src/qnir-py/qnir_ref.py` (`_int_at`, `do_CMP`, `do_ARR_GET`, `do_ARR_SET`, `do_TBL_AT`, `do_TBL_SET`).

## Changes (read-only verified before edit; no Rust `src/qnir/src/` edit; no golden edit)

### `src/qnir-py/qnir_ref.py`
- `_int_at(self, sid)`: `v = self.read(sid)`; `if type(v) is int: return v` (strict `type`, preserving opaque container integer `0` handles; `bool` excluded); else `raise Rejection("EXPRESSION_TOO_COMPLEX", "EXPRESSION_TOO_COMPLEX")`. Exact Rust `ref_int` cause: non-int -> `FatalErr{TT_EXPRESSION_TOO_COMPLEX, Cow::Borrowed("EXPRESSION_TOO_COMPLEX")}` -> printed `cause: EXPRESSION_TOO_COMPLEX`. Undefined sid still `Rejection("EXPRESSION_TOO_COMPLEX", f"undefined sid {sid}")` via `read`. **No silent non-integer -> `0`.**
- `do_CMP` (`Exec::Cmp`, `interp.rs:1621-1654`): unchanged `_is_zoom(x)/_is_zoom(y)` branch first (`cmp_under_n`, `ZOOM_EXP_LO/HI`, `ZOOM_MAN_HI`, `0<=m`, `m<ZOOM_MAN_HI` else `Rejection`, non-zoom `x`/`y` inside zoom branch still raw `<` only in zoom path); **non-zoom** now `a, b = self._int_at(ins["a"]), self._int_at(ins["b"])` so `Value::Tuple`/non-integer raises `Rejection("EXPRESSION_TOO_COMPLEX",...)` instead of raw `<`/`TypeError`/elementwise tuple compare; integer `-1/0/1`, container handle `0` integer in both artifacts. `read_value` used for zoom check; `_int_at` re-reads. 
- `do_ARR_GET` / `do_ARR_SET` / `do_TBL_AT` / `do_TBL_SET`: `except ValueError` does NOT swallow `Rejection` (`class Rejection(Exception)`, not `ValueError`); `_int_at` `Rejection` propagates; `_int_at`-produced `0` still reaches container checks; `except ValueError -> Rejection("EXPRESSION_TOO_COMPLEX", str(e))` for container errors preserved (T77). `_out_summary` remains tolerant (`except Exception -> "none"`); `do_*` `except ValueError` re-raises `Rejection`.
- NOT changed: `do_CMP` zoom logic; container store `0` opaque handle; `read`/`read_value`/`_container_at` undefined-sid behavior (T77); Rust `i128` `checked_*` (see nuance).

## Added tests `src/qnir/tests/t85_non_int_rejection_parity.rs` (T77 `.cbor.b64` pattern; no `src/qnir/src/` change)
Text fixtures `src/qnir/tests/fixtures/t85_mul_tuple.cbor.b64`, `src/qnir/tests/fixtures/t85_cmp_tuple.cbor.b64` (base64 CBOR, LF no BOM). `qnir --eval-cbor --budget 100` vs `python src/qnir-py/qnir_ref.py --eval-cbor --budget 100`. Assert `outcome: EXPRESSION_TOO_COMPLEX`, `cause: EXPRESSION_TOO_COMPLEX`, op `MUL(7)`/`CMP(10)`, no `EVAL_FAIL`/`TypeError`, identical key set (`B_hat`, `outcome`, `cause`, `Work(E)`, `n`, `final P1`, `qir-trace-root-1`).
1. `mul_on_tuple_non_int_rejection_parity`: `OP_MUL` (tag 7) on `Value::Tuple` operand. Rust==Python identical (e.g. `B_hat=60`, `Work(E)=48 U`, `n=8`, `final P1=fd2e3bc4...`, `qir-trace-root-1 n=8 root=0612efae...`, `cause: EXPRESSION_TOO_COMPLEX`).
2. `cmp_on_tuple_non_int_rejection_parity`: non-zoom `OP_CMP` (tag 10) on `Value::Tuple`. Rust==Python identical (`B_hat=72`, `n=8`, `final P1=ac6f700d...`, `qir-trace-root-1 n=8 root=9e2c1f8c...`, `cause: EXPRESSION_TOO_COMPLEX`).

## Verification (all waited to completion; real exit codes; hard limits; no UNDECIDABLE)
1. `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnir/` (90s): **33/33** `SUCCESS`, EXIT=0. (25 unit + 2 nested_frame + 2 t77 + 2 t85 + 2 eval_cbor_trace.) Elapsed ~1.7s.
2. `cargo build --release --offline` in `src/qnir/` (90s): EXIT=0. (8 pre-existing warnings; none from T85.) Elapsed ~0.2s.
3. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**; `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27 PASS`, `F6 PASS`, `family E/I/R/M PASS`, `47/47 + 50/50`, `suite X 51/51`. `--fixture K/C/B/F27/F6`: each PASS. Elapsed ~0.5s. (Also `python src/qnir-py/qnir_ref.py` no-args usage OK.)
4. Read-only `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc/` ONCE (480s): **87/87** `SUCCESS`, EXIT=0. (87 QnLang incl. T84; `qnir_ref.py` updated; `src/qnlangc*` NOT edited.) Elapsed ~369.5s.
5. `git diff --check`: EXIT=0. (`core.whitespace=cr-at-eol`; `src/qnir-py/qnir_ref.py` is committed CRLF `i/crlf`; my additions CRLF-preserve; nothing re-normalized; new `.rs`/`.b64`/docs LF no BOM.)

## Frozen artifacts (unchanged)
14-field CBOR `Rec`, `E`, `trace_root`, **84/84** corpus, K/C/B/F27/F6 blocks+digests; `E=5a438424...15da`, trace `369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`. No `src/qnir/src`, `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md` edits. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Remaining known nuance (honest; not a T85 requirement; NOT a Rust `src` change; NOT fixed here)
- **Python big-int vs Rust `checked_*` i128:** `do_ADD`/`do_SUB`/`do_MUL` in `qnir_ref.py` still only check `r > ins["rbnd"]`; Python ints are unbounded, Rust `ref_int` uses `i128` + `x.checked_add/sub/mul(y)` -> `EXPRESSION_TOO_COMPLEX`. The **non-integer** parity is fixed; **i128-overflow** parity is NOT. `src/qnir/src/` is read-only; STOP would apply if Rust `src/qnir/src/` needed change.
- `_int_at` `type(v) is int` excludes `bool` (Python `bool` subclass) vs prior `isinstance`; QnIR mints only ints/tuples/zoom + integer `0` container handle, so no behavioral change on goldens.
- Container sid -> opaque integer `0` handle returns `0` in BOTH artifacts (Rust `put_container Value::int(0)`, Python `_put_container store=0`); not a non-int rejection (matches Rust `ref_int`->Ok(0)).
- `_out_summary` `_int_at` remains trace-tolerant.
- `do_CMP` zoom branch unchanged; `Q(=`/qnlangc bool folding separate from QnIR raw `-1/0/1` `OP_CMP`.
