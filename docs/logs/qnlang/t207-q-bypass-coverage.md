---
layout: page
title: QnLang T207 Q(bypass) contraction coverage and doc alignment
description: Closes the Q(bypass) zero-coverage residual - the lower.rs normalization arm for a call named Q(bypass) was unreachable, bare symbolic qprim values decoded silently as Q(0), and zero-argument identity applications indexed an empty slice; T207 deletes the dead arm, fails symbolic qprim values closed, checks declared identity arity, and records the sixteen-rule OP_BYPASS suite as Layer-3 owned and unapplied by qnlangc; qnlang draft.25
nav_exclude: true
---

# T207 — `Q(bypass)` contraction coverage and doc alignment

- Date: 2026-12-15.
- Baseline: `8d8b79e15fff257f1b98d2ead2a14d7abf0d38c7` (`main == origin/main`, clean; T206 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc/src/lower.rs` (dead-arm deletion, symbolic-`qprim` fail-closed, identity-arity check), `src/qnlangc/tests/lower.rs` (four additive tests), `docs/qnlang.md` (draft.25), this receipt, `docs/logs/qnlang/index.md`, and `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc/src/{parser,gates,ast}.rs`, `src/qnlangc-stage1/*` (disk-only LF normalization of lexer/parser/emit during the gate, `types.qnl` kept CRLF, restored afterwards), `src/qnir*`, `docs/qnir*`, `docs/qnPrimitive.md`, `docs/qexpr.md`, `docs/simemp.md`, `docs/index.md`, glossary. Zero new glossary slugs or `term.html` includes. **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): T207 read-only `D(Task)` preflight (lower normalization and identity sites, parser/gates/ast handling, `qnlang.md` §3.2/§5.2/§7.1, `qnPrimitive.md` §1.16, `qexpr.md` §4.6.1, `simemp.md` §4.4 v1.4.4, tests/fixtures); prior record `stage0-t39-t40-readiness-audit.md` (frozen; its `unwrap_id` line references no longer exist) and the T206 receipt residual queueing this task.

## Root cause (source-verified)

The normalization arm at former `lower.rs:383-385` matched a `Call` node literally named `Q(bypass)`. That shape is unreachable: the parser mints `Call` names only from its unary/binary built-in sets, `unary_minus`, `tilde`, and the generic `call` form, while `Q(bypass)` parses as a symbolic `qprim` with core `bypass`. The bypass map was therefore always empty and its resolver was the identity. Observable consequences at the sealed baseline:

- `Q(bypass)(e)` parses as the generic call form with a `qprim` callee head; the callee-name match fails and lowering rejects it fail-closed as an undeclared built-in call.
- A bare `Q(bypass)` or `Q(6:sym)` **value** parsed as a symbolic `qprim` and decoded through the numeric lane with a parse fallback of `0`, silently emitting `CONST 0` under the declared bound.
- The reachable zero-cost surface (the nine identity wrappers of §7.1 step 2) read its first operand without an arity check in the generic-call form: a zero-argument application indexed an empty slice (compiler panic, not a diagnostic), and extra operands were silently dropped.
- No sixteen-rule contraction and no bypass receipt witness exist; `x + Q(0)` and `x * Q(1)` keep their ordinary `CONST` + `ADD`/`MUL` charges (8 U), contrary to the §7.1 step-1 sentence read as a compiler obligation.

## Changes

- **`lower.rs`:** the `identity_arity` helper declares the operand count of the nine-name identity surface (`1` for `scale_leaf`/`align`/`cut`/`drop`/`reuse`; `2`, value plus declared witness, for `leash`/`metabolic_cap`/`may_emit`/`modal_as`); both the generic-call form and the built-in-name form check it before reading the operand and diagnose `E_LOWERING_AMBIGUOUS` with expected/actual counts on mismatch. The `QPrim` value arm now fails closed on a non-numeric (symbolic) core instead of decoding it as `Q(0)`; numeric anchors are unchanged. The dead `Q(bypass)` normalization arm, the `bypass` map field, and the `resolve` walker are deleted.
- **Tests (`tests/lower.rs`):** `t207_identity_builtins_emit_no_opcode` (`scale_leaf`/`align` envelopes and `B_hat` byte-identical to the bare operand), `t207_identity_builtins_require_declared_arity` (six zero-argument applications fail closed with a diagnostic, no panic), `t207_bypass_call_form_fails_closed`, and `t207_symbolic_qprim_values_fail_closed` (both symbolic heads rejected; a numeric anchor still lowers).
- **Docs:** `qnlang.md` draft.25 (revision record, §3.2 sealed-status sentence, §5.2 `Q(drop)`/`may_emit` lowering notes, §7.1 step-1 qualification, identity-arity rows, and a `[PENDING]` `Q(bypass)` table row), this receipt, index line, `CONTEXT_BOOT.md`.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `8d8b79e` clean; read-only preflight reads complete | complete | 0 | — |
| SUCCESS | Targeted: `--test lower` | `7` passed (3 prior + 4 new) | 0 | 0.01 s test time |
| SUCCESS | Shard A1: `--test stage1_lexer` (seeds LF-normalized on disk) | `4` passed | 0 | 9.5 s |
| SUCCESS | Shard A2: `--test split` | `9` passed | 0 | 2.85 s |
| SUCCESS | Shard A3: `--test stage1_parser` | `5` passed | 0 | 24.6 s |
| SUCCESS | Shard A4: `--test stage1_emit` | `15` passed | 0 | 100.68 s |
| SUCCESS | Shard B (remaining 26 binaries, incl. the 4 new `lower` cases) | `200` passed | 0 | 42.53 s |
| SUCCESS | Shard C1: `--test stage2_pipeline_seed` | `10` passed | 0 | 169.02 s |
| SUCCESS | Shard C2: `--test stage2_dynemit` | `17` passed | 0 | 178.48 s |
| SUCCESS | Restore CRLF checkout form for lexer/parser/emit | `git status` shows only the T207 paths | 0 | <5 s |
| SUCCESS | Hygiene: `git diff --check`; backticks even; dollar 0 in task docs; no BOM/tabs/trailing whitespace on added lines; boot ≤ 40 lines; qnlang includes unchanged | EXIT=0 | 0 | — |

No `FAILURE` event and no command above the runbook `300s` ceiling. Full gate: `260` tests as shards (A `33` + B `200` + C1 `10` + C2 `17`), `527.66s` summed wall across shards, not a single command; the targeted `lower` run above is iteration evidence, not part of the gate sum.

## Frozen artifacts

No seed byte, pin, opcode, charge, or fixture changes. Stage-1 LF pins unchanged (`lexer` `b768079d`, `parser` `39bb0068`, `emit` `af1df81a`, `pipeline` `ef55bf30`, `dynemit` `2039bca0`); `types` `be1e5d89` (CRLF), `cbor` `67e02e42` untouched. Valid-program envelopes are bit-identical (the identity tests assert envelope equality, and the full §6.4 fixture set passes unchanged). QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried

- **Sixteen-rule suite unimplemented:** the `OP_BYPASS` contractions of `docs/qexpr.md` §4.6.1 (add-`Q(0)`, multiply-by-`Q(1)`/`Q(0)`, factorials, powers, roots, rotor/nilpotency rules) remain Layer-3 canonical semantics, `[PENDING]` in `qnlangc`; implementing them is a separate scoped task with golden re-pinning.
- **`may_emit` result-type mismatch:** the §5.2 signature returns `bool` but lowering returns the operand ref; binding the result under a `bool` declaration is not checked against the operand type. Documented in draft.25; a type-check fix is a follow-up.
- **`Q(drop)` value-form:** lowering returns the operand ref, so binding `Q(drop)(arr)` as a value would escape the affine consumption the gates record; statement-position use is fail-closed consistent. Documented in draft.25; follow-up.
- **`Q(6:sym)` symmetry semantics:** still a symbolic head with no lowering; only the fail-closed rejection is new.
- **§5.7 catalysis claim:** `Qchem` requiring `Q(bypass)` catalysis remains uncovered by any §6.4 program.
- No receipt witness is emitted for identity wrappers, matching the corrected §7.1 row.
