---
layout: page
title: QnLang T198 Q(break) loop early-exit and modules/exposer If/Break descent
description: Q(break)/Q(break)(expr) JMP-to-join early exit in trip_ceiling>1 Q(loop) bodies with terminated-block suppression and affine-v1 body-local container restriction, modules shift_kind and exposer reachability descent for If/Break lifting the Q(use)+If guard, a pre-existing tail-less loop join-edge fix, and linked-library end-to-end parity; src/qnlangc 240/240
nav_exclude: true
---

# T198 — `Q(break)` loop early-exit + module/exposer `If`/`Break` descent

- Date: 2026-12-14.
- Baseline: `f783d9ae942e59afea2deb6622ee00d07654ddb3` (`main == origin/main`, clean; T195 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc/src/{ast,parser,gates,lower,modules,exposer}.rs`, new `src/qnlangc/tests/t198_break_and_module_if.rs`, `src/qnlangc/tests/t195_if_match_control.rs` (guard test updated to admitted), `docs/qnlang.md` (draft.19), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc-stage1/*` (disk-only LF normalization of lexer/parser/emit during the final gate, types.qnl kept CRLF, restored afterwards), `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary. Zero new glossary slugs or term includes (qnlang bijection 50/50 preserved). **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): T195 receipt + preflight design; `modules.rs` `shift_kind` site audit; `exposer.rs` `collect_nodes`/container scan; `gates.rs` walk/`AffineFrame::Loop` finalize/capture/`parent_map`/Gate-14 counts; `lower.rs` Loop BR arm, carried walk, `block_value`/`arm_join_plan`, `push()` T192 recording, `dp_charge` vs QnIR `bhat.rs` block-charge semantics (investigated read-only).

## Design

- **`Q(break)` lowering.** New `NodeKind::Break{value: Option<NodeId>}`; parser admits `Q(break)` / `Q(break)(expr)` as a structured primary. In the BR-lowered `Q(loop)` arm, an emission `loop_ctx` stack (join target, has-tail, carried binds) is pushed for the body; `value(Break)` validates context (enclosing BR loop, not fold/split) and tail agreement (bare break requires a tail-less loop, valued break requires a tail), resolves the value plus current carried refs (missing carried version fails closed — never the latch's `c0` fallback for containers), then emits `JMP` into the loop join with exactly the latch exit edge's shape (break value when tail present, then carried binds) via `push()` (automatic T192 uses), records the DP edge, sets the per-block `terminated` flag, and yields no value. `begin_block` clears `terminated`; suppression checks in `block_value`, the Loop body/tail/latch, the Load fallback join jump, and `lower_arm_blocks` (break arms need no branch join jump; `arm_join_plan` treats break-containing arms as halting, stopping its subtree search at nested Loop/Fold). An unconditional break therefore emits no tail/latch — critical because QnIR charges blocks only up to the first terminator while lower `block_charge` sums to HALT; dead emission would desync `B_hat`. Break edges are forward exits (the join does not dominate the body), so reducibility, back-edge sites, and Gate-14 pricing are unchanged; `F_max` liveness records the JMP uses through the existing `push()` path.
- **Gates.** Walk attributes `Q(break)` to the innermost `CtxFrame::Loop`: none → reject; Fold frame (non-empty binders) → reject; inside `Q(2:split)` arms (`split_depth`) → reject; `trip_ceiling <= 1` → reject (resolved via `profile_of` at walk time, since `Facts.dcc` is only populated after collect). The break value walks under the same Loop ctx, so capture rules apply to its consumption (a version-producing op directly in the break value has parent `Break`, not `Bind`, and is captured — rebind to the carried name first). `parent_map`, `count_fold_nodes`, and `loop_state_count` descend `Break(Some(..))`.
- **Affine v1 restriction (recorded follow-up: LoopExit reconciliation).** `AffineFrame::Loop` finalization retains body consumptions for the missing-drop sweep, so a drop placed after a break point would read as consumed on the break path where it never runs. V1 therefore rejects, per break-containing loop, any governed container whose *first* declaration lies inside the body (post-walk check over `break_loop_ids`/`break_loop_scopes`); carried rebinds of containers first declared outside the body stay admitted. Proper per-exit snapshot reconciliation is the follow-up, not this wave.
- **Guard lift.** `modules.rs` `shift_kind` now offsets `If` and `Break` children; `exposer.rs` `collect_nodes` descends both (its container-status scan consumes `collect_nodes`, so this is correctness, not cosmetics), plus `render_structure` lines. The T195 `if_use_spans` fail-closed guard is removed from gates. Linked libraries containing `Q(2:if)`, block/scalar `Q(match)` arms, and loop+break patterns execute end-to-end (new linked test); match block/scalar arms needed no shift change (arm NodeIds and Block nodes already shifted; scalar heads are strings).
- **Pre-existing bug fixed in passing:** tail-less BR loops emitted a dummy tail word on both join edges while declaring a tail-less join arity — an off-by-one that corrupted every downstream block header (envelopes undecodable). Tail-less loops had no executed test shape before T198's bare-break case. Both edges now emit the tail word only when the loop has a tail; every previously decodable envelope is byte-identical.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `f783d9a` clean + pre-reads (modules/exposer every NodeKind match, gates affine/Gate-14, lower Loop/DP/push sites, QnIR bhat read-only) | complete | 0 | <300 s |
| FAILURE | `cargo check --offline --tests` attempt 1 | `E0027`: Binary pattern in break-search walk missing `op` field | 101 | <60 s |
| SUCCESS | Field fix + `cargo check --offline --tests` | compiles (pre-existing warnings only) | 0 | 2.93 s |
| FAILURE | Targeted `--test t198_break_and_module_if` try 1 | 0/10: test sources missing `;` after If statements (parse), one gates diag shape | 101 | 4.35 s |
| FAILURE | Try 2 (semicolons fixed) | 6/10: gates trip check read `Facts.dcc` before post-collect resolution; container test shape collided with namespace/R2 precedents; linked lib missing anchor | 101 | 0.83 s |
| FAILURE | Try 3 (profile resolved at walk; container shape reshaped to borrow-outside-loop; lib anchor added) | 8/10: bare tail-less envelope undecodable (pre-existing join off-by-one above); linked tuple-param callee fatals at `OP_CALL` | 101 | 1.34 s |
| SUCCESS | Join-edge fix applied; linked test reshaped to construct the tuple inside the callee (tuple `OP_CALL` args are a QnIR substrate limit, see residuals) | **10/10** | 0 | 4.36 s |
| SUCCESS | Adjacent targeted `--test t195_if_match_control --test loop_lowering --test t182_gate14_affine --test modules` | all PASS | 0 | 5.3 s |
| SUCCESS | Final gate: LF-normalize lexer/parser/emit only (types.qnl CRLF pin kept), `CARGO_INCREMENTAL=0 cargo test --offline -q` once (540 s cap) | **240/240** (230 prior + 10 new), 0 failed | 0 | 422.26 s wall |
| SUCCESS | Restore CRLF checkout form for lexer/parser/emit | all 8 seed digests/CRLF counts byte-identical; stage1 git-diff empty | 0 | <5 s |
| SUCCESS | Hygiene: `git diff --check`; qnlang bijection 50/50; backticks even; dollar 0 in docs; no BOM; boot ≤ 40 lines | EXIT=0 | 0 | — |

Each failure was diagnosed from the exact diagnostic/trace/envelope decode before the next try. No `UNDECIDABLE` events. All processes awaited; exit codes captured unmasked.

## Frozen artifacts

Stage-1 seed pins intact (final stage1 git-diff empty). 84/84 QnIR corpus untouched (no `src/qnir*` change; release/debug `qnir` used read-only as parity oracle). All previously decodable envelopes byte-identical (adjacent suites at sealed counts; the tail-less join fix touches only previously undecodable emission). QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried

- **LoopExit affine reconciliation (follow-up):** the v1 body-local container ban in break loops is conservative — containers created and dropped entirely before the break point are also rejected. Proper per-exit snapshot reconciliation (break exit vs latch exit vs zero-trip) would lift it.
- **Tuple-typed `OP_CALL` parameters (QnIR substrate, follow-up):** QnIR `Exec::Call` reads non-container arguments through `ref_int`, so a tuple pattern parameter fatals at the call regardless of signatures (investigated this wave via CLI envelope decode; an arg-sig rtag fix was prototyped and reverted as insufficient without the QnIR change). Linked tests construct tuples inside callees instead. Tuple *return* signatures at call sites have the same latent shape.
- Break inside `Q(fold)` bodies is rejected (fold-exit semantics would be acc-based; separate design if wanted).
- Gate-14 `f_max` remains exact only on the emission path (`--check` argc-only, unchanged from T192).
