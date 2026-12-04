---
layout: page
title: QnLang T80 Tuple field projection .uint lowering
description: Generalize Stage-0 tuple projection from .0/.1 to any single-op .<uint> and verify Rust==Python parity for 4-tuple and Q(hash) digest fields.
nav_exclude: true
---

# QnLang T80 — tuple field `.uint` lowering (C2a)

- Date: 2026-12-04
- HEAD before work: `9b1e40a5864c0f85c22e7e472f4a5bdac50b2785` (verified code baseline; `main == origin/main`, clean)
- Scope (F19): `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/split.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnir*`, no `docs/qnir*`, no `docs/qnir_goldens.md`, no `docs/_data/glossary`, no `docs/index.md`, no `src/qnlangc-stage1/`, no `src/qnlangc/src/gates.rs`, no `tests/bootstrap.rs`.

## STOP gate

`.0/.1/.2/.3` on a 4-tuple lower and execute under both `qir-enc-4` and `qir-enc-5`; `.0/.1/.2/.3` on a `Q(hash)` 4-tuple lower and execute under `qir-enc-5`; `Q(hash)` + `.2` rejects with `E_TARGET_MISMATCH` under `qir-enc-4`. Rust==Python key lines identical in every case; `r.b_hat == Some(qnir_bhat)`. No out-of-scope edit needed.

## Changes

- `src/qnlangc/src/lower.rs` `NodeKind::Postfix`: kept `.exact?` and the `E_LOWERING_AMBIGUOUS` fallthrough unchanged; replaced the `.0`/`.1` special case with a single-op `.<uint>` selector (`ops[0].strip_prefix('.').and_then(|s| s.parse::<u64>().ok())`) emitting `OP_FIELD [base_ref, idx]`. No bound word is emitted for `FIELD` (QnIR `FIELD` carries ref + index only); `OP_TUPLE` already supports arbitrary arity and `Q(hash)` already binds a 4-word tuple, so no other lowering change was required. Chained `.0.1` still parses as nested single-op postfixes and keeps working.
- `src/qnlangc/tests/split.rs`: kept all 6 existing tests intact; added `tuple_projection_4tuple_rust_python_parity` (4 fields × 2 targets) and `qhash_4tuple_projection_rust_python_parity` (4 digest words under `qir-enc-5` plus `qir-enc-4` `E_TARGET_MISMATCH` assertion), both reusing `eval_parity`.
- `src/qnlangc/tests/bootstrap.rs`: unchanged. `boot_ops_lowers_to_qir_enc5` (`b_hat=358`, 860 B) and `qir_enc4_existing_program_stays_byte_stable` pins remain untouched and pass.

## Verified pins

4-tuple `(Q(1),Q(2),Q(3),Q(4))`, `t.<i>->out:u64`, budget 200000:

| field | target | B_hat / Work(E) / n | final P1 |
|---|---|---|---|
| `.0` | qir-enc-4 | 56 / 56 U / 9 | `9dda001b7e7ee805b971988d8586aa74ed94b0653848f9fd687cbc77e4b0ed3d` |
| `.1` | qir-enc-4 | 56 / 56 U / 9 | `cb92193ef36d46c42fa1a8a4920a060b6582539f861e046e40f1aed839e1937f` |
| `.2` | qir-enc-4 | 56 / 56 U / 9 | `4668767c370497929fadfc9ae5b63a19265e4d4fe46ed75e94286bf122b677e2` |
| `.3` | qir-enc-4 | 56 / 56 U / 9 | `e58a969d26aa496fcf52b3926cfb0dcedd81c67d8a58f130ed6dddacd4b13b1b` |
| `.0` | qir-enc-5 | 56 / 56 U / 9 | `b3ac9aeb72c861db67e6db4f7c2f25e62404aa413f04d2fa7ae25f90fee82844` |
| `.1` | qir-enc-5 | 56 / 56 U / 9 | `3f9ed973b9384431e6f317e08f7ba4f388356875f5ead6157e703cc83719d58a` |
| `.2` | qir-enc-5 | 56 / 56 U / 9 | `1970b1c752f06d164cd6bb7f64cdcff4d48bbc2bce64a8eb9731e88b7469b12c` |
| `.3` | qir-enc-5 | 56 / 56 U / 9 | `3c5f5df3dd725e7d0fe0357f2a0baeee4d6957df46f86e910bb129f75cb86bc8` |

`Q(hash)(x, Q(64))` digest words, `qir-enc-5`, budget 200000:

| field | B_hat / Work(E) / n | final P1 |
|---|---|---|
| `.0` | 330 / 330 U / 6 | `4514ea04a2a1d8b5e1e4e902c93490e8366f90b26c1baa145feb388755c810e9` |
| `.1` | 330 / 330 U / 6 | `ede49866c40e859eb3d7d256767c2aa551323044cc00c8b69ca8a59f3ac3933f` |
| `.2` | 330 / 330 U / 6 | `135cb848819d9afdbf0d54625b0e18c081946df445da2adce03f07184b0fc769` |
| `.3` | 330 / 330 U / 6 | `5a3e6501b2b33d3b8f410d54d4fef28cd8246f5f41f9e5c67e54a4694ec588ba` |

All `outcome: SUCCESS`; four distinct `P1` per family. `qnlangc` `b_hat` matched qnir `B_hat` in all 12 cases.

## Verification

- `src/qnlangc`: `CARGO_INCREMENTAL=0 cargo test --offline -q --test split` → **8 passed, 0 failed, EXIT=0** (1.76 s).
- `src/qnlangc`: `CARGO_INCREMENTAL=0 cargo test --offline -q` ×3 → **84/84 PASS, EXIT=0** on every run (run1 84, run2 84, run3 84; 0 failed).
- `src/qnir`: `CARGO_INCREMENTAL=0 cargo test --offline -q` → **31/31 PASS, EXIT=0** (25+2+2+2).
- `python src/qnir-py/qnir_ref.py` → usage printed, EXIT=2 (expected usage check).
- `git diff --check` → EXIT=0.

## Deferred (C2b)

Static tuple-arity / non-tuple gate in `src/qnlangc/src/gates.rs`: currently `gates.rs` records postfix dots only for G5 array/table proof checks, so an out-of-range `.<uint>` on a tuple or any projection on a non-tuple still reaches QnIR and panics (`fs[idx]` in `interp.rs`, `v[1][idx]` in `qnir_ref.py`; non-tuple `postulate (v): FIELD reads a tuple value`). A scoped C2b task should derive the declared arity (tuple literal, `Q(tuple)<...>`, or `Q(hash)` = 4) and emit a typed fatal before lowering, without changing valid projections.
