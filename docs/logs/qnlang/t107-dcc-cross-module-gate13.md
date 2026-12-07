---
layout: page
title: QnLang T107 DCC cross-module P_eff Gate-13 enforcement
description: Re-check imported library declarations against the attenuated effective profile P_eff = P_root ◁ P_lib so may_emit/emit/Q(halt_with) cannot escape via Q(use); falsifiable tests.
nav_exclude: true
---

# QnLang T107 — cross-module `P_eff` Gate-13 enforcement

- Date: 2026-12-07
- HEAD before work: `4a11ca1c75f59c9bc4fc1d658c54676927f74d21` (`main == origin/main`, `git diff HEAD --stat` empty; verified).
- Scope (F19 strict): `src/qnlangc/src/{dcc,modules}.rs`; `src/qnlangc/tests/dcc_profile.rs`; this receipt; `docs/logs/qnlang/index.md`; `docs/logs/CONTEXT_BOOT.md`. NO `src/qnlangc/src/lower.rs`, NO `src/qnlangc-stage1/`, NO `src/qnir*`, NO `docs/dcc_profile.md`, NO `docs/qnir*`, NO glossary, NO `docs/index.md`. No commit, no push.

## Finding (confirmed at T106 preflight)

`modules::load` ran `gates::check(&lib, &lib_src)` under each library's **own** `Q(dcc)` profile before attenuation, then merged it. After `P_eff = P_root ◁ P_lib` was computed and written onto the root header, nothing re-checked the imported bodies against `P_eff`. A `dcc_pure_1` root (`may_emit = false`) importing a `d`/`dcc_strict_1` library that declares `![may_emit(...)]`, `emit`, or `Q(halt_with)` therefore passed static gates and was only caught later by QnIR's `--eval-cbor` gateway.

## Change

- `src/qnlangc/src/modules.rs`: each successfully pre-checked library is retained, and after the attenuation/header rewrite every retained library is re-checked with its header rewritten to the canonical `P_eff` member (`gates::check` unchanged). Violations are returned statically as the gate's own diagnostic (`E_UNDECLARED_TERMINAL_STATUS` for Gate 8/13, `E_SMAX_OR_BUDGET` for Gate 14). An unclosed meet still fails closed with `E_GROUNDING_VIOLATION`, never `d`.
- `src/qnlangc/src/dcc.rs`: comments only. The symmetric lattice meet `⊓` over the closed four-state registry is distinguished from the asymmetric import attenuation `◁` (`attenuate`: root `may_emit` inherited, ceilings/`enc_max` minimized, non-commutative). No registry, `canonical_ident`, or `qnir_name` behavior changed (frozen QnIR parity preserved).

## Tests (`src/qnlangc/tests/dcc_profile.rs`, new `imported_declarations_are_checked_against_effective_profile`)

- `dcc_pure_1` root importing `d` and `dcc_strict_1` libraries with `![may_emit(receipt)]` (no top-level `emit`, so the library's pre-link check passed) -> `E_UNDECLARED_TERMINAL_STATUS`.
- Same pair with `Q(halt_with)(receipt)` inside a `![may_emit(receipt)]` pattern -> `E_UNDECLARED_TERMINAL_STATUS`.
- CLI `--emit-qir` on the rejected import: non-zero exit and **no `.cbor` envelope written**.
- `d ◁ d`, `d ◁ dcc_strict_1`, `dcc_strict_1 ◁ d`, `dcc_strict_1 ◁ dcc_strict_1` with a `may_emit` tag -> still accepted (`may_emit` preserved for roots that own it).

## Verification (all waited to completion; real exit codes)

| Command | Result | Elapsed |
|---|---|---|
| `CARGO_INCREMENTAL=0 cargo test --offline -q --test dcc_profile` | 11/11 passed, EXIT=0 | 4.9 s |
| `CARGO_INCREMENTAL=0 cargo test --offline -q --test stage1_emit` | 3/3 passed, EXIT=0 | 230.4 s |
| `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnlangc`, final gate 1x) | **109/109**, EXIT=0 | **383.7 s** |
| `src/qnir` `CARGO_INCREMENTAL=0 cargo test --offline -q` (read-only) | 48/48, EXIT=0 | 3.6 s |
| `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (read-only) | 84/84 PASS, EXIT=0 | ~0.6 s |
| `git diff --check` | EXIT=0 | — |

The first `stage1_emit` run failed on the pre-existing working-tree line-ending pin drift (`lexer.qnl`/`parser.qnl` restored to CRLF by the previous seal's `git reset --hard`; their pins are LF). Restoring the pinned working-tree endings (no tracked-content change; `git diff --quiet` on content) made the rerun pass 3/3. This is the T95-documented repo fragility, not a T107 regression.

## Frozen artifacts (unchanged)

`E = 5a438424...15da`, trace root `369ada2b...5866`, `84/84` corpus, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, F27/F6 blocks. No `src/qnir*`, `docs/qnir*`, `docs/qnir_goldens.md`, glossary, or `docs/index.md` edit.

## Remaining nuance (honest; not T107)

- `f_max` still bounds declared callee `argc`, not total live frame values (`gates.rs`); `interp.rs` keeps its hardcoded runtime backstop.
- Gate 14 still applies `S_max` (a DP state count) to `![budget(W U)]`, and still uses the Cartesian trip product; `qnlang.md`'s `qir-enc-5` SCC-additive paragraph is a separate docs decision.
- `Q(match)` eager arms, `zoom` mantissa discard, and `Q(metric_dot)` scalar lowering are untouched here (they need lowering changes, `lower.rs` is out of scope).
- `cbor.qnl`'s `Q(23)` mask was repaired at T106; this receipt does not re-open it.
