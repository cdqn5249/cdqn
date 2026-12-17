# CONTEXT_BOOT

Truth-source-first. Verify `git rev-parse HEAD`, `git status -s`, recompute `sha-256`, re-read source & logs before claiming. Receipt log per task. F19.

## Current
Verified code baseline `62180d5379317ea2746c0c380bb9ef3768d14012` = T194 sealed; T253 sealed `7d132a6b5fcf3e9c668ce3f923e8a9b02041aec7` (`main == origin/main`, pipeline cap24 Phase 2a.1 on top of T252 `5ed5098`). T256 sealed `e6341ab` (key-9 callee design probe). T257 sealed `4de0dbfee4e8c3ba160a86d6c8674086d304aaff` (Phase 2b.1 1-callee parity probe, harness-only). T258 (Phase 2b.2 dynemit fixed-template 1-callee frame) **stopped uncommitted for review**. Seals: T254 `5b0b43f`, T255 `e89a994`, T256 `e6341ab`, T257 `4de0dbf`. `src/qnir` **128/128**. `src/qnlangc` **335/335 executed, 0 ignored, 0 dropped, full §4.1 gate sequential at T253** (A1 13/9.8s A2 6/37.8s A3 15/80.6s B 259/63.5s C1a 5/195.8s C1b 5/183.8s C1c 4/150.9s C1d 1/235.7s C2a 7/81.0s C2b 6/75.0s C2c 14/88.1s; C1a/C1b/C1d WARN>150s<300s). T253: pipeline.qnl cap(24) lex/parse stream+toks (nodes cap16/output cap56 unchanged), node-overflow guard, harness 22-byte/24-code budget + valid 15-byte case, pipeline LF digest `15df1108a153023e3b6f7d3c6efdca258c39bad02a0f8cecd859bcd49bb6e3b3`, B_hat pipeline 64218<=65000 e2e 73350/73550/73710<=74000. QnIR `[PENDING]`, QnLang `[PENDING]`.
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

## Baseline (verified, 2026-12-17)
| area | count | truth |
|---|---:|---|
| `src/qnir` | 128/128 | sealed T252; `CARGO_INCREMENTAL=0 cargo test --offline -q` 8.5s under 90s; 84/84 corpus; K/C/B/F27/F6 PASS; Rust implementation identity `635a6a4f...d095b` (T252); E `5a438424...15da`, trace `369ada2b...5866` unchanged |
| `src/qnir-py` | 84/84 | `qnir_ref.py` golden replay EXIT=0; Rust==Python parity |
| `src/qnlangc` | 335/335 | full §4.1 sequential at T253 (0 ignored, 0 dropped); T253 cap24 pipeline + new long stream case; T252 sealed baseline preserved |

## Stage-1 `lexer->parser->emit` baseline (`src/qnlangc-stage1/`)
`types.qnl` 54L `be1e5d89`, `cbor.qnl` 45L `67e02e42`, `driver_test.qnl` 17L `81838018`, `lexer.qnl` 121L `b768079d`, `parser.qnl` 193L `4fc0fcc6`, `emit.qnl` 1094L `c988dd14`, `pipeline.qnl` 804L `15df1108`, `dynemit.qnl` 2479L `2b94c1fd` (sha256[:8]).

## Latest logs
- QnIR: `docs/logs/qnir/index.md` - latest `t252-qnir-eval-optimization`.
- QnLang: `docs/logs/qnlang/index.md` - latest `t258-dynemit-callee1-fixed-frame` (pending review); `t257-key9-callee-parity-probe` sealed; T256 sealed; T252 QnIR-only. dynemit LF digest `4b1ac7c9...` (T258).
- Roadmap (proposal, non-promoted): `docs/logs/boc-u-guided-discovery-roadmap.md`.

## Open Alpha gaps
`Q(match)`/`Q(loop)`/`Q(fold)` multi-block landed (T117/T118/T139/T140/T144); container OP_CALL landed (T148-T150); intra-frame container edges landed (T187/T188); tuple boundaries/signatures landed (T199/T200); parse_all pad/guards landed (T205/T206); SUB seed/e2e/guard/order landed (T245/T248/T249). Still open: Stage-1 emit generalization / seed-cap Phase 2b (cap32, post T253 cap24 measurement), `OP_SATURATE` multi-host evidence, formal SCC-additive soundness proof, key-9 callee emission in seed, Stage-2 self-hosting. QnIR/QnLang remain `[PENDING]`.
