---
layout: page
title: QnLang T218 dynamic Q(store) append index
description: Array Q(store) now appends at a dynamic ARR_LEN index instead of a static source-order CONST ordinal, closing the branch/loop/interleaving miscompile at equal charge; qnlang draft.32 records the change plus Q4/Q7-Q11 minor corrections; src/qnlangc targeted suites green
nav_exclude: true
---

# T218 — Dynamic `Q(store)` append index

- Date: 2026-12-16.
- Baseline: `da86d20f730b9aa467cfc6ae18a73fa5eea14aa3` (`main == origin/main`, clean; T217 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc/src/lower.rs`, new `src/qnlangc/tests/t218_store_dynamic_index.rs`, mechanical re-pins in `src/qnlangc/tests/fold.rs` and `src/qnlangc/tests/arrays.rs`, `src/qnlangc/tests/fixtures/qs_qlog.qnl`, `docs/qnlang.md` (draft.32), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc-stage1/*` (seeds byte-identical; temporary LF normalization for spot checks restored byte-exact), `src/qnir*` (read-only execution cross-checks only), other specs, glossary. **Stopped uncommitted for review.**

## Design

- Array `Q(store)(arr, v)` lowering (`lower.rs` store arm) now emits `ARR_LEN` (tag 18, `bnd(cap)`, 4 U) and feeds its result as the `ARR_SET` index, replacing the global `next_store_idx` counter that emitted a static `CONST i` ordinal. The counter fields are deleted. The table form (`TBL_SET`) is unchanged.
- Charge parity is exact: `ARR_LEN` replaces `CONST` at 4 U, so `B_hat` values and `F_max` peak liveness (one index value held across the value operand, as before) are unchanged on every program; only envelope words move (7 words for the index instruction in place of 8/9).
- Discriminators (new t218 suite, executing parity Rust+Python): `Q(store)` in both exclusive `Q(2:if)` arms over a len-0 array; `Q(fold)` accumulation over 3 iterations (final len 3, slot 2 read back — the static ordinal overwrote slot 0); interleaved stores to two fresh arrays; straight-line chain regression. Pre-fix, the F-arm, fold iterations 2-3, and the interleaved second store rejected or overwrote.
- Re-pins (mechanical, charges unchanged): `fold.rs` word count 208 -> 203 and qchem sha16 `96b71ae4c5960360` -> `e166446b58a9415a`, bytes 2231 -> 2207 (`b_hat 180` and `158` unchanged); `arrays.rs` words 145 -> 142 (`b_hat 128` unchanged). Final-P1 pins in `calls.rs`, `t55_fold_paths.rs`, `stage1_lexer.rs`, and `stage1_parser.rs` are unchanged (terminal state roots identical) and were verified green.
- Docs (draft.32): §7.1/§5.2 `Q(store)` rows declare the dynamic `ARR_LEN` append index; minors: §6.4 `step` tail returns `out : StepOut` (spec listing and `qs_qlog.qnl` fixture), draft.29 citation §7.2 -> §7.1, draft.13 stale `Q(batch)` supersession note, §4 EBNF `arr_len`/`arr_get`/`arr_set` alignment, §5.2 `leash`/`metabolic_cap` `uint` -> `qprim`, §7.1 match cell `CMP 1` -> `CMP 4` with fold-reuse wording.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Preflight D(T218) (archive Q1-Q11 verbatim, lower/gates/parser inspection, seed/store census, pin enumeration) | complete | 0 | read-only |
| SUCCESS | `cargo test --offline -q --test t218_store_dynamic_index` | **4/4** (branch arms, fold append, interleaved, straight-line; lower `B_hat` == QnIR `B_hat`, Rust/Python key parity) | 0 | 1.3 s |
| SUCCESS | `--test fold --test calls --test t55_fold_paths` (after re-pins) | **16/16** | 0 | 2.01 s |
| SUCCESS | `--test worked --test expose --test lower --test arrays --test fold_lowering --test loop_lowering --test t200_tuple_call_sigs` | **53/53** | 0 | 7.3 s |
| SUCCESS | `--test t195_if_match_control --test t198_break_and_module_if --test t211_loop_exit_affine --test t182_gate14_affine --test gates_scope_collision --test call_containers --test modules --test t56_safety_gates --test t60_cmp_ops --test bootstrap` | **84/84** | 0 | 22.87 s |
| SUCCESS | `--test t208_mayemit_drop` | **5/5** | 0 | 1.24 s |
| SUCCESS | Stage-1 spot checks under LF-normalize protocol (backup/restore byte-exact): `stage1_lexer` array driver, `stage1_parser` array driver, `stage1_emit round_trip_add34` | **3/3**, original P1 pins unchanged | 0 | 1.60 s + 10.69 s + spot |
| SUCCESS | Stage-2 spot checks: `stage2_dynemit dynemit_lit200_byte_exact`, `stage2_pipeline_seed pipeline_lit200` | **2/2** (driver store chains execute under the new lowering; seed byte-equality unaffected) | 0 | 24.54 s + 46.41 s |
| SUCCESS | Hygiene: `git diff --check`; qnlang `terms_used` bijection preserved (no include changes); dollar 0 and even backticks in receipt/index/boot; no BOM; boot at most 40 lines | EXIT=0 | 0 | — |

Every test binary containing `Q(store)` was enumerated and run (targeted or spot-checked as above). The full 294-test shard suite was not rerun in this task; the change is confined to the store arm, and all store-using suites are covered by the rows above.

No `FAILURE` or `UNDECIDABLE` events remain (two initial pin failures were the expected re-pins). All processes awaited; exit codes captured unmasked.

## Residuals carried

- **Q1b loop-tail threading (pre-existing, deferred to the T219 spec wave):** a `Q(loop)` latch re-feeds the pre-loop container to the body; a body-local version yielded as the loop tail is delivered only on the exit edge. Executable accumulation therefore uses the `Q(fold)` binder shape today. The §2.3 normative text for tail/break consumption (Q1a), this threading rule (Q1b), local container-in-tuple rejection (Q1c), the single-binary-op EBNF alignment (Q2 — the parser admits exactly one binary operator over unary operands), and the §5.7 Qchem demarcation note (Q3) are deferred to T219.
- Gate-4 `PROMOTE` textual witness and Gate-5 dead `proof` exemption remain governed deferrals (Q6a/Q6b), unchanged.
- QnIR and QnLang remain `[PENDING]`; no seed, pin, opcode, or charge changes beyond the store-arm word shape above.
