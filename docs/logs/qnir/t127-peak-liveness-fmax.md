---
layout: page
title: QnIR T127 exact simultaneous-liveness F_max
description: Replace T123 total-definition surrogate with exact backward-dataflow peak liveness in Rust and Python (draft.36.3), with genuinely-simultaneous parity fixtures; Stage-1 suites restored green
nav_exclude: true
---

# T127 — Exact simultaneous-liveness `F_max` (Rust == Python)

- Date: 2026-12-10.
- Baseline: `a504b27f2932af00b17fc7fde659d41047a270b3` (`main == origin/main`, clean; T126 sealed).
- Scope (F19 QnIR-only, explicitly unfrozen): `src/qnir/` (Rust `calls.rs`/`interp.rs`/`main.rs` + tests/fixtures), `src/qnir-py/qnir_ref.py`, `docs/logs/qnir/` (this receipt + `index.md`), `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc*` content change (Stage-1 verification was read-only; on-disk LF normalization for the pin asserts was disk-only with empty `git diff`, restored to CRLF checkout form afterwards — `git status` in `src/qnlangc*` clean), no `docs/qnir*` beyond the sealed T126 record, no corpus/digest edits. No commit or push.
- Pre-read: `docs/qnir_calls.md` draft.36.3 record + §8.3/§8.6; `src/qnir/src/{calls,main,interp}.rs`; `src/qnir/tests/t123_frame_live_fmax_parity.rs`; `src/qnir-py/qnir_ref.py` (`frame_live_values`, `calls_ok_with_limits`, `make_sids`-equivalent numbering, `bind_edge_args`, `callee_live`, `do_OP_CALL`).

## Change

One node model, implemented identically in Rust and Python: nodes are block entries (defs = declared arg ids) and instructions (defs = dense sid from `make_sids`, uses = operand refs incl. `BR`/`JMP` edge args; `CLOAD`/`TBL_GET` fallback edges have empty edge-arg lists and are successors). `live_in = uses ∪ (live_out − defs)`, `live_out = ∪ live_in(successors)`, iterated to fixpoint; the metric is the max `|live_in|`/`|live_out|` over all nodes, compared as `max(peak, argc) <= f_max`.

- Rust: `peak_live_values` + `stream_peak_live` in `src/qnir/src/interp.rs` (Exec-operand uses via `exec_uses`); `calls::frame_peak_live` replaces the deleted T123 `frame_live_values` total-count surrogate in `calls.rs`; `main.rs` gateway computes `max(peak, argc)` per callee with the encoding-derived `max_tag`; `Machine::new` sets `callee_live` from `peak_live_values` (runtime `OP_CALL` backstop unchanged in shape, `argc > f_max || callee_live > f_max`).
- Python: `frame_live_values` rewritten as the same backward analysis over decoded blocks (`_live_uses` mirror), `Machine.callee_live.append(frame_live_values(cb, arity))`, gateway folds `max(peak, argc)`.

`bhat`/`bhat_scc`, charges, and all fixture derivations are untouched.

## Tests

- **Reclassified T123 fixtures** (`t123_frame_live_fmax_parity.rs`): all four sequential-dead-def callees (peak simultaneously live = 1, measured) are now asserted `SUCCESS` in both artifacts, with the dead-definition property stated explicitly.
- **New genuinely-simultaneous fixtures** (`t127_frame_peak_liveness_parity.rs`, 6 `.cbor.b64`): arg + N CONSTs left-fold-summed, peak = N+1 before the first `ADD` — `t127_peak64_ok` (SUCCESS, `B_hat=544`), `t127_peak65_reject` (gateway), `t127_peak32_ok` (strict, `B_hat=288`), `t127_peak33_reject` (gateway); multi-block: `t127_multiblock_peak65_reject` (65 live across a `BR`, gateway) and `t127_multiblock_total_over64_ok` (159 total definitions, peak 41, SUCCESS `B_hat=680`). Rust==Python typed status and key lines identical in all six.
- **Unit tests** (`calls.rs`): dead-definitions peak 1, simultaneous-values peak 4, cross-block peak 3, boundary contract unchanged. (Two initial unit-test ADD literals had a word-count typo — `Err("unknown opcode tag")` / count-exceeds — caught by the suite and fixed; the integration fixtures were correct throughout.)

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Part 1 T126 seal to `a504b27` (commit/push/fetch/reset, clean) | new HEAD `a504b27…` | 0 | not timed |
| SUCCESS | read-only `D(Task)` preflight (all listed files) | complete | 0 | not timed |
| SUCCESS | generator produced 6 fixtures; Python peaks printed | 64/65/32/33/65(multi)/41(multi) as designed | 0 | not timed |
| SUCCESS | Python `--eval-cbor` on 6 fixtures | SUCCESS/REJECT/SUCCESS/REJECT/REJECT/SUCCESS, `B_hat` 544/288/680 on admits | 0/1 pattern | not timed |
| SUCCESS | targeted `cargo test --test t127_frame_peak_liveness_parity --test t123_frame_live_fmax_parity` | 3/3 + 2/2 | 0 | 6.72 s |
| FAILURE | attempt 1: full `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnir`, 90 s) | 30 passed / 2 failed — unit-test ADD literals miscounted (`unknown opcode tag`) | 101 | 2.97 s |
| FAILURE | attempt 2: same, after first literal fix | 31/1 — simultaneous-test ADD literals still one word long (`count exceeds the enclosing artifact's remaining length`) | 101 | 4.44 s |
| SUCCESS | attempt 3: same full command | **72/72** (67 baseline + 3 t127 integration + 2 net unit) | 0 | 10.99 s |
| SUCCESS | `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` | 84/84 PASS, `E = 5a438424…15da`, trace `369ada2b…5866` | 0 | 0.55 s |
| SUCCESS | Rust + Python `--fixture K`/`C`/`B`/`F27`/`F6` | all PASS both; fixture blocks byte-identical | 0 each | 0.41–0.48 s |
| SUCCESS | `cargo build --release --offline -q` (`src/qnir`) | current release binary | 0 | 9.82 s |
| SUCCESS | read-only `cargo test --offline -q --test stage1_lexer` (`src/qnlangc`, 90 s cap; disk-only LF normalization restored after) | **4/4** | 0 | 24.06 s |
| SUCCESS | read-only `--test stage1_parser` (180 s cap) | **3/3** (exact `B_hat=15640` + P1 pins intact) | 0 | 104.96 s |
| SUCCESS | read-only `--test stage1_emit` (330 s cap) | **3/3** (4-variant round-trip incl. `Work(E)=36, n=4` re-execution parity) | 0 | 236.79 s |
| SUCCESS | restore CRLF disk form; `git status -s -- src/qnlangc src/qnlangc-stage1` | empty (untouched) | 0 | not timed |
| SUCCESS | `git diff --check` / F19 scope (`git status -s`, `git diff --stat`) | EXIT=0; only `src/qnir/`, `src/qnir-py/`, `docs/logs/qnir/`, `docs/logs/CONTEXT_BOOT.md` | 0 | not timed |

No `UNDECIDABLE` events. All processes awaited. The two `FAILURE` rows are transient word-count typos in the new unit tests only (integration fixtures were generated programmatically and correct); both repaired in-task.

## Frozen artifacts

84/84 corpus both artifacts; `E = 5a438424…15da`, trace root `369ada2b…5866`, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, F27/F6 unchanged (fixture blocks byte-identical Rust==Python). Stage-1 suites restored green (lexer 4/4, parser 3/3, emit 3/3) against the rebuilt release `qnir`, with `src/qnlangc*` untouched. QnIR `[PENDING]`, QnLang `[PENDING]`. No commit or push. T125's multi-digit increment can now be re-attempted on its own scope.
