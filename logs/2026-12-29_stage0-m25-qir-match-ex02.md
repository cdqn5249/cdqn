# Task Log: 2026-12-29_stage0-m25-qir-match-ex02

- **Task ID:** 2026-12-29_stage0-m25-qir-match-ex02
- **Date:** 2026-12-29
- **Scope:** stage0-m25-qir-match-ex02
- **Goal:** Migrate `examples/02_exact_real_refine_e.qnl` onto the single monitored `Qexpr -> QNL\0QIR -> validate_module -> exec_qir_module_traced` pipeline (`OP_VARIANT`, `OP_MATCH` `sub_region`, `ExactReal` `e - r` symbolic metadata). All 4 examples (`01`–`04`) now run on one pipeline.

## Raw Workflow Outputs (verbatim, unfiltered)

All commands run from `C:\cdqn\src` in PowerShell.

### 1. `cargo build --release`
```
   Compiling qnlangc-stage0 v0.1.0 (C:\cdqn\src)
    Finished `release` profile [optimized] target(s) in 6.04s
EXIT=0
```

### 2. `cargo test --quiet`
```
running 58 tests
..........................................................
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

EXIT=0
```

### 3. `target/release/qnlangc-stage0 run ../examples/02_exact_real_refine_e.qnl 5`
```
OK run: qir_bytes=3913 qir_sha3=0xa788400308628aa1 validated_nodes=45 caps_checked=45 nodes_executed=25 steps_spent=1 lower_us=752 validate_us=43 exec_us=133 outcome=Val reject_code=none out=[Variant { tag: "Exact", payload: Bool(true) }, Fuel(4)]
EXIT=0
```

### 4. `target/release/qnlangc-stage0 run ../examples/02_exact_real_refine_e.qnl 0`
```
ERR run: qir_bytes=3913 qir_sha3=0xa788400308628aa1 validated_nodes=45 caps_checked=45 nodes_executed=13 steps_spent=0 lower_us=948 validate_us=43 exec_us=44 outcome=Trap reject_code=Exhausted(steps)
EXIT=1
```

### 5. `target/release/qnlangc-stage0 run ../examples/01_div_qr_exact_int.qnl 6 2 10`
```
OK run: qir_bytes=1049 qir_sha3=0x79112cf9dff5a37b validated_nodes=10 caps_checked=10 nodes_executed=10 steps_spent=4 lower_us=495 validate_us=16 exec_us=19 outcome=Val reject_code=none out=[Bool(true), Fuel(6)]
EXIT=0
```

### 6. `target/release/qnlangc-stage0 run ../examples/03_tensor_share_loop.qnl "1,2,3,4" 10`
```
OK run: qir_bytes=1925 qir_sha3=0xa8ccaa06f50fe143 validated_nodes=20 caps_checked=20 nodes_executed=53 steps_spent=4 lower_us=618 validate_us=20 exec_us=46 outcome=Val reject_code=none out=[Scaled(Scaled2 { k: 10, z: 4 }), Fuel(6)]
EXIT=0
```

### 7. `target/release/qnlangc-stage0 run ../examples/04_mod_pk_hensel.qnl 3 -5 10`
```
OK run: qir_bytes=1174 qir_sha3=0xbdde96783cc4124d validated_nodes=11 caps_checked=11 nodes_executed=11 steps_spent=2 lower_us=733 validate_us=32 exec_us=102 outcome=Val reject_code=none out=[ModPk { p: 7, k: 2, r: 10 }, Int(-5), Fuel(8)]
EXIT=0
```

Command 4 produced the expected trap `Exhausted(steps)` with `EXIT=1`.

## Diff verification vs `origin/main` (`200531a41c9bb491b768cb169f782d77e5bc0ae1`)

`git -c core.autocrlf=false diff --ignore-cr-at-eol --numstat origin/main -- src/src/qir_bin.rs src/src/runner.rs` (EXIT=0):

```
42	0	src/src/qir_bin.rs
759	34	src/src/runner.rs
```

Only the two expected code files differ from `origin/main`.

## Files Created / Updated
- Updated `src/src/qir_bin.rs` (`encode_match_subregion`, `decode_match_subregion`, `OP_MATCH` recursive validation)
- Updated `src/src/runner.rs` (`lower_match_region`, `parse_lit_const_typed`, `eval_const_meta`, `OP_VARIANT`, `OP_MATCH`, `ExactReal` `sub_chk`/`refine` metadata propagation)
- Created `logs/2026-12-29_stage0-m25-qir-match-ex02.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/qir_bin.rs`, `src/src/runner.rs`, `logs/2026-12-29_stage0-m25-qir-match-ex02.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** 7e9cf74d6ee3a7ffc7acd7fb30eb50ffa2cdb64b
