# OPENCODE_RUNBOOK

Reusable OpenCode session/agent process for this repo. Verify current facts first; do not reuse prior test results across a changed `HEAD`.

## 1. Session Boot & `D(Session)` Preflight

- Upload/read `docs/logs/CONTEXT_BOOT.md`, `docs/simemp.md`, `docs/boc.md` (Point 1 only); `CONTEXT_BOOT.md` `<= 40` lines, UTF-8 clean, no BOM.
- First agent task of a new chat is read-only `D(Session)`: `git rev-parse HEAD`, `git rev-parse origin/main`, `git status -s`, `git diff HEAD --stat`, `docs/logs/{qnir,qnlang}/index.md`, latest receipts, active spec/source slice, `sha-256`.
- Record `HEAD`, `origin/main`, clean state, digests, and last verified test counts before any edit. Refresh `CONTEXT_BOOT.md` only from verified commit/test receipts; no self-hash amend loops.
- SIMEMP §1 / Dependencies Determinism: `H(S_t | D(S_t)) = 0`; no implicit/unmeasured dependency, hidden mutation, or unverified boundary crossing; `ImplicitDeps = 0`.

## 2. BOC + SIMEMP Task Gating & `D(Task)` Preflight

- BOC two-stage (`docs/boc.md` §2.3 temporal/receipt validity; §5.1 Tier-1 evidence; `docs/simemp.md` §1): preserve receipts, reassess applicability after `HEAD`/lineage changes; `UNRESOLVED` is not PASS.
- **Tier-1 gate first**: `I_Id` (`D(Session)`/`D(Task)`, `I_Met`), `I_Met`, `I_Sec`, F19 scope, `ImplicitDeps = 0`, evidence `PASS`/`FAIL`/`UNRESOLVED` (`PASS` only with evidence).
- **Tier-2 second**: `LexKey(c)` / SIMEMP ranking using `ΔW_worst`, `M_coupling`, `P_gap`; unknown `P_gap` stays `UNRESOLVED`, never zero; INCONCLUSIVE/tied -> closest to SIMEMP Tier-1 / Dependencies Determinism.
- Run read-only `D(Task)` preflight whenever any fact is `UNRESOLVED`, before implementation; re-run if `HEAD` or inputs change.
- **Historical-receipt lineage lookup (mandatory, `docs/boc.md` §2.2–§2.3)**: before designing or editing any task, `D(Task)` MUST search `docs/logs/{qnir,qnlang}/index.md` for all past receipts matching the target subsystem/topic and read those receipts completely, surfacing (1) prior blocked/reverted attempts, (2) documented sibling defects/follow-ups — fix related scope leaks together when F19/BOC permits — and (3) recurring operational traps (e.g. Stage-1 CRLF/LF pins, `trip_ceiling = 1`, `B_hat` slack). This prevents multi-task loops over the same context.

## 3. OpenCode Agent Rules

- **Step-0 Pre-Read before editing**: read every concerned file completely, including specs, source, tests, fixtures, receipts, `CONTEXT_BOOT.md`, and current `git diff HEAD --stat`. Fresh/switched agents get the explicit scope and current `HEAD`.
- **Explicit scope**: list allowed edit/create files; forbid everything else. No unrequested optional variants; no `src/` edit when a docs-only task is stated. Preserve unrelated user work; never delete git-tracked files.
- **Tests**: targeted `CARGO_INCREMENTAL=0 cargo test --offline -q --test <name>` during work; `git diff --check`. Run the full gate once at final gate only, as shards (§4.1), with no single command above `300s`; frozen QnIR `src/qnir`/`src/qnir-py` read-only unless explicitly scoped.
- **Hard 2-Try STOP Gate**: after two failed targeted attempts, capture exact error/QnIR trace/fatal line, revert all changes cleanly (`git checkout -- ...` / delete new file), restore line endings of files you touched, verify `git diff HEAD --stat` empty, and STOP. No trial-and-error thrashing.
- **Wait for All Processes**: wait for every shell/build/test/background process to finish completely; capture real exit codes; do not mask `cargo` exit codes. Abort on timeout and report `UNDECIDABLE (TIMEOUT)` with elapsed seconds.
- **Honest Reporting**: report `SUCCESS`, `FAILURE`, `UNDECIDABLE`, intermediate bugs, fix actions, commands, elapsed time, test counts, and what was/wasn't verified. A check counts only if it could fail.

## 4. Calibrated Consumer-Host Timeouts (`MEASURED`, `CARGO_INCREMENTAL=0`, `cargo test --offline -q`, hard abort)

**Hard `300s` ceiling (T206).** No single command in this runbook - test binary, full gate, ad-hoc probe, loop, build, or script - may exceed `300s` (`5` minutes) wall. This supersedes the historical `900s` market SLO ceiling and the former `540s` full-suite row. A scope that cannot finish inside `300s` is **split** (§4.1), never re-capped. An exceedance is `UNDECIDABLE (TIMEOUT)`, never a reason to raise a limit.

| scope | limit |
|---|---:|
| any ad-hoc probe, script, or per-case loop | `120s` |
| `src/qnir` | `90s` |
| `src/qnlangc` `--test stage1_lexer` | `90s` |
| `src/qnlangc` `--test split` | `90s` |
| `src/qnlangc` `--test stage1_parser` | `180s` |
| `src/qnlangc` `--test stage1_emit` | `180s` |
| `src/qnlangc` `--test stage2_pipeline_seed` | `240s` |
| `src/qnlangc` `--test stage2_dynemit` | `240s` |
| `src/qnlangc` full gate, `1x` final, run as shards (§4.1) | `300s` per shard |

T206 recalibration (after the `300s` ceiling landed): `stage2_pipeline_seed` raised `150s -> 240s` because the targeted run measured `163.05s` (confirming gate run `170.33s`) for `10` tests (2 new fail-closed tests, both artifacts per case); `stage2_dynemit` stays at `240s` and measured `170.25s` (confirming gate run `174.11s`) for `17` tests. Both remain under the ceiling; neither row may be raised past `300s`. T206 full gate, executed as four shards (§4.1) at `HEAD 48d4663` + T206 working tree: `A` (`stage1_lexer`+`split`+`stage1_parser`+`stage1_emit`) `33` tests `134.45s`; `B` (the other `26` binaries) `196` tests `30.04s`; `C1` (`stage2_pipeline_seed`) `10` tests `170.33s`; `C2` (`stage2_dynemit`) `17` tests `174.11s`; all `EXIT=0`, `256` tests total, `509s` summed (a sum, not one command).

_(Superseded history, T97-T195: none of the limits in this paragraph are in force; the current caps are the table above and §4.1.)_ Full-suite timeout calibration (T97): raised from `540s` to `600s` after the T96 read-only full `src/qnlangc` run measured `523.7s` at `5768fd7` (`98/98`; only `16.3s` of margin); the T92 calibration had raised `480s` to `540s` after T91's read-only full `src/qnlangc` run measured `470.6s` — only `9.4s` of margin under the old `480s` hard abort on the consumer host. T130 recalibration: `stage1_emit` raised `330s -> 540s` after T129's full run measured `449.02s` for that binary alone (T128 targeted measured `329.34s` with 5 variants; T127 `235.49s` with 4), and the full suite raised `600s -> 750s` after T129 measured `658.36s` wall (`121/121`). Earlier full runs: T88b `391.1s`, T89 `376.1s`, T90 `368.2s`, T87 `383.4s`. T146 recalibration: `stage1_parser` raised `180s -> 270s` after T145 measured `186.74s` for that binary (185.89s test time on the confirming run), `stage1_emit` raised `540s -> 630s` after T145 measured `498.33s` (14 variants incl. 3 new `+` fixtures), and the full suite raised `750s -> 900s` after T145 measured `747.84s` wall (`153/153`; only `2.2s` of margin under the old `750s` hard abort). T157 recalibration: `stage1_emit` raised `630s -> 840s` after T155 measured `697.16s` for that binary (15 variants incl. 4 genuine-`OP_ADD` drivers; exceeded the 630s cap under load, completed EXIT=0), and the full suite raised `900s -> 1050s` after T155 measured `816.75s` wall (`158/158`); T147 had earlier measured the pre-T155 baseline at `657.73s` full (`stage1_lexer` `14.06s`, `stage1_parser` `92.77s` after the release-`qnir` switch). T159 recalibration: `stage2_pipeline_seed` calibrated at `600s` (T158 targeted measured `435.4s` wall / `432.53s` test time for 5 tests incl. 4 Python-parity pipeline drivers; single-case `pipeline_add34` alone measured `262.48s`, dominated by one ~250 s Python driver eval), and the full suite raised `1050s -> 1500s` after T158 measured `1186.46s` wall (`163/163`, EXIT=0; exceeded the 1050s cap by 136s). T163 calibration: `stage2_dynemit` calibrated at `600s` (T162 targeted measured `62.42s` wall / `60.50s` test time for 3 tests; the 600s row reserves headroom for added `-Q(42)`/`Q(0)+Q(0)`/`Q(0)+Q(4)` and pipeline-wiring cases audited in the T163 preflight — measured full suite at T162 was `1285.11s`, only ~215s under the 1500s cap). T167 tightening (post-T166 lossless store-encoding memoization in both QnIR artifacts cut Python driver evals ~15x and Rust ~2.5x): `stage1_parser` lowered `270s -> 180s` (T160 targeted pre-T166 worst measured `83.77s`; post-T166 margin >2x), `stage1_emit` lowered `840s -> 180s` (T165-seal in-suite measured `93.97s`), `stage2_pipeline_seed` lowered `600s -> 150s` (measured `69.04s`), `stage2_dynemit` lowered `600s -> 120s` (measured `51.05s` targeted / `51.27s` in-suite; T169 raised `120s -> 180s` for added OP_MUL cases, targeted measured `109.23s` at 11 tests pre-MUL), and the full suite lowered `1500s -> 450s` (measured `256.81s` wall at `173/173`, EXIT=0). **900s market SLO ceiling (T167): no §4 cap may be raised past `900s` (15-minute outer ceiling); if a future measurement approaches it, optimize the interpreter/tests or tier the gate (fast default vs exhaustive) instead of bumping caps.** T193 recalibration: `stage2_dynemit` raised `180s -> 240s` after T193 targeted measured `169.17s` test time for 16 tests (2 new fail-closed cases; pre-authorized ceiling, full suite measured `418.4s` at `210/210` under the retained `450s` cap). T195 recalibration: full suite measured `425.37s` wall at `230/230` (218 prior + 12 new structured-control tests; host variance vs the T194 `450.6s` measurement), row raised `450s -> 540s` for headroom (well below the 900s SLO ceiling). Re-calibrate at a later HEAD if the host changes; an exceedance of the calibrated limit is still `UNDECIDABLE (TIMEOUT)`. **T206 supersession:** the `900s` SLO ceiling and the `540s` full-suite row are withdrawn; every row is bounded by the `300s` hard ceiling above and the full gate is executed as shards (§4.1), so the T205 measurement of `455.2s` for one monolithic `src/qnlangc` run is no longer a valid single-command gate. The calibration paragraph is preserved as history (Axiom 13); it must not be cited as current permission.

All commands here should otherwise finish well under `30s`; hard cap `90s` unless a scope above says otherwise, and never above `300s` under any circumstance.

### 4.1 Five-Minute Shard Protocol (T206)

The full gate is a **set** of bounded commands, each independently capped at `300s`; the union is not a single command, and no shard may be re-capped upward.

1. Shard by test binary: `--test stage1_lexer`, `--test split`, `--test stage1_parser`, `--test stage1_emit`, `--test stage2_pipeline_seed`, `--test stage2_dynemit`, then the remaining binaries in one shard (split that shard again, by binary, if it exceeds `300s`).
2. Record each shard's own wall time, exit code, and test count. Seal and receipt tables list shards; never synthesize a single "full suite" number from them without saying it is a sum.
3. A shard over `300s` is `UNDECIDABLE (TIMEOUT)`: narrow it (by binary, then by `#[ignore]`-gated exhaustive cases), report the split, and re-run. Never raise the cap.
4. Ad-hoc probes obey the same ceiling: bound each script at `120s`, one program per invocation where possible, and flush partial output so a timeout still yields evidence. A probe that needs a 16-minute budget is a defective probe, not a slow host.

### 4.2 Making a Path Fit Inside `300s` (SIMEMP / BOC-conforming order)

Apply the levers in order and stop at the first that fits. Each of the first four leaves the declared workload domain, `U` accounting, and `B_hat` untouched, so the shard still measures the same object.

1. **Bound the domain.** Reduce the fixture/probe domain to the smallest set that still discriminates (`singleton`/finite workload domain, BOC §8.3 `MEASURED` bound); drop duplicated parity drivers before touching any assertion.
2. **Batch instead of respawn.** One persistent runner per parity concern; per-`U` costs stay `MEASURED` (SIMEMP §4.4), but process spawn and duplicate compilation leave the critical path.
3. **Reuse released artifacts.** `--release` QnIR, `[profile.test.package.*] opt-level`, `CARGO_INCREMENTAL=0` build reuse, and memoized lossless store decoding (T166 precedent) instead of recomputation.
4. **Shard, do not stretch.** Split the gate per §4.1; a split gate is the sanctioned answer to a slow path.
5. **Optimize the interpreter or test body.** Only after 1-4, and only inside an explicit F19 scope; any change to `U` accounting, a `B_hat` cap, or the `--budget` a case declares is spec-affecting and needs its own receipt.

Forbidden as a way to fit: raising a §4 cap, lowering the `--budget` a case declares so it passes, deleting or `#[ignore]`-ing a failing assertion without a recorded residual, and reporting `MEASURED` numbers taken at a different `HEAD` or host class.

## 5. Line Endings, `CONTEXT_BOOT.md`, GitHub MCP Sync

- `git diff --check` `EXIT=0`; LF-clean new/edited text; no BOM; leave untouched autocrlf stat-cache files alone; do not re-normalize untouched files.
- Stage-1 `.qnl` line endings: autocrlf checkouts leave `src/qnlangc-stage1/{lexer,parser}.qnl` **CRLF** on disk while their `sha256_file` pins are **LF-normalized** digests, so pin asserts fail before any logic runs. Disk-only LF normalization (content diff empty under autocrlf, `git diff --quiet` EXIT=0) restores pin agreement while testing; restore the CRLF checkout form afterwards (`git checkout -- <file>`), and never re-pin from CRLF bytes.
- `CONTEXT_BOOT.md` `<= 40` lines, UTF-8 clean, no self-hash amend loops.
- Push text via MCP `tools.github.push_files`; binary CBOR fixtures as `.cbor.b64` text, never raw binary.
- `git fetch origin`; verify `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty (raw diff may show CRLF/LF only); `git reset --hard origin/main`; confirm `HEAD == origin/main`, `git diff HEAD --stat` empty.

## 6. Post-Self-Containment / Pre-Beta Scaling Gate

Trigger this gate once `qnlangc` becomes self-contained (the Stage-1 `lexer -> parser -> emit` seed drives its own build/emit path) or when the suite is scaled toward Beta. The §4 timeouts still apply; these controls keep duplicate build/test work and thermal load from turning a valid run into `UNDECIDABLE (TIMEOUT)`:

1. **Consolidate integration binaries.** Replace scattered `tests/*.rs` binaries that repeat the same helpers with one shared harness module per concern, cutting duplicate compilation and linking before every targeted gate.
2. **Batch parity runs.** Batch Rust/Python `--eval-cbor` parity over a persistent runner/corpus instead of spawning `qnir` + `python` per test case; record the one runner's exit code and the full parity result set.
3. **Release + opt-level for heavy simulations.** Use `--release` QnIR and optimized `[profile.test.package.*] opt-level` for Stage-1/bootstrap workloads, with explicit `--test-threads` caps for thermal stability; keep the calibrated hard abort and report elapsed seconds.
4. **Split fast and exhaustive gates.** Run fast affected-module gates during iteration; reserve the exhaustive self-hosted bootstrap suite for seal/release milestones. Both still obey §3's Hard 2-Try STOP Gate and honest full reporting, and both obey the `300s` per-command ceiling through the shard protocol (§4.1).
