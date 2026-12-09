---
layout: page
title: QnLang T125 Stage-1 multi-digit parser increment — blocked by pre-existing T123 f_max incompatibility
description: Bounded multi-digit accumulation in parse_step was implemented and gates/lower-clean, but Stage-1 suites already fail at baseline (d7801f0) because T123 full frame-live f_max counts lex2/parse_step at 150/~136 live values vs f_max=64; changes reverted
nav_exclude: true
---

# T125 — Bounded multi-digit decimals in Stage-1 `parser.qnl`: BLOCKED, changes reverted

- Date: 2026-12-09.
- Baseline: `d7801f0013537aa91ee24488900646c644ef0214` (`main == origin/main`, clean; T124 sealed).
- Scope attempted (F19 QnLang-only): `src/qnlangc-stage1/parser.qnl`, `src/qnlangc/tests/stage1_parser.rs`, `src/qnlangc/tests/stage1_emit.rs`, `src/qnlangc/tests/fixtures/stage1_parser.qnl`, `stage1_emit*.qnl` (+new `stage1_emit_42.qnl`), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc/src/*`, no `types/lexer/emit/cbor.qnl` content edits, no QnIR files. **All source/test/fixture edits were reverted after the block was proven pre-existing; this receipt + index + context-boot notes are the only retained changes.** No commit or push.

## Verdict

**FAILURE (blocked outside T125 scope).** The Stage-1 test suites targeted by T125 already fail at baseline `d7801f0`, before any T125 edit, for a reason T125 is forbidden to fix: T123's full frame-live-value `f_max` enforcement counts every defining instruction in a callee frame, and the Stage-1 library callees exceed the cap by >2×.

| Callee (envelope `qir-prof-ext-bootstrap-1`, `f_max=64`) | Frame live values (measured) | File allowed in T125? |
|---|---:|---|
| `lex2` (`lexer.qnl`) | **150** | **No — forbidden** |
| `parse_step` (`parser.qnl`, HEAD) | **~136** (153 with the T125 accumulation ops) | Yes |

Every Stage-1 driver envelope is therefore `REJECTION_BY_GATEWAY` at `--eval-cbor` regardless of the parser increment. Fixing it requires one of: (a) refining T123's live definition to true simultaneous liveness (QnIR scope), (b) splitting `lex2` **and** `parse_step` into ≤64-live callees (requires editing forbidden `lexer.qnl`), or (c) a profile/spec change to `f_max`. None is in T125 scope, so per the Hard 2-Try STOP gate the edits were reverted rather than sealed red.

## Baseline failures (all pre-existing, reproduced before/at HEAD)

1. **EOL layer.** On a fresh autocrlf checkout, `lexer.qnl`/`parser.qnl` are CRLF on disk; raw SHA-256 (`4CE46403…`/`8E9ABC2E…`) ≠ LF pins (`172b2f86…`/`022b8434…`), so the digest-pin asserts fail before any logic runs. Disk-only LF normalization (empty `git diff`, `diff --quiet` EXIT=0; T120 precedent) makes the pins match. Noted for the follow-up task: re-pin from LF bytes and keep the files LF on disk while testing.
2. **`f_max` layer.** `--test stage1_lexer` at HEAD (untouched by T125): 1 passed / 3 failed, all `outcome: REJECTION_BY_GATEWAY` (callee `lex2` live=150 > 64). `--test stage1_parser` with only the EOL layer normalized and HEAD `parser.qnl` restored (bisect): gates pass, exact `B_hat=15640` passes, then fails at the `SUCCESS` assert with `REJECTION_BY_GATEWAY` (callees=2: lex2=150, parse_step≈136).

## What T125 implemented (reverted; recorded for the follow-up)

Accumulation in `parse_step`: digit-at-phase-1 term `t1n = isnum*p1` stays in phase 1 and folds into the biased 8-bit `lv` as `lv' = (48 + ((lv−48)·10 + (tp−48))) & 255`, `keep4` untouched (mutually exclusive: `t1n` needs digit token at ph1, every `keep4` term needs a different token class or phase). Two hard-won formulation details:

- **No subtraction.** The obvious `lv − Q(48)` / `tp − Q(48)` formulation is gates-clean in the malformed driver but the mod-256 additive form `((lv+208)&255)`, `((tp+208)&255)` is the one to reuse — identical results mod 256, no negative bound ranges anywhere (`lvb` 208..463, `lvm10` ≤2550).
- **Never name a bind `acc`.** Naming the masked accumulator `acc` collided with the drivers' fold accumulator variable in the gates' name-keyed type inference and produced three bogus `E_BOUND_OVERFLOW … Q(array)<T,cap(N)> … UInt { bits: 64 }` diagnostics at the lex-fold `arr_len/arr_get/arr_set` sites (driver lines 24/25/38). Renaming to `accv` cleared gates completely. (A diagnostic-printing improvement to the `stage1_parser.rs` driver-gates assert was used for harvesting and reverted with the rest.)

With those details, the increment is **gates- and lower-clean**: driver `B_hat` moved `15640 → 16324` (+684, exact pin harvested from the assert output), `PIN_PARSER` recomputed over LF bytes at each step (`07dae101…` SUB/acc version, `85cf7452…` mod-256 version, final `accv` version `09b546f1…`), `stage1_emit.rs` generalized `digit: char → &'static str` with a `"42" → 291` variant, and a 5th fixture `stage1_emit_42.qnl` (cap(14) byte array, extra digit store `52,50`, lex fold `[1..<14]`, parser fold unchanged) was generated. The emit pin test (`emit_is_a_pure_library_with_exact_digest_pin`, incl. the new fixture's pins) **passed**. Every execution-level assert then failed identically to baseline: `REJECTION_BY_GATEWAY` — the accumulation logic itself was never reached by the interpreter.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | baseline `git rev-parse HEAD`/`origin/main` at `d7801f0`, clean, `git diff --check` | clean | 0 | not timed |
| SUCCESS | read-only re-read of `parser.qnl`, `stage1_parser.rs`, `stage1_emit.rs`, all `stage1_*.qnl` fixtures, index, context boot | complete | 0 | not timed |
| SUCCESS | disk-only LF normalization of `lexer.qnl`/`parser.qnl`/`stage1_parser.qnl` | raw hashes match LF pins; `git diff` content empty (`--quiet` EXIT=0) | 0 | not timed |
| FAILURE | attempt 1: `cargo test --offline -q --test stage1_parser` (180 s cap) | 1 passed / 2 failed: driver gates `E_BOUND_OVERFLOW` ×3 at driver 24:3/25:3/38:3; malformed `REJECTION_BY_GATEWAY` | 101 | 2.98 s |
| FAILURE | baseline: `cargo test --offline -q --test stage1_lexer` (untouched files) | 1 passed / 3 failed, all `REJECTION_BY_GATEWAY` — pre-existing T123 incompatibility proven | 101 | 0.95 s |
| SUCCESS | frame-live measurement on leftover envelopes (Python ref `frame_live_values`) | lex2=150, parse_step=149 (SUB version), `f_max=64` | 0 | not timed |
| FAILURE | attempt 2: single array-driver test with diagnostic-printing gates assert | same 3× `E_BOUND_OVERFLOW` (24:3/25:3/38:3) harvested verbatim | 101 | 1.47 s |
| SUCCESS | bisect: HEAD `parser.qnl` + old fixture pin restored | gates pass, `B_hat=15640` passes, fails only at `SUCCESS` assert (`REJECTION_BY_GATEWAY`, callees=2) — diag caused by the T125 edit, gateway failure pre-existing | 101 | not timed |
| FAILURE | attempt 3: mod-256 ADD formulation (no SUB) | identical gates diag — SUBs exonerated | 101 | 1.25 s |
| FAILURE | attempt 4: rename accumulator bind `acc → accv` | gates pass; failure moves to exact pin `Some(16324) ≠ Some(15640)` — name collision confirmed | 101 | 1.39 s |
| SUCCESS | pin update `15640 → 16324` (both assert sites) | — | 0 | not timed |
| FAILURE | attempt 5: full `--test stage1_parser` | 1 passed / 2 failed, both `REJECTION_BY_GATEWAY` at the same asserts as HEAD bisect (array `:140`, malformed `:91`); parse_step live now 153 | 101 | 1.21 s |
| FAILURE | attempt 1: `cargo test --offline -q --test stage1_emit` (330 s cap) | 2 passed (incl. digest-pin test with new `PIN_PARSER` + 42-fixture pins) / 1 failed: round-trip `REJECTION_BY_GATEWAY` at `:323` after gates/lower/`B_hat≤25000` passed; callees=24 | 101 | 1.52 s |
| SUCCESS | revert all T125 source/test/fixture edits; restore `lexer.qnl` CRLF checkout form | `git status` clean at `d7801f0`; `git diff --check` EXIT=0 | 0 | not timed |

The full `src/qnlangc` suite (600 s gate) was **not run**: targeted suites already prove it red at baseline (stage1_lexer/stage1_parser/stage1_emit), and every other qnlangc suite was last verified green at T124 (`--test bootstrap` 12/12, `--test calls` 5/5 at T123) with no `src/qnlangc/src` changes since T120.

## Follow-up (required before T125 can land)

One of, in a new task with its own scope: (a) T123 successor refining frame-live counting to simultaneous liveness in QnIR (Rust+Python, ` ImplicitDeps = 0` permitting); (b) split `lex2` and `parse_step` into ≤64-live callees (edits `lexer.qnl` + `parser.qnl`, helper-call packing, depth ≤ `c_max=8`) and re-apply the accumulation above verbatim (mod-256 ADD form, no bind named `acc`, LF pins, `B_hat 15640→16324` for the parser driver); or (c) profile/spec adjudication raising bootstrap `f_max`. Until then Stage-1 multi-digit — and the Stage-1 suites generally — stay red at any HEAD ≥ T123.

## Frozen artifacts

No QnIR file was touched; corpus/digests were not re-run in T125 (nothing to re-verify — tree restored byte-clean at `d7801f0`, verified by empty `git status`/`git diff --check`). QnIR `[PENDING]`, QnLang `[PENDING]`. No commit or push.
