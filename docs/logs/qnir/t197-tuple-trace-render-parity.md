---
layout: page
title: QnIR T197 OP_TUPLE / non-int trace-render parity (A4, Rust out=none)
description: Rust trace-render fallback aligned to Python _out_summary (non-int/undefined defining results render out=none, never a silent out=0); new a4 tuple/field and zoom parity fixtures assert byte-identical trace lines with no normalization; 84/84 corpus, E, trace root 369ada2b...5866, and K/C/B/F27/F6 unchanged; read-only qnlangc stage2 pipeline/dynemit PASS
nav_exclude: true
---

# T197 — OP_TUPLE / non-int trace-render parity (A4)

- Date: 2026-12-14.
- Baseline: `6f6a3013874ba6cbdf0c0e75c4c217ab2715cfb0` (`main == origin/main`, clean; T196 Two-Layer Duration docs package sealed, 8 files).
- Scope (Tier-1 / F19 strict): `src/qnir/src/interp.rs` (trace-render fallback only), new `src/qnir/tests/a4_tuple_trace_render_parity.rs`, new `src/qnir/tests/fixtures/a4_tuple_field.cbor.b64` and `a4_zoom_const.cbor.b64`, this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc*` (read-only test runs only), `src/qnir-py/*`, `docs/qnir*.md`, `docs/qnir_goldens.md`, `docs/index.md`, glossary. **Stopped uncommitted for review.**
- Pre-read: A4 read-only preflight (this session); `interp.rs` out-summary fallback and `ref_int`; Python `_out_summary`/`_int_at`; conformance five agreement points; commitments trace-root binding (the root binds canonical records, not transcript text); T85/T77 no-silent-0 adjudications; the T193 stage2 normalization workaround sites.

## Changes

- **Code (Rust only):** the `out_summary` fallback in `src/qnir/src/interp.rs` rendered a defining result via `ref_int(...).unwrap_or(0)`, so any non-integer result (tuple, zoom) or undefined sid silently rendered `out=0`. It now renders the integer value on `Ok` and `none` on `Err`, matching Python `_out_summary` and Rust's own non-defining branch. No transition rule, record encoding, charge, or bound changes: `out=` is transcript text only and never enters a canonical record.
- **Fixtures (new, text `.cbor.b64`):** canonical `qir-enc-5` / `qir-prof-ext-bootstrap-1` envelopes generated with the committed Python value/instruction encoders and round-trip re-encode verified. `a4_tuple_field`: CONST zoom, CONST 7, CONST 9, TUPLE at sid 3, FIELD idx 1 (value 9), EMIT, HALT (`SUCCESS`, `Work(E) = 48 U`). `a4_zoom_const`: two zoom CONSTs then HALT (`SUCCESS`). The leading zoom CONST places the genuine non-int branch at sid 3 (sid != 0); see the sid-0 residual below.
- **Test (new):** `a4_tuple_trace_render_parity.rs` drives `CARGO_BIN_EXE_qnir` and `python qnir_ref.py --eval-cbor` on both fixtures and asserts byte-identical `trace[` lines with **no normalization**, `out=none` on `op=TUPLE(3)` and on both zoom CONST lines, `out=9` on FIELD, and identical key lines including the `qir-trace-root-1` line.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Step-1 seal verify: fetch, `HEAD == origin/main == 6f6a301`, `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty, `reset --hard origin/main`, clean | T196 sealed (8-file docs package) | 0 | <5 s |
| SUCCESS | Pre-fix dual-binary probe on a4 fixtures | divergence exactly on non-int lines (TUPLE sid3, zoom CONSTs: Rust `out=0` vs Python `out=none`); all other fields byte-identical | 0 | <5 s |
| SUCCESS | `cargo test --offline -q --test a4_tuple_trace_render_parity` (src/qnir) | 2/2 passed | 0 | 4.08 s (incl. compile; 0.31 s test time) |
| SUCCESS | `CARGO_INCREMENTAL=0 cargo test --offline -q` (src/qnir, 90 s cap) | 108/108 passed (106 prior + 2 new), 22 suites | 0 | 8.4 s |
| SUCCESS | `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` | PASS 84/84; `E = 5a438424...15da`; trace root `369ada2b...5866` | 0 | 0.51 s |
| SUCCESS | `qnir.exe docs/qnir_goldens.md` (debug, rebuilt) + `--fixture K/C/B/F27/F6` both artifacts | PASS 84/84 both; K/C/B/F27/F6 PASS both; E and trace root unchanged | 0 | 0.45 s |
| SUCCESS | `cargo build --release --offline` (src/qnir) | finished | 0 | 9.61 s |
| FAILURE | First read-only stage2 run after LF-normalizing ALL CRLF Stage-1 seeds | 5/5 pipeline tests failed on `E_DIGEST_MISMATCH` for `types.qnl` (declared pin is the CRLF digest `be1e5d89...`, LF form `50c1960d...` diverges) | 101 | 0.08 s |
| SUCCESS | Corrected normalization (lexer/parser/emit LF; types stays CRLF per its pin) + `cargo test --offline -q --test stage2_pipeline_seed` (src/qnlangc, read-only, 150 s cap) | 5/5 passed | 0 | 76.14 s test time |
| SUCCESS | `cargo test --offline -q --test stage2_dynemit` (src/qnlangc, read-only, 240 s cap) | 16/16 passed | 0 | 166.60 s test time |
| SUCCESS | Restore Stage-1 CRLF checkout form (`git checkout` lexer/parser/emit) | all 8 seed digests/CRLF counts byte-identical to pre-run record; `git status` clean under `src/qnlangc*` | 0 | <5 s |

One `FAILURE` event: the first stage2 attempt failed on the `types.qnl` import-digest pin because the normalization set wrongly included `types.qnl` (its declared digest is the CRLF form, unlike lexer/parser/emit whose pins are LF). Restoring CRLF for `types.qnl` only fixed the setup; no code changed for that event. No `UNDECIDABLE` events. The Python-fallback direction was not needed: both stage2 suites pass against the Rust fix, so `src/qnir-py/*` is untouched.

## Frozen artifacts

84/84 corpus, `E = 5a438424...15da` (n = 336), run trace root `369ada2b...5866`, and K/C/B/F27/F6 verdicts unchanged in both artifacts. The Rust implementation-identity line changes by construction (source bytes changed); Python identity unchanged. Stage-1 seed digests untouched (see restore event). QnIR `[PENDING]`, QnLang `[PENDING]`.

## Residuals carried

- **Sid-0 rendering divergence (discovered in-task, not fixed here):** Python `_out_summary` guards with `if sid:`, so the defining instruction at static id 0 renders `none` even for an integer result, while Rust renders the value. Corpus and qnlangc envelopes reserve entry sids (args/callees), so this only surfaces on standalone envelopes whose first defining instruction is sid 0 with an integer result. Fixing it is a one-line Python guard change (`sid` truthiness to an explicit presence check) and belongs to a separate QnIR task that edits `src/qnir-py/*`; the a4 fixtures are deliberately shaped so the genuine non-int branch is exercised at sid 3.
- **T193 normalization now redundant:** the `out=X` rewrite on TUPLE lines in `stage2_dynemit.rs`/`stage2_pipeline_seed.rs` may now be removed, but that is a `src/qnlangc*` cleanup outside F19 scope for this task; both suites pass with it in place.
- **No normative `out=` rule exists:** conformance agreement points exclude transcript text and the trace root binds records, not text. The rendering chosen here follows the T85/T77 no-silent-0 principle; declaring a normative rendering in `docs/qnir_semantics.md` would be a separate docs task.
- **T195 remains reserved** for `Q(2:if)`/`Q(match)`/`Q(break)` structured control (next after T197).
