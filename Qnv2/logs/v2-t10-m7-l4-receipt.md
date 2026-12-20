# V2-T10 — M7-L4 Receipt, L₄ Promotion, and Sync

| Field | Value |
|---|---|
| Task | `V2-T10` |
| Status | Sealed |
| Baseline | `40a0f7c95b4490d6bd09220e8d325675b4f18b37` (`HEAD == origin/main`) |
| Scope | Docs/receipts only; persist M7-L4 receipt, promote `L₄`, sync logs/boot/README/docs |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == 40a0f7c95b4490d6bd09220e8d325675b4f18b37`, clean tree.
- Frozen Qnv1 baseline: `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` (unchanged).
- Qnv1 parity files frozen/untouched (`src/qnir/tests/t259_dcc_profile_parity.rs`, `src/qnlangc/tests/dcc_profile.rs`).
- Upstream: `Qnv2/LEMMAS_DES0_1.md` (`L₄` statement), `Qnv2/CHARTER_DES0_1.md`, `Qnv2/QIR2_SPEC.md`, M4-L1/M5-L2/M6-L3 receipts, `Qnv2/profiles/des0-ref-0*.json`.
- Downstream: M7-L4 receipt + `L₄` promotion -> future `M8-L5` / `L₅,L₆` probes -> `Θ₁`.
- DCC gate: profile `des0-ref-0` (`uncalibrated`, `U_max`/`s_rem`/`seal_reserve` profile-bounded, `d(t,t,hold)=0`, `alg_tag=1:sha3-384`); checked fields `U_max/s_rem/seal_reserve/W_gate/taint/epoch/valid_until_epoch/breaker/d(t,t,hold)=0/alg_tag` recorded at profile level; Qnv1 parity untouched.

## Changed artifacts (7 allowlisted files)

- Created `Qnv2/receipts/m7-l4-work-span.json` — canonical M7-L4 receipt (5373 bytes, no trailing newline).
- Created `Qnv2/logs/v2-t10-m7-l4-receipt.md` — this task log.
- Edited `Qnv2/LEMMAS_DES0_1.md` — promoted `L₄` to `RECEIPT_VERIFIED (M7-L4)` with covered-domain summary and `H_pub` digests.
- Edited `Qnv2/logs/index.md` — normalized V2-T09 row to sealed `40a0f7c`; appended V2-T10 row and M7-L4 lineage line.
- Edited `Qnv2/logs/CONTEXT_BOOT.md` — refreshed baseline/status/next (`L₁,L₂,L₃,L₄` verified; next `M8-L5` / `L₅`).
- Edited `Qnv2/README.md` — linked M7-L4 receipt, added hash/status.
- Edited `docs/v2/des0_1.md` — updated lemma ladder and added M7-L4 summary/hashes.

No other files touched.

## M7-L4 result (isolated probe; persisted)

- Lemma: `L₄` (`Step-Level Work–Span & Strict Budget Decrement`) — **RECEIPT_VERIFIED (M7-L4)**.
- Probe: pure Python 3 stdlib (exact `int`, zero float), isolated `$env:TEMP\cdqn_des0_l4\`, deleted after run; no `C:\cdqn` writes during probe.
- Single-op across all 23 modeled QIR2 ops: 23 checks (19 runtime, 4 static/hold/terminal), 0 failures.
- Exhaustive `JOIN(q₁ ∥ q₂)` domain `0 <= S <= τ <= U <= 6`: 84 triples -> 7056/7056 pairs, 0 counterexamples.
- Multi-step DAGs & bounded `BR/JMP` loops: 250 traces / 25 diamond fork-join cases, 0 failures.
- Exact boundary exhaustion: 57/57 cases (fail-closed `E_BUDGET_EXHAUSTED`, state/seal_reserve unchanged; exact-boundary OK).
- Total: 7386/7386 checks, 0 failures. Observation-only diagnostics isolated; `TRACE_OFF == TRACE_ON` canonical bytes/hash identical.
- Probe-table notes (recorded honestly): local probe list assigned sequential opcodes `0..22` splitting `MOVE_HOLD=22` whereas `QIR2_SPEC.md` keeps `JOIN=17` / `ASSERT_CONTRACT=22`; isolated `SEND`/`RECV` used `67000` wire move without `W_gate=20` added. Neither affects the verified `ΔS<=Δτ<=Δu` invariant.

## Canonical receipt hashes (verified)

- `Qnv2/receipts/m7-l4-work-span.json`: 5373 bytes, no trailing newline, no BOM.
- `H_pub(sha3-384) = sha3-384:2baa41a0877c5eb101b33faf0a1d0ed5e955afdeec998091631b4d8b8759f22088280d4ec061ccb9740abe05f201f311`
- `H_pub(sha-256) = sha-256:75649cdf147772835fcbf7fd91dd49dbc2f1b5377d82abcd1e79e445cec97b92`
- `python -m json.tool` EXIT=0.

## Verification

- `python -m json.tool` EXIT=0: `Qnv2/receipts/m7-l4-work-span.json`.
- Receipt byte/hash verification recorded above.
- `Qnv2/logs/CONTEXT_BOOT.md` line count <= 40.
- `git diff --check` EXIT=0 (pre-stage and staged).
- `git status -s -uall` shows only the 7 allowlisted files before commit.
- Post-push: `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `HEAD == origin/main`; `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` unchanged; `git status -s` empty.
