# V2-T13 — L₆ Qrecord v2b Receipt, Candidate Grammar, and Token-Efficiency Check

| Field | Value |
|---|---|
| Task | `V2-T13` |
| Status | Sealed |
| Baseline | `99dbf0a6843da3593f598a0ce9be0e722cc5ec1c` (`HEAD == origin/main`) |
| Scope | Docs/receipts only; add candidate Qrecord v2b grammar/contract and L₆ Qrecord text receipt, record lossless/token checks, sync logs/boot/README/docs |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == 99dbf0a6843da3593f598a0ce9be0e722cc5ec1c`, clean tree.
- Frozen Qnv1 baseline: `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` (unchanged).
- Qnv1 parity files frozen/untouched (`src/qnir/tests/t259_dcc_profile_parity.rs`, `src/qnlangc/tests/dcc_profile.rs`).
- Upstream: `Qnv2/LEMMAS_DES0_1.md` (`L₆` statement), `Qnv2/CHARTER_DES0_1.md`, `Qnv2/QIR2_SPEC.md`, sealed `Qnv2/receipts/m9-l6-frame-bounds.json`, `Qnv2/profiles/des0-ref-0*.json`.
- Downstream: candidate Qrecord v2b grammar/contract + L₆ text receipt -> future multi-receipt/amortized token check and `M10-THETA1` (`Θ₁`); no change to sealed JSON or `L₆` status.
- DCC gate: profile `des0-ref-0` (`uncalibrated`, `frame_cap_enforced`, `taint_strict`, `zero_uninit`, `alg_tag=1:sha3-384`); checked fields `U_max/s_rem/seal_reserve/W_gate/taint/epoch/valid_until_epoch/breaker/d(t,t,hold)=0/alg_tag` recorded at profile level; Qnv1 parity untouched.

## Step-0 lemma assertion

- Read `Qnv2/LEMMAS_DES0_1.md` line 110 directly. Exact committed ID: `L₆ — Frame Bounds & Zero-Uninit Safety`; status `RECEIPT_VERIFIED (M9-L6)`.
- Exact committed statement: `frame/register/const-pool accesses are bounds-checked against declared caps; uninitialized or out-of-range access is fail-closed (reject/trap), never undefined read.`
- The sealed M9-L6 JSON field `lemma_statement_verbatim_from_LEMMAS_DES0_1_md` stores `Statement (to verify): ` before that committed statement. Qrecord v2b preserves the sealed JSON field byte-for-byte for lossless parity and records the prefix; no sealed artifact or lemma statement is changed.

## Changed artifacts (7 allowlisted files)

- Created `Qnv2/Qrecord_v2b_SPEC.md` — candidate canonical Qrecord v2b text grammar and scoped `des0.1/m9-l6` contract (5803 bytes UTF-8, LF, no BOM).
- Created `Qnv2/receipts/m9-l6-frame-bounds.qrecord` — alternative L₆ canonical text receipt (1767 bytes UTF-8, LF, no BOM, no trailing newline; 24 lines).
- Created `Qnv2/logs/v2-t13-l6-qrecord-receipt.md` — this task log.
- Edited `Qnv2/logs/index.md` — appended V2-T13 row and Qrecord lineage line.
- Edited `Qnv2/logs/CONTEXT_BOOT.md` — refreshed baseline/status/next, `<= 40` lines.
- Edited `Qnv2/README.md` — linked candidate Qrecord spec/receipt and recorded token/contract results.
- Edited `docs/v2/des0_1.md` — added candidate Qrecord v2b check summary and hashes.

No other files touched; sealed JSON receipts, charters, profiles, and Qnv1 files untouched.

## Qrecord v2b result (isolated probe; persisted)

- Probe: pure Python 3 stdlib (exact integers, zero float), isolated `$env:TEMP\cdqn_des0_qrecord4\`, read-only for `C:\cdqn`, deleted after run.
- Formatting only: fixed row order/tags, positional fields, compact enum/predicate/remedy codes resolved through the scoped contract table; **no compression algorithm and no external compression tool**.
- Encoding input: sealed `Qnv2/receipts/m9-l6-frame-bounds.json` (5545 bytes, 147 leaves); canonical JSON re-encode matches raw bytes exactly.
- Qrecord output: 1767 bytes (24 lines; payload 1653 bytes / 23 lines), 68.13% smaller than JSON.
- Lossless decode: object exact, 147/147 leaves exact, canonical minified JSON re-encode byte-identical to 5545-byte sealed input.
- Determinism: two independent encode/decode runs byte-identical; probe verification output identical.
- Token proxies (JSON -> Qrecord): lexical `1757 -> 532` (-69.72%); words `645 -> 339` (-47.44%); char-subword `(chars+3)//4` `1387 -> 442` (-68.13%); whitespace split `226 -> 260` (+15.04%, not used as an efficiency claim).
- Contract/spec overhead (honest check): scoped contract JSON `2432 B`; receipt+contract `4199 B` (-24.27% vs JSON); spec (grammar + contract) `5803 B`; spec+receipt `7570 B` (+36.52% vs JSON). Thus v2b is efficient per receipt with a reused contract/grammar, but a single isolated first-read with the full candidate spec is not smaller than JSON.
- L₆ frame semantics re-check on the 1767 Qrecord bytes: exact round-trip, 223 chunks (`220x64-bit + 1x32-bit + 1x16-bit + 1x8-bit`), 223/223 zero reads, zero-uninitialized checks passed, `H=0`, live bytes 0, both OOB probes `E_FRAME_OOB`, `FRAME_OK=True`.

## Hashes (verified)

Qrecord payload commitment and full-file hashes:

```text
Qnv2/receipts/m9-l6-frame-bounds.qrecord = 1767 bytes, no trailing newline, no BOM
#h_pub payload sha3-384 = sha3-384:9c110d6df67f7fba0c6b86856b666a3fe7cfa95487e7f4b337aee5d8c02ca9f42c364defb1a529272b9ec35a8ea8b01c
full-file sha3-384 = sha3-384:09e681c1075a654c0982e29d5a08d60f74c581f051f0d8f12ad7bacae9c09b149e7fb29ce3b2844c468d79466fc8a75d
full-file sha-256 = sha-256:56a8e7c67b927d408965a366654f99f4ea7f408ca54a7b5d6ec9c311934ea830
```

Candidate grammar/spec file:

```text
Qnv2/Qrecord_v2b_SPEC.md = 5803 bytes, LF, no BOM, trailing newline
full-file sha3-384 = sha3-384:f47db6efd5844df1bcc6e19add16209283cb062070452bdb81a6f4eda47ef7f0cfabf39d4f05cc21f2fa5e2ba67115f2
```

Sealed M9-L6 JSON unchanged:

```text
Qnv2/receipts/m9-l6-frame-bounds.json = 5545 bytes, no trailing newline, no BOM
H_pub sha3-384 = sha3-384:7b98dbbd5d383dfbf47e6bef583102b9289e20f5e2cf582262093555d893b5efdf5ef0e535648b7231fa568c12344fb2
H_pub sha-256 = sha-256:fd30e00f1a0206761538af4cd897689cca21a4b30350f5429e876332951c7e93
```

## Verification

- Qrecord byte checks: UTF-8, LF only, no BOM, no trailing newline; payload commit verified; decode object/leaves/canonical bytes exact.
- Spec checks: JSON contract block parses; using only the scoped contract, re-encode matches persisted Qrecord bytes, decode is object/leaf/raw-exact, and payload/commit tampering is rejected; UTF-8, LF only, no BOM.
- Frame probe: `FRAME_OK=True`, `BYTES=1767`, `CHUNKS=223`, `ZERO_READS=223`, `ZERO_BAD=0`, `UNINIT=0`, `H=0`, `LIVE=0`, `VM_CHECKS=1342`, `OOB=['E_FRAME_OOB', 'E_FRAME_OOB']`.
- Sealed JSON unchanged: `python -m json.tool` EXIT=0; hashes re-verified above.
- `Qnv2/logs/CONTEXT_BOOT.md` line count <= 40.
- `git diff --check` EXIT=0 (pre-stage and staged); `git status -s -uall` shows only the 7 allowlisted files before commit.
- Post-push: `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `HEAD == origin/main`; `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` unchanged; `git status -s` empty.
