---
layout: page
title: QnLang T203 --check lowering parity and stage2 trace de-normalization
description: qnlangc --check now runs analyze_with_target on gate-clean programs (exact F_max, budgets, lowering admissibility identical to emission; gate-dirty programs short-circuit unchanged), and the T193 out=X trace normalization is deleted from both stage2 harnesses with exact un-normalized parity; src/qnlangc 250/250
nav_exclude: true
---

# T203 — `--check` lowering parity + stage2 trace de-normalization

- Date: 2026-12-15.
- Baseline: `6cf6dfc2478252caabb0e4d2198b7275155e63bb` (`main == origin/main`, clean; T202 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc/src/main.rs` (`--check` wiring + PASS text only), `src/qnlangc/tests/stage2_dynemit.rs` and `stage2_pipeline_seed.rs` (normalization closure deletion only), new `src/qnlangc/tests/t203_check_parity.rs`, `docs/qnlang.md` (draft.21), `docs/dcc_profile.md` (draft.9), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc/src/{gates,lower,parser,ast,modules,exposer}.rs` (verified: no edit needed), `src/qnlangc-stage1/*` (disk-only LF normalization of lexer/parser/emit during the final gate, types.qnl kept CRLF, restored afterwards), `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary. Zero new glossary slugs or term includes (qnlang 50/50, dcc_profile 0/0 preserved). **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): `main.rs` dispatch (gates-only `--check` vs `--expose`'s existing analysis run), `lower.rs` `run(materialize)` (identical diagnostics, no filesystem writes anywhere in the module), the single CLI `--check` test in the tree (`dcc_profile.rs` negative case), both stage2 `trace_lines` helpers and their parity consumers, draft.7/draft.15 `--check argc-only` residual texts.

## Design

- **`--check` = gates + analysis (short-circuit preserved).** `main.rs` `--check` now mirrors `--expose`/`--emit-qir` ordering: `gates::check_with_target` first; only when gate-clean does it run `analyze_with_target` (the non-committing `run(materialize=false)` — identical diagnostics to `lower_with_target`, no CBOR materialization, no file writes) and merge its diagnostics into the same JSON/`CHANNEL_A`/`CHANNEL_B` output (combined `ok`). Gate-dirty programs never lower, so their diagnostic sets are byte-identical to before. `--target` was already accepted on `--check` (default `qir-enc-4`); enc-5-only constructs checked without `--target` now reject via analysis `E_TARGET_MISMATCH`, consistent with `--emit-qir`'s default. PASS summary now reads "admissible under G1–G14, E_NAMESPACE_COLLISION, and lowering analysis".
- **Exact-parity consequences (intended strictness):** exact `F_max` peak-liveness exceedances (T192 shapes, gates-clean) and declared-budget overruns (`B_hat` vs declared, checked in `run()`) now reject `--check` with `E_SMAX_OR_BUDGET`, closing the draft.7/draft.15 residual in both `docs/qnlang.md` (draft.21) and `docs/dcc_profile.md` (draft.9 §5 amendment).
- **De-normalization.** Both stage2 `trace_lines` helpers lose the T193 `op=TUPLE(3)` out=X rewrite: post-T197 Rust renders tuple results `none`, Python renders `none` (defining-keyed `_int_at` rejection), containers/`OP_CALL`/sid-0 all agree post-T199 — the rewrite had become the identity on both sides. Filter/trim and the exact `assert_eq!` parity asserts are unchanged, so the suites themselves are the falsifier.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `6cf6dfc` clean + pre-reads (CLI dispatch, `run()` materialize split + zero fs writes, sole `--check` CLI test, both normalization sites, draft.7/15 residual texts) | complete | 0 | <300 s |
| SUCCESS | `cargo check --offline --tests` (src/qnlangc) | compiles (pre-existing warnings only) | 0 | 2.70 s |
| FAILURE | Targeted `--test t203_check_parity` try 1 | 4/5: Fmax test source format-string brace bug (`{}}}` closed the pattern block before its tail) — test-shape only | 101 | 1.15 s |
| SUCCESS | Brace fix + targeted `--test t203_check_parity` | **5/5** (F_max peak-65 reject, over-budget reject, clean pass, gates-dirty short-circuit pin, enc-4 reject/enc-5 pass) | 0 | 0.74 s |
| SUCCESS | Adjacent targeted `--test dcc_profile` (incl. the sole pre-existing CLI `--check` negative) | PASS, unchanged output contract | 0 | (in full suite below) |
| SUCCESS | `--test stage2_pipeline_seed` with normalization deleted (150 s cap) | **5/5** exact un-normalized trace parity | 0 | 74.90 s test time |
| SUCCESS | `--test stage2_dynemit` with normalization deleted (240 s cap) | **16/16** exact un-normalized trace parity | 0 | 161.73 s test time |
| SUCCESS | Final gate: LF-normalize lexer/parser/emit only (types.qnl CRLF pin kept), `CARGO_INCREMENTAL=0 cargo test --offline -q` once (540 s cap) | **250/250** (245 prior + 5 new), 0 failed | 0 | 411.9 s wall |
| SUCCESS | Restore CRLF checkout form for lexer/parser/emit | all 8 seed digests/CRLF counts byte-identical; stage1 git-diff empty | 0 | <5 s |
| SUCCESS | Hygiene: `git diff --check`; qnlang bijection 50/50; dcc_profile 0/0 (no includes, dollar 0); backticks even; no BOM; boot ≤ 40 lines | EXIT=0 | 0 | — |

One `FAILURE` event: a format-string brace bug in the new Fmax test's generated source (diagnosed from the exact parse span, fixed in the test only). No `UNDECIDABLE` events. All processes awaited; exit codes captured unmasked.

## Frozen artifacts

Stage-1 seed pins intact (final stage1 git-diff empty). No `src/qnir*` change (T202 release binary the parity oracle throughout; stage2 suites exercise it read-only). All previously passing library-level gates/lowering tests unchanged — `--check` strictness is CLI-layer only. QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried

- `--check` analyzes under the declared `--target` (default `qir-enc-4`): enc-5-only programs must pass `--target qir-enc-5` to check clean, exactly as `--emit-qir` already required (no silent guessing, unchanged).
- Gate 14's pre-lowering `argc` conjunct remains as the fast pre-filter; exact peak-liveness now also runs at `--check` via analysis (same `run()`).
- Stage-2 seed drivers still execute through the Python interpreter (~75 s + ~162 s of every full run); no harness change beyond the de-normalization was in scope.
