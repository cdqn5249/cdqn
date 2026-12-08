---
layout: page
title: T112 — QType::Contract delegation and target-aware Gate 14
description: Fix qnlangc contract bound erasure, work-budget vs s_max confusion, and qir-enc-5 SCC-additive admission with falsifiable tests
nav_exclude: true
---

# T112 — `QType::Contract` delegation and target-aware Gate 14

- Date: 2026-12-08.
- Baseline: `d5d1b888f316a81b1f37998300084d56888e2b92` (`main == origin/main`, `git diff HEAD --stat` empty; T111 sealed).
- Scope (F19 strict): edit/create ONLY `src/qnlangc/src/{qtype,gates,main}.rs`, `src/qnlangc/tests/{qtype,dcc_profile}.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnlangc/src/{ast,parser,modules,exposer,lower}.rs`, `src/qnlangc-stage1/`, `src/qnir*`, `src/qnir-py/`, `docs/*.md` outside these logs. No commit or push.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `src/qnlangc/src/{qtype,gates,main,dcc}.rs`, `src/qnlangc/tests/{qtype,dcc_profile,bootstrap}.rs`.

## Changes

1. `src/qnlangc/src/qtype.rs` — `resolve(env)` now threads one visited set through `resolve_with_seen` and recurses into `Contract { base, items }`, so `T![...]` resolves aliases inside the suffix and a contract alias cycle still fails closed. `bound_hi`, `range`, and `is_known_scalar` delegate to `base`, matching the pre-existing `tuple_fields`/`array_parts` delegation.
2. `src/qnlangc/src/gates.rs` — `check` is preserved as the Cartesian `qir-enc-4` entry point; new `check_with_target(p, source, target)` selects the SCC-additive Gate-14 loop-state sum only for `qir-enc-5`. `loop_state_count` multiplies nested `(trip+1)` sites inside one root SCC and sums disjoint root groups; Cartesian keeps the original `∏(trip+1)` path unchanged. Gate 2 resolves contract/alias types before reading the declared `Qm[lo..hi]` interval (`declared_qm`), so a contract suffix no longer erases the bound. Gate 14 now checks `![budget(W U)]` against `f.dcc.work_budget` **only when `Some`** — never against the `S_max` state count; `lower.rs` remains the `B_hat <= declared budget` authority.
3. `src/qnlangc/src/main.rs` — the three checker call sites (`:110` `--check`, `:178` `--expose`, `:222` `--emit-qir`) now call `gates::check_with_target(&prog, &src, target)`; `--check` parses `--target` through the existing `target_arg` and fails closed on an unknown target.
4. `src/qnlangc/tests/qtype.rs` — contract corpus expectations updated for `u64![...]`, new `bool![...]`, `Qm[...]![...]`; added `contract_base_alias_resolves_and_cycle_fails_closed` and `gate2_rejects_out_of_bounds_literal_into_contract_typed_qm` (out-of-range literal into `Qm[0..10]![budget(20 U)]` and alias `T![budget(20 U)]` rejected with `E_BOUND_OVERFLOW`, in-range control admitted).
5. `src/qnlangc/tests/dcc_profile.rs` — four falsifiable tests: 12 sequential `trip(1)` loops under `dcc_pure_1` pass `check_with_target(..., "qir-enc-5")` (`24 <= 1024`) and fail Cartesian `E_SMAX_OR_BUDGET` (`4096 > 1024`); nested `trip(32)` in `trip(32)` (`33·33 = 1089`) fails even under `qir-enc-5`; `![budget(5000 U)]` under `d` (`s_max = 4096`, `work_budget = None`) passes Gate 14; `work_budget` attenuation takes the minimum when declared.

## Verification (real exit codes, elapsed times)

- `CARGO_INCREMENTAL=0 cargo test --offline --test qtype`: **EXIT=0**, 6 s, **8/8** (first compile attempt hit `E0614` at `gates.rs:1212` — a dereference of an owned `usize` in the new AST walker — fixed in the same file; second attempt passed).
- `CARGO_INCREMENTAL=0 cargo test --offline --test dcc_profile`: **EXIT=0**, 3.2 s, **15/15**.
- `CARGO_INCREMENTAL=0 cargo test --offline --test bootstrap`: **EXIT=0**, 6.6 s, **9/9**.
- `git diff --check`: **EXIT=0** before the final gate.
- Final `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc`: first two runs failed only on Stage-1 digest pins (`E_DIGEST_MISMATCH`) because `core.autocrlf=true` had restored CRLF working-tree bytes for `lexer.qnl`/`parser.qnl` while their pinned SHA-256 is over LF, and `types.qnl` is pinned over CRLF. Restored the sha-pinned working-tree endings (no tracked content change; `git status -s` clean for `src/qnlangc-stage1/`), then the final run: **EXIT=0**, **512.8 s** (< 600 s cap), **116/116** (110 baseline + 2 qtype + 4 dcc_profile).
- Read-only `src/qnir` `CARGO_INCREMENTAL=0 cargo test --offline -q`: **EXIT=0**, 11 s, **48/48**. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md`: **EXIT=0**, 0.9 s, `result: PASS` **84/84**, `E = 5a438424…15da`, run root `369ada2b…5866`; K/C/B/F27/F6 unchanged.

## Frozen artifacts

No golden, QnIR fixture, encoding byte, charge, or profile number changed. `QnIR [PENDING]` and `QnLang [PENDING]` stand; no commit or push made.

## Source `git diff --stat` at report time

```
 src/qnlangc/src/gates.rs         | 171 +++++++++++++++++++++++++++++++++++----
 src/qnlangc/src/main.rs          |  13 ++-
 src/qnlangc/src/qtype.rs         |  63 +++++++--------
 src/qnlangc/tests/dcc_profile.rs |  66 ++++++++++++++-
 src/qnlangc/tests/qtype.rs       |  93 ++++++++++++++++-----
 5 files changed, 334 insertions(+), 72 deletions(-)
```
