---
layout: default
title: T57 — Stage-1 array lexer driver parity
nav_exclude: true
---

# T57 — complete Stage-1 array lexer driver

**F19:** only `src/qnlangc/tests/fixtures/stage1_lexer.qnl`, `src/qnlangc/tests/stage1_lexer.rs`, and `docs/logs/qnlang/` touched. `src/qnlangc/src/`, `src/qnlangc-stage1/lexer.qnl`, `types.qnl`, `cbor.qnl`, `driver_test.qnl`, `src/qnir*`, and all read-only docs unchanged.

## Read-first verification

- `src/qnlangc-stage1/lexer.qnl` SHA-256 `a2474af272354510e39cc454fe42a51145a85ab95a2d485db9e00540567b3f25` (unchanged); 107 lines. `lex2(q)` packs `q = prev + cur*256`, `p = q & 255`, `c = q >> 8`; tag in the high 32 bits (`(tag << 32) | payload`) with `types.qnl` Token indices TIdent 0 … BangBracket 13. No top-level `emit`.
- `types.qnl` `50c1960d…`, `cbor.qnl` `d6624d2c…`, `driver_test.qnl` `786e8fd5…` — all unchanged.
- T55's `I_Sec` rejects `..` traversal, so a direct `../../../qnlangc-stage1/lexer.qnl` pin cannot be used from `tests/fixtures/`; the test stages `lexer.qnl` + `types.qnl` into an isolated temp dir next to the driver and keeps the simple `"lexer.qnl"` pin.

## Driver (`tests/fixtures/stage1_lexer.qnl`)

- `Q(array)<u8, cap(10)>` input: leading sentinel 0, bytes `a`, space, `-`, `>`, `!`, `[`, `9`, `;`, trailing sentinel 0. Covers whitespace, identifier, digit, both punctuation classes, `->` and `![`.
- `Q(fold)` over `[Q(1)..<Q(10)]` with body `Bind`s: `arr_len(acc)`, `arr_get(acc, len-1)`, `arr_get(input, i-1/i)`, `lexer::lex2(prev + cur*256)`, a scalar zero flag `z*z` (1 iff token > 0), and an affine `arr_set(acc, idx, val)` whose index is `len` for a non-zero token (append) and `len-1` for a zero token (re-write the previous token unchanged, i.e. skip). No container inside `Q(2:split)`.
- Output `Q(array)<u64, cap(16)>` seeded with slot 0 = 0; five non-zero packed tokens: `97` (TIdent `a`), `3<<32` (Arrow), `13<<32` (BangBracket), `(1<<32)|57` (Num), `4<<32` (Semi). Driver reads slots 1–5 and `arr_len`, then `Q(drop)`s both arrays.

## Parity

`qir-enc-5`, `--budget 8192`: qnlangc `B_hat=7236`; both `src/qnir` and `src/qnir-py/qnir_ref.py --eval-cbor` report `SUCCESS`, `B_hat=7236`, `Work(E)=7236 U`, `n=1724`, identical `final P1 = b0a020aa0834da78128998492ab4896393bf969913f8964bea85dd80bd23402a`. `qir-enc-4` still rejects the bitwise rows with `E_TARGET_MISMATCH`.

`tests/stage1_lexer.rs` keeps the pure-library digest check and the scalar `lex2` parity test (`B_hat=2684`). Full suite: `cargo test --offline` **64 passed, 0 failed**, reproduced 3× with exit 0.

## Git verification

`git diff --check` clean; pre-commit HEAD `13f5ad8e636beacca406ce4d6b38c7873e45c324`.
