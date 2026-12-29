# Task Log: 2026-12-29_stage0-m24-qir-loop-ex03

- **Task ID:** 2026-12-29_stage0-m24-qir-loop-ex03
- **Date:** 2026-12-29
- **Scope:** stage0-m24-qir-loop-ex03
- **Goal:** Migrate `examples/03_tensor_share_loop.qnl` onto the single monitored `Qexpr -> QNL\0QIR -> validate_module -> exec_qir_module_traced` pipeline (`OP_LOOP` `sub_region`, `OP_TENSOR_IDX`, `OP_REWRITE`, `OP_SHARE`, `CAP_SHARE` card lowering, per-slot `OP_PROJ` linear checking).

## Prior BLOCKED Attempts (resolved by this resume)

### Attempt 1 — compile error E0425

Step 2 command 1 (`cargo build --release` inside `C:\cdqn\src`) returned:

```
   Compiling qnlangc-stage0 v0.1.0 (C:\cdqn\src)
error[E0425]: cannot find value `fn_cap_mask` in this scope
   --> src\runner.rs:319:23
    |
319 |             cap_mask: fn_cap_mask,
    |                       ^^^^^^^^^^^ not found in this scope

For more information about this error, try `rustc --explain E0425`.
error: could not compile `qnlangc-stage0` (bin "qnlangc-stage0") due to 1 previous error
EXIT=101
```

Resolved by the specified 1-line move of `let fn_cap_mask = cap_mask_from_card(extract_card_str(&header), &tpl_caps);` to directly before `for p in split_top_level(params_str, ',') {`.

### Attempt 2 — test failure and unexpected warning

After the 1-line move, command 1 passed (`Finished release profile`, `EXIT=0`) and command 2 (`cargo test --quiet`) returned:

```
warning: function `run_qnl_file_monitored` is never used
    --> src\runner.rs:1505:8
     |
1505 | pub fn run_qnl_file_monitored(path: &str, raw_args: &[i64]) -> (String, bool) {
     |        ^^^^^^^^^^^^^^^^^^^^^^
     |
     = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default


running 58 tests
..................................... 37/58
runner::tests::lowers_and_runs_exact_real_refine_pipeline --- FAILED
....................
failures:

---- runner::tests::lowers_and_runs_exact_real_refine_pipeline stdout ----

thread 'runner::tests::lowers_and_runs_exact_real_refine_pipeline' (15708) panicked at src\runner.rs:2292:9:
assertion `left == right` failed
  left: Ok(9)
 right: Err(LinearTokenReused(2))
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    runner::tests::lowers_and_runs_exact_real_refine_pipeline

test result: FAILED. 57 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

error: test failed, to rerun pass `--bin qnlangc-stage0`
EXIT=101
```

Resolved by the two specified cleanup edits: deleting the unused `#[cfg(test)] pub fn run_qnl_file_monitored(...)` block and updating the assertion in `lowers_and_runs_exact_real_refine_pipeline` from `Err(QirBinError::LinearTokenReused(2))` to `Ok(9)`.

## Resume Run — Raw Workflow Outputs (verbatim, unfiltered)

All commands run from `C:\cdqn\src` in PowerShell.

### 1. `cargo build --release`
```
   Compiling qnlangc-stage0 v0.1.0 (C:\cdqn\src)
    Finished `release` profile [optimized] target(s) in 5.91s
EXIT=0
```

### 2. `cargo test --quiet`
```
running 58 tests
..........................................................
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.40s

EXIT=0
```

### 3. `target/release/qnlangc-stage0 run ../examples/03_tensor_share_loop.qnl "1,2,3,4" 10`
```
OK run: qir_bytes=1925 qir_sha3=0xa8ccaa06f50fe143 validated_nodes=20 caps_checked=20 nodes_executed=53 steps_spent=4 lower_us=655 validate_us=21 exec_us=44 outcome=Val reject_code=none out=[Scaled(Scaled2 { k: 10, z: 4 }), Fuel(6)]
EXIT=0
```

### 4. `target/release/qnlangc-stage0 run ../examples/03_tensor_share_loop.qnl "1,2,3,4" 2`
```
ERR run: qir_bytes=1925 qir_sha3=0xa8ccaa06f50fe143 validated_nodes=20 caps_checked=20 nodes_executed=37 steps_spent=0 lower_us=624 validate_us=25 exec_us=43 outcome=Trap reject_code=Exhausted(steps)
EXIT=1
```

### 5. `target/release/qnlangc-stage0 run ../examples/01_div_qr_exact_int.qnl 6 2 10`
```
OK run: qir_bytes=1049 qir_sha3=0x79112cf9dff5a37b validated_nodes=10 caps_checked=10 nodes_executed=10 steps_spent=4 lower_us=589 validate_us=17 exec_us=17 outcome=Val reject_code=none out=[Bool(true), Fuel(6)]
EXIT=0
```

### 6. `target/release/qnlangc-stage0 run ../examples/04_mod_pk_hensel.qnl 3 -5 10`
```
OK run: qir_bytes=1174 qir_sha3=0xbdde96783cc4124d validated_nodes=11 caps_checked=11 nodes_executed=11 steps_spent=2 lower_us=578 validate_us=29 exec_us=46 outcome=Val reject_code=none out=[ModPk { p: 7, k: 2, r: 10 }, Int(-5), Fuel(8)]
EXIT=0
```

Command 4 produced the expected trap `Exhausted(steps)` with `EXIT=1`.

## Diff verification vs `origin/main` (`0475ba07ef292dc10e862256d50e24a9e518a024`)

`git -c core.autocrlf=false diff --ignore-cr-at-eol --numstat origin/main -- src/src/qir_bin.rs src/src/runner.rs src/src/main.rs` (EXIT=0):

```
1	11	src/src/main.rs
54	13	src/src/qir_bin.rs
496	87	src/src/runner.rs
```

Only the three expected code files differ from `origin/main`. Local `git status --short` for the task files showed only those three modified code files plus `logs/index.md` modified and `logs/2026-12-29_stage0-m24-qir-loop-ex03.md` untracked.

## Files Created / Updated
- Updated `src/src/qir_bin.rs` (loop sub_region encode/decode helpers, per-slot `OP_PROJ` linear validation)
- Updated `src/src/runner.rs` (loop/tensor/rewrite/share lowering, `exec_nodes_traced`, `run_qnl_file_monitored_cli`, test update)
- Updated `src/src/main.rs` (`run` delegates to `run_qnl_file_monitored_cli`)
- Created `logs/2026-12-29_stage0-m24-qir-loop-ex03.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/qir_bin.rs`, `src/src/runner.rs`, `src/src/main.rs`, `logs/2026-12-29_stage0-m24-qir-loop-ex03.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** 35d419e5e53f2d4e4e58d640f199f7585f05cb56
