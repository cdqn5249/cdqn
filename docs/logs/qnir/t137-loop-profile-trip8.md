---
layout: page
title: QnIR T137 qir-prof-loop-1 registration (trip_ceiling=8)
description: Register qir-prof-loop-1 identically in Rust and Python per dcc_profile v0.1.0-draft.4, with trip-traversal and pre-DP refusal parity fixtures
nav_exclude: true
---

# T137 — `qir-prof-loop-1` registration (`trip_ceiling = 8`)

- Date: 2026-12-10.
- Baseline: `4040b6acd5dd18e6fc686a63b0690c57272844be` (`main == origin/main`, clean; T136 sealed).
- Scope (F19 QnIR-only, explicitly unfrozen): `src/qnir/` (Rust `bhat.rs` registry + tests/fixtures), `src/qnir-py/qnir_ref.py`, `docs/logs/qnir/` (this receipt + `index.md`), `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc*` (T138 wires QnLang), no `docs/dcc_profile.md` change beyond the sealed T136 spec, no corpus/digest edits. No commit or push.
- Pre-read: `docs/dcc_profile.md` v0.1.0-draft.4 complete; lineage lookup per runbook §2 — `docs/logs/qnir/index.md` + receipts `t93` (registry), `t118` (multi-block callees), `t124` (SCC gating), `t127` (liveness); `src/qnir/src/{bhat,interp,main}.rs` (registry tuple, `profile_for_name`, `scc_dp_states`, runtime traversal check `interp.rs:2249`); `src/qnir-py/qnir_ref.py` (`profile_for_name`, DP checks, traversal check `:1966`); `docs/logs/CONTEXT_BOOT.md`.

## Change

The registry tuple in both artifacts gained a `trip_ceiling` field (all existing profiles carry `1`, unchanged), plus one additive entry identical in both:

- Rust (`src/qnir/src/bhat.rs` `profile_for_name`): `"qir-prof-loop-1" => (5, true, 4096, 8, 64, 8, "qir-prof-loop-1")`; `Profile.trip_ceiling` now comes from the tuple instead of the hardcoded `1`.
- Python (`profile_for_name` spec tuples): `"qir-prof-loop-1": (…, 4096, 8, 64, 8)` with `trip_ceiling` unpacked from the tuple.

Everything downstream already parameterized by `trip_ceiling` (global/SCC DP state bounds, runtime back-edge traversal counters in both interpreters) picks up `8` with no further code change. Unknown IDs still resolve to `None` → `REJECTION_BY_GATEWAY` in both.

## Falsifiable parity tests (`t137_loop_profile_parity.rs`, 4 `.cbor.b64` fixtures)

Entry-stream `qir-enc-5` loop: `B0` seeds counter/limit/one and jumps with the counter as a block argument; `B1` increments, compares, and branches back to itself (`argc`-style edge args) or out to `B2: HALT`.

| Fixture | Profile | Result (identical Rust==Python) |
|---|---|---|
| `t137_loop3_loop1_ok` (limit 3, 2 traversals) | loop-1 (trip 8) | `SUCCESS`, `B_hat=148`, `Work(E)=76`, `n=14` |
| `t137_loop10_loop1_trip_exceeded` (limit 10, 9 traversals needed) | loop-1 | `EXPRESSION_TOO_COMPLEX`, `cause: trip ceiling exceeded` on the 9th traversal |
| `t137_loop3_bootstrap_trip1_exceeded` (same loop) | bootstrap (trip 1) | `EXPRESSION_TOO_COMPLEX`, trip ceiling exceeded on the 2nd traversal, `B_hat=64` |
| `t137_nested4_loop1_predp_refused` (one SCC, 4 back-edges) | loop-1 | `B_hat=null` admission refusal (`(8+1)^4 x |SCC|` states > 4096) |

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Part 1 T136 seal to `4040b6a` (commit/push/fetch/reset, clean) | new HEAD `4040b6a…` | 0 | not timed |
| SUCCESS | read-only `D(Task)` + lineage lookup (spec, receipts, registry/runtime sites) | complete | 0 | not timed |
| SUCCESS | generator produced 4 fixtures; Python peaks/states printed | states 11/11/4, nested4 26246 > 4096 | 0 | not timed |
| SUCCESS | Python `--eval-cbor` on 4 fixtures | SUCCESS/trip-exceeded/trip-exceeded/pre-DP-null as designed | 0 | not timed |
| SUCCESS | targeted `cargo test --offline -q --test t137_loop_profile_parity` | **4/4** first attempt | 0 | 7.05 s |
| SUCCESS | full `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnir`, 90 s cap) | **76/76** (72 + 4) | 0 | 10.04 s |
| SUCCESS | `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` | 84/84 PASS, `E = 5a438424…15da`, trace `369ada2b…5866` | 0 | 0.6 s |
| SUCCESS | Rust + Python `--fixture K`/`C`/`B`/`F27`/`F6` | all PASS both; blocks byte-identical | 0 each | not timed |
| SUCCESS | `cargo build --release --offline -q` (`src/qnir`) | current release binary | 0 | 9.4 s |
| SUCCESS | `git diff --check` / F19 scope (`git status -s`, `git diff --stat`) | EXIT=0; only `src/qnir/`, `src/qnir-py/`, `docs/logs/qnir/`, `docs/logs/CONTEXT_BOOT.md` | 0 | not timed |

No `FAILURE` events; no `UNDECIDABLE` events. All processes awaited.

## Frozen artifacts

84/84 corpus both artifacts; `E = 5a438424…15da`, trace root `369ada2b…5866`, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, F27/F6 unchanged (fixture blocks byte-identical Rust==Python). All pre-existing profiles remain `trip_ceiling = 1`. QnIR `[PENDING]`, QnLang `[PENDING]`. No commit or push. T138 (QnLang `dcc.rs`/`canonical_ident` wiring) is next.
