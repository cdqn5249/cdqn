---
layout: page
title: QnLang T205 parse_all short-stream padding and via-stream sentinel parity
description: Fix for the pipeline.qnl parse_all out-of-bounds on short token arrays (tlen <= 7) via twelve unrolled guarded pad appends before the terminator append; via-stream sentinel E2E (3++4 -> empty words) and short-valid parse parity in both QnIR artifacts; pipeline LF pin 40a05d33; src/qnlangc 253/253
nav_exclude: true
---

# T205 — `parse_all` short-stream padding + via-stream sentinel parity

- Date: 2026-12-15.
- Baseline: `47ce0916cc83077d6a8dfd798090dae3e7ae936d` (`main == origin/main`, clean; T204 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc-stage1/pipeline.qnl` (parse_all pad only; LF file, pin re-harvested), `src/qnlangc/tests/stage2_pipeline_seed.rs` (two additive tests + measured-B_hat comment refresh; T204 nodes-boundary test intact), `src/qnlangc/tests/stage2_dynemit.rs` (`PIN_PIPELINE_LF` const only; `dp_cap` unchanged, see below), `docs/qnlang.md` (draft.23), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc/src/*`, `src/qnlangc-stage1/{types,lexer,parser,emit,cbor,driver_test,dynemit}.qnl` (disk-only LF normalization of lexer/parser/emit during the final gate, types.qnl kept CRLF, restored afterwards), `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary. Zero new glossary slugs or term includes (qnlang 50/50 preserved). **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): T205 read-only preflight (trace-pinned root cause); `pipeline.qnl` lex pad chain (lines 30–179) and parse_all (183–211); `stage2_pipeline_seed.rs` harness; `stage2_dynemit.rs` pins/dp_cap sites.

## Root cause (trace-verified in preflight, confirmed in implementation)

The fatal was `arr_get(toksx, j)` in `parse_all`'s fixed `[Q(1)..<Q(13)]` fold at `j == arr_len(toksx)`: the fold requires `tlen >= 12`, but `lex_all`'s pad chain only fires for deficits 1–4, so short streams (`tlen <= 7`) walked off the end. Poison state packing, sentinel value bounds, and cap-16 capacity were all uninvolved (a short valid stream faulted identically). Pre-fix `3++4` trace: five completed `parse_step` calls, sentinel append at `len=5`, `CONST 6`, then fatal `ARR_GET` (trace 4871, pc 194).

## Implementation note (deviation from the scoped fold shape, semantics identical)

The scoped `[0..<12]` pad *fold* was implemented first and rejected twice on evidence: (1) gates `E_AFFINE_MISSING_DROP` — the fold-source container `toks` is outstanding (the `lex_all` post-fold `Q(drop)(srcb)` idiom fixes the gate); (2) with the drop added, fold lowering materializes an implicit `arr_get(toks, k)` source fetch per iteration, which faults at k=5 on the very short array being padded (trace 3429). Shipped shape: twelve unrolled guarded append blocks (the `lex_all` pad-chain idiom) — `arr_set(acc, arr_len(acc) * (arr_len(acc) < 12), Q(0))` — appends while short, overwrites slot 0 with 0 at length ≥ 12. For every previously admitted stream the padded array is byte-identical (slot 0 is 0 by `lex_all` invariant; ln 8–11 already padded by lex), so all valid-path envelopes are bit-identical. `parser.qnl` untouched.

## Changes

- **Seed (`pipeline.qnl`):** twelve pad blocks + terminator append re-pointed at the padded array in `parse_all`. New LF digest `40a05d331b81645e7f4371008d4ba00e7d321e34bcac68c2da812adbfb22f465` (was `d0c95ac9…`); `PIN_PIPELINE_LF` updated in `stage2_dynemit.rs` (the only hardcoded dependent; pipeline_seed computes its pin live). Measured pipeline driver `B_hat` 38356 (was 35956; bound 40000 unchanged, comments refreshed). Dynemit e2e shape probe measured `B_hat` 48028 — under the existing 60000 `dp_cap`, so **no recalibration** (16/16 suite pass confirms).
- **Tests (`stage2_pipeline_seed.rs`):** `pipeline_short_invalid_stream_sentinel_empty_parity` — `3++4` through lex/parse/emit selects empty (`arr_len(words) == 0`), exact key/trace parity, lower==QnIR `B_hat`, both artifacts. `pipeline_short_valid_parse_parity` — `3+4` completes all twelve parse steps, `arr_len(nodes) == 2`, exact parity (parse boundary scope; see residual).
- **Docs (`qnlang.md` draft.23):** Revision Record + §7.2 closure paragraph (root cause, pad design incl. fold-fetch rejection, digest update, `3+*4` observation). Bijection preserved.

## Advisory probe (no test asserted)

`3+*4` through the full pipeline post-fix: `SUCCESS`, `arr_len(words) == 0` (CLI probe, B_hat 38348). The `*` in pending-plus phase takes the parser pending-bad invalid path (`pendbad`), so the sentinel lands in slot 2 and `emit_program` selects empty. Recorded here and in draft.23 §7.2; `parser.qnl` unchanged, no test asserts on this stream.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `47ce091` clean + pre-reads (pipeline 1–214, both harnesses, dynemit pin/dp_cap sites) | complete | 0 | <120 s |
| FAILURE | Pad fold try 1 (scoped shape): targeted sentinel test | gates `E_AFFINE_MISSING_DROP` (`toks` outstanding, fold source) | 101 | 1.4 s |
| FAILURE | Pad fold try 2 (+ post-fold drop): targeted sentinel test | gates pass; runtime fatal `arr_get(toks,5)` implicit fold source fetch (trace 3429) — design pivot to unrolled blocks | 101 | 6.56 s |
| FAILURE | Unrolled pads v1: `pipeline_short` pair | sentinel via-stream **passed**; short-valid emit_program driver fataled in template `ARR_SET` (parse completed 12 steps) — optional test rescoped to parse boundary | 101 | 46.79 s |
| SUCCESS | Rescoped pair (`pipeline_short*`) | **2 passed** (sentinel-empty + short-valid parse parity, both artifacts) | 0 | 48.74 s test time |
| SUCCESS | `--test stage2_pipeline_seed` full file (150 s cap) | **8/8** (6 prior + 2 new) | 0 | 101.35 s test time |
| SUCCESS | `--test stage2_dynemit` (240 s cap) | **16/16**; new pipeline pin accepted; `dp_cap` 60000 not exceeded (probe 48028) | 0 | 168.71 s test time |
| SUCCESS | CLI probes (temp-only): add34-shaped driver B_hat; `3+*4` advisory | B_hat 38356 (cap 40000); `3+*4` SUCCESS arr_len 0 | 0 | <180 s |
| SUCCESS | Final gate: LF-normalize lexer/parser/emit only (types.qnl CRLF kept), `CARGO_INCREMENTAL=0 cargo test --offline -q` once (540 s cap) | **253/253** (251 prior + 2 new), 0 failed | 0 | 455.2 s wall |
| SUCCESS | Restore CRLF checkout form for lexer/parser/emit | all other seed digests/CRLF counts byte-identical; only `pipeline.qnl` modified in stage1; all pins intact (parser `39bb0068` unchanged) | 0 | <5 s |
| SUCCESS | Hygiene: `git diff --check`; qnlang bijection 50/50; backticks even; dollar 0 in docs; no BOM; boot ≤ 40 lines | EXIT=0 | 0 | — |

Three `FAILURE` events, each fixed by the recorded pivot (fold-source gate, fold source-fetch fatal, optional-test rescope). No `UNDECIDABLE` events. All processes awaited; exit codes captured unmasked.

## Frozen artifacts

`parser.qnl` LF pin `39bb0068…` unchanged (no stage1_parser fixture churn); lexer/emit/types/cbor/dynemit byte-identical. No `src/qnlangc/src/*` change. 84/84 QnIR corpus untouched. QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried

- **`emit_program` degenerate template fatal** (newly recorded): a short valid stream's parse result (single bind, missing second bind) fatals in the template word build (`ARR_SET` past the sequential append point) instead of selecting a clean outcome — template robustness follow-up, out of T205 scope (valid-path bytes must not move).
- **`3+*4` pending-bad path** (advisory only): post-fix selects empty via `pendbad`; whether `*` should be a valid pending operator is a `parser.qnl` semantics question for a future task, not asserted anywhere.
- **LoopExit affine reconciliation:** medium-high gates effort, no current consumer shape blocked — deferred.
- **Stage-2 expansions:** ≥100-digit operands and key-9 emission remain the larger increments; runbook §6 batching triggers when either is selected.
