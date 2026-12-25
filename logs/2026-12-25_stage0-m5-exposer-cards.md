# Task Log: 2026-12-25_stage0-m5-exposer-cards

- **Task ID:** 2026-12-25_stage0-m5-exposer-cards
- **Date:** 2026-12-25
- **Scope:** stage0-m5-exposer-cards
- **Goal:** Add deterministic per-Qn card extractor and `summary`/`audit` exposer renderer (Spec 10 v1), with length-prefixed SHA3-256 card hashes excluding `why=` and `#`.

## `cargo test` (exact summary)
- `running 18 tests`
- All 18 passed (`exposer::tests::exposes_all_three_examples`, `why_and_comments_do_not_change_card_hashes`, `changing_op_changes_card_hash`, plus 15 prior M1–M4 tests).
- `test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`
- Warnings: 0

## `expose` outputs (exact)
### `cargo run --release -- expose ..\examples\01_div_qr_exact_int.qnl audit`
```
=== Qn Exposure (summary): $is_exact_int ===
Ev: Unproved (source QNL:SRC:1 carries no kernel witness)
Nodes (per-Qn cards): 4
Rationale [author note, non-verified]: Inside Q, p/q is an integer iff remainder r is 0; den of 0 halts Trap(DivByZero)
Honest Boundaries:
- Static card view only; runtime silicon bounds require *.qnl.receipt.
- No proof witness attached; Ev stays Unproved.
--- Per-Qn Cards (audit) ---
L9 %z : Int<64> = lit | up_deps=[none] | use=$cpu | site=@(s0) cap=none fuel=(1,1,1,0,64,0) | sha3-256=0x0866a5bd798e0b34
L10 %q,%r : Int<64>, Int<64> = div_qr | up_deps=[%den, %num] | use=$cpu | site=@(s0) cap=none fuel=(1,1,1,0,64,0) | sha3-256=0x3792fb42d0763d18
L11 %ok : Bool = cmp_eq | up_deps=[%r, %z] | use=$cpu | site=@(s0) cap=none fuel=(1,1,1,0,64,0) | sha3-256=0x37f6f2f36ec014fc
L12 %f1 : Fuel = sub_chk | up_deps=[%f0] | use=$cpu | site=@(s0) cap=none fuel=(1,1,1,0,64,0) | sha3-256=0x09f71ae475080b56
```
### `cargo run --release -- expose ..\examples\02_exact_real_refine_e.qnl summary`
- `=== Qn Exposure (summary): $check_e_gt ===`; `Ev: Unproved`; `Nodes (per-Qn cards): 12`; rationale note preserved; Honest Boundaries listed.
### `cargo run --release -- expose ..\examples\03_tensor_share_loop.qnl audit`
- `=== Qn Exposure (summary): $accum_and_share ===`; `Ev: Unproved`; `Nodes (per-Qn cards): 9`; 9 per-Qn cards with `sha3-256=0x...` digests.

## Files Created / Updated
- Created `src/src/exposer.rs` (UTF-8, no BOM; template expansion, `→_dep` extraction, non-hashed `why=`/`#`, 3 unit tests)
- Updated `src/src/main.rs` (`mod exposer;`, `expose <path.qnl> [summary|audit]` arm, usage line)
- Created `logs/2026-12-25_stage0-m5-exposer-cards.md`
- Updated `logs/index.md`
- `src/target/` and `receipts/` NOT pushed.

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `src/src/exposer.rs`, `src/src/main.rs`, `logs/index.md`, `logs/2026-12-25_stage0-m5-exposer-cards.md`.

## Status
- **Status:** DONE
- **Commit:** 78c333f39f3e3b4fa42ba53318075432029367bd
