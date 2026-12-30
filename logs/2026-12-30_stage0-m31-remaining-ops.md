# Task Log: 2026-12-30_stage0-m31-remaining-ops

- **Task ID:** 2026-12-30_stage0-m31-remaining-ops
- **Date:** 2026-12-30
- **Scope:** stage0-m31-remaining-ops
- **Goal:** Implement the remaining Stage-0 QIR opcodes (`unit_i`, `tensor_mk`, `tensor_contract`, `apply_lemma`) with bounded tensor checks and Spec 20 rule revocation, and document their signatures in `OP_SIGS`.

## Changes
- `src/src/runner.rs`: implemented `OP_UNIT_I` (`0x05`) zero-cost `UnitI`; `OP_TENSOR_MK` (`0x11`) homogeneous bounded tensor with `b_max` trap; `OP_TENSOR_CONTRACT` (`0x13`) checked 1D `Int`/`Scaled2` contraction with `b_max`/`z_max` traps; `OP_APPLY_LEMMA` (`0x21`) pure `$unit_i_left`/`$add_comm_int`/`$mul_one_scaled` witness with Spec 20 `rule_revoked` check; compact `Witness` CLI summary; added `m31_unit_i_tensor_mk_contract_and_apply_lemma`.
- `src/src/exposer.rs`: added `OP_SIGS` entries for `unit_i`, `tensor_mk`, `tensor_contract`, and `apply_lemma`.

## Verification
- `cargo test --manifest-path src\\Cargo.toml`: 71/71 passed, 0 warnings, exit 0.
- `cargo build --release --manifest-path src\\Cargo.toml`: ok, 0 warnings, exit 0.

## Push Method
- GitHub MCP `push_files` to `cdqn5249/cdqn` branch `main`.
- Code commit: `b52e43769f100d020bf688eabe737ff7c92588af`.

## Status
- **Status:** DONE
- **Commit:** b52e43769f100d020bf688eabe737ff7c92588af
