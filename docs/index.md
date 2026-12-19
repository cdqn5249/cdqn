---
layout: default
title: CDQN Documentation Portal
description: Root documentation portal and provisional architectural thesis for the CDQN project and SIMEMP constraints.
version: 1.14.11
updated: 2026-12-17
author: Christophe Duy Quang Nguyen
license: Scaling Source License (SSL) 1.0
license_file: LICENSE.md
license_location: repository root
file_repo_path: docs/index.md
parent_repository: https://github.com/cdqn5249/cdqn
permalink: /
terms_used:
  - advantage-margin
  - boc-policy
  - cdqn
  - chronosa
  - computational-consistency
  - compute-unit-u
  - dependencies-determinism
  - derivative-work
  - dimension-d
  - discrete-exterior-calculus
  - epistemic-anchorage
  - existential-invariant
  - latency-telemetry-envelope
  - licensed-work
  - local-first
  - metric-exhaustion
  - no-implicit-rule
  - open-core-invariant
  - operational-agility
  - paternity-reference
  - payload
  - q-anchor
  - q-array
  - q-bypass
  - q-even
  - q-event
  - q-matrix
  - q-odd
  - q-patterns
  - q-reuse
  - q-stream
  - q-table
  - q-workflows
  - q0
  - q1
  - qbio
  - qchem
  - qexpr
  - qlog
  - qn
  - qn-rsi
  - qnir
  - qphy
  - receipt
  - remainder-r
  - scaling-threshold
  - simemp
  - simemp-gateway
  - structural-indirection
  - successor-morphism
  - terminal-exactness
  - universal-envelope
  - zoom-z
---

# CDQN Documentation Portal

> **Qnv2 (CANDIDATE, Axiom 13):** [Qnv2 hub](/cdqn/v2/) · [des0.1](/cdqn/v2/des0_1.html) · [qnv1-archive](https://github.com/cdqdn5249/cdqn/tree/qnv1-archive) (frozen Qnv1 baseline).
> Qnv2 adds receipts/spec docs only; Qnv1 unchanged.

**Project:** {% include term.html id="cdqn" %} — Chained and Distributed Quang Numbers  
**Author:** Christophe Duy Quang Nguyen  
**License:** [Scaling Source License (SSL) 1.0](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md)  
**Repository:** [https://github.com/cdqn5249/cdqn](https://github.com/cdqn5249/cdqn)  
**Status:** Canonical Architectural Portal — Milestone 2 [LAUNCHING] (QnIR [PENDING]; QnLang [PENDING])

Copyright (c) 2026 Christophe Duy Quang Nguyen. All rights reserved.

---

## Document Metadata

| Field | Specification |
|---|---|
| **Portal Title** | CDQN Documentation Portal |
| **Version** | 1.14.11 |
| **Last Updated** | 2026-12-17 (Bao Loc, Vietnam) |
| **Author** | Christophe Duy Quang Nguyen |
| **License** | [Scaling Source License (SSL) 1.0](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |
| **Status** | Canonical Architectural Portal — Milestone 2 [LAUNCHING] (QnIR [PENDING]; QnLang [PENDING]) |

---

## Review Integration Record (v1.13.0)

**Source:** [`docs/AiReviews/AiReviewQnIRv0.2.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/AiReviewQnIRv0.2.md) — the Loop-2 adversarial review transcript (Kimi K3.1-Pro, October 2026; verdict "major revision; do not promote QnIR v0.2 to the canon") — together with the committed review-integration records of the canon wave it anchored: `docs/abstractionLayers.md` v1.9.1, `docs/simemp.md` v1.3.0, `docs/qnPrimitive.md` v1.4.0, `docs/qlog.md` v1.2.0, `docs/qm.md` v1.4.0, `docs/qm_geometry.md` v1.3.0, and the glossary wave (`docs/_data/glossary/primitives.yml`: `q-reuse` definition refresh; *Latency Telemetry Envelope* and *Advantage Margin* registered). This update discharges the final queued item of that wave: the portal-level review-program pointer (the optional item of the Loop-2 integration triage; QnIR remains [PENDING]).

**Decision:** a new **Adversarial Review Program** section is added between §4 and §5 as a purely additive update — no existing heading is renumbered and no existing body line is mutated, per **Axiom 13** — giving the Documentation Portal its first on-site pointer to the review program and its artifacts of record. No withdrawn wording exists in this update. Front matter `terms_used` is extended for the first time in the wave (50 → 53) to admit three newly referenced term includes — `qnir`, `latency-telemetry-envelope`, `advantage-margin` — the latter two being the first `term.html` exercises of the glossary registrations committed in the glossary wave; include parity is preserved (distinct ids == `terms_used` entries). A companion `docs/_data/navigation.yml` entry for the review program remains unbudgeted and is not part of this update.

| Change | Sections | Provenance | Status |
|---|---|---|---|
| New "Adversarial Review Program" section: Loop-1/Loop-2 program description, artifacts of record (both transcripts, GitHub blob links per house pattern), committed integration-wave inventory, and the QnIR [PENDING] status reaffirmation with the v0.3 repair-sequence pointer | New section between §4 and §5; front matter + Document Metadata bumped | Loop-2 integration triage (optional closing item); the six committed review-integration records + glossary wave | CANDIDATE |

---

## Standing Queue Record (v1.14.0)

**Source:** the two committed registry discharges of 2026-10-28 — the glossary wave II (`docs/_data/glossary/primitives.yml`: the `q-table` definition re-issued from the single-axis "breakeven inequality" wording to the Two-Axis Consequentiality Breakeven form, discharging the glossary promise queued by the committed `docs/qphy.md` v1.1.0 record and pre-flagged by the `docs/qstructures.md` v0.2.0 record) and the `docs/_data/navigation.yml` "Adversarial Review Program" registry entry (discharging the companion entry that the v1.13.0 Decision record above explicitly left unbudgeted) — together with the five validated BOC strategy sessions of 2026-10-29 (conversion warrant: Observation Interface Ω and trace refinement; Q(reuse) residency and the Memory Wall reading; storage semantics: residency classes, lifecycle state machine, retention classes; the Q(anchor) over-time re-derivation from canon: dual predicate, witness ladder, qlog §8 regimes; anchor persistence and evidence residency on the physical node). The sessions validated existing design where the canon already carried it (qlog §8 crystallization/fracture ladder; qphy §5 calibration spectrum; abstractionLayers §8.4 consensus) and surfaced new explicit content where it did not.

**Decision:** a two-part purely additive update per **Axiom 13** — no existing heading is renumbered, no existing body line is mutated, and no withdrawn wording exists. (1) **Receipt closure** (this record): the two registry discharges above are acknowledged and the v1.13.0 unbudgeted-companion flag is retired; the flagged sentence remains verbatim in the v1.13.0 record. (2) A new **Standing Governance Queue** section is added after the Adversarial Review Program section: six priced, trigger-gated governance entries banked under the BOC policy of `docs/simemp.md` §7 — governance metadata only (scope, trigger, owner slot per entry), no design content, and no new glossary registrations under the no-dead-entries discipline (no canon file yet references any candidate term). The section exercises no term include beyond ids already listed in front matter `terms_used`; include parity is preserved (distinct ids == `terms_used` entries, 53 == 53). Every entry is maintained as CANDIDATE pending deterministic measurement, BOC selection, and Q(rsi) sealing when its trigger fires. QnIR remains [PENDING]; the main line remains the v0.3 minimal executable core per the Loop-2 repair sequence.

| Change | Sections | Provenance | Status |
|---|---|---|---|
| New "Standing Governance Queue" section (six trigger-gated entries Q1–Q6) + receipt closure of the two committed registry discharges (glossary wave II `q-table` two-axis re-issue; navigation.yml review-program entry) | New record section after the v1.13.0 record; new content section between the Adversarial Review Program section and §5; front matter + Document Metadata bumped; `terms_used` unchanged (53) | 2026-10-29 BOC strategy sessions (five validated derivations); committed registry wave of 2026-10-28 | CANDIDATE |

---

## Editorial Correction Record (v1.14.1)

**Source:** the cross-file dependency registered by the committed `docs/simemp.md` v1.2.0 record ("`docs/index.md` — the SSL scaling-threshold table there quotes 3 of 5 thresholds (a touch-up may ride along a later index update)"). **Decision:** under **Axiom 13** this file is a new versioned artifact; the registered touch-up rides this update as an editorial correction applied directly and recorded here — the §5 scaling-threshold enumeration is completed from 3 of the 5 thresholds of `LICENSE.md` §1.5 to all 5 (annual gross revenue >1,000,000 USD and capital raised/enterprise valuation/AUM >5,000,000 USD added ahead of the three operational thresholds, which stand unchanged); no heading is renumbered, no other body line is mutated, no withdrawn wording exists, `terms_used` unchanged (53 == 53), and QnIR remains [PENDING].

---

## Revision Record (v1.14.3)

**Source:** the T141 read-only portal preflight at `c3e24679` (complete inventory of `docs/`, the `_config.yml` exclude list, navigation coverage against on-disk specs, the term-include bijection, and a math-delimiter audit), discharged as this consolidated portal sync. **Decision:** purely additive update per **Axiom 13** — all prior records, the milestone diagram, and all math content are preserved verbatim; the only in-place corrections are the §2 implementation-evidence refresh and the dead-link / currency-delimiter fixes enumerated below, each recorded here. This portal is rendered by `docs/_layouts/default.html`, whose MathJax 3 pipeline processes dollar-delimited inline math and double-dollar display math; bare currency amounts are therefore written without a dollar sign (fix 3) so the pipeline cannot misparse them as math delimiters. `terms_used` unchanged: distinct `term.html` include ids == `terms_used` entries (**53 == 53**), zero new glossary slugs, QnIR and QnLang remain **[PENDING]**.

| Change | Sections | Provenance | Status |
|---|---|---|---|
| 1. §2 implementation evidence refreshed to verified state (`src/qnlangc` 145/145 incl. T139/T140 multi-block `Q(loop)`/`Q(fold)` `BR`/`JMP` lowering and `dcc_loop_1` wiring; `src/qnir` 76/76, `src/qnir-py` 84/84; Stage-1 bounded `0..99` + signed literals) with `[PENDING]` retained | §2 progress paragraph; front matter + Document Metadata bumped to v1.14.3 / 2026-12-10 | T137–T140 seals; T141 preflight | CANDIDATE |
| 2. Dead links into `_config.yml`-excluded paths (the `/logs/qnir/*.html` links in the Q5 discharge) repointed to authoritative GitHub blob URLs; candidate/design specs (`dcc_profile`, `qnir_bootstrap`) linked from §2 | Q5 discharge paragraph; §2 progress paragraph | `_config.yml` exclude list (`logs/`, `qnir_goldens.md`, `AiReviews/`) | CANDIDATE |
| 3. Bare currency dollar signs removed from the v1.14.1 record's threshold sentence (amounts now plain `1,000,000 USD` / `5,000,000 USD`) so the MathJax 3 pipeline cannot pair them as inline math | Editorial Correction Record (v1.14.1), Source paragraph only | T141 math-delimiter audit | CANDIDATE |
| 4. Companion `docs/_data/navigation.yml` sync (same wave): excluded-path entries repointed to GitHub URLs; six on-disk specs (`cdqn`, `dcc_profile`, `qcc`, `qnir_bootstrap`, `qnlang_custody`, `qnlang_toolchain`) admitted at their verified Jekyll paths | `docs/_data/navigation.yml` | T141 preflight inventory | CANDIDATE |

---

## Revision Record (v1.14.4)

**Source:** the T144–T152 verified candidate-code baseline at `d3fff75` (nested multi-block loop/fold lowering, Stage-1 bounded increments, `OP_CALL` linear containers end to end, and the accompanying specification syncs in `docs/qnir_calls.md` draft.36.5 and `docs/qnlang.md` draft.10). **Decision:** a purely additive update per **Axiom 13** — all prior records, the milestone diagram, and all math content are preserved verbatim; the only in-place correction is the §2 implementation-evidence refresh enumerated below, recorded here. This portal is rendered by `docs/_layouts/default.html`, whose MathJax 3 pipeline processes dollar-delimited inline math and double-dollar display math; bare currency amounts remain written without a dollar sign so the pipeline cannot misparse them. `terms_used` unchanged: distinct `term.html` include ids == `terms_used` entries (**53 == 53**), zero new glossary slugs, QnIR and QnLang remain **[PENDING]**.

| Change | Sections | Provenance | Status |
|---|---|---|---|
| 1. §2 implementation evidence refreshed to the verified Alpha-complete baseline (`src/qnir` 84/84, `src/qnir-py` 84/84 corpus with digests unchanged, `src/qnlangc` 157/157 incl. nested `Q(loop)`/`Q(fold)` and linear `OP_CALL` container arguments/returns; Stage-1 bounded `0..99`, signed literals, and single-digit `+`) with `[PENDING]` retained | §2 progress paragraph; front matter + Document Metadata bumped to v1.14.4 / 2026-12-11 | T144–T152 seals | CANDIDATE |

---

## Revision Record (v1.14.5)

**Source:** the T158–T170 verified candidate-code baseline at `b175d52` (Stage-2 modular seed `pipeline.qnl`/`dynemit.qnl` with multi-statement dynamic CBOR emission and `OP_MUL`, exact `{0, 1}` comparison folding, per-site `B_hat` parity, and lossless QnIR store-encoding memoization; specification sync in `docs/qnlang.md` draft.12). **Decision:** a purely additive update per **Axiom 13** — all prior records, the milestone diagram, and all math content are preserved verbatim; the only in-place correction is the §2 implementation-evidence refresh enumerated below, recorded here. This portal is rendered by `docs/_layouts/default.html`, whose MathJax 3 pipeline processes dollar-delimited inline math and double-dollar display math; bare currency amounts remain written without a dollar sign so the pipeline cannot misparse them. `terms_used` unchanged: distinct `term.html` include ids == `terms_used` entries (**53 == 53**), zero new glossary slugs, QnIR and QnLang remain **[PENDING]**.

| Change | Sections | Provenance | Status |
|---|---|---|---|
| 1. §2 implementation evidence refreshed to the verified current state (`src/qnir` 84/84 + `src/qnir-py` 84/84 with digests unchanged and lossless T166 store-encoding memoization, `src/qnlangc` 181/181 incl. exact `{0, 1}` comparison folding (T160), per-site `B_hat` parity (T164), `pipeline.qnl` `OP_CALL` container stages (T158), `dynemit.qnl` multi-statement dynamic CBOR emitter (T162/T165/T168), and `OP_MUL` (T169)) with `[PENDING]` retained | §2 progress paragraph; front matter + Document Metadata bumped to v1.14.5 / 2026-12-13 | T158–T170 seals | CANDIDATE |

---

## Revision Record (v1.14.6)

**Source:** the T171–T200 verified candidate-code baseline at `631b6e5` (exact `F_max` peak-liveness parity, maximal-prefix in-DP call folding, path-sensitive affine gating, intra-frame container edge transfer, structured control (`Q(2:if)`, `Q(match)` block/scalar arms, `Q(break)`), tuple frame-boundary binding in QnIR and tuple boundary signatures in QnLang, and the Two-Layer Duration Contract promotion; specification syncs in `docs/qnlang.md` draft.20, `docs/qnir_calls.md` draft.36.10, `docs/simemp.md` v1.5.0, `docs/boc.md` v0.4.6, `docs/dcc_profile.md` draft.8, and `docs/qphy.md` v1.1.4). **Decision:** a purely additive update per **Axiom 13** — all prior records, the milestone diagram, and all math content are preserved verbatim; the only in-place correction is the §2 implementation-evidence refresh enumerated below, recorded here. This portal is rendered by `docs/_layouts/default.html`, whose MathJax 3 pipeline processes dollar-delimited inline math and double-dollar display math; bare currency amounts remain written without a dollar sign so the pipeline cannot misparse them. `terms_used` unchanged: distinct `term.html` include ids == `terms_used` entries (**53 == 53**), zero new glossary slugs, QnIR and QnLang remain **[PENDING]**.

| Change | Sections | Provenance | Status |
|---|---|---|---|
| 1. §2 implementation evidence refreshed to the verified current state (`src/qnir` 116/116, `src/qnir-py` 84/84 corpus with digests unchanged, `src/qnlangc` 245/245 incl. structured control `Q(2:if)`/`Q(match)`/`Q(break)`, tuple boundary signatures, and literal/dynamic fold+loop `BR`/`JMP` lowering) with `[PENDING]` retained | §2 progress paragraph; front matter + Document Metadata bumped to v1.14.6 / 2026-12-14 | T171–T200 seals | CANDIDATE |

---

## Revision Record (v1.14.7)

**Source:** the T201–T213 verified candidate-code baseline at `5410d81` (portal sync T201 through dynemit wide-literal closure T213; specification versions in force: `docs/qnlang.md` draft.31, `docs/qnir_calls.md` draft.36.11, `docs/qnir_semantics.md` draft.8.5.4, `docs/qnir_containers.md` draft.34.4, `docs/simemp.md` v1.5.0, `docs/boc.md` v0.4.6, `docs/dcc_profile.md` draft.9, `docs/qphy.md` v1.1.4, `docs/qm.md` v1.4.4, `docs/qs.md` v1.3.5, `docs/qlog.md` v1.2.3). **Decision:** a purely additive update per **Axiom 13** — all prior records, the milestone diagram, and all math content are preserved verbatim; the only in-place correction is the §2 implementation-evidence refresh enumerated below, recorded here. `terms_used` unchanged: distinct `term.html` include ids == `terms_used` entries (**53 == 53**), zero new glossary slugs, QnIR and QnLang remain **[PENDING]**.

| Change | Sections | Provenance | Status |
|---|---|---|---|
| 1. §2 implementation evidence refreshed to the verified current state (`src/qnir` 120/120 incl. T202 O(1) `key_bnd` tail check, `src/qnir-py` 84/84 corpus with digests unchanged, `src/qnlangc` 290/290 incl. `--check` F_max parity (T203), AST-accurate Gate-8/11/13 (T209), `--verbose` telemetry (T210), per-exit LoopExit reconciliation (T211), and fail-closed `0..255` Stage-1/2 literals (T204–T206/T212–T213)) with `[PENDING]` retained | §2 progress paragraph; front matter + Document Metadata bumped to v1.14.7 / 2026-12-15; root `README.md` synced in the same wave | T201–T213 seals | CANDIDATE |

---

## Revision Record (v1.14.8)

**Source:** the T214–T224 verified baseline at `258c31d` (full portal sync T214 through universe consistency audit T224, whose executed suites measured `src/qnir` 126/126 and `src/qnlangc` 301/301; specification versions in force: `docs/qnlang.md` draft.33, `docs/qnir_calls.md` draft.36.13, `docs/qnir_semantics.md` draft.8.5.5, `docs/qnir_containers.md` draft.34.5, `docs/simemp.md` v1.5.1, `docs/boc.md` v0.4.7, `docs/dcc_profile.md` draft.10, `docs/qphy.md` v1.1.6, `docs/qm.md` v1.4.5, `docs/qs.md` v1.3.6, `docs/qlog.md` v1.2.4). **Decision:** a purely additive update per **Axiom 13** — all prior records, the milestone diagram, and all math content are preserved verbatim; the only in-place corrections are the §2 implementation-evidence refresh and the front-matter/metadata version bump enumerated below, recorded here. `terms_used` unchanged: distinct `term.html` include ids == `terms_used` entries (**53 == 53**), zero new glossary slugs, QnIR and QnLang remain **[PENDING]**.

| Change | Sections | Provenance | Status |
|---|---|---|---|
| 1. §2 implementation evidence refreshed to the verified current state (`src/qnir` 126/126 incl. T217 recursive `rtag = 3` validation and T222 folded call charge, `src/qnir-py` 84/84 corpus with digests unchanged, `src/qnlangc` 301/301 incl. dynamic `Q(store)` append index (T218) and affine tail-transfer/tuple-container rules (T220)); front matter and Document Metadata bumped to v1.14.8 / 2026-12-16; root `README.md` evidence lines refreshed to the same sealed counts | §2; front matter; Document Metadata | T214–T224 seals (T215 dossier, T216 triage, T217–T223 repair waves, T224 audit) | Additive; [PENDING] retained |

---

## Revision Record (v1.14.9)

**Source:** the T225–T245 verified baseline at `48f0058` (portal sync T225 through SUB seed regeneration T245; specification versions in force: `docs/qnlang.md` draft.41, `docs/qnir_calls.md` draft.36.13, `docs/qnir_semantics.md` draft.8.5.5, `docs/qnir_accounting.md` draft.8.3.4, `docs/qnir_containers.md` draft.34.5, `docs/qnir_bootstrap.md` draft.37.4, `docs/simemp.md` v1.5.1, `docs/boc.md` v0.4.8, `docs/dcc_profile.md` draft.11, `docs/qphy.md` v1.1.6, `docs/qm.md` v1.4.5, `docs/qs.md` v1.3.6, `docs/qlog.md` v1.2.4). **Decision:** a purely additive update per **Axiom 13** — all prior records, the milestone diagram, and all math content are preserved verbatim; the only in-place corrections are the §2 implementation-evidence refresh and the front-matter/metadata version bump enumerated below, recorded here. `terms_used` unchanged: distinct `term.html` include ids == `terms_used` entries (**53 == 53**), zero new glossary slugs, QnIR and QnLang remain **[PENDING]**.

| Change | Sections | Provenance | Status |
|---|---|---|---|
| 1. §2 implementation evidence refreshed to the verified current state (`src/qnir` 126/126 Rust tests across 26 binaries with the 84/84 corpus and frozen digests unchanged; `src/qnlangc` 331/331 by count across suites — the last full-suite audit executed 301/301 at T224 and every later addition was targeted- or shard-verified, with the SUB seed wave green across its seed suites); T226–T245 milestones added (roadmap C6 corrections, receipt backfill, dossier errata, `.gitattributes` seed line-ending pins, term-bijection and index-parity cleanup, stale-reference removals, AST-accurate Gate-4 `promote` witness and Gate-5 dead-exemption removal, DCC telemetry composition and agent-guidance spans, both-arms-break LoopExit reconciliation, the bypass-elision subset, a dormant `P_gap` predicate, and SUB seed support in the parser and dynemit seeds); front matter and Document Metadata bumped to v1.14.9 / 2026-12-16; root `README.md` evidence lines refreshed to the same sealed counts | §2; front matter; Document Metadata | T225–T245 seals | Additive; [PENDING] retained |


## Revision Record (v1.14.10)

**Source:** the T246-T250 verified baseline at `ca3aef7` (portal sync / evidence refresh through T250; specification versions in force: `docs/qnlang.md` draft.43, `docs/qnir_calls.md` draft.36.13, `docs/qnir_semantics.md` draft.8.5.5, `docs/qnir_accounting.md` draft.8.3.4, `docs/qnir_containers.md` draft.34.5, `docs/qnir_bootstrap.md` draft.37.4, `docs/simemp.md` v1.5.1, `docs/boc.md` v0.4.8, `docs/dcc_profile.md` draft.11, `docs/qphy.md` v1.1.6, `docs/qm.md` v1.4.5, `docs/qs.md` v1.3.6, `docs/qlog.md` v1.2.4). **Decision:** a purely additive update per **Axiom 13** - all prior records, the milestone diagram, and all math content are preserved verbatim; the only in-place corrections are the A2 implementation-evidence refresh and the front-matter/metadata version bump enumerated below, recorded here. `terms_used` unchanged: distinct `term.html` include ids == `terms_used` entries (**53 == 53**), zero new glossary slugs, QnIR and QnLang remain **[PENDING]**.

| Change | Sections | Provenance | Status |
|---|---|---|---|
| 1. A2 implementation evidence refreshed to the verified current state (`src/qnir` 126/126 Rust tests across 26 binaries with the 84/84 corpus and frozen digests unchanged; `src/qnlangc` 334/334 executed, 0 ignored, 0 dropped, full §4.1 gate at `ca3aef7` / T249, sequential shard runs: A1 4, A2 9, A3 6, A4 15, B 259, C1a 6, C1b 8, C2a 7, C2b 6, C2c 14); T246-T250 milestones added (portal/count sync T246, test consolidation + full 331 gate T247, emit_program SUB fail-closed guard T248, dynemit SUB source-order swap gate T249 / qnlang draft.43 / dynemit LF `2b94c1fd`, C1 C1a/C1b/C1c rebalance + sequential-only shard rule T250); front matter and Document Metadata bumped to v1.14.10 / 2026-12-16; root `README.md` evidence lines refreshed to the same sealed counts | A2; front matter; Document Metadata | T246-T250 seals | Additive; [PENDING] retained |

---

## Revision Record (v1.14.11)

**Source:** the T251-T253 verified baseline at `7d132a6b5fcf3e9c668ce3f923e8a9b02041aec7` (C2 seed-cap Phase 1 plan T251, QnIR eval_cbor record-hashing/SHA/store_enc optimization T252 sealed at `5ed5098`, pipeline cap(24) stream/toks widening T253; specification versions in force unchanged: `docs/qnlang.md` draft.44, `docs/qnir_calls.md` draft.36.13, `docs/qnir_semantics.md` draft.8.5.5, `docs/qnir_accounting.md` draft.8.3.4, `docs/qnir_containers.md` draft.34.5, `docs/qnir_bootstrap.md` draft.37.4, `docs/simemp.md` v1.5.1, `docs/boc.md` v0.4.8, `docs/dcc_profile.md` draft.11, `docs/qphy.md` v1.1.6, `docs/qm.md` v1.4.5, `docs/qs.md` v1.3.6, `docs/qlog.md` v1.2.4). **Decision:** a purely additive update per **Axiom 13** - all prior records, the milestone diagram, and all math content are preserved verbatim; the only in-place corrections are the A2 implementation-evidence refresh and the front-matter/metadata version bump enumerated below, recorded here. `terms_used` unchanged: distinct `term.html` include ids == `terms_used` entries (**53 == 53**), zero new glossary slugs, QnIR and QnLang remain **[PENDING]**.

| Change | Sections | Provenance | Status |
|---|---|---|---|
| 1. A2 implementation evidence refreshed to the verified current state (`src/qnir` 126/126 Rust tests across 26 binaries with the 84/84 corpus and frozen digests unchanged at sealed T252 `5ed5098`; lossless eval_cbor record-hashing/SHA/store_enc optimization, new implementation identity recorded, E/trace/fixtures unchanged); `src/qnlangc` 335/335 executed, 0 ignored, 0 dropped, full §4.1 gate sequential at T253 `7d132a6` (A1 13, A2 6, A3 15, B 259, C1a 5, C1b 5, C1c 4, C1d 1, C2a 7, C2b 6, C2c 14); T251-T253 milestones added (T251 C2 cap32 Phase 1 plan, T252 QnIR perf optimization, T253 pipeline cap(24) 22-byte/24-code stream budget with node-overflow guard, pipeline LF `15df1108...`, measured B_hat 64218 <= 65000 and e2e <= 74000, test debug symbols trimmed `debug = 0` / ~3 GB reclaimed); front matter and Document Metadata bumped to v1.14.11 / 2026-12-17; root `README.md` evidence lines refreshed to the same sealed counts | A2; front matter; Document Metadata | T251-T253 seals | Additive; [PENDING] retained |

---

## 1. Scope, Thermodynamics, and Architectural Stance

The CDQN framework investigates a foundational question in computational physics and computer science: *Can a discrete {% include term.html id="qn" %} number system abstract any computable phenomenon within physical reality?*

Classical computing abstractions frequently rely on non-constructive assumptions: unbounded memory spaces, continuous unmetered precision, and unmodeled side-channel dissipation. The {% include term.html id="qn" %} architecture rejects actual infinities, establishing computational boundaries grounded in physical laws:

- **Strict Physical Finiteness:** Computation is a non-equilibrium thermodynamic process subject to Landauer's bound:

$$W \ge k_B T \ln 2$$

Unbounded state spaces are physically non-realizable and excluded from execution.
- **{% include term.html id="dependencies-determinism" %}:** Every state transition $S_t$ must possess zero conditional entropy given its declared dependencies:

$$H(S_t \mid \mathcal{D}(S_t)) = 0$$

Implicit or unmeasured states violate this bound, resulting in non-deterministic drift.
- **{% include term.html id="simemp" %} Governance:** Execution within the {% include term.html id="licensed-work" %} is constrained by Tier 1 {% include term.html id="existential-invariant" text="Existential Invariants" %} (Identity, Metric, Security) and optimized via Tier 2 {% include term.html id="operational-agility" text="Operational Agilities" %} (Efficiency, Modularity, Portability).
- **The {% include term.html id="no-implicit-rule" %}:** No implicit type coercions, unmeasured error states, or undeclared assumptions may cross an abstraction boundary or {% include term.html id="simemp-gateway" %}.
- **Totality by Budget & Dissipative Receipts:** Divergent or infinite loops are rejected. Computations are total by budget via dissipative {% include term.html id="metric-exhaustion" %}, exporting operational entropy via signed, verifiable {% include term.html id="receipt" text="receipts" %}.
- **{% include term.html id="local-first" %} Origin:** Artifacts originate in local node universes rooted in genesis origin {% include term.html id="q0" text="Q(0)" %} and unity unit {% include term.html id="q1" text="Q(1)" %}.
- **Fractal Protocol & Hybrid Swarm:** {% include term.html id="cdqn" %} functions as the universal protocol of governed data movement. It chains state transitions locally across the horizontal execution core and distributes public road receipts across a hybrid swarm topology synthesized by {% include term.html id="chronosa" %}.
- **Substrate vs. Payload Air Gap:** The protocol acts as a neutral conduit. Raw user content, applications, and digital assets remain sovereign {% include term.html id="payload" text="Payloads" %} insulated by protocol blindness and statutory safe-harbor protections.

---

## 2. Method of Exploration: The Recursive Emergence Trajectory

The documentation suite does not claim closed empirical finality. The system operates as an active, recursive discovery pipeline:

$$\text{Proposal} \xrightarrow{\quad} \text{Construction} \xrightarrow{\quad} \text{Evaluation} \xrightarrow{\quad} \text{Selection}$$

Abstractions and axioms represent working hypotheses formulated using {% include term.html id="structural-indirection" %} to avoid premature structural calcification while retaining agility against zero-day vulnerabilities. Verification is conducted operationally via {% include term.html id="computational-consistency" %}:

$$\text{Valid}(\mathcal{A}) \iff \left( \text{Consistent}(\mathcal{A}) \wedge \forall p \in \text{QnIR}(\mathcal{A}), \, \text{TerminatesWithinBudget}(p) \right)$$

Development proceeds through consecutive emergence milestones toward an operational Proof of Concept (PoC) of **{% include term.html id="chronosa" %}**:

<pre>
┌─────────────────────────────────────────────────────────────────┐
│ CATEGORY A: Foundational Hardware & Single-Digit Primitives     │
│ • Q(0), Q(1) Genesis & Calibration ── [CANONICAL · CD 0]        │
│ • Q(2)...Q(9) Secondary DCC Anchors ── [CANONICAL · CD 1]       │
├─────────────────────────────────────────────────────────────────┤
│ MILESTONE 1: Local Base Domains & Logics [SEALED BASELINE]      │
│ • Qm (Arithmetic Substrate) ── [CANONICAL · CD 1]               │
│ • Qm Geometry (Clifford Algebra) ── [CANONICAL · CD 2]          │
│ • Qm Calculus (Discrete Calculus) ── [CANONICAL · CD 3]         │
│ • Qs (Quang Semantics) ── [CANONICAL · CD n]                    │
│ • Qlog (Quang Logics) ── [CANONICAL · CD n]                     │
│ • Qphy (Quang Physics) ── [CANONICAL · CD n]                    │
│ • Qchem (Quang Chemistry) ── [CANONICAL · CD n]                 │
│ • Qbio (Quang Biology) ── [CANONICAL · CD n]                    │
├─────────────────────────────────────────────────────────────────┤
│ MILESTONE 2: Execution & Language Substrate [LAUNCHING]         │
│ • Qexpr (Content-Addressed Term DAG) ── [CANONICAL · CD 2]      │
│ • QnIR (Intermediate Representation) ── [PENDING]               │
│ • QnLang (High-Level Language) ── [PENDING]                     │
├─────────────────────────────────────────────────────────────────┤
│ MILESTONE 3: The cdqn Hybrid Swarm Conduit                      │
│ • Outer-Ring Road Receipts & Sheaf Attestation                  │
└────────────────────────────────┬────────────────────────────────┘
                                 │
                                 ▼
┌─────────────────────────────────────────────────────────────────┐
│ TERMINAL MILESTONE: Chronosa PoC (Virtual Causal Intelligence)  │
│ • Operational Vision ─────── [VISION PROPOSAL]                  │
│ • Historical Anchoring Vision ── [VISION PROPOSAL]              │
└─────────────────────────────────────────────────────────────────┘
</pre>

**CD vs. Layer Note:** The `CD k` labels in the status rows above mirror the Complexity Degree stratification defined in [`docs/abstractionLayers.md`]({{ '/abstractionLayers.html' | relative_url }}) (§5): they index structural composition depth, not layer numbers. The five domain specifications (Qs, Qlog, Qphy, Qchem, Qbio) are orthogonal vertical projections across the execution core (Layers 1 to 3) whose artifacts carry open-ended CD $n$ labels (rendered as plain `CD n` inside the ASCII diagram); they are not additional layers above the Layer 3 execution ceiling.

**Milestone 2 implementation progress (additive, `[PENDING]` retained; evidence refreshed v1.14.11).** Execution/language evidence has advanced without promoting either specification: QnIR v0.3 Step 6.1 (Containers, `qir-enc-3`), Step 6.2 (Calls, `qir-enc-4`), and Step 6.3a (Bootstrap Primitives — fixed-width bitwise, governed `Q_HASH`, and SCC-additive `bhat`, `qir-enc-5`; see [`docs/qnir_bootstrap.md`]({{ '/qnir_bootstrap.html' | relative_url }})) are implemented and differentially verified across the Rust artifact (`126/126` tests) and the Python reference implementation (`84/84` golden corpus; `E = 5a438424…15da`, K/C/B/F27/F6 digests unchanged; lossless store-encoding memoization in both artifacts (T166) leaves P1, traces, and digests bit-identical). Exact `F_max` peak-liveness parity (T192) and maximal-prefix in-DP `OP_CALL` folding (T181) keep lower `B_hat` equal to QnIR `B_hat` on folded/nested shapes; intra-frame container edge transfer (T188) and tuple frame-boundary binding with packed multi-returns (T199) and the O(1) `key_bnd` tail check (T202), recursive `rtag = 3` tuple validation with key-9/block-0 agreement (T217), and the folded call charge as `V_callee(entry)` with reserve alignment (T222) are implemented symmetrically in both artifacts; the T252 eval_cbor record-hashing/SHA/store_enc optimization is lossless (128/128 in `src/qnir`, E/trace/fixtures/digests unchanged, new implementation identity recorded). The `dcc_loop_1` / `qir-prof-loop-1` profile (trip ceiling 8; [`docs/dcc_profile.md`]({{ '/dcc_profile.html' | relative_url }})) is registered in both QnIR artifacts and wired in QnLang, and linear `Q(array)`/`Q(table)` arguments and returns cross `OP_CALL`/`OP_RET` by the `rtag = 2` move convention (`docs/qnir_calls.md` §8.2.1). Step 6.3b (`OP_SATURATE` / `SAT_*`) is retained provisionally as a Layer-3 `Q(rsi)` compile-time transform with `qir-enc-5` as the safe fallback and `P_gap = UNRESOLVED` pending multi-host calibration (`docs/boc.md` §2.3, Axiom 13). QnLang Rung-0 Milestone 2 has achieved Stage 0 completion: `src/qnlangc/` is a Rust seed with the explicit three-part `Checker` → `Exposer` → `Compiler` pipeline, 14 gates, `R12'` dual-channel diagnostics, and `qir-enc-5` lowering over `.qnl` source files (`335/335` executed, 0 ignored, 0 dropped, full §4.1 gate sequential at T253 `7d132a6`; Rust/Python `--eval-cbor` parity incl. multi-block `Q(match)`/`Q(load)`/`Q(loop)`/`Q(fold)` `BR`/`JMP` lowering under `trip_ceiling > 1`, nested loops/folds, linear container calls, path-sensitive affine gating (T182), lazy `Q(2:if)` branches and `Q(match)` block/scalar arms (T195), `Q(break)` loop early-exit (T198), and `rtag = 3` tuple call signatures (T200), `--check` lowering parity with exact `F_max` enforcement (T203), Stage-2 fail-closed sentinel/overflow hardening (T204–T206), `Q(bypass)`/symbolic-qprim fail-closed coverage (T207), `may_emit` bool lowering and value-position `Q(drop)` rejection (T208), AST-accurate Gate-8/11/13 enforcement (T209), `--verbose` deterministic telemetry with observation-only phase walls (T210), per-exit LoopExit affine reconciliation (T211), the `0..255` literal lane with overflow sentinel (T212–T213), dynamic `Q(store)` append index (T218), affine tail-transfer rules with tuple-container rejection (T220), the GAP documentation cleanup with `.gitattributes` seed line-ending pins (T224–T230), AST-accurate Gate-4 `promote` and Gate-5 dead-exemption removal (T233–T234), DCC telemetry composition and agent-guidance diagnostic spans (T235–T236), both-arms-break LoopExit reconciliation and the bypass-elision subset (T237–T238), a dormant `P_gap` predicate (T239), SUB seed support in the parser and dynemit seeds (T245), emit_program SUB fail-closed guard (T248), dynemit SUB source-order swap gate (T249, qnlang draft.43), and T253 pipeline cap(24) 22-byte/24-code stream budget with node-overflow guard (pipeline LF `15df1108...`, B_hat 64218 <= 65000, e2e <= 74000, test debug symbols trimmed `debug = 0` / ~3 GB reclaimed)); `src/qnlangc-stage1/` covers bounded multi-digit literals `0..255` with `>255` overflow sentinel, signed literals `-Q(0)`..`-Q(255)`, genuine `OP_ADD` byte-exact emission, `OP_MUL` (`*`), and EBNF stub repair (`~`, unary `-`, `&&`/`||`, Euclidean division; T194); the Stage-2 modular seed (`pipeline.qnl` container stages and `dynemit.qnl` multi-statement dynamic CBOR emitter, ≤3 statements) is byte-exact end to end under fail-closed sentinel/overflow hardening (T193–T206), the `0..255` literal lane (T212), and dynemit wide-literal closure (T213). Comparison booleans are exact `{0, 1}` (T160) and lower `B_hat` equals QnIR `B_hat` including fold-internal calls (T164). Exact per-callee `F_max` peak-liveness parity (T192) is enforced on the emission path. **QnIR and QnLang remain `[PENDING]`** — no promotion is claimed.

---

## 3. Recommended Reading Sequence

<pre>
 [1. SIMEMP Constraints] 
        │
        ▼
 [2. Abstraction Layers] 
        │
        ▼
 [3. Category A Primitives] 
        │
        ▼
 [4. Single-Digit Primitives] 
        │
        ▼
 [5. Qn Primitive Envelope] 
        │
        ▼
 [6. Qm Mathematics] 
        │
        ▼
 [7. Qm Geometry] 
        │
        ▼
 [8. Qexpr CAE-DAG Container]
        │
        ▼
 [9. Qm Calculus]
        │
        ▼
 [10. Qs Semantics]
        │
        ▼
 [11. Qlog Logics]
        │
        ▼
 [12. Qphy Physics]
        │
        ▼
 [13. Qchem Chemistry]
        │
        ▼
 [14. Qbio Biology]
        │
        ▼
 [15. Chronosa Vision] 
        │
        ▼
 [16. Qs History Proposal]
        │
        ▼
 [17. Qn Structures Proposal]
        │
        ▼
 [18. Glossary & SSL License]
</pre>

1. **[SIMEMP Constraints]({{ '/simemp.html' | relative_url }})**: Thermodynamic realities (Memory Wall, Landauer dissipation), {% include term.html id="dependencies-determinism" %}, {% include term.html id="structural-indirection" %}, and the {% include term.html id="boc-policy" %}.
2. **[Abstraction Layers]({{ '/abstractionLayers.html' | relative_url }})**: The execution core (Layers 0 to 3), discrete {% include term.html id="q-event" text="Q(events)" %}, universal functorial gateways, fractal {% include term.html id="cdqn" %} data movement, substrate vs. invariant ("car vs. road") disjunction, and complexity degree stratification.
3. **[Category A Primitives]({{ '/q0_q1.html' | relative_url }})**: Physical-to-governed gateway mechanics, local genesis origin {% include term.html id="q0" text="Q(0)" %}, first unit {% include term.html id="q1" text="Q(1)" %}, abstract compute unit {% include term.html id="compute-unit-u" text="U" %} calibrated to Landauer dissipation ($W \ge k_B T \ln 2$), hardware lifecycle, Non-Rogue Invariant, and crash recovery receipts.
4. **[Single-Digit Primitives]({{ '/q2_q9.html' | relative_url }})**: Inductive cascade via discrete {% include term.html id="successor-morphism" text="Successor Morphism S" %}, complete single-digit {% include term.html id="q-anchor" text="Q(anchor)" %} spectrum ($Q(2) \dots Q(9)$), emergent constants ($\phi, \sqrt{2}$), constructive parity partitions ({% include term.html id="q-even" text="Q(even)" %}, {% include term.html id="q-odd" text="Q(odd)" %}), and multiplicative domain asymmetries.
5. **[Qn Primitive Envelope]({{ '/qnPrimitive.html' | relative_url }})**: Structural anatomy of the {% include term.html id="universal-envelope" %}, operational axioms, typed payload profiles, and Category B optimization morphisms.
6. **[Qm Mathematics]({{ '/qm.html' | relative_url }})**: Constructive numeric substrate based on discrete tuples $\langle \sigma, q_z, z, r_z, d \rangle$, base-independent scale lattices ({% include term.html id="zoom-z" text="Zoom z" %}), conserved residual cascades ({% include term.html id="remainder-r" text="Remainder r" %}), {% include term.html id="terminal-exactness" %}, Diophantine division constraints, and positional relational decidability along coordinate axes ({% include term.html id="dimension-d" text="Dimension d" %}).
7. **[Qm Geometry]({{ '/qm_geometry.html' | relative_url }})**: Multi-axial orthogonal frames, Clifford Geometric Algebra ($\mathcal{C}\ell_{p,q}$), float-free rational Cayley rotors, optimization primitives ({% include term.html id="q-reuse" %}, {% include term.html id="q-bypass" %}), and deferred symbolic reduction.
8. **[Qexpr Container]({{ '/qexpr.html' | relative_url }})**: Layer 3 Content-Addressed Expression DAG ({% include term.html id="qexpr" %}), cryptographic hash-consing, six canonical node classes, continued fractions for transcendentals, and hardware capability-aware collapse.
9. **[Qm Calculus]({{ '/qm_calculus.html' | relative_url }})**: Constructive discrete calculus, {% include term.html id="discrete-exterior-calculus" text="Discrete Exterior Calculus (DEC)" %} on simplicial complexes, nilpotent coboundary operators ($\mathbf{d} \circ \mathbf{d} \equiv Q(0)$), continued fraction generators for transcendental invariants ($\pi, e, \tau, \ln 2$), and the Anchor-Cut verification invariant in discrete time evolution.
10. **[Qs Semantics]({{ '/qs.html' | relative_url }})**: Constructive relational intent, semantic multivector blades, epistemic modal spectrum (`MODAL_EMPIRICAL` to `MODAL_NARRATIVE`), structural intent contracts in DCC profiles, and triadic intent grounding ( $$ \mathbf{C}_{\mathrm{Qs}} \otimes \mathbf{C}_{\mathrm{Qm}} \otimes \mathbf{C}_{\mathrm{Qphy}} $$ ).
11. **[{% include term.html id="qlog" text="Qlog Logics" %}]({{ '/qlog.html' | relative_url }})**: Constructive type theory, pattern verification, {% include term.html id="q-patterns" text="Q(patterns)" %}, {% include term.html id="q-workflows" text="Q(workflows)" %}, stratified inferential modes ($\mathcal{L}_{\mathrm{modes}}$), the Memory Wall latency harvester, and inverse causal reconstruction.
12. **[{% include term.html id="qphy" text="Qphy Physics" %}]({{ '/qphy.html' | relative_url }})**: Discrete exterior field dynamics, non-equilibrium computational thermodynamics, physical $Q(\text{anchor})$ spectrum, the axiomatic world model, and the thermodynamic double-leash on autonomous agents.
13. **[{% include term.html id="qchem" text="Qchem Chemistry" %}]({{ '/qchem.html' | relative_url }})**: Discrete Diophantine stoichiometry ($\mathbf{S} \cdot \vec{v} \equiv Q(0)$), content-addressed molecular graphs, stereochemical Clifford chirality, and reaction kinetics under Gibbs free energy dissipation.
14. **[{% include term.html id="qbio" text="Qbio Biology" %}]({{ '/qbio.html' | relative_url }})**: Biosemiotics ( $$ \mathbf{C}_{\mathrm{Qchem}} \otimes \mathbf{C}_{\mathrm{Qs}} $$ ), genetic codon translation, metabolic homeostasis, Markov blankets, and active inference under variational free energy bounds.
15. **[Chronosa Vision]({{ '/chronosa.html' | relative_url }})**: Operational proposal for an emergent, non-local causal machine intelligence coordinating distributed intent across the Outer Ring without statistical neural training.
16. **[Qs History Proposal]({{ '/qs_history.html' | relative_url }})**: Operational vision and research proposal for historical anchoring — dual-predicate {% include term.html id="q-anchor" text="Q(anchor)" %} grounding (Anchor Grounding Classes I/P/S), the Source-Receipt Invariant over the {% include term.html id="epistemic-anchorage" %} spectrum, Calendar Projection Contracts, the Qs History Library, and the five-gate Anti-Poisoning Ingestion Firewall; all elements maintained as CANDIDATE artifacts pending deterministic measurement, {% include term.html id="boc-policy" text="BOC" %} selection, and {% include term.html id="qn-rsi" text="Q(rsi)" %} sealing.
17. **[Qn Structures Proposal]({{ '/qstructures.html' | relative_url }})**: Vision and evaluation framework for Category C data structures and workflows — the five-row structural contract schema (footprint, access, locality, determinism, work), the five-step evaluation ladder from nomination to sealing, and a first worked candidate register spanning {% include term.html id="q-array" text="Q(array)" %}, {% include term.html id="q-matrix" text="Q(matrix)" %}, {% include term.html id="q-table" text="Q(table)" %}, and {% include term.html id="q-stream" text="Q(stream)" %}; all elements maintained as CANDIDATE artifacts pending deterministic measurement, {% include term.html id="boc-policy" text="BOC" %} selection, and {% include term.html id="qn-rsi" text="Q(rsi)" %} sealing.
18. **[CDQN Glossary]({{ '/glossary.html' | relative_url }})** and **[LICENSE.md](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md)**: Unified glossary, dynamic bidirectional concordance, attribution rules, and commercial {% include term.html id="scaling-threshold" text="Scaling Thresholds" %}.

---

## 4. Epistemic Reflections & Real-World Analyses

To preserve lean, deterministic specifications while engaging with broader scientific and computational developments, the framework isolates non-normative essays, real-world case studies, and sociological analyses within the `docs/reflections/` layer. These publications bridge formal computational physics with empirical industry events and public discourse:

* **[Beyond the Infinite Void: What OpenAI's H10 Claim Teaches Us About Finite Computation]({{ '/reflections/h10_finite_computation.html' | relative_url }})**  
  *Published: 2026-10-13* · Analyzes OpenAI's claimed resolution of Hilbert's Tenth Problem over rational numbers ($H10(\mathbb{Q})$), the fallacy of unmetered search in classical mathematics, height bounds as physical memory limits, and the shift from Platonic non-constructive proof to Verified Computed Patterns under SIMEMP constraints.

---

## Adversarial Review Program

The framework's specifications are stress-tested through an external adversarial review program: major draft artifacts are submitted to independent AI reviewers, and the verbatim returned transcripts are committed as artifacts of record under `docs/AiReviews/` [v1.13.0 — CANDIDATE]. Two loops are complete to date. Loop 1 (Google Deep Review, October 2026) reviewed the condensed Qn universe specification together with the QnIR v0.1 candidate draft ([`AiReviewQnIRv0.1.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/AiReviewQnIRv0.1.md)) and established the open-question protocol under which subsequent loops run. Loop 2 (Kimi K3.1-Pro, October 2026) reviewed the QnIR draft v0.2.2 ([`AiReviewQnIRv0.2.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/AiReviewQnIRv0.2.md)) and returned the verdict "major revision; do not promote QnIR v0.2 to the canon."

Integration proceeds one file at a time under the {% include term.html id="boc-policy" text="BOC policy" %} of `docs/simemp.md` §7. The Loop-2 integration wave is committed across the canon: the conditional downgrade in `docs/abstractionLayers.md` v1.9.1; the two-axis {% include term.html id="latency-telemetry-envelope" text="Latency Telemetry Envelope" %} in `docs/simemp.md` v1.3.0 §4.4; the two-axis admission predicate, {% include term.html id="advantage-margin" text="Advantage Margin" %} governance, and Admission Ledger in `docs/qnPrimitive.md` v1.4.0 §1.15/§5.9; the predicate mirrors in `docs/qlog.md` v1.2.0, `docs/qm.md` v1.4.0, and `docs/qm_geometry.md` v1.3.0; and the unified glossary refresh of {% include term.html id="q-reuse" %} with both new terms registered. {% include term.html id="qnir" text="QnIR" %} itself remains [PENDING] in the milestone diagram above; its v0.3 minimal executable core and promotion criterion follow the repair sequence preserved in the Loop-2 transcript.

---

## Standing Governance Queue

The derivations validated in the 2026-10-29 BOC strategy sessions are banked here as trigger-gated governance entries under the {% include term.html id="boc-policy" text="BOC policy" %} of `docs/simemp.md` §7. An entry admits to design only when its trigger fires; designing before the gate would reproduce the unbudgeted-companion pattern this queue exists to prevent. Entries carry no canon commitment — each is priced metadata (scope, trigger, owner slot) that enters the CANDIDATE pipeline with its owning wave, and session-only reasoning stays outside the canon: only this priced record is canon. [v1.14.0 — CANDIDATE]

| # | Entry | Scope | Trigger | Owner slot | Status |
|---|---|---|---|---|---|
| Q1 | Storage Semantics & Residency Contract | Logical residency contract (artifact classes × lifecycle phases; the derivation-vs-evaluation split), the lifecycle state machine (DRAFT → LIVE → SUPERSEDED → ARCHIVED → DEACCESSIONED), and the four retention classes (append-forever, decay-and-archive, recomputable-drop, lineage) under the two-axis retention breakeven | First legacy-conversion wave or first mass-witness production | Dedicated storage-semantics file or simemp annex, nominated at trigger time | QUEUED |
| Q2 | Anchor Governance Package | `Θ_χ` crystallization/revocation threshold adjudication (pricing home; exact-vs-sampled χ measurement with declared tolerance at out-cone scale); Class P re-calibration trigger table (substrate change, drift alarm, scheduled interval); `DCC_ANCHOR_*_v1` → v2 contract succession (epoch and in-flight-receipt overlap rules) | First pending crystallization, first fracture exercise, or any anchor contract requiring a v2 designation | qlog §8 extension (v1.3.0 or later) | QUEUED |
| Q3 | Anchor Evidence Residency Classing | Residency classing of anchor-associated artifacts: contract designations, migration, fracture, and crystallization receipts append-forever; Class P calibration receipts decay-and-archive; χ computations recomputable-drop | Rides the Q1 wave (same trigger) | The storage-semantics wave | QUEUED |
| Q4 | cdqn Node Contract & Anchor Re-instantiation Sequence | Five-capability substrate contract (persistent byte-exact artifact store; append-only witness/ledger store; compute arena; execution arena; `W_*` movement accounting) and the re-instantiation sequence (contract load → Class I re-derivation → Class P local calibration → Class S library citation) | QnOS/node design start, or QnIR v0.3 promotion requiring a reference execution substrate | Future node-contract file | QUEUED |
| Q5 | Grounding-Class Sealing | Promotion of the dual-predicate {% include term.html id="q-anchor" text="Q(anchor)" %} refinement and the Anchor Grounding Classes I/P/S witness ladder from CANDIDATE to sealed canon (`docs/_data/glossary/architecture.yml`; `docs/qs_history.md`) | Deterministic measurement runs available | qs_history.md / architecture.yml sealing path | SEALED |
| Q6 | Glossary Wave III | Candidate terms held out under no-dead-entries until first canon reference: *Observation Interface Ω*, *Residency Class*, *Lifecycle State*, *Retention Breakeven*, *Succession Event*, *Proof-of-Life Audit*, *Anchor Budget* | Any canon file referencing a listed term | `docs/_data/glossary/primitives.yml` (architecture.yml as needed) | QUEUED |

The queue's deferral discipline: nothing here is rejected and nothing here is scheduled — each entry is banked behind its named trigger, and the wave that fires a trigger prices the design before the design begins. The substantive main line is unchanged: the {% include term.html id="qnir" text="QnIR" %} v0.3 minimal executable core per the Loop-2 repair sequence. [v1.14.0 — CANDIDATE]

**`Q5` discharge (v1.14.2).** `Q5` fired on its trigger `Deterministic measurement runs available`: the `QO-17` Part 1 Layer-0 calibration ([`docs/logs/qnir/qo17-part1-layer0-calibration.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/logs/qnir/qo17-part1-layer0-calibration.md)) and the draft.31 stabilization runs of record ([`docs/logs/qnir/phase1-draft31-stabilization.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/logs/qnir/phase1-draft31-stabilization.md)) supply the deterministic evidence. `Q5` is sealed in [`docs/qs_history.md`]({{ '/qs_history.html' | relative_url }}) v0.2.0 §1–§2 and in `docs/_data/glossary/architecture.yml` (`q-anchor`, `grounding-class`). §3–§8 of `qs_history.md` remain `CANDIDATE`; `Q1`–`Q4` and `Q6` remain `QUEUED`.

---

## 5. License and Open Core Invariants

The CDQN project is licensed under the **[Scaling Source License (SSL) 1.0]({{ '/glossary.html' | relative_url }}#ssl)**.

{% include term.html id="derivative-work" text="Derivative Works" %} and compiled runtime environments must preserve the canonical {% include term.html id="paternity-reference" %} in source comments and metadata headers:

> Derived from the original work by Christophe Duy Quang Nguyen under the Scaling Source License (SSL). Parent Repository: https://github.com/cdqn5249/cdqn

Every downstream implementation must preserve the two {% include term.html id="open-core-invariant" text="Open Core Invariants" %}:
1. **Anti-Patent Defense:** Automatic license termination upon initiating patent litigation against the Author or project ecosystem.
2. **Non-Scaling Open Access:** Royalty-free access for non-commercial, academic, and sub-threshold deployments of the {% include term.html id="licensed-work" %}.

Entities exceeding the {% include term.html id="scaling-threshold" %} (annual gross revenue > 1,000,000 USD, capital raised/enterprise valuation/AUM > 5,000,000 USD, > 10,000 active instances/agents, > 100,000 MAU, or > 10,000,000 monthly transactions) must execute a separate Commercial License Agreement. Processing, wrapping, or settling a sovereign {% include term.html id="payload" %} does not by itself trigger scaling usage.
