---
layout: page
title: QnLang T233 Gate-4 AST promote witness (qnlang draft.36, Q6a closed)
description: Code+spec fix closing the Q6a residual documented at T232 under the SIMEMP fallback (BOC undecidable without a root-lowering consumer, closest decidable option is the AST witness itself) - parser gains a bare promote contract item, Gate 4 counts parsed contract items by effective callee name instead of the raw-text source.contains test, new t233 discriminator suite; qnlang draft.36
nav_exclude: true
---

# T233 — Gate-4 AST `promote` witness (qnlang draft.36, Q6a closed)

- Date: 2026-12-16.
- Baseline: `a72655db2cd9d0ad63fbaf0143c4573cc9342558` (`main == origin/main`, clean; T232 sealed first under the standing check-last-sealing rule).
- Scope (F19 strict, QnLang only): `src/qnlangc/src/parser.rs`, `src/qnlangc/src/gates.rs`, `src/qnlangc/tests/t233_gate4_promote_ast.rs` (new), `docs/qnlang.md` (draft.36), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer lines only). Forbidden untouched: `src/qnir*`, `src/qnlangc-stage1/*`, glossary, `docs/index.md`, `README.md`. **Stopped uncommitted for review** (auto-continue applies unless the user sends a stop; task-end halt of 10 s observed before any successor task).
- BOC rationale: the T232 receipt left Q6a decision-gated (AST witness prerequisite recorded, no consumer exists). Under the user's stated fallback — BOC undecidable (no root-lowering proposal to rank) → SIMEMP constraints → closest decidable option — the closest-to-SIMEMP choice is to land the AST witness now: it closes a Tier-1 `I_Sec` false-positive class (a string literal or comment token satisfying an authorization gate) using the exact mechanism Gates 8/11/13 already use, with zero admission-path change. Alternatives ranked below it: documenting only (already done at T232), and deferring until root lowering is designed (leaves the textual witness as the template a future author would copy).
- Preflight past-log check (anti-loop): Q6a is the T216 triage row + T209 residual + T232 §6.2 note; no prior task touched the G4 witness. AST probe during development (temporary test, removed before sealing) showed ordinary call forms desugar to `Call{name:"call", args[0]=Ident(...)}`, so the pre-existing direct `name == "root"/"sqrt"` comparison could not match them — the old Gate 4 was doubly defective (textual witness, and unreachable for the generic call form). No fixture in the tree calls `root`/`sqrt` or spells textual `PROMOTE` (verified by sweep), so no existing program changes admission.

## Changes

- **Parser** (`parser.rs` `parse_contract_item`): new bare `promote` contract item (`"Qchem" | "Qlog" | "promote" => Ok(name)`), alongside the existing closed set.
- **Gates** (`gates.rs` G4): the `source.contains("PROMOTE")` test is replaced by (a) effective-callee resolution for generic `call` forms (callee ident in `args[0]`, as T209 does for `may_emit`/`halt_with`), and (b) a counted-item check `contract_items(c).any(|i| i == "promote")` over declared contract tags, mirroring Gate 3's `nonzero` counting. Diagnostic `E_UNPROMOTED_ROOT` retained; expected/remedy text updated to the contract-item form.
- **Spec** (`qnlang.md` draft.36): §4 `contract_item` grammar gains `"promote"`; §6.2 Gate-4 row trigger reworded to "without a `promote` contract item"; the draft.35 Q6a residual paragraph is closed in place (historical text preserved, closure recorded); new additive Revision Record (draft.36) owns the changes. Front-matter/metadata versions bumped to draft.36.
- **Tests** (`t233_gate4_promote_ast.rs`, 3 tests): root call without the item rejects; textual `PROMOTE` token (uppercase binder) without the item still rejects; `promote` contract item authorizes (no G4 diagnostic).

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T232 4-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard` | T232 sealed `a72655db2cd9d0ad63fbaf0143c4573cc9342558`; 0 paths after reset | 0 |
| SUCCESS | Preflight: `PROMOTE` sweep over `src/**` (no fixture uses it); AST probe of call forms (temporary test, removed) | desugared generic-call form confirmed; effective-name resolution required | 0 |
| SUCCESS | `cargo test --offline -q --test t233_gate4_promote_ast --test t209_gate13_ast` | t233 3/3, t209 5/5 passed | 0 |
| SUCCESS | Adjacent suites: `--test dcc_profile --test t56_safety_gates --test gates_scope_collision` | 20 + 5 + 4 passed, 0 failed | 0 |
| SUCCESS | Bijection recount | `qnlang.md` 50 declared == 50 embedded distinct (no include added or removed); dollar count 0 added | 0 |
| SUCCESS | Hygiene on added lines; `git diff --check`; scope audit | EXIT=0; exactly the 7 scoped paths; boot ≤ 40 lines | 0 |

No full-suite rerun: targeted binaries cover the touched paths (parser contract items, gates G4, and the adjacent contract/gate suites); a full §4.1 shard rerun remains the seal-gate alternative if the reviewer requires it. Counts move only by the +3 new tests (301 → 304 by count). No `FAILURE` or `UNDECIDABLE` events remaining (two initial test failures during development — whole-string contract comparison and the desugared-call name — were diagnosed by AST probe and fixed same-task; recorded here for completeness).

## Residuals carried

- Next under the auto-continue rule (after the 10 s halt, absent a stop): Gate-5 dead exemption removal (Q6b code side), the closest remaining SIMEMP-fallback decidable option.
- Root lowering remains absent; the `promote` item presently guards a path with no admission riding on it, by design.
- QnIR and QnLang remain `[PENDING]`; no promotion claim is made.
