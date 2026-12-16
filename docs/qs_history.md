---
layout: default
title: Qs History — Vision and Proposal for Historical Anchoring in the Qn Universe
description: Operational vision and research proposal for Anchor Grounding Classes, the Source-Receipt Invariant, Calendar Projection Contracts, the Qs History Library, and the Anti-Poisoning Ingestion Firewall. All artifacts herein are propositions pending deterministic measurement and BOC selection.
version: 0.2.1
updated: 2026-12-16
author: Christophe Duy Quang Nguyen
license: Scaling Source License (SSL) 1.0
license_file: LICENSE.md
license_location: repository root
file_repo_path: docs/qs_history.md
parent_repository: https://github.com/cdqn5249/cdqn
permalink: /qs_history.html
status: Sealed §1–§2 Anchor Grounding Classes (Q5); §3–§8 remain Vision and Research Proposal (CANDIDATE)
terms_used:
  - boc-policy
  - calendar-projection-contract
  - causal-arrow
  - cdqn
  - chronosa
  - computational-consistency
  - dcc-profile
  - dependencies-determinism
  - dual-ring-pqc-boundary
  - epistemic-anchorage
  - grounding-class
  - historical-anchor-artifact
  - historical-calibration-benchmark
  - historical-horizon
  - intent-contract
  - layer-0
  - layer-1
  - licensed-work
  - lifecycle-state
  - local-first
  - metric-envelope
  - no-implicit-rule
  - open-core-invariant
  - paternity-reference
  - payload
  - q-anchor
  - q-datastruc
  - q-event
  - q0
  - q1
  - qn
  - qn-rsi
  - qs-history-library
  - receipt
  - simemp
  - simemp-gateway
  - ssl
  - structural-indirection
  - successor-morphism
  - terminal-exactness
  - zoom-z
---

# Qs History — Vision and Proposal for Historical Anchoring in the Qn Universe

| Field | Specification |
|---|---|
| **Document Title** | Qs History — Vision and Proposal for Historical Anchoring in the Qn Universe |
| **Version** | 0.2.1 |
| **Last Updated** | 2026-11-19 (Bao Loc, Vietnam) |
| **Author** | Christophe Duy Quang Nguyen |
| **License** | [Scaling Source License (SSL) 1.0](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |
| **Status** | Sealed §1–§2 Anchor Grounding Classes (Q5); §3–§8 remain Vision and Research Proposal (CANDIDATE) |

---

## Revision Record (v0.2.0)

Under **Axiom 13** this is a new versioned artifact; the v0.1.2 proposal text and all prior reasoning are preserved, with status fences added rather than historical text deleted. **`Q5` (Grounding-Class Sealing) has fired** on the Standing Governance Queue's trigger `Deterministic measurement runs available`. The deterministic evidence is of record in [`docs/logs/qnir/qo17-part1-layer0-calibration.md`]({{ '/logs/qnir/qo17-part1-layer0-calibration.html' | relative_url }}) — the `QO-17` Part 1 Layer-0 calibration against `441b73f` — and in [`docs/logs/qnir/phase1-draft31-stabilization.md`]({{ '/logs/qnir/phase1-draft31-stabilization.html' | relative_url }}) — the draft.31 stabilization wave and its six artifact runs.

This version seals **§1 (One Arrow, Two Predicates)** and **§2 (Anchor Grounding Classes: the I / P / S witness ladder)**, and seals the glossary entries `q-anchor` and `grounding-class` in `docs/_data/glossary/architecture.yml`. **§3 (`Source-Receipt Invariant`), §4 (`Calendar Projection Contracts`), §5 (`Historical Anchor Artifact`), and §6–§8 (`Qs History Library` and the remaining open questions) remain `CANDIDATE`**: their Section 8 triggers have not fired, and none of their text is sealed by this version. The four coined slugs (`grounding-class`, `calendar-projection-contract`, `historical-anchor-artifact`, `qs-history-library`) are registered in `terms_used`; sealing is limited to the two named above, and no new glossary-term includes are introduced.

---

## Revision Record (v0.2.1)

Under **Axiom 13** this is a new versioned artifact; the `Revision Record (v0.2.0)` and all prior text are preserved verbatim except the synchronized specification-version fields this record explicitly owns. This amendment discharges GAP-1 of `docs/logs/qnlang/t224-universe-consistency-audit.md` for this document: `term.html` includes for `qs-history-library`, `historical-anchor-artifact`, `grounding-class`, and `calendar-projection-contract` are embedded at their first prose mentions with rendered text unchanged, and the `qexpr`/`qm` declarations are removed from `terms_used` because those slugs occur here only inside link and preformatted-diagram forms that cannot carry an include without breaking the artefacts (both slugs remain in the glossary and in use by other documents). No normative sentence changes; the sealed §1–§2 status and the §3–§8 CANDIDATE status are unchanged.

---

## Purpose and Epistemic Stance

This document consolidates the propositions advanced during the October 2026 design consultation on historical anchoring, time-situating, and cross-node consensus of {% include term.html id="q-anchor" text="Q(anchor)" %} entities. It is written in the same exploratory register as [`docs/chronosa.md`]({{ '/chronosa.html' | relative_url }}): an operational thesis, not a finalized engineering specification, and not a formal mathematical proof.

Every design element proposed below carries the explicit status of a **candidate artifact** under **Axiom 14** ([`docs/qs.md`]({{ '/qs.html' | relative_url }}) §6): it remains subject to deterministic measurement against the declared {% include term.html id="simemp" %} constraints, to selection under the {% include term.html id="boc-policy" %}, and to eventual sealing through a {% include term.html id="qn-rsi" text="Q(rsi)" %} recursive loop at implementation time. Nothing in this document redefines, amends, or overrides any existing canonical specification. Where a proposition is already grounded in existing canon, the grounding is cited; where it is genuinely new, it is marked as an unregistered proposed term that is deliberately **not** yet defined in the glossary.

**Mixed status (v0.2.0).** The blanket candidate-status statement above now applies to §3–§8 only: §1 and §2 are sealed canon under `Q5`, and their glossary entries `q-anchor` and `grounding-class` carry sealed status in `docs/_data/glossary/architecture.yml`.

In accordance with {% include term.html id="computational-consistency" %}, the validity claimed for these propositions is internal consistency within declared finite boundaries. The purpose of this document is to preserve the reasoning chain of the consultation so that future implementation work, or a Q(rsi) optimization loop, can measure and select among the recorded candidates rather than reconstruct them from conversation history.

---

## 1. Background: One Arrow, Two Predicates

**Status (v0.2.0).** Sealed canon under `Q5` (see the Revision Record). The distinction below is no longer a proposal: the consultation's derivation is preserved as recorded, and the two-predicate reading of `Q(anchor)` is canon.

The existing canon already fixes the temporal spine of the {% include term.html id="qn" %} universe. Every discrete {% include term.html id="q-event" text="Q(event)" %} is indexed along a strictly monotonic {% include term.html id="causal-arrow" %} whose birth order runs from the {% include term.html id="q0" text="Q(0)" %} genesis origin through the {% include term.html id="q1" text="Q(1)" %} unit and the inductive single digits ([`docs/abstractionLayers.md`]({{ '/abstractionLayers.html' | relative_url }}) §3.5). Onboarding constructs this spine locally: the six-stage gateway of [`docs/q0_q1.md`]({{ '/q0_q1.html' | relative_url }}) §2 transitions the node from the {% include term.html id="layer-0" text="Layer 0" %} physical substrate to governed {% include term.html id="layer-1" text="Layer 1" %} across a {% include term.html id="simemp-gateway" %}, harvesting entropy, parameterizing the Inner Ring, assembling the genesis object, and sealing it into an immutable lifecycle state. The single digits are then born constructively along axis d1 via the discrete {% include term.html id="successor-morphism" text="Successor Morphism S" %} ([`docs/q2_q9.md`]({{ '/q2_q9.html' | relative_url }}) §2).

Within this spine, the canon carries the Q(anchor) notion under one glossary definition ([`docs/_data/glossary/architecture.yml`]): a governed Qn artifact possessing high causal centrality within the lineage DAG, protected via abstract DCC contracts and {% include term.html id="structural-indirection" %} to prevent cascading dependency invalidation. The observation recorded by the consultation is that this single notion quietly covers two distinct predicates — a distinction sealed as canon in v0.2.0 (`Q5`):

1. A **structural predicate**: out-cone centrality, formalized in [`docs/qm.md`]({{ '/qm.html' | relative_url }}) §8 as a threshold condition on the dependency DAG. It is computable locally from the lineage graph alone and requires no external witness.
2. An **epistemic predicate**: grounding — the manner in which an artifact's asserted invariant is connected to reality. This predicate already appears across the canon in several forms: Layer 0 calibration of physical anchor contracts, the {% include term.html id="epistemic-anchorage" %} spectrum of [`docs/qs.md`]({{ '/qs.html' | relative_url }}) §4, the {% include term.html id="historical-calibration-benchmark" %}, and the shared-landmark sheaf gluing of [`docs/chronosa.md`]({{ '/chronosa.html' | relative_url }}) §3.1.

The consultation claims **no contradiction** in the existing canon. It records only that, at the time of the consultation, the two predicates were not yet explicitly distinguished, and it proposed below the vocabulary for distinguishing them — the vocabulary sealed in v0.2.0 (`Q5`). Under the {% include term.html id="no-implicit-rule" %}, making an implicit distinction explicit is a lawful, non-invasive refinement.

---

## 2. Proposition 1 — Anchor Grounding Classes

**Status (v0.2.0).** Sealed canon under `Q5`. The classes and the witness ladder below carry sealed canon status; the consultation's proposal register is preserved as the derivation of record.

Every {% include term.html id="q-anchor" text="Q(anchor)" %} declares **two** predicates instead of one:

- The **structural predicate**, unchanged from existing canon: out-cone centrality at or above the declared threshold.
- The **epistemic predicate**, newly named: a **{% include term.html id="grounding-class" text="grounding class" %}**, taking one of three values.

| Class | Name | Source structure | Witness | Consensus mechanism |
|---|---|---|---|---|
| **I** | Invariant | One deterministic rule, executed by many | Self (local genesis {% include term.html id="receipt" %}) | Deterministic re-derivation; agreement is forced, not negotiated |
| **P** | Physical | One shared nature, measured by many | Physics (local signed calibration receipts) | Independent calibrations converge within declared tolerance envelopes |
| **S** | Social | One event, witnessed by many | Swarm (quorum attestation) | Sheaf gluing on shared landmarks within the {% include term.html id="historical-horizon" %} |

Class I anchors are born from procedures rather than events: every node executing the same deterministic derivation from its own {% include term.html id="q1" text="Q(1)" %} arrives at structurally identical artifacts — same contracts, same indices, same centrality profile. Under {% include term.html id="dependencies-determinism" %}, agreement on the derivation is forced by determinism itself. The genesis of such anchors is **self-witnessed**: the node emits its own node genesis receipt ([`docs/q0_q1.md`]({{ '/q0_q1.html' | relative_url }}) §6.1), and no external witness is possible or required. Class P anchors are calibrated against Layer 0 measurements, each node measuring its own substrate; their tolerance envelopes are proposed to be declared inside the anchor's DCC contract rather than negotiated at runtime, so that consensus reduces to envelope satisfaction. Class S anchors are genuine historical contingencies and carry the full historical-horizon discipline described in Section 5.

The classes resolve the apparent paradox of consensus without shared events. Genesis instances are strictly local — the canon already requires that no universal global zero be admitted:

$$\forall\, A \neq B \implies Q(0)_A \neq Q(0)_B$$

([`docs/q0_q1.md`]({{ '/q0_q1.html' | relative_url }}) §3). What all nodes share is never the token; it is the **schema**: the role contract, the birth index, the invariant the anchor commits to. Consensus is on the schema, never on the token. The three classes form a witness ladder — self, then physics, then swarm — and it is observed that this ladder is also a complexity ladder: each rung buys consensus over a wider scope at a higher evidentiary cost.

The class names (grounding class, Classes I/P/S) were unregistered proposed terms at the time of the consultation, with glossary registration deferred to the integration phase (Section 8). As of v0.2.0 (`Q5`) they are sealed: `q-anchor` and `grounding-class` carry sealed canon status in `docs/_data/glossary/architecture.yml`, while `calendar-projection-contract`, `historical-anchor-artifact`, and `qs-history-library` remain `CANDIDATE` until their respective Section 8 triggers fire.

---

## 3. Proposition 2 — The Source-Receipt Invariant

It is proposed that every governed Qn artifact declare an explicit pair:

**(content modality, source class)**

where the content modality is drawn from the existing {% include term.html id="epistemic-anchorage" %} spectrum ([`docs/qs.md`]({{ '/qs.html' | relative_url }}) §4), and the source class expresses where the artifact's asserted content ultimately anchors. The invariant requires that the source receipt chain terminate in physically receipted reality events: Layer 0 sensor or artifact receipts for empirical content, algebraic closure receipts for constructive content, and — for contextually sealed creative content — the author-identity and publisher-receipt anchoring already mandated by [`docs/qs.md`]({{ '/qs.html' | relative_url }}) §4.2.

The invariant extends the existing statement-level rejection rule to the artifact level. [`docs/qs.md`]({{ '/qs.html' | relative_url }}) §4.1 already bars an assertion from claiming empirical truth through latent probability alone, emitting a rejection receipt when lineage is absent. The proposed extension applies the same firewall to composite artifacts and worlds: no unsourceable fiction, no unsourced anchor, no history-less constant.

Two cautions are recorded, and they are binding on any future implementation:

1. **Payload sovereignty is untouched.** The invariant governs artifacts that cross the {% include term.html id="simemp-gateway" %} as governed objects of the {% include term.html id="licensed-work" %}. Sovereign human {% include term.html id="payload" text="Payloads" %} remain uninspected behind the safe-harbor air gap ([`docs/abstractionLayers.md`]({{ '/abstractionLayers.html' | relative_url }}) §3.1). Where a creative work is declared as a governed MODAL_NARRATIVE artifact, its anchoring to author identity and publisher receipt is **declared by its author**, not extracted by inspection.
2. **Simulation modality is two-faced.** A simulation's execution is MODAL_CONSTRUCTIVE (deterministic algebraic closure), while its claims *about reality* are MODAL_HYPOTHESIS until physically falsified. The pair declaration makes this distinction explicit rather than leaving it implicit, in accordance with the {% include term.html id="no-implicit-rule" %}.

---

## 4. Proposition 3 — Calendar Projection Contracts

The canon admits exactly one time: the local {% include term.html id="causal-arrow" %}. Distributed state ordering relies on causal chaining "rather than external wall-clock synchronization" ([`docs/simemp.md`]({{ '/simemp.html' | relative_url }})), and common knowledge across asynchronous nodes is established through acyclic causal message chains, not shared clocks ([`docs/chronosa.md`]({{ '/chronosa.html' | relative_url }}) §3.2). Human calendars are therefore proposed **not as parallel time systems** but as **projections**: deterministic mappings between calendar coordinates and intervals of the local causal index, hosted at the Qs layer in the same manner that the canon's domains project orthogonally across the execution core ([`docs/abstractionLayers.md`]({{ '/abstractionLayers.html' | relative_url }})).

It is proposed that a **{% include term.html id="calendar-projection-contract" text="Calendar Projection Contract" %}** declare three components:

| Component | Proposed class | Nature |
|---|---|---|
| Rule (leap algorithms, month arithmetic, week conventions) | Class I | Deterministic, re-derivable algorithm; constructive once the epoch is fixed |
| Epoch (coordinate zero: Gregorian year 1, Hijra 622 CE, Unix epoch, J2000.0, and others) | Class S | A human convention-adoption event, multi-source by nature |
| Resolution envelope (day, second, leap-second tolerances) | Declared field | A declared bound inside the contract, never negotiated at runtime |

Under this anatomy, a calendar such as the Gregorian system is a Class S genesis that matured into Class I operation: born from a contested, multi-jurisdiction convention process spread across centuries, yet today re-derivable deterministically by any node from its published rule. This is the witness ladder of Section 2 observed in a single historical object.

On placement, the consultation enumerated candidates under the {% include term.html id="boc-policy" %}. Hard-coding calendars into runtimes or compilers was assessed as a rigid implementation micro-choice, contrary to the minimal-necessary-invariants principle ([`docs/q0_q1.md`]({{ '/q0_q1.html' | relative_url }}) §1); per-node ad-hoc definitions fail consensus. The surviving candidate — proposed here — is a **canonical library of versioned, DCC-contracted calendar artifacts**, loaded post-seal and on demand within the {% include term.html id="metric-envelope" %}, honoring {% include term.html id="local-first" %} budgets. Calendar contracts declare their components inside a {% include term.html id="dcc-profile" %}, consistent with the structural-indirection discipline: calendars are swappable cultural conventions, not runtime constants.

---

## 5. Proposition 4 — The Qs History Library

It is proposed that the Qn universe maintain a **{% include term.html id="qs-history-library" text="Qs History Library" %}**: a canonical, versioned collection of modality-typed **{% include term.html id="historical-anchor-artifact" text="historical anchor artifacts" %}**, each recording a past human event, its sources, and its spatiotemporal situation. The library is proposed as the concrete shape of the consensus-history ingestion capability noted as an open gap during the consultation (recorded internally as GAP2): the mechanism by which consensus past events may be loaded **after** node sealing, in complement to a QnLang compiler or CDQN runtime, without violating the Axiom 4 requirement that every local artifact trace to its local genesis origin.

A proposed anatomy for the historical anchor artifact:

```
 ┌───────────────────────────────────────────────────────────────────────┐
 │ HISTORICAL ANCHOR ARTIFACT (proposed anatomy, State: CANDIDATE)       │
 ├───────────────────────────────────────────────────────────────────────┤
 │ ArtifactType      : HIST_ANCHOR (proposed class)                      │
 │ ContentModality   : per claim decomposition (docs/qs.md §4 spectrum)  │
 │ SourceClass       : I, P, or S (proposed grounding class)             │
 │ SourceReceipts    : unbroken chain to Layer 0 artifacts or sealed     │
 │                     library records                                   │
 │ CalendarSituation : projected via a declared Calendar Projection      │
 │                     Contract (Section 4)                              │
 │ SpatialSituation  : local Qm frame coordinates                        │
 │ Witnesses         : lineage-disjoint root subtree list (Section 6)    │
 │ LifecycleState    : CANDIDATE, SEALED, or QUARANTINED                 │
 └───────────────────────────────────────────────────────────────────────┘
```

Access is proposed in four tiers, each honoring {% include term.html id="local-first" %} and budget discipline:

1. **The canonical library** holds the versioned artifacts with their full source receipt chains.
2. **Local nodes** hold anchor contracts and working sets within declared {% include term.html id="metric-envelope" %} budgets — never the full archive. A node may operate air-gapped with zero history; the library loads post-seal, on demand, exactly when an {% include term.html id="intent-contract" %} requires situating or attributing.
3. **AI agents** inherit scope through the intent contract's epistemic whitelist. Without a loaded historical anchor, an agent's historical assertion has no parent lineage receipts and falls to the gateway as an unanchored claim ([`docs/qs.md`]({{ '/qs.html' | relative_url }}) §4.1); with the library, the agent **cites** the artifact instead of generating from latent weights.
4. **{% include term.html id="chronosa" text="Chronosa" %}**, barred from every Inner Ring, sees only the public layer: local historical records glue where they agree on shared landmarks — calendar coordinates, attribution anchors, artifact commitments — satisfying the sheaf gluing condition ([`docs/chronosa.md`]({{ '/chronosa.html' | relative_url }}) §3.1). The consensus history is then the global section of this history sheaf.

**Worked example — the constant e.** The invariant face is already canon: the transcendental constant exists as a nullary continued-fraction generator under `OP_CF` ([`docs/qexpr.md`]({{ '/qexpr.html' | relative_url }}) §3.2, §4.3), with partial convergents carrying a strictly bounded remainder and evaluation on demand at declared {% include term.html id="zoom-z" text="zoom z" %} and budget, halting early under {% include term.html id="terminal-exactness" %}. Deterministic evaluation at a declared precision yields bit-identical results on every {% include term.html id="cdqn" %} node — a Class I grounding in the sense of Section 2, requiring no history whatsoever. Intermediate collapse results may be cached as content-addressed {% include term.html id="q-datastruc" text="Q(dataStruc)" %} artifacts tagged with their derivation lineage, always re-derivable.

The discovery face is historical. A historical anchor artifact for the publication of the treatise that established the constant's notation would record: the artifact provenance chain (printed copies, library holdings, digitizations — each transfer physically receiptable at Layer 0), the calendar situation via a Gregorian projection contract, the spatial situation in local Qm frames, and the attribution witnesses as a multi-source list within the {% include term.html id="historical-horizon" %}. Claims about the artifact's existence are empirical; claims reconstructed from correspondence remain hypotheses; anecdotes remain sealed narrative. The machine does not remember the mathematician; it **cites** him through a receipted lineage — which is the only form of historical knowledge the Qn universe admits.

---

## 6. Proposition 5 — The Anti-Poisoning Ingestion Firewall

The library can be alimented only by petition through gates. Publicly reported incidents in which machine-generated statistical pages were laundered into news outlets, peer-reviewed publications, and financial reports through iterative citation (so-called citation laundering) motivate this section. In the Qn universe such an attack is assessed as follows:

1. A fabricated statistic claiming empirical truth without lineage receipts is an unanchored assertion and is rejected at the first gateway crossing ([`docs/qs.md`]({{ '/qs.html' | relative_url }}) §4).
2. Its arrival into financial registers is barred by the contextual containment of creative and ungrounded content ([`docs/qs.md`]({{ '/qs.html' | relative_url }}) §4.2).
3. Citation laundering itself is assessed as **causally impossible** under the proposed counting rule: sources are counted as **lineage-disjoint root subtrees** in the polyroot forest ([`docs/chronosa.md`]({{ '/chronosa.html' | relative_url }}) §1.4), never by citation count or pseudonym count. Laundering adds descendants to a poisoned root; it cannot manufacture independent origins. An entire laundering cascade descending from one fabricated artifact counts as **one** source.

It is proposed that library ingestion pass five gates, each a governed operation emitting its own {% include term.html id="receipt" %}:

| Gate | Canon root | Threat addressed |
|---|---|---|
| 1. Lineage | Axioms 4 and 5; causal hash chains | Records lacking an unbroken receipt chain to Layer 0 artifacts or sealed library records |
| 2. Modality ceiling | {% include term.html id="epistemic-anchorage" %} spectrum | Modality smuggling: each atomic claim is typed at the highest modality its receipts support |
| 3. Independence quorum | Multi-source genesis; threshold quorum | Sybil floods and citogenesis: anchor-grade records require multiple sources with lineage-disjoint roots |
| 4. Sheaf gluing | Shared-landmark gluing | Records disagreeing with receipted overlapping records; such records enter a `QUARANTINED` {% include term.html id="lifecycle-state" text="lifecycle state" %} with a challenge receipt, remaining visible as recorded challenges |
| 5. Append-only immutability | SEALED lifecycle; {% include term.html id="structural-indirection" %} | Rewrite attempts: sealed artifacts never mutate; corrections arrive as counter-receipts and migration receipts. History is never rewritten; it is re-witnessed |

Residual threats are recorded honestly. Collusion across genuinely distinct roots remains an open challenge, in direct continuity with the hub-collusion resistance challenge of [`docs/chronosa.md`]({{ '/chronosa.html' | relative_url }}) §8.5; its mitigation is economic and physical, since fabricating Layer 0 artifact provenance costs real-world work, and forging contemporary sensor receipts requires breaking post-quantum signatures across the {% include term.html id="dual-ring-pqc-boundary" %}, whose private root keys never leave the Inner Ring. Slow poisoning of deep history is capped by the {% include term.html id="historical-horizon" %}: admitted poison can only ever occupy hypothesis or firewalled narrative modalities, with bounded grounding and no path to actuation. Finally, because every gate is itself a governed operation, the firewall as a whole is a legitimate candidate for optimization by a future Q(rsi) loop under strict semantic invariance.

---

## 7. Relation to Existing Canon

The following table records, for each proposed element, whether it is already grounded in canon or genuinely new. No proposition herein redefines existing canon; newly named concepts are unregistered proposed terms pending glossary integration, except `q-anchor` and `grounding-class`, which are sealed as of v0.2.0 (`Q5`); the remaining coined terms stay `CANDIDATE`.

| Proposed element | Status | Canon grounding |
|---|---|---|
| Causal Arrow as sole time; calendars as projections | Grounded | [`docs/simemp.md`]({{ '/simemp.html' | relative_url }}); [`docs/chronosa.md`]({{ '/chronosa.html' | relative_url }}) §3.2 |
| Birth order and constructive digit genesis | Grounded | [`docs/abstractionLayers.md`]({{ '/abstractionLayers.html' | relative_url }}) §3.5; [`docs/q2_q9.md`]({{ '/q2_q9.html' | relative_url }}) §2 |
| Structural centrality predicate of Q(anchor) | Grounded | [`docs/qm.md`]({{ '/qm.html' | relative_url }}) §8; glossary `q-anchor` |
| Epistemic modality spectrum and statement rejection | Grounded | [`docs/qs.md`]({{ '/qs.html' | relative_url }}) §4 |
| Sheaf gluing on shared landmarks; threshold quorum | Grounded | [`docs/chronosa.md`]({{ '/chronosa.html' | relative_url }}) §1.1, §3.1 |
| Polyroot forest; lineage-disjoint independence | Grounded | [`docs/chronosa.md`]({{ '/chronosa.html' | relative_url }}) §1.4 |
| Historical horizon modality discipline | Grounded | Glossary `historical-horizon`; [`docs/qlog.md`]({{ '/qlog.html' | relative_url }}) |
| QUARANTINED lifecycle and receipt taxonomy | Grounded | [`docs/abstractionLayers.md`]({{ '/abstractionLayers.html' | relative_url }}) §3.6 |
| Transcendental constants as nullary generators | Grounded | [`docs/qexpr.md`]({{ '/qexpr.html' | relative_url }}) §3.2, §4.3 |
| Q(rsi) candidate pipeline and sealing | Grounded | [`docs/qs.md`]({{ '/qs.html' | relative_url }}) §6 |
| **Anchor Grounding Classes (I/P/S), dual predicate** | **New** | Generalizes [`docs/q2_q9.md`]({{ '/q2_q9.html' | relative_url }}) §2.3 genesis/verification boundary |
| **Tolerance envelopes declared in Class P contracts** | **New** | Consistent with metric-envelope ceiling discipline |
| **Source-Receipt Invariant** | **New** | Extends [`docs/qs.md`]({{ '/qs.html' | relative_url }}) §4.1 to artifacts |
| **Calendar Projection Contracts** | **New** | Extends the domain-projection architecture |
| **Qs History Library and artifact anatomy** | **New** | Concrete shape of the consensus-history ingestion gap |
| **Anti-Poisoning Ingestion Firewall (five gates)** | **New** | Composes existing canon mechanisms under one pipeline |

---

## 8. Open Questions and Integration Queue

All items below remain in `CANDIDATE` status. Sealing of any item occurs exclusively through the candidate pipeline of [`docs/qs.md`]({{ '/qs.html' | relative_url }}) §6 — deterministic measurement, {% include term.html id="boc-policy" text="BOC" %} selection, {% include term.html id="qn-rsi" text="Q(rsi)" %} sealing — at implementation time or under a dedicated optimization loop.

1. **Calibration wiring.** The mandatory {% include term.html id="historical-calibration-benchmark" %} is defined in the glossary and is now wired as a non-mutating CANDIDATE proposition at [`docs/q0_q1.md`]({{ '/q0_q1.html' | relative_url }}) §2.7 — a post-seal Class P grounding event that adds no stage to the six-stage onboarding state machine — closing this queue item; the wiring remains subject to deterministic measurement and BOC selection at implementation time.
2. **Ingestion pipeline codification.** The firewall of Section 6 is the proposed shape of the post-seal consensus-history ingestion capability, and its operational semantics (gate ordering, quorum thresholds, challenge resolution) are now proposed in [`docs/history_library.md`]({{ '/history_library.html' | relative_url }}) §5; the item remains open until the pipeline passes deterministic measurement and its threshold values are declared, as tracked by items 1–2 of that document's §7.
3. **Event frame definition.** The spatiotemporal coordinate frame of a discrete Q(event) — causal index, d-axes, zoom, causal-horizon cone — is used implicitly across the canon but not yet codified as a single frame definition.
4. **Receipt and intent duality.** The complementary temporal roles of the node genesis receipt (backward-looking sealing) and the intent contract (forward-looking delegation) are exercised throughout the canon but not yet named as a duality.
5. **Glossary registration.** The proposed terms — grounding class, source class, calendar projection contract, historical anchor artifact, ingestion gate — were registered as CANDIDATE glossary entries (together with the Qs History Library), closing the deliberate deferral. As of v0.2.0 (`Q5`), `grounding-class` is sealed together with `q-anchor`; `calendar-projection-contract`, `historical-anchor-artifact`, and `qs-history-library` remain `CANDIDATE` pending the candidate pipeline of [`docs/qs.md`]({{ '/qs.html' | relative_url }}) §6 and their respective Section 8 triggers. `source class` and `ingestion gate` remain unregistered vocabularies inside the still-candidate propositions of §3 and §6.

A proposed integration order, subject to the author's decision: the Source-Receipt Invariant first, as it grounds the library and calendar propositions; the History Library and Calendar Projection Contracts second; the onboarding calibration stage third.

---

## 9. License Alignment

This proposal is part of the {% include term.html id="licensed-work" %} and aligns with the {% include term.html id="ssl" text="Scaling Source License (SSL) 1.0" %}:

- **Attribution:** Any implementation or research derivative referencing this document must preserve the canonical {% include term.html id="paternity-reference" %}.
- **Open-Core Research:** Exploratory research and academic derivations of the propositions herein remain royalty-free under Non-Scaling Open Access, governed by the {% include term.html id="open-core-invariant" text="Open Core Invariants" %}.
- **Safe Harbor Integrity:** The Qs History Library is designed to operate as technical infrastructure of the licensed work. It exercises no editorial control over, and acquires no intellectual property in, sovereign human {% include term.html id="payload" text="Payloads" %}.
