---
layout: default
title: T54 — OP_CALL multi-arg, return tail, value-id separation
nav_exclude: true
---

# T54 — `OP_CALL` / `OP_RET` / callee value-id fixes

**F19:** modified only `src/qnlangc/` (`src/lower.rs`, `tests/expose.rs`, `tests/calls.rs`) and `docs/logs/qnlang/`. `src/qnir*`, `src/qnlangc-stage1/`, and all read-only docs untouched.

## Read-only diagnosis (T53 repros, traced via Python + Rust)

1. **`OP_CALL` hard-coded `argc=1`** (`lower.rs:418–446` before fix): a 2-parameter pattern emitted one argument; the decoder reported `argc=1`.
2. **`OP_RET` hard-coded `[1, 0]`** (`lower.rs:1008` before fix): every callee returned its parameter 0, not the computed tail. Minimal repro `f(x)->x+1` returned `x`, not `x+1`.
3. **Flat value-id namespace**: QnIR starts entry ids at the callee-table length and each callee at its arity (`interp.rs:1196`, `859`). With one callee, callee internal ids collide with live entry ids: in `f(Q(97)) -> v; Q(arr_set)(a,Q(0),v)`, the callee's `ADD` at sid 2 overwrote the entry `ARR_NEW` at sid 2, so `ArrSet`'s receiver was an int → `EXPRESSION_TOO_COMPLEX`. This is the exact reason for repro (a).
4. **Scalar-only return protocol** (`interp.rs:1326–1327`, `do_OP_CALL`): the return value is `ref_int` then `mint(Value::int)`, so a container returned by a callee becomes integer 0 at the caller; `arr_get` on it traps. This is why an array-accumulator `Q(fold)` inside a callee failed even after (2) was fixed.

## Fixes in `src/qnlangc/src/lower.rs`

- `OP_CALL` now emits `cid, argc, argc × ref, retc, retc × bnd, ext` using **all** declared arguments (§8.2 layout); `retc` stays 1 and the declared bound stays `bnd(hi)`.
- `OP_RET` now emits the **actual tail ref** computed by callee lowering (`ret_ref = em.value(tail, None)`), not a hard-coded parameter.
- Callee/entry value-id separation: reserve unused callee-table slots (`padding = max_callee_next − real_callees + 1`) so every live entry id is strictly above every callee-internal id; bump the entry `next_id` by the same amount. Padding records are never called, add no charge, and are not counted in `LowerResult.callees` (so key-9 dedup assertions remain true).
- Charge accounting unchanged: `charge(OP_CALL)=6`, `charge(OP_RET)=6`, matching the committed QnIR golden profile (`bhat.rs:133`). Note `docs/qnir_calls.md:87` specifies `4+2·argc U`, which the committed engine does not implement; changing only the emitter would break Rust/Python B_hat parity, so the engine's flat 6 U is authoritative here.

## Tests (`src/qnlangc/tests/calls.rs`, 4 tests)

- 2-arg and 3-arg `Q(pattern)` calls: `B_hat=92`, Rust and Python `SUCCESS`, identical `final P1=c977b21f…`.
- `f(x)->x+1` result into `Q(arr_set)`: `B_hat=86`, both artifacts `SUCCESS`, identical `final P1=5a150ae5…`.
- Array-accumulator `Q(fold)` inside a callee (scalar tail, per the QnIR return protocol): `B_hat=150`, both artifacts `SUCCESS`, identical `final P1=37f958de…`.
- Explicit target check: `qir-enc-4` and `qir-enc-5` both admit pure calls with identical `B_hat`; no implicit target added.

`tests/expose.rs` byte pin updated from 856 to 1426 for `call_worked.qnl` (intentional: reserved callee slots change the envelope; certification determinism is preserved).

`cargo test --offline` in `src/qnlangc/`: **55 passed, 0 failed**, reproduced 3× with exit 0 (arrays 8, bootstrap 6, calls 4, expose 3, fold 3, lower 3, modules 6, split 4, stage1_lexer 3, worked 15).

## Git verification

`git diff --check` clean; HEAD before commit `d91fd625db034c37ba5e527d7a271c7cb33eb02b`.
