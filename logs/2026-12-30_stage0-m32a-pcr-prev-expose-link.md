# Task Log: 2026-12-30_stage0-m32a-pcr-prev-expose-link

- **Task ID:** 2026-12-30_stage0-m32a-pcr-prev-expose-link
- **Date:** 2026-12-30
- **Scope:** stage0-m32a-pcr-prev-expose-link
- **Goal:** Wire import-derived `pcr_prev` and import-aware `qir_sha3` into `expose`, and add optional receipt/WTC attachment verification.

## Changes
- `src/src/runner.rs`: added `compute_import_pcr_prev`, `lower_qexpr_for_expose`, made `detect_workspace_root` public, and DRYed CLI dispatch through `lower_qexpr_for_expose`.
- `src/src/exposer.rs`: added `render_module_manifest_at` / `render_manifest_*_at`, computed real import-aware `qir_sha3` and `pcr_prev` in the module manifest, removed 3 unused legacy wrappers, updated `render_guide`, and added `m32_manifest_computes_pcr_prev_and_qir_sha3_for_example08`.
- `src/src/expose_full.rs`: added `render_expose_with_attachments` verifying the receipt chain, `qir_sha3` module link, and optional `QNL\0WTC` proof; added `m32_expose_with_attachments_checks_receipt_wtc_and_mismatch`.
- `src/src/main.rs`: extended `expose <path> [summary|audit] [--receipt <r>] [--wtc <w>]`.

## Verification
- `cargo test --manifest-path src\\Cargo.toml`: 73/73 passed, 0 warnings, exit 0.
- `cargo build --release --manifest-path src\\Cargo.toml`: ok, 0 warnings, exit 0.
- `expose examples/08_import_module.qnl audit`: `qir_sha3=0x135421a7bc7532da`, `pcr_prev=0x5a554151bb83fe75`.
- Live `run --write-receipt` -> `expose --receipt`: `Receipt check: status=verified records=1 link=matched (qir_sha3=0x135421a7bc7532da)`.

## Push Method
- GitHub MCP `push_files` to `cdqn5249/cdqn` branch `main`.
- Code commit: `f888c82324fc772862e864d4f5f6bff22dfec2e6`.

## Status
- **Status:** DONE
- **Commit:** f888c82324fc772862e864d4f5f6bff22dfec2e6
