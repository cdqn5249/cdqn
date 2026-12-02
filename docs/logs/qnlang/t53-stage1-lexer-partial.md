---
layout: default
title: T53 — Stage-1 lexer.qnl (partial; verified compiler blockers)
nav_exclude: true
---

# T53 — Stage-1 `lexer.qnl` token classification

**F19:** only `src/qnlangc-stage1/lexer.qnl`, `src/qnlangc/tests/`, `docs/logs/qnlang/` touched. `types.qnl`, `cbor.qnl`, `driver_test.qnl`, `src/qnlangc/src/`, `src/qnir*`, and all read-only docs unchanged. QnLang/QnIR remain `[PENDING]`.

## Read-first check

- No automated test in `src/qnlangc/tests/` referenced `qnlangc-stage1/` before this task; `driver_test.qnl` `b_hat=124`, `SUCCESS n=23`, `Rust==Python` were recorded manually in `docs/logs/qnlang/stage1-t33-t34-t37-modules-calls-parity.md` and `stage0-t39-t40-readiness-audit.md`.
- `src/qnlangc-stage1/types.qnl` SHA-256 verified as `50c1960df8077a81507280d851b4059bce0bf935ebcd0df18d8a78b853d56c53` (matches `driver_test.qnl:6`).

## Authored

- `src/qnlangc-stage1/lexer.qnl`: **107 lines / 3283 bytes / sha-256 `a2474af272354510e39cc454fe42a51145a85ab95a2d485db9e00540567b3f25`**. Pure `Library`: headers + `Q(use) types` pin, one `Q(pattern) lex2(q : u64) -> u64`, zero top-level statements/emit. Classification is mask-based (no `=` on byte values): `p = q & 255`, `c = q >> 8`; digit/letter/punctuation membership via u64 bit masks; packed token `(tag << 32) | payload` with `types.qnl` `Token` tag indices (TIdent 0 … BangBracket 13). Handles whitespace→0, digits, letters, `; : ( ) { } , @ !`, `->` (Arrow 3), `![` (BangBracket 13). No `Q(2:split)`; all values scalar `u64`.
- `src/qnlangc/tests/fixtures/stage1_lexer.qnl`: array driver template (input `Q(array)<u8,cap(9)>`, output `Q(array)<u64,cap(8)>`, fold `[1..<9]` with leading index and trailing sentinel).
- `src/qnlangc/tests/stage1_lexer.rs`: 3 tests; `cargo test --offline` **51 passed, 0 failed**.

## Verified blockers — full array SUCCESS not achieved

Per the task's stop-and-report rule, `src/qnlangc/src/` was **not** modified. The following stage-0 defects were reproduced with minimal cases:

1. `lower.rs:641–645` lowers only a fold body's tail; local `Bind`s in the body are never registered → `E_LOWERING_AMBIGUOUS` `unbound identifier`. Fold bodies must be a single expression.
2. `lower.rs:418–446` hard-codes `argc = 1` and `rest[0]` for `OP_CALL`; a two-parameter pattern call silently emits a one-argument call (decoded `OP_CALL argc=1` for `lex2(p,c)`). Hence `lex2` takes one packed `u64`.
3. A one-argument `Q(pattern)` call result used as a `Q(arr_set)` value lowers cleanly but QnIR reports `EXPRESSION_TOO_COMPLEX` (minimal repro: `f(x)->x+1`, `f(Q(97))->v`, `Q(arr_set)(a,Q(0),v)`). This blocks the array driver's fold/store path. Array-accumulator folds inside a callee also trap.
4. `modules.rs:54` joins `Q(use)` paths relative to the importing file and `gates.rs:824` rejects bare `/`, so the driver must be staged next to `lexer.qnl` (tests copy both files into an isolated temp dir).
5. `gates.rs:519–523` rejects folding over a pattern parameter (no `Bind` with `cap(N)`), so the array driver folds over a locally built array.

## What passes (Rust == Python)

Scalar classification driver: `lexer::lex2` on packed pairs for `'a'+' '`, `->`, `![`, `'9'+';'` under `qir-enc-5` with `--budget 8192`. Both `src/qnir` and `src/qnir-py/qnir_ref.py --eval-cbor` report `SUCCESS`, `B_hat=2684`, `Work(E)=2684 U`, `n=662`, identical `final P1 = bd08eeed2ec6032474bb9f1809135a26a87078e836303fa7766826896516de8f`. The array caller fixture passes G1–G14 and lowers under explicit `qir-enc-5`; `qir-enc-4` is rejected with `E_TARGET_MISMATCH` as required.

## Git verification

`git diff --check` clean; HEAD `4611f719cdbd2cbc852be4096131e1cae6a55820`; `git status -s` showed only the three allowed new files. `types.qnl`, `cbor.qnl`, `driver_test.qnl` byte-identical.
