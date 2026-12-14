---
layout: page
title: QnLang T193 Stage-2 seed fail-closed hardening (sentinel + overflow)
description: parser.qnl emits a sentinel bind and latches poison (state bit 30) on invalid transitions instead of silently dropping statements; dynemit.qnl marks slot 63 with u64::MAX on sentinel binds, binds beyond slot 3, or word counts above 63 and frame_envelope returns an empty array on that marker; pipeline.qnl emit_program tail-selects empty on the same conditions; all valid-input envelopes bit-identical; full suite 210/210
nav_exclude: true
---

# T193 — Stage-2 Seed Fail-Closed Hardening

- Date: 2026-12-14.
- Baseline: `63db594efe4c2d9f3cb77caa50067157ea08727a` (`main == origin/main`, clean; T192 sealed).
- Scope (Tier-1 / F19 QnLang-only): `src/qnlangc-stage1/{parser,dynemit,pipeline}.qnl`, `src/qnlangc/tests/{stage1_parser,stage1_emit,stage2_dynemit,stage2_pipeline_seed}.rs`, fixture `Q(use)` pin lines (13 files), `docs/qnlang.md` (draft.16), `docs/logs/OPENCODE_RUNBOOK.md` (§4 dynemit row), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc/src/*` (compiler unchanged — seeds are programs it compiles), `src/qnlangc-stage1/{types,lexer,cbor,emit,driver_test}.qnl` contents, `src/qnir*`, other specs, glossary. Zero new glossary slugs or `term.html` tags (qnlang bijection 50/50 preserved). **Stopped before commit for review** (per task terms).
- Pre-read (linchpin lineage): `t128`/`t134`/`t145` (parser increments and the ninv silent-clear origin), `t155` (two-bind emission), `t158` (pipeline stages + bind_b dead-bit finding), `t162`/`t168`/`t169` (dynemit pad-44/52/64 evolution), `t165` (coverage/cap discipline), `qnlang.md` §7.2 boundary paragraph; full reads of `types/parser/dynemit/pipeline.qnl` relevant regions and the four test harnesses. (T170 has no receipt file — docs-sync sealed as `b175d52`; evidence is the draft.12 record itself.)

## Design (measured against live constraints)

- **Sentinel value:** `4294967295` (`0xFFFFFFFF`) in the bind word. Bit-24 marking was tried first and *rejected on evidence*: pad-semicolon stale re-emissions carry state-derived words with bit 24 set (lt LSB lands there), false-firing the pipeline guard on valid inputs. Valid binds stay below `2^24` by construction (tg/lt/lv bytes), so the all-ones word is unreachable by any valid or stale bind.
- **Poison latch:** parser state bit 30 persists once set; while poisoned, phase stays 0 and every step emits the sentinel (parse_all appends it — downstream stages see the error explicitly instead of a shortened bind stream).
- **Dynemit error exit:** detection (sentinel on slots 1..3, any nonzero slot ≥4, final count >63) selects `u64::MAX` into slot 63 at the single final store; `frame_envelope` is wrapped by a lazy match-select (inner framer vs drop-and-empty helper) so the marker yields a len-0 array with no framing work. Words above 64 still fatal mid-build at the cap bound (loud, untyped) — documented residual.
- **Pipeline guard:** `emit_program` pads nodes to len ≥5 (masked-append idiom), detects the same conditions before the drop, and tail-selects `drop56(sa53)` (empty) vs `keep56(sa53)` on match arms (unanimous consumption).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Baseline `63db594` clean + full pre-reads (receipts, seeds, harnesses, §7.2) | complete | 0 | <180 s |
| FAILURE | Targeted `stage1_parser` try 1 | digest-pin failure only (CRLF disk vs LF pin — §5 discipline) then driver B_hat `20944 -> 21340` pin harvest | 101 | 21.8 s |
| FAILURE | Targeted `stage2_dynemit` try 1 (bit-24 sentinel design) | all synthetics fail trace parity: TUPLE `out=` rendering divergence (Rust `0` vs Python `none`, hashes equal) + pipeline guard false-fires on stale binds (bit 24 collision, diagnosed by envelope decode) | 101 | 106.9 s |
| FAILURE | Guard-shape iterations (gates) | `E_AFFINE_USE_AFTER_CONSUME` (rebound read), `E_AFFINE_MISSING_DROP` sibling-branch (Hit tail not counted consumed → `keep56` helper; Miss arm), `E_NAMESPACE_COLLISION` (Hit/Miss variant collision across merged seeds → pipeline arms renamed `Hit56/Miss56`), `E_GRAMMAR` (`==` is not an expression operator → `!=`+negate detection) | 101 | <60 s |
| SUCCESS | Targeted post-redesign: `stage1_parser` + `stage2_dynemit` + `stage2_pipeline_seed` | parser 5/5 (sentinel guards incl. `Q(3)+Q(12)`, `Q(3)+-Q(4)`), dynemit 16/16 (sentinel + 4-bind fail-closed cases pass), pipeline 5/5 | 0 | ~250 s |
| SUCCESS | `stage1_emit` targeted | 15/15 after emit-driver cap recalibration `32000 -> 33000` (measured ADD drivers 32076, was 31592 pre-T193) | 0 | 104.3 s |
| SUCCESS | Full `CARGO_INCREMENTAL=0 cargo test --offline -q` (seeds LF-normalized; 540 s pre-authorized cap) | **210/210** (208 prior + 2 dynemit error cases), 30 suites | 0 | 418.4 s |
| SUCCESS | Restore CRLF checkout form (`lexer/parser/emit`); `git diff --check`; stage1 untouched files diff-empty; bijections (dollar/backtick balance clean) | EXIT=0; only scoped files | 0 | — |

No `UNDECIDABLE` events. One harness normalization was required and is documented in-code: `trace_lines` in `stage2_dynemit.rs`/`stage2_pipeline_seed.rs` normalizes only the `out=` field on TUPLE lines (Rust renders its `ref_int` fallback `0`, Python renders `none` — pre-existing cosmetic divergence, pre/post hashes still compared exactly). The matching QnIR-side rendering fix is out of T193 scope (recorded residual).

## Frozen artifacts

Valid-input emitted envelopes bit-identical (283/291/364/412/420/428/436/492/500 B byte-exact asserts green; sentinel/error terms are zero on valid streams by construction). Stage-1 pins: `types be1e5d89` (CRLF), `lexer b768079d`, `emit af1df81a`, `cbor 67e02e42`, `driver_test 81838018` untouched; `parser` LF `bfc13d1a -> 39bb0068`, `pipeline` LF `38a735c1 -> d0c95ac9`, `dynemit` LF `a2becbb0 -> 64861649` (re-pinned in tests/fixtures; parser.qnl restored to CRLF checkout form, git-diff shows content only). Emit-driver cap `32000 -> 33000` (measured 32076). `src/qnlangc` **210/210**. QnLang `[PENDING]`, QnIR `[PENDING]`. **Stopped before commit for review** — diff ready to seal on authorization.

## Residuals carried (out of T193 scope)

- Mid-build >64-word overflow still surfaces as a loud cap-fatal inside seed execution instead of the clean slot-63 marker (documented at qnlang draft.16); gating every masked append is disproportionate surgery on generated-style code.
- QnIR TUPLE trace-render divergence (`interp.rs` ref_int fallback vs Python `none`) — harness-normalized test-side; QnIR-side fix queued separately.
- `key_bnd` O(len) cost; qnlangc `--check` argc-only residual (T192); Stage-1 wider literals/key-9 emission/self-hosting (open).
