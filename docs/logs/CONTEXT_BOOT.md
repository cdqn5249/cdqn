# CONTEXT_BOOT

Truth-source-first. Verify git rev-parse HEAD, git status -s, recompute sha-256, re-read source & logs before claiming. Receipt log per task. F19.

## Current
Verified code baseline 3162400bd0112064f8d6ebc0a5d9810b2c641665 = T258 sealed (main == origin/main, clean; fixed-template 1-callee dynemit framing, 337/337 pass). Seals: T254 5b0b43f, T255 e89a994, T256 e6341ab, T257 4de0dbf, T258 3162400. src/qnir **129/129 pass** incl. T259 profile-table parity. src/qnlangc **337/337 executed, 0 ignored, 0 dropped, full §4.1 gate sequential at T258** (A1 4/5.3s A2 9/1.9s A3 6/35.7s A4 15/74.9s B 260/36.5s C1a 1/165.0s C1b 4/85.9s C1c 2/106.6s C1d 3/144.4s C1e 2/127.1s C1f 2/85.6s C1g 1/85.3s C2a 7/74.7s C2b 6/74.5s C2c 15/81.8s; C1a WARN>150s<300s). T259a (QnIR-only, DCC profile parity test) **stopped uncommitted for review**.
- QnIR: docs/logs/qnir/index.md - latest 	259-dcc-profile-parity (pending review); T252 eval-cbor/store-path optimization sealed (5ed5098).
- QnLang: docs/logs/qnlang/index.md - latest 	258-dynemit-callee1-fixed-frame sealed; T257/T256 sealed; T252 QnIR-only. dynemit LF digest 4b1ac7c9... (T258).
- Index: docs/index.md; no new glossary slugs/tags.
- Pipeline.qnl: cap(24) lex/parse stream+toks (nodes cap16/output cap56 unchanged); LF digest 15df1108... (T253).
- Dynemit.qnl: fixed-template 1-callee key-9 frame (rame_envelope_callee1_fixed, wl==36, 21 tail words 46..66, 532B qir-enc-5); NOT general callee compilation.

## Next (BOC)
- Seal T259a if review passes (QnIR-only profile parity test/docs). Then BOC next: Stage-2 Phase 2b.3a dynemit-only OP_CALL/callee builder (no lexer/parser/pipeline pin changes) per D(T259) recommendation; or lexer/parser readiness audit receipt.
- Keep QnIR/QnLang [PENDING]. F19: no new slugs/glossary tags except agreed portal tags.

## Gates
- Full §4.1: A1..A4,B,C1a..C1g,C2a..C2c (sequential, each <=300s; target <=150s). C1a single-test WARN. See OPENCODE_RUNBOOK.md.
- Stage-2 dynemit: C2a (7) / C2b (6) / C2c (15, includes callee1 fixed) sequential; <=150s.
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
