---
layout: default
title: T56 — Tier-1 container safety gates
nav_exclude: true
---

# T56 — linear-container safety hardening

**F19:** only `src/qnlangc/` (`src/gates.rs`, `tests/t55_fold_paths.rs`, `tests/t56_safety_gates.rs`) and `docs/logs/qnlang/` touched. `src/qnir*`, `src/qnlangc-stage1/`, and read-only docs untouched.

## Read-first audit

- **Gap 1 (leaks):** already closed. `gates.rs:765–813` tracks every container-typed `Bind` in `f.containers` and rejects a binding never named as the receiver of `Q(store)/Q(arr_set)/Q(batch)/Q(drop)` with `E_AFFINE_MISSING_DROP`, plus double-consume and use-after-consume. Confirmed by a new test; no change required.
- **Gap 3 (cross-call containers):** missing. No gate inspected `Q(pattern)`/`Q(workflow)` parameter or return qtypes. `tests/t55_fold_paths.rs` test #4 explicitly admitted an array parameter (which QnIR `OP_CALL` silently lowers to integer 0); `tests/calls.rs::CALLEE_FOLD` allocates and drops its arrays **inside** the callee and returns a scalar, so it is unaffected.
- **Gap 4 (split arms):** missing. `Q(2:split)` only walked its arms; `lower.rs` would emit guarded `OP_MUL`/`OP_ADD` over a container arm.

## Hardening (`src/qnlangc/src/gates.rs`)

- `is_container_ty(types, ty)` resolves `Q(type)` aliases and detects `Q(array)`/`Q(table)`.
- `Q(pattern)`/`Q(workflow)` parameters and return types that resolve to a container are rejected with **`E_UNSUPPORTED_CALL_CONTAINER`** before lowering (covers `Q(falsify)`'s implicit context by the same scalar-only rule; it has no param/ret fields).
- `expr_is_container(p, types, id)` reads a split arm's tail (named binding, container ctor, or nested block tail); a container arm is rejected with **`E_UNSUPPORTED_SPLIT_CONTAINER`** at the split's span.
- Existing affine leak/double-consume/use-after-consume gates left unchanged.

## Tests

`tests/t56_safety_gates.rs` (4 tests): array/table parameter and array return rejection; container-valued `T`/`F` split arm rejection; unconsumed array/table `E_AFFINE_MISSING_DROP`; callee-local allocate → fold → `Q(drop)` → scalar return (`B_hat=150`) passing `SUCCESS` with identical `final P1` in Rust and Python.

`tests/t55_fold_paths.rs` test #4 converted from "array parameter admitted" to "array parameter rejected with `E_UNSUPPORTED_CALL_CONTAINER`"; `tests/calls.rs` unchanged.

`cargo test --offline` in `src/qnlangc/`: **64 passed, 0 failed**, reproduced 3× with exit 0.

## Git verification

`git diff --check` clean; pre-commit HEAD `938e2b7247aa7d3021f588609bc3d2f024be278a`.
