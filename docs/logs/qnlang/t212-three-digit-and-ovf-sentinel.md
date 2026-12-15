---
layout: page
title: QnLang T212 three-digit literal lane, overflow sentinel, and lv decode fix
description: Supports seed literals 0..255 and -Q(0)..-Q(255) - the parser accumulator overflow now invalidates into the sentinel plus poison latch instead of wrapping mod 256, and the 76 lv decode lanes in emit/pipeline/dynemit read the masked form so 208..255 no longer fatal on a negative word; parser/emit/pipeline/dynemit LF pins re-harvested (98c4b622/c988dd14/0b937a85/e58ef884); qnlang draft.30; src/qnlangc 288/288 as shards
nav_exclude: true
---

# T212 — three-digit literal lane, overflow sentinel, `lv` decode fix

- Date: 2026-12-15.
- Baseline: `6078c9f0bbe1894719af48d8eed6b732dab9c5d7` (`main == origin/main`, clean; T211 sealed).
- Scope (Tier-1 / F19 strict, Option-A amendment approved after probes): `src/qnlangc-stage1/parser.qnl` (accumulator overflow guard), `emit.qnl`/`pipeline.qnl`/`dynemit.qnl` (`lv` decode lanes only, plus pipeline pin lines), the 13 fixture `Q(use)` pin lines (`stage1_parser.qnl` + 12 `stage1_emit*.qnl`, CRLF preserved), `stage1_parser.rs`/`stage1_emit.rs`/`stage2_pipeline_seed.rs`/`stage2_dynemit.rs` (pins, measured `B_hat` recalibrations, new tests), `docs/qnlang.md` (draft.30), `docs/logs/OPENCODE_RUNBOOK.md` (§4.1 fn lists for the new tests), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `lexer.qnl`/`types.qnl`/`cbor.qnl`/`driver_test.qnl` bytes, `src/qnlangc/src/*`, `src/qnir*`, glossary. Zero new glossary slugs or `term.html` includes (qnlang 54/50 preserved). **Stopped uncommitted for review.**
- Probes (temp copies only, before tracked edits): 0..207 already byte-exact through pipeline (`200`/`207` MATCH vs qnlangc reference; `123` binds lv=171 correctly — the fold re-enters phase 1 per digit); 208..255 fatal `EXPRESSION_TOO_COMPLEX` (the `lv` byte wraps below 48, `lv - 48` goes negative, container store rejects); `256` silently wrapped to the `Q(0)` bind word; multi-digit operator operands already sentinel-reject (`12+3`, `1+12` nodes probes + T193 guards).

## Changes

- **`parser.qnl`:** accumulator overflow lanes after `acc0` (`acchi = acc0 >> 8`, `accovf = acchi != 0`, `ovf1 = accovf · t1n`) folded into the existing invalid chain (sentinel `4294967295` + poison bit 30). Covers 256..999 at the third digit and ≥1000 at the fourth; literal position only (`t1n` gate), operator-operand behavior unchanged.
- **Decode lanes (76 sites):** every `lv - Q(48)` in `emit.qnl` (71), `pipeline.qnl` (2), `dynemit.qnl` (3) becomes `(lv + 208) band 255` — identical for values 0..207, correct through 255 (and for `-Q(255)`). The `(lv != 48)` nonzero lanes are unchanged (correct for all values).
- **Pins:** parser LF `98c4b622…`, emit LF `c988dd14…`, pipeline LF `0b937a85…`, dynemit LF `e58ef884…` propagated to `pipeline.qnl` import lines, 13 fixture import lines, and test constants (`PIN_PARSER*`, `PIN_EMIT*`, `PIN_PIPELINE_LF`). `lexer` `b768079d`, `types` `be1e5d89` (CRLF), `cbor` `67e02e42`, `driver_test` `81838018` untouched.
- **Tests:** `stage1_parser` digit suite (bind words for `100`/`255`/`-255`; sentinel for `256`/`999`/`1000`/`3+100`); pipeline `lit200` byte-exact + `256` fail-closed-empty; dynemit `neg255` byte-exact. `B_hat`: stage1_parser exact assert recalibrated `21340 -> 21592` (+252, overflow lanes) with its P1 refresh; pipeline/emit/dynemit caps unchanged and asserted green.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `6078c9f` clean; temp-copy probes (emit 200/207/255/-255, nodes 123/256/op operands) | evidence above | 0 | <120 s per batch |
| FAILURE | First probe re-run after lane edits: driver compile | `ovf1` used before its bind (invalid chain precedes accumulator block) — reordered, digest recomputed and re-propagated | 101 | — |
| FAILURE | Targeted `stage1_parser` v1 | exact `B_hat` assert `21340` stale (measured `21592`); P1 refreshed | 101 | 22.58 s |
| SUCCESS | Targeted: `--test stage1_parser --test stage1_emit` | `21` passed (6+15) | 0 | 130.15 s / 49.11 s test time |
| FAILURE | Targeted dynemit new cases v1 | `dynemit_lit200` byte-compare: emitted 288 B prefix-identical to 291 B reference, missing final partial word (dynemit ≥128 positive-imm frame divergence, residual below); case dropped, `neg255` kept byte-exact | 101 | 32.31 s |
| SUCCESS | Targeted: new Stage-2 cases (`pipeline_lit200`, `pipeline_overflow_256`, `dynemit_neg255`) | `3` passed | 0 | 62.16 s / 30.17 s batches |
| SUCCESS | Shard A1: `--test stage1_lexer` (seeds LF-normalized on disk) | `4` passed | 0 | 6.26 s |
| SUCCESS | Shard A2: `--test split` | `9` passed | 0 | 2.14 s |
| SUCCESS | Shard A3: `--test stage1_parser` | `6` passed | 0 | 30.06 s |
| SUCCESS | Shard A4: `--test stage1_emit` | `15` passed | 0 | 108.51 s |
| SUCCESS | Shard B (30 binaries) | `224` passed | 0 | 37.31 s |
| SUCCESS | Shard C1a (pipeline 6 fns incl. lit200) | `6` passed | 0 | 134.50 s |
| SUCCESS | Shard C1b (pipeline 6 fns incl. overflow sentinel) | `6` passed | 0 | 109.54 s |
| SUCCESS | Shard C2a (dynemit 5 fns) | `5` passed | 0 | 86.98 s |
| SUCCESS | Shard C2b (dynemit 5 fns) | `5` passed | 0 | 87.54 s |
| SUCCESS | Shard C2c (dynemit 8 fns incl. neg255) | `8` passed | 0 | 67.20 s |
| SUCCESS | Restore CRLF checkout form (lexer/parser/emit); untouched-seed git diff empty; all 8 seed pins verified (types raw `be1e5d89`, cbor `67e02e42`, lexer LF `b768079d`, parser LF `98c4b622`, emit LF `c988dd14`, pipeline LF `0b937a85`, dynemit LF `e58ef884`, driver_test `81838018`) | verified | 0 | <5 s |
| SUCCESS | Hygiene: `git diff --check`; qnlang bijection 54/50; backticks even; dollar 0 in docs; no BOM; boot ≤ 40 lines | EXIT=0 | 0 | — |

Three `FAILURE` events (one binder-order compile error, one exact-`B_hat` recalibration, one dynemit case dropped for the recorded divergence), each with its fix. Full gate: `288` tests as shards (A `34` + B `224` + C1a/C1b `12` + C2a/C2b/C2c `18`), `670.04s` summed wall across gate shards, every shard ≤ `300s` and every Stage-2 sub-shard ≤ `150s`.

## Frozen artifacts

`lexer`/`types`/`cbor`/`driver_test` seed bytes and pins unchanged; all previously admitted envelopes bit-identical (decode change is identity below 208; C1/C2 byte-exact asserts green). QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried

- **Dynemit positive ≥128 frame divergence:** dynemit's fixed word-count frame templates emit 288 B for `Q(200)` vs the 291 B qnlangc reference (prefix-identical; final partial word dropped). Pipeline/`emit.qnl` paths are byte-exact; a dynemit frame-template fix is a follow-up. The dynemit lit200 case was dropped for this recorded divergence (never silently).
- Pipeline `B_hat` headroom is the binding constraint for further seed lanes (measured within `40000` this gate; exact value asserted only as a cap).
- G4 `PROMOTE` textual witness, G5 dead proof exemption, `Qchem` gaps (carried).
