---
layout: page
title: QnLang T209 AST-accurate Gate-8/11/13 enforcement in gates.rs
description: Replaces the raw source.contains authorization and genesis checks with AST-accurate ones - contract-tag and expression may_emit calls by effective callee name now authorize gates 8 and 13, a may_emit=false profile rejects both forms plus emit and Q(halt_with) in either call form, plain-form halt_with(x) no longer evades gate 13, gate 11 fires only on a real Q(0) node, and the dead halt_withs collection is removed; qnlang draft.27; src/qnlangc 270/270 as shards
nav_exclude: true
---

# T209 — AST-accurate Gate-8/11/13 enforcement (`gates.rs`)

- Date: 2026-12-15.
- Baseline: `2645b45ba2fd53268b757b209cdf6f2d5b7723b6` (`main == origin/main`, clean; T208 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc/src/gates.rs` only in `src/`, plus `src/qnlangc/tests/t209_gate13_ast.rs` (new Shard-B suite, 5 tests), `docs/qnlang.md` (draft.27), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc/src/{parser,ast,lower,modules,exposer,main}.rs`, `src/qnlangc-stage1/*` (disk-only LF normalization of lexer/parser/emit during the gate, `types.qnl` kept CRLF, restored afterwards), `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary, and `docs/logs/OPENCODE_RUNBOOK.md` (see the C-shard timing note below). Zero new glossary slugs or `term.html` includes (qnlang 54/50 preserved). **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): T209 read-only `D(Task)` preflight (complete `source.contains` inventory, Facts collection paths, Gate-13/falsify/emit interactions, existing-test impact scan); T208 receipt residuals queueing this task.

## Root cause (source-verified inventory)

Four raw-text scans existed in `gates.rs`; three were authorization/genesis predicates a string literal could satisfy or trigger, and one is a deliberate lexical gate:

- **G8** (`source.contains("may_emit(")`, Qs/Qlog grounding) and **G13** (same substring for terminal-exit authorization): a `may_emit(` substring inside any string token (e.g. a `Q(use)` path) falsely authorized both gates.
- **G11** (`source.contains("Q(0)")`): textual only — a path string containing `Q(0)` fired `E_LOCAL_GENESIS_HARDCODE` with no genesis node present.
- **G4** (`source.contains("PROMOTE")`): textual witness with no AST surface (no parser contract item or builtin exists for it) — left unchanged, see Residuals.
- **§3.1 hygiene** line scan: legitimate lexical gate by design (string-aware for `/`); left unchanged.

Two structural defects rode along: the false-profile branch scanned contract strings only, so expression-form `may_emit(...)` under a `may_emit = false` profile passed; the G13 halt checks matched the raw call name, so plain-form `halt_with(x)` evaded them; and the `halt_withs` Facts field was never pushed anywhere (both loops over it were dead).

## Changes

- **`gates.rs`:** `may_emit_expr_spans` and `halt_with_spans` are computed once in `check_inner` from the collected calls by effective callee name (generic `call` forms resolve through the callee ident in `args[0]`). G8 requires `f.may_emit > 0` (parsed contract tags) or a non-empty expression span list; G13 `authorized` is the same disjunction. The false-profile branch keeps its single contract-tag diag (now keyed on `f.may_emit > 0`) and adds per-span diags for expression `may_emit(...)` sites; halt checks use `halt_with_spans` in both branches. G11 scans the arena for a real `QPrim { core: "0" }` node when `f.anchors == 0`. The dead `halt_withs` field and its two loops are deleted. G4 and the §3.1 scan are untouched.
- **Tests (`t209_gate13_ast.rs`):** string-literal `may_emit(` in a `Q(use)` path satisfies neither G8 nor G13; expression `may_emit` authorizes `Q(halt_with)` + `emit receipt` cleanly under `dcc0`; expression `may_emit` rejects `E_UNDECLARED_TERMINAL_STATUS` under `dcc_pure_1`; plain-form `halt_with(receipt)` rejects without authorization under both a permitting and a pure profile; G11 fires on a real `Q(0)` without `Q(anchor)` and not on a textual `Q(0)` in a path string.
- **Docs:** `qnlang.md` draft.27 (revision record + §6.2 Gate-8/11/13 AST-enforcement note), this receipt, index line, `CONTEXT_BOOT.md`.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `2645b45` clean; pre-reads complete | complete | 0 | — |
| FAILURE | Targeted v1: `--test t209_gate13_ast` (+ targeted set) | compile error: effective-name closure returned refs from two sources (lifetime) | 101 | — |
| SUCCESS | Fix (bool-returning effective-name helper): targeted `--test t209_gate13_ast --test dcc_profile --test worked --test t203_check_parity --test t208_mayemit_drop` | `51` passed (5+20+16+5+5) | 0 | <10 s |
| SUCCESS | Shard A1: `--test stage1_lexer` (seeds LF-normalized on disk) | `4` passed | 0 | 9.32 s |
| SUCCESS | Shard A2: `--test split` | `9` passed | 0 | 2.77 s |
| SUCCESS | Shard A3: `--test stage1_parser` | `5` passed | 0 | 24.43 s |
| SUCCESS | Shard A4: `--test stage1_emit` | `15` passed | 0 | 108.03 s |
| SUCCESS | Shard B (28 binaries incl. new `t209_gate13_ast`) | `210` passed | 0 | 50.38 s |
| SUCCESS | Shard C1: `--test stage2_pipeline_seed` | `10` passed — **284.59 s: above the calibrated 240 s row, under the 300 s hard ceiling (host variance vs T208's 173.24 s)** | 0 | 284.59 s |
| SUCCESS | Shard C2: `--test stage2_dynemit` | `17` passed — **289.18 s: above the calibrated 240 s row, under the 300 s hard ceiling (vs T208's 180.09 s)** | 0 | 289.18 s |
| SUCCESS | Restore CRLF checkout form; seed git diff empty; all 8 seed pins intact (types raw `be1e5d89`, cbor `67e02e42`, lexer `b768079d`, parser `39bb0068`, emit `af1df81a`, pipeline `ef55bf30`, dynemit `2039bca0`, driver_test `81838018`) | verified | 0 | <5 s |
| SUCCESS | Hygiene: `git diff --check`; qnlang bijection 54/50; backticks even; dollar 0 in docs; no BOM; boot ≤ 40 lines | EXIT=0 | 0 | — |

One compile `FAILURE` event (lifetime in the first helper cut), recorded with its fix. No command above the runbook `300s` hard ceiling. Full gate: `270` tests as shards (A `33` + B `210` + C1 `10` + C2 `17`), `768.70s` summed wall across shards, not a single command. **Timing note:** C1/C2 exceeded their calibrated 240 s per-binary rows this run; recalibrating those rows is a runbook decision outside this task's scope and is flagged for the seal step, not silently absorbed.

## Frozen artifacts

No seed byte, pin, opcode, charge, or envelope changes (C1/C2 byte-exact asserts green under the changed binary). QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried (out of scope for T209)

- **G4 `PROMOTE` textual witness:** satisfying `E_UNPROMOTED_ROOT` requires the substring `PROMOTE` anywhere in raw source; AST-ifying it needs a parser contract item or builtin (parser edits were forbidden here).
- **G5 proof exemption is dead:** `contracts.contains("proof")` can never fire — no parser contract item produces that substring — so indexed container access always draws `E_UNPROVED_INDEX` today. Giving G5 a real proof item is a parser+spec decision.
- **§3.1 `===`/`·` scan is not string-aware** (the `/` check is): tokens inside a `Q(use)` path string would false-positive. Negligible in practice; recorded.
- **`Qchem` catalysis/metric_dot/chirality gaps** and the dead `Species` declaration (carried from T208).
