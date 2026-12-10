---
layout: page
title: QnLang T132 scope-isolated affine consumed tracking in gates.rs
description: Affine consumed set keyed by declaring scope via the T129 scope chain; both false-reject and false-accept directions regression-tested; full qnlangc suite green
nav_exclude: true
---

# T132 — Scope-isolated affine `consumed` in `gates.rs`

- Date: 2026-12-10.
- Baseline: `c96661456bea0b65d5944cbecfb4642fa29f8fc8` (`main == origin/main`, clean; T131 sealed).
- Scope (F19 QnLang-only): `src/qnlangc/src/gates.rs`, `src/qnlangc/tests/gates_scope_collision.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. `modules.rs` verified unnecessary to change. No `src/qnlangc-stage1/*` content change (disk-only LF normalization during the final gate, restored afterwards; Stage-1 status empty, content diff empty), no QnIR files. No commit or push.
- Pre-read: `gates.rs` complete (affine section, `Facts` audit), `gates_scope_collision.rs` (T129 tests), T129 receipt, log index + context boot. Bare-name audit result: `units` is keyed by `@unit:<typename>` (program-scope type names — by design, untouched); `headers`/`contracts`/`domains` are program-global by design; the only remaining bare-name leak was the affine `consumed`/`containers` pair fixed here.

## Fix (`src/qnlangc/src/gates.rs` only)

- `Facts.containers` entries gained the bind scope (`(name, span, false, scope)` recorded at the `Bind` arm).
- The affine `consumed` set is now `HashSet<(usize, String)>` keyed by **declaring scope**: `container_decl_scope` walks the T129 parent chain from the call site's recorded scope to the first scope holding a containers entry for that name (fallback: the call scope itself for untracked receivers such as fold binders). Consuming operations (`store`/`arr_set`/`batch`/`drop`) insert that key; borrows (`arr_len`/`arr_get`) test it; the missing-drop sweep tests `(bind_scope, name)`. A same-named container in a sibling top/block therefore neither triggers nor masks `E_AFFINE_DOUBLE_CONSUME` / `E_AFFINE_USE_AFTER_CONSUME` / `E_AFFINE_MISSING_DROP` in another top (`ImplicitDeps = 0`).

## Regression tests (`gates_scope_collision.rs`, appended)

Each pattern binds its own container named `c`; both declaration orders exercised:

1. `sibling_patterns_each_consuming_own_c_are_clean` — two patterns each `arr_len`+`drop` their own `c`: gates clean (old code: use-after-consume + double-consume false positives).
2. `missing_drop_not_masked_by_sibling_consume` — one pattern never drops its `c`, sibling consumes its own: `E_AFFINE_MISSING_DROP` present, no cross-triggered consume diagnostics (old code masked the missing drop when the sibling ran first).
3. `double_consume_not_masked_by_sibling_consume` — one pattern drops `c` twice, sibling consumes cleanly: `E_AFFINE_DOUBLE_CONSUME` present, no missing-drop false positive.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Part 1 T131 seal to `c966614` (commit/push/fetch/reset, clean) | new HEAD `c966614…` | 0 | not timed |
| SUCCESS | read-only preflight (`gates.rs` complete audit, T129 test file, T129 receipt) | complete | 0 | not timed |
| FAILURE | targeted attempt 0: `cargo test --offline -q --test gates_scope_collision` (90 s cap) | compile error E0106 (lifetime on inherited `type_at` signature change surface) | 101 | 2.49 s |
| FAILURE | targeted attempt 1: same | 1 passed / 3 failed in new affine tests: bogus `E_BOUND_OVERFLOW` + a temp-dir name collision between parallel tests (`good-first` reused) | 101 | 6.73 s |
| SUCCESS | diagnose via rebuilt CLI (single `E_AFFINE_MISSING_DROP`, correct), uniquify temp names | root cause = parallel temp-dir race, not gates logic | 0 | not timed |
| SUCCESS | targeted attempt 2: same | **5/5** (2 T129 + 3 T132) | 0 | 0.98 s |
| FAILURE | final gate attempt 1: full `CARGO_INCREMENTAL=0 cargo test --offline -q` (750 s cap) | aborted at `stage1_emit` digest pin — post-seal CRLF disk form (known EOL layer, RUNBOOK §5) | 101 | 24.57 s |
| SUCCESS | disk-only LF normalization (diff-empty) + final gate attempt 2: same full command | **124/124** (121 + 3 regression), EXIT=0 | 0 | 474.49 s |
| SUCCESS | restore CRLF disk form (`git checkout` for `parser.qnl`); `git status -- src/qnlangc-stage1` empty; `git diff --check` / F19 scope | EXIT=0; only `gates.rs`, the test file, and docs | 0 | not timed |

No `UNDECIDABLE` events. All processes awaited. Transient failures: a lifetime annotation, a parallel temp-dir name collision in the new tests (fixed by uniquified names; CLI diagnosis confirmed gates logic), and the known Stage-1 CRLF pin layer on the first full attempt (disk-only normalization, content diff empty throughout).

## Frozen artifacts

Stage-1 `.qnl` contents and pins untouched (final Stage-1 git status empty). `src/qnlangc` **124/124** full suite. QnIR files untouched in T132, so T127 digests stand (`E = 5a438424…15da`, trace `369ada2b…5866`, K/C/B/F27/F6). QnIR `[PENDING]`, QnLang `[PENDING]`. No commit or push.
