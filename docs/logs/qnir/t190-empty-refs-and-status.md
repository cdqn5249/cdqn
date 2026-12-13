---
layout: page
title: QnIR T190 Python empty-refs fall-through, calls §8.7 status sync, and qnlangc Q3 parity check
description: Removes the Python bind_edge_args empty-refs early return (fall-through to arity/f_max checks symmetric with Rust) plus the enabling corpus-profile f_max/c_max declaration, adds the 0-ref block-0 parity fixture, syncs qnir_calls §8.7 to draft.36.9 (T188 landed), and records the Q3 targeted qnlangc verdicts vs rebuilt qnir --release (t181 PASS; loop_lowering 5/6 with a root-caused qnlangc carry-sig lowering bug exposed by T188)
nav_exclude: true
---

# T190 — Python empty-refs fall-through, §8.7 status sync, Q3 check

- Date: 2026-12-13.
- Baseline: `b26b2740cf9a811448055193366d093271f65909` (`main == origin/main`, clean; T188 sealed).
- Scope (Tier-1 / F19): `src/qnir-py/qnir_ref.py`, `src/qnir/tests/t190_empty_refs_parity.rs`, `src/qnir/tests/fixtures/t190_zero_ref_block0.cbor.b64`, `docs/qnir_calls.md` (draft.36.9 additive status only), this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc*` edits (targeted test runs only, per task §4), no other spec edits, no glossary changes.
- Pre-read: T188 receipt + Candidate-1/B3 audit finding (this session's read-only v0.8 audit, items A1/B3/Q3); `qnir_ref.py` validate/bind sites (`:583`, `:1280`, `:1350`, `:1545`); Rust `validate_exec_edges` load sites + `bind_edge_args`; `qnir_calls.md` §8.7.

## Changes

- **B3 (code):** removed the `if not refs: return` early return at the head of Python `bind_edge_args`. Empty edges now fall through to the exact arity/length check and the `f_max` backstop, symmetrically with Rust (which never had the shortcut). Valid streams are unchanged (arity-0 targets bind empty exactly as before, via the fall-through `active_args = []`).
- **Enabling fix (discovered in-task):** the fall-through exposed that the corpus-declared Python profile (`parse_profile`, qir-prof-golden-2) lacked `f_max`/`c_max` keys (registry profiles carry them; the early return had masked the gap on empty edges). `parse_profile` now declares `c_max=8`, `f_max=64`, matching Rust `golden_profile()`. No corpus outcome changes (84/84 re-verified).
- **A1 (docs):** `qnir_calls.md` bumped to draft.36.9: Revision Record plus an additive §8.7 bullet recording T188 landed (intra-frame transfer implemented; governed-to-scalar rejects typed; wire C1 `Work(E) = 94 U`, `B_hat = 106 U`). The draft.36.8 QUEUED bullet is preserved verbatim as history, superseded for the current context (same pattern as the draft.36.5 bullet).
- **Fixture:** `t190_zero_ref_block0` — entry block 0 declares one scalar argument; body is `CONST` then a 0-ref `JMP` into block 0. Both validators admit the shape statically (legacy block-0 clause); both artifacts now reject typed at bind (`EXPRESSION_TOO_COMPLEX`, `B_hat = 32`, `Work(E) = 24 U`, `n = 2`), byte-identical key lines.

## Q3 verdict (targeted qnlangc vs rebuilt `qnir --release`)

`t181_in_dp_folding`: **5/5 PASS**. `loop_lowering`: **5/6 — `loop_in_callee_multiblock_parity` FAIL** against the rebuilt release binary. Root cause (envelope-decoded, not a QnIR defect): qnlangc's loop lowering threads the rebound container version through the latch as a *dead carry* — callee block 1's second block argument is declared `('scalar', 1, 2^64-1)` while the latch edge (`true_refs = [ADD-result, ARR_SET-result]`) binds the governed `ARR_SET` container into it, and the exit edge carries the same container into block 2's scalar sigs. Pre-T188 the interpreter silently minted opaque `0` into those dead scalar slots (the Candidate-1 silent pass); T188's fail-closed governed-to-scalar rejection now correctly refuses at the first latch traversal (`trace` fatal at callee `(1,4) BR`, `Work(E) = 80 U`). The fix is qnlangc-side (declare `rtag = 2` container sigs for carried container binds, or eliminate dead carries in `lower.rs`) and is queued as a follow-up task; QnIR behavior conforms to semantics draft.8.5.4 / calls draft.36.8 as amended.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Baseline verify `b26b274` clean + Step-0 reads | complete | 0 | <60 s |
| SUCCESS | Anchored patches (Python fall-through; calls draft.36.9 record+bullet) | applied, minimal diffs | 0 | <5 s |
| SUCCESS | Fixture probe (dual-binary key lines) | parity MATCH (32/24/2 ETC both) | 0 | <5 s |
| FAILURE | First Python golden replay after fall-through | `KeyError: 'f_max'` in `run_x_family` (corpus profile lacks the key; early return had masked it) | 1 | 0.4 s |
| SUCCESS | Enabling fix (`parse_profile` declares `c_max=8`, `f_max=64`) + replay re-run | PASS 84/84; K/C/B/F27/F6 modes all PASS; E/trace digests frozen | 0 | 0.4 s |
| SUCCESS | `CARGO_INCREMENTAL=0 cargo test --offline -q` (src/qnir, 90 s cap) | 106/106 passed (105 prior + 1 new T190), 21 suites | 0 | 8.5 s |
| SUCCESS | `cargo build --release --offline` (src/qnir) | finished; release binary fresh for Q3 | 0 | 9.2 s |
| SUCCESS | Q3 targeted: `cargo test --offline -q --test t181_in_dp_folding` (src/qnlangc, read-only) | 5/5 PASS vs rebuilt release | 0 | <2 s |
| FAILURE | Q3 targeted: `--test loop_lowering` | 5 passed, 1 failed (`loop_in_callee_multiblock_parity`, root-caused above: qnlangc carry-sig lowering bug, QnIR correct) | 101 | 0.87 s |
| SUCCESS | Hygiene: `git diff --check`; calls bijection 3/3 (re-verified below); dollar/backtick balance; BOM scan; boot ≤ 40 lines | EXIT=0 (see seal report) | 0 | — |

Two `FAILURE` events: the in-task `f_max` KeyError (fixed in-task) and the Q3 `loop_lowering` failure (out-of-scope qnlangc bug, recorded with root cause; no qnlangc edit made). No `UNDECIDABLE` events.

## Frozen artifacts

84/84 corpus, E (`5a438424…15da`), run trace root (`369ada2b…5866`), K/C/B/F27/F6 verdicts unchanged. Stage-1 pins untouched. QnIR `[PENDING]`, QnLang `[PENDING]`.

## Residuals carried

- **T191 (qnlangc-side):** loop-carried container binds must declare `rtag = 2` sigs (or dead carries eliminated) in `lower.rs`; until then `loop_in_callee_multiblock_parity` fails against fail-closed QnIR by design.
- `key_bnd` O(len) boundary-check cost (unchanged).
- qnlangc Gate-14 `f_max` argc-only peak-liveness gap (unchanged, recorded at dcc draft.6).
