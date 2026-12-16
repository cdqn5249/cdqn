---
layout: page
title: QnLang T223 domain spec wave (qm/qs/qlog/qphy text corrections)
description: Docs-only domain wave closing Deep Review v0.9 triage items D1 and D3-D12 - exact zero orientation in Qm division, quotient-sign correction, the kappa divisibility chain, two-path negative-factorial status, binary-scoped innermost seed, Rung-0 demarcation overclaim, G = 0 tier and required = 0 guard, degenerate-tie rule, static-bound phrasing, float literals, diagram alignment, and qphy anchor-table widths; no code, corpus, or digest change
nav_exclude: true
---

# T223 — Domain spec wave: qm / qs / qlog / qphy text corrections (D1, D3–D12)

- Date: 2026-12-16.
- Baseline: `9189e945b45173126dcedd4858de76a3698cb37e` (`main == origin/main`, clean; T222 sealed first under the standing check-last-sealing rule).
- Scope (F19 strict, domain specs only): `docs/qm.md` (1.4.5), `docs/qs.md` (1.3.6), `docs/qlog.md` (1.2.4), `docs/qphy.md` (1.1.6), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer-level updates only). Forbidden untouched: `src/*`, `src/qnlangc-stage1/*`, `docs/qnlang.md`, `docs/qnir*`, `docs/simemp.md`, `docs/boc.md`, `docs/dcc_profile.md`, `docs/index.md`, `README.md`, glossary. **Stopped uncommitted for review.**
- BOC draft rationale: the highest-ranked remaining F19-clean grouping from the T216 matrix (grouping 5). Every item is a normative-text defect with zero code coupling; the two safety-relevant members are D4b (a false quotient-sign parenthetical that would license a wrong orientation at exact division under opposite signs) and D6 (a terminal-status conflict between the gateway and runtime paths). ΔW is zero by construction: no predicate, coefficient, charge, or committed byte is touched.
- Preflight past-log check: all D-rows appear in prior logs only as triage rows or forward references (`t216` matrix; `t219`/`t220`/`t221`/`t222` residual lists). `D2` was closed by T219; `D1` was explicitly left out of T219 because it needs its own formula/prose reconciliation; no prior task edited the D3–D12 sites. No loop, no superseded work.

## Items closed

| # | File | Change |
|---|---|---|
| D4a | `qm.md` §5.3 | Remainder orientation `σ_R ≡ ⊕` is scoped to `R > Q(0)`; an exact-division remainder collapses to the unique signed-zero origin form `⊙` (§3.1). Removes the unsigned-zero alias that contradicted the §3.1 zero rule. |
| D4b | `qm.md` §5.3 | The quotient parenthetical is corrected: for a negative `A` with `|A| < |B|` the Euclidean constraint yields `C ≠ Q(0)` — `C = -1` when `B > Q(0)` and `C = +1` when `B < Q(0)`, both with `R = |B| - |A|` — while `A >= Q(0)` yields `C = Q(0)` and the signed-zero guard applies. Counterexamples recorded both ways: `A = -1, B = 3` gives `C = -1, R = 2`; `A = -1, B = -3` gives `C = +1, R = 2`. |
| D5 | `qm.md` §3.3, §4.1 | The resolution lattice function is now stated as strictly monotonic **and divisibility-chained**: `κ(0) = Q(1)` and `κ(k-1)` divides `κ(k)` for every `k ≥ 1`. The §4.1 incremental-digit bound and consolidated quotient both presupposed integral ratios; the DCC extension discipline repeats the invariant, and §4.1 states why a non-divisible schedule would leave digits ill-defined. |
| D6 | `qm.md` §5.6.III, v1.4.4 record | Negative-factorial interception now states both paths: a statically known divisor is intercepted pre-dispatch with `REJECTION_BY_GATEWAY` and `ERR_DIV_ZERO`; an operand-dependent zero divisor reached in the runtime lifts to `DIVISION_BY_ZERO_REJECTED`, the receipt being `RECEIPT_DIVISION_BY_ZERO_REJECTED` on that path. Both are within the closed set and neither is a bounded-search outcome. |
| D9 | `qm.md` §3.6 | Rule 1 (non-zero innermost seed) is scoped to the hash-governing binary radix: under `B = Q(8)` the innermost seed may be any digit `Q(1)`–`Q(7)` (example `16 = Cons_8(Q(2), Q(0))`), with uniqueness carried by rules 2–3 plus the binary canonical form used for hashing. |
| D3 | `qs.md` §1 | The Rung-0 demarcation no longer claims the whole §6 pipeline. The executable surface is the typed deterministic substrate (typed source parsing and gate checking, deterministic measurement of an authored program, `R11'` lowering); stochastic generation, an automated BOC selector, the `Q(rsi)` generative sealing loop (Step 6.3; `qnlang.md` §1.3, roadmap §1.3), verbalization, and the §6.1 handshake remain Rung-1+. |
| D7a | `qs.md` §4 | The grounding tiers gain the missing explicit `G = 0` row (mapped to `MODAL_UNANCHORED`, gateway rejection), a sharpened `∅` row (no declared requirement and no verified receipt at all), and a `required = 0` guard: no `0/0` fraction is formed, `MODAL_EMPIRICAL`/`MODAL_CONSTRUCTIVE` always declare at least one sanctioned receipt so a zero declaration is a schema violation rather than a vacuous pass, and the only no-metric case is a modality that carries no `G` by construction. |
| D7b | `qs.md` §6 | The degenerate-tie sentence drops the conjunctive "and unresolved evidence" precondition: any non-isomorphic equal-complete-key tie is `INCONCLUSIVE` under `boc.md` §6, and unresolved evidence is one route to degeneracy rather than a precondition of it. |
| D11 | `qs.md` §5 diagram | The `Epistemic Scope` row is re-aligned to the box (leading separator space restored, one trailing pad removed; row stays 80 columns). |
| D8 | `qlog.md` §5.2, `qphy.md` §4.3 | The two-axis lookup-bound tables are restated as **profile-fixed static bounds qualified/verified at Layer-0 onboarding**, matching the `simemp.md` §4.4 v1.4.4 harmonization, replacing the superseded "calibrated at Layer-0 onboarding" phrasing. |
| D10 | `qlog.md` §7.2, `qphy.md` §8.2, `qs.md` §4 diagram | `G = 1.0` restated as the exact construct `G = 1`; the qs diagram's remaining retired float bounds (`G = 1.0` twice, `0.3 < G < 1.0`) are restated in exact rational form and re-padded to 80 columns. Historical revision records that quote the retired notation are preserved verbatim (Axiom 13). |
| D12 | `qphy.md` §5 | The two overlong anchor-table cells (`Q(c)`, `Q(Z_bus)`) are reflowed to the table's 80-column width with no content removed; every row of the §5 box is exactly 80 columns. |

Versioned records: `qm.md` Alignment Record (v1.4.5), `qs.md` Revision Record (v1.3.6), `qlog.md` Revision Record (v1.2.4), `qphy.md` Revision Record (v1.1.6); front-matter and metadata-table version/date bumped in each.

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T222 8-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard` | T222 sealed `9189e945b45173126dcedd4858de76a3698cb37e`; 0 paths after reset | 0 |
| SUCCESS | Preflight: T216 matrix rows re-read; D-token scan across `docs/logs/**/*.md`; T219 deferral text re-read | D2 closed at T219; D1 and D3–D12 open; mentions are residual lists only | 0 |
| SUCCESS | Site verification before editing (qm §3.3/§3.6/§4.1/§5.3/§5.6.III, qs §1/§4/§5/§6, qlog §5.2/§7.2, qphy §4.3/§5/§6.2/§8.2) | every row's quoted evidence matched the sealed tree; qphy overlong rows are 275/282 at this baseline (line numbers shifted by T219) | 0 |
| SUCCESS | Bijection/BOM/encoding audit on all four specs | qm 35 == 35, qs 29 == 29, qlog 28 == 28, qphy 32 == 32; no BOM; qm/qlog keep CRLF at rest, qs/qphy keep LF; zero tabs; zero float literals left in normative prose | 0 |
| SUCCESS | Preformatted-art width audit (`<pre>` and fenced blocks, all four specs) | every edited row exactly 80 columns; pre-existing overlong art lines at `qm.md:375` (83) and `qs.md:162` (82) are untouched and outside D12's qphy §5 scope | 0 |
| SUCCESS | `git diff --check` on the working tree | EXIT=0 (no whitespace errors on added lines) | 0 |
| SUCCESS | Scope audit `git status --short` | exactly the 7 intended paths (4 specs + receipt + index + boot); zero `src/*` edits | 0 |

No test runs: docs-only wave, no code path touched, so the QnIR `126/126`, `src/qnlangc` `301/301`, 84/84 corpus, `E = 5a438424...15da`, trace root `369ada2b...5866`, and the K/C/B/F27/F6 digests are unaffected by construction. No `FAILURE` or `UNDECIDABLE` events.

## Residuals carried

- `C7` (already closed at T221 as the draft.10 calibrated-bypass scoping), `C9` (already closed at T221 as the five-state text), and `C6` (roadmap C3/Alpha-gate/Step-6.3–6.4 overclaims) remain at the time of writing: the profile/BOC text wave has `C4`/`C5`/`C7`/`C9` sealed at T221, leaving the roadmap corrections for their own ranked wave. (An earlier draft of this residual still listed `C7` as open; corrected in place at T230 under GAP-8.)
- Pre-existing art-width exceedances at `qm.md:375` and `qs.md:162` are recorded, not fixed (neither is part of D12's qphy §5 item).
- QnIR and QnLang remain `[PENDING]`; SIMEMP/Qphy remain CANDIDATE; no promotion claim is made.
- Next ranked waves: dossier errata P1–P7 regeneration (docs-only), roadmap C6 corrections, `C7` dcc text, and the standing governance queue (`Q1`–`Q4`, `Q6`).
