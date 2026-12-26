# Task Log: 2026-12-26_stage0-m7-updep-cache

- **Task ID:** 2026-12-26_stage0-m7-updep-cache
- **Date:** 2026-12-26
- **Scope:** stage0-m7-updep-cache
- **Goal:** Add length-prefixed opaque `Up_dep` content-addressed cache over `QNL\0QIR` 19-byte framing with `alg_id` allowlist and opcode revocation checks (Spec 06 v2 / 10 v2 / 11 v2).

## `cargo test` (exact output)
- `running 24 tests`
  - New cache tests: `cache::tests::length_prefix_prevents_concat_collision ... ok`, `cache::tests::up_dep_dialect_kernel_and_profile_invalidate ... ok`, `cache::tests::store_load_and_opcode_revocation ... ok`
  - Plus 21 prior M1–M6 tests, all `ok`.
- `test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s`
- Warnings: 0 (`DEFAULT_ALG_ALLOWLIST` now `pub const`, reused by `cache.rs`).

## `cargo run --release -- cache-demo` (exact output)
- `OK cache_demo: key=0x666762986321e616 hit_on_why_edit=true miss_on_op_edit=true revoked_rejected=true`
- Demo uses system temp dir (`cdqn_cache_demo_m7`) and cleans up; no `.qnl.ir` in repo.

## Files Created / Updated
- Created `src/src/cache.rs` (UTF-8, no BOM; canonical length-prefixed `compute_cache_key`, `decl_digest_from_src` via per-Qn cards, `QirCache::store/load` with 19B header + revocation check, 3 unit tests)
- Updated `src/src/main.rs` (`mod cache;`, `pub const DEFAULT_ALG_ALLOWLIST`, `cache-demo` arm, usage line)
- Created `logs/2026-12-26_stage0-m7-updep-cache.md`
- Updated `logs/index.md`
- `src/target/`, `receipts/`, and all `.qnl.ir` files NOT pushed.

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/cache.rs`, `src/src/main.rs`, `logs/index.md`, `logs/2026-12-26_stage0-m7-updep-cache.md`.

## Status
- **Status:** DONE
- **Commit:** f636616d7adca3b108c84556c6b5770f998ceeac
