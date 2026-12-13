---
layout: page
title: QnIR T177 max block arity F_max enforcement
description: Extend static and runtime F_max validation to every callee block (max_b arity(b) <= f_max) in Rust and Python, closing the T176 non-entry-block bypass; golden corpus unchanged
nav_exclude: true
---

# T177 — `max_b arity(b) <= f_max` across all callee blocks (Rust == Python)

- Date: 2026-12-13.
- Baseline: `fa4ea838af76fa0ba0343cd7283b7d118f520621` (`main == origin/main`, clean; T175 sealed; T176 read-only preflight confirmed the bypass).
- Scope (F19 QnIR-only, explicitly unfrozen for T177): `src/qnir/` (`calls.rs`/`main.rs`/`interp.rs` + new `tests/t177_non_entry_block_arity_parity.rs` and 3 fixtures), `src/qnir-py/qnir_ref.py`, `docs/logs/qnir/` (this receipt + `index.md`), `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc*`, no spec edits (`qnir_calls.md` etc. untouched), no corpus/digest edits.

## Finding (T176, confirmed by probe)

The static `F_max` metric was `max(peak_live, block0 argc)` in both artifacts (Rust `main.rs` via `calls::frame_peak_live` + `argc`; Python gateway `max(frame_live_values(cb, argc), argc)`), and `bind_edge_args` had no `f_max` cap. A callee with `argc = 1` executing `JMP B1(a0 x65)` (`arity(B1) = 65`, dead args so peak liveness = 1) passed static validation and bound 65 entries into `active_args` at runtime under `f_max = 64` — `SUCCESS` in both artifacts (probe `B_hat = Work(E) = 44 U`).

## Change

One metric, implemented identically in Rust and Python: the callee term is `max(peak_live, max_b arity(b))` over **all** decoded callee blocks (block 0's `argc` is subsumed), compared as `<= f_max` at the gateway (`REJECTION_BY_GATEWAY` on exceedance). Runtime defense in depth at two further points, same formula:

- Rust: new `calls::max_block_arity` stream walker (`calls.rs`); `main.rs` gateway folds it into `max_frame_live`; `Machine` init folds `max_b arity(b)` into `callee_live` (OP_CALL backstop); `bind_edge_args` rejects `tsids.len() > profile.f_max` for entry and callee blocks alike (`interp.rs`).
- Python: gateway folds `max(b["arity"] for b in cb)` into the metric (`qnir_ref.py` eval_cbor); `callee_live.append` folds the same max; `bind_edge_args` rejects `len(values) > profile["f_max"]`.

Charges, `B_hat`/`bhat_scc`, liveness (`frame_live_values`/`peak_live_values`), and all fixture derivations are untouched. No golden-corpus callee declares a block arity above its profile `f_max`, so admission is unchanged there.

## Tests

- **New parity fixtures** (`tests/t177_non_entry_block_arity_parity.rs`, 3 `.cbor.b64`, hand-built envelopes): `t177_b1_arity65_reject` (calls profile, `arity(B1)=65 > 64` → `REJECTION_BY_GATEWAY` both — the T176 bypass closed), `t177_b1_arity64_ok` (boundary `arity == f_max` → `SUCCESS`, `B_hat = Work(E) = 44 U` both), `t177_strict_b1_arity33_reject` (`qir-prof-strict-1`, `arity=33 > 32` → gateway reject both). Rust==Python key lines identical (outcome/cause/`B_hat`/`Work(E)`/`n`); note the pre-existing CLI asymmetry that Python exits 1 where Rust exits 0 on gateway rejection (unchanged by T177, present for all gateway rejects) — parity is asserted on outcome lines, per the t127/t149 convention.
- **Unit test** (`calls.rs`): `max_block_arity` over a two-block stream returns the non-entry 65; single-block stream returns its `argc`.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Baseline verify `fa4ea838` clean + pre-reads (`calls.rs`, `main.rs:2167-2194`, `interp.rs` bind/backstop, `qnir_ref.py` mirrors, t127 receipt, boot) | complete | 0 | <30 s |
| FAILURE | attempt 1 build (`cargo build --offline`) | `E0308` — `take_count` returns `usize` in new walker | 101 | 2 s |
| SUCCESS | fix cast `argc as u64`; rebuild debug | clean | 0 | 3.9 s |
| SUCCESS | fixture sanity (both artifacts, `--eval-cbor --budget 100000`) | reject 65 / success 64 (`B_hat=Work=44`) / reject strict 33, Rust==Python | 0 | <10 s |
| SUCCESS | `cargo test --offline -q --test t177_non_entry_block_arity_parity` | **3/3** | 0 | 1.1 s |
| SUCCESS | full `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnir`, 90 s cap) | **88/88** (incl. K/C/B fixture tests + new unit test) | 0 | 13.9 s |
| SUCCESS | `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` | 84/84 PASS, `E = 5a438424…15da`, trace `369ada2b…5866` | 0 | 0.5 s |
| SUCCESS | `cargo build --release --offline -q` (`src/qnir`) | current release binary | 0 | 9.4 s |
| SUCCESS | `git diff --check` / F19 scope (`git status -s`) | EXIT=0; only `src/qnir/`, `src/qnir-py/`, `docs/logs/qnir/`, `docs/logs/CONTEXT_BOOT.md` (`src/qnlangc*` clean) | 0 | — |

No `UNDECIDABLE` events. The one `FAILURE` row is a transient type-cast error in the new walker, caught by the compiler and repaired in-task. All processes awaited.

## Frozen artifacts

84/84 corpus both artifacts; `E = 5a438424…15da`, trace root `369ada2b…5866`, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, F27/F6 unchanged (full-suite fixture tests green). QnIR `[PENDING]`, QnLang `[PENDING]`. Normative spec text (`qnir_calls.md` §8.3 metric wording) is unchanged by this task and should be synced by a later dedicated docs task.
