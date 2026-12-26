# Task Log: 2026-12-26_stage0-m9-modules-lock

- **Task ID:** 2026-12-26_stage0-m9-modules-lock
- **Date:** 2026-12-26
- **Scope:** stage0-m9-modules-lock
- **Goal:** Add Spec 15 v1 hash-pinned module `import` resolver, `cap_grant` attenuation, cycle detection, and `QNL:PKG:1` lockfile validator; clear all M8 `kernel.rs` dead_code warnings.

## Build & Test (exact results)
- `cargo test`: `running 32 tests`, all `ok`, `test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s` — **0 warnings**
- `cargo build --release`: `Finished release profile [optimized] target(s)` — **0 warnings**

## Demo outputs (exact)
- `cargo run --release -- kernel-demo`:
  `OK kernel_demo: wtc_bytes=76 witness=0xce32e63e40e2ef1b reconcile_10ms=true breached=true interval=true exact=true low=true comp_pending=true best_w=P_fast best_why=P_why`
- `cargo run --release -- module-demo`:
  `OK module_demo: alias=$reals eff_caps=0 topo_order=[lib/reals.qnl -> main.qnl] lock_pkgs=1 digest=0xfd19f6c5a3a9b5f1`

## Files Created / Updated
- Created `src/src/module.rs` (UTF-8, no BOM; `parse_import_line`, `verify_import_bytes`, `check_acyclic`, `parse_pkg_lock`, `run_module_demo`, 3 unit tests)
- Updated `src/src/kernel.rs` (exercised `compose_ev`, `select_best_proof`, `BoundClaim::{Lower,Interval,Exact}` in `run_kernel_demo`; added `reconcile_interval_and_exact` test; 0 warnings)
- Updated `src/src/main.rs` (`mod module;`, `module-demo` arm, usage line)
- Created `logs/2026-12-26_stage0-m9-modules-lock.md`
- Updated `logs/index.md`
- `src/target/` and `receipts/` NOT pushed.

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/module.rs`, `src/src/kernel.rs`, `src/src/main.rs`, `logs/index.md`, `logs/2026-12-26_stage0-m9-modules-lock.md`.

## Status
- **Status:** DONE
- **Commit:** ba3feab508d6334182a243ac498abd27de011d88
