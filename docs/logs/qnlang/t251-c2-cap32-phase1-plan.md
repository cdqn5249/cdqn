---
layout: page
title: QnLang T251 C2 seed-cap Phase 1 plan (cap16 inventory, B_hat/wall projection, cap24 vs cap32)
description: Read-only Phase 1 inventory and BOC plan for raising the Stage-2 seed stream cap from 16 toward 24/32; line-by-line cap/fold site inventory, baseline B_hat/wall evidence, projected cap24 vs cap32 impact, and a phased Phase-2 checklist
nav_exclude: true
---

# T251 ? C2 seed-cap raise Phase 1 (measurement / inventory / BOC plan)

- Date: 2026-12-16.
- Baseline: `30ea369240b7e404317a85c838589bc27580d68c` (`main == origin/main`, clean; T250 sealed).
- Scope (F19 strict): this receipt only, plus `docs/logs/qnlang/index.md` and `docs/logs/CONTEXT_BOOT.md` pointer refresh. **Zero edits to `src/*`, `docs/*.md` canonical specs/index/README, `OPENCODE_RUNBOOK.md`, or glossary.**
- Status: **Phase 1 planning receipt only** (no src mutation). Phase 2 is a separate BOC-gated task.

## 1. Baseline (measured, in-code record)

| Metric | Value | Source |
|---|---:|---|
| `src/qnlangc` gate | 334/334 executed, 0 ignored, 0 dropped, full ?4.1 sequential | T249/T250 receipts |
| pipeline B_hat (measured, all cases) | 40980 (cap 42000) | `stage2_pipeline_seed.rs` run_case assert / T245 comment |
| dynemit direct build_words B_hat | 16052..16608 (cap 20000) | `stage2_dynemit.rs` run_case assert / T162 comment |
| dynemit e2e dp B_hat (lit0 / multi2) | 48192 / 48392 (cap 60000) | `stage2_dynemit.rs` e2e case comments / dp_cap |
| C1a/C1b/C1c wall (sequential, pre-built) | 120.0s / 102.4s / 82.0s | T250 |
| C2a/C2b/C2c wall (sequential, uncontended) | 129.8s / 114.7s / 128.7s | T249 |
| Stream harness cap (T240) | 14 payload bytes (+2 terminators = 16 codes) | `driver_src` assert in both test files |
| S_max / F_max profile | S_max 4096, F_max 64 (64/32 class) | qnlangc/QnIR profile constants (existing) |

## 2. Site inventory (complete, by role)

### 2.1 `src/qnlangc-stage1/pipeline.qnl` (39 `cap(16)` type sites + fold bounds + 55 `cap(56)` sites)

| Lines | Role | Kind | cap16->24/32 impact |
|---|---|---|---|
| 9 | `lex_all` param/return type `cap(16)` | type | change to cap(N) |
| 10 | `lex_all` fold `over [Q(1)..<Q(16)] init ... cap(16)` | fold bound + init type | bound becomes N; init cap(N) |
| 25,28 | fold acc/result `cap(16)` | type | cap(N) |
| 44,59,74,89,104,119,134,149,164,179 | 10 pad stores `toks0..toks9` / indices `pad1..pad10` (8..17) | manual pad chain | extend to N-6 pads (or rework to fold); indices/count must cover N |
| 183 | `parse_all` param/return `cap(16)` | type | cap(N) |
| 187,191,195,199,203,207,211,215,219,223,227,231,233 | 13 manual pad stores `toksp0..toksp11,toksx` (indices 0..11,tlen) | manual pad chain | extend to N-1 pads / cover N slots |
| 234 | `parse_all` fold `over [Q(1)..<Q(13)] init ... cap(16)` | fold bound + init type | bound becomes N-3 (currently 13 for 16 slots); init cap(N) |
| 252,253,256 | fold acc/result `cap(16)` | type | cap(N) |
| 263-268 | `drop56`/`keep56` `cap(56)` | output helper type | unchanged for cap raise (output frame, not input stream) |
| 272 | `emit_program` input `cap(16)` | type | cap(N) |
| 284,293,302,311 | 4 node pad stores `pna11/22/33/44` (pt7/16/24/32) | manual pad chain | extend to cover N node slots |
| 568-754 | `wa`/`sa0..sa53` `cap(56)` word array (55 type sites) | output frame | unchanged unless bind count/frame changes |
| 756 | match result `cap(56)` | type | unchanged |

**Pipeline structural note:** lex uses fold bound 16 with 10 trailing pad stores; parse uses fold bound 13 with 13 leading pad stores. Both are coupled to the 16-slot layout. Raising to 24 or 32 requires re-deriving pad indices/counts and fold upper bounds consistently (mechanical but error-prone).

### 2.2 `src/qnlangc-stage1/dynemit.qnl` (28 `cap(16)` type sites + 253 `cap(64)` + 12 `cap(80)` sites)

| Lines | Role | Kind | cap16->24/32 impact |
|---|---|---|---|
| 8 | `build_words` input `cap(16)` | type | cap(N) |
| 20,32,44,56,68,80,92,104,116,128,140,152,164,176,188 | 15 node pad/normalize stores `a11..a179` | manual pad chain | extend to N-1 node stores |
| 227-364 | `wa0/a181..a316` initial `cap(64)` zero/store chain (header area) | build buffer | unchanged (output word buffer) |
| 373-383 | rank table `rtab/a317..a326` `cap(16)` | fixed 10-entry table typed cap(16) | can remain cap(16) (only 10 entries) or harmonize; NOT a stream-cap constraint |
| 428..(to ~916) | `cap(64)` build_words stores | build buffer | unchanged |
| 919-941, 947-962 | `cap(64)`/`cap(80)`/frame tail | build/output | unchanged |
| 965+ | `frame_envelope` cap(64)->cap(80), many stores | output frame | unchanged |

**Dynemit structural note:** `build_words` does NOT fold over the input cap; it pads/normalizes nodes via fixed sequential stores (15 stores for 16 slots) and then emits a fixed 3-slot instruction pattern into a cap(64) word buffer. Input cap raise is mostly type + node-pad extension; B_hat impact is proportional to added pad stores (small) plus any downstream guard changes. The rank table is independent (10 entries).

### 2.3 `src/qnlangc-stage1/parser.qnl` / `lexer.qnl` / `emit.qnl` / `driver_test.qnl`

- `parser.qnl`: **0** cap(16/24/32/56/64/80) / fold-bound sites. No direct change required for stream-cap raise.
- `lexer.qnl`: **0**. No direct change.
- `emit.qnl`: **0**. No direct change.
- `driver_test.qnl`: **0**. No direct change.

### 2.4 Tests

| File | cap(16) | cap(56) | cap(64) | cap(80) | 14-byte/16-codes harness cap | Role |
|---|---:|---:|---:|---:|---:|---|
| `stage2_pipeline_seed.rs` | 23 | 4 | 0 | 0 | 3 (2 comments + 1 assert/panic) | driver_src/fail_closed/overflow helpers construct cap(16) arrays and cap(56) result |
| `stage2_dynemit.rs` | 11 | 0 | 4 | 2 | 2 (comment + assert) | driver_src/e2e/fail_closed helpers construct cap(16)/cap(64)/cap(80) |

All test helper type strings must be updated consistently with seed signatures.

## 3. Secondary ceilings (F_max / S_max / pad-64 / bind count)

| Ceiling | Current | Effect of cap raise | Verdict |
|---|---:|---|---|
| S_max (store/array budget) | 4096 | More stores from more pads/fold iters; linear increase, far below 4096 | no blocker |
| F_max / frame peak liveness | profile 64/32 class | Fold body carries acc+node state; larger cap increases per-iteration live set slightly but same shape | PROJECTION: no blocker for 24/32, confirm by `--verbose` in Phase 2 |
| pad-64 word frame (`build_words` -> 64-word buffer) | 64 | Limits emitted instruction words, not input stream cap. 3 binds = 11 + 3*9 = 38 words; 4 binds = 47; 7 binds = 74 (>64) | no blocker for stream-cap raise alone; bind-count remains separate ceiling |
| 54-slot emit_program template (`cap(56)`) | 54/56 | Fixed literal/ADD template; independent of input cap | no blocker |
| 14-byte harness stream cap (T240) | 14 payload bytes | Artificial test-harness guard; must be raised deliberately with new cap | required harness change (not seed) |
| B_hat (pipeline) | 40980 / 42000 cap | Grows with fold iterations + pads (see ?4) | **primary blocker to manage** |
| B_hat (dynemit direct) | ~16608 / 20000 cap | Small growth (pad stores only, no input fold) | likely safe for 24, confirm for 32 |
| B_hat (dynemit e2e dp) | ~48392 / 60000 cap | Dominated by pipeline+dynemit; follows pipeline | follows pipeline |

## 4. B_hat / wall projection (PROJECTION, not measured)

**Method:** linear projection from fold-iteration delta. Pipeline lex fold: 15 iters (1..<16) now; parse fold: 12 iters (1..<13). Per-iter cost is roughly constant (one load/store/arith sequence). Pad stores add fixed per-slot cost.

| Scenario | lex fold iters | parse fold iters | est. pipeline B_hat | est. vs 42000 | est. dynemit direct | est. e2e dp |
|---|---:|---:|---:|---|---:|---:|
| cap(16) baseline (measured) | 15 | 12 | 40980 | 98% (cap 42000) | 16608 | 48392 |
| cap(24) projection | 23 | 20 | ~56000-62000 (+36-51%) | needs cap raise | ~17500-19000 | ~62000-70000 |
| cap(32) projection | 31 | 28 | ~72000-82000 (+76-100%) | needs large cap raise | ~18500-21000 | ~78000-90000 |

**Wall projection (linear, from uncontended baselines):**

| Scenario | C1a | C1b | C1c | C2a | C2b | C2c | <=150s? |
|---|---:|---:|---:|---:|---:|---:|---|
| cap(16) measured | 120.0 | 102.4 | 82.0 | 129.8 | 114.7 | 128.7 | WARN C1a only borderline; others ok |
| cap(24) projection | ~150-175 | ~130-150 | ~105-125 | ~145-165 | ~130-150 | ~145-165 | **borderline/fail for C1a,C2a,C2c**; needs 4-way split |
| cap(32) projection | ~185-220 | ~160-185 | ~130-150 | ~175-200 | ~155-180 | ~175-200 | **fails 150s target widely**; needs 4-way C1 and 4-way C2 or further |

All projections are PROJECTION (no src mutation / no run). They assume linear scaling in fold iterations and no superlinear S_max/F_max pressure.

## 5. BOC decision: cap(24) interim vs cap(32) direct

**Recommendation: cap(24) as interim Phase 2a, cap(32) as Phase 2b only after measured cap(24) receipt.**

BOC rationale (SIMEMP): cap(32) roughly doubles fold work and likely pushes multiple shards over 150s (and risks 300s on slower hosts), forcing shard-count churn and large B_hat-cap raises in the same wave. cap(24) gives +50% stream room (16->24) with moderate B_hat/wall growth and a smaller mechanical diff (fewer pad stores). Two-stage keeps each wave <=300s/receipted and preserves rollback.

If Phase 2a (cap24) measures clean with margin, Phase 2b (24->32) is a second mechanical wave with known delta.

## 6. Phase-2 patch & pin-propagation checklist (exact)

**Phase 2a (cap24) ? proposed split into 2 tasks (BOC):**

### Phase 2a.1 ? pipeline.qnl + pipeline tests (seed wave A)
1. `pipeline.qnl`: change lex_all/parse_all/emit_program input/output `cap(16)` -> `cap(24)`; update fold bound `Q(1)..<Q(16)` -> `Q(1)..<Q(24)` and parse bound `Q(1)..<Q(13)` -> `Q(1)..<Q(21)` (confirm exact bound from slot layout); extend lex pad chain to cover 24 slots; extend parse pad chain to cover 24 slots; extend emit_program node pad stores to cover 24 slots.
2. `stage2_pipeline_seed.rs`: update all `cap(16)` driver type strings -> `cap(24)`; raise harness stream cap 14->22 (or chosen) and update `16 codes incl. terminators` comments/asserts; re-measure B_hat and raise cap (42000 -> measured+margin).
3. Re-pin pipeline LF digest in all dependent tests (`stage2_pipeline_seed.rs`, `stage2_dynemit.rs` PIN_PIPELINE_LF, any other pin holders).
4. Run C1a/C1b/C1c sequentially; rebalance to 4-way if any >150s.

### Phase 2a.2 ? dynemit.qnl + dynemit tests (seed wave B)
1. `dynemit.qnl`: change `build_words` input `cap(16)` -> `cap(24)`; extend node pad/normalize stores from 15 to 23. Keep rank table cap(16) (independent) unless harmonizing.
2. `stage2_dynemit.rs`: update cap(16) driver strings; raise stream cap comment/assert to match; re-measure direct/e2e B_hat and raise caps (20000/60000 -> measured+margin).
3. Re-pin dynemit LF digest in dependent tests.
4. Run C2a/C2b/C2c sequentially; rebalance to 4-way if any >150s.

**Do not combine 2a.1 and 2a.2 in one task** unless both measured deltas fit comfortably; combining multiplies re-pin/B_hat churn.

## 7. ?4.1 shard plan (post-cap24, PROJECTION)

- Keep A1-A4, B unchanged.
- C1: split into **C1a/C1b/C1c/C1d** (4-way) if cap24 projection holds (target <=120s each); confirm by measured receipt.
- C2: split into **C2a/C2b/C2c/C2d** (4-way) if needed; C2a currently 129.8s baseline leaves no room.
- Runbook update required in the same task as the cap raise (F19 allows OPENCODE_RUNBOOK.md only when task scope includes it).

## 8. Gate / stop

- This task made **zero `src/*` edits** (verified by `git diff --name-only`).
- `git diff --check` EXIT=0.
- No test runs executed (inventory/receipt only). Baselines cited from sealed in-code measurements (T245/T249/T250).

## Residuals / next BOC

- Phase 2a.1 (pipeline cap24) is the smallest next seed wave if selected (one seed + its tests + re-pins).
- Real B_hat must be measured in Phase 2a.1 receipt; projections above are not PASS evidence.
- cap(32) deferred until cap(24) measured.
