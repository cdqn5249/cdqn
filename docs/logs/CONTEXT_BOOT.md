# CONTEXT_BOOT

Truth-source-first. Verify `git rev-parse HEAD`, `git status -s`, recompute `sha-256`, re-read source & logs before claiming. Receipt log per task. F19.

## Current
Verified pre-T261 code baseline `ce57f95d9a55be1d31c51acc41c57f7dd55c5ff6` = T260 sealed (`main == origin/main` before T261). Seals: T256 e6341ab, T257 4de0dbf, T258 3162400, T259a e027342, T259b daf20ed, T260 ce57f95. T261 (Stage-2 v2 Slice 1 clean lexer seed + parity tests) is sealed on top of this baseline; see `docs/logs/qnlang/t261-stage2-v2-lexer.md` and git history.
- Added `src/qnlangc-stage2/lexer.qnl` (LF sha256 `22f3465f04869782340e3b269e00541be955cc3542e5b054dc37bd358952b1c3`) and `src/qnlangc/tests/stage2_v2_lexer.rs` (LF sha256 `8913faa15378ddf7c29cc3e1abbd5753e4ea4ec4052b804e90a20ce0c8c3ffa5`); 5 tests over `dcc_loop_1` + `qir-enc-5`, scalar `Q(array)<u64, cap(8)>` across `OP_CALL`/`OP_RET`, fail-closed header 0, Rust==Python parity.
- `src/qnir` **129/129 pass** (27 test binaries, 0 ignored).
- `src/qnlangc` **345/345 executed, 0 ignored, 0 dropped, full §4.1 gate sequential at T261** (A1 4/9.31s A2 9/4.11s A3 6/63.11s A4 15/78.26s B 268/55.17s incl. stage2_v2_lexer 5 C1a 1/170.11s WARN C1b 4/86.96s C1c 2/107.19s C1d 3/143.21s C1e 2/121.17s C1f 2/86.83s C1g 1/85.81s C2a 7/79.00s C2b 6/78.91s C2c 15/80.53s; C1a WARN>150s<300s).
- Count basis: T258 337 + T259b 3 `dcc_profile` tests = 340 at `ce57f95`; + T261 5 = **345** (not 342; no tests skipped; all 47 test binaries covered, `stage2_v2_lexer` inside B).
- QnIR: `docs/logs/qnir/index.md` - latest `t259-dcc-profile-parity`.
- QnLang: `docs/logs/qnlang/index.md` - latest `t261-stage2-v2-lexer` (this seal); T260/T259b/T258 sealed.
- Legacy oracle (frozen): `src/qnlangc-stage1/*` (8 seeds) + 5 stage1/2 tests + 14 `stage1_*` fixtures. No new features/bit-hacks.
- Stage-2 v2: clean seeds under `src/qnlangc-stage2/`, `dcc_loop_1` + `qir-enc-5`, scalar `Q(array)<u64,cap(N)>` `OP_CALL` ABI, dynamic key-6/key-9 builder, <=3 nested SCC loops, shards <=150s.

## Next (BOC)
- Stage-2 v2 Slice 2: v2 parser / AST arrays consuming lexer token arrays; keep legacy oracle green.
- Keep QnIR/QnLang [PENDING]. F19: no new slugs/glossary tags except agreed portal tags.

## Gates
- Full §4.1: A1..A4, B, C1a..C1g, C2a..C2c (sequential, each <=300s; target <=150s). C1a single-test WARN.
- Lane split: A1-A4/C1/C2 Legacy Bootstrap Oracle; B/qnir/future v2 Active Core.
- Stage-2 v2 shards (future): <=150s target, <=300s hard cap.
- If shard >300s under contention: UNDECIDABLE (CONTENTION), rerun alone.
- `git diff --check` EXIT=0. No tracked report artifacts.

## Entrypoints
1. README.md, docs/index.md, docs/logs/CONTEXT_BOOT.md
2. docs/qnir.md, src/qnir/src/*.rs, src/qnir-py/qnir_ref.py
3. docs/qnlang.md, src/qnlangc/src/main.rs, src/qnlangc/src/lower.rs, src/qnlangc/src/gates.rs
4. docs/logs/qnir/index.md, docs/logs/qnlang/index.md, docs/logs/OPENCODE_RUNBOOK.md, docs/portal/tooling.md
5. docs/dcc_profile.md, docs/qnir_calls.md, docs/boc-u-guided-discovery-roadmap.md

## Red Lines
- No QnIR/QnLang promotion to [RC]/[FROZEN].
- No new glossary slugs or term-include tags outside agreed scope.
- No canon/digest mutation unless explicitly requested.
- No test count drop; no ignored tests.
