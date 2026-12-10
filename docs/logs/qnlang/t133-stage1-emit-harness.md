---
layout: page
title: QnLang T133 stage1_emit harness parallelization and de-duplication
description: In-process reference lowering, single enc-4 target check, and per-variant parallel tests in stage1_emit.rs with zero assertion loss; emit suite 329s to 127s
nav_exclude: true
---

# T133 — `stage1_emit.rs` harness parallelization & de-duplication

- Date: 2026-12-10.
- Baseline: `9aa74f19f526e780004d59de36e2a7c2dc5616c4` (`main == origin/main`, clean; T132 sealed).
- Scope (F19 QnLang-only): `src/qnlangc/tests/stage1_emit.rs` only, plus this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc/src/*`, no Stage-1 `.qnl` content change (disk-only LF normalization during testing, restored to CRLF checkout form afterwards; Stage-1 status empty, content diff empty), no QnIR files. No commit or push.
- Pre-read: `stage1_emit.rs` complete (359 lines), `src/qnlangc/src/lib.rs` (public `parser`/`lower`/`modules` API), log index + context boot.

## Refactor (zero assertion loss)

All three redundancies removed, every check preserved verbatim:

1. **`reference_cbor` in-process.** The external debug `qnlangc.exe --emit-qir` subprocess (5 spawns, debug binary) is replaced by direct library calls — `parser::parse_source` + `lower::lower_with_target(.., "qir-enc-5")`, the same entry point the CLI dispatches to. The exact envelope-length asserts (`283`/`291`) and the byte-for-byte `emitted == reference` comparison are unchanged.
2. **Enc-4 check once.** The identical `qir-enc-4 -> E_TARGET_MISMATCH` lower (a full second lowering per variant) now runs in its own `enc4_target_mismatch_rejected_once` test on the zero variant's driver, instead of 5× inside the variant loop.
3. **Per-variant tests.** The sequential `VARIANTS` loop became five `#[test]` functions (`round_trip_zero/one/seven/nine/forty_two`) sharing `run_variant(&Variant)` + `setup_driver(tag, fixture)`, each with a strictly unique temp directory (`qnlangc-stage1-emit-{pid}-rt-{fixture-stem}`) — safe under parallel test threads, no temp collisions. All per-variant asserts intact: gates clean, `ok5.ok`, `B_hat <= 25000`, Rust `SUCCESS` + 5 key lines, Python key/trace parity, 37 chunks, byte-identical reference, emitted re-execution `Work(E)=36 U, n=4` in both artifacts, plus the untouched `PIN_*` digest test and CBOR-mask probe test.

Result: `stage1_emit` binary 3 tests → **8 tests**, wall time **329.34 s → 127.00 s** targeted (full-run binary time 135.95 s); full `src/qnlangc` suite **474–658 s → 289.33 s**.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Part 1 T132 seal to `9aa74f1` (commit/push/fetch/reset, clean) | new HEAD `9aa74f1…` | 0 | not timed |
| SUCCESS | read-only preflight (`stage1_emit.rs` complete, `lib.rs` API) | complete | 0 | not timed |
| SUCCESS | disk-only LF normalization (diff-empty) + refactor edits | `stage1_emit.rs` +109/−87 | 0 | not timed |
| SUCCESS | targeted `CARGO_INCREMENTAL=0 cargo test --offline -q --test stage1_emit` (540 s cap) | **8/8** (was 3/3 in 329.34 s at T128) | 0 | 128.57 s |
| SUCCESS | final gate: full `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc` (750 s cap), once | **129/129** (124 + 5: emit binary 3→8 tests) | 0 | 289.33 s |
| SUCCESS | restore CRLF disk form; `git status -- src/qnlangc-stage1` empty; `git diff --check` / F19 scope | EXIT=0; only `stage1_emit.rs` + docs | 0 | not timed |

No `FAILURE` events; no `UNDECIDABLE` events. All processes awaited.

## Frozen artifacts

Stage-1 `.qnl` contents and pins untouched (`parser 09b546f1`, lexer/emit/types/cbor unchanged; final Stage-1 git status empty). `src/qnlangc` **129/129** full suite. QnIR files untouched in T133, so T127 digests stand (`E = 5a438424…15da`, trace `369ada2b…5866`, K/C/B/F27/F6). QnIR `[PENDING]`, QnLang `[PENDING]`. No commit or push.
