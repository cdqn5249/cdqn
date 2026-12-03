---
layout: page
title: QnIR T77 undefined-sid hardening and container cause preservation
description: Harden undefined-sid reads to typed fatal in both artifacts and preserve exact container error strings in cause; no golden/frozen digest changes.
nav_exclude: true
---

# QnIR T77 — undefined-sid hardening and container cause preservation

- Date: 2026-12-03
- HEAD before work: `6b40c12c7e2877a6a15c2c57e99aa37f29400e6e`
- Scope (F19): `src/qnir/`, `src/qnir-py/`, `docs/logs/qnir/` only. No `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, or spec `docs/*.md`.

## 1) Undefined-sid reads (no silent 0, no unhandled KeyError)

- **Rust** (`src/qnir/src/interp.rs`): `ref_int` now returns `Result<i128, FatalErr>` and raises `TT_EXPRESSION_TOO_COMPLEX` with `cause: "undefined sid <id>"` when `sid` is absent from `current`/`store`. `read_value` likewise returns `Result<Value, FatalErr>` with the same typed cause. `read_i` removed; its callers use `ref_int`. `container_at` returns `Result<&Container, FatalErr>` and reports `undefined sid <id>` for missing sid, `EXPRESSION_TOO_COMPLEX` for defined non-container. OP_RET ref read moved into dispatch so it flows through the FatalErr path.
- **Python** (`src/qnir-py/qnir_ref.py`): `read`/`read_value` raise `Rejection("EXPRESSION_TOO_COMPLEX", f"undefined sid {sid}")` on missing sid; `_container_at` raises the same for missing sid. `_out_summary` is tolerant (trace-only).
- **STOP gate**: after hardening, 84/84 golden corpus, F27/F6/C/K/B fixtures, and read-only `src/qnlangc` `cargo test --offline` passed 100%. No golden relied on undefined sids.

## 2) Exact container error strings preserved in `cause:`

- **Rust**: `FatalErr.reason` changed to `Cow<'static, str>`; `Machine.fatal_reason` to `Option<Cow<'static, str>>`. Container dispatch propagates container `Err(e)` verbatim via `Cow::Owned(e)` for ARR_GET/ARR_SET/TBL_AT/TBL_SET/ARR_BATCH/TBL_BATCH; batch dispatch implemented (was stub). insn batch decode corrected to 2 refs + cnt (doc/Rust Exec format).
- **Python**: `do_ARR_GET/ARR_SET/TBL_AT/TBL_SET` catch `ValueError as e` and raise `Rejection("EXPRESSION_TOO_COMPLEX", str(e))`; added `do_ARR_BATCH`/`do_TBL_BATCH` preserving container error strings. Decode batch fixed to `a,batch,cnt`.

## Regression tests (`src/qnir/tests/t77_undefined_sid_and_container_cause.rs`)

- `undefined_sid_add_is_typed_fatal_in_both_artifacts`: ADD referencing unbound sid 0 => `outcome: EXPRESSION_TOO_COMPLEX`, `cause: undefined sid 0` in both Rust and Python `--eval-cbor`; no silent 0, no KeyError/EVAL_FAIL crash.
- `arr_set_idx_gt_len_preserves_cause_in_both_artifacts`: ARR_SET with `idx > len` => `cause: ARR_SET index > len` in both Rust and Python `--eval-cbor`.

Fixtures added: `src/qnir/tests/fixtures/undefined_sid_add.cbor.b64`, `arr_set_idx_gt_len.cbor.b64` (base64 text; tests decode to temp cbor for push-friendly text diffs).

## Nested-frame fixture regeneration (non-golden, in-scope)

`nested_frame_two.cbor.b64` / `nested_frame_three.cbor.b64` (T63 regression fixtures, not in 84-vector corpus; base64 text) were pre-T76 qnlangc envelopes containing invalid undefined-sid entry refs; they were regenerated with fixed qnlangc. Updated expected pins (frame-isolation intent preserved): `nested_frame_two` B_hat=102, n=16, P1=9f4433956ea4812d0c3faf7ed9bb651e0e04a91128155c60498b4f5d225349f5; `nested_frame_three` B_hat=126, n=21, P1=1fa2f451f94bab362927ab88f72ca5434edb8d1dc6f3c9b99ff0bcb66ffeb456. Rust==Python SUCCESS.

## Verification

- `cargo test --offline -q` in `src/qnir/`: **31 passed, 0 failed** (25 unit + 2 nested_frame_isolation + 2 t77 + 2 eval_cbor_trace = 31) ×3, exit 0.
- `cargo build --release --offline` in `src/qnir/`: exit 0.
- Golden corpus replay: **84/84 PASS**, `E=5a438424...15da`, trace root `369ada2b...5866` (unchanged). F27 PASS, F6 PASS, K 6/6 PASS (`e83189cb00a56497`), C 8/8 PASS (`2c96b152f38a7d44`), B 6/6 PASS (`b6e8626488aa936a`).
- Read-only `src/qnlangc` `cargo test --offline` (`CARGO_INCREMENTAL=0`): exit 0, all pass.
