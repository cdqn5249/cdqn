# Task Log: 2026-12-30_stage0-m30b-pkg-lock-ex08

- **Task ID:** 2026-12-30_stage0-m30b-pkg-lock-ex08
- **Date:** 2026-12-30
- **Scope:** stage0-m30b-pkg-lock-ex08
- **Goal:** Tighten `QNL:PKG:1` lockfile validation, bind imports to lock entries at runtime, add the `examples/08` import fixture, and cover it with module/runner tests.

## Changes
- `src/src/module.rs`: strict lockfile header, exact semver, `sha3-256` alg/digest checks, relative `source` validation, and `verify_imports_against_lock`; added `m30b_lockfile_strict_semver_digest_and_import_binding`.
- `src/src/runner.rs`: added `lower_qexpr_to_qir_with_imports_and_lock`, wired CLI lockfile discovery/verification in `run_qnl_file_monitored_cli`, marked test-only `lower_qexpr_to_qir_with_imports` `#[cfg(test)]`, and added `m30b_example08_and_lockfile_binding_via_runner`.
- `src/src/qexpr.rs`: included `08_import_module.qnl` and `lib/math_helpers.qnl` in `examples_v4_pass`.
- `examples/lib/math_helpers.qnl` (new): Spec 15 imported module with private `$bias` and `export fn $affine_step`.
- `examples/08_import_module.qnl` (new): hash-pinned import fixture (`digest=0xbdd651492f3fb064363b0fd75ed1683bd60ded157577ec7bc8ec01818e97f7b0`).
- `examples/pkg.qnl.lock` (new): `QNL:PKG:1` exact lock binding for `examples/lib/math_helpers.qnl`.
- `examples/README.md`: documented `08_import_module.qnl`.

## Verification
- `cargo test --manifest-path src\\Cargo.toml`: 70/70 passed, 0 warnings, exit 0.
- `cargo run --release --manifest-path src\\Cargo.toml -- run examples\\08_import_module.qnl 3 10`: `qir_bytes=1631 qir_sha3=0x135421a7bc7532da validated_nodes=13 caps_checked=13 nodes_executed=13 steps_spent=1 ... out=[Int(18), Fuel(9)]`, 0 warnings, exit 0.

## Push Method
- GitHub MCP `push_files` to `cdqn5249/cdqn` branch `main`.
- Code commit: `1b4e37d81291eebda8c3895fc288afeb89bdc064`.

## Status
- **Status:** DONE
- **Commit:** 1b4e37d81291eebda8c3895fc288afeb89bdc064
