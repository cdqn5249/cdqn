---
layout: page
title: QnLang T76 entry sid offset / remove dummy padding callees
description: Fix qnlangc entry value-defining sid allocation to start at n_callees, remove invalid dummy padding callees, restore strict Rust==Python nested-call parity, add nonzero-arg call value test.
nav_exclude: true
---

# QnLang T76 entry `sid` offset / remove dummy padding callees

- Date: 2026-12-03
- HEAD before work: `65084a52aaf1adbcc878967472a9a58d0166c817`
- Scope (F19): `src/qnlangc/`, `docs/logs/qnlang/` only. No `src/qnir*`, `src/qnlangc-stage1/`, `docs/qnlang.md`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`.

## Diagnosis (read-only, T75)

- `src/qnir-py/qnir_ref.py` `Machine.read` (`:1257-1258`) raises `KeyError` for undefined `self.current[sid]`; `do_OP_CALL` reads args via `_int_at` (`:1502-1504,1628`).
- qnir-py entry sid assignment starts at `len(callees)` (`:1101`), Rust at `make_sids(entry, n_callees)` (`src/qnir/src/interp.rs:246,1228`); callee sids start at arity.
- qnlangc emitted entry wire refs 0-based (anchors/decl placeholders consumed `next_id` from 0; padding was added but entry refs were never offset by total key-9 callee count). Example: 2-level fanout entry CONST anchor got wire sid 0 but qnir expected sid 10; OP_CALL passed `args=[0]`.
- Rust `ref_int` (`src/qnir/src/interp.rs:1454-1459`) returns 0 on missing sid, masking the invalid ref (anchor was Q(0)); qnir-py strict read raised `KeyError: 0`.
- T63 added `Frame.saved_current` isolation in qnir/qnir-py, so dummy padding callees were unnecessary; they were also invalid (`arity=0, OP_RET(1,0)` refs undefined sid 0).

## Fix (`src/qnlangc/src/lower.rs`)

- `n_callees = ordered.len()` (real callables only); emitter `next_id` initialized to `n_callees` before emitting entry anchors.
- Removed non-emitting callable-name placeholder `next_id` bumps; callable names inserted as non-emitting refs (`n_callees`) for value resolution (e.g. `modal_as`), without bumping `next_id`.
- Removed T54 dummy padding callees (`max_callee_next`, padding loop, padding interior/direct entries, `em.next_id += padding`). Entry `next_id` remains `n_callees + emitted anchor sids` after callee emission restore.
- Key-9 carries only real callees `0..n_callees-1`. Entry value-defining instruction sids match `make_sids(entry, n_callees)` 1-to-1.
- `b_hat` unchanged (padding had no call sites; call targets/folded interiors unaffected).

## Tests

- `src/qnlangc/tests/t74_nested_call_bhat.rs`: removed `SKIP python parity (qnir-py limitation)` workaround; all 4 parity/boundary tests now strict. Three nested-call parity tests assert qnir-py `SUCCESS` and identical `B_hat`, `Work(E)`, `n`, `final P1` key lines as Rust qnir.
- Added `nonzero_entry_arg_nested_call_value_and_parity`: `Q(7) -> z; outer(z)` where `outer(p)` calls `inner(p+Q(1))` and returns `p+b` = 16; value asserted via `ARR_GET` trace `out=16` in both Rust and Python; strict Rust==Python parity.
- `cargo test --offline --test t74_nested_call_bhat -q` (`CARGO_INCREMENTAL=0`): 5 passed, 0 failed.

## Adjusted pins (padding-removal only; B_hat unchanged)

| File | Pin | Old | New | Reason |
|---|---:|---:|---:|---|
| `src/qnlangc/tests/calls.rs` | `multiarg` final P1 | `c977b21fc2352e8f827e67b2e82326926555b095efc81e17a27a7446da239759` | `617fd8306ea6474e7590c2c2d056cb99feb48741bdbb629350dea18d1809065b` | key-9 padding removed |
| `src/qnlangc/tests/calls.rs` | `callset` final P1 | `5a150ae50ece4ca831335379789431338167afec2fc7adaace4f14e02cfaf321` | `7d44700466e49d7e5c424a26d62779205d539852cb7b77eee8762d5669f5f086` | key-9 padding removed |
| `src/qnlangc/tests/calls.rs` | `calleefold` final P1 | `37f958dee9618bac60f6f0d13d4cb57c4cdbfee4bf5fd9d5e5227db1459cd9fb` | `2377207fc640b7d6e793adaa970f74b0a12cd007800626bea8f2e52de5834e98` | key-9 padding removed |
| `src/qnlangc/tests/calls.rs` | `nested` final P1 | `6413af47c088a82aece20be0f1126af5a259651739c4eb0a6608268a79e8346f` | `01f79f187708d352816e3988283ff8f5793580f8bdba270590255be245bff0d6` | key-9 padding removed |
| `src/qnlangc/tests/expose.rs` | exact certification CBOR len | `1228` | `856` | key-9 padding removed; B_hat/bytes-equality invariants preserved |
| `src/qnlangc/tests/stage1_lexer.rs` | array lexer driver final P1 | `fe91c35eeef6115be83f38803f8395c77ae9f5243f5a2376c7c7785302e00800` | `36043a6d62228286f3569061257929e8c982af63f5e0335d567c0b7668512f21` | key-9 padding removed; B_hat=6984 unchanged |
| `src/qnlangc/tests/stage1_parser.rs` | array lexer+parser driver final P1 | `174290e8ca40165144dc4ef7d89b5265bec1df07072aadbe7f229e3550867360` | `30d726c6ff09d8bc46e165938bb406ee3955ab9cc73108cf19899530988d904e` | key-9 padding removed; B_hat=15640 unchanged |

Confirmed unchanged: `src/qnlangc/tests/stage1_emit.rs` 283/291-byte envelope targets have 0 callees and remain unchanged.

## Verification

- `cargo test --offline --test t74_nested_call_bhat -q` (`CARGO_INCREMENTAL=0`): 5 passed, 0 failed.
- `cargo test --offline -q` (`CARGO_INCREMENTAL=0`) ×3 in `src/qnlangc/`: exit 0, all 3 runs passed (`ALL3OK`).
- `git diff --check`: clean.
