# V2-T06 — Canonical LEMMAS_DES0_1, M4-L1 Receipt, Logs, and Docs

| Field | Value |
|---|---|
| Task | `V2-T06` |
| Status | Sealed |
| Baseline | `099bfdd1ea5cab3a4407c6ef4967d13ff84be1d4` (`HEAD == origin/main`) |
| Scope | Docs/receipts only; add canonical lemma source, persist M4-L1 receipt, update logs/index/README/docs |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == 099bfdd1ea5cab3a4407c6ef4967d13ff84be1d4`, clean tree.
- Frozen Qnv1 baseline: `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` (unchanged).
- Qnv1 parity files frozen/untouched (`src/qnir/tests/t259_dcc_profile_parity.rs`, `src/qnlangc/tests/dcc_profile.rs`).
- Upstream: `Qnv2/CHARTER_DES0_1.md`, `Qnv2/QIR2_SPEC.md`, M1/M2/M3 receipts.
- Downstream: `Qnv2/LEMMAS_DES0_1.md` + M4-L1 receipt -> future `L2..L6` lemma probes -> `Θ₁`.
- DCC gate: profile `des0-ref-0` (`uncalibrated`, `alg_tag=1:sha3-384`); Qnv1 parity untouched.

## Changed artifacts (6 allowlisted files)

- Created `Qnv2/LEMMAS_DES0_1.md` — canonical lemma/theorem/corollary source (`L1..L6`, `Θ₁..Θ₃`, `K₁`) with locked observation-only diagnostic channels and mandatory Step-0 read rule.
- Created `Qnv2/receipts/m4-l1-rep-closure.json` — canonical M4-L1 receipt (3456 bytes, no trailing newline).
- Created `Qnv2/logs/v2-t06-lemmas-and-m4-l1.md` — this task log.
- Edited `Qnv2/logs/index.md` — normalized V2-T05 row to sealed commit `099bfdd`; appended V2-T06 row and M4-L1 lineage line.
- Edited `Qnv2/README.md` — linked `LEMMAS_DES0_1.md` + M4-L1 receipt; recorded mandatory rule that lemma probes read `LEMMAS_DES0_1.md` directly.
- Edited `docs/v2/des0_1.md` — added brief L₁–L₆ ladder, M4-L1 verified status, and `H_pub` digests.

No other files touched.

## M4-L1 result (isolated probe; persisted)

- Lemma: `L₁` (`Rep(s,w)` Exactness & Zero-Overflow Closure) — **RECEIPT_VERIFIED (M4-L1)**.
- Probe: pure Python 3 stdlib (exact `int`, zero float), isolated `$env:TEMP\cdqn_des0_l1\`, deleted after run; no `C:\cdqn` writes during probe.
- Exhaustive `COVERED_DOMAIN` (`w∈{1,2,4}`, all `(a,b)∈Rep(s,w)^2 × {ADD,SUB,MUL} × {Unsigned,Signed}`): **1656 cases, 921 OK, 735 overflow, 0 failures**.
- Boundary matrix (`w∈{8,16,32,64}`, base values + explicit overflow probes): **824 cases, 0 failures**.
- Invalid-input rejects (`a=hi+1` / `b=lo-1`): **28 cases, 0 failures**.
- Observation-only diagnostics isolated: channels `metrics,error,opt_in_trace,causal_event` (logical `epoch=0`; no wall clock in `H_pub`); `TRACE_OFF == TRACE_ON` canonical bytes/hash identical.

## Canonical receipt hashes (verified)

- `Qnv2/receipts/m4-l1-rep-closure.json`: 3456 bytes, no trailing newline, no BOM.
- `H_pub(sha3-384) = sha3-384:064bb003972c65496d7a2539d20ff14f5b6a101b415b163ec96b4b3de4d005a504bfeac7d7300d2966485f8174fcc318`
- `H_pub(sha-256) = sha-256:103f09ed58919af8d97693b0f6f587d5246373803a40d40ac0ad168af14b1c52`
- `python -m json.tool` EXIT=0.

## Verification

- `python -m json.tool` EXIT=0: `Qnv2/receipts/m4-l1-rep-closure.json`.
- Receipt byte/hash verification recorded above.
- `git diff --check` EXIT=0 (pre-stage and staged).
- `git status -s -uall` shows only the 6 allowlisted files before commit.
- Post-push: `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `HEAD == origin/main`; `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` unchanged; `git status -s` empty.
