# Task Log: 2026-12-27_stage0-m13c-runner-structured

- **Task ID:** 2026-12-27_stage0-m13c-runner-structured
- **Date:** 2026-12-27
- **Scope:** stage0-m13c-runner-structured
- **Goal:** Add `exec_qnl_structured` and `run_qm_demo` in `src/src/runner.rs` (+ `qm-demo` CLI arm in `main.rs`) to execute `examples/02_exact_real_refine_e.qnl` and `examples/03_tensor_share_loop.qnl` directly from disk.

## Build & Test (exact results)
- `cargo test`: `running 46 tests`, `test result: ok. 46 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s` — **0 warnings**
- `cargo build --release`: `Finished release profile [optimized] target(s) in 4.04s` — **0 warnings**
- `cargo run --release -- qm-demo`: `OK qm_demo: ex02=[Variant { tag: "Exact", payload: Bool(true) }, Fuel(4)] ex03=[Scaled(Scaled2 { k: 10, z: 4 }), Fuel(6)]`

## Files Created / Updated
- Updated `src/src/runner.rs` (`Variant`, `Tensor`, `exec_qnl_structured`, `run_qm_demo`, 2 disk fixture tests)
- Updated `src/src/main.rs` (`qm-demo` arm, usage line)
- Created `logs/2026-12-27_stage0-m13c-runner-structured.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/runner.rs`, `src/src/main.rs`, `logs/2026-12-27_stage0-m13c-runner-structured.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** 264731bd7e5696e3384b26cf6c42e2e345e10cb5
