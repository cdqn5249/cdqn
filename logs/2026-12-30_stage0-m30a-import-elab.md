# Task Log: 2026-12-30_stage0-m30a-import-elab

- **Task ID:** 2026-12-30_stage0-m30a-import-elab
- **Date:** 2026-12-30
- **Scope:** stage0-m30a-import-elab
- **Goal:** Implement Spec 15 cross-module `import` elaboration with export visibility, capability attenuation, cycle detection, and `up_dep` chaining.

## Changes
- `src/src/runner.rs` (`+349/-2`):
  - Added `lower_qexpr_to_qir_with_imports`, `elaborate_qexpr_module`, `remap_imported_nodes`, and `collect_node_call_targets`.
  - Guarded `lower_qexpr_to_qir` against ambient imports.
  - Enforced Spec 15 relative/symlink path confinement, `sha3-256` digest verification, `cap_grant ? profile_caps` (`A8`), acyclic DAG check (`check_acyclic`), `export fn` visibility (`$alias.fn` only), and `up_dep_bytes` SHA3-256 chaining.
  - Wired CLI `run` dispatch to import-aware lowering.
  - Added `m30a_import_elaboration_cap_attenuation_cycle_and_visibility`.

## Verification
- `cargo test --manifest-path src\\Cargo.toml`: 68/68 passed, 0 warnings, exit 0.

## Push Method
- GitHub MCP `push_files` to `cdqn5249/cdqn` branch `main`.
- Code commit: `25a7f81930478b3dcb1426dc2e5ef1e8ffd89406`.

## Status
- **Status:** DONE
- **Commit:** 25a7f81930478b3dcb1426dc2e5ef1e8ffd89406
