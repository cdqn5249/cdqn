---
layout: page
title: QnLang T128 Stage-1 bounded multi-digit decimals in parser.qnl
description: Digit-at-phase-1 accumulation into the biased 8-bit lv (0..99) using T125's proven mod-256 formulation; Stage-1 suites green after T127
nav_exclude: true
---

# T128 — Bounded multi-digit decimals (`0..99`) in Stage-1 `parser.qnl`

- Date: 2026-12-10.
- Baseline: `33b70d29309bfba70db5c5d1c2a87b52e027b879` (`main == origin/main`, clean; T127 sealed).
- Scope (F19 QnLang-only): `src/qnlangc-stage1/parser.qnl`, `src/qnlangc/tests/stage1_parser.rs`, `src/qnlangc/tests/stage1_emit.rs`, `src/qnlangc/tests/fixtures/stage1_parser.qnl`, `stage1_emit*.qnl` (+new `stage1_emit_42.qnl`), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc/src/*`, no `types/lexer/emit/cbor.qnl` content edits, no QnIR files. `lexer.qnl` was LF-normalized on disk only during testing (empty `git diff`) and restored to CRLF checkout form afterwards. No commit or push.
- Pre-read: `docs/logs/qnlang/t125-stage1-multidigit-blocked.md` (formulation lessons applied verbatim), `parser.qnl`, `stage1_parser.rs`, `stage1_emit.rs`, all `stage1_*.qnl` fixtures, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`.

## Change (`src/qnlangc-stage1/parser.qnl`, +14/−2)

Digit-at-phase-1 accumulation, exactly the T125-proven formulation: `t1n = isnum*p1` stays in phase 1 (`npha + t1n -> nph`, outside `g1` so `lvset` does not double-fire) and folds into the biased 8-bit `lv` via mod-256 addition (no `SUB`): `lvnum = (lv+208)&255`, `digv = (tp+208)&255`, `accv = (48 + lvnum*10 + digv) & 255`, selected by `t1n` into `nlv = nlv0 + accv*t1n`. `keep4` is unchanged and mutually exclusive with `t1n` (digit token at ph1 vs arrow/ident/colon/semi/zero transitions). The accumulator bind is named `accv`, never `acc` (gates name-keyed fold collision, T125). `emit.qnl` (`val = lv − 48`, zero iff `lv == 48`) is untouched and needs no change. **Bounded scope:** two-digit decimals `0..99` are the supported increment; the biased 8-bit field admits values to 207 before the `&255` mask wraps, and ≥256 would additionally need wider `lv` packing plus variable-magnitude emission in `emit.qnl` — explicitly out of this increment.

Pins (all recomputed over LF bytes; `parser.qnl` kept LF on disk): `PIN_PARSER 022b8434… → 09b546f1…` in `stage1_parser.rs:11` and `stage1_emit.rs:11`, plus the `Q(use)` pin line in `stage1_parser.qnl` and all five `stage1_emit*.qnl` drivers. Parser-driver exact pins: `B_hat 15640 → 16324` (both assert sites, harvested identically in T125 attempt 4), final P1 `30d726c6… → 490cbcbf…` (harvested from attempt-1 output; `Work(E) = 16324`, `n = 3897`).

New fixture `stage1_emit_42.qnl`: `cap(14)` byte array with stores `52('4'), 50('2')`, lex fold `[1..<14]`, parser fold `[1..<11]` (extended from `[1..<10]` — with one extra digit token the terminator-appended `toksx` has length 11, exceeding the `rbnd=10` bound inferred from the old range; diagnosed from the leftover v4 envelope `ARR_LEN` fatal at pc (0,436), fixed and manually verified `B_hat=20000 SUCCESS` before the suite rerun). `stage1_emit.rs` generalizes `Variant::digit`/`reference_cbor` from `char` to `&str` and adds the `"42" → 291` variant (value 42 still one magnitude word); the reverted T125 fixture content is otherwise identical.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Part 1 T127 seal to `33b70d2` (commit/push/fetch/reset, clean) | new HEAD `33b70d2…` | 0 | not timed |
| SUCCESS | read-only pre-read incl. T125 receipt; disk LF normalization (diff-empty) | pins match | 0 | not timed |
| SUCCESS | `parser.qnl` edits + LF pin recompute | `09b546f1…`, 98 LF lines, diff +14/−2 | 0 | not timed |
| FAILURE | attempt 1: `CARGO_INCREMENTAL=0 cargo test --offline -q --test stage1_parser` (180 s cap) | 2 passed / 1 failed at the stale final-P1 pin **only** (`SUCCESS`, `Work(E)=16324`, new P1 `490cbcbf…` in output) | 101 | 74.9 s |
| SUCCESS | P1 pin update `30d726c6… → 490cbcbf…` | — | 0 | not timed |
| SUCCESS | attempt 2: same targeted command | **3/3** | 0 | 113.35 s |
| FAILURE | attempt 1: `--test stage1_emit` (330 s cap) | 2 passed / 1 failed: `42` variant `EXPRESSION_TOO_COMPLEX` at driver `ARR_LEN` (toksx len 11 > rbnd 10 from parser-fold range) | 101 | 287.43 s |
| SUCCESS | diagnosis on leftover v4 envelope + fixture fold range `[1..<10]→[1..<11]`; manual CLI lower+run | `B_hat=20000`, SUCCESS | 0 | not timed |
| SUCCESS | attempt 2: `--test stage1_emit` (330 s cap) | **3/3** (5 variants incl. `42`, byte-identical to reference, `Work(E)=36, n=4` re-execution parity) | 0 | 329.34 s test time (tool cap hit, completed in background) |
| SUCCESS | final gate: `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc` (600 s cap), once | **119/119**, EXIT=0 | 0 | 481.36 s |
| SUCCESS | restore `lexer.qnl`/`stage1_parser.qnl` CRLF disk form; `git diff --check` / F19 scope (`git status -s`, `git diff --stat`) | EXIT=0; only the allowed QnLang paths; `lexer.qnl` content diff empty | 0 | not timed |

No `UNDECIDABLE` events. All processes awaited (the emit attempt-2 run was moved to background at the 330 s tool timeout and completed 3/3 at 329.34 s test time; no duplicate run was started). The two `FAILURE` rows are a stale P1 pin (harvested and updated) and the 42-fixture fold-range bound (diagnosed from the leftover envelope and fixed in the fixture only); neither touches `src/qnlangc/src`.

## Frozen artifacts

`lexer.qnl`/`emit.qnl`/`types.qnl`/`cbor.qnl` contents unchanged (lexer EOL restored; `git diff` empty); `src/qnlangc/src/*` and all QnIR files untouched in T128, so the T127-verified digests (`E = 5a438424…15da`, trace `369ada2b…5866`, K/C/B/F27/F6) stand. `src/qnlangc` **119/119** full suite. Stage-1 pins: `types be1e5d89`, `lexer 172b2f86`, `parser 09b546f1` (was `022b8434`), `emit 73c21972`, `cbor 67e02e42` (sha256[:8]). QnIR `[PENDING]`, QnLang `[PENDING]`. No commit or push.
