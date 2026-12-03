---
layout: page
title: QnLang T79 Stage-1 emit.qnl Q(0) repair and scalar byte parity
description: Repair the Stage-1 emit.qnl zero selector and verify byte-for-byte qir-enc-5 envelope parity plus Rust==Python execution parity for Q(0)/Q(1)/Q(7)/Q(9).
nav_exclude: true
---

# QnLang T79 — Stage-1 `emit.qnl` Q(0) branch and scalar parity

- Date: 2026-12-03
- HEAD before work: `61ecec0bf2955596c84062c6c80bd79b2d0ce67a` (verified code baseline; `main == origin/main`, clean)
- Scope (F19): `src/qnlangc-stage1/emit.qnl`; `src/qnlangc/tests/fixtures/stage1_{emit,emit_zero,emit_one,emit_seven}.qnl`; `src/qnlangc/tests/stage1_emit.rs`; this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc/src/`, no `src/qnir*`, no `docs/qnir*`, no `docs/qnir_goldens.md`, no `docs/_data/glossary`, no `docs/index.md`, no `{types,cbor,lexer,parser}.qnl`.

## STOP gate

`Q(0)` Stage-1 emission now matches `qnlangc --emit-qir --target qir-enc-5` byte-for-byte (283 B); `Q(1)/Q(7)/Q(9)` remain unchanged (291 B). All four execute in Rust `qnir` and Python `qnir_ref.py` with `SUCCESS`, `Work(E) = 36 U`, `n = 4`, identical key/trace lines, and distinct `final P1`. No out-of-scope edit was needed.

## Diagnosis

The old selector `nz = (lv + 255) >> 8` evaluated to 1 for ASCII `'0'` (`lv = 48`), so `stage1_emit_zero.qnl` emitted the Q(9)-shaped 291-byte template with `w24 = 0`, truncated to 283. Real `Q(0)` has no literal word: key6 payload 200 (a0) vs 208 (a1), literal-present flag chunk 23 = 0, and tail chunks 24..36 = Q(9) chunks 25..36 with chunk 36 = 0. The a0 constants in `emit.qnl` were already correct; only the selector was wrong. This was not a pre-T76 defect (T76 changed qnlangc entry sids, unrelated to Stage-1 emit).

## Changes

- `src/qnlangc-stage1/emit.qnl`: 13 occurrences of `Q(bshr)(lv + Q(255), Q(8)) -> nz : u64;` replaced by `(lv != Q(48)) -> nz : u64;`. For `lv ∈ 49..=57` (`Q(1..9)`) `nz` stays 1 and every emitted word is bit-identical; for `lv = 48` (`Q(0)`) `nz = 0`, selecting the existing a0/283-byte path.
- `emit.qnl` sha256: `89106f59cc6178710824297a7123030174e0d0adfbcc8fe32899bba8190c8ff4` (`[:8] = 89106f59`); 252 lines.
- Fixtures: `c23v` selector changed from `Q(bshr)(elv + Q(255), Q(8))` to `(elv != Q(48))` in all four drivers (chunk 23 = 0 only for `Q(0)`; `0x01000000` for `Q(1..9)`). `em` import pin rotated to `sha-256:89106f59…` in all four. New `stage1_emit_one.qnl` (source byte `49`/`'1'`) and `stage1_emit_seven.qnl` (byte `55`/`'7'`).
- `src/qnlangc/tests/stage1_emit.rs`: `PIN_EMIT` rotated to `89106f59…`; pin-check loop now covers all four fixtures; `VARIANTS` widened from 1 to 4 entries (`'0'` 283 B, `'1'` 291 B, `'7'` 291 B, `'9'` 291 B). Existing tests and assertions unchanged.

## Verified pins

| digit | fixture | envelope bytes | driver B_hat | envelope B_hat / Work(E) / n | final P1 |
|---|---|---:|---:|---|---|
| `Q(0)` | `stage1_emit_zero.qnl` | 283 | 17764 | 36 / 36 U / 4 | `dc12e35b7d5949672088f788cc26e2cc058f5d022e33c3d3cabf2896a67e76b5` |
| `Q(1)` | `stage1_emit_one.qnl` | 291 | 17764 | 36 / 36 U / 4 | `c217fc184465e28da4b101ee2bd7e617c02992ed0d4e9a41a8f3e7298fa98ae6` |
| `Q(7)` | `stage1_emit_seven.qnl` | 291 | 17764 | 36 / 36 U / 4 | `6b98f874cee17179919ec4ca10568f9acae28b17024793fc2d6fdcbbb55d03f2` |
| `Q(9)` | `stage1_emit.qnl` | 291 | 17764 | 36 / 36 U / 4 | `408ba1f2d386a02c19662d2c9758d32aec7cb2aed3047b2b53781f80bb072089` |

Driver `B_hat = 17764 <= 25000` (headroom 7236 U); `cap(40)` stays at 37 chunks / 50 `ARR_SET(cap=40)` records; qir-enc-4 rejection (`E_TARGET_MISMATCH`) preserved for all four fixtures.

## Verification

- `src/qnlangc`: `CARGO_INCREMENTAL=0 cargo test --offline -q --test stage1_emit` → **2 passed, 0 failed, EXIT=0** (222.65 s; all four variants).
- `src/qnlangc`: `CARGO_INCREMENTAL=0 cargo test --offline -q` ×3 → **82/82 PASS, EXIT=0** on every run (run1 82, run2 82, run3 82; 0 failed).
- `src/qnir`: `CARGO_INCREMENTAL=0 cargo test --offline -q` → **31/31 PASS, EXIT=0** (25+2+2+2).
- `python src/qnir-py/qnir_ref.py` → usage printed, EXIT=2 (expected usage check).
- `git diff --check` → EXIT=0.

## Deferred

- Multi-digit / negated / arithmetic envelopes (`Q(42)`, `-Q(3)`, `Q(2)+Q(3)`) remain outside the fixed single-digit template: 291-byte literal form, 291-byte negation form (chunk 22 flag), and 428-byte two-CONST+ADD form respectively; each needs a separate lexer/parser or template extension.
