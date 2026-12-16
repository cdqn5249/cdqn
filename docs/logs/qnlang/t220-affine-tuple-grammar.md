---
layout: page
title: QnLang T220 affine tail-transfer rules, tuple-container rejection, grammar precedence
description: Gates now reject governed-container elements in local tuple constructions (E_UNSUPPORTED_TUPLE_CONTAINER); qnlang draft.33 states the implemented affine tail/break consumption rules, loop-tail threading, halt_with arm participation, and single-operator grammar precedence, closing Deep Review v0.9 Q1a/Q1b/Q1c/Q2/Q3
nav_exclude: true
---

# T220 — Affine tail-transfer rules, tuple-container rejection, grammar precedence

- Date: 2026-12-16.
- Baseline: `6984ea49a58a6a2754bc647903e5e0f7378f7da2` (`main == origin/main`, clean; T219 sealed first under the standing check-last-sealing rule).
- Scope (F19 strict): `src/qnlangc/src/gates.rs`, new `src/qnlangc/tests/t220_affine_tuple_grammar.rs`, `docs/qnlang.md` (draft.33), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer-level updates only). Forbidden untouched: `src/qnlangc-stage1/*` (seeds byte-identical; temporary LF normalization for spot checks restored byte-exact), `src/qnlangc/src/lower.rs` and `parser.rs` (read-only inspection), `src/qnir*`, other specs, glossary. **Stopped uncommitted for review.**
- BOC draft rationale: with A-class items closed by T217-T219, the next severity-by-coupling item is the Q1 cluster — local container-in-tuple admitted silently packing the opaque handle 0 (wrong-value hazard, one gates check, ΔW = 0) — with Q2/Q3 spec alignments in the same file at near-zero coupling.

## Verified behavior (pre-read + probes against sealed baseline)

- Q1c: neither `Q(2:cons)` nor tuple literals had any container-element check; `OP_TUPLE` lowering packs the scalar-store handle. Call-boundary container-in-tuple already rejected (`E_UNSUPPORTED_CALL_CONTAINER`, T200).
- Q1a: branch/loop tail yields record no consumption in gates walk; consumption is recorded only by consuming operations and pattern-tail `__ret` transfer (§6.2/T150), reconciled by snapshot unanimity (T182) and per-exit at loop finalize (T211). Arm-local version yielded without consumption rejects `E_AFFINE_MISSING_DROP` (pinned by new test, matching the T218 branch probe).
- Q1b: loop latch re-feeds loop-input versions (observed in the T218 fold/loop probes: latch carries the pre-loop container, tail-produced versions deliver only on exit edges); `Q(fold)` binders are the produced-version threading shape. `halt_with` arms carry no break-style exclusion marker, so they participate in join unanimity (pinned by new test). Both-arms-break narrowing is the recorded T211 conservative residual.
- Q2: `parse_binary` admits exactly one binary operator over unary operands (no precedence loop); `parse_primary` dispatches constructors, then builtins, then structured heads, with `qprim` as fallback (a postfix suffix on a non-builtin head is a symbolic call failing closed, T207).

## Changes

- `gates.rs`: walk-time collection of governed-container tuple elements for `Q(2:cons)` operands (direct and generic-call forms) and tuple literals, emitted as `E_UNSUPPORTED_TUPLE_CONTAINER` in `check_inner` beside the T208/T198 walk diags. Element typing reuses `type_at`/`has_container` plus ctor/version-producing/container-returning-call reads through block tails.
- `docs/qnlang.md` draft.33: §2.3 tail/break transfer clarification (consumption recording rules, loop-tail exit delivery, halt_with unanimity, both-arms-break narrowing, tuple rejection pointer); §5.2 `Q(2:cons)` row rejection note; §4 single-operator `binary` production plus the two normative precedence sentences; §5.7 Rung-0 demarcation scoping `Q(bypass)` catalysis beyond Rung-0; Revision Record (v0.1.0-draft.33).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Seal check: T219 5-path diff + `git diff --check`, commit, push (ASKPASS shim retry, shim deleted), fetch + empty `diff -w` + `reset --hard` | T219 sealed `6984ea49a58a6a2754bc647903e5e0f7378f7da2` | 0 | <300 s |
| SUCCESS | `cargo test --offline -q --test t220_affine_tuple_grammar` | **7/7** (3 container-in-tuple rejections, scalar cons admitted gates-clean, arm-local tail MISSING_DROP pin, halt_with unanimity pin both directions, single-operator parse pins) | 0 | 3.87 s |
| SUCCESS | `--test t200_tuple_call_sigs --test worked --test fold --test t195_if_match_control --test t198_break_and_module_if` | **47/47** | 0 | 5.71 s |
| SUCCESS | `--test t182_gate14_affine --test t211_loop_exit_affine --test gates_scope_collision --test split --test qtype --test dcc_profile --test t209_gate13_ast --test t210_telemetry` | **76/76** | 0 | 6.52 s |
| SUCCESS | Stage-1 spot checks under LF-normalize protocol (byte backup/restore): `stage1_lexer` array driver, `stage1_emit round_trip_add34` | **2/2** (seeds compile gates-clean under the new check; pins intact) | 0 | 1.60 s + 30.64 s test time |
| SUCCESS | Hygiene: `git diff --check`; qnlang `terms_used` bijection preserved (no include changes); dollar 0 and even backticks in receipt/index/boot; no BOM; boot at most 40 lines | EXIT=0 | 0 | — |

No `FAILURE` or `UNDECIDABLE` events. Full shard suite not rerun: the gates change is confined to tuple-construction admissibility, and every tuple/cons-using suite enumerated was run above.

## Residuals carried

- Variant-construction payloads (`A(e)` packing `[arm_idx, e]` via `OP_TUPLE`) are outside the Q1c finding text and this check; a container payload would pack the opaque handle the same way and is recorded here for a follow-up if variants admit container payloads by declaration.
- Both-arms-break narrowing (Q1b part) is now normatively stated but remains a conservative rejection residual.
- Next ranked B waves untaken: profile/BOC text (C4 dcc unset wording, C5 boc pairwise skipping, C7/C9 dcc text), QnIR R4 reserve decomposition, domain wave D1/D3-D12, dossier errata P1-P7.
- QnIR and QnLang remain `[PENDING]`.
