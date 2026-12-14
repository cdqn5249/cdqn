---
layout: page
title: QnLang T200 tuple boundary signatures (rtag=3 at OP_CALL/OP_RET)
description: boundary_sig_words emits rtag=3 tuple signatures at callee block-0, key-9 arg/ret, and OP_CALL ret_bnds with scalar/container emission byte-identical; tuple parameters, sole tuple returns, nested tuples, and route-like chains execute end-to-end on both targets; container-inside-tuple stays gate-rejected; src/qnlangc 245/245
nav_exclude: true
---

# T200 — Tuple boundary signatures (`rtag = 3` at OP_CALL/OP_RET)

- Date: 2026-12-14.
- Baseline: `90e27e8413170da7fbe08ba3be3ee9159a5c3daf` (`main == origin/main`, clean; T199 sealed; release `qnir` rebuilt from that source in T199).
- Scope (Tier-1 / F19 strict): `src/qnlangc/src/lower.rs` (helper + four boundary sites only), new `src/qnlangc/tests/t200_tuple_call_sigs.rs`, `src/qnlangc/tests/t195_if_match_control.rs` is **not** edited in this wave (see Verification note), `docs/qnlang.md` (draft.20), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc/src/gates.rs` (verify-only), `src/qnlangc-stage1/*` (disk-only LF normalization of lexer/parser/emit during the final gate, types.qnl kept CRLF, restored afterwards), `src/qnir*`, `docs/qnir*`, `docs/qnlang*` other than the draft.20 sync, `docs/index.md`, glossary. Zero new glossary slugs or term includes (qnlang bijection 50/50 preserved). **Stopped uncommitted for review.**
- Pre-read: T200 preflight (QnIR rtag=3 contract in `dec_bound_sig`/`check_arg_value`/T199 call+ret paths; `sig_words_for_ty`/`block_sig_words` shapes; the four boundary emission sites; gates container-admissibility recursion).

## Design

- **One helper, four sites.** New `boundary_sig_words(ty, scalar_bound)` in `lower.rs`: container layout via `sig_words_for_ty`, else `[rtag] ++ INT_POS(scalar_bound)` with `rtag = 3` iff the resolved type has tuple fields, else the caller's exact legacy scalar words. Applied at callee block-0 `arg_bnds` and key-9 `arg_bnds` (bound = `bound_hi(ty).unwrap_or(MAX)`, identical to the old fallbacks), key-9 `ret_bnds` (scalar bound `1`, preserving the legacy `bnd(1)` bytes for scalar rets), and the `OP_CALL` site (new `callee_ret_sig_words` replacing `callee_container_ret_words`, enclosing `hi` as the scalar bound). `OP_RET` emission (`retc = 1`, tail ref) is untouched: sole tuple values already flow there and T199 binds them. QnLang functions declare one return type, so tuple returns are sole `rtag = 3` returns; multi-return packing remains QnIR-only surface.
- **Sig semantics relied on (unchanged substrate):** the rtag=3 bound word is ignored at binding (`check_arg_value` (3,Tuple) admits any tuple), and tuple member bounds live in the callee's `TUPLE` field declarations, not boundary sigs — so the flat `[3] ++ INT_POS(hi)` form (already used by `block_sig_words` for intra-frame joins) is the correct and complete encoding.
- **Gates unchanged (verified):** tuple params/returns without containers were already admitted (`container_call_admissible` falls through to `!has_container`); container-inside-tuple shapes were already rejected because `has_container` recurses into tuple fields. Both directions are pinned by new tests rather than new gate code.
- **No emitted-byte changes elsewhere:** scalar and container boundary sigs are byte-identical by construction (same words, same bounds); only previously-fatal tuple boundary sigs flip rtag 1 → 3 (same word count).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `90e27e8` clean + pre-reads (QnIR sig contract, four boundary sites, gates admissibility, worked/t198 shapes) | complete | 0 | <300 s |
| SUCCESS | `cargo check --offline --tests` after helper + site edits | compiles (pre-existing warnings only) | 0 | 2.70 s |
| SUCCESS | Targeted `--test t200_tuple_call_sigs` | **5/5** (tuple param both targets, sole tuple ret both targets, nested tuple param, route-like chain both targets, container-in-tuple param+ret gate rejections) | 0 | 4.56 s wall |
| SUCCESS | Adjacent `--test worked --test call_containers --test t198_break_and_module_if` | all PASS (worked 16, call_containers 4, t198 10) | 0 | 3.27 s |
| FAILURE | Full-suite attempt 1 (final gate) | 14 `stage1_emit` pin failures — LF normalization script ran from the wrong workdir and never applied (CRLF disk vs LF pins, unrelated to this diff) | 101 | 22.92 s |
| SUCCESS | Normalize lexer/parser/emit only (types.qnl CRLF pin `be1e5d89` kept; pins re-verified `b768079d`/`39bb0068`/`af1df81a`) + final gate `CARGO_INCREMENTAL=0 cargo test --offline -q` once (540 s cap) | **245/245** (240 prior + 5 new), 0 failed | 0 | 411.06 s wall |
| SUCCESS | Restore CRLF checkout form for lexer/parser/emit | all 8 seed digests/CRLF counts byte-identical; stage1 git-diff empty | 0 | <5 s |
| SUCCESS | Hygiene: `git diff --check`; qnlang bijection 50/50; backticks even; dollar 0 in docs; no BOM; boot ≤ 40 lines | EXIT=0 | 0 | — |

One `FAILURE` event: the first full-suite attempt ran without the seed normalization (wrong-workdir script path), failing only the environmental Stage-1 pin asserts — the same recorded precondition as T181/T191 attempt 1s; corrected and re-run green. No `UNDECIDABLE` events. All processes awaited; exit codes captured unmasked. Note: the t195 guard test needs no edit in this wave (T198 already flipped it to the admitted expectation; it passes unchanged in the full suite).

## Frozen artifacts

Stage-1 seed pins intact (final stage1 git-diff empty). 84/84 QnIR corpus untouched (no `src/qnir*` change; T199 release binary used read-only as oracle). Every previously emitted envelope without tuple-typed boundary signatures is byte-identical (call_worked 1320 B pin, qs_qlog budgets, and all seed pins green in the full suite). QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried

- Zoom-typed boundary values have no QnLang type surface (zoom is a value form only) and remain rejected at QnIR boundaries per draft.36.10.
- Tuple-typed block-argument joins already worked via `block_sig_words` (T191); T200 only aligns the four frame-boundary sites with that form.
- Multi-return (`retc >= 2`) packing remains QnIR-only: QnLang functions declare a single return type, so no source construct emits it.
