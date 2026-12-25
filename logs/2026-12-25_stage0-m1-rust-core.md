# Task Log: 2026-12-25_stage0-m1-rust-core

- **Task ID:** 2026-12-25_stage0-m1-rust-core
- **Date:** 2026-12-25
- **Scope:** stage0-m1-rust-core
- **Goal:** Add dependency-free Rust Stage-0 Milestone 1 core implementing the Spec 11 v2 deterministic test vectors and a native CPU integer benchmark.

## Toolchain Status
- `rustc --version`: `rustc 1.100.0 (0ef1bc386 2026-11-09)`
- `cargo --version`: `cargo 1.100.0 (3acc79c0c 2026-11-05)`

## `cargo test` (exact output summary)
- `running 5 tests`
  - `tests::vector1_binary_qir_header ... ok`
  - `tests::vector2_div_qr_exact_int_and_zero_trap ... ok`
  - `tests::vector3_exact_real_width2_and_bool3 ... ok`
  - `tests::vector4_reject_source_ev ... ok`
  - `tests::vector5_reject_revoked_opcode ... ok`
- `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

## `cargo run --release -- bench` (exact output)
- `warning: constant DEFAULT_ALG_ALLOWLIST is never used` (non-test release build warning; used in `#[cfg(test)]` only)
- `cpu_int_10m_native: warmup=1 N=5 outcome=Val min_ms=13.237 p50_ms=14.278 p99_ms=14.343 max_ms=14.343 var=0.317932`
- Comparison: native Rust `14.278 ms` p50 vs. prior Python `2,730.156 ms` p50 for 10M integer ops (~191x faster; different loop mix, indicative only).

## Files Created / Updated
- Updated `.gitignore` (added `src/target/`; kept all existing lines)
- Created `src/Cargo.toml`
- Created `src/src/main.rs` (UTF-8, no BOM; 7,937 chars / 275 lines; `#![forbid(unsafe_code)]`)
- Created `logs/2026-12-25_stage0-m1-rust-core.md`
- Updated `logs/index.md`
- `src/target/` is gitignored and NOT pushed.

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `.gitignore`, `src/Cargo.toml`, `src/src/main.rs`, `logs/index.md`, `logs/2026-12-25_stage0-m1-rust-core.md`.

## Status
- **Status:** DONE
- **Commit:** a01c2610ab036796e5329c8836637beb861fa82d
