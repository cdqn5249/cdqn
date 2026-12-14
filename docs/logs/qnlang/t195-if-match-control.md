---
layout: page
title: QnLang T195 structured control (Q(2:if) lazy branch, Q(match) block arms and scalar cases)
description: Lazy BR/JMP Q(2:if) distinct from eager Q(2:split) with arity-1/arity-0 joins, Q(match) block arms, scalar qprim cases with else on declared u8/u16/u32/u64/bool/Qm scrutinees, path-sensitive affine branch reconciliation for If, and a fail-closed Q(use) guard; Q(break) deferred to T198; src/qnlangc 230/230
nav_exclude: true
---

# T195 — Structured control: `Q(2:if)`, `Q(match)` block/scalar arms

- Date: 2026-12-14.
- Baseline: `5bba37407ca7cda1b596f173beef4f4fc6fcb6d7` (`main == origin/main`, clean; T197 sealed).
- Scope (Tier-1 / F19 strict): `src/qnlangc/src/{ast,parser,gates,lower}.rs`, new `src/qnlangc/tests/t195_if_match_control.rs`, `docs/qnlang.md` (draft.18), `docs/logs/OPENCODE_RUNBOOK.md` (§4 row recalibration), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc-stage1/*` (disk-only LF normalization of lexer/parser/emit during the final gate, types.qnl kept CRLF, restored afterwards), `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary. Zero new glossary slugs or term includes (qnlang bijection 50/50 preserved). **Stopped uncommitted for review.** `Q(break)` is queued as **T198**, not admitted here.
- Pre-read (linchpin lineage): receipts `t89` (decl-index exhaustiveness), `t117` (lazy BR/JMP match + arity-1 join), `t120`/`t142` (lazy load `or_else`), `t139`/`t140` (BR loop/fold shapes), `t144` (recursive carried collection, latch attribution), `t181` (in-DP folding + maximal-prefix), `t182` (path-sensitive affine snapshots; Split sequential), `t191` (`block_sig_words` rtag=2 joins), `t192` (exact peak-liveness), `t194` (match namespaces), `docs/qnlang.md` §2.3/§3.2/§4/§6.2/§7.1, and the four source files at every Split/Match traversal site.

## Design

- **`Q(2:if)` is a lazy branch, never Split.** Surface mirrors `Q(2:split)` (`T`/`F -> block` heads) but the node, gates path, and lowering are distinct: `CMP(cond, 0)` + `BR NE` to the T arm block / fallthrough to the F arm block (arity-0 edges, the T117 check-block idiom), each arm lowered exclusively in its own block, joining through one arity-1 `block_sig_words` argument (container results admitted via T191, unlike Split's gate-rejected container arms) or an arity-0 join when every non-halting arm is tail-less. Gates evaluate If arms on isolated `CtxFrame::Arm` snapshots reconciled unanimously at the join, exactly like `Q(match)` — never Split's sequential double-execution semantics. The untaken arm never executes (falsified by a dynamic-OOB `ARR_GET` in the untaken arm).
- **Shared arm machinery.** New `block_value` helper (block stmts in order, binds mint refs, optional tail) used by If and Match arms; legacy inline block copies in Split/Load keep their emission untouched. `arm_join_plan` decides the join statically (halting arms detected from `Q(halt_with)` shape; runtime halt confirmed by last-opcode HALT): mixed value/tail-less non-halting arms fail closed `E_LOWERING_AMBIGUOUS`; arms that already diagnosed their own failure keep the legacy no-jump behaviour (no second diag). Plain-expr variant arms emit byte-identically to pre-T195.
- **`Q(match)` block arms.** After `->`, a `{` opens `parse_block` (optional trailing `;`); otherwise `expr;`. A block arm may end in `Q(halt_with)` (entry stream): the arm block EMITs and HALTs, emits no join jump, and terminates the program there. Local binds/drops inside arms ride the existing Arm snapshot reconciliation.
- **`Q(match)` scalar cases.** Heads are `qprim` (stored as canonical decimal), `else`, or `qualified_ident`. Scalar mode applies only when the scrutinee is an Ident whose declared type resolves to `u8`/`u16`/`u32`/`u64`/`bool`/`Qm[lo..hi]`: duplicate values, out-of-range cases, mixed variant/scalar heads, duplicate `else`, and (without `else`) a distinct-case count differing from the u128-checked range size all fail closed `E_LOWERING_AMBIGUOUS`; an undeclared/complex scrutinee admits no scalar mode. Dispatch is a `CONST`+`CMP`+`BR EQ` chain over the scrutinee sid; with `else` every case is checked and fallthrough jumps to `else`, without `else` the last case is `JMP`-final on proven exhaustiveness. `_` was rejected as the wildcard spelling (not a valid letter-first ident; would need a lexer token) in favour of `else`.
- **`Q(use)` guard (scope-honest fail-closed).** `modules.rs` arena-shift and `exposer.rs` reachability walks cannot descend the new `If` node yet, and both files are outside this task's F19 scope. Rather than silently mislinking a merged module, gates fail closed `E_LOWERING_AMBIGUOUS` for any `Q(2:if)` in a program carrying a `Q(use)` header. The proper descent fix in those two files is a follow-up task (recorded below); single-file `Q(2:if)` is unaffected.
- **Traversals extended for `If`:** gates walk (branch group), `parent_map`, `count_fold_nodes`, `loop_state_count`; lower loop carried-bind collection and `collect_calls`. Gate-14 falsifiability: four nested loops with the innermost inside an If arm price at 9^4=6561 > S_max=4096 (729 without the descent) and reject with no envelope.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Baseline verify `5bba374` clean + pre-reads (12 receipts, spec, all Split/Match sites in 4 sources) | complete | 0 | <300 s |
| FAILURE | `cargo check --offline --tests` attempt 1 | `E0026` pattern field: gates If pattern used `fb` without `f:` rename | 101 | <60 s |
| SUCCESS | Field-rename fix + `cargo check --offline --tests` | compiles (pre-existing warnings only) | 0 | 2.65 s |
| FAILURE | Targeted `--test t195_if_match_control` try 1 | 11/12; `match_block_arm_halt_with` shape wrong: `Q(halt_with)` inside a callee pattern fatals at `OP_CALL` (entry-only per §7.1) | 101 | 5.61 s |
| FAILURE | Try 2 (entry-stream halt arm) | gates `E_UNDECLARED_TERMINAL_STATUS`: entry `halt_with` needs a `may_emit(...)` contract in the program | 101 | 2.0 s |
| SUCCESS | Try 3 (authorizing pattern added to the test shape) | **12/12** | 0 | 2.2 s |
| SUCCESS | Adjacent targeted `--test split --test loop_lowering --test t182_gate14_affine --test t194_stubs_and_match_ns --test bootstrap` | all PASS (split/bootstrap/t182/t194 counts at sealed values) | 0 | 12.18 s |
| SUCCESS | Final gate: LF-normalize lexer/parser/emit only (types.qnl CRLF pin `be1e5d89` kept), `CARGO_INCREMENTAL=0 cargo test --offline -q` once (540 s pre-authorized cap) | **230/230** (218 prior + 12 new), 0 failed | 0 | 425.37 s wall |
| SUCCESS | Restore CRLF checkout form for lexer/parser/emit | all 8 seed digests/CRLF counts byte-identical to pre-run record; stage1 git-diff empty | 0 | <5 s |
| SUCCESS | Hygiene: `git diff --check`; qnlang bijection 50/50; backticks even; dollar 0 in docs; no BOM; boot ≤ 40 lines | EXIT=0 | 0 | — |

Two targeted test-shape failures on the halt-arm test (callee-entry rule, then `may_emit` authorization), each diagnosed from the exact diagnostic and fixed in the test shape only; no implementation thrashing. No `UNDECIDABLE` events. All processes awaited; exit codes captured unmasked.

## Frozen artifacts

Stage-1 seed pins intact (final stage1 git-diff empty). 84/84 QnIR corpus untouched (qnlangc-only change; release `qnir` used read-only as parity oracle). Pre-existing variant-match, split, loop, fold, and load emissions byte-identical (adjacent suites above at sealed counts/pins). QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried

- **T198 (`Q(break)`):** bounded-loop early exit is designed but not admitted here — it needs the Emitter loop-context/terminated discipline, trip>1-only admission, carried-collection descent, and loop-exit affine reconciliation in gates. Production proposed in the T195 preflight: `"Q(break)" ["(" expr ")"]` inside `Q(loop)` bodies only.
- **Modules/exposer `If` descent (follow-up, outside T195 scope):** `modules.rs` `shift_kind` and `exposer.rs` reachability must descend `If` children; until then the gates fail-closed guard rejects `Q(2:if)` under any `Q(use)` header (conservative: also covers root-file If in linking programs).
- Scalar scrutinee must be a declared Ident; an undeclared/complex scrutinee admits no scalar mode (fail closed).
- Runbook §4 full-suite row recalibrated `450s -> 540s` from the measured 425.37 s (host variance vs T194's 450.6 s), well below the 900 s SLO ceiling.
- Gate-14 `f_max` remains exact only on the emission path (`--check` argc-only, unchanged from T192).
