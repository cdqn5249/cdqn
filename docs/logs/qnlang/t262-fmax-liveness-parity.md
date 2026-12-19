---
layout: page
title: QnLang T262 fail-closed F_max/callee gateway parity and finalized-words CFG liveness
description: T262 Rust/Python QnIR F_max and callee gateway fail-closed parity plus qnlangc finalized-words CFG liveness, with full sequential §4.1 gate
nav_exclude: true
---

# T262 - Fail-closed F_max/callee gateway parity and finalized-words CFG liveness

- Date: 2026-12-19.
- Baseline: `786b669dba0818ce63f7af2389a5609eddc81563` (`main == origin/main`, clean; T261 sealed).
- Scope (F19 strict): edited `src/qnir/src/main.rs`, `src/qnir-py/qnir_ref.py`, `src/qnlangc/src/lower.rs`; created `src/qnir/tests/t262_fmax_gateway_parity.rs`, `src/qnlangc/tests/t262_lower_fmax_parity.rs`, and this receipt; appended T262 rows to `docs/logs/qnlang/index.md` and `docs/logs/qnir/index.md`; refreshed `docs/logs/CONTEXT_BOOT.md`. No edits to `src/qnlangc-stage1/*`, `src/qnlangc-stage2/*`, pre-T262 tests/fixtures, `src/qnir/src/insn.rs`, `README.md`, `_config.yml`, glossary, or `OPENCODE_RUNBOOK.md`; no `Qnv2/` or `docs/v2/` created; no new glossary slugs or `{% include term.html %}` tags; QnIR/QnLang remain `[PENDING]`.

## 1) D(Task) preflight, lineage, and DCC + dependency impact gate

Historical-receipt lineage lookup (`docs/logs/{qnlang,qnir}/index.md`): T261 receipt `docs/logs/qnlang/t261-stage2-v2-lexer.md` §8 documents the residual `lower.rs:3411` `debug_assert` panic on a callee call inside a BR-lowered fold; T262 fixes that compiler edge together with the QnIR gateway F_max/callee fail-closed defects. The earlier T262 implementation attempt was stopped by the Hard 2-Try STOP Gate after two targeted failures (wrong container-signature expected word sequence with a spurious leading zero; Python probe expected `seen == [1]` when `eval_cbor` calls `frame_live_values` twice yielding `[1, 1]`); all source edits were reverted, both new test files deleted, release rebuilt, and the tree was clean at `786b669`. No prior T262 receipt was sealed.

- **Governing DCC profile and checked fields.** `dcc_loop_1` (`qir-prof-loop-1`) with `--target qir-enc-5`: `enc_max = 5`, `trip_ceiling = 8`, `s_max = 4096`, `c_max = 8`, `f_max = 64`, `may_emit = true`. The gateway F_max check uses these profile fields (`profile.c_max`, `profile.f_max`, `profile.may_emit`); no profile/registry entry changed. Telemetry/calibration: static gate counts only; no wall-clock inside gates.
- **Upstream inputs / downstream consumers / coupling.** QnIR envelope wire decoder (`insn.rs`, read-only) -> Rust gateway (`src/qnir/src/main.rs`) and Python reference gateway (`src/qnir-py/qnir_ref.py`) -> parity tests; qnlangc lowering (`src/qnlangc/src/lower.rs`) finalized block words -> `peak_live` CFG liveness -> emitted `f_max_metrics` -> QnIR execution and tests. Coupling points hardened: callee record shape/decode failures fail closed at the gateway with `REJECTION_BY_GATEWAY`; `argc` uses parsed signatures (64-byte `rtag=2` container signature = 1 arg); liveness recomputes uses/successors/fallback from finalized patched words.
- **Profile-parity / constraint impact.** `src/qnir/tests/t259_dcc_profile_parity.rs` and `src/qnlangc/tests/dcc_profile.rs` remain applicable and unchanged; both pass in the gate below (`src/qnir` 134/134; qnlangc `dcc_profile` 23/23). No profile/registry or constraint change.

## 2) Fixes

### `src/qnir/src/main.rs`
- `intent_has_emit` now returns `Result<bool, String>` and fails closed on malformed callee records (`!Array`, length != 4, non-UInt `callee_id`, non-Bytes `arg_bnds`/`ret_bnds`/`blocks`) or undecodable callee streams; `eval_cbor` maps errors to `outcome: REJECTION_BY_GATEWAY` / `cause: REJECTION_BY_GATEWAY` with `detail`.
- Removed silent `.unwrap_or()` / `.unwrap_or_default()` / fallback defaults in the gateway callee loop for `call_targets_all`, `frame_peak_live`, `max_block_arity`, `dec_bound_sigs`, and the entry target scan. Every malformed shape/decode/scan error prints `REJECTION_BY_GATEWAY` and returns; entry `call_targets` failure also rejects rather than defaulting to an empty target list.

### `src/qnir-py/qnir_ref.py`
- `eval_cbor` computes `argc = len(dec_bound_sigs(rec[1]))` (parsed signature count, fail-closed) instead of `len(rec[1]) // 32`; malformed streams or signature bytes print `REJECTION_BY_GATEWAY` and return 1 instead of silently substituting `cb = []` or `argc = 0`.
- `intent_has_emit` no longer swallows decode exceptions with `except Exception: continue`; callers map scan errors to `REJECTION_BY_GATEWAY` with `detail`.

### `src/qnlangc/src/lower.rs`
- `BlockOut` and `Emitter` carry `insn_spans: Vec<(usize, usize)>`; `Emitter::push` records each valid instruction's `(start, word_len)` span in the current block words, and `flush_block` offsets spans by the block's existing word base.
- `peak_live` recomputes `(uses, succ, fallback)` from finalized `b.words[start..start+len]` via `insn_uses_succ` instead of stale push-time `insn_uses`/`insn_succ`/`insn_fallback` metadata (forward target placeholders are patched by then).
- Replaced the `debug_assert!(em.pending_targets...)` panic with a hard fail-closed error: internal `run_inner` returns `Result<LowerResult, String>` and returns `Err` for any unresolved pending target at callee emission; the public `run` wrapper emits `ok = false`, `cbor = None`, and diagnostic `E_LOWERING_AMBIGUOUS`.

## 3) Tests added

### `src/qnir/tests/t262_fmax_gateway_parity.rs` (5 tests, zero skips, Python hard-asserted)
1. `enc5_callee_peak_over_fmax_rejected` - inline `qir-enc-5` / `qir-prof-loop-1` callee with peak > 64 rejects with `REJECTION_BY_GATEWAY` in Rust and Python with key-line parity.
2. `malformed_callee_stream_fails_closed` - inline malformed callee stream (`frame_peak_live` decode error) fails closed as `REJECTION_BY_GATEWAY`, never `SUCCESS`, both implementations with parity.
3. `malformed_callee_record_shape_rejected` - six inline malformed callee record shapes (`!Array`, wrong length, non-UInt `callee_id`, non-Bytes `arg_bnds`/`ret_bnds`/`blocks`) all reject in both; decode-stage shapes produce `E_WIRE_MISMATCH`, any gateway-reachable shape produces typed `REJECTION_BY_GATEWAY`; key-line parity asserted.
4. `non_entry_arity_over_fmax_rejected` - fixture `t177_b1_arity65_reject` (`max_arity 65 > f_max 64`) rejects with `REJECTION_BY_GATEWAY` in Rust and Python with parity.
5. `inline_container_sig_argc_parity` - inline deterministic `t149_arr_pass_return` CBOR (1041 bytes, 64-byte `rtag=2` container sig `arg_bnds`) verifies exact word sequence `[2, 1, 1, 1, 8, 1, 1, 255]`, both Rust and Python `SUCCESS`, and Python probe asserts `seen and all(a == 1 for a in seen)`.

### `src/qnlangc/tests/t262_lower_fmax_parity.rs` (3 tests, Python hard-asserted)
1. `if8_and_nested_if_callee_peak_parity` - `if8` and nested-if callees lower cleanly, QnIR accepts, lower `f_max_metrics` matches Python `frame_live_values` per callee, and all metrics <= 64.
2. `over_fmax_callee_rejected` - 65-bound callee fails lowering with `E_SMAX_OR_BUDGET` and no materialized CBOR.
3. `nested_if_statement_finalized_targets_clean` - nested-if statement callee with finalized forward targets lowers and evaluates with Rust/Python parity and no `E_LOWERING_AMBIGUOUS`.

## 4) Targeted verification

- `src/qnir`: `CARGO_INCREMENTAL=0 cargo build --release --offline` -> EXIT=0 (cached rebuild 0.08s); targeted `CARGO_INCREMENTAL=0 cargo test --offline -q --test t262_fmax_gateway_parity` -> 5 passed, 0 failed, 0 ignored, 1.92s, EXIT=0.
- `src/qnlangc`: `CARGO_INCREMENTAL=0 cargo test --offline -q --test t262_lower_fmax_parity` -> 3 passed, 0 failed, 0 ignored, 0.43s, EXIT=0.

## 5) Full sequential §4.1 gate

All commands run sequentially (never parallel), with `CARGO_INCREMENTAL=0` and `--offline`; qnlangc commands in `src/qnlangc`, QnIR command in `src/qnir`. Every shard was below the `300s` hard cap; C1a (`161.35s`) exceeded the `150s` target and is recorded WARN (single-test shard, under the calibrated `240s` row and `<300s` hard cap). Pre-build (not a shard): `cargo test --offline --no-run` -> EXIT=0, 27.98s.

| shard | lane | exact command (prefix `CARGO_INCREMENTAL=0`; workdir `src/qnlangc` unless noted) | tests | wall s | exit |
|---|---|---|---:|---:|---:|
| QNIR | Active Core | `cargo test --offline -q` (workdir `src/qnir`; 28 binaries) | 134 | 10.13 | 0 |
| A1 | Legacy Oracle | `cargo test --offline -q --test stage1_lexer` | 4 | 5.49 | 0 |
| A2 | Legacy Oracle | `cargo test --offline -q --test split` | 9 | 1.99 | 0 |
| A3 | Legacy Oracle | `cargo test --offline -q --test stage1_parser` | 6 | 34.33 | 0 |
| A4 | Legacy Oracle | `cargo test --offline -q --test stage1_emit` | 15 | 73.71 | 0 |
| B | Active Core | `cargo test --offline -q --test arrays --test bootstrap --test call_containers --test calls --test dcc_profile --test expose --test fold --test fold_lowering --test gates_scope_collision --test loop_lowering --test lower --test modules --test qtype --test stage2_v2_lexer --test t181_in_dp_folding --test t182_gate14_affine --test t192_fmax_peak --test t194_stubs_and_match_ns --test t195_if_match_control --test t198_break_and_module_if --test t200_tuple_call_sigs --test t203_check_parity --test t208_mayemit_drop --test t209_gate13_ast --test t210_telemetry --test t211_loop_exit_affine --test t218_store_dynamic_index --test t220_affine_tuple_grammar --test t233_gate4_promote_ast --test t234_gate5_no_proof_exemption --test t235_telemetry_composition --test t236_diag_guidance --test t237_both_arms_break --test t238_bypass_elision --test t239_p_gap --test t257_key9_callee_probe --test t262_lower_fmax_parity --test t55_fold_paths --test t56_safety_gates --test t60_cmp_ops --test t74_nested_call_bhat --test worked` (42 binaries; includes `stage2_v2_lexer` 5 tests and `t262_lower_fmax_parity` 3 tests) | 271 | 48.79 | 0 |
| C1a | Legacy Oracle | `cargo test --offline -q --test stage2_pipeline_seed -- pipeline_incomplete_bind_streams_fail_closed` | 1 | 161.35 | 0 |
| C1b | Legacy Oracle | `cargo test --offline -q --test stage2_pipeline_seed -- pipeline_lit200_byte_exact pipeline_bind_then_op_nodes_fail_closed pipeline_is_pure_library_and_existing_pins_untouched pipeline_overlong_stream_rejected_loudly` | 4 | 81.95 | 0 |
| C1c | Legacy Oracle | `cargo test --offline -q --test stage2_pipeline_seed -- pipeline_lit_zero_byte_exact pipeline_short_valid_parse_parity` | 2 | 101.04 | 0 |
| C1d | Legacy Oracle | `cargo test --offline -q --test stage2_pipeline_seed -- pipeline_neg42_byte_exact pipeline_add34_byte_exact pipeline_overflow_256_fails_closed_empty` | 3 | 137.76 | 0 |
| C1e | Legacy Oracle | `cargo test --offline -q --test stage2_pipeline_seed -- pipeline_add00_byte_exact pipeline_short_invalid_stream_sentinel_empty_parity` | 2 | 111.86 | 0 |
| C1f | Legacy Oracle | `cargo test --offline -q --test stage2_pipeline_seed -- pipeline_invalid_syntax_sentinel_empty_parity pipeline_sub_emit_program_fails_closed` | 2 | 83.28 | 0 |
| C1g | Legacy Oracle | `cargo test --offline -q --test stage2_pipeline_seed -- pipeline_long_add34_stream_byte_exact` | 1 | 81.56 | 0 |
| C2a | Legacy Oracle | `cargo test --offline -q --test stage2_dynemit -- dynemit_pipeline_e2e_lit_zero_byte_exact dynemit_lit_zero_byte_exact dynemit_add34_byte_exact dynemit_neg42_byte_exact dynemit_is_pure_library_and_existing_pins_untouched dynemit_pipeline_e2e_add34_byte_exact dynemit_mixed_sub_byte_exact` | 7 | 83.79 | 0 |
| C2b | Legacy Oracle | `cargo test --offline -q --test stage2_dynemit -- dynemit_pipeline_e2e_multi2_byte_exact dynemit_add00_byte_exact dynemit_add04_byte_exact dynemit_multi2_byte_exact dynemit_sentinel_bind_fails_closed_empty_frame dynemit_pipeline_e2e_sub94_byte_exact` | 6 | 75.06 | 0 |
| C2c | Legacy Oracle | `cargo test --offline -q --test stage2_dynemit -- dynemit_multi3_byte_exact dynemit_mixed_byte_exact dynemit_mul34_byte_exact dynemit_mul00_byte_exact dynemit_mixed_mul_byte_exact dynemit_four_binds_fail_closed_empty_frame dynemit_incomplete_bind_fails_closed_empty_frame dynemit_neg255_byte_exact dynemit_lit200_byte_exact dynemit_lit255_byte_exact dynemit_sub94_byte_exact dynemit_sub00_byte_exact dynemit_sub49_byte_exact dynemit_overlong_stream_rejected_loudly dynemit_callee1_fixed_527b_byte_exact` | 15 | 84.89 | 0 |

**Counts:** qnlangc total = 34 (A1..A4) + 271 (B) + 15 (C1a..C1g) + 28 (C2a..C2c) = **348 passed, 0 failed, 0 ignored, 0 dropped** across **48 test binaries** (42 B + 4 A + `stage2_pipeline_seed` + `stage2_dynemit`). QNIR = **134 passed, 0 failed, 0 ignored** across **28 test binaries**. Baseline-count basis: T261 sealed at `786b669` with qnlangc 345/345 and QnIR 129/129; T262 adds 3 `t262_lower_fmax_parity` tests -> 348/348 and 5 `t262_fmax_gateway_parity` tests -> 134/134. No test was filtered out, skipped, or double-counted; `stage2_v2_lexer` ran inside B (5 tests, listed once). Shard wall sum (a sum, not one command): qnlangc 1166.85s; QNIR + qnlangc = 1176.98s; including pre-build = 1204.96s. Only C1a exceeded the 150s target (WARN, 161.35s < 300s hard cap).

## 6) sha256sums

- `src/qnir/src/main.rs` (112704 bytes, CRLF working tree matching repo autocrlf, UTF-8, no BOM): `ab872f4eedbc4bc78db47f72141d4e41792543d0eb809ff6541bf12071065322`
- `src/qnir-py/qnir_ref.py` (199903 bytes, CRLF working tree, UTF-8, no BOM): `a5edfbb38e75ad12f03c285d961f8b9e1b08f02619973e517c1aa3750c22ea9c`
- `src/qnlangc/src/lower.rs` (179457 bytes, CRLF working tree, UTF-8, no BOM): `f9f3a86edf462aa675dab87b8d938689944f8987e6c562fb0fbe058d0f6d0a21`
- `src/qnir/tests/t262_fmax_gateway_parity.rs` (23318 bytes, LF, UTF-8, no BOM): `6b94ca5f5a067949483db7a8d20d1aa6611b80cbadd87b8e22cb21a253b5924b`
- `src/qnlangc/tests/t262_lower_fmax_parity.rs` (8326 bytes, LF, UTF-8, no BOM): `47eb934df69adb9dedbc80ba116a78b37ffe6276b49c676984d3ef24955fb25e`
- This receipt's own final sha256 cannot be embedded in itself; it is reported in the closing/seal report and is stable once written. `git diff --check` and staged `git diff --cached --check` both EXIT=0.

## 7) Residuals

- Malformed callee record shapes are rejected at the read-only wire decoder (`src/qnir/src/insn.rs` / Python `decode_envelope`) as `E_WIRE_MISMATCH` before the gateway; both gateways additionally fail closed with typed `REJECTION_BY_GATEWAY` if a malformed shape or stream reaches them. Test 3 accepts either typed rejection with key-line parity.
- C1a remains a single-test shard over the 150s target (WARN, 161.35s < 300s hard cap).
- No `Qnv2/` or `docs/v2/` files created; frozen Stage-1 seeds and legacy oracle untouched. QnIR/QnLang remain `[PENDING]`.
