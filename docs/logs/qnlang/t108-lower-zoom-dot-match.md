---
layout: page
title: QnLang T108 local lowering fixes (zoom, metric_dot, match equality fold)
description: Fix the dead frozen_zoom matcher and lower ZOOM within the frozen non-negative-mantissa contract, contract tuple Q(metric_dot) element-wise, and fold Q(match) CMP to 1-cmp^2; assert real execution values.
nav_exclude: true
---

# QnLang T108 — local lowering fixes: `zoom`, `Q(metric_dot)`, `Q(match)`

- Date: 2026-12-07
- HEAD before work: `284a1f07743a0592df6e7196528148a633897668` (`main == origin/main`, `git diff HEAD --stat` empty; verified).
- Scope (F19 strict): `src/qnlangc/src/lower.rs`; `src/qnlangc/tests/{t60_cmp_ops,bootstrap,fold}.rs` (assertions/pins + falsifiable tests); this receipt; `docs/logs/qnlang/index.md`; `docs/logs/CONTEXT_BOOT.md`. NO `src/qnlangc/src/{ast,parser,modules,dcc,exposer,qtype,gates}.rs`, NO `src/qnlangc-stage1/` content, NO `src/qnir*`, NO `docs/*.md` outside the logs. Single-block emission preserved (`blocks: 1`). No commit, no push.

## Findings

- **Dead `frozen_zoom` matcher (discovered here).** `normalize` matched `NodeKind::Call { name: "zoom" }`, but the parser represents `zoom(al, z_min)` as the generic call node `call(zoom, al, z_min)`. The arm never matched, so `frozen_zoom` was always empty and `zoom(...)` ignored **both** the mantissa and `z_min` (always `(0, 0)`).
- **Frozen ZOOM value contract.** `src/qnir/src/value.rs:181–186` decodes a `ZOOM` only when its mantissa is `Value::Int { neg: false }`; a negative mantissa is `E_WIRE_MISMATCH` ("zoom pair components must be integers"), although `docs/qnir_semantics.md` §2.6 admits `INT_NEG` mantissa encodings.

## Change (`src/qnlangc/src/lower.rs`)

1. **`zoom(al, z_min)`.**
   - `normalize` matches both `call(zoom, al, z_min)` and direct `zoom(al, z_min)`, resolves `al` through `Q(k)`/`-Q(k)`, `scale_leaf`/`align` identities, and uniquely bound constant identifiers (names bound more than once are never guessed), then stores `N(q, -z_min)` (`q = 2^k · odd` -> `(odd, -z_min + k)`; canonical zero `(0, 0)`).
   - `emit_zoom` lowers within the frozen contract: `m == 0` keeps the prior `ZOOM(0, z)` shape; `z == 0` is emitted as a plain integer (`INT_POS`/`INT_NEG`); `m > 0, z != 0` as `ZOOM(m, z)`; `m < 0, z != 0` fails closed with `E_LOWERING_AMBIGUOUS` instead of emitting an undecodable envelope.
2. **`Q(metric_dot)`.** Scalar operands keep the exact `OP_MUL(a, b)` bytes. When both operands resolve to `QType::Tuple` of equal arity `n >= 1`, the metric contracts element-wise as `FIELD` + `MUL` + `ADD` (bounds from the field `QType::bound_hi`).
3. **`Q(match)`.** `OP_CMP` (`-1/0/1`) is folded to `{0,1}` as `1 - cmp*cmp` before each arm is weighted and summed.

## Test updates (real value assertions)

- `tests/t60_cmp_ops.rs`: the zoom cases were re-derived against `N` (the old `zoom_int_{lt,eq,gt}` expectations encoded the `m=0` bug); added `zoom(-Q(3), Q(0)) == -Q(3)` and `zoom(Q(6), z_min) == Q(6)` (both were `+1`/`-1` before), plus a fail-closed assertion for `zoom(-Q(3), Q(1))` (`E_LOWERING_AMBIGUOUS`).
- `tests/bootstrap.rs`: the previously discarded `cases` table is now asserted against the executed `Q(match)` value in both artifacts (`11` for arm 0, not `-3`; `7` for `One(7)`; `3` for `Pair(1,2)`), with Rust==Python scalar parity. `boot_loop` `b_hat` re-pinned `222 -> 294` (the fold adds `MUL, CONST 1, SUB` per arm).
- `tests/fold.rs`: new execution test for tuple `Q(metric_dot)` asserting exact `23` for `(2,3)·(4,5)` and exact `0` for `(0,1)·(1,0)` (previously `OP_MUL` on tuples was a typed fatal). Qchem fixture re-pinned: `d8b59865b7481f81 / 1975 B / b_hat 156` -> **`a8edfcfce33945af / 2231 B / b_hat 180`**.

## Verification (all waited to completion; real exit codes)

| Command | Result | Elapsed |
|---|---|---|
| `CARGO_INCREMENTAL=0 cargo test --offline -q --test t60_cmp_ops` | 3/3 passed, EXIT=0 | 11.2 s |
| `CARGO_INCREMENTAL=0 cargo test --offline -q --test fold` | 4/4 passed, EXIT=0 | 1.2 s |
| `CARGO_INCREMENTAL=0 cargo test --offline -q --test worked` | 16/16 passed, EXIT=0 | 1.4 s |
| `CARGO_INCREMENTAL=0 cargo test --offline -q --test bootstrap` | 9/9 passed, EXIT=0 | 5.8 s |
| `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnlangc`, final gate 1x) | **110/110**, EXIT=0 | **378.8 s** |
| `src/qnir` `CARGO_INCREMENTAL=0 cargo test --offline -q` (read-only) | 48/48, EXIT=0 | 2.5 s |
| `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (read-only) | 84/84 PASS, EXIT=0 | ~0.6 s |
| `git diff --check` | EXIT=0 | — |

Intermediate failures, honestly recorded: (a) the first zoom run still produced `m=0` because the matcher was dead (fixed to the real AST shape); (b) the second zoom run exposed the `value.rs:181–186` non-negative-mantissa constraint, resolved by the re-issued contract above; (c) the first `bootstrap` run had `Q(match) empty_bare = -11` because `emit_bool_sub_const(sq, 1)` computes `sq - 1`; replaced with an explicit `SUB(CONST 1, sq)` (`1 - cmp²`), after which `11` was reproduced; (d) the `boot_loop` `b_hat` pin was re-measured.

Working-tree line endings: the pins are over working-tree bytes; `lexer.qnl`/`parser.qnl` were restored to their pinned LF state (working-tree only, `git diff --quiet` on content). `types.qnl` keeps its CRLF-pinned bytes; `git status` may show an autocrlf stat-cache `M` with no content diff.

## Frozen artifacts (unchanged)

`E = 5a438424...15da`, trace root `369ada2b...5866`, `84/84` corpus, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, F27/F6 blocks. No `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, glossary, or `docs/index.md` edit.

## Remaining nuance (honest; not T108)

- `Q(match)` still eagerly evaluates every arm body; heterogeneous `Q(variant)` payload arms can spuriously reject on untaken arms. `BR`/`JMP` multi-block dispatch is the separate structural task.
- Gate 14 still applies `S_max` (a DP state count) to `![budget(W U)]` and still uses the Cartesian trip product.
- `f_max` still bounds declared callee `argc`, not live frame values.
- The QnIR `ZOOM` decoder's non-negative-mantissa restriction (`value.rs:181–186`) is an implementation/contract gap against §2.6, untouched under F19.
