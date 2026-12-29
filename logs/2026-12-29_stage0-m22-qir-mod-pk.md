# Task Log: 2026-12-29_stage0-m22-qir-mod-pk

- **Task ID:** 2026-12-29_stage0-m22-qir-mod-pk
- **Date:** 2026-12-29
- **Scope:** stage0-m22-qir-mod-pk
- **Goal:** Lower and execute `Spec 19` `Mod[p,k]` ops (`0x22–0x2B`) and `Spec 16 v2` `Mod<p,k>` `const_pool` prime types on the single monitored `Qexpr -> QNL\0QIR -> validate_module -> exec_qir_module_traced` pipeline.

## Raw Workflow Outputs (verbatim, unfiltered)

All commands run from `C:\cdqn\src`.

### 1. `cargo build --release`
```
   Compiling qnlangc-stage0 v0.1.0 (C:\cdqn\src)
    Finished `release` profile [optimized] target(s) in 4.84s
EXIT=0
```

### 2. `cargo test --quiet`
```
running 58 tests
..........................................................
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

EXIT=0
```

### 3. `target/release/qnlangc-stage0 run ../examples/04_mod_pk_hensel.qnl 3 -5 10`
```
OK run: qir_bytes=1174 qir_sha3=0xbdde96783cc4124d validated_nodes=11 caps_checked=11 nodes_executed=11 steps_spent=2 lower_us=673 validate_us=44 exec_us=65 outcome=Val reject_code=none out=[ModPk { p: 7, k: 2, r: 10 }, Int(-5), Fuel(8)]
EXIT=0
```

### 4. `target/release/qnlangc-stage0 run ../examples/04_mod_pk_hensel.qnl 1 -5 10`
```
ERR run: qir_bytes=1174 qir_sha3=0xbdde96783cc4124d validated_nodes=11 caps_checked=11 nodes_executed=8 steps_spent=0 lower_us=403 validate_us=30 exec_us=19 outcome=Reject reject_code=ModPk(NotARoot)
EXIT=1
```

### 5. `target/release/qnlangc-stage0 run ../examples/04_mod_pk_hensel.qnl 3 -5 1`
```
ERR run: qir_bytes=1174 qir_sha3=0xbdde96783cc4124d validated_nodes=11 caps_checked=11 nodes_executed=10 steps_spent=0 lower_us=672 validate_us=42 exec_us=76 outcome=Trap reject_code=Exhausted(steps)
EXIT=1
```

### 6. `target/release/qnlangc-stage0 run ../examples/01_div_qr_exact_int.qnl 6 2 10`
```
OK run: qir_bytes=1049 qir_sha3=0x79112cf9dff5a37b validated_nodes=10 caps_checked=10 nodes_executed=10 steps_spent=4 lower_us=442 validate_us=25 exec_us=71 outcome=Val reject_code=none out=[Bool(true), Fuel(6)]
EXIT=0
```

### Diff verification vs `origin/main` (after `git fetch origin`, origin/main = `a19c716d7c27e218e0039cc3065c3782f6799990`)

`git -c core.autocrlf=false diff origin/main -- src/src/runner.rs` (EXIT=0) showed ONLY the FILE 1 edits: imports of the 10 ModPk constants, `PoolBuilder::add_type_str`, param/out type lowering via `add_type_str`, the 10 opcode match arms, `eval_mod_op`, and the `exec_qir_module_traced` dispatch arm before `OP_RET`.

## Files Created / Updated
- Updated `src/src/runner.rs` (`add_type_str`, `Mod[p,k]` lowering, `eval_mod_op`, `exec_qir_module_traced` dispatch)
- Created `logs/2026-12-29_stage0-m22-qir-mod-pk.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/runner.rs`, `logs/2026-12-29_stage0-m22-qir-mod-pk.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** 520ea9c3a43dfd7a4651dd317de6e4551cf5b1a2
