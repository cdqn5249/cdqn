# Task Log: 2026-12-29_counter-validation-ex05

- **Task ID:** 2026-12-29_counter-validation-ex05
- **Date:** 2026-12-29
- **Scope:** counter-validation-ex05
- **Goal:** Counter-validate the unmodified single `QNL\0QIR` pipeline using a distinct fixture (`examples/05_crt_wrap_sat_audit.qnl`: `add_wrap`/`add_sat`, `mod_inv`, `mod_pow`, `crt_pair`, `Int` `loop`, `cmp_lt`, `--write-receipt`, and `expose audit`).

## Raw Workflow Outputs (verbatim, unfiltered)

All commands run from `C:\cdqn\src` in PowerShell.

### 1. `cargo test --quiet`
```
running 58 tests
..........................................................
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

EXIT=0
```

### 2. `target/release/qnlangc-stage0 check ../examples/05_crt_wrap_sat_audit.qnl`
```
OK file=../examples/05_crt_wrap_sat_audit.qnl templates=1 imports=0 fns=1 bindings=15 why_notes=1
EXIT=0
```

### 3. `Remove-Item -ErrorAction SilentlyContinue "$env:TEMP\cdqn_ex05.qnl.receipt"`
```
EXIT=
```

### 4. `target/release/qnlangc-stage0 run ../examples/05_crt_wrap_sat_audit.qnl --write-receipt "$env:TEMP\cdqn_ex05.qnl.receipt" 3 2 10`
```
OK run: qir_bytes=2472 qir_sha3=0x6931bfb4d276d84e validated_nodes=26 caps_checked=26 nodes_executed=38 steps_spent=6 lower_us=595 validate_us=46 exec_us=71 outcome=Val reject_code=none out=[Int(-9223372036854775808), Int(9223372036854775807), Int(67), Int(77), Int(3), Bool(true), Fuel(4)] receipt_id=0 receipt_tip=0xa9a80e0ecfad00a5
EXIT=0
```

### 5. `target/release/qnlangc-stage0 run ../examples/05_crt_wrap_sat_audit.qnl --write-receipt "$env:TEMP\cdqn_ex05.qnl.receipt" 11 2 10` (expected adversarial EXIT=1)
```
target/release/qnlangc-stage0 : ERR run: qir_bytes=2472 qir_sha3=0x6931bfb4d276d84e validated_nodes=26 caps_checked=26 
nodes_executed=7 steps_spent=0 lower_us=635 validate_us=41 exec_us=19 outcome=Reject 
reject_code=ModPk(NonInvertible(11)) receipt_id=1 receipt_tip=0x4ca7c5260082735f
At line:1 char:1
+ target/release/qnlangc-stage0 run ../examples/05_crt_wrap_sat_audit.q ...
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (ERR run: qir_by...ca7c5260082735f:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
EXIT=1
```

### 6. `target/release/qnlangc-stage0 run ../examples/05_crt_wrap_sat_audit.qnl --write-receipt "$env:TEMP\cdqn_ex05.qnl.receipt" 3 2 2` (expected adversarial EXIT=1)
```
target/release/qnlangc-stage0 : ERR run: qir_bytes=2472 qir_sha3=0x6931bfb4d276d84e validated_nodes=26 caps_checked=26 
nodes_executed=9 steps_spent=0 lower_us=409 validate_us=22 exec_us=21 outcome=Reject reject_code=ModPk(ExhaustedFuel) 
receipt_id=2 receipt_tip=0x4845932182b08ba2
At line:1 char:1
+ target/release/qnlangc-stage0 run ../examples/05_crt_wrap_sat_audit.q ...
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (ERR run: qir_by...845932182b08ba2:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
EXIT=1
```

### 7. `target/release/qnlangc-stage0 run ../examples/05_crt_wrap_sat_audit.qnl --write-receipt "$env:TEMP\cdqn_ex05.qnl.receipt" 3 2 5` (expected adversarial EXIT=1)
```
target/release/qnlangc-stage0 : ERR run: qir_bytes=2472 qir_sha3=0x6931bfb4d276d84e validated_nodes=26 caps_checked=26 
nodes_executed=33 steps_spent=0 lower_us=389 validate_us=18 exec_us=32 outcome=Trap reject_code=Exhausted(steps) 
receipt_id=3 receipt_tip=0x0103afc7903d076c
At line:1 char:1
+ target/release/qnlangc-stage0 run ../examples/05_crt_wrap_sat_audit.q ...
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (ERR run: qir_by...103afc7903d076c:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
EXIT=1
```

### 8. `target/release/qnlangc-stage0 expose-full-demo --receipt "$env:TEMP\cdqn_ex05.qnl.receipt"`
```
=== Qn Full Exposure (audit): $is_exact_int ===
Ev: Proved + ReceiptAttached (reconcile per bound) | wtc_bytes=209 steps=3 hyps=1 classical=false counterexample=false
Cards: 4 | Receipt chain: verified (records=4)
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
record alg=sha3-256 prev=0x0000000000000000000000000000000000000000000000000000000000000000 digest=0xa9a80e0ecfad00a58bc0992111ca86c660e9da8ef6aceb9a73951a8b4497dded sig=local-unsigned id=0 dialect=local file=../examples/05_crt_wrap_sat_audit.qnl OK run: qir_bytes=2472 qir_sha3=0x6931bfb4d276d84e validated_nodes=26 caps_checked=26 nodes_executed=38 steps_spent=6 lower_us=595 validate_us=46 exec_us=71 outcome=Val reject_code=none out=[Int(-9223372036854775808), Int(9223372036854775807), Int(67), Int(77), Int(3), Bool(true), Fuel(4)]
record alg=sha3-256 prev=0xa9a80e0ecfad00a58bc0992111ca86c660e9da8ef6aceb9a73951a8b4497dded digest=0x4ca7c5260082735f484909a6c629d257c7faea8ffa8b1f7c61f8e22932fc83b0 sig=local-unsigned id=1 dialect=local file=../examples/05_crt_wrap_sat_audit.qnl ERR run: qir_bytes=2472 qir_sha3=0x6931bfb4d276d84e validated_nodes=26 caps_checked=26 nodes_executed=7 steps_spent=0 lower_us=635 validate_us=41 exec_us=19 outcome=Reject reject_code=ModPk(NonInvertible(11))
record alg=sha3-256 prev=0x4ca7c5260082735f484909a6c629d257c7faea8ffa8b1f7c61f8e22932fc83b0 digest=0x4845932182b08ba2d69c8492c607574b0f147bd701f608436b4f7055dadd8612 sig=local-unsigned id=2 dialect=local file=../examples/05_crt_wrap_sat_audit.qnl ERR run: qir_bytes=2472 qir_sha3=0x6931bfb4d276d84e validated_nodes=26 caps_checked=26 nodes_executed=9 steps_spent=0 lower_us=409 validate_us=22 exec_us=21 outcome=Reject reject_code=ModPk(ExhaustedFuel)
record alg=sha3-256 prev=0x4845932182b08ba2d69c8492c607574b0f147bd701f608436b4f7055dadd8612 digest=0x0103afc7903d076cba9ed1274f0aa6c51d56c3e134a5d85945ee4d3e94eeb028 sig=local-unsigned id=3 dialect=local file=../examples/05_crt_wrap_sat_audit.qnl ERR run: qir_bytes=2472 qir_sha3=0x6931bfb4d276d84e validated_nodes=26 caps_checked=26 nodes_executed=33 steps_spent=0 lower_us=389 validate_us=18 exec_us=32 outcome=Trap reject_code=Exhausted(steps)
Honest Boundaries:
- Author why= notes are non-hashed and non-verified prose.
- Deductive proof holds within model assumptions; Goedel/Richardson limits apply.
EXIT=0
```

### 9. `target/release/qnlangc-stage0 expose ../examples/05_crt_wrap_sat_audit.qnl audit`
```
=== Qn Exposure (summary): $crt_and_wrap_check ===
Ev: Unproved (source QNL:SRC:1 carries no kernel witness)
Nodes (per-Qn cards): 12
Rationale [author note, non-verified]: Counter-validates add_wrap/add_sat at i64::MAX, mod_inv, mod_pow fuel, CRT mod 7*11, and Int loop
Honest Boundaries:
- Static card view only; runtime silicon bounds require *.qnl.receipt.
- No proof witness attached; Ev stays Unproved.
--- Per-Qn Cards (audit) ---
L9 %max64 : Int<64> = lit | up_deps=[none] | use=$cpu_s0 | site=@(s0) cap=none fuel=(2,2,2,0,64,0) | sha3-256=0x9b52b08e59bec9d9
L10 %wrapped : Int<64> = add_wrap | up_deps=[%max64] | use=$cpu_s0 | site=@(s0) cap=none fuel=(2,2,2,0,64,0) | sha3-256=0xa86d34add2a4e3d7
L11 %satd : Int<64> = add_sat | up_deps=[%max64] | use=$cpu_s0 | site=@(s0) cap=none fuel=(2,2,2,0,64,0) | sha3-256=0x9f9fb07dd0d0487e
L12 %inv_a : Mod<11,1> = mod_inv | up_deps=[%a] | use=$cpu_s0 | site=@(s0) cap=none fuel=(2,2,2,0,64,0) | sha3-256=0x54000548296957dc
L13 %chk_1 : Mod<11,1> = mod_mul | up_deps=[%a, %inv_a] | use=$cpu_s0 | site=@(s0) cap=none fuel=(2,2,2,0,64,0) | sha3-256=0xc7f5b5bfaa0066de
L14 %pw,%f1 : Mod<7,1>, Fuel = mod_pow | up_deps=[%base, %f0] | use=$cpu_s0 | site=@(s0) cap=none fuel=(2,2,2,0,64,0) | sha3-256=0xe6183680997a5ae8
L15 %cr,%cm : Int<64>, Int<64> = crt_pair | up_deps=[%chk_1, %pw] | use=$cpu_s0 | site=@(s0) cap=none fuel=(2,2,2,0,64,0) | sha3-256=0x9971b7b5a0a73f62
L16 %init : Int<64> = lit | up_deps=[none] | use=$cpu_s0 | site=@(s0) cap=none fuel=(2,2,2,0,64,0) | sha3-256=0x9b52b08e59bec9d9
L17 %acc,%f2 : Int<64>, Fuel = loop | up_deps=[%f1, %fs, %i, %init, %s] | use=$cpu_s0 | site=@(s0) cap=none fuel=(2,2,2,0,64,0) | sha3-256=0x76e705ea8cbf33cb
L18 %step : Int<64> = add_chk | up_deps=[%i, %s] | use=$cpu_s0 | site=@(s0) cap=none fuel=(2,2,2,0,64,0) | sha3-256=0x9527efa61a5d4dd0
L19 %f_next : Fuel = sub_chk | up_deps=[%fs] | use=$cpu_s0 | site=@(s0) cap=none fuel=(2,2,2,0,64,0) | sha3-256=0x5a60ac0f35f9ddd9
L22 %lt_ok : Bool = cmp_lt | up_deps=[%satd, %wrapped] | use=$cpu_s0 | site=@(s0) cap=none fuel=(2,2,2,0,64,0) | sha3-256=0xa822bd70b098eafe
EXIT=0
```

### 10. `Remove-Item -ErrorAction SilentlyContinue "$env:TEMP\cdqn_ex05.qnl.receipt"`
```
EXIT=
```

## Diff verification vs `origin/main` (`97552bc62066546ab6b366b1dc2f380610a173e9`)

`git -c core.autocrlf=false diff --ignore-cr-at-eol --numstat origin/main -- src/src/qexpr.rs examples/` (EXIT=0):
```
0	17	examples/04_mod_pk_hensel.qnl
1	0	examples/README.md
1	0	src/src/qexpr.rs
```

`git status --short -- examples/04_mod_pk_hensel.qnl examples/05_crt_wrap_sat_audit.qnl examples/README.md src/src/qexpr.rs`:
```
 M examples/README.md
 M src/src/qexpr.rs
?? examples/04_mod_pk_hensel.qnl
?? examples/05_crt_wrap_sat_audit.qnl
```

`git ls-files --error-unmatch examples/04_mod_pk_hensel.qnl` reported pathspec not known to git (untracked locally). `git diff --name-status origin/main -- examples/04_mod_pk_hensel.qnl` reported `D` (index/worktree anomaly), but on-disk content is byte-identical to `origin/main` (`same True origin_len 1044 local_len 1044`). I did not modify `examples/04_mod_pk_hensel.qnl` and did not push it. The intended changed/added files are only `examples/05_crt_wrap_sat_audit.qnl` (new), `examples/README.md`, and `src/src/qexpr.rs`.

## Files Created / Updated
- Created `examples/05_crt_wrap_sat_audit.qnl`
- Updated `examples/README.md`
- Updated `src/src/qexpr.rs` (`examples_v4_pass` list only)
- Created `logs/2026-12-29_counter-validation-ex05.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `examples/05_crt_wrap_sat_audit.qnl`, `examples/README.md`, `src/src/qexpr.rs`, `logs/2026-12-29_counter-validation-ex05.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** 257acd77cbf0bad0e50177703e5bb127c6aa1990