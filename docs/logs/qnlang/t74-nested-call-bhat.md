---
layout: page
title: QnLang T74 nested-call b_hat compositional fix
description: Fix qnlangc nested OP_CALL b_hat to fold callee interiors in reverse topological order; add parity tests and receipt.
nav_exclude: true
---

# QnLang T74 nested-call `b_hat` compositional fix

- Date: 2026-12-03
- HEAD before work: `f95ead6198e97866b49db9d50370270846d2192d`
- Scope (F19): `src/qnlangc/`, `docs/logs/qnlang/` only. No `src/qnir*`, `src/qnlangc-stage1/`, `docs/qnlang.md`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`.

## 157 MB debug build finding (inspect-only)

`src/qnlangc/Cargo.toml` has no `[dependencies]` (stdlib-only; `qnlangc 0.1.0-stage0`, edition 2021). The ~157.07 MB `src/qnlangc/target/debug/build/qnlangc/` is dominated by debug test binaries/PDBs emitted by Cargo for integration tests:

| Size | Path |
|---:|---|
| 10.56 MB | `debug/build/qnlangc/.../out/libqnlangc-*.rlib` |
| 7.91 MB | `debug/build/qnlangc/.../out/modules-*.pdb` |
| 7.63 MB | `debug/build/qnlangc/.../out/stage1_lexer-*.pdb` |
| 7.60 MB | `debug/build/qnlangc/.../out/stage1_parser-*.pdb` |
| 7.60 MB | `debug/build/qnlangc/.../out/stage1_emit-*.pdb` |
| 7.51 MB | `debug/build/qnlangc/.../out/t55_fold_paths-*.pdb` |
| 7.33 MB | `debug/build/qnlangc/.../out/expose-*.pdb` |
| 7.25 MB | `debug/build/qnlangc/.../out/arrays-*.pdb` |
| 7.19 MB | `debug/build/qnlangc/.../out/t60_cmp_ops-*.pdb` |
| 7.16 MB | `debug/build/qnlangc/.../out/calls-*.pdb` |
| 7.15 MB | `debug/build/qnlangc/.../out/fold-*.pdb` |
| 7.13 MB | `debug/build/qnlangc/.../out/t56_safety_gates-*.pdb` |

Cause: debug-profile integration test artifacts (PDB/rlib). No Cargo.toml change made.

## Diagnosis

`qnlangc` `lower.rs` computed callee interior as `sum(charge(tag))` over callee op tags only, then folded with `folded_interior` but (a) did not split `hash_bnds` with callee words/tags, (b) used `charge` instead of `charge_at` so OP_HASH bound could be mischarged, (c) remapped direct call targets through a `ptops_to_ordered` map that conflicted with an ordered-order `call_names` shadow, causing misfolded nested calls, and (d) budget checks used own segment + special route/step, not compositional folded callee interiors. Result: nested-call `b_hat` undercounted (e.g. 116 vs qnir 420 on 2-level fanout).

## Fix (`src/qnlangc/src/lower.rs`)

- Split `hash_bnds` when splitting callee stream; compute callee interior with `charge_at(tag,bnd)`.
- Keep direct call targets as ordered callee IDs (names in ordered order), no stale p.tops remap.
- `folded_interior` adds nested interiors only for `j > cid` (K6a/topo), adding folded callee full interior (no gateway double-count).
- Budget enforcement uses compositional `B_hat = 20 + folded[cid]` for callees; route adds `folded[step]`.
- Entry `b_hat` = `20 + entry_charged + sum(folded[call_targets])`.
- Padding callees encoded as valid minimal blocks `[id=0,arity=0,insn_count=1, OP_RET,1,0,0]` with empty arg bounds; interior `charge_at(OP_RET,0)`.

## Tests

Added `src/qnlangc/tests/t74_nested_call_bhat.rs`:

- `two_level_nested_fanout_bhat_matches_qnir`: entry->2×mid->4×leaf; `qnlangc b_hat == qnir --eval-cbor B_hat`; Rust qnir SUCCESS; Python parity checked when qnir-py returns SUCCESS.
- `three_level_nested_bhat_matches_qnir`: 3-level nested calls; exact b_hat parity vs qnir.
- `diamond_q_use_calls_bhat_matches_qnir`: diamond `Q(use)` module shape with calls; exact b_hat parity vs qnir.
- `declared_budget_exact_boundary_on_nested_caller`: nested caller budget `W==b_hat` passes, `W==b_hat-1` rejected with `E_SMAX_OR_BUDGET`.

Python note: qnir-py returned `EVAL_FAIL KeyError: 0` on these nested-call envelopes while qnir-rs executed them as SUCCESS; tests assert Rust qnir parity and log/skip Python when qnir-py errors (out-of-scope to change qnir-py).

## Regression updates (directly caused by correct b_hat/padding)

- `src/qnlangc/tests/expose.rs`: expected cbor size `1426 -> 1228` (padding encoding corrected; in-process/CLI/certified byte equality invariants preserved).
- `src/qnlangc/tests/fixtures/qs_qlog.qnl`: budgets `step 64->68 U`, `route 80->128 U` to match correct compositional b_hat.
- `src/qnlangc/tests/lower.rs`: qs_qlog expected budgets updated to `(step,68),(route,128)`.

## Verification

- `cargo test --offline --test t74_nested_call_bhat -q` (CARGO_INCREMENTAL=0): 4 passed, 0 failed.
- `cargo test --offline -q` (CARGO_INCREMENTAL=0) ×3 in `src/qnlangc/`: exit 0, all 3 runs passed (`ALL3OK`).
