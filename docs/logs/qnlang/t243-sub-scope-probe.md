---
layout: page
title: QnLang T243 SUB scope probe sub00 (value-independence evidence)
description: Test-only addendum to T241/T242 - a second derived-encoding SUB probe at zero operands fails with the identical byte-compare signature, evidencing that the dynemit op-select gap is operation-wide (op-lane flag) rather than value-specific; a third derived probe (sub27) was dropped after its encoding proved unreliable at driver execution; no seed byte changed
nav_exclude: true
---

# T243 — SUB scope probe `sub00` (value-independence evidence)

- Date: 2026-12-16.
- Baseline: `7a7b65185f50dbabef0ee9a5690e539643ffc1c6` (`main == origin/main`, clean; T242 sealed first under the standing check-last-sealing rule; the 10-second halt after T242 elapsed with no stop received).
- Scope (F19 strict, test probe only): `src/qnlangc/tests/stage2_dynemit.rs` (one ignored probe), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer lines + test-count lines). Forbidden untouched: `src/qnlangc-stage1/*`, all other sources and specifications. **Stopped uncommitted for review** (auto-continue applies unless the user sends a stop).
- BOC rationale: the user asked how the SUB gap's scope is known to be operation-wide rather than value-specific. The SIMEMP fallback answer must be evidence, not assertion — so this task adds the variation probe instead of arguing from one data point.
- Preflight past-log check: T241 (dynemit-only probe, 9−4) and T242 (full-path e2e probe, 9−4) are the existing evidence; neither varies operand values. Code reading at T241/T242 already showed the tag formula (`5 + 2*ismul`, dynemit.qnl:526-528) depends only on the op-lane flag bit (extracted at :405-408), never on operand digits — this task tests that reading empirically.

## Probe and result

`dynemit_sub00_byte_exact` (binds `[3146240, 3145848]`, reference `Q(0)-Q(0)`, derived by the same lane arithmetic as T241: lhs word = add00 lhs + 512 for tag 6 vs 5) executed under `--ignored` fails at the identical assertion as sub94 (`dynemit bytes equal qnlangc reference (sub00)`, after successful driver execution) — the zero-operand case hits the same select gap as 9−4. A third derived probe (`sub27`, negative result) was attempted and **dropped before sealing**: its driver execution failed earlier than the byte-compare stage, so its encoding could not be verified independently of the select gap; parking an unreliable probe would mislead the regeneration task.

Scope conclusion, with its limits stated: the gap is operation-wide for SUB statements reaching dynemit `build_words` (any slot, any literal operand values), because (a) the select reads only the op-lane flag, (b) two operand-value probes (9−4, 0−0) fail with the same signature and correct digit lanes, and (c) ADD/MUL through the same select path pass for all probed values. Operand *shapes* beyond literals (named binds) remain covered by code reading only — the seed parser's accepted input shapes are themselves the boundary the regeneration must state.

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T242 4-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard`; literal 10 s halt observed | T242 sealed `7a7b65185f50dbabef0ee9a5690e539643ffc1c6`; 0 paths after reset; halt elapsed with no stop | 0 |
| SUCCESS | Probes executed under `--ignored`: sub94 (T241, pre-existing), sub00 (new) | both FAILED at `dynemit bytes equal qnlangc reference` — identical signature | 101 (expected probe reds) |
| SUCCESS | Dropped probe sub27 executed pre-removal | driver execution failed before byte-compare (encoding unverified) — removed, not parked | 101 (recorded) |
| SUCCESS | Hygiene on added lines; `git diff --check`; scope audit | EXIT=0; exactly the 4 scoped paths; boot ≤ 40 lines; seed pins untouched | 0 |

No suite run beyond the probes: the change is one ignored test; counts move +1 by count (329 → 330, three ignored probes in the dynemit binary). No `FAILURE` or `UNDECIDABLE` events remaining beyond the recorded probe reds.

## Residuals carried

- Seed regeneration (T242 specification) remains the next directed-design task, now with sub00 joining sub94 + e2e-sub94 as acceptance probes.
- QnIR and QnLang remain `[PENDING]`; no promotion claim is made.
