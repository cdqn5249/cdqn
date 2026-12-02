---
layout: default
title: T50 — Q(arr_len)/Q(arr_get)/Q(arr_set) lowering
nav_exclude: true
---

# T50 — standalone `Q(arr_len)` / `Q(arr_get)` / `Q(arr_set)`

**F19:** modified only `src/qnlangc/` and `docs/logs/qnlang/`. No `src/qnir*`, `src/qnlangc-stage1/`, `docs/qnlang.md`, `docs/qnir*`, `docs/qnir_goldens.md`, or `docs/_data/glossary`. QnLang/QnIR remain `[PENDING]`. No `Q(arr_batch)`; no `b"..."`/char-literal sugar.

## Truth source

`docs/qnlang.md` v0.1.0-draft.6 §2.3, §4 EBNF, §5.2 signatures, §6.2 Gate 2/5, §7.1 rows; `docs/qnir_containers.md` §7.3–§7.5 read-only. Existing `Q(arr_new)` (tag 17), `Q(store)` (tag 20 + append ordinal), `Q(fold)` (`ARR_LEN`+`ARR_GET`), `Q(2:split)`, `.0`/`.1`, and `Q(use)` digests are unchanged.

## Implementation

- **Parser** (`parser.rs`): `arr_len` in `BUILTINS_UNARY`; `arr_get`/`arr_set` in `BUILTINS_BINARY`; arities enforced in `gates.rs` (1/2/3).
- **Gates** (`gates.rs`):
  - Receiver must resolve to `Q(array)<T, cap(N)>` (through `Q(type)` aliases) or be an `arr_new` ctor; a scalar, `Q(table)`, or other expression is `E_BOUND_OVERFLOW`.
  - `idx` must be `u64`; static `idx < 0` or `idx >= N` is `E_BOUND_OVERFLOW`.
  - Static `Q(arr_set)` value outside `0..=elem_bnd(T)` (including negative) is `E_BOUND_OVERFLOW`.
  - Affine: `Q(arr_set)` joins `Q(store)`/`Q(batch)`/`Q(drop)` in the consume set; `Q(arr_len)`/`Q(arr_get)` are borrows and a read after consumption is `E_AFFINE_USE_AFTER_CONSUME`.
- **Lowering** (`lower.rs`):
  - `Q(arr_len)(arr)` → `ARR_LEN` tag `18`, `ref(arr), bnd(len <= N), ext = 0`, `4 U`.
  - `Q(arr_get)(arr, idx)` → `ARR_GET` tag `19`, `ref(arr), ref(idx), bnd(val <= elem_bnd(T)), ext = 0`, `8 U`.
  - `Q(arr_set)(arr, idx, v)` → `ARR_SET` tag `20`, `ref(arr), ref(idx), ref(v), ext = 0`, `10 U`.
  - `N` and `elem_bnd(T)` come from the bound receiver's declared qtype (or `arr_new` generics); no implicit target is introduced (`lower_with_target` requires `qir-enc-4`/`qir-enc-5`).

## Tests (`src/qnlangc/tests/arrays.rs`, 8 tests)

- Store/read/overwrite/append/drop program lowers under **both** `qir-enc-4` and `qir-enc-5` with identical `B_hat`, `words`, `opcodes` (`128 / 145 / 20`).
- `Q(arr_len)` alone: `B_hat=40`, `opcodes=5`, `words=31`.
- Immutable borrow: `Q(arr_len)`/`Q(arr_get)` then a single `Q(drop)` is clean.
- `Q(arr_set)` consumes: use-after-consume → `E_AFFINE_USE_AFTER_CONSUME`; double consume → `E_AFFINE_DOUBLE_CONSUME`.
- Static `idx == N`, static negative `idx`, static value `300 > elem_bnd(u8)=255`, static negative value, non-`u64` index, scalar receiver, and `Q(table)` receiver all reject with `E_BOUND_OVERFLOW`.
- `Q(array)<u8, cap(N)>` accepted; dynamic OOB is admitted by gates and lowers.
- `--eval-cbor` parity: the success program reports `SUCCESS` in both Rust and Python with identical `B_hat=128`, `Work(E)=128 U`, `n=20`, and `final P1 = c27935fe1b7b8f3c56c95d3cea1be6ce4a1486f7277c82b75c3025df4e3f3f96`; the dynamic-OOB program reports `EXPRESSION_TOO_COMPLEX` in both with `B_hat=66`, `Work(E)=50 U`, `n=7`, and `final P1 = aa974a5994f6482639dddace6dd39b8335e0da02551751eb4270f9a83a11f7ea`. Python is skipped (not failed) when the interpreter or `qnir_ref.py` is unavailable.

## Test run

`cargo test --offline` in `src/qnlangc/`: **45 passed, 0 failed** (arrays 8, bootstrap 6, expose 3, lower 3, modules 6, split 4, worked 15), reproduced 3× with exit 0.

## Git verification

`git diff --check` clean; only `src/qnlangc/src/{parser,gates,lower}.rs`, `src/qnlangc/tests/arrays.rs`, `docs/logs/qnlang/t50-array-builtins-lowering.md`, and `docs/logs/qnlang/index.md` touched. Pre-commit HEAD `6e130e2e4a036d5514711d790ae1c56f71ae8655`.
