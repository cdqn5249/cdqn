---
layout: page
title: QnLang T117 multi-block CFG lowering and lazy Q(match) BR/JMP dispatch
description: Multi-block block builder with T115-exact static value ids, block-aware B_hat, and lazy Q(match) dispatch replacing the eager 1-cmp2 arm sum; heterogeneous Q(variant) tests
nav_exclude: true
---

# T117 — Multi-block CFG lowering and lazy `Q(match)` `BR`/`JMP` dispatch

- Date: 2026-12-08.
- Baseline: `c12b1a8e34c8690d5d41baa3d53f02a0ed0d5b1b` (`main == origin/main`, `git diff HEAD --stat` empty; T116 sealed).
- Scope (F19 strict): edit/create ONLY `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/bootstrap.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnir*`, `src/qnir-py/`, `src/qnlangc-stage1/` content, `src/qnlangc/src/{ast,parser,modules,dcc,exposer,qtype,gates}.rs`, or other `docs/*.md` edit. No commit or push.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `lower.rs`, `tests/{bootstrap,lower}.rs`, and the read-only QnIR wire reference `src/qnir/src/{insn,interp,bhat}.rs` (T115 edge-arg binding, `make_sids`, block-graph `B_hat`).

## Change (`src/qnlangc/src/lower.rs`)

1. **Multi-block builder.** `Emitter` now owns a block list (`BlockOut`: declared `arg_bnds`, reserved argument sids, instruction words/tags/hash bounds, BR/JMP successors). Instructions still append to the current buffers and are flushed when a new block begins, so each block's instructions are contiguous in stream order. Block ids are stream positions, dense from 0. `begin_block` reserves one dense static id per argument for every block at position `> 0` before its instructions (block 0 keeps the T115 shape: `0..argc-1` for callees, `n_callees..` for the entry). Forward branch targets are logical handles patched into the instruction words once their block exists.
2. **Exact §2.6 block stream.** `block_stream()` emits `id, arity, arg_bnds, insn count, insns` per block; a single arity-0 block is byte-identical to the pre-T117 `[0, 0, count, insns...]` framing, and envelope key 5 now carries the real block count. Terminators are emitted with `push` (no static id), matching QnIR's `make_sids`, which assigns ids only to value-defining instructions.
3. **Block-aware `B_hat`.** `max_path_charge` is the max over branch paths to a HALT/RET terminal with a cycle guard, matching `src/qnir/src/bhat.rs`; it replaces the straight-line sum for the entry stream and for each callee interior (`[max path] − ret charge` for the segment value). `Q(load)` stays single-block and its fallback edge is deliberately not a `B_hat` edge (unchanged semantics).
4. **Lazy `Q(match)`.** `FIELD(scrut, 0)` then one check block per non-final arm (`CONST decl_idx`, `CMP`, `BR cc=EQ`), the last arm reached by `JMP` (exhaustive by declaration). Each arm is lowered exclusively in its own block and jumps to a join block whose single block argument (`arg_bnds` derived from the match's declared result type) is the match result. A halting arm terminates its block and emits no join jump. Nested matches and matches inside callees are supported by construction (a callee is emitted as its own block list).

`LowerResult` gains `callee_blocks: Vec<usize>` (the emitted block count of each key-9 callee stream).

## Test updates (`src/qnlangc/tests/bootstrap.rs`)

- `boot_loop_lowers_variant_match_and_trip`: `b_hat` re-pinned `294 -> 186` (the eager `MUL/CONST 1/SUB` fold per arm is replaced by `BR`/`JMP` blocks and the max-path bound).
- New `qmatch_lazy_arms_heterogeneous_variant_rust_python_parity`: `Msg { Empty, One(x), Pair(a, b) }` with full arms `Empty -> Q(11); One -> v.1; Pair -> v.1.0 + v.1.1;` for every constructor; asserts exact executed values (11, 7, 3) with Rust==Python key-line and P1 parity under `qir-enc-4` and `qir-enc-5`. Under the eager fold these cases could not all execute (an untaken `FIELD` on a scalar was a typed fatal).
- New `qmatch_nested_and_inside_callee_rust_python_parity`: a nested `Q(match)` (`Box { E, V(m : Msg) }`) executes to exactly 7 in both artifacts; a `Q(match)` inside a `Q(pattern)` callee lowers successfully and the callee stream is multi-block (`callee_blocks > 1`).

## Recorded limitation

A multi-block **callee** stream is a valid §2.6 artifact but cannot yet be executed by the frozen reference artifacts, which decode callee streams as exactly one block (`src/qnir/src/interp.rs:984` `decode_stream_gated(b, 1, true)`; `src/qnir-py/qnir_ref.py` callee decode `decode_stream(rec[3], 1, True)`). Lifting it is a QnIR change, outside this task's F19 scope; the callee case is therefore verified at the lowering level and recorded for a future QnIR task. Single-block callees (every other test) are unchanged.

## Verification (real exit codes, elapsed times)

| Command | Result | Elapsed |
|---|---|---|
| `CARGO_INCREMENTAL=0 cargo test --offline --test bootstrap` | 11/11 passed, EXIT=0 | 6.2 s |
| `CARGO_INCREMENTAL=0 cargo test --offline --test lower` | 3/3 passed, EXIT=0 | 0.7 s |
| `CARGO_INCREMENTAL=0 cargo test --offline --test dcc_profile` | 15/15 passed, EXIT=0 | 1.6 s |
| `git diff --check` | EXIT=0 | — |
| Final `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnlangc`, once) | **118/118**, EXIT=0 | **388.7 s** (< 600 s) |
| Read-only `src/qnir` `CARGO_INCREMENTAL=0 cargo test --offline -q` | 53/53, EXIT=0 | 3.1 s |
| `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` | 84/84 PASS, EXIT=0 | 0.6 s |

Intermediate failures, honestly recorded: (a) the block-aware charge initially treated only `OP_RET` as a terminal, missing `OP_HALT` (fixed); (b) terminators emitted through `emit` consumed static ids that QnIR's `make_sids` never assigns, shifting every later ref (fixed by `push`); (c) the qnlangc tests preferred a stale `src/qnir/target/release/qnir.exe` from 12/06 (pre-T115); rebuilt release from current sources, no source change; (d) `LowerResult.words` initially counted block-header words (arrays pins 145/31), restored to instruction words only. The Stage-1 working-tree line-ending pins (`lexer.qnl`/`parser.qnl` LF) were restored before the final gate, with no tracked-content change (`git diff --quiet` = 0); `git status` shows only their autocrlf stat-cache entries.

## Frozen artifacts (unchanged)

84/84 corpus, `E = 5a438424...15da`, trace root `369ada2b...5866`, K/C/B/F27/F6 verdicts. QnIR `[PENDING]`, QnLang `[PENDING]`.
