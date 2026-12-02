---
layout: default
title: T61 — exact Stage-1 lexer token classification
nav_exclude: true
---

# T61 — `lex2` exact token classification

**F19:** only `src/qnlangc-stage1/lexer.qnl`, `src/qnlangc/tests/` and `docs/logs/qnlang/` touched. `src/qnlangc/src/`, `types.qnl`, `cbor.qnl`, `driver_test.qnl`, `parser.qnl`, `src/qnir*`, and read-only docs unchanged.

## Read-first

`types.qnl` SHA-256 `50c1960d…` gives `Token` tags 0..13. T59 established that fixed shifts on combined masks (`M0`/`M1`) made every byte misclassify: whitespace→47, digits→48/46, letters→29, `->`→47, `![`→45. `lex2(q)` keeps `q = prev + cur*256` and packed `(tag<<32)|payload`.

## Fix (`lexer.qnl`, 107 lines / 3184 bytes / SHA-256 `172b2f86e8bd846ec3814a0d8978c5a505fd6975ff3d8d057426f51ca5aadcc7`)

- All classification now uses `Q(bshr)(single_bit_mask, lp|lc)` + `Q(band)(…,1)` with explicit in-range bit indices, gated by exact high-nibble flags (`hp != 0/1`, `hc != 0/1`) produced by T60 booleans. Bit tests are inlined: a nested `lex_bit` callee was found to overwrite the caller's `p` via QnIR's flat sid space, so no helper call is used inside `lex2`.
- Classes are mutually exclusive: whitespace (0/9/10/13/32) and unhandled bytes (`-` alone, `>`, `[`) produce 0; `A..Z`/`_`/`a..z` → tag 0 payload `p`; digits `48..57` → tag 1 payload `p`; `->` → tag 3, `![` → tag 13, `!` otherwise → tag 12; `; : ( ) { } , @` → tags 4..11 with payload 0.

## Pins adjusted

| Test | Pin | Old → New |
|---|---|---|
| `stage1_lexer.rs` scalar | `B_hat` | `2876` → `2556` |
| `stage1_lexer.rs` array | `B_hat` | `7704` → `6984` |
| `stage1_lexer.rs` array | `final P1` | `49cea7a9…` → `fe91c35e…` |
| `stage1_parser.rs` driver | `B_hat` | `5406` → `5290` |
| `stage1_parser.rs` driver | `final P1` | `afbca3f4…` → `98db867c…` |
| `tests/fixtures/stage1_lexer.qnl`, `tests/fixtures/stage1_parser.qnl` | lexer digest | `a2474af2…` → `95ba276a…` |
| `tests/fixtures/stage1_parser.qnl` | parser fold range | `[1..<2]` → `[1..<4]` (token len changed) |

`stage1_parser.rs` `PIN_LEXER` updated to the new hash.

## Value-asserting tests (`stage1_lexer.rs`)

25 exact-value cases (whitespace ×5, digits ×3, letters ×4, punctuation ×8, `!`, `![`, `->`, `-` alone, `>` alone) use the computed token as an index selector: `actual != expected` on a len-1 array — a wrong tag or payload traps with `EXPRESSION_TOO_COMPLEX`. Rust and Python both report `SUCCESS` with identical `B_hat`/`Work(E)`/`n`/`final P1` for every case. Existing scalar and array lexer/parser drivers remain green.

`cargo test --offline`: **68 passed, 0 failed**, reproduced 3× with exit 0.

## Git verification

`git diff --check` clean; pre-commit HEAD `3e20f1e71b3a1854141f15d30bb8953279234`.
