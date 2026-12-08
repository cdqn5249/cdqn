---
layout: page
title: QnIR T115 edge-argument binding parity
description: Bind BR/JMP edge arguments at block entry in Rust and Python with dense block-argument static ids, validated against arg_bnds; frozen corpus unchanged
nav_exclude: true
---

# QnIR T115 — `BR`/`JMP` block-entry edge-argument binding

- Date: 2026-12-08.
- Baseline: `808fd9c1a3f122e8167e2480c48fe89b5a41e64e` (`main == origin/main`, `git diff HEAD --stat` empty; T113 sealed).
- Scope (F19 strict): edit/create ONLY `src/qnir/src/{insn,interp,bhat,main}.rs`, `src/qnir-py/qnir_ref.py`, `src/qnir/tests/t115_edge_args_parity.rs`, `docs/qnir_semantics.md`, this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc*`, `docs/qnir_goldens.md`, `docs/qnlang.md`, `docs/dcc_profile.md`, `docs/logs/qnlang/*`, glossary, or `docs/index.md` edit. No commit or push.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `docs/qnir_semantics.md` §2.2–§2.6, `src/qnir/src/{insn,interp,bhat,calls,main}.rs`, `src/qnir-py/qnir_ref.py` (`arg_bnds`, `do_BR`, `do_JMP`, `make_sids`, P2 component 2).

## Finding

The wire grammar already decoded edge arguments (`insn.rs` `dec_edge`; Python `true_refs`/`false_refs`/`refs`), but both artifacts **discarded** them on transfer (`Transfer::To(tgt)` only set `pc`; `do_BR`/`do_JMP` returned only the target), `arg_bnds` bounds were dropped by the Rust decoder, and no static arity check existed. The block-argument environment of §2.2 component 2 was never populated.

## Change

1. **`src/qnir/src/insn.rs`** — new `validate_stream_edges(stream, n_blocks, allow_ext)`: one stream walk records each block's declared argument arity and re-reads every `BR`/`JMP` instruction span for its `(blk, arity, refs)` edges, then rejects an out-of-range target or `edge.arity != target.arg_bnds.len()` for `target > 0` or `arity > 0` (an argument-free edge into block 0 is the legacy `OP_CALL`-bound callee shape, keeping `K3` invariant). `dec_edge` retains the edge refs for this walker. The assembler's `SrcInsn::Br`/`Jmp` carry optional edge args.
2. **`src/qnir/src/interp.rs`** — `ExecBlock.arg_bnds` retains the full declared signature on the execution decode; `Exec::Br{t_args,f_args}`, `Exec::Jmp{args}`, `Transfer::To{target,args}`; `make_sids` reserves `k` dense ids for block `b > 0` with `k = arg_bnds.len()`, returns block-argument ids per block (block 0 keeps `0..argc-1` for callees and the existing entry numbering); new `bind_edge_args` reads every source value first, validates against the target `arg_bnds` (typed fatal), mints fresh instances, and sets `active_args`; P2 component 2 renders `active_args` as `[[sid, iid], …]` (empty on arity-0 transfers, reproducing the committed bytes). `Frame` saves/restores `active_args` across `OP_CALL`/`OP_RET`. The pre-existing `admission.unwrap_or(0)` flattening is fixed to propagate `None` (`docs/qnir_accounting.md` §3.4: `None` is a refusal, never a bound of 0), which restored Rust/Python admission parity.
3. **`src/qnir/src/main.rs`** — listing parse accepts an optional `args=(r1, r2)` edge suffix (absent = legacy arity 0); `eval_cbor` runs the entry-stream edge validation before execution and reports a failure as `REJECTION_BY_GATEWAY`.
4. **`src/qnir-py/qnir_ref.py`** — exact parity mirror: block arg sids, `bind_edge_args`, P2 component 2, frame save/restore, `validate_edges` at the `eval_cbor` gateway and at machine construction, and the trip-ceiling cause text aligned to Rust (`trip ceiling exceeded`).
5. **`docs/qnir_semantics.md`** — front matter `0.3.0-draft.8.5.2 -> 0.3.0-draft.8.5.3` with the T115 revision record.

Scope note: initial edits to `bootstrap.rs`/`bhat.rs` (mechanical struct-literal updates) were reverted; the final design leaves `Insn`/`Block` unchanged, so the diff touches only the allowed files. No `src/qnlangc*` byte is edited.

## New parity tests (`src/qnir/tests/t115_edge_args_parity.rs`, 5/5)

The crate is binary-only, so each test hand-builds a canonical §2.6 word stream plus a deterministic CBOR envelope and runs both artifacts through `--eval-cbor`, asserting identical key lines (outcome, cause, `B_hat`, `Work(E)`, `n`, final P1, trace root) and the declared values:

- `diamond_join_edge_argument_parity`: `BR` selects block 1/2, each `JMP`s to the join passing its value (`arity=1`); distinct branch values reach the join (distinct P1).
- `accumulator_chain_edge_arguments_parity`: `B0 -> B1(2 args) -> B2(2 args)`, `(10+3)+3 = 16`.
- `bounded_loop_with_back_edge_arguments_parity`: a back-edge `BR` passes `m` (arity 1) once under trip ceiling 1 and exits; a second traversal is the typed trip-ceiling rejection. The committed profiles declare `trip_ceiling = 1`, so a `trip(3)` loop is not reachable through the frozen registry; the test records this honestly.
- `edge_argument_bound_violation_is_typed_fatal`: 300 passed to `INT_POS <= 255` -> `EXPRESSION_TOO_COMPLEX` both.
- `edge_arity_mismatch_is_gateway_rejection`: edge supplies 1 argument to an argument-less block -> `REJECTION_BY_GATEWAY` both.

## Verification (real exit codes, elapsed times)

| Command | Result | Elapsed |
|---|---|---|
| `CARGO_INCREMENTAL=0 cargo test --offline --test t115_edge_args_parity` | 5/5 passed, EXIT=0 | 1.2 s |
| `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnir`, final gate) | **53/53**, EXIT=0 | 10 s |
| `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` | `result: PASS` 84/84, EXIT=0 | 0.7 s |
| Rust `qnir.exe docs/qnir_goldens.md` (normal) | 84/84 PASS, EXIT=0 | — |
| `--fixture K` / `C` / `B` / `F27` / `F6`, Rust and Python | all PASS, EXIT=0 each | — |

The corpus lineage is unchanged: `E = 5a438424...15da` (`n = 336`) and `scope = run` root `369ada2b...5866` in both artifacts. K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, and the F27/F6 verdicts reproduce against their committed declarations. Intermediate failures recorded: (a) the test's first stream omitted §2.6's trailing `ext` word (fixed in the test); (b) the self-loop case surfaced the `unwrap_or(0)` admission flattening (fixed in `interp.rs`); (c) the trip-ceiling `cause` text diverged (aligned in `qnir_ref.py`).

## Frozen artifacts (unchanged)

No golden, QnIR fixture, encoding byte, charge, or profile number changed. QnIR remains `[PENDING]`; the promotion criterion is unchanged and unmet.
