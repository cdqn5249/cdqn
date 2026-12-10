---
layout: page
title: QnLang T139 Q(loop) multi-block BR/JMP lowering under trip_ceiling > 1
description: Thread trip_ceiling into Emitter, lower Q(loop) to reducible single-header BR/JMP loops under dcc_loop_1, make max-path B_hat trip-aware, and reject trip(K) above the profile ceiling at Gate 14
nav_exclude: true
---

# T139 — `Q(loop)` multi-block `BR`/`JMP` lowering under `trip_ceiling > 1`

- Date: 2026-12-10.
- Baseline: `75df33b0a9e50bf5aa8069e6984bfbc9fd148902` (`main == origin/main`, clean; T138 sealed).
- Scope (F19 QnLang-only): `src/qnlangc/src/lower.rs`, `src/qnlangc/src/gates.rs`, new `src/qnlangc/tests/loop_lowering.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc-stage1/*` (disk-only LF normalization during the final gate, restored afterwards; Stage-1 status empty), `src/qnir*`, `docs/dcc_profile.md`, `docs/qnir*`, runbook. `Q(fold)` untouched (T140).
- Pre-read (incl. §2 lineage lookup): T138 receipt + preflight notes (Loop/Fold/BlockOut sites, Gate 14, target handling); runbook §§2–5; `docs/dcc_profile.md` draft.4 (§3/§4).

## Change

- `Emitter` gains `trip_ceiling` (resolved `dcc_prof.trip_ceiling`). `NodeKind::Loop` branches on `trip_ceiling > 1 && trip >= 1`; every trip-1 profile (and trip(0)) keeps the legacy unrolled path bit-for-bit.
- BR/JMP loop shape (reducible single header): preheader emits `counter=CONST 0` and `CMP(counter, trip)`; a `BR` carries `(counter, loop-carried body binds)` into the loop block and `(c0, carried_init)` into an arity-`(tail?1:0)+carried` join. The loop block rebinds carried names to its arg sids, emits the body once (binds persist as last-iteration refs, exactly as unrolled), then `ADD(counter,1)` + `CMP` + `BR` back-edge/exit carrying `(next_counter, carried_now)` / `(tail, carried_now)`. Join args are remapped back into `refs` (pre-loop `refs` restored first). Forward join target words patch via `note_target_word`; the backward edge flushes the loop block before `place_target`.
- `max_path_charge` rewritten as a trip-aware DP over `(block, remaining_trips)` mirroring QnIR `bhat.rs`: back-edges are dominator edges (target dominates source) of the emitted block graph; traversing one decrements that site's budget, refused at zero. Acyclic graphs (all trip-1 programs) have no back-edges and reduce to the pre-T139 max-over-paths sum bit-for-bit. An in-progress guard returns `None` for cycles without a budget decrement (irreducible remnants, already Gate-14-rejected upstream).
- Gate 14 (`gates.rs`): when `trip_ceiling > 1`, a declared `trip(K) > trip_ceiling` is rejected with `E_SMAX_OR_BUDGET` ("trip(K) above profile trip_ceiling"). Trip-1 profiles unchanged (no back-edge exists to bound).

## Tests (`src/qnlangc/tests/loop_lowering.rs`, 4 tests)

- `loop_trip3_and_trip8_multiblock_parity`: trip(3) and trip(8) under `Q(dcc) dcc_loop_1;` emit `blocks > 1` and execute Rust==Python parity with lower `B_hat` matching QnIR, under **both** `--target qir-enc-5` and `--target qir-enc-4` (enc_max is a ceiling).
- `loop_in_callee_multiblock_parity`: loop inside a callee pattern; multi-block callee interior + parity under both targets.
- `loop_trip9_rejected_at_gate14_no_envelope`: trip(9) > ceiling 8 rejected at Gate 14; CLI `--emit-qir` exits non-zero and writes **no** `.cbor`.
- `loop_edge_cases_match_unrolled_semantics`: trip(0) rejected by the pre-existing zero-trip `E_UNBOUNDED_CONTROL` check (unchanged); trip(1) takes the BR path and executes once; scalar accumulation through a loop-carried rebind; container accumulation gates verdict identical under `dcc_loop_1` (BR) and `d` (unrolled) — the pre-existing single `E_AFFINE_MISSING_DROP` on the outer container (loop-carried affine modeling unchanged by T139).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| FAILURE | targeted `--test loop_lowering` try 1 | compile `E0716` (borrow in new test) | 101 | — |
| FAILURE | targeted try 2 | 3 failures: trip(0) test shape (`E_UNBOUNDED_CONTROL`), callee SSA collision (test binds `acc` twice), entry envelope `E_WIRE_MISMATCH unknown opcode tag` (join-edge patch offset `jat+4+arity` off by one) | 101 | — |
| FAILURE | targeted try 3 | decode still failed; stream inspection showed counter `ADD` carried a spurious extra rtag word (`bnd()` already includes it) | 101 | — |
| SUCCESS | targeted try 4 (after join-offset `jat+5+arity` fix + test-shape fixes) | **4/4** | 0 | 7.22 s |
| SUCCESS | targeted re-run after dominator dead-var cleanup + in-progress guard | **4/4** | 0 | 0.87 s (test time) |
| SUCCESS | disk LF normalization (diff-empty) + final gate: full `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc` (750 s cap), once | **141/141** (137 + 4 new) | 0 | 483.67 s |
| SUCCESS | restore CRLF checkout form; `git status -- src/qnlangc-stage1` empty; `git diff --check` | EXIT=0; only scoped files | 0 | not timed |

Each failure was diagnosed from an exact trace/word stream before the next try (no blind thrashing). All processes awaited; exit codes captured unmasked.

## Frozen artifacts

Stage-1 `.qnl` contents and pins untouched (final Stage-1 git status empty, CRLF checkout form restored). `src/qnlangc` **141/141** full suite. QnIR files untouched in T139, so T137 digests stand (`E = 5a438424…15da`, trace `369ada2b…5866`, K/C/B/F27/F6; `src/qnir` 76/76, Python 84/84). QnIR `[PENDING]`, QnLang `[PENDING]`. Sealed by the T139 commit recorded in `git log` (no self-hash amend). T140 (`Q(fold)` multi-block lowering) is next.
