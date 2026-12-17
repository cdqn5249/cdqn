# CONTEXT_BOOT

Truth-source-first. Verify git rev-parse HEAD, git status -s, recompute sha-256, re-read source & logs before claiming. Receipt log per task. F19.

## Current
Verified code baseline daf20edddcdee9e3744cfbc2d05635b798c37a47 = T259b sealed (main == origin/main pre-T260; QnLang DCC spec/code consistency). Seals: T256 e6341ab, T257 4de0dbf, T258 3162400, T259a e027342, T259b daf20ed. src/qnir **129/129 pass** incl. T259 profile-table parity. src/qnlangc **337/337 executed, 0 ignored, 0 dropped, full §4.1 gate sequential at T258** (A1 4/5.3s A2 9/1.9s A3 6/35.7s A4 15/74.9s B 260/36.5s C1a 1/165.0s C1b 4/85.9s C1c 2/106.6s C1d 3/144.4s C1e 2/127.1s C1f 2/85.6s C1g 1/85.3s C2a 7/74.7s C2b 6/74.5s C2c 15/81.8s; C1a WARN>150s<300s). T260 (docs-only) seals DCC+dependency workflow gate + legacy Stage-1/Stage-2 oracle freeze + Stage-2 v2 contract.
- QnIR: docs/logs/qnir/index.md - latest 	259-dcc-profile-parity sealed.
- QnLang: docs/logs/qnlang/index.md - latest 	260-stage2-v2-contract-and-legacy-freeze (this seal); T259b/T258 sealed.
- Legacy oracle (frozen): src/qnlangc-stage1/* (8 seeds) + 5 stage1/2 tests + 14 stage1_* fixtures. No new features/bit-hacks.
- Stage-2 v2 next: src/qnlangc-stage2/ clean seeds, dcc_loop_1+qir-enc-5, scalar Q(array)<u64,cap(N)> OP_CALL ABI, dynamic key-6/key-9 builder, <=3 nested SCC loops, shards <=150s.

## Next (BOC)
- Implement Stage-2 v2 in narrow slices (docs/code receipts per slice): v2 lexer/token arrays -> parser/AST arrays -> CBOR/key-9 builder. Keep legacy oracle green.
- Keep QnIR/QnLang [PENDING]. F19: no new slugs/glossary tags except agreed portal tags.

## Gates
- Full §4.1: A1..A4,B,C1a..C1g,C2a..C2c (sequential, each <=300s; target <=150s). C1a single-test WARN. Lane split: A1-A4/C1/C2 Legacy Bootstrap Oracle; B/qnir/future v2 Active Core.
- Stage-2 v2 shards (future): <=150s target, <=300s hard cap.
- If shard >300s under contention: UNDECIDABLE (CONTENTION), rerun alone.
- git diff --check EXIT=0. No tracked report artifacts.

## Entrypoints
1. README.md, docs/index.md, docs/logs/CONTEXT_BOOT.md
2. docs/qnir.md, src/qnir/src/*.rs, src/qnir-py/qnir_ref.py
3. docs/qnlang.md, src/qnlangc/src/main.rs, src/qnlangc/src/lower.rs, src/qnlangc/src/gates.rs
4. docs/logs/qnir/index.md, docs/logs/qnlang/index.md, docs/logs/OPENCODE_RUNBOOK.md, docs/portal/tooling.md
5. docs/dcc_profile.md, docs/qnir_calls.md, docs/boc-u-guided-discovery-roadmap.md

## Red Lines
- No QnIR/QnLang promotion to [RC]/[FROZEN].
- No new glossary slugs or {% include term.html %} tags outside agreed scope.
- No canon/digest mutation unless explicitly requested.
- No test count drop; no ignored tests.
