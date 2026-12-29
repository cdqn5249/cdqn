# Task Log: 2026-12-29_stage0-m26b-polish

- **Task ID:** 2026-12-29_stage0-m26b-polish
- **Date:** 2026-12-29
- **Scope:** stage0-m26b-polish
- **Goal:** Map `ModPkError::ExhaustedFuel` to `Trap(Exhausted("steps"))`, implement `sub_wrap`/`sub_sat`/`mul_wrap`/`mul_sat` in `exec_nodes_traced`, and cross-check `qir_sha3` receipt binding in `expose_full.rs`.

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
 
    Finished `release` profile [optimized] target(s) in 5.23s
EXIT=0
```

### 2. `cargo test --quiet`
```
running 60 tests
............................................................
test result: ok. 60 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

EXIT=0
```

### 3. `target/release/qnlangc-stage0 run ../examples/05_crt_wrap_sat_audit.qnl 3 2 2` (expected EXIT=1)
```
target/release/qnlangc-stage0 : ERR run: qir_bytes=2472 qir_sha3=0x6931bfb4d276d84e validated_nodes=26 caps_checked=26 
nodes_executed=9 steps_spent=0 lower_us=473 validate_us=22 exec_us=27 outcome=Trap reject_code=Exhausted(steps)
At line:1 char:1
+ target/release/qnlangc-stage0 run ../examples/05_crt_wrap_sat_audit.q ...
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (ERR run: qir_by...xhausted(steps):String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
EXIT=1
```

### 4. `Remove-Item -ErrorAction SilentlyContinue "$env:TEMP\cdqn_m26b_mis.qnl.receipt","$env:TEMP\cdqn_m26b_ok.qnl.receipt"`
```
EXIT=
```

### 5. `target/release/qnlangc-stage0 run ../examples/04_mod_pk_hensel.qnl --write-receipt "$env:TEMP\cdqn_m26b_mis.qnl.receipt" 3 -5 10`
```
OK run: qir_bytes=1174 qir_sha3=0xbdde96783cc4124d validated_nodes=11 caps_checked=11 nodes_executed=11 steps_spent=2 lower_us=592 validate_us=17 exec_us=23 outcome=Val reject_code=none out=[ModPk { p: 7, k: 2, r: 10 }, Int(-5), Fuel(8)] receipt_id=0 receipt_tip=0x2ed244a14c352682
EXIT=0
```

### 6. `target/release/qnlangc-stage0 expose-full-demo --receipt "$env:TEMP\cdqn_m26b_mis.qnl.receipt"`
```
=== Qn Full Exposure (audit): $is_exact_int ===
Ev: Proved + ReceiptAttached (reconcile per bound) | wtc_bytes=209 steps=3 hyps=1 classical=false counterexample=false
Cards: 4 | Receipt chain: verified (records=1)
Receipt module link: MISMATCH (expected=0x79112cf9dff5a37b, saw=0xbdde96783cc4124d)
Rationale [author note, non-verified]: Inside Q, p/q is an integer iff remainder r is 0; den of 0 halts Trap(DivByZero)
Linked counterexample: den=0 triggers Halted(Trap(DivByZero))
--- Per-Qn Cards (audit) ---
L9 %z : Int<64> = lit | up_deps=[none] | use=$cpu | site=@(s0) cap=none fuel=(1,1,1,0,64,0) | sha3-256=0x0866a5bd798e0b34
L10 %q,%r : Int<64>, Int<64> = div_qr | up_deps=[%den, %num] | use=$cpu | site=@(s0) cap=none fuel=(1,1,1,0,64,0) | sha3-256=0x3792fb42d0763d18
L11 %ok : Bool = cmp_eq | up_deps=[%r, %z] | use=$cpu | site=@(s0) cap=none fuel=(1,1,1,0,64,0) | sha3-256=0x37f6f2f36ec014fc
L12 %f1 : Fuel = sub_chk | up_deps=[%f0] | use=$cpu | site=@(s0) cap=none fuel=(1,1,1,0,64,0) | sha3-256=0x09f71ae475080b56
--- QNL\0WTC Proof Steps (audit) ---
claim_digest=0x2c1edc1c955e9087
S0 rule=hyp_ref prems=[none] goal="den != 0" | why=[author note, non-verified] Precondition prevents Trap(DivByZero)
S1 rule=rewrite_qbypass prems=[0] goal="6 = 3 * 2 + 0" | why=automated decision step — no rationale note attached
S2 rule=refl prems=[1] goal="div_qr(6, 2).rem = 0" | why=automated decision step — no rationale note attached
--- Receipt Chain (audit) ---
record alg=sha3-256 prev=0x0000000000000000000000000000000000000000000000000000000000000000 digest=0x2ed244a14c35268253bb5537efcdeadbdca85ff59cc02451f68ddeac40c5e10f sig=local-unsigned id=0 dialect=local file=../examples/04_mod_pk_hensel.qnl OK run: qir_bytes=1174 qir_sha3=0xbdde96783cc4124d validated_nodes=11 caps_checked=11 nodes_executed=11 steps_spent=2 lower_us=592 validate_us=17 exec_us=23 outcome=Val reject_code=none out=[ModPk { p: 7, k: 2, r: 10 }, Int(-5), Fuel(8)]
Honest Boundaries:
- WARNING: attached receipt record(s) belong to a different QIR digest.
- Author why= notes are non-hashed and non-verified prose.
- Deductive proof holds within model assumptions; Goedel/Richardson limits apply.
EXIT=0
```

### 7. `target/release/qnlangc-stage0 run ../examples/01_div_qr_exact_int.qnl --write-receipt "$env:TEMP\cdqn_m26b_ok.qnl.receipt" 6 2 10`
```
OK run: qir_bytes=1049 qir_sha3=0x79112cf9dff5a37b validated_nodes=10 caps_checked=10 nodes_executed=10 steps_spent=4 lower_us=367 validate_us=12 exec_us=28 outcome=Val reject_code=none out=[Bool(true), Fuel(6)] receipt_id=0 receipt_tip=0xe046ef4bf2f022c2
EXIT=0
```

### 8. `target/release/qnlangc-stage0 expose-full-demo --receipt "$env:TEMP\cdqn_m26b_ok.qnl.receipt"`
```
=== Qn Full Exposure (audit): $is_exact_int ===
Ev: Proved + ReceiptAttached (reconcile per bound) | wtc_bytes=209 steps=3 hyps=1 classical=false counterexample=false
Cards: 4 | Receipt chain: verified (records=1)
Receipt module link: matched (qir_sha3=0x79112cf9dff5a37b)
Rationale [author note, non-verified]: Inside Q, p/q is an integer iff remainder r is 0; den of 0 halts Trap(DivByZero)
Linked counterexample: den=0 triggers Halted(Trap(DivByZero))
--- Per-Qn Cards (audit) ---
L9 %z : Int<64> = lit | up_deps=[none] | use=$cpu | site=@(s0) cap=none fuel=(1,1,1,0,64,0) | sha3-256=0x0866a5bd798e0b34
L10 %q,%r : Int<64>, Int<64> = div_qr | up_deps=[%den, %num] | use=$cpu | site=@(s0) cap=none fuel=(1,1,1,0,64,0) | sha3-256=0x3792fb42d0763d18
L11 %ok : Bool = cmp_eq | up_deps=[%r, %z] | use=$cpu | site=@(s0) cap=none fuel=(1,1,1,0,64,0) | sha3-256=0x37f6f2f36ec014fc
L12 %f1 : Fuel = sub_chk | up_deps=[%f0] | use=$cpu | site=@(s0) cap=none fuel=(1,1,1,0,64,0) | sha3-256=0x09f71ae475080b56
--- QNL\0WTC Proof Steps (audit) ---
claim_digest=0x2c1edc1c955e9087
S0 rule=hyp_ref prems=[none] goal="den != 0" | why=[author note, non-verified] Precondition prevents Trap(DivByZero)
S1 rule=rewrite_qbypass prems=[0] goal="6 = 3 * 2 + 0" | why=automated decision step — no rationale note attached
S2 rule=refl prems=[1] goal="div_qr(6, 2).rem = 0" | why=automated decision step — no rationale note attached
--- Receipt Chain (audit) ---
record alg=sha3-256 prev=0x0000000000000000000000000000000000000000000000000000000000000000 digest=0xe046ef4bf2f022c271531fc0026a5d965dd58fa735be111fe7ac4e65e1af494d sig=local-unsigned id=0 dialect=local file=../examples/01_div_qr_exact_int.qnl OK run: qir_bytes=1049 qir_sha3=0x79112cf9dff5a37b validated_nodes=10 caps_checked=10 nodes_executed=10 steps_spent=4 lower_us=367 validate_us=12 exec_us=28 outcome=Val reject_code=none out=[Bool(true), Fuel(6)]
Honest Boundaries:
- Author why= notes are non-hashed and non-verified prose.
- Deductive proof holds within model assumptions; Goedel/Richardson limits apply.
EXIT=0
```

### 9. `Remove-Item -ErrorAction SilentlyContinue "$env:TEMP\cdqn_m26b_mis.qnl.receipt","$env:TEMP\cdqn_m26b_ok.qnl.receipt"`
```
EXIT=
```

## Diff verification vs `origin/main` (`c32eb6436628799a9367cf6272b6ad66f0a23f36`)

`git -c core.autocrlf=false diff --ignore-cr-at-eol --numstat origin/main -- src/src/runner.rs src/src/expose_full.rs` (EXIT=0):
```
107	1	src/src/expose_full.rs
61	1	src/src/runner.rs
```

Only the 2 expected code files changed.

## Files Created / Updated
- Updated `src/src/runner.rs` (`ModPkError::ExhaustedFuel` -> `Exhausted("steps")`, `sub_wrap`/`sub_sat`/`mul_wrap`/`mul_sat`, unit test)
- Updated `src/src/expose_full.rs` (`expected_qir_sha3`, `check_receipt_module_link`, Honest Boundaries warning, unit test)
- Created `logs/2026-12-29_stage0-m26b-polish.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/runner.rs`, `src/src/expose_full.rs`, `logs/2026-12-29_stage0-m26b-polish.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** 856d3f714240b9ea01a8f91afc5cd984edcbca79