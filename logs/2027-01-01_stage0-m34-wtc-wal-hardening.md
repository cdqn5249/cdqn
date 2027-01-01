# Task Log: 2027-01-01_stage0-m34-wtc-wal-hardening

- **Task ID:** 2027-01-01_stage0-m34-wtc-wal-hardening
- **Date:** 2027-01-01
- **Scope:** stage0-m34-wtc-wal-hardening
- **Summary:** Added `Reader::checked_count` guards in `wtc.rs` to reject OOM count bombs before `Vec::with_capacity`; hardened `wal.rs` with newline-injection rejection, duplicate-field rejection, budget/non-monotonic commit checks, directory fsync, safe newest-root selection, and hash-bound record loading to block MAC-valid rollback/substitution.
- **Files:** `src/src/wtc.rs`, `src/src/wal.rs`, `logs/`
- **Verification:** `cargo test` 78/78 passed; `cargo build --release` finished with 0 warnings; 2 M34 regression tests added.
- **Commit:** 111cf4d2de600f1480abac0d2c733ac8bd0efcb0
- **Status:** DONE
