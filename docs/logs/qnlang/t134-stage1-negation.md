---
layout: page
title: QnLang T134 Stage-1 bounded signed literals in lexer/parser
description: Minus token (code 2) in lex2 and sign-bit accumulation in parse_step for -Q(0)/-Q(1)/-Q(42), with computed emit slot 22; full suite green
nav_exclude: true
---

# T134 — Bounded signed literals (`-Q(0)`, `-Q(1)`, `-Q(42)`) in Stage-1

- Date: 2026-12-10.
- Baseline: `05bc55f81aff04cc90d94fd6bc75ee86cbad9c9c` (`main == origin/main`, clean; T133 sealed).
- Scope (F19 QnLang-only): `src/qnlangc-stage1/{lexer,parser}.qnl`, `src/qnlangc/tests/stage1_{lexer,parser,emit}.rs`, `src/qnlangc/tests/fixtures/stage1_*.qnl` (+new `stage1_emit_neg0/neg1/neg42.qnl`), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. `emit.qnl`/`types.qnl`/`cbor.qnl` contents and `PIN_EMIT` untouched; no `src/qnlangc/src/*`, no QnIR files. Disk LF normalization was used during testing and CRLF checkout form restored afterwards (Stage-1 content diffs below are the intended edits only). No commit or push.
- Pre-read: T125 receipt (formulation lessons), `lexer.qnl`/`parser.qnl`/`emit.qnl` complete, `stage1_{lexer,parser,emit}.rs`, all `stage1_*.qnl` fixtures, log index + context boot; negative-literal lowering probed read-only against the real compiler (`-Q(k)` → `INT_NEG` CONST, `-Q(0)` ≡ `Q(0)` at 283 B, `-Q(1)`/`-Q(42)` 291 B, single imm-tag word diff at envelope chunk 22 bit 24).

## Change

- **`lexer.qnl`:** `minus = dash * (1 - gt)` weighted `Q(2)` — lone `-` now emits token `(2<<32)|0` instead of 0 (dropped); `arrow` (3) and every other token unchanged (no existing fixture stream has `-` not before `>`; `stage1_lexer.rs` `dash_alone` expectation updated `0 → 2<<32`, the only changed exact-value row).
- **`parser.qnl`:** `isminus` class via the existing `(Q(4)>>tk)&1` pattern; `t0m = isminus*p0` at phase 0; sign carried in free state bit 27 (`ssign`, held across `t0n`/`t1n` accumulation, cleared on emit and on stray minus) and copied to free bind bit 8 (`bindsign = ssign*256`) at semi emit; T128 mod-256 accumulation untouched. With no `tk==2` token all new terms are zero, so existing binds are bit-identical (full suite green below is the evidence).
- **Emit side (fixtures only, `emit.qnl` untouched):** negative fixtures compute slot 22 from the ast sign bit (`sgn = (ast>>8)&1`, `slot22v = 16777216 + sgn*enz*16777216` — `33554432` iff sign≠0 and `lv!=48`, else `16777216`), the single chunk carrying the imm tag. `-Q(0)` therefore emits the identical 283-byte envelope as `Q(0)`.
- **Pins:** `PIN_LEXER 172b2f86… → a7cecb85…`, `PIN_PARSER 09b546f1… → 53f34029…` (LF hashes), propagated to all `Q(use)` fixture pins (lexer pin in 7 fixtures, parser pin in 6). Exact pins re-harvested: lexer scalar `B_hat 2556 → 2652`, lexer array `6984 → 7200` + P1 `36043a6d… → 3018eced…`; parser driver `B_hat 16324 → 17512`, P1 `490cbcbf… → fa7f162b…`. `stage1_emit.rs` generalized to full-literal variants (`"Q(0)"` … `"-Q(42)"`, 8 variants, lengths 283/291/291 for negatives).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Part 1 T133 seal to `05bc55f` (commit/push/fetch/reset, clean) | new HEAD `05bc55f…` before Part 2 edits | 0 | not timed |
| SUCCESS | read-only pre-read + lowering probes (`Q(-k)` grammar-invalid; `-Q(k)` direct `INT_NEG`, `-Q(0)`≡`Q(0)`) | exact byte facts harvested | 0 | not timed |
| SUCCESS | disk LF normalization (diff-empty) + lexer/parser edits + pin propagation | lexer +6/−1, parser +16/−2 | 0 | not timed |
| FAILURE | attempt 1: `CARGO_INCREMENTAL=0 cargo test --offline -q --test stage1_lexer` (90 s) | 2 passed / 2 failed at exact `B_hat` pins only (`2652≠2556`, `7200≠6984`; `dash_alone` value test passed) | 101 | 19.24 s |
| SUCCESS | `B_hat` pin updates + attempt 2 (single array test) | P1 harvested `3018eced…` | 101 | 19.23 s |
| SUCCESS | attempt 3: `--test stage1_lexer` full | **4/4** | 0 | 34.82 s |
| FAILURE | attempt 1: `--test stage1_parser` (180 s) | 2 passed / 1 failed at exact `B_hat` (`17512≠16324`) | 101 | 10.29 s |
| FAILURE | attempt 2: single array test | P1 harvested `fa7f162b…` (STALE pin assert) | 101 | 102.73 s |
| SUCCESS | attempt 3: `--test stage1_parser` full | **3/3** | 0 | 131.67 s |
| FAILURE | attempt 1: `--test stage1_emit` (540 s) | 8 passed / 3 failed: neg fixtures `E_NO_NAKED_NUM` — generator typo `[Q(1)..<14]` missing `Q(·)` | 101 | 152.67 s |
| SUCCESS | fixture fold-range fix; manual CLI lower+run of neg42 | `B_hat=20000`, SUCCESS | 0 | not timed |
| SUCCESS | attempt 2: `--test stage1_emit` | **11/11** (8 variants + enc4-once + pin + cbor-mask) | 0 | 248.3 s |
| SUCCESS | final gate: full `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc` (750 s cap), once | **132/132** | 0 | 429.93 s |
| SUCCESS | CRLF restore; `git diff --check` / F19 scope | EXIT=0; only allowed QnLang paths; Stage-1 contents = intended edits only | 0 | not timed |

No `UNDECIDABLE` events. All processes awaited. Transient failures: three rounds of exact-pin harvests (expected whenever library op counts change), one generator typo in the new fixtures, and one operator error during cleanup — a `git checkout` of `parser.qnl` briefly reverted the T134 parser edits; they were re-applied identically and verified byte-identical to the tested version by SHA-256 (`53f34029…` == pin) before sealing, so no tested content was lost.

## Frozen artifacts

`emit.qnl` (`PIN_EMIT 73c21972`), `types.qnl`, `cbor.qnl` untouched; Stage-1 pins now `lexer a7cecb85`, `parser 53f34029`. `src/qnlangc` **132/132** full suite. QnIR files untouched in T134, so T127 digests stand (`E = 5a438424…15da`, trace `369ada2b…5866`, K/C/B/F27/F6). QnIR `[PENDING]`, QnLang `[PENDING]`. No commit or push.
