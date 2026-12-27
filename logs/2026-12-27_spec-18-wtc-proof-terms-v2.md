# Task Log: 2026-12-27_spec-18-wtc-proof-terms-v2

- **Task ID:** 2026-12-27_spec-18-wtc-proof-terms-v2
- **Date:** 2026-12-27
- **Scope:** spec-18-wtc-proof-terms-v2
- **Goal:** Create `spec/18_wtc_proof_terms.v2.md` activating reserved constructive `Qm` tags `0x15–0x18` (`Spec 19`) and specifying `0x82 choice_duality` kernel schema checks; archive `v1` strictly in `spec/00_index.v2.md`.

## Files Created / Updated
- Created `spec/18_wtc_proof_terms.v2.md` (UTF-8, no BOM, LF; `spec/18_wtc_proof_terms.v1.md` left untouched)
- Updated `spec/00_index.v2.md` (row 18 updated to `v2`, `v1` moved to Archived Versions)
- Created `logs/2026-12-27_spec-18-wtc-proof-terms-v2.md`
- Updated `logs/index.md`

## Notes
- Follow-up Stage-0 Rust task (not in scope here): update `src/src/wtc.rs` to accept `0x15–0x18` and enforce `0x82` `aux_bytes` schema ID + `prem_count ≥ 1`.

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `spec/18_wtc_proof_terms.v2.md`, `spec/00_index.v2.md`, `logs/2026-12-27_spec-18-wtc-proof-terms-v2.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** 3d0dcfd00002a78cd91bd3ccc9baf43e78f58960
