# CONTEXT_BOOT

Truth-source-first. Verify `git rev-parse HEAD`, `git status -s`, run `cargo test --offline`, recompute `sha-256`, re-read source & logs before claiming. Receipt log per task. F19.

## Current
Verified code baseline `5518fb3135110de19981c8ecb2af7dbd1f40abcc` + T94 (`main == origin/main`, clean; `src/qnlangc` **96/96**; `src/qnir` 44/44; `src/qnir-py` goldens 84/84 + K/C/B/F27/F6 + `E=5a438424...15da` + trace `369ada2b...5866`). T94: closed `Q(dcc)` registry (`dcc.rs`: `d`..`dcc4` baseline, `dcc_pure_1`, `dcc_strict_1`), `P_eff = P_inner ⊓ P_ctx` across `Q(use)`, G10 registry + G13 `may_emit` + G14 `s_max`/loop product/exact call-depth/argc, key-3 `V.prof` emission, `enc_max` target check; baseline `d` byte-stable; see `docs/logs/qnlang/t94-dcc-profile-attenuation-lowering`. Prior T93 `V.prof` QnIR registry; T92 DCC candidate spec + runbook 540s; QnLang T89 `Q(match)` decl-tag/exhaustive, T88 `Q(variant)` ctors. QnLang `[PENDING]`, QnIR `[PENDING]`. Option B QnLang Alpha. Stage-1 `src/qnlangc-stage1/`. Nuance: `f_max` on declared argc; mixed attenuation canonicalizes to `d`.

## Session-Boot Protocol
- New AI Studio chat uploads Point 1 only (docs/logs/CONTEXT_BOOT.md, docs/simemp.md, docs/boc.md).
- First OpenCode task of a new chat session: read-only D(Session) preflight (`git rev-parse HEAD`, `git status -s`, `docs/logs/{qnir,qnlang}/index.md`, latest receipts, active spec/source slice).
- CONTEXT_BOOT.md <= 40 lines; refresh from verified commit/test receipts only. Receipt log per task; truth-sources-first; F19.
- Two-stage BOC (`docs/simemp.md` §7, `docs/boc.md`) for decisions; if INCONCLUSIVE/tied, choose closest to SIMEMP Tier-1 / Dependencies Determinism.
- Reusable process: `docs/logs/OPENCODE_RUNBOOK.md`.

## F19
- `src/qnir/`+`src/qnir-py/`: QnIR only; NOT `src/qnlangc*`,`docs/qnir*`,`docs/qnir_goldens.md`,`docs/_data/glossary`.
- `src/qnlangc/`+`src/qnlangc-stage1/`: QnLang only; NOT `src/qnir*`,`docs/qnir*`,`docs/qnir_goldens.md`,`docs/_data/glossary`.
- `docs/logs/qnir/` QnIR receipts; `docs/logs/qnlang/` QnLang receipts. No `docs/index.md`.

## Baseline (verified, 2026-12-05)
| area | count | truth |
|---|---:|---|
| `src/qnir` | 44/44 | `cargo test --offline -q`; 84/84 corpus, `E=5a438424...15da`, trace `369ada2b...5866`; F27/F6 PASS; K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`; T93 registry, T90 i128, T91 typed fatal |
| `src/qnir-py` | PASS | `python src/qnir-py/qnir_ref.py` (usage OK); `docs/qnir_goldens.md` EXIT=0; Rust==Python parity; T93 profile registry, T90 i128/DIV/MOD, T91 typed fatal, T85 `_int_at` |
| `src/qnlangc` | 96/96 | `CARGO_INCREMENTAL=0 cargo test --offline -q`, EXIT=0; T94 DCC registry/attenuation/gates, T89 `Q(match)`, T88 `Q(variant)`, T87/T86 `OP_CMP`, T84 match/loop/metric_dot |

## Stage-1 `lexer->parser->emit` baseline (`src/qnlangc-stage1/`)
`types.qnl` 54L `be1e5d89`, `cbor.qnl` 45L `52d7756d`, `driver_test.qnl` 17L `0d948378`, `lexer.qnl` 107L `172b2f86`, `parser.qnl` 86L `022b8434`, `emit.qnl` 252L `89106f59` (sha256[:8]).

## Latest logs
- QnIR: `docs/logs/qnir/index.md` - `t90-arith-i128-div-mod-parity`, `t91-panic-to-typed-fatal-parity`, `t93-profile-registry-parity`.
- QnLang: `docs/logs/qnlang/index.md` - `t86-q3-cmp-lowering`, `t87-q4-zoom-cmp-lowering`, `t88-variant-constructors`, `t89-qmatch-decl-tag-exhaustiveness`, `t94-dcc-profile-attenuation-lowering`.

## Open Alpha gaps
`BR/JMP CFG (blocked on QnIR edge-args & per-site trip_ceiling)`, `Stage-1 emit generalization (multi-digit / negation / arithmetic envelopes)`, `OP_CALL containers`. Python big-int vs Rust `checked_*` i128. `Chronosa` & `QnKernel` deferred post-Alpha.
