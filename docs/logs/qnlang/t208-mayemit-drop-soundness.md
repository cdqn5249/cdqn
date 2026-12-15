---
layout: page
title: QnLang T208 may_emit bool lowering, value-position Q(drop) rejection, affine effective-name fix
description: Closes the draft.25 may_emit result-type and Q(drop) value-form residuals - may_emit lowered as an identity returning the operand ref under a bool declaration, and Q(drop) returned its operand in value position despite a bang result type; T208 evaluates the may_emit operand under its own bound and emits bool CONST 1 at 4 U, rejects Q(drop) outside bare-statement position at gates, and matches the effective callee name in the affine consume switch so plain drop(c) consumes its container; qnlang draft.26; src/qnlangc 265/265 as shards
nav_exclude: true
---

# T208 — `may_emit` bool lowering, value-position `Q(drop)` rejection, affine effective-name fix

- Date: 2026-12-15.
- Baseline: `bf416b2a5b675a6157afc2236afb0486a5e899b3` (`main == origin/main`, clean; T207 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc/src/lower.rs` (`may_emit` arm ahead of the identity pass), `src/qnlangc/src/gates.rs` (statement-context threading in `walk`, value-position `Q(drop)` diag, affine effective-name fix), `src/qnlangc/tests/t208_mayemit_drop.rs` (new Shard-B suite, 5 tests), `docs/qnlang.md` (draft.26), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc/src/{parser,ast,modules,exposer,main}.rs`, `src/qnlangc-stage1/*` (disk-only LF normalization of lexer/parser/emit during the gate, `types.qnl` kept CRLF, restored afterwards), `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary. Zero new glossary slugs or `term.html` includes (qnlang 54/50 preserved). **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): T208 read-only `D(Task)` preflight (gates/lower `may_emit` and `drop` handling, Gate 13, §5.2/§6.4, fixture/test position scans); T207 receipt residuals queueing this task.

## Root cause (source-verified)

- **`may_emit` aliased its operand.** §5.2 declares `(v : T, tag : ident) -> bool`, but lowering returned `value(args[0], declared_ty)`: the operand ref (emitted under the operand's bound) was bound under the declared `bool`. In `qphy.qnl` the result was `0` typed `bool`; read in `Q(2:if)` it took the false branch, in `=` it was true only for operand value `1`, and in arithmetic the result bound word `1` could reject at runtime. The first T208 cut additionally propagated the `bool` bound *into* the operand, making `may_emit(Q(42), receipt)` runtime-fatal (`val > bound`) — caught by the new executing test and fixed by evaluating the operand under its own bound.
- **`Q(drop)` returned a value.** §5.2 gives it result `!`, but lowering returned the operand ref in every position; gates recorded affine consumption position-blind, so `Q(drop)(a) -> x;` passed gates and lower. A repo-wide position scan found zero non-statement uses (95 statement-start `.qnl` lines; plain-form `drop(` occurs nowhere), so rejection is zero-breakage.
- **Affine switch matched the raw name.** Generic `call` forms carry the callee ident in `args[0]`; the switch at former gates.rs:1823 matched raw `name` and targeted `args.first()`, i.e. the callee ident itself. Plain `drop(a);` therefore consumed a bogus key and false-reported `E_AFFINE_MISSING_DROP` (unreachable in-repo: zero plain-form uses).

## Changes

- **`lower.rs`:** ahead of the identity return in both call forms, `may_emit` evaluates its operand under its own bound (`declared_ty` intentionally not propagated), discards the ref, and emits bool `CONST 1` via `emit_bool_const(1)` (4 U). Arity remains the T207 check. All other identity wrappers unchanged.
- **`gates.rs`:** `walk` threads a `stmt` flag (direct `Block.stmts` children and top-level statement bodies only; every other recursion passes `false`). A `Q(drop)`/`drop` call with `stmt` clear records a span merged into check diags as `E_LOWERING_AMBIGUOUS` ("Q(drop) in value position"). The affine consume/borrow switch now matches the `effective` callee name and targets `move_args[0]`.
- **Tests (`t208_mayemit_drop.rs`):** executing parity for `may_emit(Q(0), receipt)` and `may_emit(Q(42), receipt)` (SUCCESS both artifacts, `B_hat` parity, true arm `out=7` taken, false arm not executed); `B_hat` = bare operand + 4 U with a differing envelope; value-position rejections (bind, binary operand, `Q(2:cons)` argument, pattern tail, plain form); statement-position admissions (top-level, block body, plain form; clean gates + lower); plain double-drop `E_AFFINE_DOUBLE_CONSUME`.
- **Docs:** `qnlang.md` draft.26 (revision record, §5.2 `may_emit`/`Q(drop)` notes, §7.1 identity row without `may_emit` plus its own 4 U bool-`CONST` row), this receipt, index line, `CONTEXT_BOOT.md`.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `bf416b2` clean; pre-reads complete | complete | 0 | — |
| FAILURE | Targeted v1: `--test t208_mayemit_drop` | `4/5` — executing `Q(42)` case fatal `val > bound`: operand evaluated under the result `bool` bound (`bnd 1`) | 101 | 0.18 s test time |
| SUCCESS | Fix (operand evaluated under its own bound): targeted `--test t208_mayemit_drop --test worked --test lower --test t182_gate14_affine` | `43` passed (5+16+7+15) | 0 | <10 s |
| SUCCESS | Shard A1: `--test stage1_lexer` (seeds LF-normalized on disk) | `4` passed | 0 | 9.04 s |
| SUCCESS | Shard A2: `--test split` | `9` passed | 0 | 2.86 s |
| SUCCESS | Shard A3: `--test stage1_parser` | `5` passed | 0 | 25.59 s |
| SUCCESS | Shard A4: `--test stage1_emit` | `15` passed | 0 | 102.67 s |
| SUCCESS | Shard B (27 binaries incl. new `t208_mayemit_drop`) | `205` passed | 0 | 42.73 s |
| SUCCESS | Shard C1: `--test stage2_pipeline_seed` | `10` passed | 0 | 173.24 s |
| SUCCESS | Shard C2: `--test stage2_dynemit` | `17` passed | 0 | 180.09 s |
| SUCCESS | Restore CRLF checkout form; seed git diff empty; all 8 seed pins intact (types raw `be1e5d89`, cbor `67e02e42`, lexer `b768079d`, parser `39bb0068`, emit `af1df81a`, pipeline `ef55bf30`, dynemit `2039bca0`, driver_test `81838018`) | verified | 0 | <5 s |
| SUCCESS | Hygiene: `git diff --check`; qnlang bijection 54/50; backticks even; dollar 0 in docs; no BOM; boot ≤ 40 lines | EXIT=0 | 0 | — |

One `FAILURE` event (the bound-leak in the first cut), recorded with its fix. No command above the runbook `300s` ceiling. Full gate: `265` tests as shards (A `33` + B `205` + C1 `10` + C2 `17`), `536.22s` summed wall across shards, not a single command.

## Frozen artifacts

No seed byte, pin, or opcode changes. The `qphy`/`qbio` fixture envelopes each gain one bool `CONST` op (`B_hat` +4 U, sha changes); no test pinned their sha/`B_hat` (asserts are ok/length/determinism only, all green). QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried (out of scope for T208)

- **Gate-13 textual hole:** authorization accepts a raw `source.contains("may_emit(")` substring (gates.rs G8/G13), so comments or strings containing that text satisfy it; and the `may_emit = false` profile branch scans contract strings only, so an expression-form `may_emit(...)` under such a profile is not rejected there. A token-level authorization check is a follow-up.
- **`Qchem` doc-vs-gate gaps:** §5.7 "`Q(bypass)` catalysis" has zero code/fixture coverage; no gate requires the `metric_dot = Q(0)` form or explicit `Q(2:chirality)`; the `Species` variant in the qchem fixture/spec is declared but never constructed or matched.
- **`Q(6:sym)` symmetry semantics:** still a symbolic head with no lowering (fail-closed since T207); symmetry-aware contraction remains `[PENDING]`.
- **`may_emit` under a non-bool binding:** the result is now a genuine `1`, which fits any bound ≥ 1; binding it under a container-typed declaration is the pre-existing unchecked-bind class, not addressed here.
