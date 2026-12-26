# Task Log: 2026-12-26_stage0-m8-witness-kernel

- **Task ID:** 2026-12-26_stage0-m8-witness-kernel
- **Date:** 2026-12-26
- **Scope:** stage0-m8-witness-kernel
- **Goal:** Add deterministic `QNL\0WTC` witness-checking kernel with Spec 01 v2 epistemic composition/reconciliation, Qbypass rule verification, and Spec 14 v2 Pareto proof selection.

## `cargo test` (exact output)
- `running 28 tests`
  - New kernel tests: `kernel::tests::epistemic_composition_never_escalates ... ok`, `kernel::tests::reconcile_requires_non_empty_and_catches_breach ... ok`, `kernel::tests::qbypass_enforces_purity_and_revocation ... ok`, `kernel::tests::pareto_selects_min_w_extract_vs_why ... ok`
  - Plus 24 prior M1–M7 tests, all `ok`.
- `test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s`
- Warning (test profile, 1): `variants Interval and Exact are never constructed` in `BoundClaim` (`src\kernel.rs:40`).

## `cargo run --release -- kernel-demo` (exact output)
- `OK kernel_demo: wtc_bytes=76 witness=0xce32e63e40e2ef1b reconcile_10ms=true reconcile_0.001ms=true`
- Warnings (release profile, 7): dead_code for unused enum variants/struct/functions in binary build (`Ev::MeasuredPending`, `Ev::TrustedRoot`, `Ev::Unproved`, `BoundClaim::Lower/Interval/Exact`, `ProofMetrics`, `Prefer`, `combine_hashes`, `compose_ev`, `select_best_proof`) — all exercised by `#[cfg(test)]` or reserved for downstream M9 integration. No compile errors.

## Files Created / Updated
- Created `src/src/kernel.rs` (UTF-8, no BOM; `Ev`, `BoundClaim`, `compose_ev`, `reconcile`, `encode_wtc_witness`, `verify_wtc_header`, `verify_qbypass`, `select_best_proof`, `run_kernel_demo`, 4 unit tests)
- Updated `src/src/main.rs` (`mod kernel;`, `kernel-demo` arm, usage line)
- Created `logs/2026-12-26_stage0-m8-witness-kernel.md`
- Updated `logs/index.md`
- `src/target/`, `receipts/`, and all `.qnl.proof` files NOT pushed.

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/kernel.rs`, `src/src/main.rs`, `logs/index.md`, `logs/2026-12-26_stage0-m8-witness-kernel.md`.

## Status
- **Status:** DONE
- **Commit:** 6be6ebc9f9acc32ab258532f6a3218fafaa1fdc9
