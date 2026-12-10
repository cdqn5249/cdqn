---
layout: page
title: QnLang T138 dcc_loop_1 wiring and lattice closure in dcc.rs
description: Register dcc_loop_1/qir-prof-loop-1 (trip_ceiling=8) in QnLang, discriminate trip in canonical_ident, implement meet, and verify the full draft.4 closure table
nav_exclude: true
---

# T138 — Wire `dcc_loop_1` / `qir-prof-loop-1` in QnLang

- Date: 2026-12-10.
- Baseline: `7ca61aff6b047b1600dbf4d1e3ed4580b9c1a94e` (`main == origin/main`, clean; T137 sealed).
- Scope (F19 QnLang-only): `src/qnlangc/src/dcc.rs`, `src/qnlangc/tests/dcc_profile.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. `lower.rs` untouched (`Q(loop)`/`Q(fold)` `BR`/`JMP` lowering is T139); `modules.rs` untouched (attenuation already resolves through `canonical_ident`); no Stage-1 `.qnl` content change (disk-only LF normalization during the final gate, restored afterwards; Stage-1 status empty, content diff empty), no QnIR files. No commit or push.
- Pre-read (incl. §2 lineage lookup): `docs/dcc_profile.md` v0.1.0-draft.4 complete; receipts `t94`/`t96`/`t98`/`t107`/`t112` (no `t95` receipt file exists in-repo — closure facts taken from spec §3 + index); `docs/qnlang.md` §7.2 (T99 caution); `dcc.rs`/`gates.rs`/`modules.rs`/`lower.rs` registry, `canonical_ident`, `attenuate`, Gate 14 and `V.prof` emission sites; `tests/dcc_profile.rs` complete; `docs/logs/CONTEXT_BOOT.md`.

## Change (`src/qnlangc/src/dcc.rs` only)

- `LOOP_TRIP_CEILING = 8` and `DccProfile::loop_1()` (baseline tuple, `trip_ceiling = 8`); `for_ident("dcc_loop_1")` registered.
- `canonical_ident`: loop branch **first** (`trip_ceiling == 8` at baseline ceilings, `enc_max >= 5`, `may_emit` → `dcc_loop_1`); baseline and all tight branches now explicitly require `trip_ceiling == 1`, so a trip-8 tuple can never alias to `d` (and a tight trip-8 tuple fails closed to `None`).
- `qnir_name`: `dcc_loop_1 -> "qir-prof-loop-1"` ahead of the target-shaped wildcard, so both `--target qir-enc-5` and `--target qir-enc-4` emit key 3 = `qir-prof-loop-1` (enc-4 remains admissible: loop `enc_max = 5`).
- New `meet(a, b)` implementing the §4 fieldwise `⊓` (minima + `may_emit ∧`; previously only `attenuate` existed in code). `attenuate` already took `trip_ceiling` minima, so `◁` needed no formula change — only the widened `canonical_ident` resolution.

## Closure verified (draft.4 table, appended tests in `dcc_profile.rs`)

- `⊓`: `loop⊓baseline = baseline(trip1)`, `baseline⊓loop = baseline`, `loop⊓loop = loop(trip8)`, `loop⊓pure = pure`, `loop⊓strict = strict`, `loop⊓pure-strict = pure-strict` — canonical idents and trip values asserted per cell.
- `◁`: `loop◁pure = None` (fail-closed), `loop◁strict = strict`, `loop◁pure-strict = strict`, `loop◁baseline = baseline`, `loop◁loop = loop`, `baseline◁loop = baseline`, `pure◁loop = pure`, `strict◁loop = strict`, `pure-strict◁loop = pure-strict`.
- End-to-end: `Q(dcc) dcc_loop_1;` emits `V.prof = "qir-prof-loop-1"` under both targets and executes `SUCCESS` with Rust==Python parity (shared `assert_exec_parity` harness); `dcc_loop_1` root importing a `dcc_pure_1` library fails closed `E_GROUNDING_VIOLATION` at module load and via CLI `--emit-qir` with **no `.cbor` written**.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Part 1 T137 seal to `7ca61af` (commit/push/fetch/reset, clean) | new HEAD `7ca61af…` | 0 | not timed |
| SUCCESS | read-only preflight + lineage lookup (spec, receipts, `dcc.rs`/`gates.rs`/`modules.rs`, test file) | complete | 0 | not timed |
| SUCCESS | targeted `CARGO_INCREMENTAL=0 cargo test --offline -q --test dcc_profile` (90 s cap) | **20/20** (15 existing + 5 new) first run | 0 | 4.43 s |
| SUCCESS | targeted `--test modules` | **9/9** | 0 | 1.55 s |
| SUCCESS | disk LF normalization (diff-empty) + final gate: full `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc` (750 s cap), once | **137/137** (132 + 5) | 0 | 433.21 s |
| SUCCESS | restore CRLF checkout form (lexer `-` checkout for parser); `git status -- src/qnlangc-stage1` empty; `git diff --check` / F19 scope | EXIT=0; only `dcc.rs`, `dcc_profile.rs`, docs | 0 | not timed |

No `FAILURE` events; no `UNDECIDABLE` events. All processes awaited.

## Frozen artifacts

Stage-1 `.qnl` contents and pins untouched (final Stage-1 git status empty). `src/qnlangc` **137/137** full suite. QnIR files untouched in T138, so T137 digests stand (`E = 5a438424…15da`, trace `369ada2b…5866`, K/C/B/F27/F6; `src/qnir` 76/76). QnIR `[PENDING]`, QnLang `[PENDING]`. No commit or push. T139 (`Q(loop)`/`Q(fold)` `BR`/`JMP` lowering under trip>1) is next.
