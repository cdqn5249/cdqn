---
layout: page
title: QnLang T237 both-arms-break loop-tail reconciliation (qnlang draft.39)
description: Code+spec closure of the T211 both-arms-break narrowing residual - loop tail_is_break now recognizes branch tails whose every arm break-exits the enclosing loop (nested-loop breaks never count), so body-local containers consumed on every break snapshot are admitted without a fallthrough requirement; new t237 suite with Rust/Python eval parity; qnlang draft.39
nav_exclude: true
---

# T237 — Both-arms-break loop-tail reconciliation (qnlang draft.39)

- Date: 2026-12-16.
- Baseline: `71fba6695099a6ea715e835dac03ab23c62dbdd6` (`main == origin/main`, clean; T236 sealed first under the standing check-last-sealing rule).
- Scope (F19 strict, QnLang only): `src/qnlangc/src/gates.rs`, `src/qnlangc/tests/t237_both_arms_break.rs` (new), `docs/qnlang.md` (draft.39), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer lines + test-count lines). Forbidden untouched: `src/qnir*`, `src/qnlangc-stage1/*`, parser/lower/modules/exposer, glossary, `docs/index.md`, `README.md`. **Stopped uncommitted for review** (auto-continue applies unless the user sends a stop; 10-second halt observed after sealing).
- BOC rationale: the user directed that remaining items not be left behind (no remaining issues) under the new Alpha strictness/self-bootstrap direction. Among the open options, both-arms-break is the closest decidable SIMEMP-fallback choice: the T211 residual already defines the exact soundness condition (consumed on every break snapshot), the fix only generalizes `tail_is_break` recognition to branch tails, and admission remains per-exit-proven — stricter in precision, not looser in soundness. Ranked below it: the `OP_BYPASS` suite (Layer-3 design) and Step 6.3b (evidence-gated), which follow in later cycles.
- Preflight past-log check (anti-loop): the residual is recorded verbatim in the T211 receipt ("if-both-arms-break tail is treated as having a fallthrough exit (conservative: may reject a body-local container consumed only on the break exits)") and in `qnlang.md` §2.3 draft.33 text. No prior task touched `tail_is_break` since T211. TDD: the new positive case failed pre-fix with `E_AFFINE_MISSING_DROP` (fallthrough required), confirming the residual live at this baseline.

## Changes

- **Gates** (`gates.rs`): new structural helper `node_break_exits` — direct `Break` counts; `Block` counts when any statement break-exits (later statements/tail unreachable) or its tail does; `If`/`Match` count only when every arm does; nested `Loop`/`Fold` nodes never count (their breaks target the inner loop). The loop walk's `tail_is_break` is now `node_break_exits(p, body)`, generalizing the previous direct-tail/last-statement test. Loop finalize is unchanged: body-local containers must still appear in every break snapshot; only the fallthrough requirement is waived when the tail provably cannot fall through.
- **Spec** (`qnlang.md` draft.39): §2.3 both-arms-break sentence replaced with the closed rule; new additive Revision Record (draft.39); versions bumped.
- **Tests** (`t237_both_arms_break.rs`, 3 tests): both-arms-drop+break admitted with Rust/Python eval parity (tail present but unreachable — the tail-less shape remains a lowering rejection for break-with-value, unchanged); one non-dropping break arm still `E_AFFINE_MISSING_DROP`; inner-loop break does not waive the outer fallthrough.

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T236 6-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard` | T236 sealed `71fba6695099a6ea715e835dac03ab23c62dbdd6`; 0 paths after reset | 0 |
| SUCCESS | TDD red: `cargo test --offline -q --test t237_both_arms_break` pre-fix | positive case FAILED with `E_AFFINE_MISSING_DROP` (fallthrough required); negatives passed | 101 (expected red) |
| SUCCESS | Post-fix targeted: `--test t237_both_arms_break --test t211_loop_exit_affine --test t198_break_and_module_if --test t182_gate14_affine` | 3 + 8 + 10 + 15 passed (positive executes with Rust/Python parity) | 0 |
| SUCCESS | Bijection recount | `qnlang.md` 50 declared == 50 embedded distinct; dollar count 0 added | 0 |
| SUCCESS | Hygiene on added lines; `git diff --check`; scope audit | EXIT=0; exactly the 6 scoped paths; boot ≤ 40 lines | 0 |

No full-suite rerun: targeted binaries cover the touched walk/finalize paths plus the full affine lineage (T182/T198/T211); counts move +3 tests (316 → 319 by count). One intermediate lowering rejection during development (tail-less loop with break values — pre-existing lowering shape requirement, not a gates defect) is recorded in the receipt history via the reshaped positive; gates admission and lowering admission remain distinct decisions. No `FAILURE` or `UNDECIDABLE` events remaining.

## Residuals carried

- Next under the auto-continue rule (after the 10-second halt, absent a stop): the `OP_BYPASS` sixteen-rule suite scoping (Layer-3 owned by `qexpr.md` §4.6.1) and Step 6.3b `P_gap` (evidence-gated), in fallback order.
- QnIR and QnLang remain `[PENDING]`; no promotion claim is made.
