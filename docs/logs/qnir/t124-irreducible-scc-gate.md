---
layout: page
title: QnIR T124 irreducible and multi-entry cyclic SCC gate
description: Refuse irreducible and multi-entry cyclic SCCs in bhat and bhat_scc identically in Rust and Python, with falsifiable qir-enc-5 parity fixtures
nav_exclude: true
---

# T124 — Irreducible and multi-entry cyclic SCC gate (Rust == Python)

- Date: 2026-12-09.
- Baseline: `0157749da28ac1e427e948c7700ced01ab6585a6` (`main == origin/main`, clean; T123 sealed).
- Scope (F19 QnIR-only, explicitly unfrozen): `src/qnir/` (Rust `bhat` + tests/fixtures), `src/qnir-py/qnir_ref.py`, `docs/logs/qnir/` (this receipt + `index.md`), `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/dcc_profile.md`, glossary, or `docs/index.md`. No commit or push.
- Pre-read: `docs/qnir_bootstrap.md:80–134` (§9.4 SCC-additive `B_hat`, open hardening item at `:97`), `src/qnir/src/bhat.rs` (`block_graph`, `back_edges`, `tarjan`, `scc_dp_states`, `bhat_scc`, `b_hat`, unit tests), `src/qnir/src/interp.rs` dispatch (`interp.rs:1104–1107`), `src/qnir-py/qnir_ref.py` mirrors, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`.

## Finding

§9.4 admits the SCC-additive bound on every decomposition Tarjan produces, with no reducibility test (`docs/qnir_bootstrap.md:97` records the gating as an open Step-6.3 hardening item). Two defect shapes were reproduced before the fix:

| Fixture | Pre-fix Rust (`--eval-cbor`, enc-5) | Pre-fix Python |
|---|---|---|
| `t124_multi_entry_irreducible` (entries 1+2 into cycle {1,2}) | `B_hat = 40`, `SUCCESS`, `Work(E)=36`, `n=4`, EXIT=0 | `EVAL_FAIL AttributeError: 'NoneType' object has no attribute 'items'`, EXIT=1 |
| `t124_single_entry_inner_irreducible` (entry 1 into {1,2,3}; inner cycle 2↔3 has no dominator back-edge) | `B_hat = 52`, `EXPRESSION_TOO_COMPLEX` (`trip ceiling exceeded`), `n=6`, EXIT=0 | same `EVAL_FAIL AttributeError`, EXIT=1 |
| `t124_reducible_multi_edge_header` (two edges into same header 1) | `B_hat = 40`, `SUCCESS` | `B_hat = 40`, `SUCCESS` (identical) |

The multi-entry shape was silently admitted with a finite optimistic bound in Rust and crashed the Python DP outright; the inner-irreducible shape was admitted at 52 and only stopped by the runtime trip backstop. Neither is a certified `B_hat >= Work(E)` bound: cycle edges that are not dominator back-edges consume no trip budget and are absent from `scc_dp_states`.

## Fix

One shared predicate, mirrored line-for-line, applied in both `b_hat` (global, §3.4) and `b_hat_scc` (§9.4) **before** any DP table is allocated; a hit returns `None` (the existing typed admission refusal, `B_hat = null`, `EXPRESSION_TOO_COMPLEX`):

- Rust: `has_irreducible_cyclic_scc(n, edges, bes, comp)` in `src/qnir/src/bhat.rs` (after `tarjan`), called from `b_hat` (after the pre-DP `S_max` gate) and from `bhat_scc` (after the condensation is computed).
- Python: `_has_irreducible_cyclic_scc(n, edges, back, comp)` in `src/qnir-py/qnir_ref.py`, called from `b_hat` and `b_hat_scc` at the same points.

For each **cyclic** component (size > 1, or a self-edge):

1. **Distinct-entry test.** Collect the distinct target blocks of edges from outside the component, plus block 0 itself when the component contains it (the program entry). More than one distinct entry refuses. Multiple external edges into the *same* header count once and stay admitted.
2. **Residual-cycle test.** Kahn-peel (`O(|V|+|E|)`) the component's induced subgraph with all declared dominator back-edges removed. Any residue is a cycle no back-edge budgets — irreducible — and refuses. This catches the single-entry outer SCC whose inner cycle (2↔3 above) has no dominator edge, where the only back-edge is the outer 3→1.

Reducible sequential/nested loops (B4/B5), the self-loop header fixture, and every committed corpus program are single-entry with acyclic back-edge-removed residue, so their bounds are bit-for-bit unchanged. `scc_dp_states`, charges, K1–K6/B1–B6 derivations, and all fixture digests are untouched.

## Falsifiable Rust==Python parity tests

Three text `.cbor.b64` fixtures under `src/qnir/tests/fixtures/` (`qir-enc-5` / `qir-prof-ext-bootstrap-1`, entry-stream programs; generated with the Python reference's own `cbor_encode`). `src/qnir/tests/t124_irreducible_scc_parity.rs` runs `--eval-cbor` in both artifacts and compares the `B_hat`/`outcome:`/`cause:`/`Work(E)`/`n` lines byte-for-byte:

| Fixture | Post-fix typed status (identical in both) |
|---|---|
| `t124_multi_entry_irreducible.cbor` | `B_hat = null`, `outcome: EXPRESSION_TOO_COMPLEX`, `cause: admission refused: B_hat > W_budget` |
| `t124_single_entry_inner_irreducible.cbor` | same admission refusal |
| `t124_reducible_multi_edge_header.cbor` | `SUCCESS`, `B_hat = 40`, `Work(E) = 36`, `n = 4` (unchanged from pre-fix) |

Three Rust unit tests in `bhat.rs` (`t124_multi_entry_irreducible_scc_refused`, `t124_single_entry_inner_irreducible_cycle_refused`, `t124_reducible_multi_edge_single_header_admitted` → `Some(36)` both surrogates) pin the predicate directly.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | baseline `git rev-parse HEAD` / `origin/main` at `0157749`, clean status, `git diff --check` | clean | 0 | not timed |
| SUCCESS | read-only `D(Task)` preflight of the six required areas | complete | 0 | not timed |
| SUCCESS | pre-fix `--eval-cbor` on the three generated fixtures, Rust + Python | A: Rust 40/SUCCESS vs Python `EVAL_FAIL`; B: Rust 52/trip-exceeded vs Python `EVAL_FAIL`; C: 40/SUCCESS both — defect reproduced | 0/1, 0/1, 0/0 | not timed |
| SUCCESS | targeted `cargo test --offline -q --test t124_irreducible_scc_parity` | **3/3** | 0 | 8.31 s (incl. build) |
| SUCCESS | final `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnir`, 90 s cap) | **67/67** (61 baseline + 3 unit + 3 parity), EXIT=0 | 0 | 8.97 s |
| SUCCESS | `src/qnir/target/debug/qnir.exe docs/qnir_goldens.md` (Rust corpus) | 84/84, EXIT=0, `E = 5a438424…15da`, trace `369ada2b…5866` | 0 | 0.48 s |
| SUCCESS | `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` | 84/84 PASS, EXIT=0, same `E`/trace | 0 | 0.62 s |
| SUCCESS | Rust + Python `--fixture K`/`C`/`B`/`F27`/`F6` | all five PASS both artifacts; fixture blocks byte-identical Rust==Python | 0 each | 0.41–0.48 s each |
| SUCCESS | `cargo build --release --offline -q` (`src/qnir`) | current release binary for the read-only downstream check | 0 | 9.32 s |
| SUCCESS | read-only `cargo test --offline -q --test bootstrap` in `src/qnlangc` | **12/12**, source untouched | 0 | 4.32 s |
| SUCCESS | `git diff --check` / F19 scope (`git status -s`, `git diff --stat`) | EXIT=0; only `src/qnir/`, `src/qnir-py/`, `docs/logs/qnir/`, `docs/logs/CONTEXT_BOOT.md` | 0 | not timed |

No `FAILURE` events after implementation; no `UNDECIDABLE` events. All processes were awaited. The pre-fix table above is the falsification baseline (defect reproduced before any edit).

## Frozen artifacts

84/84 corpus both artifacts; `E = 5a438424…15da`, trace root `369ada2b…5866`; K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, F27/F6 verdicts unchanged (fixture blocks byte-identical between Rust and Python). 61→67 `src/qnir` tests all PASS; read-only `src/qnlangc --test bootstrap` 12/12. QnIR `[PENDING]`, QnLang `[PENDING]`. No commit or push.
