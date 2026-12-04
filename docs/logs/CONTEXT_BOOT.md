# CONTEXT_BOOT

Truth-source-first. Verify `git rev-parse HEAD`, `git status -s`, run `cargo test --offline`, recompute `sha-256`, re-read source & logs before claiming. Receipt log per task. F19.

## Current
Verified code baseline `9b1e40a5864c0f85c22e7e472f4a5bdac50b2785` (pre-T80; `main == origin/main`, clean). T80: single-op postfix `.<uint>` lowers to `OP_FIELD [base, idx]`; 4-tuple `.0..3` under `qir-enc-4`/`qir-enc-5` and `Q(hash)` digest `.0..3` under `qir-enc-5` verified byte-level-lowered with Rust==Python parity; see `t80-tuple-field-uint-lowering`. QnLang `[PENDING]`, QnIR `[PENDING]`. Option B QnLang Alpha. Stage-1 `src/qnlangc-stage1/`.

## Session-Boot Protocol
- New AI Studio chat uploads Point 1 only (docs/logs/CONTEXT_BOOT.md, docs/simemp.md, docs/boc.md).
- First OpenCode task of a new chat session: read-only D(Session) preflight (`git rev-parse HEAD`, `git status -s`, `docs/logs/{qnir,qnlang}/index.md`, latest receipts, active spec/source slice).
- CONTEXT_BOOT.md <= 40 lines; refresh from verified commit/test receipts only. Receipt log per task; truth-sources-first; F19.
- Two-stage BOC (`docs/simemp.md` §7, `docs/boc.md`) for decisions; if INCONCLUSIVE/tied, choose closest to SIMEMP Tier-1 / Dependencies Determinism.

## F19
- `src/qnir/`+`src/qnir-py/`: QnIR only; NOT `src/qnlangc*`,`docs/qnir*`,`docs/qnir_goldens.md`,`docs/_data/glossary`.
- `src/qnlangc/`+`src/qnlangc-stage1/`: QnLang only; NOT `src/qnir*`,`docs/qnir*`,`docs/qnir_goldens.md`,`docs/_data/glossary`.
- `docs/logs/qnir/` QnIR receipts; `docs/logs/qnlang/` QnLang receipts. No `docs/index.md`.

## Baseline (verified, 2026-12-04)
| area | count | truth |
|---|---:|---|
| `src/qnir` | 31/31 | `cargo test --offline -q` ×3; 84/84 corpus, `E=5a438424...15da`, trace `369ada2b...5866`; F27/F6 PASS; K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a` |
| `src/qnir-py` | PASS | `python src/qnir-py/qnir_ref.py` (usage OK); Rust==Python parity on T77 fixtures/traces |
| `src/qnlangc` | 84/84 | `CARGO_INCREMENTAL=0 cargo test --offline -q` ×3, EXIT=0; T78 split/projection parity, T79 Stage-1 emit byte/parity, T80 `.uint` tuple field lowering |

## Stage-1 `lexer->parser->emit` baseline (`src/qnlangc-stage1/`)
`types.qnl` 54L `be1e5d89`, `cbor.qnl` 45L `52d7756d`, `driver_test.qnl` 17L `0d948378`, `lexer.qnl` 107L `172b2f86`, `parser.qnl` 86L `022b8434`, `emit.qnl` 252L `89106f59` (sha256[:8]).

## Latest logs
- QnIR: `docs/logs/qnir/index.md` — `t70-primitive-trace-default`, `t77-undefined-sid-cause-preservation`.
- QnLang: `docs/logs/qnlang/index.md` — `t76-entry-sid-offset`, `t78-split-tuple-parity`, `t79-stage1-emit-zero-and-scalars`, `t80-tuple-field-uint-lowering`.

## Open Alpha gaps
`BR/JMP CFG (blocked on QnIR edge-args & per-site trip_ceiling)`, `Stage-1 emit generalization (multi-digit / negation / arithmetic envelopes)`, `OP_CALL containers`, `Stage-0 static tuple-arity gate (C2b: prevent QnIR OP_FIELD OOB panic)`. `Chronosa` & `QnKernel` deferred post-Alpha.
