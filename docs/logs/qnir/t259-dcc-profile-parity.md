---
layout: page
title: QnIR T259 DCC profile table parity (Rust vs Python)
description: Automated parity test verifying bhat.rs profile_for_name matches qnir_ref.py for all named profiles/aliases on enc_max, may_emit, s_max, trip_ceiling, c_max, f_max, gateway, and charge[1..16]=4
nav_exclude: true
---

# T259 — DCC profile table parity (Rust vs Python)

- Date: 2026-12-17.
- Baseline: `3162400bd0112064f8d6ebc0a5d9810b2c641665` (`main == origin/main`, clean; T258 sealed).
- Scope (F19 QnIR-only): `src/qnir/tests/t259_dcc_profile_parity.rs` (new), this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. No edits to `src/qnir/src/*`, `src/qnlangc*`, or `docs/dcc_profile.md`.

## Evidence

- Rust source of truth: `src/qnir/src/bhat.rs` (`profile_for_name`, `golden_profile`, `base_charge`).
- Python source of truth: `src/qnir-py/qnir_ref.py` (`profile_for_name` / `ENC_RANK` table).
- Compared names (canonical + aliases): `qir-prof-golden-2`, `qir-prof-golden-1`, `qir-prof-ext-containers-1`, `qir-prof-ext-calls-1`, `qir-prof-ext-bootstrap-1`, `qir-prof-bootstrap-1`, `qir-prof-pure-1`, `qir-prof-strict-1`, `qir-prof-pure-strict-1`, `qir-prof-loop-1`.
- Fields compared per name: canonical `name`, `gateway` (20), `enc_max`, `may_emit`, `s_max`, `trip_ceiling`, `c_max`, `f_max`, and charge table shape (base opcodes 1..16 / CLASS_OF base ops all charge 4; Rust `charge[0]=0`, `charge[1..=16]=4`).
- Negative parity: unknown `qir-prof-nope` refused by both.

## Result

- `CARGO_INCREMENTAL=0 cargo test --offline -q --test t259_dcc_profile_parity -- --nocapture`: **1 passed, 0 failed**.
- Full `src/qnir` suite: `CARGO_INCREMENTAL=0 cargo test --offline -q` => **129 passed, 0 failed, 0 ignored** (18.8s).
- No Rust/Python profile mismatch found; no `src/qnir/src/*` edits required.

## Note

The qnir crate is binary-only (no `src/lib.rs`), so the test validates the Rust registry by parsing `src/qnir/src/bhat.rs` constants/table and compares them against the Python `profile_for_name` output (executed from `qnir_ref.py`). This keeps the check automated without widening crate API surface.
