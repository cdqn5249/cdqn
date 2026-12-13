---
layout: page
title: QnIR T187 intra-frame container edge-transfer specification
description: Additive Axiom-13 records widening rtag=2 admission to intra-frame block arguments with COW registration semantics (semantics draft.8.5.4, containers draft.34.4, calls draft.36.8); docs-only, implementation queued
nav_exclude: true
---

# T187 — Intra-frame container block-edge transfer (specification)

- Date: 2026-12-13.
- Baseline: `d0718d1f81e35a553bace1f09e2b118f124c45a4` (`main == origin/main`, clean; T186 sealed).
- Scope (docs-only, F19 QnIR-docs-isolated): `docs/qnir_semantics.md`, `docs/qnir_containers.md`, `docs/qnir_calls.md`, this receipt, `docs/logs/qnir/index.md`. No `src/*`, no boot edit, no other spec. **Stopped before commit for review**, per task instruction.
- Pre-read (incl. §2 lineage): qnir index; receipts `t115` (edge binding introduced), `t118` (multiblock callee decode), `t121` (callee-frame miss indexing), `t148` (move convention specified), `t149` (boundary-only implementation), `t177` (bind backstop), `t179`/`t180` (DP pricing); T176/T178 preflight probes (C1 wire form rejects at first `ARR_GET`, `Work=62`, both artifacts); Candidate-1 targeted check (`bind_edge_args`/`put_container`/P2/T166/F_max code reads); `docs/chronosa.md` v0.3.1 guardrails (differential-oracle parity preserved by symmetric implementation).

## Finding (Candidate 1, verified)

Intra-frame block-edge container transfer is inexpressible and lossy in both artifacts: decode admits `rtag = 2` signatures only at callee block 0 (`allow_container = callee && blocks.is_empty()`), so entry/callee-interior block arguments cannot declare a container type; and `bind_edge_args` mints the scalar store value (opaque handle `0`) into the target sid without registering the governed instance, so the first `ARR_GET`/`ARR_LEN` on the target argument rejects typed. The `C1` wire form in `qnir_containers.md` §7.6 executes only as the Share-2 abstract simulation (`containers.rs run_c1`), never as a wire stream.

## Specification changes (additive Axiom-13 records)

- **`qnir_semantics.md` (draft.8.5.3 -> draft.8.5.4)** — Revision Record (8.5.4); §2.2 governed-instance clarification (side-map body vs opaque-0 store view, P2 taking canonical bytes iff governed); §2.4 container block-argument binding rule (validate against target signature, register the same immutable body under `(target_sid, new_iid)` preserving the source — copy-on-write, no invalidation; governed-to-scalar and scalar-to-container bindings reject typed); §2.6 signature-position clarification (block-argument `bnd` admits `rtag = 2` on blocks `>= 0` in entry and callee streams).
- **`qnir_containers.md` (draft.34.3 -> draft.34.4)** — Revision Record (34.3->34.4 record); §7.3.1 runtime-representation paragraph (governed `(sid, iid)` map vs opaque-0 placeholder, `canonical_bytes` P2 form preserved, frame-boundary move vs intra-frame COW registration distinguished); §7.6 C1 wire-realization note (entry-stream `rtag = 2` args across `B0 -> B1 -> B2 -> B1`, `Work(E) = 94`, `B_hat = 106` maximal-prefix, matching the abstract simulation).
- **`qnir_calls.md` (draft.36.7 -> draft.36.8)** — Revision Record (36.8); §8.2.1 admitted-positions list widened in place to include intra-frame block-argument signatures; contrast paragraph (frame-boundary re-key+invalidate vs intra-frame COW registration preserving source; sole-return restriction and `F_max` one-live-value accounting retained); §8.7 register bullet recording the widening as SPECIFIED with implementation queued.

No committed byte, charge, opcode, digest, or fixture number changes (no committed program declares a container block argument); code implementation is a follow-up task, at which point the scalar-sig pass on a governed source becomes the typed rejection this text mandates.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Baseline verify `d0718d1` clean + pre-reads (index, t115/t118/t121/t148/t149/t177/t179/t180, Deep Review greps, chronosa guardrails) | complete | 0 | <120 s |
| SUCCESS | Baseline hygiene survey (bijections 6/3/3 exact, `$`=0 all three, backticks even, no BOM) | exact | 0 | <5 s |
| SUCCESS | Additive edits (3 version bumps, 3 records, 6 section amendments/clarifications) | applied | 0 | <60 s |
| SUCCESS | Hygiene re-check (bijection unchanged, added `$` = 0, added include tags = 0, backticks balanced, UTF-8 no BOM) | ALL PASS | 0 | <5 s |
| SUCCESS | `git diff --check` + scope | EXIT=0; only the 3 specs + receipt + index (+ this receipt untracked) | 0 | — |

No `FAILURE`/`UNDECIDABLE` events. Stopped before commit for review, per task instruction; no push performed.

## Frozen artifacts

84/84 corpus, K/C/B/F27/F6 digests, and all committed bytes unchanged (docs-only wave). QnIR `[PENDING]`, QnLang `[PENDING]`.
