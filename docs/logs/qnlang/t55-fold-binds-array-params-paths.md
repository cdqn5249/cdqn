---
layout: default
title: T55 — fold body Binds, array params, I_Sec import paths
nav_exclude: true
---

# T55 — `Q(fold)` bodies, array-typed parameters, relative `Q(use)` paths

**F19:** only `src/qnlangc/` (`lower.rs`, `gates.rs`, `modules.rs`, `tests/t55_fold_paths.rs`) and `docs/logs/qnlang/` touched. `src/qnir*`, `src/qnlangc-stage1/`, and read-only docs untouched.

## Read-first findings

- `lower.rs:617–658`: `Q(fold)` unrolled `[lo..hi]` and lowered **only the body tail**; body `Bind`s were never registered → `E_LOWERING_AMBIGUOUS unbound identifier`. Binders were inserted into a single flat `refs` map with no per-iteration scope.
- `gates.rs:218–226`: the `cap(N)` check scanned `NodeKind::Bind` nodes in the arena, so `Q(pattern)`/`Q(workflow)` array parameters (registered only in `f.types`, `gates.rs:349–352`) failed `E_UNBOUNDED_CONTROL`.
- `gates.rs:813–830`: a source-wide bare-`/` scan rejected every `/`, including inside quoted `Q(use)` paths; `modules.rs:54` joined the raw relative path to the importer directory.

## Fixes

- **`Q(fold)` body `Bind`s** (`lower.rs`): each unrolled iteration now snapshots `refs`/`types`, installs the fold binders (`acc`, index), lowers *all* body statements (`Bind` via `bind_ref`; `Q(drop)` as the identity affine terminal), lowers the tail, restores the snapshot, then threads the tail ref into the next iteration. Unsupported non-total statements produce `E_LOWERING_AMBIGUOUS` instead of silently disappearing. `B_hat`/opcode accounting is unchanged for existing fold programs (all 55 prior tests still pass).
- **Array-typed pattern parameter** (`gates.rs`): the fold `cap(N)` check now resolves the sequence through `Q(type)` aliases in `f.types` and accepts `Q(array)` or `Q(table)` with `cap(N)`; `lower.rs::array_parts_of` already reads `self.types`, populated for callee params via `bind_ref`.
- **Relative subpaths** (`modules.rs`, `gates.rs`): `safe_rel_path` admits normalized relative POSIX paths (`sub/lib.qnl`) and rejects empty, `.`/`..`, backslash, leading `/`, and drive-prefix segments; both `modules::load` and `gates::check` report `E_UNSAFE_IMPORT_PATH`. The operator-hygiene scan now ignores `/` inside quoted strings.

## Tests (`src/qnlangc/tests/t55_fold_paths.rs`, 5 tests)

- Fold with multi-step scalar body `Bind`s (`arr_get`, `acc + v`) — `B_hat=170`, Rust and Python `SUCCESS`, identical `final P1=08036c4b…`.
- Fold with affine `Q(array)` accumulator and body `Bind`s (`arr_set` + `drop`) — `B_hat=200`, both artifacts `SUCCESS`, identical `final P1=e71cd9c0…`.
- Unsupported fold body statement → `E_LOWERING_AMBIGUOUS`.
- Array-typed pattern parameter with fold + body `Bind`s: gates clean, lowers under `qir-enc-5`, `B_hat=182`. **Runtime SUCCESS is not asserted**: the committed QnIR `OP_CALL` transfers integers only (`ref_int` → `mint(Value::int)`), so a live container cannot cross a call boundary; this is outside F19 scope and recorded as a truth-source limitation.
- `Q(use) "sub/lib.qnl"` loads cleanly; `../escape.qnl`, `/abs.qnl`, `sub//lib.qnl`, `sub\\lib.qnl`, `C:/lib.qnl` all rejected with `E_UNSAFE_IMPORT_PATH`.

`cargo test --offline` in `src/qnlangc/`: **60 passed, 0 failed**, reproduced 3× with exit 0.

## Git verification

`git diff --check` clean; pre-commit HEAD `f4c9912802430fa84e38053d4b809e8bd8f2e085`.
