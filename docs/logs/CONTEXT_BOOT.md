# CONTEXT_BOOT

Truth-source-first. Verify `git rev-parse HEAD`, `git status -s`, run `cargo test --offline`, recompute `sha-256`, re-read source & logs before claiming. Receipt log per task. F19.

## Current
Verified code baseline `61ecec0bf2955596c84062c6c80bd79b2d0ce67a` (pre-T79; `main == origin/main`, clean). T79: `emit.qnl` Q(0) zero branch repaired; Q(0)/Q(1)/Q(7)/Q(9) byte-for-byte qir-enc-5 envelopes and Rust==Python parity verified; see `t79-stage1-emit-zero-and-scalars`. QnLang `[PENDING]`, QnIR `[PENDING]`. Option B QnLang Alpha. Stage-1 `src/qnlangc-stage1/`.

## Session-Boot Protocol
- New AI Studio chat uploads Point 1 only (docs/logs/CONTEXT_BOOT.md, docs/simemp.md, docs/boc.md).
- First OpenCode task of a new chat session: read-only D(Session) preflight (`git rev-parse HEAD`, `git status -s`, `docs/logs/{qnir,qnlang}/index.md`, latest receipts, active spec/source slice).
- CONTEXT_BOOT.md <= 40 lines; refresh from verified commit/test receipts only. Receipt log per task; truth-sources-first; F19.
- Two-stage BOC (`docs/simemp.md` §7, `docs/boc.md`) for decisions; if INCONCLUSIVE/tied, choose closest to SIMEMP Tier-1 / Dependencies Determinism.

## F19
- `src/qnir/`+`src/qnir-py/`: QnIR only; NOT `src/qnlangc*`,`docs/qnir*`,`docs/qnir_goldens.md`,`docs/_data/glossary`.
- `src/qnlangc/`+`src/qnlangc-stage1/`: QnLang only; NOT `src/qnir*`,`docs/qnir*`,`docs/qnir_goldens.md`,`docs/_data/glossary`.
- `docs/logs/qnir/` QnIR receipts; `docs/logs/qnlang/` QnLang receipts. No `docs/index.md`.

## Baseline (verified, 2026-12-03)
| area | count | truth |
|---|---:|---|
| `src/qnir` | 31/31 | `cargo test --offline -q` ×3; 84/84 corpus, `E=5a438424...15da`, trace `369ada2b...5866`; F27/F6 PASS; K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a` |
| `src/qnir-py` | PASS | `python src/qnir-py/qnir_ref.py` (usage OK); Rust==Python parity on T77 fixtures/traces |
| `src/qnlangc` | 82/82 | `CARGO_INCREMENTAL=0 cargo test --offline -q` ×3, EXIT=0; T78 split/projection parity + T79 4-variant Stage-1 emit byte/parity |

## Stage-1 `lexer->parser->emit` baseline (`src/qnlangc-stage1/`)
`types.qnl` 54L `be1e5d89`, `cbor.qnl` 45L `52d7756d`, `driver_test.qnl` 17L `0d948378`, `lexer.qnl` 107L `172b2f86`, `parser.qnl` 86L `022b8434`, `emit.qnl` 252L `89106f59` (sha256[:8]).

## Latest logs
- QnIR: `docs/logs/qnir/index.md` — `t70-primitive-trace-default`, `t77-undefined-sid-cause-preservation`.
- QnLang: `docs/logs/qnlang/index.md` — `t76-entry-sid-offset`, `t78-split-tuple-parity`, `t79-stage1-emit-zero-and-scalars`.

## Open Alpha gaps
`BR/JMP CFG (blocked on QnIR edge-args & per-site trip_ceiling)`, `Stage-1 emit generalization (multi-digit / negation / arithmetic envelopes)`, `OP_CALL containers`. `Chronosa` & `QnKernel` deferred post-Alpha.
