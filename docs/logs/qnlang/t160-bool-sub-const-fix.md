---
layout: page
title: QnLang T160 emit_bool_sub_const boolean fold fix (=, ~=, <, > now exact {0,1})
description: Operand order fix in emit_bool_sub_const (SUB(const,a) = 1-a); =/~/</> true cases evaluated to -1 (T159 audit probe); direct-value t60 assertions added; only qchem sha and stage1_parser P1 re-pinned, all B_hats and emitted envelopes unchanged
nav_exclude: true
---

# T160 — `emit_bool_sub_const` Boolean Fold Fix

- Date: 2026-12-11.
- Baseline: `9543aeb272c9a0404024138a1da8fb65ab331482` (`main == origin/main`, clean; T159 sealed).
- Scope (F19 QnLang-only): `src/qnlangc/src/lower.rs`, `src/qnlangc/tests/{t60_cmp_ops,fold,stage1_parser}.rs`, this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden-and-untouched: `src/qnlangc-stage1/*` (CRLF disk form restored after runs), `src/qnir*`, all specs.
- Pre-read (incl. §2 lineage lookup): `t60` (exact-boolean lowering intent + outcome-only test), `t158` (pipeline `!=`-only workaround + trace observation), T159 read-only audit (probe of all 7 operators, blast-radius inventory).

## Defect (T159 audit, reproduced)

`emit_bool_sub_const(a, v)` (`lower.rs:612-615`) emitted `SUB(a, CONST(v))` = `a - v`, but every caller passes `v=1` intending `1 - a` (lower.rs:963 comment "exact boolean {0,1}"; T60 receipt: `OP_SUB(CONST(1), OP_MUL(s,s))`). Direct-value probe (21 cases, Rust==Python identical): `=`/`~=` true → **-1**, `<` true → **-1**, `>` true → **-1**; `!=`/`<=`/`>=` correct {0,1}; all false → 0. The `bnd=1` bound admits -1 (|v|<=1), so no fatal — spec `bnd bool <= 1` (qnlang.md §7.5) holds as a bound but the {0,1} set contract is violated. T60's ARR_GET-index test cannot detect it: index -1 and index 1 both go out of bounds (`EXPRESSION_TOO_COMPLEX`).

## Fix

- `lower.rs:612-615`: swap operands — `emit_bool_arith(6, c, a)` emits `SUB(CONST(v), a)` = `v - a`. Same instruction count/bounds → **every `B_hat` unchanged**; only the SUB operand register order in envelope words changes where `=`/`~=`/`<`/`>` insns occur.
- `t60_cmp_ops.rs`: new `every_comparison_operator_returns_exact_zero_or_one_value` — 28 cases (4 operand pairs × 7 operators) binding the comparison result and asserting the exact final scalar (`1` true / `0` false) in Rust **and** Python with SUCCESS. This fails on the pre-fix lowering (true read -1) by construction.

## Pin deltas (only affected pins re-pinned; harvested from exact failure output)

| Pin | Old → New | Unchanged |
|---|---|---|
| `fold.rs` qchem sha256 | `a8edfcfce33945af` → `96b71ae4c5960360` | 2231 B, `B_hat=180` |
| `stage1_parser.rs` driver final P1 | `709b6518dfaccc51…` → `bd8d02506054d397…` | `B_hat=20272` |

Predicted-and-verified non-impacts: Stage-1 emitted envelope bytes identical (parser binds unaffected — `zero` differs only on trailing zero-token steps where no bind emits), `pipeline.qnl` byte-exact cases unchanged (full suite green), `call_worked` envelope untouched (no comparisons), `worked` metric_dot P1-inequality still holds with true now exactly 1.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| FAILURE | targeted `--test t60_cmp_ops --test fold --test worked` try 1 | qchem sha mismatch only (actual `96b71ae4c5960360`); cargo aborted remaining binaries this invocation | 101 | 4.64 s |
| SUCCESS | targeted try 2 (after qchem re-pin) | t60 **4/4** (incl. new direct-value test), fold **4/4**, worked **16/16** | 0 | 11.21 s |
| FAILURE | targeted `--test stage1_parser` try 1 (LF-normalized disk, §5) | driver P1 mismatch only (actual `bd8d02506054d397…`; `B_hat=20272` assert passed first) | 101 | 41.14 s |
| SUCCESS | targeted `--test stage1_parser` try 2 (after P1 re-pin) | **4/4** | 0 | 83.77 s |
| SUCCESS | full `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc`, once (1500 s cap) | **164/164** (163 + new t60 value test), under cap | 0 | 1192.1 s |
| SUCCESS | CRLF checkout form restored (`git checkout --` lexer/parser/emit, diff quiet); `git diff --check` EXIT=0; scope = exactly the 7 T160 paths | EXIT=0 | 0 | not timed |

## Frozen artifacts

Stage-1 seed pins untouched (`lexer 9dc8d381…`, `parser d32da327…`, `emit af1df81a…`, `types be1e5d89…`, `cbor 67e02e42…`, `pipeline f334a21c…`); literal/ADD/pipeline emitted envelopes byte-identical. `src/qnlangc` **164/164**. QnIR `[PENDING]`, QnLang `[PENDING]`. Sealed by the T160 commit recorded in `git log` (no self-hash amend).
