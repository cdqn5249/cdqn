---
layout: page
title: QnLang T158 Stage-2 pipeline seed (lex_all/parse_all/emit_program via OP_CALL containers)
description: Additive pipeline.qnl modularizes the Stage-1 driver folds into explicit Q(pattern) stages passing Q(array) containers across OP_CALL/OP_RET (T150 rtag=2); byte-exact 283/291/412/428 B envelopes in Rust==Python; existing Stage-1 seed pins untouched
nav_exclude: true
---

# T158 — Modular Stage-2 Pipeline Seed (`pipeline.qnl`)

- Date: 2026-12-11.
- Baseline: `75fb4535f9523e70233db17723d93ab639aba3f7` (`main == origin/main`, clean; T157 sealed).
- Scope (F19 QnLang-only): new `src/qnlangc-stage1/pipeline.qnl`, new `src/qnlangc/tests/stage2_pipeline_seed.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden-and-untouched: `src/qnlangc/src/*`, `src/qnlangc-stage1/{types,cbor,lexer,parser,emit}.qnl` (byte-identical; pins unchanged), `stage1_{lexer,parser,emit}.rs`, `stage1_*.qnl` fixtures, `src/qnir*`, all specs (`qnlang.md`, `qexpr.md`, `index.md`, `_data/*`, runbook).
- Pre-read (incl. §2 lineage lookup): `t150` (OP_CALL container moves), `t155` (OP_ADD two-bind + emit_add template), `stage1_emit[._add34].qnl` driver folds, `call_containers.rs` parity harness, runbook §4/§5.

## Change

- **`pipeline.qnl` (new, 604 lines, LF sha256 `f334a21c…`, pure Library)** imports `lexer`/`parser`/`emit` at their existing pins (`9dc8d381…` / `d32da327…` / `af1df81a…`) and extracts the duplicated inline driver folds into three explicit stages passing linear `Q(array)<u64, cap(..)>` containers across `OP_CALL`/`OP_RET` (T150 `rtag = 2`, checked moves; callee params consumed/returned, caller binds fresh):
  - `lex_all(srcb : Q(array)<u64, cap(16)>) -> Q(array)<u64, cap(16)>` — transplants the lexer-driver fold (`lexer::lex2` over byte pairs, zero tokens dropped) and pads the token array to length 12 so `parse_all` bounds are case-independent.
  - `parse_all(toks : Q(array)<u64, cap(16)>) -> Q(array)<u64, cap(16)>` — transplants the parser-driver fold (`parser::parse_step`, state in slot 0) over the sentineled token array.
  - `emit_program(nodes : Q(array)<u64, cap(16)>) -> Q(array)<u64, cap(56)>` — unified emitter: reads `nodes[1]`/`nodes[2]`, computes the T155 node-digest rank swap in-driver, and writes the 54-slot template (literal slots 0..36 selected vs `emit_add_*` slots by the in-driver literal/ADD discriminator; slots 37..53 zero for literals). Slot 22 reproduces the neg42 driver idiom (`16777216 + sign·nz·16777216`); slot 23 the `elv != '0'` zero-selector.
- **Discriminator finding (measured):** the T155 receipt describes `is_add` at bind bit 9, but in the driver streams `bind_b` (nodes[2] = `3407992`) carries bit 9 = 0 in the fixture driver trace itself (`plusd` clears after the second-digit token transitions) — verified identical in driver and pipeline traces. The pipeline therefore discriminates literal-vs-ADD structurally: `nodes[1]` emitted at the `+` token has `tg == 0` (no target id consumed yet); literal first binds carry the target id (`tg = 'x'`). All comparisons in `pipeline.qnl` use `!=` (the only comparison fold yielding a true {0,1} boolean in traces; `=`/`<`/`>` fold the CMP sign to {-1,0} via `emit_bool_sub_const`, observed at `emit_program` entry) with equality-decomposition for the pad-need and rank-swap tests.
- **Tests:** `stage2_pipeline_seed.rs` (5 tests) drives the pipeline end-to-end per case in unique temp dirs (copies LF-normalized per runbook §5; `types.qnl` stays CRLF-pinned), asserts gates-clean + `qir-enc-5` lowering (`B_hat = 35956` measured, assert `<= 40000`), Rust==Python key/trace parity, byte-for-byte equality with in-process `reference_cbor` (283 B `Q(0)`, 291 B `-Q(42)`, 428 B `Q(3)+Q(4)`, 412 B `Q(0)+Q(0)`), and re-execution of the emitted bytes in both artifacts (`Work(E) = 36 U, n = 4`, scalars `0`/`-42`; `Work(E) = 44 U, n = 6`, scalars `7`/`0`). A library test asserts purity (no top-level emit) and that all pre-existing Stage-1 pins are untouched.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| FAILURE (probe) | Python pre-probe of `pipeline.qnl` via debug CLI | pad idiom negative-shift `EXPRESSION_TOO_COMPLEX` at `ln>=12`; replaced with `!=`-decomposition pad-need | 1 | — |
| FAILURE (probe) | pre-probe add34 | first diff slot 9: `is_add` bit-9 discriminator never set in driver streams (`astb=3407992`); switched to `tg(nodes[1])==0` | 1 | — |
| FAILURE (probe) | pre-probe neg42 | only slot 22 differed (sign-dependent const); added driver slot-22 idiom | 1 | — |
| SUCCESS (probe) | pre-probe all 4 cases + Python trace parity (add34) | byte-exact 283/291/412/428 B; Rust==Python full trace equality (8603 lines) | 0 | — |
| FAILURE | targeted `--test stage2_pipeline_seed` try 1 | 4/4 byte-exact cases passed; library test failed (in-place load hashes CRLF checkout bytes vs LF pins, §5) | 101 | 435.4 s (test 432.53 s) |
| SUCCESS | targeted library test (filtered, temp-copy load) | 1/1 | 0 | ~1 s |
| SUCCESS | targeted single case `pipeline_add34` | 1/1 (Python driver eval dominates: ~250 s of the 262.3 s) | 0 | 262.48 s |
| SUCCESS (tests) / UNDECIDABLE (TIMEOUT) (calibration) | full `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc`, once (1050 s cap) | **163/163 EXIT=0** but elapsed **1186.46 s > 1050 s cap** — exceedance recorded honestly per runbook §4; a docs-only recalibration task (cf. T157) is the follow-up, out of T158 scope | 0 | 1186.46 s |
| SUCCESS | CRLF checkout form restored for `lexer`/`parser`/`emit` (`git checkout --`); `git diff --check` EXIT=0; scope = exactly the 5 T158 paths | EXIT=0 | 0 | not timed |

The functional verdict is green (163/163, byte-exact, Rust==Python); the single
honest exception is the full-gate wall time exceeding the T157-calibrated
1050 s cap by 136 s, driven by Python `qnir_ref` driver evals (~250 s each;
the pipeline binary alone measures 432.53 s test time). No assertion was
weakened to fit the cap.

## Frozen artifacts

`types.qnl` `be1e5d89…` (CRLF pin), `cbor.qnl` `67e02e42…`, `lexer.qnl` `9dc8d381…`, `parser.qnl` `d32da327…`, `emit.qnl` `af1df81a…` — all untouched; `pipeline.qnl` LF `f334a21c…`. `src/qnlangc` **163/163** (158 + 5). QnIR `[PENDING]`, QnLang `[PENDING]`. Sealed by the T158 commit recorded in `git log` (no self-hash amend).
