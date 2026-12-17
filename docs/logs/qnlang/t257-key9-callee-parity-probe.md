---
layout: page
title: QnLang T257 Phase 2b.1 minimal 1-callee envelope parity probe
description: Harness-only probe constructing a minimal valid 1-callee key-9 CBOR envelope via qnlangc, proving Rust/Python QnIR parity and recording exact byte breakdown for Phase 2b.2 dynemit framing
nav_exclude: true
---

# T257 — Phase 2b.1 minimal 1-callee envelope parity probe

- Date: 2026-12-17.
- Baseline: `e6341abc1950c26e1c1175eed4a9600f516711bf` (`main == origin/main`, clean; T256 sealed).
- Scope (F19 strict, probe-only): `src/qnlangc/tests/t257_key9_callee_probe.rs` (new), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc-stage1/*` (zero seed diffs), `src/qnlangc/src/*`, `src/qnir*`, `docs/qnir*`, canonical/candidate specs/index/README, glossary, runbook. No code/seed/spec edits.

## 1) Probe envelope (minimal 1-callee)

Source (lowered via existing `qnlangc` compiler, not hand-crafted bytes):

```qnl
Q(dcc) d; Q(kappa) dyadic; Q(domain) Qm; Q(mode) L0;
Q(type) TT : u64; Q(anchor) zz : Q(0) : TT;
Q(pattern) id(x : u64) -> u64 ![may_emit(receipt)] { -> x }
id(Q(42)) -> out : u64;
emit receipt;
```

Shape (matches T256 §1): callee 0, 1 scalar arg, 1 scalar ret, 1 block (block 0, argc 1, OP_RET arg0), non-empty arg_bnds/ret_bnds/blocks bytes. Entry calls callee 0 (`OP_CALL callee=0, argc=1, const 42`), binds result, halts. Key 9 = array(1) containing `[UInt(0), Bytes(arg_bnds), Bytes(ret_bnds), Bytes(callee_blocks)]`.

## 2) Measured byte breakdown (from test decode)

| Field | Bytes |
|---|---:|
| Total envelope | 527 |
| Key-6 block bytes payload (entry) | 288 |
| Key-6 CBOR bytes item total (head+payload) | 291 |
| callee arg_bnds bytes payload | 32 |
| callee ret_bnds bytes payload | 32 |
| callee blocks bytes payload | 88 |
| key-9 value encoded (array(1)/record(4)) | 161 |
| key-8 + key-9 tail (`08 80` + `09` + value) | 164 |

Budget check: **527 B <= 640 B** (dynemit cap(80) frame buffer) — margin 113 B.

## 3) Dual-binary parity (targeted gate)

Command (Shard B, fast): `cargo test --offline -q --test t257_key9_callee_probe -- --nocapture` (run in `src/qnlangc`).

Result: **1 passed, 0 failed** (0.17s).

Assertions passed:
1. Both `qnir.exe` (release) and `python qnir_ref.py` terminal status **SUCCESS**; identical output scalar **42**.
2. Exact trace-line agreement: **6 trace lines**, Rust == Python identical (`trace_lines` exact).
3. Envelope length **527 B <= 640 B** (cap(80) frame fit confirmed).
4. Structural decode confirms key-9 has 1 callee record `[id=0, arg_bnds(32B), ret_bnds(32B), blocks(88B)]`.

## 4) Phase 2b.2 readiness (decision)

- T256 GO criteria satisfied for probe: minimal 1-callee scalar arg/ret envelope accepted by both QnIR artifacts with exact parity; bytes fully measured/specified; envelope fits cap(80) (527/640).
- Phase 2b.2 (dynemit fixed-template framing) is **GO for a bounded design/implementation task** with constraints: keep seeds unchanged for existing fixtures (no behavior drift), treat 527B as the reference minimum shape, budget for CBOR head-width shifts when key-6/key-9 sizes change, repin dynemit LF digest + B_hat caps, and add one focused Stage-2 call-emission test.
- Phase 2b.3 (parser/pipeline real plumbing) remains **HOLD** until 2b.2 proves fixed-template framing + cap/B_hat safety.

## Hygiene

- `git diff --name-only -- src/qnlangc-stage1` empty (zero seed diffs).
- `git diff --check` EXIT=0. No spec/index.html/README/glossary/runbook/src-qnir edits.
- No full gate run (targeted Shard-B probe only).
- Stop uncommitted for review.