---
layout: page
title: QnLang T129 gates.rs cross-scope Facts.types collision fix
description: Scope-keyed Facts.types with parent-chain resolution in gates.rs; both false-reject and false-accept directions regression-tested; full qnlangc suite green
nav_exclude: true
---

# T129 — Cross-scope `Facts.types` collision fix in `gates.rs`

- Date: 2026-12-10.
- Baseline: `832f4e3c49354d2c1acd4dea48c29a79c89fc573` (`main == origin/main`, clean; T128 sealed).
- Scope (F19 QnLang-only): `src/qnlangc/src/gates.rs`, new `src/qnlangc/tests/gates_scope_collision.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. `modules.rs` verified unnecessary to change (single merged arena is fine once lookups are scope-keyed). No `src/qnlangc-stage1/*` content change (disk-only LF normalization during testing, restored; final `git status` in `src/qnlangc-stage1` empty, `git diff --quiet` EXIT=0), no QnIR files. No commit or push.
- Pre-read: `gates.rs` complete (every `Facts.types` insert/lookup, scope handling, `collect()`, post-collect checks), `modules.rs` merge (`arena.extend`/`tops.extend`, `:189–190`), `qtype.rs:206` (`QType::resolve` env), T125 receipt (original `acc` collision), log index + context boot.

## Fix (`src/qnlangc/src/gates.rs` only)

`Facts.types` was `HashMap<String, QType>` — every bind/param insert across all tops overwrote same-named entries program-wide, and post-collect checks resolved idents by bare name. Now:

- `types: HashMap<(usize, String), QType>` keyed by lexical scope; `scope_parents: Vec<Option<usize>>` records the parent chain (`new_scope` captures `current_scope`; scope 0 = program scope, real scopes start at 1). `Block` nodes mint a child scope for their statements/tail (push/pop in `walk`), so binds localize to their block chain.
- `type_at(f, scope, name)` resolves `(scope,name) → parent → … → 0 → aliases`. Program-scope `Q(type)` declarations moved to a separate `aliases: HashMap<String, QType>` (the env chased by `QType::resolve`); `Q(anchor)` names stay as scoped `(0, name)` **values** visible everywhere via the chain.
- Recorded facts carry their walk scope: `calls` and `indices` tuples gained the scope; `Q(2:split)` arms are recorded during `walk` (`f.splits`, with the Block child's peeked id); tuple projections are recorded during `walk` (`f.projections`) instead of the post-collect arena scan. All post-collect lookups (arr receiver/idx, hash shift width, postfix container, split arms, projection shapes) resolve in the recorded scope; alias resolution (`resolve`, `type_range`, `shape_of_type`, `is_container_ty`) uses the program-scope alias map only.
- Duplicate-bind detection (`seen`) is grouped by **root scope** (ancestor just below 0), preserving the pre-T129 per-top grouping exactly (block children share their top's root; `$stmt` bodies still group at 0).

Adjacent same-class issue **not** in this change (noted for a follow-up): the affine `consumed` set (`gates.rs` §2.3 section) is still name-keyed across tops — same-name containers in different tops can still false-trigger `E_AFFINE_DOUBLE_CONSUME`. It is independent of `Facts.types` and was left untouched to bound the diff.

## Regression tests (`src/qnlangc/tests/gates_scope_collision.rs`, new)

Single-file programs loaded via `modules::load_program`, asserted on `gates::check` channel-A diagnostics:

1. **False-reject fix:** sibling pattern binds scalar `acc : u64`; caller `Q(fold)` uses array accumulator `acc` with `arr_len`/`arr_get`/`arr_set` — gates clean in **both** declaration orders (the T125 shape, miniaturized without Stage-1 imports).
2. **False-accept fix:** pattern `bad` runs `arr_len` on scalar `thing : u64`; sibling pattern binds `thing` as `Q(array)` — `E_BOUND_OVERFLOW` (non-array receiver) in **both** declaration orders (bad-first is the order the old global map silently accepted).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | baseline rev-parse/status/`diff --check` at `832f4e3` | clean | 0 | not timed |
| SUCCESS | read-only preflight (`gates.rs` complete, `modules.rs`, logs) | complete; fix designed from inventory | 0 | not timed |
| FAILURE | targeted attempt 0: `cargo test --offline -q --test gates_scope_collision` (90 s cap) | compile error E0106 (lifetime on `type_at`) | 101 | 2.49 s |
| SUCCESS | lifetime annotation fix | — | 0 | not timed |
| FAILURE | targeted attempt 1: same | 1 passed / 1 failed — diag fired but assertion matched the wrong string field (`channel_a` carries expected/actual, not the short message) | 101 | 6.73 s |
| SUCCESS | assertion corrected to channel-A fields | — | 0 | not timed |
| SUCCESS | targeted attempt 2: same | **2/2** | 0 | 1.53 s |
| FAILURE | final gate attempt 1: full `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc` (600 s cap) | aborted early: `stage1_emit` digest-pin assert — post-seal CRLF checkout form of `lexer.qnl`/`parser.qnl` (pre-existing disk-EOL layer, content diff empty) | 101 | 24.57 s |
| SUCCESS | disk-only LF normalization (diff-empty); final gate attempt 2: same full command | **121/121** (119 baseline + 2 regression), EXIT=0 — wall 658.36 s under load, over the 600 s calibration (emit binary alone 449 s vs 329 s at T128; see T129-preflight item 2) | 0 | 658.36 s |
| SUCCESS | restore CRLF disk form (`git checkout` for `parser.qnl`); `git status -- src/qnlangc-stage1` empty; `git diff --check` / F19 scope | EXIT=0; only `src/qnlangc/src/gates.rs`, `src/qnlangc/tests/gates_scope_collision.rs`, docs | 0 | not timed |

No `UNDECIDABLE` events. All processes awaited (attempt-2 full run completed in background past the tool timeout; no duplicate was started). The two transient failures are a compile-lifetime annotation and a test-assertion string field, both fixed in-task; the full-gate attempt-1 failure is the pre-existing CRLF/LF disk layer (content diff empty), resolved by the same disk-only normalization used since T120.

## Frozen artifacts

Stage-1 `.qnl` contents and pins untouched (`parser 09b546f1`, lexer/emit/types/cbor unchanged; final Stage-1 git status empty). `src/qnlangc` **121/121** (119 + 2 new regression tests). QnIR files untouched in T129, so T127 digests stand (`E = 5a438424…15da`, trace `369ada2b…5866`, K/C/B/F27/F6). QnIR `[PENDING]`, QnLang `[PENDING]`. No commit or push.
