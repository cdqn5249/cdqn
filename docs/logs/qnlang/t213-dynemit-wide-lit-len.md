---
layout: page
title: QnLang T213 dynemit wide-literal closure (harness word_len root cause)
description: Closes the T212 dynemit positive 128..255 residual as a test-harness artifact, not a seed defect - build_words dumps are identical in structure for Q(200) and -Q(255) binds and frame_envelope is correct; the 288-vs-291 B compare failure came from reading 36 of 37 output words (word_len parameter); dynemit_lit200 and dynemit_lit255 restored byte-exact, dynemit.qnl bytes unchanged (e58ef884); qnlang draft.31; src/qnlangc 290/290 as shards
nav_exclude: true
---

# T213 — dynemit wide-literal closure (harness `word_len` root cause)

- Date: 2026-12-15.
- Baseline: `3a6c5bf617071fcee9659490e17e00a3c14fd336` (`main == origin/main`, clean; T212 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc/tests/stage2_dynemit.rs` only in `src/` (restored `dynemit_lit200_byte_exact`, added `dynemit_lit255_byte_exact`, comments corrected), `docs/logs/OPENCODE_RUNBOOK.md` (§4.1 C2c filter list only), `docs/qnlang.md` (draft.31), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. `src/qnlangc-stage1/dynemit.qnl` was scoped for a possible lane fix but is **byte-unchanged** (probe proved the seed correct — see Root cause). Forbidden untouched: all other seeds, `src/qnlangc/src/*`, `src/qnir*`, `docs/index.md`, `README.md`, glossary. Zero new glossary slugs or `term.html` includes (qnlang 54/50 preserved). **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): D(T213) preflight (frame/length analysis, zero downstream dynemit imports confirmed); T212 receipt residual queueing this task.

## Root cause (probe-verified)

The T212 dynemit `lit200` compare failure (emitted 288 B prefix-identical to the 291 B reference) was **not** a `dynemit.qnl` truncation. Temp-copy probes dumping `build_words` output cell-by-cell show identical structure for the `Q(200)` and `-Q(255)` binds (`wl` slot 63 = 26 for both; imm slots `[tag, TT-occ, nz, val]` differing only in sign/magnitude words at slots 12/14), and `frame_envelope` packs them correctly. The harness `run_case` driver reads `word_len` output words (36) and truncates the extracted bytes to the envelope length (291): with 36 words it can only ever extract 288 B, so the compare failed at the tail regardless of seed correctness. The 291 B envelope requires `word_len=37` (as the passing `neg42`/`neg255` cases already used: their `(len, word_len, work)` tuples are `(291, 37, 36)` — the dropped T212 lit200 case had passed `word_len=36` by copying the lit0 tuple shape where 36 is correct for 283 B).

## Changes

- **`stage2_dynemit.rs`:** `dynemit_lit200_byte_exact` restored with `word_len=37` (bind word `(248<<16)|120`); `dynemit_lit255_byte_exact` added (`(47<<16)|120`); the T212 divergence comment above `neg255` corrected. No harness logic changes.
- **`dynemit.qnl`: no change** (empty git diff verified; LF digest `e58ef884…` unchanged).
- **Docs:** `qnlang.md` draft.31 (revision record + §7.2 closure paragraph), runbook §4.1 C2c filter list (restored/added fn names), this receipt, index line, `CONTEXT_BOOT.md` (count/digest lines already correct from T212; T213 state recorded).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `3a6c5bf` clean; pre-reads complete | complete | 0 | — |
| FAILURE | Temp probe v1 (frame output dump reading outb[0..40]) | `EXPRESSION_TOO_COMPLEX` — probe read past the array end (probe defect, discarded; build_words dumps from probe v2 used instead) | 101 | — |
| SUCCESS | Temp probes: `build_words` dumps for lit200/neg255 binds (wl + slots 0..63) | identical structure, wl=26 both; divergence localized to harness read count | 0 | <120 s/batch |
| SUCCESS | Targeted: `--test stage2_dynemit -- dynemit_lit200_byte_exact dynemit_neg255_byte_exact dynemit_lit255_byte_exact` | `3` passed (291 B byte-exact, Rust/Python parity) | 0 | 29.60 s |
| SUCCESS | Shard A1: `--test stage1_lexer` (seeds LF-normalized on disk) | `4` passed | 0 | 7.23 s |
| SUCCESS | Shard A2: `--test split` | `9` passed | 0 | 3.12 s |
| SUCCESS | Shard A3: `--test stage1_parser` | `6` passed | 0 | 31.96 s |
| SUCCESS | Shard A4: `--test stage1_emit` | `15` passed | 0 | 106.87 s |
| SUCCESS | Shard B (30 binaries) | `224` passed | 0 | 36.62 s |
| SUCCESS | Shard C1a (pipeline 6 fns by filter) | `6` passed | 0 | 130.36 s |
| SUCCESS | Shard C1b (pipeline 6 fns by filter) | `6` passed | 0 | 103.89 s |
| SUCCESS | Shard C2a (dynemit 5 fns by filter) | `5` passed | 0 | 82.54 s |
| SUCCESS | Shard C2b (dynemit 5 fns by filter) | `5` passed | 0 | 83.79 s |
| SUCCESS | Shard C2c (dynemit 10 fns by filter incl. lit200/lit255) | `10` passed | 0 | 87.31 s |
| SUCCESS | Restore CRLF checkout form (lexer via checkout, parser/emit byte-normalized); untouched-seed git diff empty incl. `dynemit.qnl`; all 8 seed pins verified (types raw `be1e5d89`, cbor `67e02e42`, lexer LF `b768079d`, parser LF `98c4b622`, emit LF `c988dd14`, pipeline LF `0b937a85`, dynemit LF `e58ef884`, driver_test `81838018`) | verified | 0 | <5 s |
| SUCCESS | Hygiene: `git diff --check`; qnlang bijection 54/50; backticks even; dollar 0 in docs; no BOM; boot ≤ 40 lines | EXIT=0 | 0 | — |

One probe `FAILURE` event (discarded probe read past the array; not a product defect) and the T212-era misdiagnosis recorded above. Full gate: `290` tests as shards (A `34` + B `224` + C1a/C1b `12` + C2a/C2b/C2c `20`), `673.69s` summed wall across gate shards, every shard ≤ `300s` and every Stage-2 sub-shard ≤ `150s`.

## Frozen artifacts

`dynemit.qnl` bytes and LF digest `e58ef884…` unchanged; all other seed bytes/pins unchanged; every previously passing envelope bit-identical (the only delta is harness read count in one restored test). QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried

- The T212 receipt's dynemit-divergence residual is superseded by this receipt (harness parameter artifact); the T212 receipt text itself is preserved verbatim per Axiom 13.
- G4 `PROMOTE` textual witness, G5 dead proof exemption, `Qchem` gaps (carried).
