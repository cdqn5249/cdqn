---
layout: page
title: QnLang T245 SUB seed regeneration landed (parser encoding + dynemit tag-6 select)
description: Seed regeneration closing the T241/T242 SUB gap - parser.qnl gains binary-minus encoding (subp pending lane, bit-11 bind encoding, npact pending suppression) and dynemit.qnl gains per-slot sub flags with tag 5+issub+2*ismul at all three emission sites; all three parked probes pass un-ignored (direct sub94/sub00, full-path e2e sub94) plus a new ADD e2e parity case; seed pins re-harvested (parser 4fc0fcc6, pipeline 23e34169, dynemit 8baf21db), stage1_parser B_hat 21592->22708 and pipeline cap 40000->42000 (measured 40980), emit cap 33000->35000 (measured 34228); qnlang draft.41
nav_exclude: true
---

# T245 — SUB seed regeneration landed (qnlang draft.41)

- Date: 2026-12-16.
- Baseline: `c4ff6d099deb97c9b998d36b53035200935debd0` (`main == origin/main`, clean; T244 sealed first under the standing check-last-sealing rule; the 10-second halt after T244 elapsed with no stop received).
- Scope (F19 strict, seeds + their tests only): `src/qnlangc-stage1/{parser,pipeline,dynemit}.qnl`, pin constants in `src/qnlangc/tests/{stage1_emit,stage1_parser,stage2_dynemit,stage2_pipeline_seed}.rs`, 13 stage1 fixture import digests, `src/qnlangc/tests/stage2_dynemit.rs` (probes un-ignored + new ADD e2e case), `docs/qnlang.md` (draft.41), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer lines, Stage-1 pin line, test-count lines). Forbidden untouched: `src/qnlangc/src/*` (Rust lowering unchanged — the seed now matches it), `src/qnlangc-stage1/{lexer,emit,types,cbor,driver_test}.qnl`, `src/qnir*`, glossary. **Stopped uncommitted for review** (auto-continue applies unless the user sends a stop).
- BOC rationale: directed Alpha design (seed must reproduce Stage-0 bytes; stricter/verbal feedback). The T244 attempt proved surgical mirroring insufficient in two specific places; this landing fixes exactly those two: (1) the parser pending-lane interaction (`npact` must exclude `subp`, or the rhs digit double-counts phase and the arrow is never recognized — diagnosed by parse-only probe: SUB stream parsed to 2 nodes vs ADD's 3), and (2) direct-bind encodings must be parser-true (op bind carries the flag at bit 11 with the lhs char in the lv lane — hand-derived tag-lane arithmetic from T241 was lane-wrong). Both parked probes plus the e2e probe now pass un-ignored.
- Preflight past-log check (anti-loop): T241/T242/T243 probes and T244 attempt+revert are the complete prior record; this task is their specified follow-up (T242 regeneration specification steps 1–4, with step 5's DIV probe deferred to its own cycle since no DIV select exists to probe against yet). Parser mirror reapplied byte-identically to the T244 attempt (same resulting LF digest `1ecf71e9…` before the `npact` fix), so the delta over T244 is exactly the two diagnosed corrections.

## Changes

- **`parser.qnl`:** `subp` extraction (state bit 31), `gsub` chain mirroring `gplus` with `nsp`, `tsubr` folded into phase assembly/operand hold/emission flag, `badsub`/`pendbadsub` invalid terms, `bk11 = tsubr * 2048` bind encoding, `sub32term` into next-state — plus the T245 correction: `npact` now excludes `subp` (was the e2e fatal's root cause). New LF digest `4fc0fcc6…` (193 lines).
- **`dynemit.qnl`:** `issub0` init; per-slot bit-11 flag extraction/gating/carry mirroring mul (`t348s→t351s`, `t519s→t522s`, `t690s→t693s`); tag formulas generalized to `5 + issub + 2*ismul` at all three emission sites. New LF digest `8baf21db…` (2473 lines).
- **`pipeline.qnl`:** parser import digest only. New LF digest `23e34169…` (750 lines).
- **Pins/budgets re-harvested:** parser/pipeline pin constants (4 test files) and 13 stage1 fixture import digests; stage1_parser driver exact `B_hat` 21592 → 22708 and final P1 re-measured; stage1_emit ADD-driver cap 33000 → 35000 (measured 34228); pipeline driver cap 40000 → 42000 at all five assert sites (measured 40980). `lexer`/`emit`/`types`/`cbor` pins untouched.
- **Spec** (`qnlang.md` draft.41): §7.2 SUB seed-support paragraph + additive Revision Record (draft.41); versions bumped.
- **Tests:** the three parked SUB probes un-ignored and green (direct sub94/sub00 with parser-true binds `[3737600, 3407992]` / `[3147776, 3145848]`, e2e sub94 through the full seed path); new `dynemit_pipeline_e2e_add34_byte_exact` (first ADD e2e case, added during diagnosis and kept).

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T244 4-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard`; literal 10 s halt observed | T244 sealed `c4ff6d099deb97c9b998d36b53035200935debd0`; 0 paths after reset; halt elapsed with no stop | 0 |
| SUCCESS | Parse-only probe (temporary, removed): parse_all node count + words for `9-4->x;;;;` vs `3+4->x;;;;` | SUB len 3 == ADD len 3 after `npact` fix (was 2); op bind `3737600` = `'9'<<16 | bit11` | 0 |
| SUCCESS | `cargo test --offline -q --test stage2_dynemit -- dynemit_sub` | sub00 + sub94 passed (30.47 s) | 0 |
| SUCCESS | `cargo test --offline -q --test stage2_dynemit -- dynemit_pipeline_e2e_sub94_byte_exact` | passed byte-exact (68.12 s) | 0 |
| SUCCESS | `cargo test --offline -q --test stage2_dynemit -- dynemit_pipeline_e2e_add34_byte_exact` (new) | passed (67.35 s) | 0 |
| SUCCESS | `--test stage1_parser` (6), `--test stage1_emit` (15), `--test stage1_lexer` (4) | all passed (pins + re-measured B_hat/P1) | 0 |
| SUCCESS | `--test stage2_pipeline_seed -- pipeline_lit_zero_byte_exact pipeline_add00_byte_exact` | 2 passed (66.67 s; 42000 cap) | 0 |
| SUCCESS | `--test stage2_dynemit -- dynemit_add34_byte_exact dynemit_mul34_byte_exact`, `-- dynemit_pipeline_e2e_lit_zero_byte_exact`, `-- dynemit_pipeline_e2e_multi2_byte_exact` | all passed | 0 |
| SUCCESS | Bijection recount | `qnlang.md` 50 declared == 50 embedded distinct; dollar count 0 added | 0 |
| SUCCESS | Hygiene on added lines; `git diff --check`; scope audit | EXIT=0; boot ≤ 40 lines | 0 |

No full-suite rerun: targeted seed binaries cover every touched seed path (stage1 pins/drivers, pipeline cases, dynemit direct+e2e, regression spots for ADD/MUL/lit/multi). Counts move +1 test (330 → 331 by count; three previously ignored probes now execute). No `FAILURE` or `UNDECIDABLE` events remaining.

## Residuals carried

- DIV seed support: no select arm or parser encoding exists to probe yet — the T242 specification's step 5 DIV probe is its own follow-up (requires deciding emitted-op vs sentinel disposition for quotient ops).
- Seed-cap raise (16→32 codes) and literal–literal bypass elision seed-mirror remain queued behind this landing; both probes now document the exact shapes they must satisfy.
- QnIR and QnLang remain `[PENDING]`; no promotion claim is made.
