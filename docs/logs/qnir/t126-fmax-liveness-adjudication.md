---
layout: page
title: QnIR T126 F_max frame-live-value adjudication
description: Docs-only Axiom 13 revision record (v0.3.0-draft.36.3) defining F_max as peak simultaneously live SSA values by exact backward liveness, superseding T123's total-definition surrogate pending T127
nav_exclude: true
---

# T126 — `F_max` frame-live-value adjudication (docs-only)

- Date: 2026-12-10.
- Baseline: `dc5473353a15ba66a14a48ed215b20ddcb2769cf` (`main == origin/main`, clean; T125 sealed).
- Scope (docs-only, F19-isolated): `docs/qnir_calls.md` only, plus this receipt, `docs/logs/qnir/index.md`, and `docs/logs/CONTEXT_BOOT.md`. No `src/*`, no `docs/qnir.md` (program-of-record wave entry therefore not added in T126), no other companion, glossary, or `docs/index.md`. No commit or push.
- Pre-read: `docs/qnir_calls.md` entire file; `src/qnir/src/calls.rs` (`frame_live_values`, `calls_ok_with_limits`); `src/qnir/src/interp.rs` (`make_sids:252`, `mint:1279`, `bind_edge_args:1289`, `active_args`); `src/qnir-py/qnir_ref.py` (`frame_live_values:3706`, `callee_live:1251/1281/1833`, `bind_edge_args:1383`); `docs/logs/qnir/index.md`; `docs/logs/CONTEXT_BOOT.md`; T125 receipt and T126 preflight measurements.

## Adjudication published (`docs/qnir_calls.md` v0.3.0-draft.36.3)

Frontmatter `version: 0.3.0-draft.36.2 → 0.3.0-draft.36.3`, `updated: 2026-12-08 → 2026-12-10`, plus one additive Axiom 13 Revision Record after the draft.36.2 record. All baseline §8 text, fixtures, charges, and digests are preserved verbatim. The record supersedes, for the current context (`docs/boc.md` §9.8):

1. **Normative definition.** Frame live values = the **peak simultaneously live SSA value count** over all program points of the callee's CFG under exact backward dataflow liveness (`live_in = uses ∪ (live_out − defs)`, `live_out = ∪ live_in(successors)`), with `argc <= F_max` as a separate conjunct. Definitions: block-0 arg ids `0..argc-1` at entry; later blocks' declared arg ids at block entry (bound from predecessor edge refs — matching `bind_edge_args` read-before-mint semantics); each defining instruction's dense P10 id at its instruction. Successors include `CLOAD`/`TBL_GET` fallback edges (empty edge-arg lists). Counting is per static id, not per minted instance; dead definitions are live nowhere.
2. **Distinction.** The peak is explicitly **not** the total static definition count; that total remains bounded by the `B_hat`/`S_max` structural gates (§3.4/§8.4/§9.4).
3. **K2/K6c clarifications (in-record, baseline text untouched).** K2's "(1 live value)" counts the top frame's `active_args` at the P2 point; `frame2`'s peak under the record is 2 (`a0`, `c2` before `ADD`), still admitted. K6c's "declaring > `F_max` live values" now reads peak (or `argc`) exceeding `F_max`, with the unchanged `B_hat = null`, `Work(E) = 0`, `n = 0` refusal shape.
4. **Implementation status, honestly.** T123's total-definition surrogate (`frame_live_values` Rust+Python, `callee_live` backstops) is superseded **pending T127**; until T127 lands the shipped artifacts still enforce the surrogate. T123's four fixtures peak at simultaneously-live **1** (the 65/33 cases are sequential dead definitions) and must be replaced/reinterpreted by genuinely-simultaneous fixtures in T127.
5. **Measured consequence (T126 preflight).** Exact backward liveness on emitted Stage-1 envelopes: `lex2` peak 17 (total 150), `parse_step` peak 19 at HEAD (total 134), `emit_tail_word` peak 5 (total 120), all other Stage-1 callees peak `<= 3` — the T125 blocker is normatively resolved; T125's multi-digit increment remains unlanded until T127 implements the record.

No new glossary slug, no new `{% include term.html %}` tag, no math-mode/Liquid-breaking syntax (plain-text/code-span conventions only, verified against the diff). QnIR remains `[PENDING]`.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | baseline `git rev-parse HEAD`/`origin/main` at `dc54733`, clean status, `git diff --check` | clean | 0 | not timed |
| SUCCESS | read-only preflight: `qnir_calls.md` entire, `calls.rs`, `interp.rs` SSA scoping, `qnir_ref.py` mirrors, logs/context | complete | 0 | not timed |
| SUCCESS | edit `docs/qnir_calls.md` (version bump + draft.36.3 record) | 1 file, +4/−2 (record paragraph + frontmatter) | 0 | not timed |
| SUCCESS | rendering sanity on the diff (no `{% include %}`, no `$` math, balanced code spans) | clean | 0 | not timed |
| SUCCESS | `git diff --check` / F19 scope (`git status -s`, `git diff --stat`) | EXIT=0; only `docs/qnir_calls.md`, `docs/logs/qnir/`, `docs/logs/CONTEXT_BOOT.md` | 0 | not timed |

No `FAILURE` events; no `UNDECIDABLE` events. No cargo/Python suite was run: T126 is docs-only and touches no artifact input (the `--fixture K` spec-OK strings and all committed bytes are unchanged).

## Frozen artifacts

`K1`–`K6`/`B1`–`B6` figures and digests unchanged (`K e83189cb00a56497` included); 84/84 corpus, `E = 5a438424…15da`, trace `369ada2b…5866`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, F27/F6 untouched by construction (no `src/` or corpus file changed). QnIR `[PENDING]`, QnLang `[PENDING]`. No commit or push. T127 (implementation) is the forward task.
