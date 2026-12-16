# Loop-8 Technical Dossier v0.9 — Errata and Companion Anchors (T228)

**Date:** 2026-12-16
**Applies to:** `docs/AiReviews/AiReviewQnIRv0.9_Dossier_Proposal.md` (742,409 bytes, 5,280 lines; generated at T215 from baseline `9deae2ac9da43c1efbc02fb192dbd9a49f6b122d`)
**Status:** Errata addendum — not a regeneration. The sealed proposal file is preserved verbatim as the artifact of record; each correction below supersedes the cited passage by reference. QnIR and QnLang remain `[PENDING]`.

This addendum discharges triage items P1–P7 from `docs/logs/qnlang/t216-aireview-v09-triage.md` (Dossier artifacts matrix). Line numbers cite the sealed dossier file as generated.

## P1 — Part III excerpts truncated; three §I.7 residuals undefined in Parts II/III

Part III flagship excerpts were capped at 1,400 characters by construction at generation (T215) and carry an explicit truncation marker where cut (for example line 5124 in III.196); they therefore end inside receipt scope lines, typically at the "Stopped uncommitted for review" sentence. Read the full receipt at each excerpt's cited path for the complete record; Part III is a finding aid, not evidence complete in itself.

The three §I.7 residuals are defined at these authoritative sources (none is reproduced in Parts II/III of the dossier):

- **Gate-5 dead `proof` exemption:** `docs/qnlang.md` Gate 5 row (line 462: `E_UNPROVED_INDEX` / `E_UNHANDLED_MISS`) and the T209 residual record (triage item Q6b). No parser contract item produces a `proof(...)` form; the exemption is dead and fails closed.
- **Python `get_key` linear scan:** `src/qnir-py/qnir_ref.py:3513` (`def get_key`) at current HEAD; the scan was at line 3491 at the dossier baseline. Performance residual only; no semantic claim in the dossier depends on it.
- **LoopExit both-arms-break narrowing:** `docs/qnlang.md:140` (draft.33 conservative residual: a branch whose arms both break may be rejected by the narrowing reconciliation — recorded behavior, not a silent admission) and the T211 receipt (`docs/logs/qnlang/t211-loop-exit-affine.md`).

## P2 — `???????` SHAs, blank titles, T172-vs-T176 range offset

The delta table's `???????` placeholders (lines 19, 32, 37 and Part IV lines 5038, 5051, 5056) split as follows:

- **T194 is sealed:** commit `62180d5379317ea2746c0c380bb9ef3768d14012` (the verified code baseline recorded in `CONTEXT_BOOT.md`). The generator missed it because that SHA was absent from the boot Seals list it parsed — a generator defect, now supplied here. Receipt: `docs/logs/qnlang/t194-stubs-and-match-ns.md`.
- **T176/T189 placeholders are accurate:** neither task has a commit or a receipt (preflight-only tasks). `???????` correctly records absence; do not substitute any SHA.
- **Blank-title rows** (T178, T183–T186) are receipt-less boot records from before per-task receipts were written. Their sealed subjects, now also recorded in the T227 backfill receipts, are: T178 `1abb698` align qnir specs (accounting, bootstrap, calls, containers) with Tranche-1 findings; T183 `921d568` align simemp v1.4.4 and boc v0.4.5 with Deep Review v0.8; T184 `465f879` reconcile qnir_calls, qnir_containers, and qnir_bootstrap with verified code and Deep Review v0.8; T185 `af84e33` align qnlang draft.13 and dcc_profile draft.6 with T181–T182 and Deep Review v0.8; T186 `d0718d1` reconcile qm, qs, qlog, and qphy domain specs with Deep Review v0.8.
- **Range offset:** the delta table heading claims T176–T214, but T172–T175 (dossier v0.8 assembly `e3d0656`, trim `48cdb62`, compact `6e9e9b7`, Deep Review v0.8 ingestion `fa4ea83`) are sealed tasks with no delta rows. They were omitted by the generator's range start, not unsealed; see their T227 backfill receipts.

## P3 — Part I.2 mischaracterizations (line 61)

Two corrections to the §I.2 sealed-delta sentence:

- "tuple frame boundaries `rtag=3`/`rtag=4` (T199)" must not be read as admitting both. The admitted tuple boundary is `rtag = 3`; `rtag = 4` (zoom) is **rejected** at every boundary. The normative text reproduced in Part II states this correctly (`docs/qnir.md` companion at dossier line 4653 and `docs/qnir_calls.md` §8.2.1 at dossier line 4826: `rtag = 3` admits, `rtag = 4` zoom boundaries reject). Part I's compression is the error.
- "maximal-prefix in-DP `OP_CALL` folding (T181)" credits one task for a three-task chain: in-DP folding and maximal-prefix pricing were sealed in QnIR at T179/T180, and T181 mirrored them in `qnlangc`'s `lower.rs` (Part III itself says so at dossier line 1437). Read T179+T180+T181.

## P4 — Part IV companion anchors supplied

Part IV lists byte counts for the included excerpts (II.10–II.14) but no full-file digests, and `docs/qexpr.md` (cited in I.6) is unanchored. Full-file SHA-256 digests **at the dossier baseline `9deae2a`** (computed from `git show 9deae2a:<path>`):

| Document | SHA-256 at baseline `9deae2a` | Lines | Bytes |
|---|---|---:|---:|
| `docs/qnir_semantics.md` | `c0cc63afba422e95b2d105b1da97277248a7a2f19e120aa878c42c992aa2262f` | 216 | 73913 |
| `docs/qnir_accounting.md` | `fad9800f5e87330751c020e03c83da272c11000e46600a506ae3c74dc8e1ffd6` | 106 | 40192 |
| `docs/qnir_containers.md` | `c932c7996e318385555cf1352d9ea6b77107e745e55514cd559197084a0ce866` | 303 | 39608 |
| `docs/qnir_calls.md` | `2d8445ea50c5138f24ef4034544cacb29066390caf8584d480f5a6cb069c6425` | 299 | 62067 |
| `docs/qnir_bootstrap.md` | `045f4e86db6047ee83cc392db03dbe1d1cab0c41e6b84bc632fe8e2d8ea41fa0` | 236 | 29090 |
| `docs/qexpr.md` | `4d2f3d84c873c5ebb357cabfc113944a284c79bfb04ab393792652044b50e0ff` | 512 | 60519 |

These digests anchor the baseline copies only; the live files have since advanced (for example `qnir_calls` draft.36.13 at HEAD). The 12 excluded-document anchors already in Part IV (lines 5267–5280) are unaffected.

## P5 — §I.6 framing vs the II.9 roadmap snapshot

§I.6 (line 77) attributes the Step 6.3–6.5 path to the roadmap (Part II.9), but two items it lists are not roadmap content: the 16-rule `OP_BYPASS` confluence certificate is sourced to `qexpr.md` §4.6.1 (anchored in P4 above), not to the roadmap; and the roadmap copy in II.9 is frozen at its T194 grounding snapshot (roadmap header: baseline `62180d5`, QnLang draft.17), which predates the T195–T202 seals. Read II.9 as a historical proposal snapshot; its C3/Alpha/Step 6.3–6.4 cells were corrected at T226 (sealed after this dossier), and the governing text remains SIMEMP/BOC/DCC as amended since.

## P6 — §I.3 cross-reference correction

Line 65 cites the `--verbose` / `U_op_crit = B_hat − 20` reporting as "(Part II.8/II.3)". Correct citation: **(Part II.8/II.9)** — the formula lives in `docs/qnlang.md` (II.8, §6.3/§7.1 reporting) and the roadmap §3.1 duration contract (II.9). II.3 is `docs/dcc_profile.md` verbatim and carries no such formula.

## P7 — Empty backtick spans in III.196

The III.196 excerpt (line 5121) contains empty backtick spans where the dossier renderer stripped a glossary include that sat inside backticks in the source T196 receipt. This is a rendering artifact of the generator, not a source defect — the same mechanism as triage item C8, verified source-clean and closed at T221. Read `docs/logs/qnlang/t196-two-layer-duration-contract.md` directly for the unrendered scope line.

## Currency note (informational, not a P-item)

Baseline evidence numbers inside the dossier (for example `src/qnir` 120/120 at line 13) describe the `9deae2a` boundary. They were superseded by the T224 audit's executed counts and the T225 portal sync (126/126 and 301/301). Nothing in Part I's review requests depends on the superseded counts.
