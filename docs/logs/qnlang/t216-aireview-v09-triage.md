---
layout: page
title: QnLang T216 AI Review v0.9 archive and BOC triage matrix
description: Archives the verbatim Google Deep Review v0.9 text (front matter only added) and records the verified item-by-item BOC triage against sealed T215 baseline ef6e39a - five Tier-1 classes, spec-clarity and typo classes, governed deferrals, and F19-clean candidate groupings ranked by two-stage BOC; no spec or code fixes in this task
nav_exclude: true
---

# T216 — AI Review v0.9 archive and BOC triage matrix

- Date: 2026-12-15.
- Baseline: `ef6e39ac0d74914cb954d32edf7e9318b76721fd` (`main == origin/main`, clean; T215 sealed).
- Scope (Tier-1 / F19 strict): new `docs/AiReviews/AiReviewQnIRv0.9_DeepReview.md` (verbatim archive, front matter only), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/*`, all canonical/candidate specs, `docs/index.md`, `README.md`, the v0.9 proposal file, glossary. The archived body text is the reviewer's pasted output byte-for-byte as transmitted (two spots arrive garbled/truncated in transmission itself — QnLang item 4 second bullet and the §2.3 `Q(batch)` minor — and are preserved as received). **Stopped uncommitted for review.**
- Method (boc.md §5.1): every distinct finding extracted from the archived text and verified directly against sealed-T215 files before classification; no reviewer claim accepted unverified. Classes: **A** confirmed defect Tier 1 (I_Id/I_Met/I_Sec/Dependencies Determinism/F19), **B** confirmed defect/improvement Tier 2 or spec clarity/typo, **C** already satisfied/false positive (exact proof cited), **D** governed deferral (Step 6.3–6.5, Stage-2 key-9, Chronosa/QnKernel).

## Triage matrix

### Dossier artifacts (Parts I/III/IV of the v0.9 proposal)

| # | Item | Class | Evidence at sealed T215 |
|---|---|---|---|
| P1 | Part III flagship excerpts truncated at metadata headers; three §I.7 residuals (Gate-5 proof, Python `get_key` scan, LoopExit both-arms-break narrowing) undefined in Parts II/III; excerpts end "Stopped uncommitted" | B | Excerpts were capped at 1400 chars by construction (T215 generation); residuals are defined in `docs/qnlang.md` §6.2 (Gate 5), `src/qnir-py/qnir_ref.py:3491` (`get_key` linear scan, verified below), and the T211 receipt — none reproduced in the dossier. Dossier-generation fix, not a spec defect. |
| P2 | `???????` SHAs (T176/T189/T194), blank titles (T172–175/T178/T183–186), T172-vs-T176 range offset | B (T194 + blanks); C/D (T176/T189) | T194 IS sealed (`62180d5` per git log; absent from the boot seal list, hence the generator miss — confirmed). T176/T189 have no commits and no receipts (preflight-only tasks) — the placeholder is accurate for them. Blank-title rows are receipt-less boot records (T172–T175 etc. predate per-task receipts in the boot list). Range offset is real but unexplained in the dossier. |
| P3 | `rtag=4` mischaracterized as admitted tuple boundary in Part I.2; maximal-prefix folding credited to T181 alone | B | `docs/qnlang.md` §7.1 and `docs/qnir_calls.md:115` (draft.36.10): rtag=3 tuple admitted, rtag=4 zoom rejected at every boundary. In-DP folding sealed T179/T180 (QnIR) + T181 (qnlangc mirror). Dossier Part I text error (authored at T215). |
| P4 | Part IV omits full-file digests for the 5 excerpted QnIR companions; `qexpr.md` and other cited companions unanchored | B | Generated Part IV lists only the 12 excluded docs; companions appear only as byte counts of included excerpts. Confirmed by inspection of the generated file. |
| P5 | Part I.6 framing vs II.9 roadmap (items sourced to II.8/II.14; roadmap frozen at T194/draft.17) | B | Roadmap header rows (lines 14/17: baseline `62180d5`, QnLang draft.17) predate T195–T202 seals; I.6 attribution conflates II.9 with II.8/II.14 content. |
| P6 | I.3 cross-reference `(Part II.8/II.3)` for `--verbose`/`U_op_crit` | B (minor) | Dossier I.3 text verified: formula lives in II.8 (qnlang §6.3/§7.1) and II.9 (§3.1), not II.3 (dcc_profile). |
| P7 | Empty backticks `` in III.196 excerpt | B (minor) | Renderer artifact: an include inside backticks in the T196 receipt was stripped, leaving empty spans. Same mechanism as C8. |

### Constitutional / BOC / DCC / roadmap

| # | Item | Class | Evidence |
|---|---|---|---|
| C1 | Thermal leash divides energy upper bound by duration upper bound (simemp §4.4 cond.5; qphy §6.2) | **A** | `docs/simemp.md:327` (`E_phys · 1 ≤ P_thermal · T_phys` with `T_phys` an upper bound at :319) and `docs/qphy.md:332` (same inequality) verified verbatim. I_Met soundness flaw in the spec math (no code enforces the leash today — telemetry metadata only). |
| C2 | Single critical-path record cannot maximize both `U_crit` and `T_phys`; `U_crit ≤ ΔW_worst` unproven once tier hits nonzero | **A** (latent at Alpha: hits_tier = 0) | `docs/simemp.md:323` (single record), :325 (disjoint partition asserted), :326 (relation claimed). Reviewer's branch counterexample is arithmetically correct. |
| C3a | `L_exec` in `T_phys` denominator vs cond.2 "dividing ... is unsound" | B | `docs/simemp.md:319` vs `:324` verified; masked by `L_exec = 1` at Alpha. |
| C3b | `τ_compute` feeds `Admit(Q(reuse))` (cond.4, :326) but is absent from the `Π_D(E)` binding sentence (simemp §4.4, :303 binds only `(τ_U, τ_t)`); cond.5 never-feeds-back scope ambiguous | B | `docs/dcc_profile.md:128` already composes `τ_compute` by max — the gap is the simemp-side Π_D sentence + cond.5 scoping, not profile composition. |
| C4 | DCC `unset` ceiling erasure (`min` with unset-on-either-side) | B (spec text) — code already correct | Spec: `docs/dcc_profile.md:126` verbatim as quoted. Code: `src/qnlangc/src/dcc.rs:203-208` and `:231-236` already implement ⊤ semantics (`Some` wins). Spec/code divergence; fix is text alignment. |
| C5 | BOC singleton fail-closed vs pairwise lexicographic skipping (decoy candidate flips INCONCLUSIVE→SELECTED) | B | `docs/boc.md:155` (singleton rule), `:635` (pairwise skip), `:753` (BOC-4-T07) verified. Spec-internal tension; no BOC selector is implemented in code today. |
| C6 | Roadmap: C3 `ImplicitDeps=0`/M_coupling overclaims; Alpha gate untestable (native receipts, T_phys replayable with no vector); Step 6.3/6.4 calibration inversion; Step 6.4 symmetric error-bars framing for upper bounds | B | `docs/logs/boc-u-guided-discovery-roadmap.md:73` (C3 row), `:121` (Alpha gate), `:122-123` (Step 6.3/6.4 rows) verified. Proposal-document defects; roadmap is non-normative. |
| C7 | `calibrated=false` forbids `reuse`/`bypass` advantage (dcc §4/§6) contradicts simemp v1.4.4 decoupling | B | `docs/dcc_profile.md:131` verbatim; decoupling at `docs/dcc_profile.md:56` and simemp §4.4 v1.4.4 amendment. No code path enforces bypass calibration (bypass unlowered post-T207) — inert but normative-wrong. |
| C8 | dcc §1 empty inline code span | B (minor) | Same rendering mechanism as P7 (include inside backticks stripped by the dossier renderer); source text check at fix time. |
| C9 | dcc §3.1/§4 "four closed lattice states" stale (five since loop-1) | B (minor) | `docs/dcc_profile.md:90,110,116` verified; code already five-state (`src/qnlangc/src/dcc.rs:191-193`, canonical_ident trip discrimination :247+). Spec text only. |

### Domain specifications (qm/qs/qlog/qphy)

| # | Item | Class | Evidence |
|---|---|---|---|
| D1 | qphy §6.2 coupling formula omits kinetic/potential terms its prose includes | B | `docs/qphy.md:330` prose "(plus the trajectory's kinetic/potential terms)" vs formula `α_compute·U_op + β_bus·U_mem <= E_battery` in the same paragraph; §6.2 item 1 (:325) does carry ΔE terms. |
| D2 | qphy §4.3 binds `P_bus` frequency to minimum clock `f_clk_ref` (bound-direction reversal) | **A** (with C1) | `docs/qphy.md:245` verbatim ("declared minimum sustained reference clock `f_clk_ref`"). Same I_Met class as C1; group with the duration-contract task. |
| D3 | qs §1 Rung-0 surface overclaim ("§6 steps 1–4 minus handshake") vs qnlang/dcc/roadmap deferrals | B | `docs/qs.md:167` verbatim; §6 steps are the AI/LLM pipeline (qs:482-494) while `Q(rsi)`/generative loop is deferred (qnlang §1.3, roadmap §1.3). |
| D4a | qm σ_R ≡ ⊕ unconditional vs signed-zero prohibition at exact division | B | `docs/qm.md:469,471` verified; :472 carries the σ_C zero guard but no σ_R zero guard. Clarification fix. |
| D4b | qm quotient-sign parenthetical false for A<0, B<0 | B (confirmed math error) | `docs/qm.md:472` verbatim; reviewer counterexample A=-1, B=-3 → C=+1 verified by the constraint equation. |
| D5 | κ divisibility-chain invariant missing for custom schedules | B | `docs/qm.md:259,271` require only strict monotonicity; formulas at :384 (`κ(k)/κ(k-1)`) and :387 (`κ(z)/κ(k)`) presuppose divisibility. |
| D6 | (-k)! gateway-vs-runtime terminal-status tension | B | `docs/qm.md:506` (records `DIVISION_BY_ZERO_REJECTED`), `:510` (gateway interception = `REJECTION_BY_GATEWAY` status; runtime lift = `DIVISION_BY_ZERO_REJECTED`), `:601` (gateway interception, status unstated). |
| D7a | qs grounding tiers omit `G = 0`; `required = 0` denominator unguarded | B | `docs/qs.md:299` tiers verified (0 < G ≤ 3/10 then absent/∅; fraction present/required). |
| D7b | qs parse-ambiguous trigger uses conjunction vs boc tie rule | B | `docs/qs.md:490` verbatim ("equal keys and unresolved evidence"); boc §3.2/§6 tie→INCONCLUSIVE includes fully-resolved ties (`docs/boc.md:155` singleton analog). |
| D8 | qlog/qphy retain superseded "calibrated at Layer-0 onboarding" phrasing | B | `docs/qlog.md:289`, `docs/qphy.md:253` verbatim ".calibrated at Layer-0 onboarding through the Historical Calibration Benchmark receipt class"; simemp v1.4.4 harmonized to profile-fixed static bounds qualified/verified at onboarding. |
| D9 | qm §3.6 Rule 1 unscoped (B=Q(8) innermost digit need not be Q(1)) | B (minor) | `docs/qm.md:306` (Cons_B B∈{Q(2),Q(8)}), `:312` (Rule 1 unscoped), `:318` (Q(2) unique hash-governing). |
| D10 | `G = 1.0` float literals retained in qlog/qphy | B (minor) | `docs/qlog.md:364`, `docs/qphy.md:389` verbatim float-literal form. |
| D11 | qs intent-contract diagram row misalignment | B (minor) | `docs/qs.md:400` row located; cosmetic alignment only. |
| D12 | qphy §5 anchor table rows exceed width (83 vs 80 cols) | B (minor) | Measured: `docs/qphy.md:269,276` are 83 chars vs table width 80. |

### QnLang

| # | Item | Class | Evidence |
|---|---|---|---|
| Q1a | Tail/break container transfer consumption unstated in §2.3 (aliasing at surface level) | B | §2.3 (qnlang.md:138) lists consuming ops without tail/break moves; code: only pattern-tail `__ret` consumes (`src/qnlangc/src/gates.rs:753`), branch-arm tail yields rely on join snapshots + sweep. Underspecification, not observed miscompile. |
| Q1b | LoopExit: tail-yielded body-local container vs non-final iterations; halt_with arm participation; both-arms-break narrowing absent from normative §2.3 | B (narrowing itself D) | §2.3 draft.29 text (qnlang.md:138) covers per-exit consumption but none of (a)/(b)/(c) as reviewer lists; halt_with arms have no break-event exclusion in gates (only break-event synthetics). |
| Q1c | Local container-in-tuple construction rejection unstated | B | §5.2 `Q(2:cons)` row and §2.3 silent; gates has no tuple-container construction check (only call-boundary E_UNSUPPORTED_CALL_CONTAINER). |
| Q2 | EBNF: flat binary ops, no precedence/associativity; qprim/builtin_call overlap | B | `docs/qnlang.md:188` ("unambiguous"), `:295` (flat binary), `:264-272` overlap shapes; parser implements deterministic precedence (`src/qnlangc/src/parser.rs:1063,1087`) that the spec never states. |
| Q3 | Qchem §5.7 normative contradiction (bypass catalysis required; §6.4 example omits chirality+bypass, writes `= zero`) | B | `docs/qnlang.md:430` verbatim; §6.4 listing at :559; T207 fail-closed at :177/:182 (draft.31 §3.2/§7.1). |
| Q4 | §6.4 `step` example: tail returns `hit` (bool, undefined on miss path) instead of `out : StepOut` | B | `docs/qnlang.md:602-607` verbatim (table value type bool at :602 area; `-> hit` tail :607); identical text in `tests/fixtures/qs_qlog.qnl`. Passes gates because no tail-vs-ret type check exists — spec-example defect. |
| Q5 | `Q(store)` static source-order ordinal miscompiles under branches/loops | **A** | Spec row `docs/qnlang.md:652`; code `src/qnlangc/src/lower.rs:1980-1981` (global next_store_idx counter in emission order). Two stores in exclusive arms get ordinals 0/1 against runtime length 0; loop-carried store overwrites slot i each iteration. Silent wrong-slot writes on valid programs. |
| Q6a | Gate 4 PROMOTE raw-text witness | D (with B note) | `src/qnlangc/src/gates.rs` G4 `source.contains("PROMOTE")`; root lowering absent (fail-closed today). Recorded T209 residual; prerequisite before any root lowering. |
| Q6b | Gate 5 dead `proof` exemption | D (benign) | No `proof(...)` contract item in parser (`parse_contract_item` closed set); fails closed. Recorded T209 residual; §6.2 note owed. |
| Q7 | §2.3 stale `Q(batch)` reference | B (minor) | `docs/qnlang.md:138` contains `Q(batch)`; no Q(batch) in §4/§5.2. |
| Q8 | EBNF arr_len/get/set lines misaligned by one space | B (minor) | `docs/qnlang.md:264-266` measured one extra leading space vs siblings. |
| Q9 | draft.29 record cites §7.2 for LoopExit rows (should be §7.1) | B (minor) | Loop-break rows paragraph sits under §7.1 (qnlang.md:693, before §7.2 heading :697). |
| Q10 | §5.2 `leash`/`metabolic_cap` second param typed `uint` (lexical token, not qtype) | B (minor) | `docs/qnlang.md:402-403` verbatim. |
| Q11 | §7.1 match charge cell lists `CMP 1` (CMP costs 4 U; fold reuses existing CMP) | B (minor) | `docs/qnlang.md:663` row contains "(T108 adds `CMP 1`, ...)". |

### QnIR

| # | Item | Class | Evidence |
|---|---|---|---|
| R1 | K2 fixture frame-stack root off-by-one; §8.3 depth indexing ambiguous | B | Fixture text `docs/qnir_calls.md:203` ("P2 carries only frame2 plus parent_stack_root = S2") vs §8.3 :135-136; code computes the post-push root before binding callee args (`src/qnir/src/interp.rs:2439-2444`), i.e. S3 semantics at depth 3 — fixture/spec text wrong, code correct. |
| R2 | QO-21 memoization conditioned on "measured lookup cost" + bare breakeven | B | `docs/qnir_calls.md:158` verbatim; contradicts accounting F1 (static cost domain) and simemp §4.4 two-axis static predicate. Spec text only (memoization unimplemented in runtime dispatch today). |
| R3 | rtag=3 boundary validation outer-tag only; nested ZOOM bypass; INT_POS canonical value + key-9/block-0 agreement scope unstated | **A** | Spec `docs/qnir_calls.md:115`; code `src/qnir/src/interp.rs:1079` (`(3, Value::Tuple(_)) => Ok(())` — no recursion, bound ignored, nested ZOOM tuple passes). Boundary soundness hole vs "no boundary admits a zoom value in either direction". |
| R4 | `B_callee_body + charge(OP_RET)` decomposition vs maximal-prefix pricing | B | `docs/qnir_calls.md:152,154`; `docs/qnir_accounting.md:86`. Code reserve uses the same decomposition (`src/qnir/src/interp.rs:2438`, `callee_bh + 6`) — over-reserves by charge(OP_RET) on latch-terminated maximizing prefixes (fail-closed direction; admission may refuse admissible Intents near budget, never under-reserves). |
| R5 | Intra-frame COW registration vs OP_CALL per-sid invalidation (per-body anti-aliasing gap) | B (latent) | `docs/qnir_semantics.md:140` (source preserved) vs `docs/qnir_calls.md:115ff` + containers §7.3.1 (`docs/qnir_containers.md:113` states both disciplines). No determinism violation today (COW never mutates); Step-6.3 linear-opt precondition. |
| R6 | `#call_sites` clarification unpropagated to bootstrap §9.4 | B | `docs/qnir_bootstrap.md:105` normative `Σ dp_states(callee) + #call_sites + caller_scc_states <= S_max` vs `docs/qnir_calls.md:152` clarification (17 canonical for K3). |
| R7 | accounting §3.4 maximal-prefix amendment still says implementation is a follow-up | B (minor) | `docs/qnir_accounting.md:86` tail verbatim; superseded by T179/T180 seals. |
| R8 | containers §7.3.1 "fourteen words" unqualified vs canonical-zero encoding | B (minor) | `docs/qnir_containers.md:109`; semantics §2.6 canonical zero `(1, 0)` at `docs/qnir_semantics.md:181`. |
| R9 | containers §7.6 omits B3 from rtag=2 block-arg list; stale "until a wire fixture lands" | B (minor) | `docs/qnir_containers.md:167,172,179` verified (B3:0 arity-declared, edge passes a0; sentence superseded by T188). |
| R10 | §8.2.1 punctuation: semicolon-close after the REJECTION_BY_GATEWAY token followed by capital "No charge" | B (minor) | `docs/qnir_calls.md:105` verbatim substring confirmed. |
| R11 | §8.2.1 "QnLang emission of tuple signatures is a follow-up task" stale | B (minor) | `docs/qnir_calls.md:115` tail verbatim; superseded by T200. |
| R12 | §8.3 bnd-words parenthetical covers scalar forms only | B (minor) | `docs/qnir_calls.md:128` verbatim. |

### Governed deferrals (D) and already-satisfied (C) — consolidated

- **D:** Q6a Gate-4 (precondition recorded), Q6b Gate-5 (benign fail-closed), Q1b both-arms-break narrowing (conservative rejection, recorded T211), Step 6.3b saturation/`P_gap`, Stage-2 key-9 seed emission, Chronosa/QnKernel, OP_SATURATE provisional status. Reviewer items C6 (roadmap part) likewise D-adjacent but classified B above because the roadmap text overclaims today.
- **C (partial):** C4 implementation side (code already ⊤ — spec text only is B); R1 code side (push semantics already S3 — fixture text only is B); P2 T176/T189 placeholders (accurately unsealed — never committed; t176/t189 receipt files do not exist). No reviewer finding was wholly a false positive against the sealed tree; every other item verified as stated, with the two transmission-garbled spots (QnLang item 4 bullet 2 tail, §2.3 batch minor) preserved as received in the archive.

## Candidate groupings (F19-clean, two-stage BOC order)

Tier 1 first (A-class), then B by coupling:

1. **T217 (recommended first): QnIR boundary validation hardening (R3)** — `check_arg_value` recursion (reject nested ZOOM/container inside tuples, arity/bound discipline for rtag=3), mirror in `src/qnir-py`, §8.2.1 text (canonical INT_POS word, agreement scope), parity fixtures. Tier-1 I_Sec; ΔW_worst 0 (validation posts no charge); M_coupling low (one validator + spec section). Runner-up in same tier: **Q5 store ordinal** (qnlangc lower dynamic ARR_LEN index, ΔW 0 since ARR_LEN replaces CONST at equal charge; M_coupling low-medium: lower.rs + §7.1/§5.2 text + loop/branch tests).
2. **Constitutional duration wave (C1+C2+C3a+C3b+D2):** simemp §4.4 + qphy §4.3/§6.2/§6.3 amendments (sound leash direction, decoupled T_phys DP, L_exec removal from single-path denominator, τ_compute Π_D binding sentence, f_clk_max for P_bus). Docs-only spec wave; Tier-1 metric soundness.
3. **QnLang spec wave (Q1a-c, Q2, Q3, Q4, Q7–Q11):** qnlang.md §2.3/§4/§5.2/§5.7/§6.2/§6.4/§7.1 text corrections + qs_qlog fixture example fix; no code unless store-ordinal lands separately (item 1 runner-up).
4. **QnIR spec wave (R1,R2,R4,R5,R6,R7–R12):** qnir_calls/accounting/bootstrap/containers/semantics text alignment (code already correct on R1/R4-reserve direction noted; R4 code reserve decomposition reviewed in the same wave).
5. **Domain spec wave (D1, D3–D12):** qm/qs/qlog/qphy text corrections (math parenthetical, κ admissibility, G=0 mapping, calibrated phrasing, float literals, diagrams).
6. **Profile/BOC spec wave (C4 spec text, C5, C7, C9 + C6 roadmap):** dcc_profile §3.1/§4/§6 + boc §3.1/§10.6 + roadmap C3/matrix corrections.
7. **Dossier errata (P1–P7):** proposal regeneration fixes (excerpt selection, SHA parser, Part IV completeness, cross-refs) as a docs-only wave; the sealed proposal file itself is not edited in place.

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---|---:|
| SUCCESS | Baseline verify sealed T215 clean; v0.8 header read; archive written (front matter + verbatim body) | complete | 0 |
| SUCCESS | Item-by-item verification greps/reads against sealed T215 (simemp, boc, dcc_profile + dcc.rs, qphy, qm, qs, qlog, qnlang, qnir_calls/accounting/bootstrap/containers/semantics, interp.rs, qnir_ref.py, roadmap, dossier) | every matrix row evidenced above | 0 |
| SUCCESS | Hygiene: LF-only archive (CR count 0), no BOM, `git diff --check`, boot ≤ 40 lines, zero edits outside the 4 scoped paths | EXIT=0 | 0 |

No test runs (read-only verification task; archive + triage only). QnIR and QnLang remain `[PENDING]`.
