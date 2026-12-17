---
layout: page
title: QnLang T259b DCC spec/code consistency alignment
description: Axiom-13 dcc_profile.md clarification (qnlangc d/dc/dcc0..4 flattening, field enforcement classification, dcc_loop_1 trip rules) plus dcc_profile invariant tests
nav_exclude: true
---

# T259b — DCC spec & code consistency alignment (QnLang-side)

- Date: 2026-12-17.
- Baseline: `e0273422d7cca6a6d6d0b3b1dcddb59b864cafe8` (`main == origin/main`, clean; T259a sealed).
- Scope (F19 strict): `docs/dcc_profile.md`, `src/qnlangc/tests/dcc_profile.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No edits to `src/qnir*`, `src/qnlangc-stage1/*`, `src/qnlangc/src/{gates,lower,parser,ast,main}.rs`, `docs/qnir*`, `docs/simemp.md`, `docs/boc.md`, `docs/index.md`, `README.md`, glossary.

## Changes

- `docs/dcc_profile.md` bumped to `v0.1.0-draft.12` (Axiom 13, additive). Added revision record (T259b) and explicit clarifications:
  - qnlangc flattening: `d/dc/dcc0..dcc1..dcc4` -> one baseline `DccProfile`; `qnir_name` emits only `qir-prof-ext-calls-1` or `qir-prof-ext-bootstrap-1` by target/bootstrap (qnlangc does not select/emit `qir-prof-golden-2` / `qir-prof-ext-containers-1` by Q(dcc) ident).
  - §2.1 field enforcement classification: every §2 field classified as `[QnIR-enforced]`, `[qnlangc-enforced]`, and/or `[declarative/uncalibrated]` (work_budget/telemetry shape-only in qnlangc; domains/opt_cap/leash_max/metabolic_cap declarative/pass-through; gateway/charge QnIR-enforced).
  - `dcc_loop_1` trip rule explicit: only loop profile has `trip_ceiling=8`; baseline/tight require `trip_ceiling=1`; `canonical_ident` discriminates before baseline branch; unregistered combinations fail closed.
- `src/qnlangc/tests/dcc_profile.rs`: added 3 invariant tests (`qnir_name_mapping_closed_five_states`, `closed_five_state_meet_is_commutative_and_closed`, `telemetry_composition_meet_and_attenuate_invariants`).
- No `src/qnlangc/src/dcc.rs` code change required (doc/code already aligned).

## Verification

- `CARGO_INCREMENTAL=0 cargo test --offline -q --test dcc_profile`: **23 passed, 0 failed**.
- `CARGO_INCREMENTAL=0 cargo test --offline -q --test t203_check_parity`: **5 passed, 0 failed**.
- `CARGO_INCREMENTAL=0 cargo test --offline -q --test t210_telemetry`: **6 passed, 0 failed**.
- `docs/dcc_profile.md` hygiene: `$`=0, backticks even, 0 `term.html` includes, no BOM.
- `git diff --check` EXIT=0. Stop uncommitted for review.