# V2-T04 — M2 Canonical Receipt, M2 Profile Addendum, and Task Log

| Field | Value |
|---|---|
| Task | `V2-T04` |
| Status | Sealed |
| Baseline | `7f632d899f52839de77a5e26416769bf70b7df74` (`HEAD == origin/main`) |
| Scope | Docs/receipts only; persist M2 canonical receipt + M2 profile addendum + task log/index/readme/docs links |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == 7f632d899f52839de77a5e26416769bf70b7df74`, clean tree (`git status -s` empty).
- Frozen Qnv1 baseline: `qnv1-archive` tag target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` (unchanged).
- Qnv1 parity files frozen/untouched: `src/qnir/tests/t259_dcc_profile_parity.rs`, `src/qnlangc/tests/dcc_profile.rs`.
- Upstream lineage: `Qnv2/CHARTER_DES0_1.md`, `Qnv2/receipts/m0-des0-math-0.json`, `Qnv2/receipts/m1-des0-1.json`, `Qnv2/profiles/des0-ref-0-m1-addendum.json`.
- DCC gate (receipt-declared): profile `des0-ref-0` (`uncalibrated`); checked `U_max`, `s_rem`, `seal_reserve`, `W_gate`, `taint`, `epoch`, `valid_until_epoch`, `breaker`, `d(t,t,hold)=0`, `alg_tag`.

## Changed artifacts (6 allowlisted files)

- Created `Qnv2/receipts/m2-des0-1.json` — canonical M2 receipt payload (exact 23670 UTF-8 bytes, no trailing newline).
- Created `Qnv2/profiles/des0-ref-0-m2-addendum.json` — M2 static per-alg hash/op-cost reconciliation and residual notes.
- Created `Qnv2/logs/v2-t04-m2-receipt.md` — this task log.
- Edited `Qnv2/logs/index.md` — appended V2-T04 row.
- Edited `Qnv2/README.md` — linked M2 receipt/addendum and recorded M1 `S=158 -> S=3` closure.
- Edited `docs/v2/des0_1.md` — added concise M2 summary and `H_pub` digests.

No other files touched. No `src/**`, no `docs/*.md` / `docs/_config.yml` / `docs/logs/**`, no `README.md`, no `LICENSE.md`, no `.gitattributes`/`.gitignore`, no `qnv1-archive` tag, no build/source/runtime files in `Qnv2/`.

## M2 result (from isolated probe; persisted verbatim)

- M1 residual closure: `PASS1_ACCUM_MOVE` M1 `S=158` -> M2 `S=3` (`U=160,tau=160,S=3`).
- Core cases: **15/15 pass** (10 PASS + 5 typed fail-closed/gateway/budget cases including replay case).
- `Θ₁`: invariant `S_crit <= tau <= U` holds on all passing states; budget exhaustion is fail-closed and preserves `seal_reserve=800`.
- `Θ₂`: **482 checks, 0 counterexamples** (`0_COUNTEREXAMPLES`).
  - Cold (`K=1`, all `U_f>=0`): bypass `Uf` < hash `Uf+H+L` (63 checks).
  - Reuse sweep (`K in {1,2,4,8,16}`, `U_f in {1,6,30,158,1000,10000}` + K=2 boundary checks): 369 checks, 0 counterexamples; exact `Θ₂(2)` handle tie `U_f=2*L`, hash tie `U_f=H+2*L`, admission `U_f>2*L`.
  - Batching (`UDP=67000`, `NVM_SYNC=2400000`, `N in {1,2,4,8,16}`): exact gain `(N-1)*F/N` (10 checks).
  - Codec: wins iff `U_enc+U_dec < DeltaU_move`, tie at equality (40 checks).
- Replay: two from-scratch runs produced byte-identical canonical payload and identical both hashes.

## Canonical receipt hashes (verified)

- `Qnv2/receipts/m2-des0-1.json`: 23670 bytes, no trailing newline.
- `H_pub(sha3-384) = sha3-384:50c791292a1aef8bc24afa817c4a5a58b653be78897f1b4f3819a0b4f7e7510e6e0f4646dfd567788cc145b96fd94812`
- `H_pub(sha-256) = sha-256:a03ea95e3d737c8ccf157533fb4badadadecc682b6f04e523aa00a197b7b7c5a`
- `python -m json.tool` EXIT=0 for receipt and addendum.

## Discrepancies / residuals

- Hash-cost discrepancy recorded (not reconciled): repo profile `hash_64b=989`; M1 addendum medians `sha3-384=584, blake3=105, sha-256=857` (ns, 64 B); M2 task-supplied static costs `sha3-384=779, blake3=140, sha-256=1143`. Repo profile missing `bit/cmp/br/jmp/alloc` op costs supplied as `1`.
- Move-matrix residual: asymmetric `read/write/sync` matrix pending `M3`; cold NVMe read `UNRESOLVED`; `T_vram: UNDECIDABLE`.
- `PASS7 RECV ack=0` vs standalone `RECV`: receipt models RECV as zero-charge ack of an already-charged SEND (`op_id` idempotency path); standalone RECV semantics/cost remain a residual note.
- No Qnv2 source/build/runtime code added; no glossary slugs / `{% include term.html %}` tags added.

## Verification

- `python -m json.tool` EXIT=0: `Qnv2/receipts/m2-des0-1.json`, `Qnv2/profiles/des0-ref-0-m2-addendum.json`.
- Receipt byte/hash verification: length `23670`, SHA3-384/SHA-256 match expected values.
- `git diff --check` EXIT=0 (pre-stage and staged).
- `git status -s -uall` shows only the 6 allowlisted files before commit.
- Post-push: `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `HEAD == origin/main`; `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` unchanged; `git status -s` empty.
