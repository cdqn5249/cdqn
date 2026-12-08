---
layout: page
title: QnIR T118 multi-block callee decoding parity
description: Decode key-9 callee streams to end (Rust and Python), measure bhat and dense sids over every callee block, and execute BR/JMP with edge arguments across callee blocks
nav_exclude: true
---

# QnIR T118 — multi-block callee decoding parity

- Date: 2026-12-08.
- Baseline: `ad1e971c25a2a17abf9b1fe1d803be361dc6629c` (`main == origin/main`, `git diff HEAD --stat` empty; T117 sealed).
- Scope (F19 QnIR-only): `src/qnir/`, `src/qnir-py/`, this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, glossary, `docs/index.md`, or `docs/dcc_profile.md` edit. No commit or push.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `src/qnir/src/{insn,interp,main,calls,bhat}.rs`, `src/qnir-py/qnir_ref.py`, `docs/logs/qnir/index.md`.

## Finding

A key-9 callee block stream is the same self-delimiting grammar as the entry stream (`id, arity, arg_bnds, cnt, insns` repeated) and the Rust execution decoder already loops to end (`src/qnir/src/interp.rs:281`), but every callee *scan* hardcoded one block:

- `src/qnir/src/interp.rs:984` `insn::decode_stream_gated(b, 1, true)?` (bhat/measurement in `Machine::new`);
- `src/qnir/src/main.rs:2087` (`intent_has_emit` scan) and `:2163` (`calls::call_targets(b, 1, true)` depth scan);
- `src/qnir-py/qnir_ref.py:1194` (`Machine.__init__`), `:3683` (`intent_has_emit`), `:3743` (call depth scan), all `decode_stream(rec[3], 1, True)`.

`decode_stream_gated` (`insn.rs`) errors `trailing partial instruction` at its n-block limit, and Python `decode_stream` raises `Malformed(S_PARTIAL)`; both refuse a multi-block callee. This is a call-site assumption, not an encoding bug and not a T115 regression: `make_sids` already reserves block-argument ids for every callee block at position `> 0` in both artifacts.

## Change

- `src/qnir/src/insn.rs`: factored `dec_one_block` out of `decode_stream_gated` and added `pub fn decode_stream_to_end(stream, allow_ext)` looping while words remain.
- `src/qnir/src/interp.rs:984`: callee measurement decodes to end.
- `src/qnir/src/main.rs:2087`: emit scan decodes to end; `:2163`: depth scan uses the new `calls::call_targets_all`.
- `src/qnir/src/calls.rs`: `call_targets` refactored onto `call_targets_inner(stream, Option<n_blocks>, allow_ext)`; new `call_targets_all(stream, allow_ext)` walks a callee stream to end.
- `src/qnir-py/qnir_ref.py`: `decode_stream(..., n_blocks=None, ...)` decodes a self-delimiting stream to end (documented); the three callee sites pass `None`.
- Bug exposed by the new test and fixed: Python's run loop computed `last` from the **entry** block list while executing a callee block (`self.blocks[blk]`), which panics with `IndexError` when a callee block id exceeds the entry stream's block count; it now indexes the current frame's `blocks`.

No wire encoding, opcode, charge, bound, or golden byte changes.

## Verification (real exit codes, elapsed times)

| Command | Result | Elapsed |
|---|---|---|
| `CARGO_INCREMENTAL=0 cargo test --offline --test t118_multiblock_callee_parity` | 2/2 passed, EXIT=0 | 0.7 s |
| `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnir`, final gate) | **55/55**, EXIT=0 | 11.9 s (< 90 s) |
| `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` | `result: PASS` 84/84, EXIT=0, `E = 5a438424...15da`, run root `369ada2b...5866` | 0.7 s |
| Rust `qnir.exe docs/qnir_goldens.md` (normal) | 84/84 PASS, EXIT=0, same `E` and root | — |
| `--fixture K/C/B/F27/F6`, Rust and Python | all PASS, EXIT=0 each | — |
| `git diff --check` | EXIT=0 | — |

New parity tests (`src/qnir/tests/t118_multiblock_callee_parity.rs`, hand-built canonical §2.6 words + CBOR since `src/qnir` is binary-only):

- **Diamond callee with edge arguments.** Callee `B0(a): CMP(a,0); BR GT -> B1(a) | B2(a)`, `B1/B2(a): ADD(a,a); JMP B3(sum)`, `B3(r): RET r`. Rust and Python agree on every key line (outcome, cause, `B_hat`, `Work(E)`, `n`, final P1, trace root); arg 5 executes `B1` and returns 10 (doubled 20), arg 0 executes `B2` and returns 0 (doubled 0), with distinct final P1.
- **Callee edge bound violation.** 300 transferred to an `INT_POS <= 255` block argument is the typed fatal `EXPRESSION_TOO_COMPLEX` in both artifacts.

Intermediate failure, honestly recorded: the first T118 test run failed only on the Python side with `IndexError` at the run loop's `last` computation (entry block list indexed by a callee block id); fixed in `qnir_ref.py`, and the second run passed 2/2 (within the 2-try gate).

## Frozen artifacts (unchanged)

84/84 corpus, `E = 5a438424...15da`, trace root `369ada2b...5866`, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, F27/F6 verdicts. QnIR remains `[PENDING]`.
