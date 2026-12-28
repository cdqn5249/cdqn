# Task Log: 2026-12-28_stage0-m21-qir-telemetry

- **Task ID:** 2026-12-28_stage0-m21-qir-telemetry
- **Date:** 2026-12-28
- **Scope:** stage0-m21-qir-telemetry
- **Goal:** Add built-in trap-safe workflow telemetry (`qir_bytes`, `qir_sha3`, `validated_nodes`, `caps_checked`, `nodes_executed`, `steps_spent`, `lower_us`, `validate_us`, `exec_us`, `outcome`, `reject_code`) to the single `Qexpr -> QNL\0QIR -> validate_module -> exec_qir_module` `run` command.

## Raw Workflow Outputs (verbatim, unfiltered)

### 1. `cargo build --release` (initial, with warnings)
```
   Compiling qnlangc-stage0 v0.1.0 (C:\cdqn\src)
warning: variant `Bin` is never constructed
  --> src\runner.rs:44:5
   |
42 | pub enum RunError {
   |          -------- variant in this enum
43 |     Parse(String),
44 |     Bin(QirBinError),
   |     ^^^
   |
   = note: `RunError` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: function `exec_qir_module` is never used
   --> src\runner.rs:762:8
    |
762 | pub fn exec_qir_module(m: &QirModule, inputs: &[RuntimeVal]) -> Result<Vec<RuntimeVal>, RunError> {
    |        ^^^^^^^^^^^^^^^

warning: `qnlangc-stage0` (bin "qnlangc-stage0") generated 2 warnings
    Finished `release` profile [optimized] target(s) in 4.65s
EXIT=0
```

### 1b. Intermediate build error and final `cargo build --release`
```
error[E0631]: type mismatch in function arguments
   --> src\runner.rs:895:60
    |
 44 |     Bin(QirBinError),
    |     --- found signature defined here
...
895 |         let _ = exec_qir_module(&decoded, &inputs).map_err(RunError::Bin);
    |                                                    ------- ^^^^^^^^^^^^^ expected due to this
    |                                                    |
    |                                                    required by a bound introduced by this call
    |                                                    |
    |                                                    required by a bound in `Result::<T, E>::map_err`
   --> /rustc/0ef1bc386059596dada8fb65b50425aab2ea637a/library/core\src\result.rs:961:4
    |
help: consider wrapping the function in a closure
    |
895 |         let _ = exec_qir_module(&decoded, &inputs).map_err(|arg0: RunError| RunError::Bin(/* QirBinError */));
    |                                                            ++++++++++++++++              +++++++++++++++++++     +++++++++++++++++++

error: could not compile `qnlangc-stage0` (bin "qnlangc-stage0") due to 1 previous error
EXIT=101
```
```
   Compiling qnlangc-stage0 v0.1.0 (C:\cdqn\src)
    Finished `release` profile [optimized] target(s) in 4.43s
EXIT=0
```

### 2. `cargo test --quiet`
```
running 58 tests
..........................................................
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

EXIT=0
```

### 3. `target/release/qnlangc-stage0 run ../examples/01_div_qr_exact_int.qnl 6 2 10`
```
OK run: qir_bytes=1049 qir_sha3=0x79112cf9dff5a37b validated_nodes=10 caps_checked=10 nodes_executed=10 steps_spent=4 lower_us=394 validate_us=16 exec_us=26 outcome=Val reject_code=none out=[Bool(true), Fuel(6)]
EXIT=0
```

### 4. `target/release/qnlangc-stage0 run ../examples/01_div_qr_exact_int.qnl 7 0 10`
```
ERR run: qir_bytes=1049 qir_sha3=0x79112cf9dff5a37b validated_nodes=10 caps_checked=10 nodes_executed=5 steps_spent=0 lower_us=304 validate_us=10 exec_us=8 outcome=Trap reject_code=TrapDivByZero
EXIT=1
```

### 5. `target/release/qnlangc-stage0 run ../examples/01_div_qr_exact_int.qnl 6 2 3`
```
ERR run: qir_bytes=1049 qir_sha3=0x79112cf9dff5a37b validated_nodes=10 caps_checked=10 nodes_executed=9 steps_spent=0 lower_us=405 validate_us=15 exec_us=13 outcome=Trap reject_code=Exhausted(steps)
EXIT=1
```

### 6. `target/release/qnlangc-stage0 run ../examples/01_div_qr_exact_int.qnl 6 2`
```
ERR run: qir_bytes=1049 qir_sha3=0x79112cf9dff5a37b validated_nodes=10 caps_checked=10 nodes_executed=0 steps_spent=0 lower_us=329 validate_us=10 exec_us=0 outcome=Reject reject_code=ArityMismatch(3!=2)
EXIT=1
```

### 7. `target/release/qnlangc-stage0 run ../examples/01_div_qr_exact_int.qnl -9223372036854775808 -1 10`
```
ERR run: qir_bytes=1049 qir_sha3=0x79112cf9dff5a37b validated_nodes=10 caps_checked=10 nodes_executed=5 steps_spent=0 lower_us=323 validate_us=10 exec_us=9 outcome=Trap reject_code=TrapOverflow
EXIT=1
```

## Files Created / Updated
- Updated `src/src/runner.rs` (`exec_qir_module_traced`, `format_reject_code`, `run_qnl_file_monitored`)
- Updated `src/src/main.rs` (`run` arm calls `run_qnl_file_monitored`)
- Created `logs/2026-12-28_stage0-m21-qir-telemetry.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/runner.rs`, `src/src/main.rs`, `logs/2026-12-28_stage0-m21-qir-telemetry.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** 04d98310ac71ac4210b908a48499374c59d25352
