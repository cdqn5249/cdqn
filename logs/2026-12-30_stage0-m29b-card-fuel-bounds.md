# Task Log: 2026-12-30_stage0-m29b-card-fuel-bounds

- **Task ID:** 2026-12-30_stage0-m29b-card-fuel-bounds
- **Date:** 2026-12-30
- **Scope:** stage0-m29b-card-fuel-bounds
- **Goal:** Wire per-card `b_max`/`z_max` from `fuel=(...)` through lowering and runtime enforcement, and update the stale example-06 `qir_sha3` pin.

## Changes
- `src/src/runner.rs`:
  - Parsed 6-tuple `fuel=(steps,W,T,H,b_max,z_max)` from templates and cards into `FnRec.fuel` and `NodeRec.fuel` across straight-line, loop, and match lowering.
  - Added `node_scaled_bounds`, `parse_fuel_tuple`, and `fuel_from_card`.
  - Replaced hardcoded `(24,64)` in `Scaled2` `add_chk`/`mul_chk` and `0..=24` in `OP_REFINE`/`eval_exact_enclosure`.
  - Tightened `OP_IO_READ` with `n.fuel[4].min(4096)`.
  - Added `m29b_per_card_b_max_and_z_max`.
- `src/src/exposer.rs`:
  - Updated `ex06` `qir_sha3` pin `0xb636a9d72c5c446e` -> `0xad8e4535448ac355`.

## Updated `qir_sha3` Telemetry (release)
- `ex01=0x79112cf9dff5a37b` (unchanged, `1049B`)
- `ex02=0xc59fd2d9716598c4` (`3913B`)
- `ex03=0xb8862a9a4e2959ee` (`1925B`)
- `ex04=0x55b22f960f47b13c` (`1174B`)
- `ex05=0x1b09bda16a0a65bd` (`2472B`)
- `ex06=0xad8e4535448ac355` (`1209B`)
- `ex07=0xd45a04a14bd86904` (`1646B`)

## Verification
- `cargo test --manifest-path src\Cargo.toml`: 66/66 passed, 0 warnings, exit 0.

## Push Method
- GitHub MCP `push_files` to `cdqn5249/cdqn` branch `main`.
- Code commit: `859b9a84b6e1a9556a7712eae0455a9b2af69bb4`.

## Status
- **Status:** DONE
- **Commit:** 859b9a84b6e1a9556a7712eae0455a9b2af69bb4
