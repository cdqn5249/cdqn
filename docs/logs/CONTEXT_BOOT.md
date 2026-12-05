# CONTEXT_BOOT

Truth-source-first. Verify `git rev-parse HEAD`, `git status -s`, run `cargo test --offline`, recompute `sha-256`, re-read source & logs before claiming. Receipt log per task. F19.

## Current
Verified code baseline `1be5a53b6e005125b5f4b62fea62a71f96e84c4e` + T89 (`main == origin/main`, clean; `src/qnir` **33/33** at T85; `src/qnlangc` 91/91 read-only against updated `qnir_ref.py`; `src/qnir-py` goldens 84/84 + K/C/B/F27/F6 + `E=5a438424...15da` + trace `369ada2b...5866`). T85: Python `_int_at` `type(v) is int` else `Rejection("EXPRESSION_TOO_COMPLEX","EXPRESSION_TOO_COMPLEX")` + non-zoom `do_CMP` via `_int_at`, matching Rust `ref_int`/`Exec::Cmp` on non-integer (`Tuple`/`Zoom`; container `0` handle; no silent-0; no `TypeError`; `Rejection` not swallowed; Zoom branch unchanged; no `src/qnir/src` change); parity tests `t85_non_int_rejection_parity.rs`; see `docs/logs/qnir/t85-non-int-parity`. T87 `Q(4:zoom_cmp)`->`OP_CMP` `emit_signed_cmp` `-1/0/1`, Rust==Python `qir-enc-4/5`, `t87-q4-zoom-cmp-lowering`. T86 `Q(3:cmp)`->`OP_CMP` `-1/0/1`, `t86-q3-cmp-lowering`. T89 `Q(match)` decl-index tag + exhaustive/unique/valid arms, `t89-qmatch-decl-tag-exhaustiveness`. T88 `Q(variant)` ctors `OP_TUPLE k=2[arm_idx,payload]`, `t88-variant-constructors`. Prior T84 Q(match)/Q(loop)/Q(metric_dot); T83 runbook; T81 Gate 2. QnLang `[PENDING]`, QnIR `[PENDING]`. Option B QnLang Alpha. Stage-1 `src/qnlangc-stage1/`. Nuance: Python big-int vs Rust `checked_*` i128 not fixed.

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
| `src/qnir` | 33/33 | `cargo test --offline -q`; 84/84 corpus, `E=5a438424...15da`, trace `369ada2b...5866`; F27/F6 PASS; K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`; T85 `t85_non_int_rejection_parity` |
| `src/qnir-py` | PASS | `python src/qnir-py/qnir_ref.py` (usage OK); `docs/qnir_goldens.md` EXIT=0; Rust==Python parity; T85 `_int_at`+`do_CMP` non-int rejection |
| `src/qnlangc` | 91/91 | read-only `CARGO_INCREMENTAL=0 cargo test --offline -q`, EXIT=0; T89 `Q(match)` decl-index/exhaustive; T88 `Q(variant)` ctors->`OP_TUPLE k=2[arm_idx,payload]`,`name=="call"&&!args.is_empty()`,`V::Arm`,`t88-variant-constructors`; T87 `Q(4:zoom_cmp)`->`OP_CMP` `emit_signed_cmp`; T86 `Q(3:cmp)`->`OP_CMP` `-1/0/1`; T84 Q(match)/Q(loop)/Q(metric_dot); T78/T80 projection, T79 Stage-1 emit, T81 tuple-arity |

## Stage-1 `lexer->parser->emit` baseline (`src/qnlangc-stage1/`)
`types.qnl` 54L `be1e5d89`, `cbor.qnl` 45L `52d7756d`, `driver_test.qnl` 17L `0d948378`, `lexer.qnl` 107L `172b2f86`, `parser.qnl` 86L `022b8434`, `emit.qnl` 252L `89106f59` (sha256[:8]).

## Latest logs
- QnIR: `docs/logs/qnir/index.md` — `t70-primitive-trace-default`, `t77-undefined-sid-cause-preservation`, `t85-non-int-parity`.
- QnLang: `docs/logs/qnlang/index.md` — `t80-tuple-field-uint-lowering`, `t81-tuple-arity-gate`, `t84-match-loop-metric-dot-parity`, `t86-q3-cmp-lowering`, `t87-q4-zoom-cmp-lowering`, `t88-variant-constructors`, `t89-qmatch-decl-tag-exhaustiveness`. Prior T85 `src/qnir` 33/33.

## Open Alpha gaps
`BR/JMP CFG (blocked on QnIR edge-args & per-site trip_ceiling)`, `Stage-1 emit generalization (multi-digit / negation / arithmetic envelopes)`, `OP_CALL containers`. Python big-int vs Rust `checked_*` i128. `Chronosa` & `QnKernel` deferred post-Alpha.
