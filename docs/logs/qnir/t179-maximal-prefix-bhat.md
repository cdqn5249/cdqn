---
layout: page
title: QnIR T179 maximal-prefix B_hat DP
description: Implement the §3.4 draft.8.3.3 maximal-prefix B_hat value in Rust and Python (pruned-edge latch sinks in both DPs and the C-fixture DP), with ceiling-before-fuel latch attribution; goldens and K/B/F27/F6 unchanged, C1/C2 bounds 94 -> 106 U
nav_exclude: true
---

# T179 — Maximal-prefix `B_hat` DP (Rust == Python)

- Date: 2026-12-13.
- Baseline: `1abb6985f893c4b1c668f0bc2a76ead8e7512de2` (`main == origin/main`, clean; T178 sealed).
- Scope (F19 QnIR-only, explicitly unfrozen): `src/qnir/` (`bhat.rs`, `interp.rs`, `containers.rs` + new `tests/t179_maximal_prefix_bhat_parity.rs` and 4 fixtures), `src/qnir-py/qnir_ref.py`, `docs/logs/qnir/` (this receipt + `index.md`), `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc*`, no spec edits, no corpus/digest edits. Note: the QnLang compiler-side `lower.rs` bound estimator still prices exit paths only; loop-carrying Stage-2 programs are a follow-up parity item (Stage-1 seeds are straight-line and unaffected).

## Change

One value definition, implemented identically in Rust and Python per `docs/qnir_accounting.md` §3.4 draft.8.3.3: `B_hat(P) = g(P) + V(entry)` maximizing over **maximal trip-bounded prefixes** — a pruned `JMP`/`BR` latch terminates the prefix before the latch charge, a pruned `CLOAD`/`TBL_GET` miss edge terminates it after that instruction's charge; exit blocks price as before. S_max gates and the T124 reducibility refusal are untouched.

- Rust: `bhat.rs` global `val`/`in_block_continue` (`Edge::Refused` now yields the priced prefix `total - terminator_charge`; CLOAD miss refused contributes 0 beyond the block prefix), SCC `Local::val`/`cont` (pruned in-SCC edge = terminal Halt-keyed exit with the prefix, merged by the existing max joins), new `terminator_charge` helper; module doc updated.
- Python: `b_hat` `val` (edge returns refused/ok; identical candidate rules), `bhat_scc` `flow` gains the latch charge and `val`/`cont` emit the same terminal prefixes, `bhat_c` mirror.
- Latch attribution (`interp.rs` run loop + Python mirror): for edge instructions (`JMP`/`BR`), the trip-ceiling check now precedes the fuel pre-check, so a latch attempt at the reserve boundary reports the typed cause `trip ceiling exceeded` instead of `fuel exhausted`. Completed transitions never exceed the maximal-prefix bound; the backstop still fires for non-edge instructions overrunning the reserve (defect witness F27 unchanged).

## Fixture consequences

- `C1`/`C2`: abstract DP (`bhat_c`, both artifacts) now prices `106 U` (full body + second-entry prefix to the latch, latch excluded); expectations updated `94 -> 106` in `containers.rs`/`qnir_ref.py`, `spec_ok` additionally requires the amended `106 U` note. `Work(E) = 94`, outcomes, roots, digests unchanged.
- Self-loop unit test (`bhat.rs`): a pure `JMP`-to-self block under trip ceiling 1 now has the finite maximal prefix `20 + 4 = 24 U` in both DPs (was `None` under exit-only) — expectation updated with rationale.
- All other fixture bounds unchanged (K, C3–C6, B, F27, F6 verified below); all 51 X golden vectors compute identical bounds under both semantics (T178 probe: 0 changed).

## Tests

- **New parity fixtures** (`t179_maximal_prefix_bhat_parity.rs`, 4 `.cbor.b64`): scalar control (`B_hat = 68`, `Work(E) = 64`, SUCCESS), scalar variant (`B_hat = Work(E) = 68`, `EXPRESSION_TOO_COMPLEX` / `trip ceiling exceeded` — second body completes inside the bound), multi-branch control (`B_hat = 84`, `Work(E) = 72`, SUCCESS), multi-branch variant (`B_hat = Work(E) = 84`, trip-ceiling rejection). Rust==Python key lines identical in all four.
- **Updated unit test**: `infinite_jmp_zero_loop_priced_by_maximal_prefix` (`Some(24)` in both DPs).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Baseline verify `1abb698` clean + pre-reads (§3.4 draft.8.3.3, §7.6 draft.34.2, `bhat.rs`, `qnir_ref.py` DPs, fixture assertions) | complete | 0 | <60 s |
| SUCCESS | Debug build after DP edits | clean | 0 | 3.8 s |
| SUCCESS | Fixture sanity (both artifacts on 4 t179 fixtures + T176 scalar/C1 envelopes) | 68/84 bounds, trip-ceiling causes, parity | 0 | <10 s |
| SUCCESS | `cargo test --offline -q --test t179_maximal_prefix_bhat_parity` | **4/4** | 0 | 1.0 s |
| FAILURE | attempt 1 full `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnir`, 90 s cap) | `infinite_jmp_zero_loop_is_refused_not_charged_gateway` expected `None`, maximal-prefix prices `Some(24)` | 101 | 2.9 s |
| SUCCESS | attempt 2 same full command (test expectation updated with rationale) | **92/92** | 0 | 11.4 s |
| SUCCESS | `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` | 84/84 PASS, `E = 5a438424…15da`, trace `369ada2b…5866` | 0 | 0.5 s |
| SUCCESS | Python `--fixture K/C/B/F27/F6` (goldens path) | all PASS; C1/C2 lines `B_hat=106 U Work(E)=94 U n=16 … OK` | 0 | <10 s |
| SUCCESS | `cargo build --release --offline -q` (`src/qnir`) | current release binary | 0 | 9.8 s |
| SUCCESS | `git diff --check` / F19 scope (`git status -s`) | EXIT=0; only `src/qnir/`, `src/qnir-py/`, `docs/logs/qnir/`, `docs/logs/CONTEXT_BOOT.md` (`src/qnlangc*` clean) | 0 | — |

No `UNDECIDABLE` events. All processes awaited. The one `FAILURE` row is the superseded exit-only unit expectation, updated in-task with its rationale.

## Frozen artifacts

84/84 corpus both artifacts; `E = 5a438424…15da`, trace root `369ada2b…5866`, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, F27/F6 unchanged (C1/C2 `Work(E)`/roots/outcomes unchanged; only their static `B_hat` moves `94 -> 106 U` per draft.34.2). QnIR `[PENDING]`, QnLang `[PENDING]`.
