---
layout: default
title: T64 — diamond Q(use) deduplication
nav_exclude: true
---

# T64 — content-addressed diamond `Q(use)` deduplication

**F19:** only `src/qnlangc/src/modules.rs`, `src/qnlangc/tests/{modules,calls}.rs`, and `docs/logs/qnlang/` touched. `src/qnir*`, `src/qnlangc-stage1/`, spec docs untouched.

## Read-first

`modules.rs:43–140` loaded every `Q(use)` recursively and merged all `lib.tops` into the parent (`prog.tops.extend`), with alias-qualified renaming (`rename_top:220`, `rename_node:210`). A diamond `main -> {left,right} -> shared` loaded `shared.qnl` twice and re-qualified transitive names at each level (`l::s1::f`), producing duplicate tops/callees and orphaned call sites. `lower.rs:982–1006` orders callables topologically and assigns `callee_ids` from that order (`lower.rs:1038–1039`).

## Fix (`modules.rs`)

- `LoadCtx` carries `stack` plus `loaded: HashMap<(canonical_path, sha256_hex), canonical_alias>`.
- On a `Q(use)`: path safety, cycle, file read, digest, purity, domain, and checker gates run **before** any cache hit. A cached diamond dependency is skipped; if it was first loaded under a different alias, this importer's `Ident`s are rewritten from its alias to the canonical one (`remap_alias`).
- Transitive `alias::name` tops/references are no longer re-qualified by parent aliases (`rename_top`/`rename_node` skip names containing `::`).
- Duplicate `Q(use)` aliases in one module now explicitly reject with `E_NAMESPACE_COLLISION`.

## Tests

- `tests/modules.rs`: diamond `shared` (`Q(type)`, `Q(variant)`, `Q(pattern)`) imported by `left`/`right` under the same alias and under distinct aliases (`s1`/`s2`); merged shared function appears once, `r.callees == 3` (gl + gr + one shared f), and the value-asserting program (`gl(0)+gr(0)==4` indexed into a len-1 array) returns `SUCCESS` with identical Rust/Python `B_hat`/`Work(E)`/`n`/`final P1`. Negative tests confirm genuine `E_NAMESPACE_COLLISION` across distinct files and duplicate-alias rejection; existing `E_CYCLIC_IMPORT`/`E_DIGEST_MISMATCH` tests still pass.
- `tests/calls.rs`: T62 nested regression from source — `outer(5)=5+inner(6)=12` (old shared-sid artifact produced 13), value-asserted via `ARR_GET` index, `B_hat=122`, Rust/Python `P1=6413af47…`.
- `cargo test --offline`: **72 passed, 0 failed**, 3× (exit 0).

## Minimal `qir-enc-5` CBOR layout (for T65/T66)

Source `Q(dcc) d; Q(kappa) dyadic; Q(domain) Qm; Q(mode) L0; Q(type) T : u64; Q(anchor) z : Q(0) : T; Q(0) -> x : T; emit receipt;` emits **283 bytes**, **22 unframed words / 25 framed words**, `b_hat=36`. Envelope map keys 0..9: `0=b"QnIR-Intent"` (11 B), `1="v0.3.0-draft.8.4"` (16 B), `2="qir-enc-5"` (9 B), `3="qir-prof-ext-bootstrap-1"` (24 B), `4=[]`, `5=1`, `6=<200 B stream>`, `7=[]`, `8=[]`, `9=[]`. Framed stream words: `[0,0,4, 1,1,0,1,1,1,2^64-1,0, 1,1,0,1,1,1,2^64-1,0, 15,1,0,0, 16,0]` — block id 0, arity 0, 4 instructions: `CONST 0 bound(u64::MAX)`, `CONST 0 bound(u64::MAX)`, `EMIT kind=1 k=0`, `HALT`. Charges `20 + 4·4 = 36 U`.

## Git verification

`git diff --check` clean; pre-commit HEAD `c7d64fb2238379abef40ecd0319744b4cde000`.
