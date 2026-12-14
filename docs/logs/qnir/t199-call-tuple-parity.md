---
layout: page
title: QnIR T199 OP_CALL/OP_RET tuple boundary parity and Python sid-0 trace guard
description: rtag=3 tuple arguments bind at OP_CALL and sole/packed tuple returns bind at OP_RET symmetrically in Rust and Python per qnir_calls draft.36.10 (rtag=4 zoom boundaries rejected identically), plus the Python _out_summary sid-0 presence fix; 84/84 corpus, E, trace root, and K/C/B/F27/F6 unchanged
nav_exclude: true
---

# T199 — OP_CALL/OP_RET tuple boundary parity (Option A)

- Date: 2026-12-14.
- Baseline: `b0ccc010affae4cd5da283d0a3d2fb5d2fb43038` (`main == origin/main`, clean; T198 sealed).
- Scope (Tier-1 / F19 strict): `docs/qnir_calls.md` (draft.36.10), `src/qnir/src/interp.rs`, `src/qnir-py/qnir_ref.py`, new `src/qnir/tests/t199_call_tuple_and_sid0.rs`, new `src/qnir/tests/fixtures/t199_*.cbor.b64` (9 fixtures), this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc*` (read-only stage2 sanity runs only), `docs/qnlang*`, `docs/qnir_goldens.md`, `docs/index.md`, glossary. **Stopped uncommitted for review.**
- Pre-read: `docs/qnir_calls.md` §8.2/§8.2.1/§8.7; Rust `dec_bound_sig`/`check_arg_value`/`Exec::Call`/`Exec::Ret`/`Transfer::Ret`; Python mirrors (`dec_bound_sig`, `do_OP_CALL`, `do_OP_RET`, step-loop ret handling, `_out_summary`); qnlangc call-site sig emission (read-only, follow-up T200).

## Design

- **Tuple arguments (`rtag = 3`) bind at `OP_CALL`** in both artifacts: the non-container argument loop dispatches on the declared key-9 signature — `rtag = 1` keeps the legacy `ref_int`/`_int_at` path byte-for-byte, `rtag = 3` reads the full value and validates it with the existing intra-frame rule (`check_arg_value` (3,Tuple) / Python tuple-shape check), minting the tuple into the callee's positional block-0 sid; any other scalar rtag (zoom 4, container-form 5) rejects `EXPRESSION_TOO_COMPLEX` at the binding transition. Missing/out-of-range declared signatures keep the legacy integer tolerance.
- **`OP_RET` packing (§8.2 P10, specified but previously unimplemented).** Sole container move-back and the multi-container-signature rejection are unchanged and run first. Then: `retc >= 2` validates each member against its `ret_bnds` entry (rtag-1 members integer-bound-checked, rtag-3 members tuple-checked, undeclared members read unchecked) and packs one `TAG_TUPLE` bound at the caller's `ret_sid`; a sole rtag-3 return binds the tuple value; a sole rtag-4/5 return rejects. The sole-scalar path is byte-identical legacy (`ref_int` of the first ref, mint iff `val <= ret_bound`, extra refs ignored) — a new `Transfer::RetValue` in Rust / `"retvalue"` transfer in Python carries only the tuple/packed cases and mints unconditionally after frame restore.
- **Zoom stays rejected** at every boundary in both artifacts (decode admits the sig; binding rejects), now declared normatively in §8.2.1 draft.36.10.
- **Python sid-0 guard.** `_out_summary` keyed on sid truthiness, so a defining instruction at sid 0 (first instruction of an offset-less stream) rendered `none` while Rust rendered its integer (T197 residual). The fix keys on defining-op membership (`op in DEFINING`): Machine injects `sid=0` placeholders for non-defining insns, so dict presence alone would wrongly render HALT/OP_RET lines with the sid-0 value — both failure shapes were observed live during development (below) before the DEFINING-keyed guard landed. `out=` is transcript text only (never a record field), so records/P1/E/trace-root are untouched by construction.
- **Spec:** `docs/qnir_calls.md` draft.36.10 — §8.2.1 tuple-boundary amendment (admission, validation, packing, zoom rejection, frozen-byte statement), §8.7 implemented bullet, front-matter bump. Zero new term includes (3/3 bijection preserved).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `b0ccc01` clean + pre-reads (calls spec, both binding paths, sid injection sites, qnlangc sig emission read-only) | complete | 0 | <300 s |
| FAILURE | Targeted `--test t199_call_tuple_and_sid0` try 1 (first sid-guard form: `"sid" in ins` presence) | 7/8: Python rendered `out=7` on OP_RET and `out=42` on HALT lines (injected placeholder sid 0 read as a defining id) while post hashes matched | 101 | 1.58 s |
| SUCCESS | Guard corrected to defining-op membership + re-run | **8/8** (tuple arg, sole tuple ret, scalar+scalar pack, scalar+tuple pack, zoom arg/ret rejections, mismatched arg/ret sigs, sid-0 trace) | 0 | 0.65 s |
| SUCCESS | `CARGO_INCREMENTAL=0 cargo test --offline -q` (src/qnir, 90 s cap) | **116/116** (108 prior + 8 new) | 0 | 15.77 s |
| SUCCESS | `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` + Rust corpus replay | PASS **84/84** both; `E = 5a438424...15da`; trace root `369ada2b...5866` | 0 | 0.48 s |
| SUCCESS | `--fixture K/C/B/F27/F6` both artifacts | PASS all (K 6/6, C 8/8, B 6/6, F27, F6) | 0 | <5 s |
| SUCCESS | `cargo build --release --offline` (src/qnir) | finished | 0 | 9.63 s |
| SUCCESS | Read-only stage2 sanity (src/qnlangc, zero edits): `--test stage2_pipeline_seed` (150 s cap) | **5/5** | 0 | 76.20 s test time |
| SUCCESS | Read-only stage2 sanity: `--test stage2_dynemit` (240 s cap) | **16/16** | 0 | 166.05 s test time |
| SUCCESS | Stage-1 cleanliness after sanity (no disk normalization was needed — stage2 harnesses copy+normalize their own temp seeds) | `src/qnlangc*` git-diff empty; seed digests/CRLF counts byte-identical | 0 | — |
| SUCCESS | Hygiene: `git diff --check`; qnir_calls bijection 3/3; backticks even; dollar 0 in docs; no BOM; boot ≤ 40 lines | EXIT=0 | 0 | — |

One `FAILURE` event: the first sid-guard form keyed on dict presence, which the Machine's placeholder `sid=0` injection for non-defining insns defeats — diagnosed from the exact trace lines (post-state hashes identical, only `out=` text diverged) and corrected to defining-op membership before the passing run. A second, fixture-side iteration is recorded honestly: the zoom-arg fixture originally declared rtag=4 at callee block-0, which both decoders reject at *decode* (`EVAL_FAIL`, pre-existing parity class); the fixture was reshaped to exercise the runtime binding rejection (key-9 rtag=4, block-0 rtag=1), matching the T199 dispatch path. No `UNDECIDABLE` events. All processes awaited; exit codes captured unmasked.

## Frozen artifacts

84/84 corpus, `E = 5a438424...15da` (n = 336), run trace root `369ada2b...5866`, K/C/B/F27/F6 verdicts unchanged in both artifacts (no committed vector exercises tuple frame-boundary values — they rejected before this wave). Implementation-identity lines move by construction (source bytes). QnIR `[PENDING]`, QnLang `[PENDING]`.

## Residuals carried

- **T200 (qnlangc, separate F19 scope):** emit rtag=3 arg/ret signatures (key-9, block-0, call-site `retc`/rets) and multi-return call lowering so tuple parameters/returns from QnLang execute end-to-end instead of fataling opaquely; gates already admit the types.
- Zoom boundary values remain rejected by design (draft.36.10 declares it); zoom *returns* through multi-member packing reject the same way.
- Multi-return member bound exceedance rejects typed at `OP_RET` (new surface); the legacy sole-scalar silent no-mint above `ret_bound` is preserved exactly.
