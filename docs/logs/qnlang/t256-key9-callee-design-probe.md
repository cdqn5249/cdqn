---
layout: page
title: QnLang T256 Stage-2 key-9 callee emission design probe
description: Read-only design receipt for Stage-2 key-9 callee emission - exact minimal callee model, CBOR framing delta against dynemit empty key-9 tail, seed touch map/dataflow, phased roadmap, and GO/NO-GO gate
nav_exclude: true
---

# T256 — Stage-2 key-9 callee emission design probe

- Date: 2026-12-17.
- Baseline: `e89a99496bc2c21a1a1d0a0284cefc2f25c815a6` (`main == origin/main`, clean; T255 sealed).
- Scope (F19 strict, docs-only): this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/*`, canonical/candidate specs, `README.md`, `docs/index.md`, `docs/logs/OPENCODE_RUNBOOK.md`, glossary. No code/test edits.
- Status: **design/probe receipt only** (no implementation).

## 1) Exact minimal callee model

QnIR contract (observed, read-only): key 9 is `callees` array (`docs/qnir_calls.md` §8.1; `src/qnlangc/src/lower.rs:3601`). Each callee record is a 4-element CBOR array: `[callee_id: UInt, arg_bnds_bytes: Bytes, ret_bnds_bytes: Bytes, blocks_bytes: Bytes]` (`lower.rs:3442-3447`).

QnIR decode/validation (`src/qnir/src/interp.rs:1235-1305`): reads `rec[3]` block bytes (skips empty), decodes exec stream with callee mode (`decode_exec_stream(..., true)`), validates edges, decodes arg/ret bound sigs from `rec[1]/rec[2]` (`dec_bound_sigs`), enforces container/tuple-bearing arg signature agreement with callee block-0 `arg_bnds` (K6a), derives arity from parsed arg sig count, computes peak live / block-arity metric, stores arg/ret sigs and blocks.

Minimal viable callee (smallest shape that satisfies current checks):
- `callee_id = 0` (UInt).
- 1 scalar arg, 1 scalar ret (non-container, non-tuple rtag): `arg_bnds` = one scalar bound-sig word pair `(type_tag, bound)` encoded as 2 u64 words (16 bytes, big-endian words via `words_to_bytes`); `ret_bnds` = one scalar bound-sig word pair (16 bytes). Scalar/non-tuple case avoids the strict block-0 arg_bnds equality path applied to container/tuple-bearing sigs (`interp.rs:1265-1270`) while still being structurally valid.
- 1 block (block 0), argc 1, n_insns 1, body = `OP_RET arg0` (or equivalent minimal return form) so block stream is non-empty and decodable by callee-mode decoder.
- No OP_CALL inside callee (avoids call-graph/arity recursion concerns for the first probe).

This is the smallest "real callee record" target (not an empty placeholder). A zero-arg/zero-ret callee is also possible, but 1-arg/1-ret better exercises arg/ret bound-sig bytes and call-site agreement.

## 2) Exact CBOR wire framing delta

Current dynemit framing (`src/qnlangc-stage1/dynemit.qnl:967-2479`, `frame_inner`): hardcoded envelope prefix constants + dynamic key-6 block bytes + hardcoded tail. Tail end encodes key 8 empty array and key 9 empty array:
- observed tail constants: `612499994682851328` = `0x0880098000000000` (`08 80 09 80 00 00 00 00`) and `9226046049133527040` = `0x8009800000000000` (`80 09 80 00 00 00 00 00`) selected by `isbig` (`dynemit.qnl:2472-2475`).
- semantic CBOR tail fragment: `... 08 80 09 80` = key `0x08` -> empty array `0x80`, key `0x09` -> empty array `0x80`.

1-callee key-9 delta (semantic):
- current: `09 80` (key 9, array of length 0)
- target:  `09 81 84` + callee record elements
  - `09` = UInt key 9
  - `81` = array(1) (one callee record)
  - `84` = array(4) (callee record fields)
  - `00` = UInt callee_id 0 (or `0x01` etc.)
  - arg_bnds bytes = CBOR bytes head + 16 bytes (2 u64 words): `50 <16 bytes>` for 16-byte payload (major type 2, additional info 16)
  - ret_bnds bytes = `50 <16 bytes>`
  - blocks_bytes = CBOR bytes head + N bytes: `58 NN <N bytes>` for 1-byte length form (N <= 255) or short form when N < 24

Byte-layout note (structural, not byte-guessed): total key-9 size grows from 2 bytes (`09 80`) to `2 + 1 + 1 + (1 + 1+16 + 1+16 + 2+N)` for the small-form example = `39 + N` bytes before any larger CBOR head-width adjustments. The envelope's key-6 bytes-string length/heads and surrounding fixed offsets also change because the full framed output shifts; dynemit currently computes `isbig`/head bytes for key-6 block stream length and packs bytes into fixed u64 slots.

## 3) Seed touch map & dataflow

Current dataflow (bounded, no callee):
- `parser.qnl` parses expression binds into node array (`cap(16)` nodes).
- `pipeline.qnl` (`lex_all` cap(24) -> `parse_all` cap(24)/nodes cap(16) -> `emit_program` cap(56)) emits entry instruction word stream only.
- `dynemit.qnl` (`build_words` cap(64), `frame_envelope/frame_inner` cap(80)) frames one entry block stream into key 6 and hardcodes key 9 empty.

Required for real 1-callee emission (minimal):
- **Parser**: represent a callable body/signature (today absent; only expression binds). Minimal hack would bypass parser and inject a fixed callee record in harness; real support needs new parse phase/syntax.
- **Pipeline**: carry callee metadata/bytes separately from entry node stream (new array/struct convention) or expose a second emit path. Current `emit_program` has no callee output.
- **Dynemit**: accept callee record components (arg_bnds bytes/words, ret_bnds, blocks bytes, id) and generalize `frame_inner` tail to emit key 9 array(1)/array(4) + bytestrings. Must handle variable callee bytes length heads and increased total frame length.
- **Cap/B_hat constraints**: cap(24) parser/pipeline stream is unrelated to callee CBOR bytes; main pressure is dynemit frame builder (`cap(64)` build words, `cap(80)` framed words = 640 bytes max) and B_hat/cycle budget. A tiny 1-callee envelope may fit cap(80) frame bytes (640B), but current dynemit logic is fixed-layout and word-packed manually.
- **Test/pins**: any dynemit/pipeline seed byte change requires LF digest repin and Stage-2 B_hat cap recalibration.

## 4) Staged implementation roadmap

- **Phase 2b.1 (harness parity probe, no seed change):** construct a minimal 1-callee CBOR envelope by hand in a test (or via qnlangc reference lowering path), run through both QnIR artifacts (`qnir` + `qnir-py`) to confirm decode/validation/exec acceptance for the chosen callee shape. Exit evidence: exact bytes + PASS/FAIL.
- **Phase 2b.2 (dynemit fixed-template framing, minimal seed change):** add a dynemit-only mode/path that emits one fixed precomputed callee record (constant bytes) while keeping existing entry behavior unchanged for current tests; repin dynemit; add one focused test. No parser/pipeline syntax.
- **Phase 2b.3 (pipeline/parser plumbing, real feature):** define minimal source form for a callable unit, parse signature/body, emit callee block bytes and bound sigs, pass to dynemit, support key-9 array(N). Requires design for cap/B_hat and new tests.

## 5) Decision gate (GO/NO-GO for Phase 2b.1)

GO for Phase 2b.1 only if all are true:
- A minimal 1-callee envelope (scalar arg/ret, 1 block, OP_RET) is accepted by both QnIR artifacts with byte-identical trace/summary parity.
- The callee record bytes are fully specified (no guessed heads/lengths).
- The resulting envelope size fits within dynemit cap(80) framed-byte budget (<=640 bytes) with margin.

NO-GO / defer to design-first:
- If minimal callee requires container/tuple sigs or multi-block control not yet seed-representable.
- If frame-size/B_hat projection exceeds current dynemit caps materially.
- If Phase 2b.2 would require claiming "callee compilation" rather than fixed-template framing.

BOC recommendation: **GO for Phase 2b.1 probe-only (harness, no src/seed edits)** next; **HOLD Phase 2b.2/2b.3** until probe fixes exact bytes and budget.

## Hygiene

- Read-only inspection only; no `src/*`, no tests run, no commits.
- Evidence sources: `src/qnlangc/src/lower.rs:3442-3447,3601`, `src/qnir/src/interp.rs:1235-1305`, `src/qnlangc-stage1/dynemit.qnl:967-2479` (tail constants at 2472-2475), `docs/qnir_calls.md` §8.1.
