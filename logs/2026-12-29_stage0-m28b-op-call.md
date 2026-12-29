# Task Log: 2026-12-29_stage0-m28b-op-call

- **Task ID:** 2026-12-29_stage0-m28b-op-call
- **Date:** 2026-12-29
- **Scope:** stage0-m28b-op-call
- **Goal:** Add multi-function `OP_CALL` (`0x0E`) lowering, duplicate-fn/arity/`A8` capability checks in `qir_bin.rs`, call-depth-bounded execution (`MAX_CALL_DEPTH = 32`) in `runner.rs`, and `examples/07_multi_fn_call.qnl`.

## Raw Workflow Outputs (verbatim, unfiltered)

All commands run from `C:\cdqn\src` in PowerShell.

### 1. `cargo build --release`
```
cargo :    Compiling qnlangc-stage0 v0.1.0 (C:\cdqn\src)
At line:1 char:1
+ cargo build --release 2>&1; "EXIT=$LASTEXITCODE"
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (   Compiling qn...0 (C:\cdqn\src):String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
    Finished `release` profile [optimized] target(s) in 6.34s
EXIT=0
```

### 2. `cargo test --quiet`
```

running 64 tests
................................................................
test result: ok. 64 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s

EXIT=0
```

### 3. `target/release/qnlangc-stage0 check ../examples/07_multi_fn_call.qnl`
```
OK file=../examples/07_multi_fn_call.qnl templates=1 imports=0 fns=2 bindings=8 why_notes=1
EXIT=0
```

### 4. `target/release/qnlangc-stage0 run ../examples/07_multi_fn_call.qnl 3 10`
```
OK run: qir_bytes=1646 qir_sha3=0xfc8a8bc9e38df184 validated_nodes=16 caps_checked=16 nodes_executed=23 steps_spent=2 lower_us=380 validate_us=19 exec_us=38 outcome=Val reject_code=none out=[Int(101), Fuel(8)]
EXIT=0
```

### 5. `target/release/qnlangc-stage0 run ../examples/07_multi_fn_call.qnl 3 1` (expected EXIT=1)
```
target/release/qnlangc-stage0 : ERR run: qir_bytes=1646 qir_sha3=0xfc8a8bc9e38df184 validated_nodes=16 caps_checked=16 
nodes_executed=19 steps_spent=0 lower_us=382 validate_us=17 exec_us=24 outcome=Trap reject_code=Exhausted(steps)
At line:1 char:1
+ target/release/qnlangc-stage0 run ../examples/07_multi_fn_call.qnl 3  ...
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (ERR run: qir_by...xhausted(steps):String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
EXIT=1
```

### 6. `target/release/qnlangc-stage0 run ../examples/01_div_qr_exact_int.qnl 6 2 10` (regression)
```
OK run: qir_bytes=1049 qir_sha3=0x79112cf9dff5a37b validated_nodes=10 caps_checked=10 nodes_executed=10 steps_spent=4 lower_us=365 validate_us=9 exec_us=32 outcome=Val reject_code=none out=[Bool(true), Fuel(6)]
EXIT=0
```

## Diff vs `origin/main`

`git -c core.autocrlf=false diff --ignore-cr-at-eol --numstat origin/main -- examples/ src/src/qexpr.rs src/src/qir_bin.rs src/src/runner.rs` (EXIT=0):
```
1	0	examples/README.md
1	0	src/src/qexpr.rs
41	0	src/src/qir_bin.rs
673	513	src/src/runner.rs
```

New file (intended): `examples/07_multi_fn_call.qnl`.

## Files Created / Updated
- Created `examples/07_multi_fn_call.qnl`
- Updated `examples/README.md`
- Updated `src/src/qexpr.rs` (`examples_v4_pass` list)
- Updated `src/src/qir_bin.rs` (`OP_CALL` validation + duplicate-fn check)
- Updated `src/src/runner.rs` (multi-fn lowering, `OP_CALL`, `entry_fn`, `MAX_CALL_DEPTH`, unit test)
- Created `logs/2026-12-29_stage0-m28b-op-call.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `examples/07_multi_fn_call.qnl`, `examples/README.md`, `src/src/qexpr.rs`, `src/src/qir_bin.rs`, `src/src/runner.rs`, `logs/2026-12-29_stage0-m28b-op-call.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** 41bfadaf26d2de6699a70c1fe4a5fe5476c57889
