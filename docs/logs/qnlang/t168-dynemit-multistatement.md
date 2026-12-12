---
layout: page
title: QnLang T168 dynemit.qnl multi-statement generalization (loop builder, pad-52)
description: build_words generalized from single-statement nodes[1..2] to a straight-line loop over binds 1..3 (pending-ADD state in array slots, rank-table swap); multi-statement envelopes byte-exact (364/436/492 B) incl. e2e pipeline wiring; existing envelopes unchanged
nav_exclude: true
---

# T168 — `dynemit.qnl` Multi-Statement Generalization

- Date: 2026-12-12.
- Baseline: `fd34b8f8420e7596a6ba73ab14008b4407f9c10d` (`main == origin/main`, clean; T167 sealed).
- Scope (F19 QnLang-only): `src/qnlangc-stage1/dynemit.qnl`, `src/qnlangc/tests/stage2_dynemit.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. All other seed files byte-identical (CRLF restored after runs).
- Pre-read (incl. §2 lineage lookup): `t162` (word-packed framer, pad-44 design), `t165` (coverage + e2e split), T168 preflight probes (multi-statement 364 B/5 insns, mixed ADD+lit 492 B/7 insns with sequential sids, EMIT `[15,1,0,0]` invariant).

## Change

- **`build_words` generalized**: instead of hardcoded `nodes[1]`/`nodes[2]` single-statement inspection, the builder pads `nodes` to len 16 in place, pre-pads the word array to len 52 (cap 64), then processes bind slots 1..3 straight-line with pending-ADD state threaded through array slots and scalar binds: `tg==0` bind stores pending operand (value/sign/digest-rank cached in slots 46/47 + scalar); `tg!=0` with pending emits the rank-swapped CONST pair (T155 digest order via a 10-entry rank table, post-T160 `>` comparison for swap) + `ADD` with sequential sids; `tg!=0` without pending emits a standalone CONST (`INT_POS`/`INT_NEG`, cnt word always present). Header `insn_count` patched from the sid counter (`sid+2`), true word count in slot 51. Scope bound: ≤3 binds (≤3 literal statements, or 1 ADD + ≤1 literal, or 1 ADD alone) within the 52-word pad; two ADD statements (4 binds, 69 words) are out of scope.
- **`frame_envelope` bounds raised cleanly**: word count read from slot 51, packing fold `[0..<52]`, stitch loop 50 iterations, output cap(80) — multi-statement key-6 lengths (280–408 B, info-25 heads) verified byte-exact.
- **Cost shaping (measured):** the first loop-builder draft used a `Q(fold)` over binds — range-bound execution (15 bodies) plus guarded-`arr_get` hoisting fatals (T162 finding: fold is range-bound, not length-bound; guarded gets execute before their clamp). The final straight-line design pads arrays instead of guarding gets, uses a rank table (2 binds vs 40-bind masked lookup), and masked appends (3 binds/word on the pre-padded array) — synthetic `B_hat` falls from 13308 (T162 single-statement) to 16052–16608 for *all* cases (straight-line blocks execute regardless of bind count), DP == executed everywhere.
- **Tests (+4 in `stage2_dynemit.rs`, 11 total):** synthetic multi2 (364 B), multi3 (436 B), mixed lit+ADD (492 B) with full Rust==Python trace parity; e2e `pipeline -> dynemit` multi2 (364 B, DP==QnIR 43672 ≤45000, Rust driver + both-artifact emitted re-execution; Python driver parity split documented as in T165). Existing lit0/neg42 synthetic drivers now feed len-2 node arrays (loop builder consumes binds[1..len]; the trailing second-statement bind used by the old builder is gone), and the e2e lit0 stream uses `0->x;;;;` (extra `;` tokens pad `lex_all` without emitting binds — `lex_all` pads only from length ≥8).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| FAILURE (probe ×5, each diagnosed) | Python/cliprobe lowers+evals of generated loop builder | fold-init affine double-consume; range-bound fold executes past `nodes` len (arr_get OOB); rank-table `arr_get` unclamped (pad-bind val −48, lit val >9); rank table never dropped; e2e short-stream `lex_all` pad underflow (`parse_all` arr_get OOB at token 6) | 1 | each <1 s lower |
| SUCCESS (probe) | synthetic lit0/neg42/add00/add04/add34/multi2/multi3/mixed + e2e lit0/multi2 | all byte-exact vs `reference_cbor`; synthetic `B_hat` 16052–16608, e2e DP==executed 43472/43672 | 0 | Rust 10.5–12 s synthetic, ~46–48 s e2e |
| SUCCESS | targeted `--test stage2_dynemit` try 1 (pre-trim 6-block builder) | 11/11 but **295.61 s > 120 s cap** — trimmed to 3 bind blocks + pad-52 (above) | 0 | 295.61 s |
| SUCCESS | targeted `--test stage2_dynemit` try 2 (600→120 s cap) | **11/11** | 0 | 109.23 s |
| SUCCESS | full `CARGO_INCREMENTAL=0 cargo test --offline -q` (450 s cap) | **177/177** (per-binary: stage1_emit 94.05 s, stage2_dynemit 111.70 s in-suite) | 0 | 316.64 s |
| SUCCESS | CRLF restored (diff-quiet); `git diff --check` EXIT=0; scope = exactly the 5 T168 paths | EXIT=0 | 0 | not timed |

## Frozen artifacts

`lexer 9dc8d381…`, `parser d32da327…`, `emit af1df81a…`, `pipeline f334a21c…`, `cbor 67e02e42…`, `types be1e5d89…` (CRLF) — all byte-identical; `dynemit.qnl` LF `ed4d2128…` (2072 lines, was `5da8bb5d…`). All pre-existing envelopes byte-identical (283/291/412/420/428 B checks green). `src/qnlangc` **177/177**. QnIR `[PENDING]`, QnLang `[PENDING]`. Sealed by the T168 commit recorded in `git log` (no self-hash amend).
