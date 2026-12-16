---
layout: page
title: QnLang T221 DCC/BOC text alignment (unset top, calibrated scope, five-state, pairwise skip)
description: DCC Profile draft.10 aligns the ceiling-composition text with the implemented unset-as-top semantics, scopes the calibrated bar to Q(reuse) and T_phys claims, and corrects the stale four-state wording to five; BOC v0.4.7 scopes pairwise lexicographic skips to pairwise ordering records so they cannot bypass the singleton complete-key rule; docs-only, no code changes
nav_exclude: true
---

# T221 — DCC/BOC text alignment (C4, C5, C7, C8, C9)

- Date: 2026-12-16.
- Baseline: `55e19b6e1d7959d196ab90cccdd37b7dbefd6227` (`main == origin/main`, clean; T220 sealed first under the standing check-last-sealing rule).
- Scope (F19 strict, docs-only): `docs/dcc_profile.md` (draft.10), `docs/boc.md` (v0.4.7), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer-level updates only). Forbidden untouched: all `src/*`, `docs/qnlang.md`, `docs/simemp.md`, `docs/qphy.md`, `docs/qnir*.md`, `docs/qnir_goldens.md`, `docs/index.md`, `README.md`, glossary. **Stopped uncommitted for review.**
- BOC draft rationale: with Tier-1 items closed (T217-T220), the next severity-by-coupling group is the profile/BOC text wave. C4 is safety-relevant normative text (a spec-faithful reader could erase a budget ceiling the code preserves); C5 is a constitutional decision-theory tension; C7/C9 are stale normative text; all are docs-only with ΔW = 0 and no code coupling.
- Preflight past-log check (anti-loop): the candidate subjects appear in prior logs only as (a) the T216 triage matrix rows C4/C5/C7/C8/C9, (b) carried-residual mentions in the T219/T220 receipts, and (c) the historical T96 four-state record. No prior task sealed any of these items; sequencing follows the T216 candidate ranking without reopening closed items (R3/Q5/C1/C2/D2/Q1-Q3/Q4/Q7-Q11).

## Verified findings (against sealed T220 baseline)

- C4 (B, spec text): `docs/dcc_profile.md` §4 declared unset-on-either-side ceilings remain unset under `min`, while `src/qnlangc/src/dcc.rs` meet (:203-208) and attenuate (:231-236) already implement top semantics (`Some` wins; unset only when both unset). Text/code divergence in the unsafe direction for `work_budget`/`leash_max`/`metabolic_cap`.
- C7 (B): §4 calibrated composition declared `false` forbids `reuse`/`bypass` advantage claims, contradicting the simemp §4.4 v1.4.4 decoupling already recorded at §1/§5 of the same file (§5 item 2 and the draft.6 amendment are correctly scoped; the §4 bullet was stale).
- C9 (B): §3.1 fail-closed resolution and §4 meet bullet still counted four closed lattice states; the registry has five since `qir-prof-loop-1` (draft.4 spec, T137/T138 code; `dcc.rs` five-state comment :191-193 and `canonical_ident` loop-1 discrimination).
- C8 (B minor): no empty inline code span exists in `docs/dcc_profile.md` source (checked: no backtick-wrapped include and no empty span in §1); the artifact was produced by the dossier renderer stripping an include in the excerpt. No source change; recorded as verified no-op.
- C5 (B): `docs/boc.md` §10.6 pairwise skip could, read literally, establish a selection for a singleton candidate with a decision-relevant `UNKNOWN` trailing Tier-2 metric by pairing it with a dominated decoy, contradicting §3.1's singleton fail-closed rule and §8.3. No BOC selector is implemented in code; `BOC-4-T07`/`BOC-4-T08` verdicts unaffected.

## Amendments applied (Axiom 13, additive)

- `docs/dcc_profile.md` draft.10 (Revision Record (v0.1.0-draft.10) owns the corrections): §4 ceiling bullet declares unset as top under `min`; §4 calibrated bullet scoped to `Q(reuse)` lookup-advantage and `T_phys` claims; §3.1/§4 corrected to the five closed lattice states. The §4 telemetry-unset sentence (any unset telemetry field forbids a `T_phys` claim) is unchanged: it is a conservative duration-claim bar, and telemetry composition is not implemented in `dcc.rs` today.
- `docs/boc.md` v0.4.7 (Revision Record (v0.4.7) + §10.6 pairwise-skip scope paragraph): a skip is a pairwise ordering record only and never establishes a complete Tier-2 key; §3.1 singleton fail-closed behavior cannot be bypassed by decoy pairing.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Seal check: T220 6-path diff + `git diff --check`, commit, push (ASKPASS shim retry, shim deleted), fetch + empty `diff -w` + `reset --hard` | T220 sealed `55e19b6e1d7959d196ab90cccdd37b7dbefd6227` | 0 | <300 s |
| SUCCESS | Preflight past-log scan (qnlang/qnir receipts + indexes for unset/pairwise/five-state/calibrated) + current-text reads (dcc_profile §3/§3.1/§4, boc §3.1/§10.6/BOC-4 rows, dcc.rs meet/attenuate) | items open, no prior sealing, no loop | 0 | read-only |
| SUCCESS | `cargo test --offline -q --test dcc_profile --test t182_gate14_affine` (sanity; no code changed) | **35/35** | 0 | 1.31 s |
| SUCCESS | Hygiene: `git diff --check`; include counts identical to HEAD on both docs (boc body carries no include tags before or after; no include added or removed); dollar unchanged on both docs (no new dollar sign added); backticks even; no BOM; boot at most 40 lines | EXIT=0 | 0 | — |

No `FAILURE` or `UNDECIDABLE` events. Docs-only task: no test surface exists for the amended normative sentences beyond the unchanged code behavior verified above.

## Residuals carried

- Next ranked waves: QnIR R4 reserve decomposition (code+spec, higher coupling), domain wave D1/D3-D12 (including the verified qm D4b math error and qphy D1/D12 adjacent to T219/T221 files), dossier errata P1-P7 regeneration, roadmap C6 corrections.
- Telemetry-field composition (`max` with unset) remains spec-only with the conservative any-unset-blocks-`T_phys` reading; aligning it with a future telemetry implementation is left to that task.
- QnIR and QnLang remain `[PENDING]`.
