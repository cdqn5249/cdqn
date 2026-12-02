---
layout: default
title: T70 — Primitive trace and cause default on --eval-cbor
nav_exclude: true
---

# T70 — Primitive trace and cause by default on `--eval-cbor`

**Scope (F19):** only `src/qnir/`, `src/qnir-py/`, and `docs/logs/qnir/` touched. `src/qnlangc*`, spec docs, frozen CBOR encodings, and golden transcripts unchanged.

## What changed

- `src/qnir/src/interp.rs`: `RunOutcome` now carries `trace: Vec<TraceEntry>` and `cause: String`. `FatalErr` carries `reason: &'static str`. Every transition (normal, HALT, fatal/rejection, fuel-backstop, admission refusal) records a `TraceEntry` with `step`, `prog`, `pc`, opcode tag, `io_ids`, output summary, charge/refund, events, receipt ids, and pre/post P1 prefixes. `fatal_reason` is set at each rejection site instead of being discarded inside `Err(FatalErr)`.
- `src/qnir/src/main.rs`: `--eval-cbor` now prints `cause:`, one `trace[...]` line per transition, and `receipts: ...` by default on both `SUCCESS` and failure, while retaining all existing summary lines. Malformed envelopes print `cause: E_WIRE_MISMATCH (...)`.
- `src/qnir-py/qnir_ref.py`: matching `trace`/`cause` in `Machine`/`pack`, default `--eval-cbor` output aligned with Rust, including wire-error cause.

## Verification

- `cargo test --offline` in `src/qnir/`: 29 passed, 0 failed (25 unit + 2 nested-frame + 2 new trace/cause), 3× exit 0.
- `python3 src/qnir-py/qnir_ref.py docs/qnir_goldens.md`: PASS (51/51 X, F27/F6/C/K/B PASS).
- Read-only `cargo test --offline` in `src/qnlangc/`: 75 passed, 0 failed.
- Rust and Python `--eval-cbor` trace/cause output aligned (`nested_frame_two.cbor`).

## Git

Pre-commit HEAD before this wave: `c071085dedd8ced840f01861f364e44bda2bbeb6`.
