# Task Log: 2026-12-26_stage0-m10a-qir-bin

- **Task ID:** 2026-12-26_stage0-m10a-qir-bin
- **Date:** 2026-12-26
- **Scope:** stage0-m10a-qir-bin
- **Goal:** Add Spec 16 v1 `QNL\0QIR` binary payload codec and Spec 17 v1 static opcode/cap/mode/DAG-order/linear-token validator.

## Build & Test (exact results)
- `cargo test`: `running 35 tests`, all `ok`, `test result: ok. 35 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s` — **0 warnings**
- `cargo build --release`: `Finished release profile [optimized] target(s)` — **0 warnings**
- Single compile fix (retry 1): removed `Clone` derives from `qir_bin.rs` structs/enums because `main.rs::LoadError` is not `Clone`. No edits to restricted files.

## `qir-demo` output (exact)
- `OK qir_demo: bytes=651 roundtrip=true validated_nodes=5`

## Files Created / Updated
- Created `src/src/qir_bin.rs` (UTF-8, no BOM; Spec 16 pool/node codec, Spec 17 cap/mode/MCU-ban/DAG-order/linear token validator, 3 unit tests)
- Updated `src/src/main.rs` (`mod qir_bin;`, `qir-demo` arm, usage line)
- Created `logs/2026-12-26_stage0-m10a-qir-bin.md`
- Updated `logs/index.md`
- `src/target/` and `receipts/` NOT pushed.

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/qir_bin.rs`, `src/src/main.rs`, `logs/index.md`, `logs/2026-12-26_stage0-m10a-qir-bin.md`.

## Status
- **Status:** DONE
- **Commit:** a8f02790bb6cd63015c2d0579804fa7b375670fb
