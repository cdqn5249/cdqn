# Task Log: 2027-01-01_stage0-m33-security-linearity

- **Task ID:** 2027-01-01_stage0-m33-security-linearity
- **Date:** 2027-01-01
- **Scope:** stage0-m33-security-linearity
- **Summary:** Enforced A8 import capability attenuation directly on lowered `QirModule` records, made `extract_module_caps` string/whitespace aware, added transitive lockfile verification, preserved imported leaf `up_dep_bytes`, rejected linear-token capture in `OP_LOOP`, blocked `OP_PROJ`/whole-tuple aliasing, propagated revoked opcodes into loop/match subregions, and required UTF-8 function names.
- **Files:** `src/src/module.rs`, `src/src/qir_bin.rs`, `src/src/runner.rs`, `src/src/exposer.rs`, `src/src/expose_full.rs`, `logs/`
- **Verification:** `cargo test` 76/76 passed; `cargo build --release` finished with 0 warnings; 3 M33 regression tests added.
- **Fixture delta:** `ex08` updated `qir_sha3=0xb091e4d8be85fce6` after fixing leaf `up_dep_bytes` overwrite; `pcr_prev=0x5a554151bb83fe75` unchanged.
- **Commit:** 2ae8b05fde5781b91e0809f321ac0ca8c6911752
- **Status:** DONE
