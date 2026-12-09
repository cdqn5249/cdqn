---
layout: page
title: QnIR T123 full frame-live-value f_max parity
description: Enforce the profile-declared f_max over the callee's full frame live-value count in both Rust and Python, with falsifiable --eval-cbor parity fixtures
nav_exclude: true
---

# T123 — Full frame-live-value `f_max` enforcement (Rust == Python)

- Date: 2026-12-09.
- Baseline: `143be30a1a749f1d7890122e6af84e11c91eed1e` (`main == origin/main`, clean; T122 sealed).
- Scope (F19 QnIR-only, explicitly unfrozen): `src/qnir/` (Rust validator, interpreter, tests, fixtures), `src/qnir-py/qnir_ref.py`, `docs/logs/qnir/` (this receipt + `index.md`), `docs/logs/CONTEXT_BOOT.md` (refreshed from verified receipts). No `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/dcc_profile.md`, glossary, or `docs/index.md`. No commit or push.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `docs/qnir_calls.md:80–230` (§8.3 frame live values, §8.6 K6c), `src/qnir/src/{calls,interp,main,bhat}.rs`, `src/qnir-py/qnir_ref.py`, `docs/logs/qnir/index.md`.

## Finding

`docs/qnir_calls.md:87` bounds **frame live values** by `F_max` (with `C_max·F_max = 512`); K6c (`:217`) declares a callee with more than `F_max` live values statically illegal. The implementation checked only the declared callee `argc` (`calls.rs::calls_ok_with_limits`, `interp.rs` `argc > 64`, Python `qnir_ref.py:1774`) — a lower bound. Under `make_sids` / Python's `Machine.__init__` the frame binds one static id per block argument plus one per value-defining instruction, so a one-argument callee can declare arbitrarily many locals, all live in its own instance context (§8.3). `:89` records this as an open hardening item.

Falsification baseline (before the fix): the four new fixtures below all decoded and were admitted by both artifacts — `t123_calls_live65_reject.cbor` (`B_hat = 296`, Python `EXIT=0`) and `t123_strict_live33_reject.cbor` (`B_hat = 168`, Python `EXIT=0`) proved the gap.

## Fix

- `calls.rs`: added `is_defining_tag` (the §2.4/P10 defining-tag set, matching Rust `make_sids` and Python `DEFINING`) and `frame_live_values(stream, argc, allow_ext)`, which walks a callee's encoded blocks and counts block-0 `argc` + later block-argument arities + defining instruction ids. `calls_ok_with_limits(depth, max_frame_live, c_max, f_max)` now checks the full live count.
- `main.rs` (`--eval-cbor`): the largest declared callee frame live-value count replaces `max_argc` at the static gateway; violations are `REJECTION_BY_GATEWAY`.
- `interp.rs`: `Machine` precomputes `callee_live` from the already-derived dense sids and the `OP_CALL` runtime backstop checks the resolved profile's `f_max` over `argc` and the full live count (typed `EXPRESSION_TOO_COMPLEX`).
- `qnir_ref.py`: `frame_live_values(blocks, argc)` mirrors the Rust walker; `calls_ok_with_limits`, `eval_cbor`, `Machine.__init__` (`callee_live`) and `do_OP_CALL` mirror the same rules.

`bhat.rs` edge counting, the charges, K1–K6 derivation, and all frozen corpus bytes are untouched.

## Falsifiable Rust==Python parity tests

Four text `.cbor.b64` fixtures under `src/qnir/tests/fixtures/`. Every callee declares `argc = 1`; only the number of defining locals changes. `src/qnir/tests/t123_frame_live_fmax_parity.rs` runs `--eval-cbor` in both artifacts and compares the typed `outcome:`/`cause:` lines byte-for-byte.

| Fixture | Profile | `f_max` | frame live | Expected status |
|---|---|---:|---:|---|
| `t123_calls_live64_ok.cbor` | `qir-prof-ext-calls-1` | 64 | 64 | `SUCCESS` |
| `t123_calls_live65_reject.cbor` | `qir-prof-ext-calls-1` | 64 | 65 | `REJECTION_BY_GATEWAY` |
| `t123_strict_live32_ok.cbor` | `qir-prof-strict-1` | 32 | 32 | `SUCCESS` |
| `t123_strict_live33_reject.cbor` | `qir-prof-strict-1` | 32 | 33 | `REJECTION_BY_GATEWAY` |

The `> f_max` cases were admitted before the fix and are refused identically by both artifacts after it; the `== f_max` cases still succeed. The `f_max = 32` boundary proves the ceiling is profile-declared, not a hardcoded 64.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | baseline `git rev-parse HEAD` / `origin/main` at `143be30` | both `143be30…`; clean | 0 | not timed |
| SUCCESS | read-only `D(Task)` preflight of the nine required files | complete | 0 | not timed |
| SUCCESS | generator produced four callee envelopes (Python `cbor_encode`) | 4935/5007/2628/2700 B | 0 | not timed |
| SUCCESS | pre-fix Python `--eval-cbor` on all four fixtures | all four admitted — defect reproduced | 0 | not timed |
| FAILURE | attempt 1 of `CARGO_INCREMENTAL=0 cargo test --offline -q` | compile error `E0308`: `arity` is `usize` in `frame_live_values` | 101 | 4.07 s |
| SUCCESS | repair: cast `arity as u64` | — | 0 | not timed |
| FAILURE | attempt 2 of the same cargo test | new unit test's hand-built second stream was malformed (`unknown type tag`); product tests 26/27 | 101 | 4.48 s |
| SUCCESS | repair: encode block 1's two declared bounds as four words each | — | 0 | not timed |
| SUCCESS | final `CARGO_INCREMENTAL=0 cargo test --offline -q` (90 s cap) | **61/61** (57 baseline + 4 new) | 0 | 9.3 s / 3.83 s rerun |
| SUCCESS | `cargo test --offline -q --test t123_frame_live_fmax_parity` | **2/2**, Rust==Python typed status on all four fixtures | 0 | 0.58 s |
| SUCCESS | Python `--eval-cbor` on the four fixtures | 64/65/32/33 → SUCCESS/REJECT/SUCCESS/REJECT, typed `REJECTION_BY_GATEWAY` | 0 / 1 / 0 / 1 | 0.19 / 0.12 / 0.13 / 0.13 s |
| SUCCESS | decode the four fixtures and print `argc` / `frame_live_values` | all four `argc = 1`; live = 64 / 65 / 32 / 33 under profiles 64 / 64 / 32 / 32 | 0 | not timed |
| SUCCESS | `cargo run --offline -q --manifest-path src/qnir/Cargo.toml -- docs/qnir_goldens.md` | 84/84 declared seed, all suites PASS | 0 | 4.92 s |
| SUCCESS | `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` | 84/84; E `5a438424…15da`, trace `369ada2b…5866` | 0 | 0.54 s |
| SUCCESS | Rust `--fixture K`/`C`/`B`/`F27`/`F6` | all five PASS | 0 each | 0.40–0.46 s each |
| SUCCESS | Python `--fixture K`/`C`/`B`/`F27`/`F6` | all five PASS; fixture blocks byte-identical to Rust | 0 each | not timed |
| SUCCESS | read-only `cargo test --offline -q --test calls` in `src/qnlangc` | **5/5**, source untouched | 0 | 0.7 s |
| SUCCESS | `git diff --check` / scope check via `git status -s`, `git diff --stat` | EXIT=0; only the four in-scope source files + five new QnIR test/fixture files + three in-scope docs | 0 | not timed |

No `UNDECIDABLE` events. All processes were awaited. The two `FAILURE` rows are transient defects in the new code under construction (a type mismatch and a malformed hand-built test stream), both repaired in the same task; neither is a product-level unresolved failure.

## Frozen artifacts

84/84 corpus both artifacts; `E = 5a438424…15da`, trace root `369ada2b…5866`; K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, F27/F6 verdicts unchanged (fixture blocks byte-identical between Rust and Python). QnIR `[PENDING]`, QnLang `[PENDING]`. No commit or push.
