---
layout: default
title: T52 — Q(fold) ARR_GET element bound
nav_exclude: true
---

# T52 — `Q(fold)` `ARR_GET` uses `elem_bnd(T)`

**F19:** modified only `src/qnlangc/` and `docs/logs/qnlang/`. No `src/qnir*`, `src/qnlangc-stage1/`, `docs/qnlang.md`, `docs/qnir*`, `docs/qnir_goldens.md`, or `docs/_data/glossary` touched. QnLang/QnIR remain `[PENDING]`.

## Read-first check

- **Why `bnd(hi)` was used.** `Q(fold)` lowers by fully unrolling the declared compile-time range `[lo..hi)` (`lower.rs:613–629`); it emitted `ARR_LEN` but ignored the result (`lower.rs:627–628`) and reused the range ceiling `hi` as the value bound on each `ARR_GET` (`lower.rs:633–635`). §7.1 defines the `ARR_GET` bound as `val <= elem_bnd(T)`, which the standalone `Q(arr_get)` row derives from `array_elem_hi(seq)` (`lower.rs:338–342, 504–511`). The fold row was therefore wrong for any element whose value exceeds the fold range index ceiling.
- **`Q(fold)` accumulator capabilities.** Gates only require `cap(N)` on the folded container (`gates.rs:519–523`) and walk `init`/`body` (`gates.rs:232–233`); there is no accumulator qtype restriction. Lowering takes the accumulator from `self.value(*init, declared_ty)` (`lower.rs:617`) and replaces it with the body tail (`lower.rs:645`), so **scalar, `Q(tuple)`, and affine `Q(array)` accumulators are all admitted** (confirmed by `tests/fold.rs::fold_accumulator_admits_scalar_tuple_and_array_inits`). Only the body's own operations impose semantic meaning; the accumulator type itself is not constrained.
- **Existing non-scalar arrays.** `tests/fixtures/qchem.qnl:6,12–15` is the only `Q(array)` with a non-scalar element: `Pair = Q(tuple)<Stoich,Stoich>` and `Q(arr_new)<Pair, cap(2)>`, followed by `Q(fold) arr2 over [Q(0)..<Q(2)] init(Q(0))`. `bound_hi`/`erased.bounds` have no entry for `Pair`, so `array_elem_hi` returns `None`. `tests/fixtures/boot_loop.qnl:9` uses `T : u64`. No variant-element array exists in any test.

## Fix

`lower.rs:629–635`: compute `elem_hi = self.array_elem_hi(*seq).unwrap_or(hi)` and emit `ARR_GET` with `bnd(elem_hi)`. The fallback preserves the §6.4 `Pair` fold byte-for-byte; scalar arrays now use the real `elem_bnd(T)`. Only the bound *value* changes; word/opcode counts and `B_hat` are unchanged.

## Tests (`src/qnlangc/tests/fold.rs`, 3 tests)

- `fold_byte_array_uses_elem_bnd_and_rust_python_agree`: `Q(array)<u8, cap(8)>` holding `65/97/255`, fold range `[0..<3]`. Before the fix, `bnd(3)` produced `EXPRESSION_TOO_COMPLEX` at the first read; after, Rust and Python `--eval-cbor` both report `SUCCESS`, `B_hat=158`, `Work(E)=158 U`, `n=27`, identical `final P1 = bac504f97daabd41b099d6f52ab742969a86f013827f8c8acd3052c43f464929`. `words=208`, `opcodes=27`.
- `qchem_pair_fold_fallback_stays_byte_stable`: §6.4 `qchem.qnl` still lowers byte-identically (`sha256=92214a13eaed8fe2`, `bytes=1775`, `B_hat=144`), confirming the `unwrap_or(hi)` fallback.
- `fold_accumulator_admits_scalar_tuple_and_array_inits`: scalar, `Q(2:cons)` tuple, and `Q(arr_new)` array accumulators all pass gates and lower.

## Test run

`cargo test --offline` in `src/qnlangc/`: **48 passed, 0 failed**, reproduced 3× with exit 0 (arrays 8, bootstrap 6, expose 3, fold 3, lower 3, modules 6, split 4, worked 15).

## Git verification

`git diff --check` clean; only `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/fold.rs`, `docs/logs/qnlang/t52-fold-arr-get-elem-bound.md`, and `docs/logs/qnlang/index.md` touched. Pre-commit HEAD `c75bf76c20be8f5f69310e6ae7c057d4b75ea3b9`.
