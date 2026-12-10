---
layout: page
title: QnLang T142 lazy multi-block Q(load) or_else inside callees
description: Remove the T120 in_callee single-block fallback so callee Q(load) uses the identical lazy BR/JMP or_else lowering; re-adjudicate qs_qlog/call_worked budgets and the expose byte pin to measured values
nav_exclude: true
---

# T142 — Lazy multi-block `Q(load)` `or_else` inside callees

- Date: 2026-12-10.
- Baseline: `de28eac200b34a41e8eddd429639499f6d3cf2a4` (`main == origin/main`, clean; T141 sealed).
- Scope (F19 QnLang-only): `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/{bootstrap,expose,lower}.rs`, fixtures `qs_qlog.qnl`/`call_worked.qnl`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc-stage1/*` (disk-only LF normalization during the final gate, restored afterwards), `src/qnir*`, `docs/qnlang.md` (§6.4 budget sync queued as T143), `docs/dcc_profile.md`, `docs/qnir*`, `docs/index.md`, runbook.
- Pre-read (incl. §2 lineage lookup): `t120` receipt (lazy entry shape + the deferred callee blocker) and `t121` receipt (QnIR `consume_pending_miss` callee-frame fix — the blocker is gone); `lower.rs` Load arm + callee segment/`max_path_charge` folding; tests `lower`/`expose`/`worked`/`bootstrap`; fixtures `qs_qlog`/`call_worked`.

## Change

- `lower.rs`: the `self.in_callee` legacy inline branch in the `Q(load)` arm is deleted (with its T120-era comment replaced by the T142 rationale). Callees now take the identical T120 lazy path: `TBL_GET` carries the real fallback block id, hit arm `CMP(0,1)` + `BR LT` into the arity-1 join, miss-only fallback block (with the conservative witness slack CONST) ending in `JMP` to the join. Callee interiors fold through the same trip-aware `max_path_charge` DP (T139) at segment lowering — no QnIR-side change was needed (T121 already executes multi-block callee `TBL_GET` misses in the active frame, Rust==Python).
- **Pin/budget re-adjudication (measured, exact):**
  - `tests/fixtures/qs_qlog.qnl`: `step` budget **68 → 92 U**, `route` budget **128 → 176 U** (measured `B_hat` after the lazy callee path; the preflight estimates 76/144 were superseded by measurement).
  - `tests/fixtures/call_worked.qnl`: `step` budget **64 → 80 U** (measured `B_hat = 80`).
  - `tests/lower.rs`: `budgets` assertion updated to `[("step", 92), ("route", 176)]`.
  - `tests/expose.rs`: `call_worked` envelope byte pin **856 → 1320** (multi-block callee stream), comment rewritten from single-block to multi-block callee `Q(load)`.
  - `docs/qnlang.md` §6.4 prints the old qs_qlog budgets — sync queued as **T143** (out of T142 F19 scope).

## Tests

- New `callee_qload_or_else_is_lazy_rust_python_parity` (`tests/bootstrap.rs`): a `Q(pattern)` stores key 1 → 7 and loads its key argument with `or_else { -> Q(99) }`; `probe(1)` hits, `probe(2)` misses. Asserts multi-block callee stream (`callee_blocks` any > 1), exact total **106** (eager would be 198), and Rust==Python execution parity under both `qir-enc-4` and `qir-enc-5`. The entry-stream T120 test's stale determinism comment (callee single-block) was updated to reference T142/T121.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| FAILURE | targeted `--test lower --test expose --test worked --test bootstrap` try 1 (after branch removal) | bootstrap 12/12; expose pin/budget failures (`step declared=64 b_hat=80`); lower `E_SMAX_OR_BUDGET` on qs_qlog (`step 68<92`, `route 128<176`) | 101 | 8.34 s |
| SUCCESS | budget re-adjudication to measured values (qs_qlog 92/176, call_worked 80) + expose pin measured 856→1320 + lower budgets assertion | expose 2/3 → pin updated | 0 | — |
| FAILURE | targeted try 2 | `lower.rs:39` budgets assertion still `[68,128]` | 101 | — |
| SUCCESS | targeted try 3 (assertion → `[92,176]`) | **34/34** (bootstrap 12, expose 3, lower 3, worked 16) | 0 | — |
| FAILURE | new-test first run | `E_NAMESPACE_COLLISION` — test bound `m`, colliding with the `Q(metric) m` header mint (span evidence via CLI `--check`) | 101 | — |
| SUCCESS | rename `m` → `miss`; targeted re-run | **35/35** incl. new callee-lazy test | 0 | 5.39 s |
| SUCCESS | disk LF normalization (diff-empty) + final gate: full `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc` (750 s cap), once | **146/146** (145 + 1 new) | 0 | 457.11 s |
| SUCCESS | restore CRLF checkout form; `git status -- src/qnlangc-stage1` empty; `git diff --check` | EXIT=0; only scoped files | 0 | not timed |

All processes awaited; exit codes captured unmasked. No `UNDECIDABLE` events.

## Frozen artifacts

Stage-1 `.qnl` contents and pins untouched (final Stage-1 git status empty, CRLF checkout form restored). `src/qnlangc` **146/146** full suite. QnIR files untouched in T142 (`src/qnir` 76/76, Python 84/84, digests stand). QnIR `[PENDING]`, QnLang `[PENDING]`. Sealed by the T142 commit recorded in `git log` (no self-hash amend). T143 (`docs/qnlang.md` §6.4 budget sync) is next.
