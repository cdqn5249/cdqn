---
layout: page
title: QnLang T155 Stage-1 genuine OP_ADD byte-exact emission (parser two-bind + emit_add template)
description: Parser emits both operand binds with is_add bit 9; emit_add_* patterns and widened cap(56) drivers reproduce the genuine 412/420/428 B OP_ADD envelopes byte-for-byte, operand order by qnlangc node-digest rank
nav_exclude: true
---

# T155 — Genuine `OP_ADD` byte-exact emission in Stage-1

- Date: 2026-12-11.
- Baseline: `db54657ee39a7291ba86343028d3d5ad914db6d3` (`main == origin/main`, clean; T153 sealed).
- Scope (F19 QnLang-only): `src/qnlangc-stage1/{parser,emit}.qnl`, `src/qnlangc/tests/stage1_{parser,emit}.rs`, fixtures `stage1_{parser,emit*}.qnl` (+new `stage1_emit_add04.qnl`), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. `lexer.qnl` untouched (verified content-clean; LF disk form only during testing), `src/qnlangc/src/*` untouched.
- Pre-read (incl. §2 lineage lookup): `t145` (parser-folded `+` semantics this replaces for byte-exactness), `t134` (sign-bit precedent), `t128` (accumulation/pin discipline); T154-preflight (reference word diffs, bind layout, digest-order discovery); `stage1_{parser,emit}.rs` harnesses and fixtures.

## Change

- **`parser.qnl` two-bind emission:** on a valid `+` the first operand bind is emitted at the `+` token (`emitflag |= tplusr`, `lv` held by the `keep4b` chain); the second digit resets `lv` to its own biased byte (`dig2add = tp·dig2cond`, no folding); at `;` the second bind carries `is_add` at bit 9 (`plusd·512`, a previously free bind bit — literal binds keep bit 9 = 0 and stay bit-identical). Invalid sequences (`-3+4`, `3+4+5`) still clear phase/sign/plus bits and emit no `is_add` bind (guard test green). Net parser delta: +3 binds (bindplus/bind2/emitflag2), −1 (dig2sum).
- **`emit.qnl` ADD template (appended patterns, existing patterns untouched):** `emit_add_len` (`396 + 8·nz(a) + 8·nz(b)`) and per-slot `emit_add_w{idx}` helpers generated from 8 reference envelopes (24 constant chunks stay driver-side constants; 30 varying chunks are masked class sums with class-specific digit coefficients — first varying chunk is 9). `emit_tail_word`/literal patterns unchanged.
- **Operand order:** `qnlangc` sorts commutative ADD operands by arena node digest; the empirical digit order is **9 < 8 < 1 < 0 < 3 < 2 < 5 < 4 < 7 < 6** (all 100 single-digit pairs probed, total order consistent). The `+` drivers compute this rank in-driver (masked-sum lookup over both operand digits) and pass binds to the patterns in emitted order.
- **Drivers:** `+` fixtures widened to `cap(56)` / 54 sequential slots reading `nodes[1]`/`nodes[2]`; `stage1_emit.rs` extraction learned the cap(56) sequential shape (literal 37+13 overwrite path unchanged).
- **Semantics upgrade:** `+` variants now assert **byte-for-byte equality** with the genuine reference envelopes (`Q(0)+Q(0)` 412 B, `Q(0)+Q(4)` 420 B, `Q(3)+Q(4)`/`Q(9)+Q(9)` 428 B), executed in both artifacts (`Work(E) = 44 U`, `n = 6`, final scalar 0/4/7/18). The 8 literal variants keep their 283/291 B byte-exact checks.

## Pins (old -> new, LF hashes)

- `PIN_PARSER`: `62e7e040… -> d32da327…`; `PIN_EMIT`: `73c21972… -> af1df81a…`; `PIN_LEXER` unchanged `9dc8d381…` (lexer content untouched).
- `stage1_parser` driver: `B_hat 20164 -> 20272`, P1 `e759c412… -> 709b6518…`.
- Emit-driver `B_hat` budget assert: **27000 -> 31000** (measured: ADD drivers 30792, literal drivers <= 26372; smallest honest bound above the measured maximum).
- All Stage-1 fixtures re-pinned (parser+emit hashes); new `stage1_emit_add04.qnl` (420 B asymmetric-zero case).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| FAILURE | targeted `--test stage1_parser` try 1 | lexer pin mismatch only (CRLF disk form vs LF pin — §5 discipline; guard test passed) | 101 | 55.93 s |
| FAILURE | targeted `--test stage1_parser` try 2 | driver `B_hat` 20164→20272 (pin harvest) | 101 | 59.72 s |
| SUCCESS | `--test stage1_parser` try 3 (270 s cap) | **4/4** incl. plus guards | 0 | 139.05 s |
| FAILURE | targeted `--test stage1_emit` try 1 | 4 add variants: fixture input bytes stale (generator copied add34 digits into add00/add04/add99 heads; literal variants green) | 101 | 717.74 s test time |
| FAILURE | targeted `round_trip_add*` try 2 | emitted bytes already equal; driver-scalar assert wrong (driver last trace scalar is a chunk value, not the sum) | 101 | 415.97 s |
| SUCCESS | `--test stage1_emit` final (630 s cap; completed in background past the tool timeout) | **15/15** — 696.92 s test time, over the 630 s calibrated cap under host load, EXIT=0 | 0 | 697.16 s |
| SUCCESS | full `CARGO_INCREMENTAL=0 cargo test --offline -q` (900 s cap), once | **158/158** (157 + add04) | 0 | 816.75 s |
| SUCCESS | CRLF checkout form restored for parser/emit (`lexer.qnl` checkout-clean); `git diff --check`; forbidden paths clean | EXIT=0 | 0 | not timed |

Each failure was diagnosed from exact traces/word dumps (incl. the `lv`-hold trace and the operand-order probe matrix) before the next try. The final emit targeted run exceeded its 630 s calibrated cap (696.92 s test time, completed EXIT=0 in background); the binding 900 s full gate passed — recorded here honestly rather than hidden. No `UNDECIDABLE` verdicts beyond that cap exceedance note.

## Frozen artifacts

`lexer.qnl`/`types.qnl`/`cbor.qnl` bytes and `PIN_LEXER` untouched; literal-variant envelopes byte-identical (283/291 B checks green). `src/qnlangc` **158/158**. QnIR `[PENDING]`, QnLang `[PENDING]`. Sealed by the T155 commit recorded in `git log` (no self-hash amend).
