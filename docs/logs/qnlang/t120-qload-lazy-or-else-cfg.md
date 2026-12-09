---
layout: page
title: QnLang T120 lazy Q(load) or_else via multi-block BR/JMP CFG
description: Entry-stream Q(load) lowers its or_else into a miss-only fallback block with an arity-1 join; hit path never executes the fallback
nav_exclude: true
---

# T120 — Lazy `Q(load)` `or_else` via multi-block `BR`/`JMP`

- Date: 2026-12-09.
- Baseline: `59d2b9d71f5852b0749cf33943aac1d2358ee973` (`main == origin/main`, clean; T119 sealed).
- Scope (F19 strict): edit/create ONLY `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/bootstrap.rs`, `src/qnlangc/tests/expose.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnir*`, `src/qnir-py/`, `src/qnlangc-stage1/` content, `docs/qnir*`, `docs/dcc_profile.md`, glossary, or `docs/index.md`. No commit or push.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, the T117 receipt/index, `lower.rs` (`BlockOut`/`begin_block`/`note_target_word`/`place_target`/`max_path_charge`, `Q(load)`), and every test/fixture referencing `Q(load)` (`qs_qlog`, `call_worked`, `lower.rs`, `worked.rs`, `expose.rs`).

## Change (`src/qnlangc/src/lower.rs`)

- **Entry-stream `Q(load)` is now lazy.** `TBL_GET` carries the real fallback block id (patched with `note_target_word`) instead of the old literal `1`. Its hit path emits `CONST 0`, `CONST 1`, `CMP(0,1) = -1`, then `BR cc=LT` whose **true** edge carries `hit` as the one argument to a shared arity-1 join block and whose **false** edge targets the fallback block. On a table hit the BR always takes the true edge, so `or_else` is never executed. On a miss QnIR transfers to the fallback block before the BR; that block lowers `or_else` and jumps to the same join with its result.
- **Fallback slack.** A `CONST 0` witness is emitted in the fallback block. The false BR edge is a declared CFG edge (counted by the max-path `B_hat`), while the frozen QnIR surrogate omits the terminal `HALT` charge; the extra declared 4 U keeps the admission bound strictly above the executed path and avoids a spurious fuel-backstop fatal at `HALT`.
- **Callee `Q(load)` is intentionally unchanged.** The frozen QnIR miss-consumption helper indexes the *entry* block list by the current callee block id (`src/qnir/src/interp.rs` `consume_pending_miss`), so a multi-block callee `TBL_GET` miss panics/aborts. Fixing that is a QnIR change and is outside this task's F19 scope; it is recorded as a follow-up. Consequently `qs_qlog`, `call_worked`, and their digests stay byte- and `b_hat`-stable.

## Test updates

- `src/qnlangc/tests/bootstrap.rs`: new `qload_or_else_is_lazy_rust_python_parity`. A top-level program stores key 1 → 7 in two tables, loads key 1 (hit) and key 2 (miss) with `or_else { -> Q(99) }`, and asserts the exact total `7 + 99 = 106` in Rust and Python for `qir-enc-4` and `qir-enc-5`. Under the old eager/inline lowering the hit arm also executed the fallback, yielding `99 + 99 = 198`; the test is therefore falsifiable. It also asserts the entry stream is multi-block.
- `src/qnlangc/tests/expose.rs`: the 856-byte `call_worked` pin is retained with a comment (callee `Q(load)` stays single-block); no numeric pin changed.
- No other `b_hat`, digest, or byte pins changed: `lower.rs`'s five-worked-program test still sees `blocks == 1` for qs_qlog (the laziness is in its callee stream, which is unchanged), and all pre-existing budgets remain satisfied.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---|---|
| SUCCESS | `git rev-parse HEAD` / `origin/main`, `git status -s`, `git diff HEAD --stat`, `git diff --check` at `59d2b9d` | clean baseline | 0 | not timed |
| SUCCESS | `cargo build --offline` (`src/qnlangc`) | compiles | 0 | not timed |
| FAILURE | targeted attempt 1: `--test lower` | `qs_qlog` budget diagnostics `E_SMAX_OR_BUDGET` (fallback edge wrongly counted in callee B_hat) | 101 | 0.8 s |
| FAILURE | targeted attempt 1: `--test expose` | `856 -> 1016` byte-pin mismatch (callee became multi-block) | 101 | 0.9 s |
| SUCCESS | targeted attempt 1: `--test bootstrap` | 11/11 | 0 | 4.5 s |
| SUCCESS | targeted attempt 1: `--test worked` | 16/16 | 0 | 1.6 s |
| SUCCESS | fix: callee branch keeps legacy inline `or_else`; expose pin restored | — | 0 | not timed |
| SUCCESS | targeted attempt 2: `--test bootstrap` | 11/11 | 0 | 5.9 s |
| SUCCESS | targeted attempt 2: `--test lower` | 3/3 | 0 | 0.6 s |
| SUCCESS | targeted attempt 2: `--test worked` | 16/16 | 0 | 1.3 s |
| SUCCESS | targeted attempt 2: `--test expose` | 3/3 (856 pin) | 0 | 0.8 s |
| FAILURE | new-test iteration 1 | gate `E_AFFINE_MISSING_DROP` — missing `Q(drop)(tbl1)` | 101 | 3.8 s |
| FAILURE | new-test iteration 2 | `EVAL_FAIL trailing partial instruction` (stale release QnIR binary) | 101 | 3.8 s |
| SUCCESS | `cargo build --release --offline -q` (`src/qnir`, no source edit) | rebuilt current release binary | 0 | 10.8 s |
| FAILURE | new-test iteration 3 | `fuel exhausted`; `B_hat = Work(E) = 112 U`, no slack for the omitted HALT charge | 101 | 5.9 s |
| FAILURE | new-test iteration 4 | fallback-only slack not counted: QnIR `bhat.rs:104–119` counts `BR`/`JMP`/`OP_CLOAD`, not `OP_TBL_GET` fallback edges | 101 | 5.9 s |
| FAILURE | new-test iteration 5 | `REJECTION_BY_GATEWAY`: BR true edge arity 0 into the arity-1 join | 101 | 5.9 s |
| SUCCESS | fix: BR true edge carries `hit` with arity 1; false edge targets fallback with arity 0 | — | 0 | not timed |
| SUCCESS | final new-test run: `--test bootstrap` | **12/12**, exact value 106 in Rust and Python | 0 | 6.0 s |
| SUCCESS | `--test lower` | 3/3 | 0 | 0.6 s |
| SUCCESS | `--test worked` | 16/16 | 0 | 1.4 s |
| SUCCESS | `--test expose` | 3/3 | 0 | 0.8 s |
| SUCCESS | `git diff --check` before final gate | EXIT=0 | 0 | not timed |
| SUCCESS | Stage-1 LF digest pins restored for `lexer.qnl`/`parser.qnl`, no tracked content diff (`git diff --quiet` EXIT=0) | — | 0 | not timed |
| SUCCESS | final `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnlangc`, once, 600 s cap) | **119/119**, EXIT=0 | 0 | **404.6 s** |
| SUCCESS | read-only `src/qnir` `cargo test --offline -q` | 55/55, EXIT=0 | 0 | 3.4 s |
| SUCCESS | `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` | 84/84 PASS, EXIT=0, `E = 5a438424…15da` | 0 | 0.7 s |

Hard 2-Try STOP gate: satisfied on the initial targeted suites (attempt 1 failed, attempt 2 passed); the subsequent new-test iterations are recorded above. All processes were awaited and all exit codes captured.

## Frozen artifacts

84/84 corpus, `E = 5a438424…15da`, trace root `369ada2b…5866`, K/C/B/F27/F6 verdicts unchanged. 856-byte `call_worked` certification pin unchanged. QnIR `[PENDING]`, QnLang `[PENDING]`.

## Follow-up (out of T120 scope)

`consume_pending_miss` in frozen QnIR uses the entry block list when executing a callee block; a multi-block callee `TBL_GET` miss therefore cannot execute. Lifting it is a QnIR task, not this F19 QnLang change.
