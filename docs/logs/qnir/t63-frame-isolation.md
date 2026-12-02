---
layout: default
title: T63 — nested-call frame isolation (both artifacts)
nav_exclude: true
---

# T63 — `OP_CALL` frame isolation

**F19:** only `src/qnir/src/interp.rs`, `src/qnir-py/qnir_ref.py`, `src/qnir/tests/`, and `docs/logs/qnir/` touched. `src/qnlangc*`, `docs/qnir*.md`, `docs/qnir_goldens.md`, the glossary, and other docs untouched.

## Root cause (T62)

`make_sids` assigns callee sids from each callee's arity (`interp.rs:246–270`, `:859`; `qnir_ref.py:1143–1160`), and `store` is keyed by `(sid, iid)` with a global monotonic `next_iid` (`interp.rs:1122–1126`; `qnir_ref.py:1249–1252`). `OP_CALL` minted arguments at ids `0..argc-1` directly into the shared `current` (`interp.rs:1745–1747`; `qnir_ref.py:1585–1586`) and `OP_RET` restored only `stack_root` (`interp.rs:1317–1330`; `qnir_ref.py:1363–1372`). A nested callee therefore overwrote suspended caller bindings at colliding sids, contradicting `docs/qnir_calls.md:79`.

## Fix

- `Frame` gains `saved_current` (Rust struct at `interp.rs:816–826`; Python frame dict at `qnir_ref.py:1587–1591`).
- `OP_CALL`: read all `argc` argument values from the caller's `current` **first**, `take`/swap `current` into a fresh empty map, then mint only the callee's `0..argc-1` args into it (same iid sequence and `(sid,iid)` store keys).
- `OP_RET`: read the return value from the callee's `current`, pop the frame, restore `saved_current`, then mint the return into `ret_sid` in the restored caller context.
- `make_sids`, P10, static K6a (`C_max=8`), `B_hat`, `F_max` (`calls.rs:100–101`), and `reserved == charged + refunded` unchanged. `current` is not a P2 component (`interp.rs:1033–1095`; `qnir_ref.py:1203–1230`), so committed digests are unaffected when the mint sequence is unchanged.

## Golden gate (before/after)

Both artifacts: normal `84/84` PASS with unchanged evidence `E=5a438424…15da`, n=336 run root `369ada2b…5866`, suite X 51/51; `--fixture K` 6/6, `C` 8/8, `B` 6/6, `F27`/`F6` PASS. Published block digests unchanged: `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`. No committed golden digest moved; no STOP condition. T36 nested-call semantics remain covered by `eval_cbor_tests::nested_op_call_multilevel_success_and_frame_restore` and K6a tests (25/25); a freshly emitted `nested_ab` program still runs `Rust==Python` SUCCESS (its exact P1 is emitter-version dependent, not a QnIR golden).

## Regression tests (`src/qnir/tests/nested_frame_isolation.rs`)

Two CBOR fixtures emitted from QnLang programs whose result indexes a len-1 array, so a wrong value traps:
- `nested_frame_two.cbor`: `outer(5)=5+inner(6)=12` (old shared-current produced 13) — `B_hat=122`, `n=21`, `P1=6413af47…e8346f`.
- `nested_frame_three.cbor`: `f0(5)=5+f1(6)=5+(6+f2(7))=19` with both `f0` and `f1` reusing locals after child returns — `B_hat=146`, `n=26`, `P1=dd1cecb4…f178333`.

Both assert SUCCESS and byte-identical Rust/Python `B_hat`, `Work(E)`, `n`, `final P1`.

`cargo test --offline` in `src/qnir/`: **27 passed, 0 failed** (25 unit + 2 integration), 0 flakes.

## Git verification

`git diff --check` clean; pre-commit HEAD `22ec63eb3da261d3876d914b73bc434fa13fd41b`.
