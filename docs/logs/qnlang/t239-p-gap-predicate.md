---
layout: page
title: QnLang T239 P_gap Tier-2 predicate conformance (Step 6.3b decidable slice)
description: Code-only decidable slice of Step 6.3b under the SIMEMP fallback - dormant p_gap predicate in gates.rs implementing boc section 7.4 / simemp section 7 exactly (|R minus SupportedProfiles|, empty R malformed returning None, set semantics), conformance-tested against BOC-2-T05/T06/T14; saturation placement and support evidence remain UNRESOLVED by design (evidence-gated, trade-study priced); no spec text change
nav_exclude: true
---

# T239 — `P_gap` Tier-2 predicate conformance (Step 6.3b decidable slice)

- Date: 2026-12-16.
- Baseline: `b3012a844ecf8e75a3d3fe57a78fffa73fec8d54` (`main == origin/main`, clean; T238 sealed first under the standing check-last-sealing rule; the 10-second halt after T238 elapsed with no stop received).
- Scope (F19 strict, QnLang only): `src/qnlangc/src/gates.rs`, `src/qnlangc/tests/t239_p_gap.rs` (new), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer lines + test-count lines). Forbidden untouched: `src/qnir*`, `src/qnlangc-stage1/*`, every specification file (the predicate implements existing `boc.md` §7.4 / `simemp.md` §7 text verbatim), glossary, `docs/index.md`, `README.md`. **Stopped uncommitted for review** (auto-continue applies unless the user sends a stop).
- BOC rationale: Step 6.3b saturation placement is evidence-gated (the sealed trade study prices break-even at hundreds-to-thousands of reuses; placement remains UNRESOLVED by design). BOC preference ranking is undecidable; the SIMEMP fallback selects the closest decidable slice — the `P_gap` Tier-2 metric predicate itself, whose semantics are already fully decided in `boc.md` §7.4 / `simemp.md` §7 (`|R \ SupportedProfiles(c)|`, non-empty `R` mandatory, BOC-2 conformance rows T05/T06/T07/T14). No saturation, evidence, or invocation machinery is fabricated.
- Preflight past-log check (anti-loop): `P_gap` had zero code presence at baseline (full-text sweep: every hit was `saturating_*` arithmetic false positives); the Step 6.3b trade study (`docs/logs/qnir/step6-3b-saturation-trade-study.md`, registered at T230) prices saturation but implements no predicate and seals no placement. No prior task implemented `P_gap` in any artifact.

## Changes

- **Gates** (`gates.rs`): new dormant predicate `p_gap(required, supported) -> Option<u64>` next to `gate_list()`: set-difference semantics (duplicates collapse on both sides, support outside `R` ignored per BOC-2-T06), `None` for empty `required` (BOC-2-T14 malformed — never vacuous zero), `Some(|R \ Supported|)` otherwise. Dormant by design, following the T235 claim-predicate precedent: no `qnlangc` caller binds a required set or support evidence today (there is no BOC selector invocation in the compiler), so no verdict is fabricated and Step 6.3b remains `UNRESOLVED` as a placement decision.
- **Tests** (`t239_p_gap.rs`, 4 tests): BOC-2-T05 (five required, four supported → `Some(1)`), T06 (extra support outside `R` ignored → `Some(0)`), T14 (empty `R` → `None`, with and without support), set deduplication and zero-support full gap.

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T238 6-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard`; literal 10 s halt observed | T238 sealed `b3012a844ecf8e75a3d3fe57a78fffa73fec8d54`; 0 paths after reset; halt elapsed with no stop | 0 |
| SUCCESS | Preflight: `P_gap` definition read in `boc.md` §7.4 + conformance rows and `simemp.md` §7; code sweep for existing predicate | definition complete in spec; zero code presence confirmed | 0 |
| SUCCESS | `cargo test --offline -q --test t239_p_gap --test t235_telemetry_composition --test t236_diag_guidance` | 4 + 5 + 4 passed, 0 failed | 0 |
| SUCCESS | Hygiene on added lines; `git diff --check`; scope audit | EXIT=0; exactly the 5 scoped paths; boot ≤ 40 lines | 0 |

No full-suite rerun: targeted binaries cover the new predicate and its dormant-precedent neighbors; counts move +4 tests (321 → 325 by count). The predicate is unreachable from any admission path today, so no program behavior can change. No `FAILURE` or `UNDECIDABLE` events remaining.

## Residuals carried

- Step 6.3b saturation placement remains `UNRESOLVED` (evidence-gated; trade-study break-even data of record). `SupportedProfiles(c)` evidence and the BOC invocation binding of `R` remain future invocation-side work — the predicate consumes both, decides neither.
- Next under the auto-continue rule (after the 10-second halt, absent a stop): Stage-2 self-hosting scoping in the directed Alpha design — the seed-pipeline reproducer scope that defines measurable self-bootstrap for the Beta gate.
- QnIR and QnLang remain `[PENDING]`; SIMEMP/BOC remain CANDIDATE; no promotion claim is made.
