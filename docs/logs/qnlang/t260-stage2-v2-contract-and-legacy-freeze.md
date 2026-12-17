---
layout: page
title: QnLang T260 Stage-2 v2 contract and legacy bootstrap freeze
description: DCC+dependency workflow gate, legacy Stage-1/Stage-2 oracle freeze, and Stage-2 v2 clean-seed contract under dcc_loop_1 + qir-enc-5
nav_exclude: true
---

# T260 — Stage-2 v2 contract and legacy bootstrap freeze

- Date: 2026-12-17.
- Baseline: `daf20edddcdee9e3744cfbc2d05635b798c37a47` (`main == origin/main`, clean; T259b sealed).
- Scope (F19 docs-only): `docs/logs/OPENCODE_RUNBOOK.md` (§2 DCC+dependency gate; §4.1 lane classification), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/*`, no canonical/candidate spec edits outside logs/runbook, no README/index/glossary edits.

## 1) Workflow gate (persisted)

`OPENCODE_RUNBOOK.md` §2 now requires every code/architecture `D(Task)` to state: (1) governing DCC profile(s) and checked fields (`enc_max`, `trip_ceiling`, `s_max`, `c_max`, `f_max`, `may_emit`, telemetry/calibration status), (2) upstream inputs and downstream output consumers (spec -> compiler/QnIR -> seeds/tests/docs) and coupling, (3) profile-parity/constraint impact (`src/qnir/tests/t259_dcc_profile_parity.rs` + `src/qnlangc/tests/dcc_profile.rs`). §4.1 classifies A1-A4/C1/C2 as **Legacy Bootstrap Oracle** lane and B/qnir/future v2 as **Active Core / Stage-2 v2** lane.

## 2) Legacy freeze (explicit)

Frozen as legacy bootstrap oracle (no new features, no bit-hacks, no digest/byte mutation, no cap/B_hat extension except measured runbook rebalance records already in force):
- Seeds: `src/qnlangc-stage1/types.qnl`, `cbor.qnl`, `driver_test.qnl`, `lexer.qnl`, `parser.qnl`, `emit.qnl`, `pipeline.qnl`, `dynemit.qnl`.
- Tests: `src/qnlangc/tests/stage1_emit.rs`, `stage1_lexer.rs`, `stage1_parser.rs`, `stage2_pipeline_seed.rs`, `stage2_dynemit.rs`.
- Fixtures: `src/qnlangc/tests/fixtures/stage1_*.qnl` (14 fixtures: emit, emit_42, emit_add00, emit_add04, emit_add34, emit_add99, emit_neg0, emit_neg1, emit_neg42, emit_one, emit_seven, emit_zero, lexer, parser).

Not frozen by this decision: `src/qnir/**`, `src/qnlangc/src/**`, non-stage1/2 qnlangc tests, docs/specs.

Rationale: Stage-1/2 seeds are structurally saturated (parser 32-bit state fully allocated; node 4 spare bits; cap24/cap16/cap56/cap64/cap80 manual layout; hand-unrolled 804/2539L; tight B_hat/headroom; fixed-template key-9 only). They remain valuable regression oracles; real Stage-2 capability moves to v2.

## 3) Stage-2 v2 contract (clean modern qnlangc seed)

Target location (future code tasks): `src/qnlangc-stage2/` (new), with new `stage2_v2_*` tests; no coupling to legacy digest pins.

- **DCC/profile/target:** `dcc_loop_1` (`qir-prof-loop-1`) + `--target qir-enc-5`. Checked constraints: `enc_max=5`, `may_emit=true`, `s_max=4096`, `trip_ceiling=8`, `c_max=8`, `f_max=64`.
- **Loop/S_max rule:** uniform back-edge/fold factor `(trip_ceiling+1)=9` under trip_ceiling>1. In enc-5 SCC-additive accounting, nested loops/folds in one SCC group multiply (9^2=81, 9^3=729 fits, 9^4=6561 > 4096 fails); disjoint SCC/root groups sum. Keep <= 3 nested loops/folds per SCC. Literal fold iterations and `trip(K)` must be <= 8.
- **Call ABI:** cross-OP_CALL/OP_RET data uses scalar-element containers only: `Q(array)<u64, cap(N)>` (and/or parallel scalar arrays) admitted. Never `Q(array)<Q(tuple), cap(N)>`, never nested containers at call boundary (`E_UNSUPPORTED_CALL_CONTAINER`). Split arms must not return containers.
- **Language/features:** modern qnlangc surface only as needed: `Q(2:if)`, `Q(match)` (scalar/else/block), `Q(loop)`/`Q(break)` (trip_ceiling>1), `Q(band)/Q(bor)/Q(bxor)/Q(bshl)/Q(bshr)`, `Q(array)`/`Q(table)` with bounded caps; no hand-unrolled word-template frame patching.
- **Architecture:** decompose into small `Q(pattern)` phases to respect `c_max<=8` and `f_max<=64` (lexer, parser/AST builder, resolver/sig, CBOR/key-6+key-9 builder). Represent tokens/AST as parallel scalar arrays (kind/value/off/aux) rather than tuple arrays across calls.
- **Output contract:** dynamic CBOR envelope builder emits real key-6 blocks and key-9 callee records (arg_bnds/ret_bnds/blocks/ids) from computed data; zero 1500-line fixed frame templates; byte-exact/QnIR-parity proven by tests.
- **Perf/gate contract:** new v2 shards target <=150s each (hard <=300s). No ignored tests, no count drops. Legacy oracle shards remain bounded by existing runbook caps.

## 4) BOC

Option BOC-selected: freeze legacy oracle + start clean Stage-2 v2 under dcc_loop_1/enc-5 (smallest next safe increment after D(T259)/D(T260): docs contract first, then code in narrow slices). Rejected now: extending legacy parser/emit/dynemit bit-hacks; cap/budget widening before v2 contract; deleting legacy oracle.