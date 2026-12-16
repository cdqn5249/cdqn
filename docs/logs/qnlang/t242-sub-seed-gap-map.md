---
layout: page
title: QnLang T242 SUB seed-support gap map (parser encoding + dynemit select regeneration spec)
description: Characterization task completing the T241 probe - pipeline parser op-lane encoding for minus and dynemit tag-6 select are both missing (e2e probe executed and red), with the exact regeneration specification (template reconstruction, tag formula, pin/B_hat re-harvest list) recorded; both probes parked ignored as discriminators; no seed byte changed
nav_exclude: true
---

# T242 — SUB seed-support gap map (regeneration spec)

- Date: 2026-12-16.
- Baseline: `547e719b4820c73736e8516a2abda1282930fe8a` (`main == origin/main`, clean; T241 sealed first under the standing check-last-sealing rule; the 10-second halt after T241 elapsed with no stop received).
- Scope (F19 strict, test probes only): `src/qnlangc/tests/stage2_dynemit.rs` (one ignored e2e probe), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer lines + test-count lines). Forbidden untouched: `src/qnlangc-stage1/*`, `src/qnlangc/src/*`, `src/qnir*`, every specification file. **Stopped uncommitted for review** (auto-continue applies unless the user sends a stop).
- BOC rationale: the user directed that no remaining issues be left behind. The SUB seed gap (T241) is the next item; BOC ranking is undecidable between a hand-surgical seed edit and template regeneration, so the SIMEMP fallback selects the closest decidable option: complete the characterization executably (both probe paths red with recorded evidence) and specify the regeneration precisely, rather than corrupting a 2,454-line generated seed with a guessed patch. Hand-editing generated unrolled arithmetic without its generator risks silent parity corruption across every dynemit case — the opposite of the directed stricter/verbal discipline.
- Preflight past-log check (anti-loop): T241 proved the dynemit select arm missing (tag 5 emitted for tag 6 input, lhs digit lane correct). This task extends the probe to the full pipeline path (lexer→parser→dynemit) to map the parser side, and reads the select arithmetic (`5 + 2*ismul` tag formula at dynemit.qnl:526-528, mul flag threaded as SSA `t351` from bit 10 of the slot token at :405-408 into later slot blocks at :579/:698) to spec the regeneration.

## Probe results (executed)

| Probe | Path | Result |
|---|---|---|
| `dynemit_sub94_byte_exact` (T241, derived bind encoding) | dynemit select only | RED: seed emits ADD (5), reference SUB (6) |
| `dynemit_pipeline_e2e_sub94_byte_exact` (T242, stream `9-4->x;;;;` through pipeline lex/parse + dynemit build) | full seed path | RED: e2e execution diverges (62.38 s run captured in test output; emitted envelope ≠ reference) |

Both probes are parked `#[ignore]` with reasons naming this receipt; neither is deleted. The e2e probe failing on the full path shows the gap is not dynemit-only: somewhere in lexer→parser op-lane encoding or dynemit select the minus operator is lost (treated as addition or dropped), so regeneration must cover both seeds, not dynemit alone.

## Regeneration specification (next task)

1. **Template reconstruction:** parse `pipeline.qnl` and `dynemit.qnl` per-slot block templates from the committed text (blocks repeat with sequential SSA counters; slot-0 mul-flag computation is at dynemit.qnl:405-408, tag emission at :526-528, threaded consumption at :579/:698).
2. **Parser encoding:** give `-` (binary minus, distinct from negative-literal lanes) its own op-lane value in `parser.qnl`/`pipeline.qnl` parse output, preserving all existing ADD/MUL encodings bit-for-bit.
3. **Dynemit select:** generalize the tag formula from `5 + 2*ismul` to a 2-bit op select (`5`=ADD, `6`=SUB, `7`=MUL) computed per slot from the parser's op lane, threaded through the same SSA state pattern as `t351`.
4. **Re-pins:** `parser.qnl`/`pipeline.qnl`/`dynemit.qnl` LF digests in stage1/stage2 test constants, boot Stage-1 baseline line, and any `qnlang.md` seed-pin mentions; B_hat re-measured against the 40000 (pipeline) / 60000 (dynemit e2e) bounds.
5. **Un-ignore** both SUB probes; add the DIV probe at the same time (opcode select table must state DIV's disposition explicitly — emitted op or sentinel — since lower.rs emits tag for `div_euc`/`mod_euc` quotient ops only via calls, not binary tags).

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T241 4-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard`; literal 10 s halt observed | T241 sealed `547e719b4820c73736e8516a2abda1282930fe8a`; 0 paths after reset; halt elapsed with no stop | 0 |
| SUCCESS | Code reads: dynemit select arithmetic (:405-408 mul flag, :526-528 tag formula, :579/:698 threading), parser op lanes via e2e probe | gap map as recorded above | 0 |
| SUCCESS | E2E probe execution: `cargo test --offline -q --test stage2_dynemit -- dynemit_pipeline_e2e_sub94_byte_exact --ignored` | FAILED as characterized (62.38 s; emitted ≠ reference) — probe parked ignored after capture | 101 (expected probe red) |
| SUCCESS | Hygiene on added lines; `git diff --check`; scope audit | EXIT=0; exactly the 4 scoped paths; boot ≤ 40 lines; seed pins untouched | 0 |

No full-suite rerun: the only change is one ignored test; counts move +1 by count (328 → 329, two ignored probes in the dynemit binary). No `FAILURE` or `UNDECIDABLE` events remaining beyond the recorded probe reds.

## Residuals carried

- Seed regeneration (specification above) is the next directed-design task; it is large (two generated seeds + repins) and should be taken as its own cycle with the probes as its acceptance tests.
- Bypass remaining rules, literal–literal seed-mirror elision, and Step 6.3b saturation placement remain queued behind it in fallback order. Nothing is marked done that is not.
- QnIR and QnLang remain `[PENDING]`; no promotion claim is made.
