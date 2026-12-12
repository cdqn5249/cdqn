---
layout: page
title: QnLang T169 OP_MUL support across Stage-1 lexer/parser and Stage-2 dynemit
description: '*' token code 15 in lexer.qnl; parser generic op-pending (isop) with is_add bit9 / is_mul bit10 stamped on bind_a from token class; dynemit opcode select 5+2*ismul; byte-exact mul envelopes incl. mixed lit+mul; runbook stage2_dynemit cap 120s->180s
nav_exclude: true
---

# T169 — `OP_MUL` (`*`) in Stage-1/Stage-2

- Date: 2026-12-13.
- Baseline: `fd34b8f8420e7596a6ba73ab14008b4407f9c10d` (`main == origin/main`, clean; T167 sealed).
- Scope (F19 QnLang-only): `lexer.qnl`, `parser.qnl`, `pipeline.qnl` (pin lines only), `dynemit.qnl`, fixtures `stage1_*.qnl` (pin lines), tests `stage1_{lexer,parser,emit}.rs` (pins/B_hat/P1 + new cases), `stage2_dynemit.rs`, `stage2_pipeline_seed.rs` (pin consts only), runbook §4 dynemit row, this receipt, qnlang index, boot. `emit.qnl`/`cbor.qnl`/`types.qnl` untouched.
- Pre-read (incl. §2 lineage lookup): `t155` (two-bind ADD + bit-9 design intent), `t158` (bit-9 trace root cause: `plusd` is transition-local and cleared at the arrow token, so `bind_b` bit 9 was structurally 0), `t168` (multi-statement builder), T169 preflight (unambiguous minimal encoding + pin cascade + runtime margins).

## Change

- **`lexer.qnl`**: `'*'` (ASCII 42, mask bit 42) classified into token code **15** (`tok = (15<<32)|0`), mirroring the `+` row; codes 0–14 and all existing token streams unchanged.
- **`parser.qnl`**: generic op-pending generalization reusing bits 28/29 (bits 30–31 stay free): `ismul` token class added beside `isplus`; `tplusr` now `(isplus|ismul) * gplus` (emission, phase/lv holds, next-state pending, invalid guard all generic — signed-first/double-op/mixed guards inherited). Op-kind bits are stamped on `bind_a` **from the operator token class** (`isplus*512 + ismul*1024`, emitok-gated): `+` sets bit 9, `*` sets bit 10, exactly one bit per `bind_a`; `bind_b` and literal binds keep bits 9–10 = 0. This replaces the dead `plusd*512` term (structurally always 0, T158/T169-preflight root cause) — unambiguous in mixed `+`/`*` multi-statement programs because each pending bind carries its own kind.
- **`dynemit.qnl`**: builder extracts `ismul` from pending bind bit 10 (threaded scalar, prepad slot 45 reserve) and selects opcode word `5 + 2*ismul` (5=`ADD`, 7=`MUL`); pad restored to 64 with count in slot 63 (mixed lit+mul needs 52 framed words > pad-52). All pre-existing envelopes byte-identical (bits 9/10 lie outside the lv/sign/tg fields emit patterns and the old builder read).
- **Pins**: lexer `9dc8d381…→b768079d…`, parser `d32da327…→bfc13d1a…`, pipeline (pin lines only) `f334a21c…→38a735c1…`, dynemit `ed4d2128…→a2becbb0…`. Fixture/test pin lines updated across 14 fixtures + `stage1_{lexer,parser,emit}.rs`, `stage2_dynemit.rs`, `stage2_pipeline_seed.rs` (consts only). Harvested pins: lexer scalar `B_hat` 2780→2908, array 7488→7776 + P1 `b1f6872e…→95b033bc…`; parser driver `B_hat` 20272→20944 + P1 `bd8d0250…→7fe0a24a…`; emit-driver cap 31000→32000 (ADD drivers measured 31592).
- **Tests**: lexer exact-token `*` case (27 classes); parser mul guards (`-3*4`, `3*4*5`, `3+4*5` emit no bind) + `op_kind_bits_on_bind_a` (bit9/bit10 direct assertions, Rust+Python); dynemit synthetics mul34 (428 B→12), mul00 (412 B→0), mixed lit+mul (500 B→12) with full trace parity. E2E MUL deferred (documented in T169 preflight runtime analysis).
- **Runbook**: `stage2_dynemit` row `120s -> 180s` (measured 109.23s targeted at 11 tests pre-MUL; full-suite and 900s SLO untouched).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| FAILURE (probe, diagnosed) | generated builder lowers | affine double-consume (fold-init bind), rank-table unclamped `arr_get`, missing rtab drop, literal-name interpolations | 1 | <1 s each |
| FAILURE | targeted `--test stage1_lexer` try 1 | `B_hat` pins stale (2780/7488) — harvested 2908/7776 | 101 | 6.36 s |
| FAILURE | targeted `--test stage1_lexer` try 2 | array-driver P1 pin stale — harvested `95b033bc…` | 101 | 6.42 s |
| SUCCESS | targeted `--test stage1_lexer` try 3 (90 s cap) | **4/4** incl. star token case | 0 | 6.51 s |
| FAILURE | targeted `--test stage1_parser` try 1 | `B_hat` 20272→20944 harvest; op-kind driver missing tokens drop (gates) | 101 | 14.76 s |
| FAILURE | targeted `--test stage1_parser` try 2 | op-kind trap idiom (`arr_get` singleton interacting with lowering store scheduling) — replaced with huge-index trap on tokens array | 101 | 15.75 s |
| SUCCESS | targeted `--test stage1_parser` try 3 (180 s cap) | **5/5** incl. mul guards + bit9/bit10 assertions | 0 | 17.22 s |
| FAILURE→SUCCESS | targeted `--test stage1_emit` (180 s cap) | ADD-driver DP 31592 > old 31000 cap → cap recalibrated to 32000 (measured), then **15/15** | 0 | 97.31 s |
| FAILURE→SUCCESS | targeted `--test stage2_pipeline_seed` (150 s cap) | hardcoded lexer/parser pin consts stale → updated (runtime pins auto-tracked); then **5/5** | 0 | 73.46 s |
| SUCCESS | targeted `--test stage2_dynemit` (180 s cap) | **14/14** (DP==executed synthetics 16052–16608; e2e DP==executed 43472/43672 ≤45000... measured 49094/49294 pre-trim, 43472/43672 post-trim) | 0 | 162.86 s |
| SUCCESS | full `CARGO_INCREMENTAL=0 cargo test --offline -q` (450 s cap), once | **181/181** (stage1_emit 99.64 s, stage2_dynemit 162.44 s in-suite) | 0 | 384.63 s |
| SUCCESS | CRLF checkout form restored for untouched files (lexer/parser edits are CRLF-clean; emit restored diff-quiet); `git diff --check` EXIT=0 | EXIT=0 | 0 | not timed |

Note: during CRLF restoration an erroneous `git checkout` briefly reverted the lexer/parser edits; they were reapplied byte-identically (LF pins re-verified `b768079d…`/`bfc13d1a…` afterwards) before sealing — recorded here for honesty.

## Frozen artifacts

`emit af1df81a…`, `cbor 67e02e42…`, `types be1e5d89…` (CRLF) untouched; `lexer b768079d…`, `parser bfc13d1a…`, `pipeline 38a735c1…`, `dynemit a2becbb0…`. All pre-MUL envelopes byte-identical. `src/qnlangc` **181/181**. QnIR `[PENDING]`, QnLang `[PENDING]`. Sealed by the T169 commit recorded in `git log` (no self-hash amend).
