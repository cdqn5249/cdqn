# Task Log: 2026-12-28_stage0-m16-exposer-docs

- **Task ID:** 2026-12-28_stage0-m16-exposer-docs
- **Date:** 2026-12-28
- **Scope:** stage0-m16-exposer-docs
- **Goal:** Add built-in offline low-token `guide` and `op-sig [name]` commands to `src/src/exposer.rs` and `src/src/main.rs` covering `Spec 02 v4`, `Spec 18 v2`, and `Spec 19 v1`.

## Build & Test (exact results)
- `cargo test`: `running 54 tests`, `test result: ok. 54 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s` — **0 warnings**
- `cargo build --release`: `Finished release profile [optimized] target(s) in 4.40s` — **0 warnings**
- `cargo run --release -- guide`: 12 lines (offline 1-screen language guide, 0 warnings)
- `cargo run --release -- op-sig hensel_step`: `[mod_pk] hensel_step: hensel_step(p, k, r, f_r, df_r) -> Mod<p,k+1> (NotARoot / SingularLift)`

## Files Created / Updated
- Updated `src/src/exposer.rs` (`OP_SIGS`, `render_guide`, `render_op_sig`, unit test)
- Updated `src/src/main.rs` (`guide`, `op-sig` arms, usage line)
- Created `logs/2026-12-28_stage0-m16-exposer-docs.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/exposer.rs`, `src/src/main.rs`, `logs/2026-12-28_stage0-m16-exposer-docs.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** 55da29d0fa83689c8739fa6bfc3179152fad9035
