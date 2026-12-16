---
layout: page
title: QnIR T217 recursive rtag=3 validation and R-series spec clarifications
description: Recursive rtag=3 tuple validation rejecting nested Zoom at OP_CALL, OP_RET, and intra-frame edges, key-9/block-0 rtag=3 agreement, and QnIR R-series spec clarifications R1-R3 and R5-R12 in Rust and Python; R4 reserve decomposition deferred; src/qnir 125/125
nav_exclude: true
---

# T217 — Recursive `rtag = 3` validation and R-series clarifications

- Date: 2026-12-15.
- Baseline: `5431a1e1948e00d6385dbb4ddda0da352ae5558b` (`main == origin/main`, clean; T216 sealed).
- Scope (Tier-1 / F19 strict): `src/qnir/src/interp.rs`, `src/qnir-py/qnir_ref.py`, new `src/qnir/tests/t217_rtag3_nested_zoom.rs`, new `src/qnir/tests/fixtures/t217_*.cbor.b64` (5 fixtures), `docs/qnir_calls.md` (draft.36.12), `docs/qnir_bootstrap.md` (draft.37.4), `docs/qnir_accounting.md` (draft.8.3.4), `docs/qnir_containers.md` (draft.34.5), `docs/qnir_semantics.md` (draft.8.5.5), this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc*`, `src/qnlangc-stage1/*`, `docs/qnlang*`, `docs/simemp.md`, `docs/boc.md`, `docs/dcc_profile.md`, `docs/qphy.md`, `docs/qnir_goldens.md`, `docs/index.md`, `README.md`, glossary. **Stopped uncommitted for review.**

## Step-0 findings

- Exact R1-R12 items were read from the sealed v0.9 archive and matched to `docs/logs/qnlang/t216-aireview-v09-triage.md`. Baseline hygiene on the five QnIR docs was clean: every `terms_used` set equalled its distinct `term.html` include set, dollar count 0, backtick parity even, no BOM.
- Key-9/block-0 probe: the T199 `t199_tuple_arg` fixture and a freshly qnlangc-compiled T200-style tuple-parameter envelope both declare the identical decoded signature at key-9 and block-0: scalar `rtag = 3` with bound word `18446744073709551615`. The agreement extension therefore uses exact decoded-list equality for container-bearing or tuple-bearing callees and breaks no valid T199/T200 program.
- Pre-fix fixture probes: nested-zoom at `OP_CALL`, `OP_RET`, and the intra-frame edge were all `SUCCESS` before the change, as was the patched key-9/block-0 bound-word mismatch. The deeply nested scalar tuple was and remains `SUCCESS`.

## Design and changes

- Rust `check_arg_value`: the `rtag = 3` arm now recursively requires every tuple member to be `Int` or a valid nested tuple; any other member at any depth, including `Zoom`, returns the typed `EXPRESSION_TOO_COMPLEX` fatal. The scalar bound word magnitude remains ignored after decode, for T199/T200 compatibility.
- Python mirror: `_tuple_arg_ok` requires a top-level tuple and recursively validates members through `_tuple_member_ok`; all four former outer-tag-only sites (block-edge binding, `OP_CALL` argument, packed `OP_RET` member, sole tuple return) now use it. The existing T199 mismatched-signature case exposed and verified the top-level tuple requirement during the selected-suite run.
- Key-9/block-0 agreement: both artifacts now apply the static `K6a` check when key-9 `arg_bnds` contains a container signature or an `rtag = 3` signature. Pure `rtag = 1` legacy tolerance is unchanged. The mismatch fixture surfaces the established identical `EVAL_FAIL callee block-0 arg_bnds mismatch (K6a)` line in both artifacts.
- Spec clarifications: R3 recursive validation, `INT_POS` bound-word semantics, and agreement scope in `docs/qnir_calls.md` §8.2.1; R1 post-push `S3` frame-stack text in §8.3/K2; R2 static two-axis `QO-21` predicate in §8.4; R5 per-`sid` copy-on-write invalidation in `docs/qnir_semantics.md` §2.4; R6 `#call_sites` propagation in `docs/qnir_bootstrap.md` §9.4; R7 maximal-prefix implementation-status supersession in `docs/qnir_accounting.md` §3.4; R8 at-most-fourteen-words root-tuple qualification and R9 `B3`/T188 status in `docs/qnir_containers.md` §7.3.1/§7.6; R10 punctuation correction, R11 superseded QnLang-emission follow-up, and R12 scalar-only `bnd` word-count parenthetical in `docs/qnir_calls.md`.
- **R4 deferred:** the `B_callee_body + charge(OP_RET)` folding/reserve decomposition is unchanged in spec and code and is recorded here for a separate task.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Step-0 hygiene + T199/T200 key-9/block-0 probe | bijections equal; decoded `rtag = 3` signatures identical at both positions | 0 | <120 s |
| SUCCESS | Pre-fix dual-binary probes on generated fixtures | nested-zoom arg/ret/edge and signature mismatch `SUCCESS` pre-fix; deep scalar tuple `SUCCESS` | 0 | <180 s |
| SUCCESS | `cargo test --offline -q --test t217_rtag3_nested_zoom` | **5/5** (nested Zoom at call/return/edge rejects both artifacts; deep tuple binds with `ADD out=4`, exact trace parity; mismatch rejected both artifacts) | 0 | 1.12 s |
| SUCCESS | Selected parity suites (`t199`, `t217`, `t149`, `t188`, `t202`) | **34/34** across the five binaries | 0 | 2.33 s |
| SUCCESS | `cargo test --offline -q` (`src/qnir`) | **125/125** (120 prior + 5 new) | 0 | 21.67 s |
| SUCCESS | `cargo build --release --offline` (`src/qnir`) | finished | 0 | 9.94 s |
| SUCCESS | Rust corpus replay, release binary | PASS **84/84**; `E = 5a438424...15da`; run trace root `369ada2b...5866` | 0 | 0.13 s |
| SUCCESS | Rust `--fixture K/C/B/F27/F6` replay, release binary | PASS all five modes | 0 | 0.45 s total |
| SUCCESS | Python golden replay (`qnir_ref.py`) | PASS **84/84**; `E = 5a438424...15da`; run trace root `369ada2b...5866` | 0 | 0.56 s |
| SUCCESS | Read-only qnlangc cross-check against rebuilt release qnir (`t200_tuple_call_sigs`, `worked`, `loop_lowering`; `CARGO_INCREMENTAL=0`) | **29/29** (8 + 5 + 16); zero `src/qnlangc*` edits | 0 | 4.49 s |
| SUCCESS | Hygiene: exact `terms_used` bijections on all five QnIR docs; dollar 0 and even backticks in docs; no BOM; `git diff --check`; boot at most 40 lines | EXIT=0 | 0 | — |

No `FAILURE` or `UNDECIDABLE` events remain. All processes were awaited and exit codes captured unmasked.

## Frozen artifacts and residuals

The 84/84 corpus, `E = 5a438424...15da` (`n = 336`), run trace root `369ada2b...5866`, and K/C/B/F27/F6 verdicts are unchanged in both artifacts. Validation posts no charge and changes no encoding, fixture number, or committed byte outside the five new T217 fixtures. QnIR and QnLang remain `[PENDING]`.

Residuals carried: R4 maximal-prefix call-reserve decomposition remains deferred; container values packed inside tuples still use the pre-existing opaque-handle representation outside this validator's value-form reach; no QnLang, seed, golden, portal, README, or glossary change was made.
