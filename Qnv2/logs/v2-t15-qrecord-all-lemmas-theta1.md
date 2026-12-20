# V2-T15 ? Qrecord v2b for All Lemmas + ?? (Redo Verification Tests)

| Field | Value |
|---|---|
| Task | `V2-T15` |
| Status | Sealed |
| Baseline | `9fc61cb1a7548c78cf230115d226e6d8057c8132` (`HEAD == origin/main`) |
| Scope | Docs/receipts only; add generic Qrecord v2b candidate text receipts for `L??L?` and `??`, verify all lemma/?? Qrecord receipts (including existing L6 bespoke) by decoding/re-running receipt invariant tests against sealed JSON, extend spec, sync logs/boot/README/docs |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == 9fc61cb1a7548c78cf230115d226e6d8057c8132`, clean tree (`git status -s` empty) before this task.
- Frozen Qnv1 baseline: `qnv1-archive` annotated tag object `496b57d958387369c0814b4c3205f173909f41ac`; target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` (unchanged).
- Qnv1 parity files frozen/untouched (`src/qnir/tests/t259_dcc_profile_parity.rs`, `src/qnlangc/tests/dcc_profile.rs`).
- Upstream sealed JSON receipts consumed (read-only): `Qnv2/receipts/m4-l1-rep-closure.json` ? `m9-l6-frame-bounds.json`, `m10-theta1-composition.json`; existing `Qnv2/receipts/m9-l6-frame-bounds.qrecord` and `Qnv2/Qrecord_v2b_SPEC.md`.
- Downstream: candidate Qrecord text receipts for `L??L?, ??` (generic mode) + verified L6 bespoke; no sealed JSON receipt modified; no status promotion beyond existing verified receipts.

## Step-0 lemma/theorem assertion

- Read `Qnv2/LEMMAS_DES0_1.md` directly at baseline. Exact IDs/statements asserted unchanged for this task:
  - `L?` Rep-closure / well-formed decode / no-overflow ? `RECEIPT_VERIFIED (M4-L1)`.
  - `L?` `DIV_EUC` totality & non-interference ? `RECEIPT_VERIFIED (M5-L2)`.
  - `L?` MOVE/HOLD latency-cost coherence ? `RECEIPT_VERIFIED (M6-L3)`.
  - `L?` Work/Span step accounting & deterministic replay ? `RECEIPT_VERIFIED (M7-L4)`.
  - `L?` QCC taint non-interference gate ? `RECEIPT_VERIFIED (M8-L5)`.
  - `L?` Frame Bounds & Zero-Uninit Safety ? `RECEIPT_VERIFIED (M9-L6)`.
  - `??` Structural Halting, `S_crit <= tau <= U`, Frame & Taint Safety ? `RECEIPT_VERIFIED (M10-THETA1; CONDITIONAL des0-ref-0; COVERED_DOMAIN finite composition)`; depends on `L1, L2, L3, L4, L5, L6`; claim unchanged.
- No lemma statement changed. `BOC_Card` remains `TENTATIVE / UNFIXED`.

## Changed artifacts

- Created `Qnv2/receipts/m4-l1-rep-closure.qrecord` (3911 B, generic v2b).
- Created `Qnv2/receipts/m5-l2-div-euc.qrecord` (6441 B, generic v2b).
- Created `Qnv2/receipts/m6-l3-move-hold.qrecord` (4788 B, generic v2b).
- Created `Qnv2/receipts/m7-l4-work-span.qrecord` (5826 B, generic v2b).
- Created `Qnv2/receipts/m8-l5-qcc-taint.qrecord` (4823 B, generic v2b).
- Created `Qnv2/receipts/m10-theta1-composition.qrecord` (13624 B, generic v2b).
- Edited `Qnv2/Qrecord_v2b_SPEC.md` ? extended candidate spec with generic lossless canonical-JSON envelope mode for `L??L?, ??` (bespoke L6 mode retained).
- Created `Qnv2/logs/v2-t15-qrecord-all-lemmas-theta1.md` ? this task log.
- Edited `Qnv2/logs/index.md` ? appended V2-T15 row and Qrecord lineage.
- Edited `Qnv2/logs/CONTEXT_BOOT.md` ? refreshed baseline/status/next.
- Edited `Qnv2/README.md` ? added Qrecord coverage/hashes.
- Edited `docs/v2/des0_1.md` ? added Qrecord coverage summary.

No sealed JSON receipt, charter, profile, or Qnv1 file was modified.

## Qrecord generic mode (candidate)

- Format: `#qrecord: v2b-generic` envelope carrying the canonical JSON body verbatim as one UTF-8 line, with source/schema/byte/hash binding and payload `#h_pub` (`sha3-384` over payload bytes before final line). UTF-8, LF, no BOM, no trailing newline.
- Lossless by construction: decode extracts the body line and verifies `canon(obj) == body_bytes == sealed JSON bytes` and source `sha3-384`/`sha-256`.
- Not a compression format: generic files are larger than JSON (header+hash overhead). The L6 bespoke qrecord remains the compact example (1767 B vs 5545 B JSON).

## Redo-all-tests verification (from Qrecord)

Isolated probe (Python 3 stdlib, read-only against `C:\cdqn`, temp dir deleted after run) performed for each target:

1. Read `.qrecord` from repo and corresponding sealed JSON.
2. Verify qrecord framing (`v2b-generic`, no BOM/CR/trailing newline, payload `#h_pub` matches SHA3-384 of payload) / for L6 bespoke verify payload+full-file hashes match V2-T13.
3. Decode qrecord body to object and assert byte-exact equality to sealed canonical JSON bytes (`canon(decoded) == decoded_bytes == sealed_json_bytes`), and hash equality (`sha3-384`/`sha-256`).
4. Re-run receipt invariant tests on decoded object: `all_pass == true`; no nonzero `failures` fields anywhere; replay hash-equality/`hashes_identical` checks where present; schema-specific totals/status checks.

Results: **7/7 receipts verified, 100 checks, 0 failures**.

| Receipt | Qrecord | Mode | Qrecord bytes | JSON bytes | Qrecord sha3-384 | Checks |
|---|---:|---|---:|---:|---|---:|
| L1 `m4-l1-rep-closure` | `m4-l1-rep-closure.qrecord` | generic | 3911 | 3456 | `sha3-384:42ab5d839b47244eb20e752b07584e138eaa90e660a3e4bffdf07fb57bf212e04a065b2de992d0a08cf983513ba9caaf` | 12 |
| L2 `m5-l2-div-euc` | `m5-l2-div-euc.qrecord` | generic | 6441 | 5990 | `sha3-384:01d7b00c6d3f6819f8dfe4caa9436ee2bd5e2bc947e3c3994d70500348931a052d9253797ecb2cd5be0199f5b047d27e` | 12 |
| L3 `m6-l3-move-hold` | `m6-l3-move-hold.qrecord` | generic | 4788 | 4335 | `sha3-384:77fdaa04f8686b0ab54a20a5f95b1f678a7d4dd6dcab9b014f01c28751c4fdf9ba3179ec05f249f5d0bf2d06fb4023dd` | 12 |
| L4 `m7-l4-work-span` | `m7-l4-work-span.qrecord` | generic | 5826 | 5373 | `sha3-384:8c20cfd10dfcc34be01e0663d0e1df40c98ba83edaf2901d1b05912d0d43d55d3662b4711b89c35f4aaca388fdf0a8ed` | 12 |
| L5 `m8-l5-qcc-taint` | `m8-l5-qcc-taint.qrecord` | generic | 4823 | 4370 | `sha3-384:93ef28fdd01723e8586208fce70d510736c2a885792f995da97ed4a7f51dbbbf1011f79eee612267b88d785f770ec493` | 12 |
| L6 `m9-l6-frame-bounds` | `m9-l6-frame-bounds.qrecord` | bespoke v2b-L6 | 1767 | 5545 | `sha3-384:09e681c1075a654c0982e29d5a08d60f74c581f051f0d8f12ad7bacae9c09b149e7fb29ce3b2844c468d79466fc8a75d` | 21 |
| ?? `m10-theta1-composition` | `m10-theta1-composition.qrecord` | generic | 13624 | 13158 | `sha3-384:4139f7669e6030ee157d355fb62d6c1d52f9e412f91b005fc7692ffe11842c48efcca55eea854b5959a8a5f1617efc45` | 19 |

Schema-specific redone checks (all passed): L1 `exhaustive_totals.pass==2508, fail==0`; L2 `totals.cases==3874, failures==0`; L3 `cases==1451, failures==0`; L4 `cases==7386, failures==0`; L5 `cases==131398, failures==0`; L6 `cases==228, failures==0` + V2-T13 payload/full-file hashes; ?? `status==RECEIPT_VERIFIED`, `conditional==true`, `covered_domain==true`, `cases==8977`, `checks==154189`, `failures==0`, `depends_on==[L1..L6]`.

## Hashes

Sealed JSON receipts remain byte-identical (re-verified; not modified). Qrecord file hashes are listed in the table above. L6 bespoke payload `#h_pub` remains `sha3-384:9c110d6df67f7fba0c6b86856b666a3fe7cfa95487e7f4b337aee5d8c02ca9f42c364defb1a529272b9ec35a8ea8b01c`.

## Verification

- `git diff --check` EXIT=0 (pre-stage and staged).
- Qrecord files: UTF-8, LF, no BOM, no trailing newline (all 7).
- Generic qrecords decode to exact sealed canonical JSON bytes; bespoke L6 qrecord hash-bound to V2-T13 values.
- `Qnv2/logs/CONTEXT_BOOT.md` <= 40 lines.
- No sealed JSON receipts changed; no Qnv1 files changed; `qnv1-archive` target unchanged.
