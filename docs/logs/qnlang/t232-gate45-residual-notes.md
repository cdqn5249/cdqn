---
layout: page
title: QnLang T232 Gate-4/Gate-5 residual documentation (qnlang draft.35, Q6a/Q6b)
description: Docs-only addition of the two section 6.2 residual notes owed since T209 - Gate 4 PROMOTE raw-text witness with AST-witness prerequisite before any root lowering, and Gate 5 dead-by-design proof exemption (no proof contract item in the parser closed set) - owned by the new draft.35 revision record; no gate predicate, diagnostic, grammar, or seed change
nav_exclude: true
---

# T232 — Gate-4/Gate-5 residual documentation (qnlang draft.35, Q6a/Q6b)

- Date: 2026-12-16.
- Baseline: `8c2d8fab25d259052a0ff19b17d275fb0ecbfdf1` (`main == origin/main`, clean; T231 sealed first under the standing check-last-sealing rule; this task proceeds under the user's standing auto-continue instruction).
- Scope (F19 strict, one spec file): `docs/qnlang.md` (draft.35), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer-level lines only). Forbidden untouched: `src/*`, glossary, `docs/index.md`, `README.md`, every other specification. **Stopped uncommitted for review** (auto-continue applies unless the user sends a stop).
- BOC rationale: Q6a/Q6b are the last documentation-debt items in the T224 ranked queue. Both are fail-closed residuals recorded at T209 whose §6.2 notes were owed; neither requires a code change to document honestly, and inventing one (AST witnesses) without a consumer (root lowering / proof-carrying index admission) would be unpriced design. Severity is low (benign, fail-closed), coupling zero, ΔW zero by construction.
- Preflight past-log check (anti-loop): Q6a/Q6b appear as T216 triage rows and T209 residuals; draft.27 (T209) already notes Gate 4's textual witness in passing but states no prerequisite and no false-positive class, and no §6.2 note exists for the Gate-5 exemption. Code facts re-verified at this baseline: G4 `source.contains("PROMOTE")` at `gates.rs:1436`; G5 substring test at `gates.rs:1458`; parser closed contract-item set at `parser.rs:426-483` (`Qs`, `Qphy`, `Qbio`, `Qchem`, `Qlog`, `budget`, `leash`, `metabolic_cap`, `may_emit`, `nonzero` — no `proof` item; `_ => E_GRAMMAR`).

## Changes

- `docs/qnlang.md` §6.2 gains two residual paragraphs: (Q6a) Gate 4's witness is a raw-text substring test — a string literal/comment containing `PROMOTE` satisfies it (the class closed for Gates 8/11/13 at draft.27) — benign only because no root-lowering admission path exists, with an explicit prerequisite that an AST-level promotion item MUST replace it before any root lowering; (Q6b) Gate 5's `proof` substring exemption is dead by design (no such contract item; satisfiable only incidentally via identifier choice such as `Qs(proof, ...)`, and distinct from Gate 3's live `nonzero(...)` item), with an AST-witness prerequisite before any proof-carrying index admission.
- New **Revision record (v0.1.0-draft.35)** after draft.34, owning the additions; front-matter and metadata-table versions bumped to draft.35. No gate table row, predicate, diagnostic code, grammar, charge, seed, or pin changes.

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T231 4-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard` | T231 sealed `8c2d8fab25d259052a0ff19b17d275fb0ecbfdf1`; 0 paths after reset | 0 |
| SUCCESS | Preflight code reads: `gates.rs` G4/G5 blocks, `parser.rs` `parse_contract_item` closed set, §6.2 gate table | mechanisms and line anchors as recorded above | 0 |
| SUCCESS | Post-edit bijection recount | `qnlang.md` 50 declared == 50 embedded distinct; dollar count 0 (zero added) | 0 |
| SUCCESS | Hygiene on added lines; `git diff --check`; scope audit | EXIT=0; exactly the 4 scoped paths; boot ≤ 40 lines | 0 |

No test runs: docs-only residual documentation; both gate behaviors are byte-identical to the sealed implementation (fail-closed), so the T224-verified counts are unaffected by construction. No `FAILURE` or `UNDECIDABLE` events.

## Residuals carried

- The T224 ranked queue is now exhausted at the documentation level. Remaining open items are decision-gated, not docs waves: Step 6.3b saturation (`P_gap = UNRESOLVED`, needs multi-host evidence), the 16-rule `OP_BYPASS` suite (Layer-3 owned by `qexpr.md` §4.6.1), Gate-4/Gate-5 AST witnesses (prerequisites recorded here, consumers do not yet exist), both-arms-break narrowing (documented conservative rejection), and DCC telemetry composition (spec-only by decision at T221).
- QnIR and QnLang remain `[PENDING]`; no promotion claim is made.
