# Task Log: 2026-12-30_stage0-m29a-io-match

- **Task ID:** 2026-12-30_stage0-m29a-io-match
- **Date:** 2026-12-30
- **Scope:** stage0-m29a-io-match
- **Goal:** Harden host I/O path confinement and read bounds, and extend `OP_MATCH` to `Variant` `Ok`/`Err` tags for `io_read`.

## Changes
- `src/src/runner.rs` (`+170/-6`):
  - `resolve_confined_path`: canonical root containment and per-component symlink rejection (`io symlink denied`), preserving traversal/absolute-path denial.
  - `OP_IO_READ`: `MAX_IO_READ_BYTES = 4096` with TOCTOU-safe metadata check plus bounded read via `Read::take(limit + 1)`; oversize returns `Err(2)`, I/O error returns `Err(1)`.
  - `OP_MATCH`: `Ok`/`Err` `Variant` tags `10`/`11` mapped to payload types `TY_BYTES`/`TY_UINT`.
  - Match-arm lowering now allows `bytes_slice`.
  - Added unit test `m29a_variant_match_io_read_cap_and_symlink`.

## Verification
- `cargo test --manifest-path src\Cargo.toml`: 65/65 passed, 0 warnings, exit 0.
- `cargo run --release --manifest-path src\Cargo.toml -- run examples\06_bytes_host_io.qnl 0 4`: ok (`qir_bytes=1209 qir_sha3=0xb636a9d72c5c446e validated_nodes=11 caps_checked=11 nodes_executed=11 steps_spent=1 lower_us=698 validate_us=20 exec_us=7180 outcome=Val io_bytes=9`, exit 0).

## Caveat
- Unprivileged Windows symlink creation may be denied by the OS; the symlink branch executes when the OS allows it.

## Push Method
- GitHub MCP `push_files` to `cdqn5249/cdqn` branch `main`.
- Code commit: `259286060e9c30a90c220d4b42593997c6acade3`.

## Status
- **Status:** DONE
- **Commit:** 259286060e9c30a90c220d4b42593997c6acade3
