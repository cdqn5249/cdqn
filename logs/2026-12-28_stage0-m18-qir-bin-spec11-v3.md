# Task Log: 2026-12-28_stage0-m18-qir-bin-spec11-v3

- **Task ID:** 2026-12-28_stage0-m18-qir-bin-spec11-v3
- **Date:** 2026-12-28
- **Scope:** stage0-m18-qir-bin-spec11-v3
- **Goal:** Sync `src/src/qir_bin.rs` and `src/src/runner.rs` to `Spec 11 v3` / `16 v2` / `17 v2`, add `Mod<p,k>` prime validation, reject unknown opcodes, recursively validate `OP_LOOP` `sub_region`s, and harden decoding against OOM count bombs (`checked_count`) and deep nesting (`MAX_REGION_DEPTH = 32`).

## Build & Test (exact results)
- `cargo test`: `running 57 tests`, `test result: ok. 57 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s` — **0 warnings**
- `cargo build --release`: `Finished release profile [optimized] target(s) in 4.33s` — **0 warnings**
- `cargo run --release -- qir-demo`: `OK qir_demo: bytes=651 roundtrip=true validated_nodes=5`
- Compile fix within 2 retries: split each `checked_count(reader.read()?)` into separate read/count statements to resolve Rust E0502 mutable/immutable borrow conflicts (8 sites), preserving all checks verbatim.

## Files Created / Updated
- Updated `src/src/qir_bin.rs` (canonical type/opcode constants, `checked_count`, `MAX_REGION_DEPTH`, `is_valid_opcode`, `encode_node`/`decode_node`/`validate_nodes`, `Mod<p,k>` validation, 2 new tests)
- Updated `src/src/runner.rs` (reused `crate::qir_bin` constants, `Mod<` -> `TY_MOD_PK`)
- Created `logs/2026-12-28_stage0-m18-qir-bin-spec11-v3.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/qir_bin.rs`, `src/src/runner.rs`, `logs/2026-12-28_stage0-m18-qir-bin-spec11-v3.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** d7b41df84eefc8386742653867c5f27f2e26b6ff
