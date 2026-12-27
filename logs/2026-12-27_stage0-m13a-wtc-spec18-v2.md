# Task Log: 2026-12-27_stage0-m13a-wtc-spec18-v2

- **Task ID:** 2026-12-27_stage0-m13a-wtc-spec18-v2
- **Date:** 2026-12-27
- **Scope:** stage0-m13a-wtc-spec18-v2
- **Goal:** Sync `src/src/wtc.rs` and `src/src/expose_full.rs` to `Spec 18 v2` (`0x15–0x18` constructive `Qm` rule tags + `0x82 choice_duality` schema ID and `prem_count >= 1` check).

## Build & Test (exact results)
- `cargo test`: `running 43 tests`, `test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s` — **0 warnings**
- `cargo build --release`: `Finished release profile [optimized] target(s) in 3.33s` — **0 warnings**
- `cargo run --release -- wtc-demo`: `OK wtc_demo: bytes=227 steps=3 classical=false claim=0xdef0bc60f1b8c860 class_prop_ok=true class_extract_blocked=true`

## Files Created / Updated
- Updated `src/src/wtc.rs` (`0x15–0x18`, `CHOICE_SCHEMA_*`, `0x82` checks, demo + unit test)
- Updated `src/src/expose_full.rs` (`rule_name` for `0x15–0x18`, updated classical test)
- Created `logs/2026-12-27_stage0-m13a-wtc-spec18-v2.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/wtc.rs`, `src/src/expose_full.rs`, `logs/2026-12-27_stage0-m13a-wtc-spec18-v2.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** 699c72e3127a098a6a9c0ab987eed166a71bbebe
