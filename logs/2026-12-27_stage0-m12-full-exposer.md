# Task Log: 2026-12-27_stage0-m12-full-exposer

- **Task ID:** 2026-12-27_stage0-m12-full-exposer
- **Date:** 2026-12-27
- **Scope:** stage0-m12-full-exposer
- **Goal:** Add full deterministic exposer sheet uniting per-Qn cards, verified `QNL\0WTC` proof step trees, and `QNL:RCP:1` receipt statistics per Spec 10 v2.

## Build & Test (exact results)
- `cargo test`: `running 42 tests`, all `ok`, `test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s` — **0 warnings**
- `cargo build --release`: `Finished release profile [optimized] target(s)` — **0 warnings**
- Fix within 2 retries: exercised `render_full_summary` in non-test build to clear 1 release dead_code warning. No edits to restricted files.

## `expose-full-demo` output (exact)
```
=== Qn Full Exposure (audit): $is_exact_int ===
Ev: Proved + ReceiptAttached (reconcile per bound) | wtc_bytes=209 steps=3 hyps=1 classical=false counterexample=false
Cards: 4 | Receipt chain: verified (records=1)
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
record alg=sha3-256 prev=0x0000000000000000000000000000000000000000000000000000000000000000 digest=0x080b1d6e3ae37818aa92d5175fc2314d95267a7ae5681f16f0c505fd5dfd15ff sig=local-unsigned id=0 name=eval_examples_exact dialect=local warmup=1 N=5 outcome=Val min_ms=0.0020 p50_ms=0.0020 p99_ms=0.0020 max_ms=0.0020 var=0.000000 energy_J=NOT_AVAILABLE pmu_misses=NOT_AVAILABLE
Honest Boundaries:
- Author why= notes are non-hashed and non-verified prose.
- Deductive proof holds within model assumptions; Goedel/Richardson limits apply.
```

## Files Created / Updated
- Created `src/src/expose_full.rs` (UTF-8, no BOM; `render_full_summary`/`render_full_audit`, `rule_name`, receipt chain status, exact no-rationale fallback, 2 unit tests)
- Updated `src/src/main.rs` (`mod expose_full;`, `expose-full-demo` arm, usage line)
- Created `logs/2026-12-27_stage0-m12-full-exposer.md`
- Updated `logs/index.md`
- `src/target/` and `receipts/` NOT pushed.

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/expose_full.rs`, `src/src/main.rs`, `logs/index.md`, `logs/2026-12-27_stage0-m12-full-exposer.md`.

## Status
- **Status:** DONE
- **Commit:** 72125741eb5ecfd9eb74790f7e0ef33f5e8c03d0
