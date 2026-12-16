---
layout: page
title: QnLang T244 SUB seed regeneration attempt reverted (surgical mirror insufficient)
description: Attempted surgical SUB regeneration of parser.qnl and dynemit.qnl (mirror-image subp lane, bit-11 op encoding, per-slot sub flags and tag terms) - direct probes narrowed to a single opcode byte but the full-path e2e execution broke (lane overlap in generated state machines), so all seed edits and pin moves were reverted byte-clean; probes re-parked ignored with T244 reasons; regeneration requires template reconstruction per the T242 specification, not patches
nav_exclude: true
---

# T244 — SUB seed regeneration attempt reverted

- Date: 2026-12-16.
- Baseline: `c4ff6d099deb97c9b998d36b53035200935debd0` (`main == origin/main`, clean; T243 sealed first under the standing check-last-sealing rule; the 10-second halt after T243 elapsed with no stop received).
- Scope (F19 strict, seed regeneration attempt): `src/qnlangc-stage1/{parser,dynemit,pipeline}.qnl` (edited, then reverted byte-clean), four test pin constants (moved, then reverted), `src/qnlangc/tests/stage2_dynemit.rs` (probe ignore-reasons updated), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer lines only; test counts unchanged at 330). Forbidden untouched at seal: every seed byte and pin (verified restored), `src/qnlangc/src/*`. **Stopped uncommitted for review** (auto-continue applies unless the user sends a stop).
- BOC rationale: the T242 regeneration specification is the directed-design next task. The SIMEMP fallback selects surgical mirroring (parser subp lane at state bit 31, bit-11 op encoding on the emitted bind, dynemit per-slot sub flags threaded exactly like the mul flag, tag `5 + issub + 2*ismul`) as the closest decidable attempt — it either lands with full parity or fails measurably. It failed measurably (below), so the seeds are restored byte-exact and the failure is recorded instead of a corrupting patch being landed.
- Preflight past-log check (anti-loop): T241 (dynemit-only probe), T242 (full-path probe + regeneration spec), T243 (scope variation) are the complete prior record; no regeneration attempt predates this one. Two-try discipline: the first attempt (unrestricted direct-bind encodings) failed on lane overlap in hand-derived encodings; the second (parser-generated path) is the attempt recorded here.

## What was attempted and what the evidence showed

1. **Parser mirror** (`parser.qnl`): `subp` extraction at state bit 31, `gsub` chain mirroring `gplus` with `nsp`, `tsubr` folded into phase assembly (`nphb`), operand hold (`keep4b`), emission flag (`emitflag2`), invalid/pending chains (`badsub`, `pendbadsub`), bind encoding `bk11 = tsubr * 2048`, and `sub32term` into next-state. **Dynemit mirror:** `issub0` init, per-slot bit-11 flag extraction/gating/carry mirroring the mul flag (`t348→t351s`, `t519→t522s`, `t690→t693s`), tag formulas `5 + issub + 2*ismul` at all three slot emission sites. Pipeline import digest and all test pin constants re-harvested from the edited seeds (parser `1ecf71e9…`, pipeline `934f86cd…`, dynemit `8baf21db…`).
2. **Direct-bind probes narrowed to one byte.** With both-words flag placement, sub94's envelope diff collapsed from the T241 multi-lane diff to exactly **one byte** (word 39: seed 5 vs reference 6) — the select threading works, but the remaining tag site (first-statement emission, whose flag state is the init/threaded predecessor rather than the current token's) still emits ADD. Hand-derived encodings also proved lane-fragile (alternative placements moved the diff to operand digit lanes), confirming hand encodings cannot substitute for the parser's own.
3. **Full-path e2e broke.** `dynemit_pipeline_e2e_sub94_byte_exact` executed the seed path into an `EXPRESSION_TOO_COMPLEX` fatal (ARR_GET in the driver after seed return), while the lit-zero e2e case stayed green — the parser-side mirror interacts with the sign/pending lanes (minus token handling at phase 0 vs phase 1, `psign`/`pendbad` chains) in ways the mirror did not capture. Diagnosing that interaction inside generated state machines without the generator is the regeneration task proper, not a patch.

## Resolution

All seed edits and pin moves reverted (`git checkout` on the three seeds; pin constants restored; verified: only the three probe ignore-reason lines differ from baseline in `stage2_dynemit.rs`, seed pins untouched, lit-zero e2e green post-revert at 64.33 s). The three SUB probes remain parked ignored with T244 reasons appended. No test count changes (330 by count, three ignored).

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T243 4-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard`; literal 10 s halt observed | T243 sealed `c4ff6d099deb97c9b998d36b53035200935debd0`; 0 paths after reset; halt elapsed with no stop | 0 |
| SUCCESS | Attempt execution: sub94/sub00 direct probes + e2e probe against mirrored seeds | direct probes narrowed to 1-byte diff (word 39 tag); e2e executed to fatal — attempt failed measurably | 101 (recorded) |
| SUCCESS | Revert verification: `git status` clean on all seed paths; diff limited to 3 ignore-reason lines | seeds byte-identical to baseline | 0 |
| SUCCESS | Post-revert regression: `cargo test --offline -q --test stage2_dynemit -- dynemit_pipeline_e2e_lit_zero_byte_exact` | 1 passed (64.33 s) | 0 |
| SUCCESS | Hygiene on added lines; `git diff --check`; scope audit | EXIT=0; exactly the 4 scoped paths; boot ≤ 40 lines | 0 |

## Residuals carried

- Seed regeneration remains open with sharper prerequisites than T242 stated: template reconstruction must reproduce the parser's phase/sign/pending lane interactions for binary minus (not merely mirror `gplus`), and dynemit's first-statement tag threading (flag lives in the following bind word). The three parked probes are its acceptance tests.
- Remaining queue after regeneration: seed-cap raise (16→32 codes), bypass remaining rules, Step 6.3b saturation placement.
- QnIR and QnLang remain `[PENDING]`; no promotion claim is made.
