# Task Log: 2026-12-29_stage0-m28a-module-manifest

- **Task ID:** 2026-12-29_stage0-m28a-module-manifest
- **Date:** 2026-12-29
- **Scope:** stage0-m28a-module-manifest
- **Goal:** Align `src/src/module.rs` to Spec 15 + QIR capability vocabulary + 32B sha3-256 checks + `ModuleManifest` (`upstream_digests`), and expose a unified Module Manifest (`Dependencies / Capabilities / Constraints / Lineage / Limitations`) in `exposer.rs` and `main.rs` while keeping per-Qn `QnCard` hashes minimal.

## Status
- **Status:** DONE
- **Commit:** 8c66a46fbeefd2d118622a67e10fa227ce817bff

## Prior blockers (resolved)

1. **Anchor-mismatch BLOCKED (resolved):** First attempt was blocked before code edits because provided edit anchors did not match the real on-disk `src/src/module.rs`. A raw shell dump (`Get-Content -LiteralPath ...` line-numbered) verified the actual on-disk file; this resume was rebased onto that verified file using the exact verbatim resume-task edits.
2. **`render_audit` dead_code warning BLOCKED (resolved):** After the rebased edits, `cargo build --release` (exit 0) emitted unexpected `dead_code` warning for `pub fn render_audit` (unused after `main.rs` switched to `render_manifest_*`). Resolved by the single permitted edit: added `#[cfg(test)]` directly above `pub fn render_audit` in `src/src/exposer.rs` (no other changes, no `#[allow(...)]`).

## Applied edits (verbatim as specified)

- Updated `src/src/module.rs`: 64-hex sha3-256 digest validation in `parse_import_line`; added `parse_imports` and `extract_module_caps`; replaced `verify_import_bytes` cap scan with comment-aware `|`-split `extract_module_caps` check; appended `handles_pipe_caps_inline_comments_and_rejects_short_digest` test.
- Updated `src/src/exposer.rs`: added module/qir/runner imports; added `fn_fuel` to `ModuleExposure`; extracted fn fuel in `extract_exposure`; added `render_module_manifest` / `render_manifest_summary` / `render_manifest_audit`; appended manifest test; added `#[cfg(test)]` above `render_audit` (single follow-up edit).
- Updated `src/src/main.rs`: `expose` uses `render_manifest_summary` / `render_manifest_audit`.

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
 
    Finished `release` profile [optimized] target(s) in 5.62s
EXIT=0
```

### 2. `cargo test --quiet`
```

running 63 tests
...............................................................
test result: ok. 63 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

EXIT=0
```

### 3. `target/release/qnlangc-stage0 module-demo`
```
OK module_demo: alias=$reals eff_caps=0 topo_order=[lib/reals.qnl -> main.qnl] lock_pkgs=1 digest=0xfd19f6c5a3a9b5f1
EXIT=0
```

### 4. `target/release/qnlangc-stage0 expose ../examples/06_bytes_host_io.qnl summary`
```
=== Qn Exposure (summary): $read_header_slice ===
Ev: Unproved (source QNL:SRC:1 carries no kernel witness)
Nodes (per-Qn cards): 6
Rationale [author note, non-verified]: Demonstrates workspace-confined io_read, bounded bytes_slice, and linear IoTok threading
Honest Boundaries:
- Static card view only; runtime silicon bounds require *.qnl.receipt.
- No proof witness attached; Ev stays Unproved.
--- Module Manifest (Dependencies / Capabilities / Constraints / Lineage / Limitations) ---
Dependencies: src_sha3=0xddb34611c36c1cc8 qir_sha3=0xb636a9d72c5c446e imports=[none]
Capabilities: declared_caps=[fs_ro|stdio]
Constraints (enforced): fn_fuel=(8,8,8,0,4096,0) max_source_bytes=1048576
Lineage (Spec 15): upstream=[none] pcr_prev=none
Limitations (boundaries): static QNL:SRC:1 (no WTC/receipt); Goedel/Richardson & silicon receipt limits apply.
EXIT=0
```

### 5. `target/release/qnlangc-stage0 expose ../examples/04_mod_pk_hensel.qnl audit`
```
=== Qn Exposure (summary): $hensel_sqrt2_and_bal ===
Ev: Unproved (source QNL:SRC:1 carries no kernel witness)
Nodes (per-Qn cards): 7
Rationale [author note, non-verified]: Computes f(r)=r*r-2 and df(r)=2*r, lifts root mod 7->49, checks balanced lift mod 11^2
Honest Boundaries:
- Static card view only; runtime silicon bounds require *.qnl.receipt.
- No proof witness attached; Ev stays Unproved.
--- Module Manifest (Dependencies / Capabilities / Constraints / Lineage / Limitations) ---
Dependencies: src_sha3=0x24982f4f2ea1f5e7 qir_sha3=0xbdde96783cc4124d imports=[none]
Capabilities: declared_caps=[none]
Constraints (enforced): fn_fuel=(16,16,16,0,128,0) max_source_bytes=1048576
Lineage (Spec 15): upstream=[none] pcr_prev=none
Limitations (boundaries): static QNL:SRC:1 (no WTC/receipt); Goedel/Richardson & silicon receipt limits apply.
--- Per-Qn Cards (audit) ---
L9 %two : Int<64> = lit | up_deps=[none] | use=$mod_s0 | site=@(s0) cap=none fuel=(2,2,2,0,128,0) | sha3-256=0x6bab9a16d3ef5d72
L10 %r_sq : Int<64> = mul_chk | up_deps=[%r0] | use=$mod_s0 | site=@(s0) cap=none fuel=(2,2,2,0,128,0) | sha3-256=0x89cbd8987b780122
L11 %f_val : Int<64> = sub_chk | up_deps=[%r_sq, %two] | use=$mod_s0 | site=@(s0) cap=none fuel=(2,2,2,0,128,0) | sha3-256=0xfa3128a8a4437055
L12 %df_val : Int<64> = mul_chk | up_deps=[%r0, %two] | use=$mod_s0 | site=@(s0) cap=none fuel=(2,2,2,0,128,0) | sha3-256=0x4b843c16c9fd0e62
L13 %lifted : Mod<7,2> = hensel_step | up_deps=[%df_val, %f_val, %r0] | use=$mod_s0 | site=@(s0) cap=none fuel=(2,2,2,0,128,0) | sha3-256=0xb17b3a6ebb368de4
L14 %b_res : Int<64> = bal | up_deps=[%x_signed] | use=$mod_s0 | site=@(s0) cap=none fuel=(2,2,2,0,128,0) | sha3-256=0x47b46b8352bdcff9
L15 %f1 : Fuel = sub_chk | up_deps=[%f0] | use=$mod_s0 | site=@(s0) cap=none fuel=(2,2,2,0,128,0) | sha3-256=0x3050bebcdc9222a8
EXIT=0
```

### 6. `target/release/qnlangc-stage0 expose-full-demo`
```
=== Qn Full Exposure (audit): $is_exact_int ===
Ev: Proved + ReceiptAttached (reconcile per bound) | wtc_bytes=209 steps=3 hyps=1 classical=false counterexample=false
Cards: 4 | Receipt chain: verified (records=1)
Receipt module link: unpinned (legacy receipt without qir_sha3)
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
S1 rule=rewrite_qbypass prems=[0] goal="6 = 3 * 2 + 0" | why=automated decision step ? no rationale note attached
S2 rule=refl prems=[1] goal="div_qr(6, 2).rem = 0" | why=automated decision step ? no rationale note attached
--- Receipt Chain (audit) ---
record alg=sha3-256 prev=0x0000000000000000000000000000000000000000000000000000000000000000 digest=0x080b1d6e3ae37818aa92d5175fc2314d95267a7ae5681f16f0c505fd5dfd15ff sig=local-unsigned id=0 name=eval_examples_exact dialect=local warmup=1 N=5 outcome=Val min_ms=0.0020 p50_ms=0.0020 p99_ms=0.0020 max_ms=0.0020 var=0.000000 energy_J=NOT_AVAILABLE pmu_misses=NOT_AVAILABLE
Honest Boundaries:
- Author why= notes are non-hashed and non-verified prose.
- Deductive proof holds within model assumptions; Goedel/Richardson limits apply.
EXIT=0
```

## Diff vs `origin/main`

`git -c core.autocrlf=false diff --ignore-cr-at-eol --numstat origin/main -- src/src/module.rs src/src/exposer.rs src/src/main.rs` (EXIT=0):
```
119	0	src/src/exposer.rs
2	2	src/src/main.rs
71	20	src/src/module.rs
```

## Files Created / Updated
- Updated `src/src/module.rs`
- Updated `src/src/exposer.rs`
- Updated `src/src/main.rs`
- Updated `logs/2026-12-29_stage0-m28a-module-manifest.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/module.rs`, `src/src/exposer.rs`, `src/src/main.rs`, `logs/2026-12-29_stage0-m28a-module-manifest.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** 8c66a46fbeefd2d118622a67e10fa227ce817bff
