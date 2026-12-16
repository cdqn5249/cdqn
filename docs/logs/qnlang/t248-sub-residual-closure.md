---
layout: page
title: QnLang T248 SUB residual closure (emit_program guard, operand-order probe, dangling-minus sentinel)
description: Probe-first closure of the T241-T245 SUB residuals - emit_program silently emitted OP_ADD for bit-11 SUB (proven by byte diff, fixed by a bit-11 iserr guard in pipeline.qnl, new pipeline fail-closed test, valid ADD parity byte-identical), 4-9 through dynemit proven to be rank-canonicalized to 9-4 (real non-commutative ordering defect, parked ignored probe, fix requires per-slot swap-ladder regeneration per the Hard 2-Try STOP Gate), dangling-minus lanes verified sentinel fail-closed via four new guard-driver cases; full section 4.1 gate 332 executed + 1 parked ignored, every shard under 150s
nav_exclude: true
---

# T248 — SUB residual closure (qnlang draft.42)

- Date: 2026-12-16.
- Baseline: `f2fada4b245e376f3c5a74feb01582f8c7b94929` (`main == origin/main`, clean; T247 sealed).
- Scope (F19 strict): `src/qnlangc-stage1/pipeline.qnl` (emit_program guard only), `src/qnlangc/tests/{stage1_parser,stage2_pipeline_seed,stage2_dynemit}.rs`, `docs/qnlang.md` (draft.42), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc/src/*`, `src/qnlangc-stage1/{types,lexer,parser,emit,cbor,driver_test,dynemit}.qnl`, `src/qnir*`, `docs/qnir*`, `docs/index.md`, `README.md`, glossary. **Stopped uncommitted for review.**
- BOC rationale: item 4 of the T248 preflight residual list. BOC ranking among the residuals is undecidable on preference; the SIMEMP fallback takes them in fail-closed-first order: the emit_program silent miscompile is the only one that can produce a WRONG admitted result, so it is fixed first; the operand-order defect is characterized exactly but its fix is structural; the dangling-minus lanes are verified, not changed.
- Preflight past-log check (anti-loop): residuals #4/#5/#6/#8 were itemized in the T248 preflight audit from the T241–T245 receipts; no prior task probed emit_program SUB or reversed-rank SUB.

## Step-0 probe findings (all executed, evidence recorded)

1. **emit_program SUB (residual #4) — BUG CONFIRMED.** `9-4->x; a->b;;` through `pipeline::emit_program` produced an envelope with `ADD` (5) where the reference has `SUB` (6). `emit_program`'s template branches only on `isadd`/`nadd` (`pipeline.qnl:355-356`, template `:571-618`); no SUB selector exists, so bit-11 SUB was silently treated as ADD.
2. **Reversed-rank SUB (residual #5) — BUG CONFIRMED.** `4-9` through `dynemit` emitted the operand lanes in rank order `(9, 4)` (byte diff only at the two operand lanes, after the rhs word encoding was corrected to `0x390228`), i.e. it evaluates `9-4 = 5` instead of `4-9 = -5`. The seed canonicalizes binary operand order by rank for every op; that is sound for `+`/`*` but unsound for `-`. The swap ladder is generated per unrolled slot (unique SSA names per block), so gating it on `issub` is the T244-class structural regeneration, not a one-line edit: **Hard 2-Try STOP applied** (§3 of the runbook), no guessed patch landed.
3. **Mixed literal+SUB (residual #6).** Not added as a passing case: a mixed program containing SUB inherits finding 2 (order canonicalization) and finding 1's path split; the parked probe plus this record are the honest closure until regeneration.
4. **Dangling minus (residual #8) — VERIFIED fail-closed.** Extending the T209 guard-driver cases with `double_minus`, `minus_plus`, `minus_signed_second`, and `minus_multidigit` shows every invalid minus transition emits the sentinel bind `out=4294967295` (poison latched), with Rust/Python parity — no dropped or wrapped bind.

## Changes

- **`pipeline.qnl` emit_program:** bit 11 of each of the four AST words (`asta..astd`) is ORed into `sesum` before the `iserr` test, so a SUB bind fails closed to the documented empty program instead of emitting ADD. Valid ADD paths are byte-identical (verified: `pipeline_lit_zero_byte_exact`, `pipeline_add00_byte_exact`).
- **`stage2_pipeline_seed.rs`:** new `pipeline_sub_emit_program_fails_closed` (empty words, both artifacts, via `assert_fail_closed`).
- **`stage2_dynemit.rs`:** `dynemit_sub49_byte_exact` parked `#[ignore]` with the exact finding and the regeneration prerequisite; `PIN_PIPELINE_LF` re-harvested to `d2e885cf…`.
- **`stage1_parser.rs`:** four minus invalid-shape cases added to the existing guard driver (no new test binary).
- **`qnlang.md` draft.42:** additive record; the draft.41 pipeline digest is corrected in place (owned by draft.42), the guard and the operand-order residual are recorded.

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T247 38-path diff + `git diff --check`, commit, push (shim, deleted), fetch + empty `diff -w` + `reset --hard` | T247 sealed `f2fada4b245e376f3c5a74feb01582f8c7b94929` | 0 |
| SUCCESS | Probes: emit_program SUB, dynemit 4-9, guard-driver minus shapes | findings 1/2/4 above | 0 |
| SUCCESS | Targeted: stage1_parser (6), pipeline SUB + lit0 + add00 (3), dynemit pins + sub94 + sub00 (3) | all passed | 0 |
| SUCCESS | Full §4.1 gate: A1 6.1 s, A2 2.0 s, A3 48.8 s, A4 111.6 s, B 37.6 s (259), C1a 139.8 s (6), C1b 127.7 s (8), C2a 99.8 s (6), C2b 102.8 s (6), C2c 110.9 s (13) | **332 executed + 1 parked ignored = 333 by count, zero dropped**, every shard ≤ 150 s, total 787.1 s | 0 |
| SUCCESS | Hygiene: `git diff --check`, bijection `qnlang.md` 50/50, dollar 0 added, no BOM, boot ≤ 40 lines | EXIT=0 | 0 |

Count reconciliation: A 34 + B 259 + C1a 6 + C1b 8 + C2a 6 + C2b 6 + C2c 13 = 332 executed; the parked `dynemit_sub49` is ignored by declaration, not dropped.

## Residuals carried

- **dynemit operand-order for SUB** remains open (parked probe): requires regenerating the per-slot swap ladder with an `issub` gate, then re-pinning dynemit and re-measuring its budget.
- **DIV seed support** remains parked (no comma lane; T246 disposition).
- **seed-cap 16→32** remains parked (budget/shard recalibration first).
- QnIR and QnLang remain `[PENDING]`; no promotion claim is made.
