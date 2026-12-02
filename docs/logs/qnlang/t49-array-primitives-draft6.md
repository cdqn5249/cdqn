---
layout: default
title: T49 — QnLang draft-6 array primitives
nav_exclude: true
---

# T49 — QnLang `v0.1.0-draft.6` array primitives

## F19 scope

Modified only `docs/qnlang.md` and `docs/logs/qnlang/` (plus `docs/logs/qnlang/index.md`). No `src/`, `src/qnir*`, `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/_data/glossary`, `docs/index.md`, `docs/qnlang_custody.md`, or `docs/qnlang_toolchain.md`. QnLang remains `[PENDING]`; no new glossary slug or `term.html` include; no `Q(arr_batch)`; no `b"..."` or character/string byte-literal sugar.

## Truth source

`docs/qnlang.md` v0.1.0-draft.5 preserved; additive v0.1.0-draft.6 under Axiom 13/14. `Q(2:split)`, `Q(2:cons)`, tuple `.0`/`.1`, `Q(store)`, `Q(fold)`, `Q(load)`, `Q(batch)`, `Q(drop)`, `Q(arr_new)`, and `=` exact-equality semantics unchanged. QnIR truth checked read-only against `docs/qnir_containers.md` §7.3–§7.5 and `src/qnir`/`src/qnir-py`; no QnIR bytes are copied as surface syntax. No `src/qnlangc` lowering change is claimed in this docs-only task.

## Additive changes

- Front matter + metadata: `version: 0.1.0-draft.6`, `updated`/`Last Updated` 2026-11-28.
- §2.3 affine memory: `Q(arr_len)` and `Q(arr_get)` immutable borrows; `Q(arr_set)` linearly consumes source `Q(array)`, returns fresh version, no in-place mutation.
- §4 EBNF `builtin_call`: `Q(arr_len)(expr)`, `Q(arr_get)(expr,expr)`, `Q(arr_set)(expr,expr,expr)`; no `=` overload; `=` remains exact equality only in `binary`.
- §5.2: `Q(arr_len): (Q(array)<T,cap(N)>)->u64`; `Q(arr_get): (arr:Q(array)<T,cap(N)>,idx:u64)->T`; `Q(arr_set): (arr:Q(array)<T,cap(N)>,idx:u64,v:T)->Q(array)<T,cap(N)>` with exact bounds and `EXPRESSION_TOO_COMPLEX` behavior.
- §6.2 Gate 2/5: static negative index, static `idx >= N`, static known `Q(arr_set) idx > len`, `elem_bnd`, and static in-bounds requirements; `Q(arr_get)` adds no `or_else`; dynamic OOB remains QnIR `EXPRESSION_TOO_COMPLEX`; `Q(load)` `or_else` unchanged.
- §7.1 R11′ rows: `Q(arr_len)`→tag `18 ARR_LEN`, `ref(arr), bnd(len<=N), ext=0`, `4 U`; `Q(arr_get)`→tag `19 ARR_GET`, `ref(arr),ref(idx),bnd(val<=elem_bnd(T)),ext=0`, `8 U`; `Q(arr_set)`→tag `20 ARR_SET`, `ref(arr),ref(idx),ref(v),ext=0`, `10 U`.
- Axiom 13 revision record links `docs/qnir_containers.md` §7.3–§7.5.

## Re-read verification

Re-read modified §2.3, §4 EBNF + revision record, §5.2 rows, §6.2 Gate 2/5 + table, §7.1 new rows, and front matter. Confirmed zero `=` overload (`=` only `binary`; `:` declaration; `->` SSA mint; `==`/`<=` prose not source `=`), exact requested EBNF/signatures, `Q(arr_len)`/`Q(arr_get)` vs `Q(arr_set)` affinity, `Q(arr_set)` `idx<len` overwrite + `idx==len` append + `idx>len`/`idx>=N` rejection, `EXT=0`, `4/8/10 U`, `docs/qnir_containers.md` alignment, no `Q(arr_batch)`, no byte sugar, no new slugs, no forbidden files.

## Git verification

Commands: `git diff --check`, `git status -s`, `git rev-parse HEAD`. Results recorded at completion; only `docs/qnlang.md`, `docs/logs/qnlang/t49-array-primitives-draft6.md`, `docs/logs/qnlang/index.md` touched before commit; tree clean after commit.
