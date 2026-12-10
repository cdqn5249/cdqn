---
layout: page
title: QnLang T150 linear OP_CALL container args/returns (rtag = 2) in qnlangc
description: Admit scalar-element linear containers across calls by affine move, emit exact rtag=2 signatures in callee block-0/key-9/OP_CALL ret_bnds, and fix the anchor-flush patch desync the new shapes exposed
nav_exclude: true
---

# T150 — Linear `Q(array)`/`Q(table)` `OP_CALL` args & returns (`rtag = 2`) in `qnlangc`

- Date: 2026-12-10.
- Baseline: `602e9ae542de633d205a96cbd411fc71689174ff` (`main == origin/main`, clean; T149 sealed).
- Scope (F19 QnLang-only): `src/qnlangc/src/{gates,lower,qtype}.rs`, `src/qnlangc/tests/{t56_safety_gates,t55_fold_paths,call_containers}.rs` (new), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: Stage-1 sources (disk-only LF normalization during the final gate, CRLF restored; status clean), `src/qnir*`, `docs/qnir_calls.md` (§8.2.1 is the implemented text), other specs.
- Pre-read (incl. §2 lineage lookup): T149 receipt + §8.2.1 wire layout; `t132` (declaring-scope affine `consumed`); `gates.rs` affine section + `is_container_ty`; `lower.rs` callee/call emission; `t56_safety_gates.rs`/`t55_fold_paths.rs` existing rejection assertions.

## Change

- **Gates (`gates.rs`):** `E_UNSUPPORTED_CALL_CONTAINER` is lifted for admissible shapes — top-level `Q(array)`/`Q(table)` with `cap(N)`, N>=1, whose element/key/value types resolve to known scalars (`container_call_admissible`); nested containers and non-scalar elements stay fail-closed with the same diagnostic. Affine modeling: container-typed callee parameters are registered linear-owned in the callee scope (must be consumed or tail-returned, else `E_AFFINE_MISSING_DROP`; tail-return transfers via a synthetic `__ret` consumption); container arguments at user calls are consuming moves in the caller's declaring scope (duplicate pass -> `E_AFFINE_DOUBLE_CONSUME`, post-call borrow -> `E_AFFINE_USE_AFTER_CONSUME`, moved args need no caller drop); container-typed call results are fresh linear binds requiring consumption (existing bind registration).
- **Lowering (`lower.rs`, `qtype.rs`):** `sig_words_for_ty` emits exact §8.2.1 layouts — array `[2,1,cap,elem_bnd]`, table `[2,2,cap,key_bnd,val_bnd]` with `INT_POS` bound encodings — in callee block-0 `arg_bnds` (now `Vec<Vec<u64>>` signature words), key-9 `arg_bnds`/`ret_bnds`, and caller `OP_CALL` `ret_bnds` (scalar returns keep the legacy `bnd(hi)`/`bnd(1)` bytes bit-for-bit). Container metadata flows through the existing `types`/`refs` maps, so `ARR_LEN`/`ARR_GET`/`ARR_SET`/`TBL_GET`/`TBL_SET` and `B_hat` work across boundaries under both targets.
- **Incidental latent bug fixed (`note_target_word`):** pending branch patches recorded buffer-relative indices, but anchor CONSTs are flushed into entry block 0 at callee-emission start, desyncing every later entry-block patch by the anchor length (8 words) whenever a program has callees + an entry branch (load/loop/fold/match). Exposed by the new call-then-load shapes (CMP lo word overwritten with a block id -> `E_WIRE_MISMATCH`). Pending indices are now absolute in-block; the already-placed immediate branch writes the buffer. Programs without callees are byte-identical (prefix length 0).

## Tests

- `t56_safety_gates.rs`: `containers_cannot_cross…` rewritten as `scalar_element_containers_cross_calls_unsupported_shapes_stay_closed` — scalar-element array/table params + array return admitted (owned params/returns still missing-drop-checked); nested-array and tuple-element params still `E_UNSUPPORTED_CALL_CONTAINER`.
- `t55_fold_paths.rs`: `array_typed_pattern_parameter_is_rejected_statically` -> `array_typed_pattern_parameter_moves_by_value` — admission, post-move drop = double-consume, callee borrow-only = missing-drop.
- New `call_containers.rs` (4 tests): array pass/mutate/return (len 3 + elem 30 = 33), table pass/update/return via caller `Q(load)` (=42), callee consumes arg returns scalar (=10) — all Rust==Python parity + `B_hat` agreement under both targets; gate negatives (use-after-move, duplicate arg, callee missing-drop, caller missing-drop on return) each asserting the diagnostic and no `.cbor` written via CLI.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| FAILURE | targeted `--test t56_safety_gates --test calls --test call_containers` try 1 | `E_AFFINE_MISSING_DROP` ×2: user calls record name `"call"` (fname in args[0]) so move arm never fired; tail-return resolved in pattern scope missed body-local binds (body scope = next minted scope) | 101 | 1.5 s |
| SUCCESS | targeted try 2 (effective-name + body-scope fixes) | t56/calls green; table parity failed `E_WIRE_MISMATCH unknown opcode tag` — patch-desync bug above (bisect probes isolated it: any OP_CALL before an entry load) | 101 | 0.44 s |
| SUCCESS | patch-index fix; targeted try 3 | **13/13** (t56 4, calls 5, call_containers 4) | 0 | 2.0 s |
| FAILURE | full gate run 1 | `t55_fold_paths::array_typed_pattern_parameter_is_rejected_statically` stale pre-T150 expectation only (all other suites passed before fail-fast abort) | 101 | 643.86 s |
| SUCCESS | test updated to move semantics; full gate run 2 (900 s cap) | **157/157** (153 + 4 new) | 0 | 633.66 s |
| SUCCESS | Stage-1 CRLF restored (checkout); `git diff --check`; forbidden paths clean | EXIT=0; only `src/qnlangc/` + logs | 0 | not timed |

Each failure was diagnosed from exact diagnostics/traces (the patch desync via indexed word dumps + scalar/container bisect probes). All processes awaited; exit codes captured unmasked. No `UNDECIDABLE` events.

## Frozen artifacts

Stage-1 contents/pins untouched. No scalar-call envelope byte changed (scalar ret/arg signature paths preserved; patch fix is a no-op when no callee flush precedes, verified by the full suite incl. `boot_loop`/`qchem` pins). `src/qnlangc` **157/157**. QnIR `[PENDING]`, QnLang `[PENDING]`. Sealed by the T150 commit recorded in `git log` (no self-hash amend).
