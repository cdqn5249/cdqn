---
layout: page
title: QnLang T261 Stage-2 v2 Slice 1 clean lexer seed and parity tests
description: Clean src/qnlangc-stage2/lexer.qnl token-array lexer over scalar Q(array)<u64,cap(8)> under dcc_loop_1 + qir-enc-5, with Rust/Python parity and fail-closed cases
nav_exclude: true
---

# T261 — Stage-2 v2 Slice 1: clean v2 lexer seed + parity tests

- Date: 2026-12-18.
- Baseline: `ce57f95d9a55be1d31c51acc41c57f7dd55c5ff6` (`main == origin/main`, clean; T260 sealed).
- Scope (F19 strict): slice creation added `src/qnlangc-stage2/lexer.qnl`, `src/qnlangc/tests/stage2_v2_lexer.rs`, and this receipt; seal follow-up (allowlisted edits only) appended T261 to `docs/logs/qnlang/index.md` and refreshed `docs/logs/CONTEXT_BOOT.md`. No edits to `src/qnlangc-stage1/*`, `src/qnlangc/src/*`, `src/qnir/*`, `src/qnir-py/*`, existing tests/fixtures, `docs/*.md` outside this receipt, README/index/glossary. No new glossary slugs or term-include tags; QnIR and QnLang remain `[PENDING]`. Slice was stopped uncommitted for review; seal commit/push follows the final §4.1 gate below.

## 1) D(Task) preflight and T260 DCC + dependency impact gate

Runbook §2 historical-receipt lineage: `docs/logs/qnlang/index.md` records T260 (Stage-2 v2 contract and legacy bootstrap freeze); the earlier T261 implementation attempt was rolled back with no receipt and is not a valid lineage result. Design follows T260 §3 directly.

1. **Governing DCC profile and checked fields.** `dcc_loop_1` (`qir-prof-loop-1`) with `--target qir-enc-5`: `enc_max = 5`, `trip_ceiling = 8`, `s_max = 4096`, `c_max = 8`, `f_max = 64`, `may_emit = true`. Telemetry/calibration status: static gate counts only (`b_hat`/`u_op_crit`/`s_count`/`c_depth`/`argc_max`/`f_max_metrics`), no wall-clock inside gates. Measured on all 11 driver cases and the seed: `profile_ident = dcc_loop_1`, `s_count = 9 <= 4096`, `c_depth = 2 <= 8`, `argc_max = 1 <= 64`, `f_max_metrics` peaks `(callee 0: 1, callee 1: 23) <= 64`, `budgets = []`. Seed-only: `s_count = 9`, `c_depth = 0`, `b_hat = 28`, `u_op_crit = 8`.
2. **Upstream inputs / downstream consumers / coupling.** T260 contract + the existing QnLang/QnIR container and fold semantics -> new seed `src/qnlangc-stage2/lexer.qnl` (`lex_scan`, `lex_entry`) -> test `src/qnlangc/tests/stage2_v2_lexer.rs` -> future Slice 2 parser consumes the token array. Coupling point: token word encoding `(kind << 32) + value`, output header contract (slot 0 = count `n`; slots 1..n = tokens; `n = 0` = fail-closed/empty), input cap 8 padded bytes, and max 7 tokens per pass. Legacy `src/qnlangc-stage1/*` is untouched and frozen.
3. **Profile-parity / constraint impact.** `src/qnir/tests/t259_dcc_profile_parity.rs` and `src/qnlangc/tests/dcc_profile.rs` are unchanged (no profile/registry change). Active Core gate ran `dcc_profile` 23/23 and `src/qnir` 129/129; both pass.

## 2) Slice-1 design

### Seed `src/qnlangc-stage2/lexer.qnl`

- Ground: `Q(dcc) dcc_loop_1;` + dyadic/Qm/L0/u64 anchor/metric.
- `Q(pattern) lex_scan(buf : Q(array)<u64, cap(8)>) -> Q(array)<u64, cap(8)> ![may_emit(receipt)]`: a single `Q(fold) buf over [Q(0)..<Q(8)]` with inline `init(Q(arr_set)(Q(arr_new)<u64, cap(8)>, Q(0), Q(0)))` and one carried container `acc` (cap 8). One fold SCC (trip 8 = `trip_ceiling`); no call inside the fold body; no nested `Q(2:if)`/loop.
- `Q(pattern) lex_entry(buf : Q(array)<u64, cap(8)>) -> Q(array)<u64, cap(8)> ![may_emit(receipt)]`: passes `buf` to `lex_scan(buf)` and returns its result. This is the `OP_CALL`/`OP_RET` scalar-array pass/return chain (`callees = 2`, `c_depth = 2`, 2 `OP_CALL` + 2 `OP_RET` in the trace).
- Affine discipline: `lex_scan` borrows `buf` in the fold, drops `buf` after the fold; each fold iteration performs exactly one token `Q(arr_set)` (append at `len` or in-place update at `len - 1`) and one header `Q(arr_set)` at slot 0; `Q(drop)(acc2); -> acc2` follows the proven fold-carried-container idiom; the caller drops the returned array. No loop-carried scalar/container outside the fold; no nested containers.
- State encoding: header slot 0 = `n + (adjacent << 8)` while good, `255` on bad (normalized to `0` after the fold); `adjacent` records that the previous byte was a real token byte (digits/letters/operators) so multi-digit numbers and `->` only combine when contiguous. Token value = `(kind << 32) + value`; value is 32-bit.
- No comments, equality is `=`, shallow control (fold only; classification inlined).

### Input / output contract

- Input: exactly `cap(8)` bytes passed as `Q(array)<u64, cap(8)>`, zero-padded. Byte `0` is EOF/padding; whitespace (`9`, `10`, `13`, `32`) is skipped; any other byte outside the enum alphabet is invalid.
- Output: `Q(array)<u64, cap(8)>`. Slot 0 = token count `n` (`0` = fail-closed / empty / whitespace-only). Slots 1..n = token words; array length = `n + 1` on success. Max `n = 7`; an 8th token triggers the capacity failure (header `0`).
- Fail-closed: invalid character, capacity breach (`> 7` tokens), or numeric overflow (value `> 4294967295`, defensive: unreachable with 8 input bytes since max 8 digits = `99,999,999`) yields header `0` (zero tokens) deterministically. Consumers must read slot 0 first and ignore any stale slots beyond the header when `n = 0`.
- Multi-digit integers accumulate in place (`lval * 10 + digit`) within a contiguous digit run; whitespace/operator breaks adjacency; `-` immediately followed by `>` becomes `Arrow`, otherwise `Minus`/`Gt`; letters are single-character identifiers (value = ASCII byte).

### Token enum (kind, value)

| kind | name | value | ASCII source |
|---:|---|---|---|
| 0 | (none/skip) | 0 | never emitted; EOF `0`, whitespace `9,10,13,32` |
| 1 | Ident | ASCII byte | `A-Z`, `a-z` |
| 2 | Int | decimal value | `0-9` run |
| 3 | Arrow | 0 | adjacent `-` `>` |
| 4 | Semi | 0 | `;` |
| 5 | Colon | 0 | `:` |
| 6 | LParen | 0 | `(` |
| 7 | RParen | 0 | `)` |
| 8 | LBrace | 0 | `{` |
| 9 | RBrace | 0 | `}` |
| 10 | Comma | 0 | `,` |
| 11 | Lt | 0 | `<` |
| 12 | Gt | 0 | `>` |
| 13 | Eq | 0 | `=` |
| 14 | Plus | 0 | `+` |
| 15 | Minus | 0 | `-` (not followed by adjacent `>`) |
| 16 | Star | 0 | `*` |

### OP_CALL scalar-array ABI

Only `Q(array)<u64, cap(8)>` (scalar element, `rtag = 2`) is passed across `OP_CALL` and returned across `OP_RET`; no tuple/nested container crosses a call. `lex_entry` passes the input array to `lex_scan` and returns the token array; the driver passes the input array to `lex_entry`, receives the token array, verifies/hashes it and drops it.

## 3) Test file `src/qnlangc/tests/stage2_v2_lexer.rs`

5 tests, using `common::*` (`repo`, `qnir_cmd`, `python_ref`, temp dir):

1. `seed_is_admissible_and_within_dcc_bounds` — parses the seed alone, gates clean, asserts `dcc_loop_1`, `s_cap = 4096`, `c_cap = 8`, `f_max_cap = 64`, `s_count <= s_cap`, `c_depth <= c_cap`, `max_argc <= f_max_cap`, lower ok, `callees = 2`, `b_hat` present.
2. `valid_fragments_tokenize_with_rust_python_parity` — 7 cases (`arrow42`, `eq123`, `delims`, `ops2`, `minusstar`, `splitminus`, `numws`); each asserts gates/profile bounds, lower ok/`b_hat`, `callees = 2`, 2 `OP_CALL` + 2 `OP_RET` in Rust trace, exact token stream via 32-bit masked rolling hash of `(len, n, kind, value)` read back from slot 0, lower `b_hat` == QnIR `b_hat`, and Rust == Python key lines + last scalar.
3. `fail_closed_cases_zero_tokens_with_rust_python_parity` — 4 cases (`capacity` 8 letters, `invalid` `a#b`, `empty` 8 zero bytes, `whitespace` 8 spaces); each yields header `n = 0` (last scalar 0) with Rust/Python parity.
4. `cli_emit_qir_matches_library_envelope` — runs `qnlangc --emit-qir --target qir-enc-5 -o` on `arrow42`; asserts CLI success and byte-identical CBOR vs the library `LowerResult`.
5. `stage1_seed_pins_untouched` — raw-byte pins for `types.qnl`, `cbor.qnl`, `lexer.qnl`, `parser.qnl`, `emit.qnl`; LF-normalized pins for `driver_test.qnl`, `pipeline.qnl`, `dynemit.qnl` (all 8 frozen seeds).

## 4) Measured gate data (this host, sequential)

Case metrics from `qnlangc --check --target qir-enc-5 --verbose`; all `ok=true`, `s_count=9`, `c_depth=2`, `argc_max=1`, `f_max_metrics` peaks `(1, 23)`, `budgets=[]`; QnIR `outcome: SUCCESS` and lower `b_hat` == QnIR `b_hat` for every case.

| case | tokens | `b_hat` | `u_op_crit` | expected scalar / result |
|---|---:|---:|---:|---|
| arrow42 (`a -> 42;`) | 4 | 11690 | 11670 | token hash match |
| eq123 (`x=123`) | 3 | 11622 | 11602 | token hash match |
| delims (`(){}<`) | 5 | 11758 | 11738 | token hash match |
| ops2 (`>:,;=+`) | 6 | 11826 | 11806 | token hash match |
| minusstar (`-*`) | 2 | 11554 | 11534 | token hash match |
| splitminus (`- >`) | 2 | 11554 | 11534 | token hash match |
| numws (`12 3`) | 2 | 11554 | 11534 | token hash match |
| capacity (`abcdefgh`) | 0 | 11352 | 11332 | `n = 0` fail-closed |
| invalid (`a#b`) | 0 | 11352 | 11332 | `n = 0` fail-closed |
| empty (8 zeros) | 0 | 11352 | 11332 | `n = 0` fail-closed |
| whitespace (8 spaces) | 0 | 11352 | 11332 | `n = 0` fail-closed |

Seed-only (`src/qnlangc-stage2/lexer.qnl`): `b_hat = 28`, `u_op_crit = 8`, `s_count = 9`, `c_depth = 0`, `argc_max = 1`, `f_max_metrics` peaks `(1, 23)`, `budgets = []`.

## 5) Final sequential §4.1 gate and exact elapsed times

All commands run sequentially (never parallel) with `CARGO_INCREMENTAL=0`; qnlangc commands in `src/qnlangc`, QnIR command in `src/qnir`. Every shard is below the `300s` hard cap and below `150s` except C1a (`170.11s`, single-test WARN under the calibrated `240s` row and `<300s` hard cap). Wall times are PowerShell `Stopwatch` seconds; test counts are summed libtest `passed` results.

Pre-build (not a shard): `CARGO_INCREMENTAL=0 cargo test --offline --no-run` in `src/qnlangc` -> EXIT=0, 35.24s (all test binaries built).

| shard | lane | exact command (prefix `CARGO_INCREMENTAL=0`; workdir `src/qnlangc` unless noted) | tests | wall s | exit |
|---|---|---|---:|---:|---:|
| QNIR | Active Core | `cargo test --offline -q` (workdir `src/qnir`) | 129 (27 binaries) | 17.87 | 0 |
| A1 | Legacy Oracle | `cargo test --offline -q --test stage1_lexer` | 4 | 9.31 | 0 |
| A2 | Legacy Oracle | `cargo test --offline -q --test split` | 9 | 4.11 | 0 |
| A3 | Legacy Oracle | `cargo test --offline -q --test stage1_parser` | 6 | 63.11 | 0 |
| A4 | Legacy Oracle | `cargo test --offline -q --test stage1_emit` | 15 | 78.26 | 0 |
| B | Active Core | `cargo test --offline -q --test arrays --test bootstrap --test call_containers --test calls --test dcc_profile --test expose --test fold --test fold_lowering --test gates_scope_collision --test loop_lowering --test lower --test modules --test qtype --test stage2_v2_lexer --test t181_in_dp_folding --test t182_gate14_affine --test t192_fmax_peak --test t194_stubs_and_match_ns --test t195_if_match_control --test t198_break_and_module_if --test t200_tuple_call_sigs --test t203_check_parity --test t208_mayemit_drop --test t209_gate13_ast --test t210_telemetry --test t211_loop_exit_affine --test t218_store_dynamic_index --test t220_affine_tuple_grammar --test t233_gate4_promote_ast --test t234_gate5_no_proof_exemption --test t235_telemetry_composition --test t236_diag_guidance --test t237_both_arms_break --test t238_bypass_elision --test t239_p_gap --test t257_key9_callee_probe --test t55_fold_paths --test t56_safety_gates --test t60_cmp_ops --test t74_nested_call_bhat --test worked` (41 binaries; includes `stage2_v2_lexer` 5 tests) | 268 | 55.17 | 0 |
| C1a | Legacy Oracle | `cargo test --offline -q --test stage2_pipeline_seed -- pipeline_incomplete_bind_streams_fail_closed` | 1 | 170.11 | 0 |
| C1b | Legacy Oracle | `cargo test --offline -q --test stage2_pipeline_seed -- pipeline_lit200_byte_exact pipeline_bind_then_op_nodes_fail_closed pipeline_is_pure_library_and_existing_pins_untouched pipeline_overlong_stream_rejected_loudly` | 4 | 86.96 | 0 |
| C1c | Legacy Oracle | `cargo test --offline -q --test stage2_pipeline_seed -- pipeline_lit_zero_byte_exact pipeline_short_valid_parse_parity` | 2 | 107.19 | 0 |
| C1d | Legacy Oracle | `cargo test --offline -q --test stage2_pipeline_seed -- pipeline_neg42_byte_exact pipeline_add34_byte_exact pipeline_overflow_256_fails_closed_empty` | 3 | 143.21 | 0 |
| C1e | Legacy Oracle | `cargo test --offline -q --test stage2_pipeline_seed -- pipeline_add00_byte_exact pipeline_short_invalid_stream_sentinel_empty_parity` | 2 | 121.17 | 0 |
| C1f | Legacy Oracle | `cargo test --offline -q --test stage2_pipeline_seed -- pipeline_invalid_syntax_sentinel_empty_parity pipeline_sub_emit_program_fails_closed` | 2 | 86.83 | 0 |
| C1g | Legacy Oracle | `cargo test --offline -q --test stage2_pipeline_seed -- pipeline_long_add34_stream_byte_exact` | 1 | 85.81 | 0 |
| C2a | Legacy Oracle | `cargo test --offline -q --test stage2_dynemit -- dynemit_pipeline_e2e_lit_zero_byte_exact dynemit_lit_zero_byte_exact dynemit_add34_byte_exact dynemit_neg42_byte_exact dynemit_is_pure_library_and_existing_pins_untouched dynemit_pipeline_e2e_add34_byte_exact dynemit_mixed_sub_byte_exact` | 7 | 79.00 | 0 |
| C2b | Legacy Oracle | `cargo test --offline -q --test stage2_dynemit -- dynemit_pipeline_e2e_multi2_byte_exact dynemit_add00_byte_exact dynemit_add04_byte_exact dynemit_multi2_byte_exact dynemit_sentinel_bind_fails_closed_empty_frame dynemit_pipeline_e2e_sub94_byte_exact` | 6 | 78.91 | 0 |
| C2c | Legacy Oracle | `cargo test --offline -q --test stage2_dynemit -- dynemit_multi3_byte_exact dynemit_mixed_byte_exact dynemit_mul34_byte_exact dynemit_mul00_byte_exact dynemit_mixed_mul_byte_exact dynemit_four_binds_fail_closed_empty_frame dynemit_incomplete_bind_fails_closed_empty_frame dynemit_neg255_byte_exact dynemit_lit200_byte_exact dynemit_lit255_byte_exact dynemit_sub94_byte_exact dynemit_sub00_byte_exact dynemit_sub49_byte_exact dynemit_overlong_stream_rejected_loudly dynemit_callee1_fixed_527b_byte_exact` | 15 | 80.53 | 0 |

**Counts:** qnlangc total = 34 (A1..A4) + 268 (B) + 15 (C1a..C1g) + 28 (C2a..C2c) = **345 passed, 0 failed, 0 ignored, 0 dropped**. `stage2_v2_lexer` ran inside B (5 tests, listed once); no test binary or test function was dropped or double-counted (all 47 `tests/*.rs` binaries covered: 41 B + 4 A + `stage2_pipeline_seed` + `stage2_dynemit`). QNIR = **129 passed, 0 failed, 0 ignored** across 27 test binaries.

**Baseline-count correction:** T258 sealed `337/337`; T259b (`daf20ed`) added 3 tests to `src/qnlangc/tests/dcc_profile.rs` (20 -> 23), so the pre-T261 baseline at `ce57f95` is 340 tests. T261 adds 5 `stage2_v2_lexer` tests, giving verified **345/345** (not 342 as stated in the seal prompt, which omitted T259b's 3 tests). No tests were skipped to force 342.

Shard wall sum (a sum, not one command): qnlangc 1249.68s; qnlangc + QNIR = 1267.55s; including pre-build = 1302.79s. Every command was individually under 300s; only C1a exceeded the 150s shard target (WARN, 170.11s < 240s row < 300s hard cap).

Final `git diff --check` EXIT=0 (and staged `git diff --cached --check` EXIT=0 after staging the allowlisted files).

## 6) Rust + Python parity counts

- 11/11 driver cases (7 valid + 4 fail-closed) produced `outcome: SUCCESS`, lower `b_hat == B_hat`, identical Rust and Python `key_lines`, and identical last scalar.
- 5/5 tests in `stage2_v2_lexer` passed; 2 `OP_CALL` and 2 `OP_RET` per driver trace; CLI CBOR == library CBOR for `arrow42`.
- 8/8 frozen `src/qnlangc-stage1/*` seed pins held.
- `dcc_profile` 23/23; `src/qnir` 129/129.
- Final sequential §4.1 gate: `src/qnlangc` **345/345** (0 failed, 0 ignored, 0 dropped; 47 binaries), `src/qnir` **129/129** (27 binaries), all shard exits 0.

## 7) sha256

- `src/qnlangc-stage2/lexer.qnl` (UTF-8, LF, no BOM, 5148 bytes): `22f3465f04869782340e3b269e00541be955cc3542e5b054dc37bd358952b1c3`
- `src/qnlangc/tests/stage2_v2_lexer.rs` (UTF-8, LF, no BOM, 15468 bytes): `8913faa15378ddf7c29cc3e1abbd5753e4ea4ec4052b804e90a20ce0c8c3ffa5`
- this receipt `docs/logs/qnlang/t261-stage2-v2-lexer.md`: self-hash cannot be embedded in the file; its final sha256 is reported in the closing report and is stable once written.

## 8) Residuals

- Fail-closed returns header `0` with the array length left at whatever it reached before the error (stale slots may exist); consumers must treat `n = 0` as an empty/failed token list and never read slots 1.., matching the documented contract.
- Cap 8 / max 7 tokens per scan pass; Slice 2 inputs longer than 8 bytes will need chunked/multi-pass scanning over the same token-array ABI.
- `->` must be contiguous; whitespace between `-` and `>` yields `Minus` then `Gt`. Letters are single-character `Ident` tokens.
- Numeric overflow guard (`> 4294967295`) is defensive and unreachable within 8 input bytes (max 8 digits = `99,999,999`).
- Probe observation outside scope: a pattern call placed inside a BR-lowered `Q(fold)` that is itself inside a callee triggers a `lower.rs:3411` `debug_assert` panic (`pending_targets` logical-target mismatch). T261 avoids it by inlining classification and keeping the only call (`lex_entry -> lex_scan`) outside the fold. Fixing that compiler edge belongs to a separate `src/qnlangc/src/*` task (not in this F19 scope).
- Uncommitted slice state was reviewed and sealed by the T261 follow-up after the final sequential §4.1 gate: only the 3 T261 files plus the allowlisted `docs/logs/qnlang/index.md` and `docs/logs/CONTEXT_BOOT.md` edits are committed and pushed.
