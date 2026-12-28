# Task Log: 2026-12-28_stage0-m19-spec20-enforcement

- **Task ID:** 2026-12-28_stage0-m19-spec20-enforcement
- **Date:** 2026-12-28
- **Scope:** stage0-m19-spec20-enforcement
- **Goal:** Enforce `Spec 20 v1` policy checks inside `src/src/runner.rs` (`rule_revoked` on `rewrite`, `cap=share` on both node and `fn` cards with `$tpl` lookup, and `fn` `fuel=(steps,...)` debit on `match`/`loop`).

## Build & Test (exact results)
- `cargo test`: `running 58 tests`, `test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s` — **0 warnings**
- `cargo build --release`: `Finished release profile [optimized] target(s) in 7.10s` — **0 warnings**
- `cargo run --release -- qm-demo`: `OK qm_demo: ex02=[Variant { tag: "Exact", payload: Bool(true) }, Fuel(4)] ex03=[Scaled(Scaled2 { k: 10, z: 4 }), Fuel(6)] ex04=[ModPk { p: 7, k: 2, r: 10 }, Int(-5), Fuel(8)]`

## Files Created / Updated
- Updated `src/src/runner.rs` (`RevokedRule`, `CapDenied`, `ExecCtx`, card helpers, `exec_qnl_structured_with_policy`, regression test)
- Created `logs/2026-12-28_stage0-m19-spec20-enforcement.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/runner.rs`, `logs/2026-12-28_stage0-m19-spec20-enforcement.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** f4a76486a114401b4942ed5538f25583aa03c441
