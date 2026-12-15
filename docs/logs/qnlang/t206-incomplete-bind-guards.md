---
layout: page
title: QnLang T206 incomplete-bind fail-closed guards in pipeline and dynemit
description: Closes the T205 emit_program template residual and its dynemit analogue - absent AST slots decoded as digit 0 produced a negative word that the container value bound rejected, so incomplete-bind programs fataled instead of selecting empty; unpaired-bind terms in iserr/eerr plus a safe built word make 7;, 3+4; and bind-then-op shapes fail closed; pipeline LF pin ef55bf30; src/qnlangc 256/256 in four shards
nav_exclude: true
---

# T206 — incomplete-bind fail-closed guards (`pipeline.qnl`, `dynemit.qnl`)

- Date: 2026-12-15.
- Baseline: `48d4663a2867a78230b62c59650e11bdd7227224` (`main == origin/main`, clean; T205 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc-stage1/pipeline.qnl` and `src/qnlangc-stage1/dynemit.qnl` (guards + safe-word select; both LF, pins re-harvested), `src/qnlangc/tests/stage2_pipeline_seed.rs` (two additive tests, `B_hat` comment refresh, one superseded residual comment), `src/qnlangc/tests/stage2_dynemit.rs` (`PIN_PIPELINE_LF`, `dp_cap` comment refresh, one additive test), `docs/qnlang.md` (draft.24), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`, and `docs/logs/OPENCODE_RUNBOOK.md` (the `300s` hard ceiling and §4.1 shard protocol, added by explicit instruction). Forbidden untouched: `src/qnlangc/src/*`, `src/qnlangc-stage1/{types,lexer,parser,emit,cbor,driver_test}.qnl` (disk-only LF normalization of lexer/parser/emit during the gate, `types.qnl` kept CRLF, restored afterwards), `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary. Zero new glossary slugs or `term.html` includes (qnlang 50/50 preserved). **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): T206 read-only preflight (probe ranking, §6 timing); `pipeline.qnl` guard tail and pad block; `dynemit.qnl` `eerr`/slot-63 sites; `src/qnir/src/containers.rs` store rules; `stage2_pipeline_seed.rs` and `stage2_dynemit.rs` harnesses.

## Root cause (trace-verified)

The T205 residual was a **value** rejection, not an index or capacity fault. `emit_program` builds template words from AST-slot bytes through the digit lane (`val = byte - 48`); an absent slot is state `0`, so its byte decodes to `-48` and byte 16 contributes `-48 * 2^24 = -805306368`. The write then carries a negative word, the container store's value bound rejects it, and the run fataled with `EXPRESSION_TOO_COMPLEX` instead of selecting the documented empty program. Trace: `prog=0 pc=612 MUL out=0`, `pc=613 MUL out=-805306368`, `pc=614 ADD out=-805306368`, `pc=615 CONST(1) out=24`, `pc=616 ARR_SET` fatal.

The `parse_all` pad blocks and their `pt*` guards were verified correct on a length-1 node array: the failure is downstream of the pad, in the word build, so no index clamp was required. Node dumps via-stream before the fix: `7;` -> len 1 `[0x0]`; `3+4;` -> len 2 `[0x0, 0x330200]`; `1->x;3+4;` -> len 3 `[0x0, 0x310078, 0x330200]`.

## Changes

- **`pipeline.qnl`:** `sesum` is extended with unpaired-bind terms over the inspected slots (`uba/ubb/ubc` byte tests, `us2..us4` zero tests, cross products `u1/u2/u3`, `uinc`); measured on a temp-only copy, `uinc`/`iserr` are `1` for `7;`, `3+4;` and bind-then-op nodes and `0` for the valid single-bind shape (`[0, bind]` still emits `54` words). The ADD lane is gated by the selector's negation (`isadd = nzadd * niserr`, identical to the sealed `1 - nztga` when `iserr` is clear) so malformed inputs never take the ADD lane. The build then consumes `3145728` in place of the raw slot whenever `iserr` is set (`astx`/`astbx` selectors), so no absent byte is decoded; the existing tail-select drops the result. LF digest `ef55bf30…` (`748` lines).
- **`dynemit.qnl`:** the analogous terms extend `eerr` (`ee1..ee3`, `ef2/ef3`, `eh2..eh4`, `ej1..ej3`, `ek1..ek3`, `eu1/eu2/eu3`, `einc`), with the same safe built word and no change to the slot-63 marker path. LF digest `2039bca0…` (`2451` lines).
- **Tests (`stage2_pipeline_seed.rs`):** `pipeline_incomplete_bind_streams_fail_closed` (`7;`, `3+4;` through `lex_all -> parse_all -> emit_program`, `arr_len(words) == 0`, both artifacts, `B_hat` parity) and `pipeline_bind_then_op_nodes_fail_closed` (synthetic nodes array `[0, bind, op, 0…]`, same empty result). The T205 `pipeline_short_valid_parse_parity` residual comment is updated: the downstream shape now selects empty.
- **Tests (`stage2_dynemit.rs`):** `dynemit_incomplete_bind_fails_closed_empty_frame` runs `run_error_case` over `[]`, `[3342848]`, and `[3407992, 3342848]` (probe scalar `10` = slot-63 marker plus empty frame). `PIN_PIPELINE_LF` re-pinned; `dp_cap` unchanged.
- **Docs:** `qnlang.md` draft.24 (revision record + §7.2 paragraph), this receipt, index line, `CONTEXT_BOOT.md`, and the runbook's `300s` ceiling / §4.1 / §4.2.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `48d4663` clean; pre-reads (pipeline guards/pads, dynemit `eerr`/slot 63, containers store rules, both harnesses) | complete | 0 | <120 s |
| FAILURE | Guards v1: `--test stage2_pipeline_seed` (full file) | `6/10` — four byte-exact cases failed: the ADD-lane gate inverted the sealed selector, so valid programs took the literal lane | 101 | 170.02 s |
| SUCCESS | Gate fix (`isadd = nzadd * niserr`): `--test stage2_pipeline_seed` | **`10/10`** | 0 | 163.21 s wall |
| FAILURE | `dynemit` first gate: `--test stage2_dynemit` | `16/17`, pin test only: `PIN_PIPELINE_LF` stale after the pipeline edit | 101 | 171.30 s wall |
| SUCCESS | Re-pin + additive test: `--test stage2_dynemit` | **`17/17`** | 0 | 174.11 s wall (confirming shard) |
| UNDECIDABLE (TIMEOUT) | Old-vs-new equivalence probe with `54` `arr_get` leaves | probe exceeded the `120s` ad-hoc bound and was killed at `280s`; superseded by the suite's byte-exact reference-envelope assertions (stronger, and inside the bound) | 143 | 280 s |
| FAILURE | Shard A first attempt (`stage1_lexer`+`split`+`stage1_parser`+`stage1_emit`) | `14` failures in `stage1_emit`: working tree still CRLF while pins are LF (runbook §5 artifact) | 101 | 2.36 s |
| SUCCESS | Shard A after LF-normalizing lexer/parser/emit (`types.qnl` kept CRLF) | `33` passed | 0 | 134.45 s |
| SUCCESS | Shard B (the other `26` binaries) | `196` passed | 0 | 30.04 s |
| SUCCESS | Shard C1: `--test stage2_pipeline_seed` (gate run) | `10` passed | 0 | 170.33 s |
| SUCCESS | Shard C2: `--test stage2_dynemit` (gate run) | `17` passed | 0 | 174.11 s |
| SUCCESS | Term isolation (temp-only `pipeline.qnl` copies, four shapes) | added terms report `uinc`/`iserr` = `1` on `7;`/`3+4;`/bind-plus-op and `0` on `[0, bind]` (`54` words); dropping the added terms restores the fault on the invalid shapes; dropping the sealed sentinel terms admits them (`54` words each) | 0 | <60 s |
| SUCCESS | Restore CRLF checkout form for lexer/parser/emit | `git diff --stat` shows only the five intended files | 0 | <5 s |
| SUCCESS | Hygiene: `git diff --check`; qnlang bijection 50/50; backticks even; dollar 0 in docs; no BOM/tabs/trailing whitespace; boot ≤ 40 lines | EXIT=0 | 0 | — |

Three `FAILURE` events (one inverted lane selector, one stale pin, one line-ending artifact) and one `UNDECIDABLE (TIMEOUT)` probe; each is recorded with its fix. No command exceeded `300s`; the full gate is the four shards above (`256` tests total, `509s` summed, not a single command).

## Frozen artifacts

`parser.qnl` LF pin `39bb0068…`, `lexer` `b768079d…`, `emit` `af1df81a…`, `types` `be1e5d89…` (CRLF), `cbor` `67e02e42…` — all unchanged. No `src/qnlangc/src/*` change; no `src/qnir*` change; 84/84 QnIR corpus untouched. QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried

- **Via-stream coverage limit:** malformed multi-statement shapes longer than the `16`-code store chain cannot be replayed through a stream (`1->x;3+4;` is `9` bytes but its parse result needs more slots than the chain can carry), so they are covered synthetically at the nodes boundary. A wider store chain would close this.
- **`3+*4` pending-bad path** (advisory, unchanged): selects empty via the parser's `pendbad` invalid path; whether `*` should be a valid pending operator is a `parser.qnl` semantics question.
- **`Q(bypass)` zero coverage** (`src/qnlangc/src/lower.rs`): queued as T207.
- **LoopExit per-exit affine reconciliation** (`gates.rs`): deferred.
- **Stage-2 expansions:** ≥100-digit operands, key-9 emission, and the Python `Container.get_key` linear scan remain open.
