# CONTEXT_BOOT

Truth-source-first. Verify `git rev-parse HEAD`, `git status -s`, recompute `sha-256`, re-read source & logs before claiming. Receipt log per task. F19.

## Current
- Verified pre-T262 baseline `786b669dba0818ce63f7af2389a5609eddc81563` = T261 sealed (`main == origin/main` before T262). T262 sealed on top; see `docs/logs/qnlang/t262-fmax-liveness-parity.md` and git history.
- T262 gateway fixes: Rust `qnir/src/main.rs` `intent_has_emit`/`eval_cbor` and Python `qnir_ref.py` fail closed (`REJECTION_BY_GATEWAY`) on malformed callee records/streams, use parsed `dec_bound_sigs` argc (64-byte `rtag=2` container sig = 1 arg), and remove silent defaults (`unwrap_or*`/`cb=[]`/`//32`/exception-swallow).
- T262 lowering fix: `qnlangc/src/lower.rs` records `(word_start, word_len)` spans at `push()`, recomputes CFG uses/succ/fallback from finalized patched `words` in `peak_live`, and replaces the unresolved pending-target `debug_assert` with hard fail-closed `E_LOWERING_AMBIGUOUS` (`run_inner -> Result`).
- Tests added: 5 gateway parity tests (inline deterministic CBOR fixtures) + 3 lower parity/rejection tests (Python hard-asserted, zero skips).
- `src/qnir` **134/134 pass** (28 test binaries, 0 failed, 0 ignored); baseline 129/129 + 5.
- `src/qnlangc` **348/348 executed, 0 failed, 0 ignored, 0 dropped, full §4.1 gate sequential at T262** (A1 4/5.49s A2 9/1.99s A3 6/34.33s A4 15/73.71s B 271/48.79s incl. `t262_lower_fmax_parity` 3 + `stage2_v2_lexer` 5 C1a 1/161.35s WARN C1b 4/81.95s C1c 2/101.04s C1d 3/137.76s C1e 2/111.86s C1f 2/83.28s C1g 1/81.56s C2a 7/83.79s C2b 6/75.06s C2c 15/84.89s; only C1a WARN>150s<300s).
- Count basis: T261 345/345 + T262 3 = 348 across 48 binaries; qnir 129/129 + 5 = 134 across 28 binaries; all 47 prior qnlangc binaries covered.
- QnIR: `docs/logs/qnir/index.md` latest `t262-fmax-liveness-parity` (cross-ref); QnLang: `docs/logs/qnlang/t262-fmax-liveness-parity.md` (seal receipt).
- Qnv1 frozen at T262 as annotated tag `qnv1-archive`; no `Qnv2/` or `docs/v2/` files created in T262.
- Legacy oracle frozen: `src/qnlangc-stage1/*` (8 seeds) + 5 stage1/2 tests + 14 fixtures; no new features/bit-hacks.
- Stage-2 v2: `dcc_loop_1` + `qir-enc-5`, scalar `Q(array)<u64,cap(N)>` OP_CALL ABI, dynamic key-6/key-9 builder, <=3 nested SCC loops, shards <=150s target.

## Next (BOC)
- Scaffold `Qnv2/` + `docs/v2/` (`des0` v0.1) from T260 contract + des0-math-0 spike; keep legacy oracle green.
- Keep QnIR/QnLang `[PENDING]`; F19: no new glossary slugs or term-include tags outside agreed scope.

## Gates
- Full §4.1: A1..A4, B, C1a..C1g, C2a..C2c + qnir 28 binaries (sequential, each <=300s; target <=150s); C1a single-test WARN.
- Lane split: A1-A4/C1/C2 Legacy Bootstrap Oracle; B/qnir/future v2 Active Core; future Stage-2 v2 shards <=150s target, <=300s hard cap.
- If shard >300s under contention: UNDECIDABLE (CONTENTION), rerun alone; >300s alone: STOP/UNDECIDABLE (TIMEOUT).
- `git diff --check` EXIT=0 and staged `git diff --cached --check` EXIT=0. No tracked report artifacts.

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
