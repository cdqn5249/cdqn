# CONTEXT_BOOT

Truth-source-first. Verify `git rev-parse HEAD`, `git status -s`, recompute `sha-256`, re-read source & logs before claiming. Receipt log per task. F19.

## Current
Verified baseline `d3fff75080aeafd9d240b609e2f69fcfc99eae0e` (`main == origin/main`, clean) = T152 sealed; T153 (portal/README Alpha-complete sync, docs-only) applied but uncommitted. Seals: T109 `d8f7d76`; T110 `2dfefbf`; T111 `d5d1b88`; T112 `eed3a1f`; T113 `808fd9c`; T115 `a224537`; T116 `c12b1a8`; T117 `ad1e971`; T118 `426cbdf`; T119 `59d2b9d`; T120 `0a0f97b`; T121 `de81930`; T122 `143be30`; T123 `0157749`; T124 `d7801f0`; T125 `dc54733`; T126 `a504b27`; T127 `33b70d2`; T128 `832f4e3`; T129 `60c91f6`; T130 `4dacd61`; T131 `c966614`; T132 `9aa74f1`; T133 `05bc55f`; T134 `322fdcc`; T135 `7613585`; T136 `4040b6a`; T137 `7ca61af`; T138 `75df33b`; T139 `1098dad`; T140 `c3e2467`; T141 `de28eac`; T142 `52fcd6f`; T143 `71ee39c`; T144 `aa04164`; T145 `ee071a2`; T146 `2ff7e8f`; T147 `cb53b4a`; T148 `5845f28`; T149 `602e9ae`; T150 `5818d26`; T151 `1efaabf`; T152 `d3fff75`. `src/qnir` **84/84** (T149); `src/qnir-py/qnir_ref.py` **84/84** goldens + K/C/B/F27/F6 (`E=5a438424...15da`, trace `369ada2b...5866`, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`); `src/qnlangc` **157/157** (T150 full suite, ~634 s; Stage-1 covers multi-digit `0..99`, signed `-Q(0..42)`, bounded `Q(a)+Q(b)`). QnIR `[PENDING]`, QnLang `[PENDING]`. Stage-1 `src/qnlangc-stage1/`. T99 `-Q(k)` reverted twice on `ARR_LEN` tag-18 liveness `EXPRESSION_TOO_COMPLEX` at `pc=(0,404)`.
- Chronosa guardrails: read `docs/chronosa.md` (v0.3.1) before any implementation task touching dispatch, bootstrap seeds, calibration, projections, or non-promotion.

## Session-Boot Protocol
- New AI Studio chat uploads Point 1 only (`CONTEXT_BOOT.md`, `docs/simemp.md`, `docs/boc.md`).
- First OpenCode task of a new chat: read-only D(Session) preflight (`git rev-parse HEAD`, `git status -s`, `docs/logs/{qnir,qnlang}/index.md`, latest receipts, active spec/source slice).
- `CONTEXT_BOOT.md` <= 40 lines; refresh from verified receipts only; no self-hash amend loops.
- Two-stage BOC (`docs/simemp.md` §7, `docs/boc.md`); INCONCLUSIVE/tied -> closest to SIMEMP Tier-1 / Dependencies Determinism.
- Reusable process: `docs/logs/OPENCODE_RUNBOOK.md`.

## F19
- `src/qnir/`+`src/qnir-py/`: QnIR only; NOT `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`.
- `src/qnlangc/`+`src/qnlangc-stage1/`: QnLang only; NOT `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`.
- `docs/logs/qnir/` QnIR receipts; `docs/logs/qnlang/` QnLang receipts. No `docs/index.md` edit outside dedicated portal-sync tasks.

## Baseline (verified, 2026-12-07)
| area | count | truth |
|---|---:|---|
| `src/qnir` | 84/84 | `CARGO_INCREMENTAL=0 cargo test --offline -q`; 84/84 corpus; K/C/B/F27/F6 PASS; T149 `OP_CALL` container `rtag=2` implemented Rust+Python parity, T148 `qnir_calls` §8.2.1 container convention specified (`rtag=2`, impl queued T149), T137 `qir-prof-loop-1` registration (trip=8), T127 exact simultaneous-liveness `F_max`, T126 `F_max` peak-liveness adjudication (docs-only), T124 irreducible/multi-entry SCC gate, T123 full frame-live `f_max` parity (surrogate superseded by T127), T121 callee-frame miss parity, T118 multi-block callee decoding parity, T115 edge-arg binding parity, T111 doc alignment, T95 pure-strict, T93 registry, T90 i128, T91 typed fatal |
| `src/qnir-py` | 84/84 | `qnir_ref.py` golden replay EXIT=0; Rust==Python parity; K/C/B/F27/F6 digests unchanged |
| `src/qnlangc` | 157/157 | T152 spec sync (`qnlang.md` draft.10, docs-only), T150 linear `OP_CALL` container args/returns (`rtag=2` move semantics) + anchor-flush patch fix, T147 temp-dir race fix + release-preferring `qnir` in tests (full 748s->658s), T145 Stage-1 bounded `Q(a)+Q(b)` (lexer tok 14 + parser bits 28/29, `emit.qnl` untouched), T144 nested latch-edge attribution + recursive `carried` binds (nested `B_hat` 692 exact), T143 spec sync (`qnlang.md` draft.9 + `dcc_profile.md` draft.5, docs-only), T142 callee lazy `Q(load)` `or_else` (qs_qlog 92/176, call_worked 80/1320B pins), T141 portal sync (index.md v1.14.3 + navigation.yml, docs-only), T140 `Q(fold)` BR/JMP multi-block lowering + Gate-14 fold counting, T139 `Q(loop)` BR/JMP multi-block lowering + trip-aware `B_hat` DP + Gate-14 trip ceiling, T138 `dcc_loop_1` wiring + `⊓`/`◁` closure, T134 Stage-1 bounded signed literals (lexer `a7cecb85`, parser `53f34029`), T133 stage1_emit harness parallelization, T132 gates affine `consumed` scope isolation, T129 gates scope-keyed `Facts.types`, T128 Stage-1 bounded multi-digit `0..99`, T120 lazy entry-stream `Q(load)` `or_else`, T117 multi-block + lazy `Q(match)` `BR`/`JMP`, T112 contract delegation + SCC-additive Gate 14, T108 zoom/metric_dot/match fold, T107 cross-module P_eff Gate 13, T106 cbor mask, T98 DCC fail-closed, T97 structural QType, T96 lattice, T94 registry, T89 Q(match) |

## Stage-1 `lexer->parser->emit` baseline (`src/qnlangc-stage1/`)
`types.qnl` 54L `be1e5d89`, `cbor.qnl` 45L `67e02e42`, `driver_test.qnl` 17L `81838018`, `lexer.qnl` 111L `a7cecb85`, `parser.qnl` 112L `53f34029`, `emit.qnl` 252L `73c21972` (sha256[:8]).

## Latest logs
- QnIR: `docs/logs/qnir/index.md` - `t85`, `t90`, `t91`, `t93`, `t95`, `t111`, `t115`, `t118`, `t121`, `t123`, `t124`, `t126`, `t127`, `t137`, `t148`, `t149`, `step6-3a`.
- QnLang: `docs/logs/qnlang/index.md` - `t86`..`t98`, `t106`, `t107`, `t108`, `t112`, `t117`, `t120`, `t125` (blocked), `t128`, `t129`, `t132`, `t133`, `t134`, `t138`, `t139`, `t140`, `t142`, `t144`, `t145`, `t147`, `t150`; T99 revert recorded in `docs/qnlang.md` §7.2.
- Reviews: `docs/AiReviews/AiReviewQnIRv0.6_DeepReview.md`, `AiReviewQnIRv0.7_DeepReview.md` (T105).

## Open Alpha gaps
`Q(match)` `BR`/`JMP` multi-block **landed** (T117); multi-block callee decoding **landed** (T118); entry-stream `Q(load)` lazy `or_else` **landed** (T120 entry + T142 callee; QnIR `consume_pending_miss` frame-indexing blocker removed by T121); full frame-live-value `f_max` **landed** (T126 adjudication + T127 exact backward-liveness implementation in Rust/Python; T123 total-count surrogate superseded); irreducible/multi-entry cyclic SCC gating **landed** (T124: distinct-entry + residual-cycle-after-back-edges refusal in `b_hat`/`bhat_scc`, both artifacts); `Q(loop)`/`Q(fold)` multi-block `BR`/`JMP` loops **landed** (T139/T140; nested latch/carried fix T144); portal sync **landed** (T141, index.md v1.14.3); spec sync **landed** (T143, `qnlang.md` draft.9 / `dcc_profile.md` draft.5); still open: `Stage-1 emit generalization (arithmetic envelopes; multi-digit 0..99 landed T128, signed literals landed T134, bounded + landed T145 parser-folded)`, `OP_CALL` containers (**landed** T148 spec + T149 QnIR + T150 QnLang `rtag=2` moves), `Step 6.3b saturation (P_gap UNRESOLVED)`, formal SCC-additive soundness proof. Verified nuances (T111/T115): `const_min`/`div_min`/`mod_min` fixed and parity-tested (T91), `i128::MIN` rejected as `CONST` immediate but constructible via `SUB`; `put_container` stores opaque `Value::int(0)` (`interp.rs:1438`), `s_max=1024` DP-refusal path unexercised by T93 fixtures, `ZOOM` requires non-negative `neg: false` mantissa (`value.rs:181-186`). Python big-int vs Rust `checked_*` i128. `Chronosa` & `QnKernel` deferred post-Alpha.
