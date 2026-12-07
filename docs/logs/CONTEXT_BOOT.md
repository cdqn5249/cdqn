# CONTEXT_BOOT

Truth-source-first. Verify `git rev-parse HEAD`, `git status -s`, recompute `sha-256`, re-read source & logs before claiming. Receipt log per task. F19.

## Current
Verified baseline `284a1f07743a0592df6e7196528148a633897668` (`main == origin/main`, clean; T107 sealed) + T108. Documentation: T100-T103 alignment sealed at `8517b8b`; T104 v0.7 dossier and T105 verbatim DeepReview v0.7 at `4b10bc7`; T106 Stage-1 `cbor.qnl` mask fix; T107 cross-module `P_eff` Gate-13; T108 zoom/`metric_dot`/`match` lowering fixes. `src/qnir` **48/48**; `src/qnir-py/qnir_ref.py` **84/84** goldens + K/C/B/F27/F6 (`E=5a438424...15da`, trace `369ada2b...5866`, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`); `src/qnlangc` **110/110**. QnIR `[PENDING]`, QnLang `[PENDING]`. Stage-1 `src/qnlangc-stage1/`. T99 `-Q(k)` reverted twice on `ARR_LEN` tag-18 liveness `EXPRESSION_TOO_COMPLEX` at `pc=(0,404)`.

## Session-Boot Protocol
- New AI Studio chat uploads Point 1 only (`CONTEXT_BOOT.md`, `docs/simemp.md`, `docs/boc.md`).
- First OpenCode task of a new chat: read-only D(Session) preflight (`git rev-parse HEAD`, `git status -s`, `docs/logs/{qnir,qnlang}/index.md`, latest receipts, active spec/source slice).
- `CONTEXT_BOOT.md` <= 40 lines; refresh from verified receipts only; no self-hash amend loops.
- Two-stage BOC (`docs/simemp.md` §7, `docs/boc.md`); INCONCLUSIVE/tied -> closest to SIMEMP Tier-1 / Dependencies Determinism.
- Reusable process: `docs/logs/OPENCODE_RUNBOOK.md`.

## F19
- `src/qnir/`+`src/qnir-py/`: QnIR only; NOT `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`.
- `src/qnlangc/`+`src/qnlangc-stage1/`: QnLang only; NOT `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`.
- `docs/logs/qnir/` QnIR receipts; `docs/logs/qnlang/` QnLang receipts. No `docs/index.md` edit.

## Baseline (verified, 2026-12-07)
| area | count | truth |
|---|---:|---|
| `src/qnir` | 48/48 | `cargo test --offline -q`; 84/84 corpus; F27/F6 PASS; T95 pure-strict, T93 registry, T90 i128, T91 typed fatal |
| `src/qnir-py` | 84/84 | `qnir_ref.py` golden replay EXIT=0; Rust==Python parity; K/C/B/F27/F6 digests unchanged |
| `src/qnlangc` | 110/110 | T108 zoom/metric_dot/match fold, T107 cross-module P_eff Gate 13, T106 cbor mask, T98 DCC fail-closed, T97 structural QType, T96 lattice, T94 registry, T89 Q(match) |

## Stage-1 `lexer->parser->emit` baseline (`src/qnlangc-stage1/`)
`types.qnl` 54L `be1e5d89`, `cbor.qnl` 45L `67e02e42`, `driver_test.qnl` 17L `81838018`, `lexer.qnl` 107L `172b2f86`, `parser.qnl` 86L `022b8434`, `emit.qnl` 252L `73c21972` (sha256[:8]).

## Latest logs
- QnIR: `docs/logs/qnir/index.md` - `t85`, `t90`, `t91`, `t93`, `t95`, `step6-3a`.
- QnLang: `docs/logs/qnlang/index.md` - `t86`..`t98`, `t106`, `t107`, `t108`; T99 revert recorded in `docs/qnlang.md` §7.2.
- Reviews: `docs/AiReviews/AiReviewQnIRv0.6_DeepReview.md`, `AiReviewQnIRv0.7_DeepReview.md` (T105).

## Open Alpha gaps
`BR/JMP CFG`, `Stage-1 emit generalization (multi-digit / negation / arithmetic envelopes)`, `OP_CALL containers`, `Step 6.3b saturation (P_gap UNRESOLVED)`, non-execution-path panic sites (T91 nuance), QnIR `ZOOM` non-negative-mantissa constraint (`value.rs:181-186`). Python big-int vs Rust `checked_*` i128. `Chronosa` & `QnKernel` deferred post-Alpha.
