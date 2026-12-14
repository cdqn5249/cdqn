---
layout: page
title: QnLang T191 intra-frame block-argument container signatures (rtag = 2)
description: Option-A lowering fix - begin_block now takes encoded sig words; container-typed intra-frame block arguments (loop carries and tail, fold accumulator, match/load joins) emit rtag=2 via sig_words_for_ty, and unbound container carries are excluded from loop headers; closes both T190-Q3 failures with scalar/tuple bytes bit-identical and all Stage-1 pins intact
nav_exclude: true
---

# T191 — Intra-frame block-argument container signatures

- Date: 2026-12-13.
- Baseline: `a8cae35932ee3714813de371791facb2d7c79b41` (`main == origin/main`, clean; T190 sealed; QnIR `--release` binary fresh from T190).
- Scope (Tier-1 / F19 QnLang-only): `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/loop_lowering.rs`, `src/qnlangc/tests/fold_lowering.rs` (worked.rs untouched), `docs/qnlang.md` (draft.14 additive), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc/tests/t182_gate14_affine.rs` (passes unmodified), `src/qnlangc-stage1/*` contents/pins, `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary. **Stopped before commit for review** (per task terms; no commit/push performed).
- Pre-read (linchpin lineage): receipts `t117`/`t120` (arity-1 joins), `t139`/`t140` (loop/fold carried edge args), `t142` (callee load), `t144` (recursive syntactic carried collection), `t150` (`sig_words_for_ty` boundary-only), `t181` (in-DP, bytes unchanged), `t182` (carried-version affine exemption); this session's read-only preflight (root-cause envelope decode) and T190 Q3 record; `docs/qnir_calls.md` §8.2.1 (draft.36.8 intra-frame positions).

## Root cause (preflight-proven)

`begin_block` could only serialize `[rtag] + INT_POS(bound)` scalar/tuple sigs, and every intra-frame derivation used tuple-or-scalar rt_tags with `bound_hi` falling back to `u64::MAX` for containers. Loop-carried container versions (dead carries in both failing shapes: the body reads the dominating pre-loop sid, never the carried arg) were declared `('scalar', 1, u64::MAX)` — silently bound as opaque `0` pre-T188, typed-rejected post-T188. Gates already admit the carried-version shapes (T182); only the emitted sigs were wrong.

## Change (`src/qnlangc/src/lower.rs` only)

1. **`begin_block` takes `Vec<Vec<u64>>`** encoded sig-word entries (passed through verbatim). New `block_sig_words(ty, hi)` helper: `sig_words_for_ty` (rtag=2 layout) when the declared type resolves to `Q(array)`/`Q(table)`, else the legacy `[rtag] + INT_POS(hi)` form (tuple → 3, else → 1) — byte-identical for every scalar/tuple site.
2. **All six intra-frame sites** route through the helper: fold BR header+join (acc), loop header carried binds + exit-join tail, load join, match join. Unsupported shapes never reach a malformed sig: gates remain the rejection point for nested/non-scalar containers (unchanged diagnostics), and any container shape that does reach lowering now gets a well-formed rtag=2 sig instead of a scalar lie.
3. **Header exclusion for unbound container carries:** a carried bind with no pre-loop ref and a container type has no valid header-init value (the body binds it before any read), so it is excluded from header arguments only — preheader/latch true edges and loop-entry refs use the filtered set; latch, exit-join, and join-ref restoration still carry all binds with rtag=2 sigs. Scalar unbound carries keep their legacy c0-init header slots, so scalar/tuple emission (and every pin) is bit-identical, and the hard-coded T182 bound 394 is preserved exactly. (An earlier fresh-`ARR_NEW`-init variant was rejected in-task: it charged +8 U and broke that pin.)

## Tests

- Fixed unmodified: `loop_lowering::loop_in_callee_multiblock_parity`, `t182_gate14_affine::affine_loop_local_create_drop_clean` (both were FAIL at T190-Q3).
- New `loop_lowering::loop_carried_container_live_carry_parity`: callee-local container rebound in-loop (carried-version shape), joined version read live after the loop (`arr_get` = 10), Rust==Python parity + B_hat agreement, both targets.
- New `loop_lowering::match_container_result_join_parity`: multi-block match returning a container across the join (both arms consume via helper call), live `arr_get` after, both targets.
- New `fold_lowering::fold_container_accumulator_br_parity`: BR fold with container accumulator under `dcc_loop_1`, folded version read live after the loop, both targets.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Baseline verify `a8cae35` clean + release fresh; pre-reads (receipts above, lower.rs sites, envelope decode of the T190 failure) | complete | 0 | <120 s |
| FAILURE | Targeted try 1 (sig-words refactor, fresh-init variant) | compile errors (`E0277` Copy on cloned sig words, then `E0502` closure-capture borrow) fixed by `cloned()` + sig precompute; then `loop_in_callee` still ETC (scalar c0 init into rtag=2 header arg) and t182 hard-coded `394 != 402` under the fresh-init variant | 101 | <60 s |
| FAILURE | New-test shapes try 1–3 | gates shape errors diagnosed exactly (`E_AFFINE_USE_AFTER_CONSUME` on rebound read; `E_AFFINE_MISSING_DROP`; `E_NAMESPACE_COLLISION` from ground metric name `m`) — reshaped to the admitted carried-version/helper forms, no gate semantics touched | 101 | <30 s |
| SUCCESS | Targeted: `--test loop_lowering --test fold_lowering --test t182_gate14_affine --test fold --test call_containers` | loop 8/8, fold_lowering 6/6, t182 15/15, fold 4/4, call_containers 4/4 | 0 | 4.7 s |
| FAILURE | Full suite run 1 (seeds still CRLF on disk) | 14 `stage1_emit` `E_DIGEST_MISMATCH` (expected LF pin `b768079d`, actual CRLF disk sha `4ebe4c77`) — runbook §5 discipline not yet applied; environmental, unrelated to the diff | 101 | 20.5 s |
| SUCCESS | LF-normalize `lexer/parser/emit.qnl` in place (types.qnl untouched) + full `CARGO_INCREMENTAL=0 cargo test --offline -q` (450 s cap) | **204/204** (201 prior + 3 new), 29 suites | 0 | 383 s |
| SUCCESS | Restore CRLF checkout form in place; `git status -- src/qnlangc-stage1` empty (disk shas back to CRLF forms); `git diff --check`; qnlang bijection 50/50, dollar/backtick balance; boot 38 lines | EXIT=0; only scoped files | 0 | — |

Each failure was diagnosed from exact diagnostics/envelope evidence (never code thrashing blind). No `UNDECIDABLE` events. **Stopped before commit for review** — working tree holds the uncommitted T191 diff (lower.rs, two test files, qnlang.md draft.14, this receipt, index, boot) ready for seal on authorization.

## Linked erratum (noted, not mutated)

Audit item A2: `docs/logs/qnlang/t150-call-containers.md:32` labels an exit-101 row `SUCCESS`. Recorded here per task allowance; the sealed T150 receipt is unmutated.

## Frozen artifacts

Stage-1 pins intact (full suite green on LF-normalized seeds; CRLF checkout form restored, stage1 git-diff empty). All scalar/tuple emitted bytes bit-identical (sig-words refactor preserves legacy serialization; header exclusion touches only previously-broken container carries). `src/qnir` 106/106 and Python 84/84 goldens/digests untouched (no QnIR change). QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried (out of T191 scope)

- `key_bnd` O(len) boundary-check cost (QnIR-side, unchanged).
- qnlangc Gate-14 `f_max` argc-only peak-liveness gap (recorded at dcc draft.6, unchanged).
- Stage-1 wider literals/operands, key-9 seed emission, Stage-2 self-hosting (open, unchanged).
