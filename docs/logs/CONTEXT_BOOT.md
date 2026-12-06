# CONTEXT_BOOT

Truth-source-first. Verify `git rev-parse HEAD`, `git status -s`, run `cargo test --offline`, recompute `sha-256`, re-read source & logs before claiming. Receipt log per task. F19.

## Current
Verified code baseline `8f21d68eacb9f8aa72f4dbcee93f438b9d0aab25` + T95 (`main == origin/main`, clean; `src/qnir` **48/48**; `src/qnlangc` 96/96 read-only; `src/qnir-py` goldens 84/84 + K/C/B/F27/F6 + `E=5a438424...15da` + trace `369ada2b...5866`). T95: `qir-prof-pure-strict-1`/`dcc_pure_strict_1` (`enc_max=qir-enc-4`, `may_emit=false`, `s_max=1024`, `trip=1`, `c_max=4`, `f_max=32`, `gateway=20`) registered in `docs/dcc_profile.md`, `bhat.rs`, `qnir_ref.py`; `{baseline, pure-1, strict-1, pure-strict-1}` closed under `⊓`; 4 parity fixtures; see `docs/logs/qnir/t95-pure-strict-lattice-parity`. Prior T94 QnLang DCC registry/attenuation/gates; T93 QnIR `V.prof` registry; T92 DCC candidate spec. QnLang `[PENDING]`, QnIR `[PENDING]`. Option B QnLang Alpha. Stage-1 `src/qnlangc-stage1/`. Nuance: `dcc_pure_strict_1` not yet mapped by qnlangc; Rust CONST/DIV panic corners remain.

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
| `src/qnir` | 48/48 | `cargo test --offline -q`; 84/84 corpus, `E=5a438424...15da`, trace `369ada2b...5866`; F27/F6 PASS; K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`; T95 pure-strict, T93 registry, T90 i128, T91 typed fatal |
| `src/qnir-py` | PASS | `python src/qnir-py/qnir_ref.py` (usage OK); `docs/qnir_goldens.md` EXIT=0; Rust==Python parity; T95 pure-strict, T93 profile registry, T90 i128/DIV/MOD, T91 typed fatal |
| `src/qnlangc` | 96/96 | `CARGO_INCREMENTAL=0 cargo test --offline -q`, EXIT=0; T94 DCC registry/attenuation/gates, T89 `Q(match)`, T88 `Q(variant)`, T87/T86 `OP_CMP`, T84 match/loop/metric_dot |

## Stage-1 `lexer->parser->emit` baseline (`src/qnlangc-stage1/`)
`types.qnl` 54L `be1e5d89`, `cbor.qnl` 45L `52d7756d`, `driver_test.qnl` 17L `0d948378`, `lexer.qnl` 107L `172b2f86`, `parser.qnl` 86L `022b8434`, `emit.qnl` 252L `89106f59` (sha256[:8]).

## Latest logs
- QnIR: `docs/logs/qnir/index.md` - `t91-panic-to-typed-fatal-parity`, `t93-profile-registry-parity`, `t95-pure-strict-lattice-parity`.
- QnLang: `docs/logs/qnlang/index.md` - `t86-q3-cmp-lowering`, `t87-q4-zoom-cmp-lowering`, `t88-variant-constructors`, `t89-qmatch-decl-tag-exhaustiveness`, `t94-dcc-profile-attenuation-lowering`.

## Open Alpha gaps
`BR/JMP CFG (blocked on QnIR edge-args & per-site trip_ceiling)`, `Stage-1 emit generalization (multi-digit / negation / arithmetic envelopes)`, `OP_CALL containers`. Python big-int vs Rust `checked_*` i128. `Chronosa` & `QnKernel` deferred post-Alpha.
