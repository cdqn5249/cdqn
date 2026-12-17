---
layout: page
title: QnLang T258 Phase 2b.2 fixed-template 1-callee dynemit framing
description: Dynemit fixed-template 1-callee key-9 frame (frame_envelope_callee1_fixed) with exact qir-enc-5 byte parity and Rust/Python QnIR parity for the T257 id(42) call program
nav_exclude: true
---

# T258 — Phase 2b.2 fixed-template 1-callee dynemit framing

- Date: 2026-12-17.
- Baseline: `4de0dbfee4e8c3ba160a86d6c8674086d304aaff` (`main == origin/main`, clean; T257 sealed).
- Scope (F19 strict): `src/qnlangc-stage1/dynemit.qnl` (LF), `src/qnlangc/tests/stage2_dynemit.rs` (1 bounded test), `docs/logs/OPENCODE_RUNBOOK.md` (C2c filter only), `docs/qnlang.md` (draft.44->45 revision/digest note), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc-stage1/{types,lexer,parser,emit,cbor,driver_test,pipeline}.qnl`, `src/qnlangc/src/*`, `src/qnir*`, `docs/qnir*`, `docs/index.md`, `README.md`, glossary. Zero new glossary slugs/tags.

## 1) Implementation (fixed-template, NOT general key-9 compilation)

- `dynemit.qnl` adds `keep80`, `patch_callee1_tail`, and `frame_envelope_callee1_fixed(words : Q(array)<u64, cap(64)>) -> Q(array)<u64, cap(80)> ![may_emit(receipt)]` (appended; existing `build_words`/`frame_envelope`/`frame_inner` bit-identical).
- Guard: reads `words[63]` (`cwl`); if `cwl != 36` (or sentinel) returns empty via `drop_ret`/`keep80` fail-closed path (no corruption).
- Path: on valid `wl==36` calls existing `frame_envelope(words)`, then patches 21 tail u64 words at indices `46..66` (the qir-enc-5 `isbig=1`, `wl=36` tail slot range) with the fixed 1-callee key-9 tail (164B tail, 21 words padded to 168B) for callee 0 / 1 scalar arg / 1 scalar ret / 1 block `OP_RET`.
- Explicitly fixed-template framing; no parser/pipeline callee syntax/plumbing.

## 2) Tail offset / byte evidence

- Entry: 36-word T257 id(42) call block stream (288B key-6 payload), `wl=36`, `blen=288`, `isbig=1`.
- dynemit `frame_inner` (unchanged): writes merge word at `t2335=45`, tail constant at `t2348=46` for `wl=36,isbig=1` (simulated from source); unpatched qir-enc-5 tail word at 46 is `0x0880098000000000` (`08 80 09 80` empty key 8/9).
- qir-enc-5 reference envelope (same T257 source lowered with `--target qir-enc-5`): **532B** total (enc-4 equivalent is 527B; delta is target/profile header only). Tail starts at byte 368 (word 46, offset 0). 21 patched words cover bytes 368..535 (164B tail + 4B pad).
- Exact 164B key-8+key-9 tail (hex): `0880098184005820000000000000000100000000000000010000000000000001ffffffffffffffff58200000000000000001000000000000000100000000000000010000000000000001585800000000000000000000000000000001000000000000000100000000000000010000000000000001ffffffffffffffff0000000000000001000000000000001f000000000000000100000000000000000000000000000000`.

## 3) Targeted test (Shard B / dynemit)

- `src/qnlangc/tests/stage2_dynemit.rs` adds `dynemit_callee1_fixed_527b_byte_exact` (name per task; envelope is qir-enc-5 532B, enc-4 equivalent 527B).
- Assertions: (a) emitted bytes bit-identical to qir-enc-5 T257-source reference envelope (532B); (b) emitted envelope executes `SUCCESS` scalar `42` in Rust `qnir.exe` and Python `qnir_ref.py` with exact trace-line parity; (c) `lower B_hat == QnIR B_hat`; (d) existing dynemit/frame_envelope tests unchanged (C2a includes pins-untouched test, PASS).
- Result: **1 passed, 0 failed** (5.74s). `T258 dynemit callee1 fixed: emitted=532B B_hat_lower=13834 B_hat_qnir=13834 scalar=42 trace_parity=ok`.

## 4) §4.1 gate (sequential, CARGO_INCREMENTAL=0, pre-built)

- A1 `stage1_lexer`: 4 passed (5.3s)
- A2 `split`: 9 passed (1.9s)
- A3 `stage1_parser`: 6 passed (35.7s)
- A4 `stage1_emit`: 15 passed (74.9s)
- B remaining non-stage2 binaries (loop, sequential): 260 passed, 0 failed (36.5s)
- C1a: 1 passed (165.0s, WARN <300s hard cap; single-test not filter-splittable)
- C1b: 4 passed (85.9s)
- C1c: 2 passed (106.6s)
- C1d: 3 passed (144.4s)
- C1e: 2 passed (127.1s)
- C1f: 2 passed (85.6s)
- C1g: 1 passed (85.3s)
- C2a: 7 passed (74.7s)
- C2b: 6 passed (74.5s)
- C2c: 15 passed (81.8s, includes new test; <=150s)

**Totals:** 337 passed, 0 failed, 0 ignored, 0 dropped. Full §4.1 sequential gate PASS.

## 5) Digests / hygiene

- dynemit.qnl LF digest (T258): `4b1ac7c9164c145871cef625d242a7ee2aa7180b69339d97201c97f6b30a735b` (2539 lines, LF). Prior draft.43 digest `2b94c1fdf3a44cf3ad40768fb5d819b47792925f5b0ae6f64d1fd0f3b883be36` unchanged as pre-T258 reference.
- Untouched Stage-1 seeds: empty git diff for `types,lexer,parser,emit,cbor,driver_test,pipeline.qnl`; C2a pins-untouched test PASS.
- `git diff --check` EXIT=0. No new glossary slugs / `{% include term.html %}` tags. qnlang spec 50/50 bijection preserved (no term changes). CONTEXT_BOOT <= 40 lines, UTF-8, no BOM.
- Stop uncommitted for review.
