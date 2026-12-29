# Task Log: 2026-12-29_stage0-m26-retire-dual-path

- **Task ID:** 2026-12-29_stage0-m26-retire-dual-path
- **Date:** 2026-12-29
- **Scope:** stage0-m26-retire-dual-path
- **Goal:** Permanently retire the dual-path text interpreter (`exec_qnl_structured*`, `eval_block`, `eval_simple_op`, `ExecCtx`) in `src/src/runner.rs`; route `run_qm_demo` and all tests onto the single `lower_qexpr_to_qir -> encode/decode_module_qir -> validate_module -> exec_qir_module_traced` pipeline.

## Raw Workflow Outputs (verbatim, unfiltered)

All commands run from `C:\cdqn\src` in PowerShell.

### 1. `cargo build --release`
```
   Compiling qnlangc-stage0 v0.1.0 (C:\cdqn\src)
    Finished `release` profile [optimized] target(s) in 5.13s
EXIT=0
```

### 2. `cargo test --quiet`
```
running 58 tests
..........................................................
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

EXIT=0
```

### 3. `target/release/qnlangc-stage0 qm-demo`
```
OK qm_demo: ex02=[Variant { tag: "Exact", payload: Bool(true) }, Fuel(4)] ex03=[Scaled(Scaled2 { k: 10, z: 4 }), Fuel(6)] ex04=[ModPk { p: 7, k: 2, r: 10 }, Int(-5), Fuel(8)]
EXIT=0
```

### 4. `target/release/qnlangc-stage0 run ../examples/01_div_qr_exact_int.qnl 6 2 10`
```
OK run: qir_bytes=1049 qir_sha3=0x79112cf9dff5a37b validated_nodes=10 caps_checked=10 nodes_executed=10 steps_spent=4 lower_us=516 validate_us=19 exec_us=29 outcome=Val reject_code=none out=[Bool(true), Fuel(6)]
EXIT=0
```

### 5. `target/release/qnlangc-stage0 run ../examples/02_exact_real_refine_e.qnl 5`
```
OK run: qir_bytes=3913 qir_sha3=0xa788400308628aa1 validated_nodes=45 caps_checked=45 nodes_executed=25 steps_spent=1 lower_us=629 validate_us=51 exec_us=55 outcome=Val reject_code=none out=[Variant { tag: "Exact", payload: Bool(true) }, Fuel(4)]
EXIT=0
```

### 6. `target/release/qnlangc-stage0 run ../examples/03_tensor_share_loop.qnl "1,2,3,4" 10`
```
OK run: qir_bytes=1925 qir_sha3=0xa8ccaa06f50fe143 validated_nodes=20 caps_checked=20 nodes_executed=53 steps_spent=4 lower_us=591 validate_us=29 exec_us=74 outcome=Val reject_code=none out=[Scaled(Scaled2 { k: 10, z: 4 }), Fuel(6)]
EXIT=0
```

### 7. `target/release/qnlangc-stage0 run ../examples/04_mod_pk_hensel.qnl 3 -5 10`
```
OK run: qir_bytes=1174 qir_sha3=0xbdde96783cc4124d validated_nodes=11 caps_checked=11 nodes_executed=11 steps_spent=2 lower_us=516 validate_us=26 exec_us=34 outcome=Val reject_code=none out=[ModPk { p: 7, k: 2, r: 10 }, Int(-5), Fuel(8)]
EXIT=0
```

## Files Created / Updated
- Updated `src/src/runner.rs` (deleted dual-path text interpreter, added `run_qnl_qir_with_policy`, migrated `run_qm_demo` and tests onto `QNL\0QIR`)
- Created `logs/2026-12-29_stage0-m26-retire-dual-path.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/runner.rs`, `logs/2026-12-29_stage0-m26-retire-dual-path.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** 46d781d85942064c99f7f7292490ab5140685807
