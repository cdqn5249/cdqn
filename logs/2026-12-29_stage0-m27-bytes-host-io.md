# Task Log: 2026-12-29_stage0-m27-bytes-host-io

- **Task ID:** 2026-12-29_stage0-m27-bytes-host-io
- **Date:** 2026-12-29
- **Scope:** stage0-m27-bytes-host-io
- **Goal:** Implement `Bytes<N>` (`0x0E`), `IoTok` (`0x10`), `bytes_slice` (`0x30`), and workspace-confined `io_read`/`io_write`/`io_print` (`0x31?0x33`) on `QNL\0QIR`, add `examples/06_bytes_host_io.qnl`, and verify MCU ban + path-traversal denial.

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
 
    Finished `release` profile [optimized] target(s) in 5.28s
EXIT=0
```

### 2. `cargo test --quiet`
```
running 61 tests
.............................................................
test result: ok. 61 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

EXIT=0
```

### 3. `target/release/qnlangc-stage0 check ../examples/06_bytes_host_io.qnl`
```
OK file=../examples/06_bytes_host_io.qnl templates=1 imports=0 fns=1 bindings=7 why_notes=1
EXIT=0
```

### 4. `target/release/qnlangc-stage0 run ../examples/06_bytes_host_io.qnl 0 5`
```
OK run: qir_bytes=1209 qir_sha3=0xb636a9d72c5c446e validated_nodes=11 caps_checked=11 nodes_executed=11 steps_spent=1 lower_us=401 validate_us=20 exec_us=179 outcome=Val reject_code=none io_bytes=9 out=[Variant { tag: "Ok", payload: Bytes { cap: 693, data: [81, 78, 76, 58, 83, 82, 67, 58, 49, 13, 10, 35, 32, 69, 120, 97, 109, 112, 108, 101, 32, 48, 49, 32, 40, 118, 52, 41, 58, 32, 69, 120, 97, 99, 116, 32, 105, 110, 116, 101, 103, 101, 114, 32, 116, 101, 115, 116, 32, 118, 105, 97, 32, 100, 105, 118, 95, 113, 114, 32, 114, 101, 109, 97, 105, 110, 100, 101, 114, 32, 40, 83, 112, 101, 99, 32, 48, 50, 32, 118, 52, 32, 47, 32, 48, 51, 32, 118, 50, 32, 47, 32, 49, 49, 32, 118, 50, 41, 13, 10, 13, 10, 116, 101, 109, 112, 108, 97, 116, 101, 32, 36, 99, 112, 117, 32, 91, 115, 105, 116, 101, 61, 64, 40, 115, 48, 41, 44, 32, 99, 97, 112, 61, 110, 111, 110, 101, 44, 32, 102, 117, 101, 108, 61, 40, 49, 44, 49, 44, 49, 44, 48, 44, 54, 52, 44, 48, 41, 93, 13, 10, 13, 10, 101, 120, 112, 111, 114, 116, 32, 102, 110, 32, 36, 105, 115, 95, 101, 120, 97, 99, 116, 95, 105, 110, 116, 40, 37, 110, 117, 109, 32, 58, 32, 73, 110, 116, 60, 54, 52, 62, 44, 32, 37, 100, 101, 110, 32, 58, 32, 73, 110, 116, 60, 54, 52, 62, 44, 32, 37, 102, 48, 32, 58, 32, 70, 117, 101, 108, 41, 32, 45, 62, 32, 40, 66, 111, 111, 108, 44, 32, 70, 117, 101, 108, 41, 13, 10, 32, 32, 91, 115, 105, 116, 101, 61, 64, 40, 115, 48, 41, 44, 32, 99, 97, 112, 61, 110, 111, 110, 101, 44, 32, 102, 117, 101, 108, 61, 40, 54, 44, 54, 44, 54, 44, 48, 44, 49, 50, 56, 44, 48, 41, 44, 13, 10, 32, 32, 32, 119, 104, 121, 61, 34, 73, 110, 115, 105, 100, 101, 32, 81, 44, 32, 112, 47, 113, 32, 105, 115, 32, 97, 110, 32, 105, 110, 116, 101, 103, 101, 114, 32, 105, 102, 102, 32, 114, 101, 109, 97, 105, 110, 100, 101, 114, 32, 114, 32, 105, 115, 32, 48, 59, 32, 100, 101, 110, 32, 111, 102, 32, 48, 32, 104, 97, 108, 116, 115, 32, 84, 114, 97, 112, 40, 68, 105, 118, 66, 121, 90, 101, 114, 111, 41, 34, 93, 32, 123, 13, 10, 32, 32, 37, 122, 32, 32, 32, 32, 58, 32, 73, 110, 116, 60, 54, 52, 62, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 61, 32, 108, 105, 116, 40, 48, 41, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 91, 117, 115, 101, 61, 36, 99, 112, 117, 93, 13, 10, 32, 32, 37, 113, 44, 37, 114, 32, 58, 32, 73, 110, 116, 60, 54, 52, 62, 44, 32, 73, 110, 116, 60, 54, 52, 62, 32, 61, 32, 100, 105, 118, 95, 113, 114, 40, 37, 110, 117, 109, 44, 32, 37, 100, 101, 110, 41, 32, 91, 117, 115, 101, 61, 36, 99, 112, 117, 93, 13, 10, 32, 32, 37, 111, 107, 32, 32, 32, 58, 32, 66, 111, 111, 108, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 61, 32, 99, 109, 112, 95, 101, 113, 40, 37, 114, 44, 32, 37, 122, 41, 32, 32, 32, 32, 32, 91, 117, 115, 101, 61, 36, 99, 112, 117, 93, 13, 10, 32, 32, 37, 102, 49, 32, 32, 32, 58, 32, 70, 117, 101, 108, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 61, 32, 115, 117, 98, 95, 99, 104, 107, 40, 37, 102, 48, 44, 32, 52, 41, 32, 32, 32, 32, 91, 117, 115, 101, 61, 36, 99, 112, 117, 93, 13, 10, 32, 32, 114, 101, 116, 40, 37, 111, 107, 44, 32, 37, 102, 49, 41, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 91, 117, 115, 101, 61, 36, 99, 112, 117, 93, 13, 10, 125, 13, 10] } }, Bytes { cap: 9, data: [81, 78, 76, 58, 83, 82, 67, 58, 49] }, IoTok(2), Fuel(4)]
EXIT=0
```

### 5. `target/release/qnlangc-stage0 expose ../examples/06_bytes_host_io.qnl audit`
```
=== Qn Exposure (summary): $read_header_slice ===
Ev: Unproved (source QNL:SRC:1 carries no kernel witness)
Nodes (per-Qn cards): 6
Rationale [author note, non-verified]: Demonstrates workspace-confined io_read, bounded bytes_slice, and linear IoTok threading
Honest Boundaries:
- Static card view only; runtime silicon bounds require *.qnl.receipt.
- No proof witness attached; Ev stays Unproved.
--- Per-Qn Cards (audit) ---
L9 %path : Bytes<64> = lit | up_deps=[none] | use=$host_io | site=@(s0) cap=fs_ro|stdio fuel=(4,4,4,0,4096,0) | sha3-256=0xcf1166bd0877a5a1
L10 %res,%io1 : Variant<Ok(Bytes<4096>), Err(UInt<16>)>, IoTok = io_read | up_deps=[%io0, %path] | use=$host_io | site=@(s0) cap=fs_ro|stdio fuel=(4,4,4,0,4096,0) | sha3-256=0x5d14b4005b25a82c
L11 %hdr_lit : Bytes<16> = lit | up_deps=[none] | use=$host_io | site=@(s0) cap=fs_ro|stdio fuel=(4,4,4,0,4096,0) | sha3-256=0xbb55c1dff4d1024d
L12 %hdr : Bytes<16> = bytes_slice | up_deps=[%hdr_lit] | use=$host_io | site=@(s0) cap=fs_ro|stdio fuel=(4,4,4,0,4096,0) | sha3-256=0xd12be9ce228036db
L13 %io2 : IoTok = io_print | up_deps=[%hdr, %io1] | use=$host_io | site=@(s0) cap=fs_ro|stdio fuel=(4,4,4,0,4096,0) | sha3-256=0xdbc992bbb791cd55
L14 %f1 : Fuel = sub_chk | up_deps=[%f0] | use=$host_io | site=@(s0) cap=fs_ro|stdio fuel=(4,4,4,0,4096,0) | sha3-256=0x125c43254b1b9358
EXIT=0
```

### 6. `target/release/qnlangc-stage0 run ../examples/01_div_qr_exact_int.qnl 6 2 10`
```
OK run: qir_bytes=1049 qir_sha3=0x79112cf9dff5a37b validated_nodes=10 caps_checked=10 nodes_executed=10 steps_spent=4 lower_us=610 validate_us=58 exec_us=38 outcome=Val reject_code=none out=[Bool(true), Fuel(6)]
EXIT=0
```

## Diff verification vs `origin/main` (`2fcea3ddd9c655fee267e278816917b7b43a97aa`)

`git -c core.autocrlf=false diff --ignore-cr-at-eol --numstat origin/main -- examples/ src/src/qexpr.rs src/src/runner.rs` (EXIT=0):
```
1	0	examples/README.md
1	0	src/src/qexpr.rs
400	11	src/src/runner.rs
```

New file (untracked, intended): `examples/06_bytes_host_io.qnl`.

## Files Created / Updated
- Created `examples/06_bytes_host_io.qnl`
- Updated `examples/README.md`
- Updated `src/src/qexpr.rs` (`examples_v4_pass` list)
- Updated `src/src/runner.rs` (`Bytes`, `IoTok`, `0x30?0x33`, `resolve_confined_path`, `detect_workspace_root`, test)
- Created `logs/2026-12-29_stage0-m27-bytes-host-io.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `examples/06_bytes_host_io.qnl`, `examples/README.md`, `src/src/qexpr.rs`, `src/src/runner.rs`, `logs/2026-12-29_stage0-m27-bytes-host-io.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** 76230fa4c1cb2a112c030c9e5412bcd944e1f042
