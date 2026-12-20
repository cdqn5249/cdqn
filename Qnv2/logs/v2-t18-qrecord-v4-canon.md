# V2-T18 ? Qrecord v4 Direct Positional Spec + Canonical .qrec4 Receipts (L1-L6 + Theta1)

| Field | Value |
|---|---|
| Task | `V2-T18` |
| Status | Sealed |
| Baseline | `8d352dfb77e5554bb728f4da018b3f59c00c5a4d` (`HEAD == origin/main`) |
| Scope | Lock Qrecord v4 spec and generate 7 direct positional `*.qrec4` receipts for `L1-L6,Theta1` (14 allowlisted files). No JSON/qrecord bytes changed. |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == 8d352dfb77e5554bb728f4da018b3f59c00c5a4d`, clean tree before this task.
- Frozen Qnv1 baseline unchanged: `qnv1-archive` annotated tag -> commit `8230484d1660f67b7ce52e2b840a0a47cf294325`.
- Qnv1 parity files frozen/untouched.
- DCC gate (recorded): governing profile `des0-ref-0` (`uncalibrated`, `alg_tag=1:sha3-384`); checked fields `U_max/s_rem/seal_reserve/W_gate/taint/epoch/valid_until_epoch/breaker/d(t,t,hold)=0/alg_tag` remain bound by sealed profile/receipts; no runtime/code/profile changes in this task.
- Step-0 read: `Qnv2/logs/CONTEXT_BOOT.md`, `Qnv2/logs/OPENCODE_RUNBOOK.md`, `Qnv2/logs/index.md`, `Qnv2/LEMMAS_DES0_1.md` (exact L1-L6,Theta1 IDs/statements asserted), `Qnv2/README.md`, `docs/v2/des0_1.md`, and sealed JSON receipts `m4..m10` (comparison oracles only; no JSON flattening).
- Upstream consumed (read-only): sealed JSON `m4..m10`, LEMMAS_DES0_1.md, v2-t17 audit.
- Downstream: V2-T18 locks `*.qrec4` active canon for `L1-L6,Theta1`; next BOC = `Theta3` finite simulation / `K1` bounded hybrid DAG (`HYPOTHESIS`) or QIR2-native L1.

## Qrecord v4 (direct positional)

- Spec: `Qnv2/Qrecord_v4_SPEC.md` (`l1-v1..theta1-v1`).
- Format: UTF-8, no BOM, LF, no trailing LF, no padding around `|`, fixed row order `Q4->[C]->D->domain rows->T->E*->Y->P`, `P`=sha3-384 over preceding bytes.
- Forbidden in payload: `{ } " %`, no `i:/s:/b:` type prefixes, no dotted-path JSON flattening, no duplicated prose (claim/lemma/remedy/diag rules remain in `Qnv2/LEMMAS_DES0_1.md` by schema reference).
- Axiom 13: new versioned `*.qrec4` filenames; no overwrite of committed `*.json` / `*.qrecord`.

## Verification (hard gates, all pass)

- Generator: pure Python 3 stdlib, direct positional emission, run in `$env:TEMP\cdqn_des0_v2t18\` (deleted after copy). No JSON flattening.
- `H=0` semantic equivalence vs sealed JSON oracles (counts/bounds/totals/card metrics/error codes/ops/pcs/expected/observed/replay hashes/all_pass): 7/7.
- Zero forbidden chars (`{ } " %`), no BOM/CR/trailing LF, valid `P|sha3-384`: 7/7.
- Deterministic replay (double-run byte-identical): 7/7.
- Fail-closed validator spot-check (unknown tag, wrong col count, out-of-order, trailing LF, padded whitespace, bad digest -> REJECTION_BY_GATEWAY): 6/6 per receipt, 42/42 total.
- Strict byte+token win (all 7 smaller than JSON on bytes and lex tokens): PASS.

## Gain table (JSON vs v3 vs v4)

| receipt | JSON B | v3 B | v4 B | dB vs JSON | dB vs v3 | JSON lex | v4 lex | dTok vs JSON | c4 JSON | c4 v4 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| m4 L1 | 3456 | 3610 | 1118 | -67.65% | -69.03% | 1327 | 406 | -69.40% | 864 | 280 |
| m5 L2 | 5990 | 6149 | 1596 | -73.36% | -74.04% | 2085 | 651 | -68.78% | 1498 | 399 |
| m6 L3 | 4335 | 4385 | 1630 | -62.40% | -62.83% | 1427 | 609 | -57.32% | 1084 | 408 |
| m7 L4 | 5373 | 5342 | 1354 | -74.80% | -74.65% | 1874 | 544 | -70.97% | 1344 | 339 |
| m8 L5 | 4370 | 4394 | 1316 | -69.89% | -70.05% | 1203 | 376 | -68.74% | 1093 | 329 |
| m9 L6 | 5545 | 5601 | 1936 | -65.09% | -65.43% | 1757 | 674 | -61.64% | 1387 | 484 |
| m10 Theta1 | 13158 | 13668 | 6926 | -47.36% | -49.33% | 3682 | 1679 | -54.40% | 3288 | 1732 |
| **TOTAL** | **42227** | **43149** | **15876** | **-62.40%** | **-63.21%** | **13355** | **4939** | **-63.02%** | **10558** | **3971** |

## Generated .qrec4 hashes (active canon)

| file | bytes | sha3-384 | sha-256 |
|---|---:|---|---|
| `m4-l1-rep-closure.qrec4` | 1118 | `sha3-384:386ba87df3e8a8f096924d7190ce3e3fd4d25b35e4eb1bb944b97544e386ed95cde7c96b4c62a43f1256d2374c8965f3` | `sha-256:22c73ab35ed8d9d43a372cee094e6ddfa23a81dc70470ce3464efd7318577660` |
| `m5-l2-div-euc.qrec4` | 1596 | `sha3-384:9cda51a32dab57c187e821f6794ed300ac29d2ffacb8885f6c07581aabc51cf6a43c54c5737f20f8961ad4ef45932d4b` | `sha-256:dc971496e721b8a556197189339ce40567ec7f1012988ad052615d6e84797ab9` |
| `m6-l3-move-hold.qrec4` | 1630 | `sha3-384:9fd2fbca6ae1e19add72bf0b9f2437162ffe38e1e7abef1a087cd936a963a2ea78444e173de902e2d08dc0cb20275813` | `sha-256:5d43ef70fd79d47f3b834b02e3fab9c9227faa8f217e27096bd6e2f875125a62` |
| `m7-l4-work-span.qrec4` | 1354 | `sha3-384:767a63f672015ae361174fe7e1e4e097821a427cd808cf6fabfea46b11013fe49f65c5235edc3614c0ddbd0bb330111c` | `sha-256:727816744c54be3f3929dbae9d2b0fa39660da4e4af0be007b445f388e5a067c` |
| `m8-l5-qcc-taint.qrec4` | 1316 | `sha3-384:12c4a6bc450eda717405ee040b80437fd82a35cc3d0d2585eb7728022d47201503703a6a569d0c9ff191e52ff6c37b70` | `sha-256:ce7052310aaa16f114a2c58c33086bbbb42188a3afeb839b00b5c13052fb356d` |
| `m9-l6-frame-bounds.qrec4` | 1936 | `sha3-384:9b29791658111133252d4f6010c2dae81e6318d5deba1746bf20f0be288f04deb487eb29239291fadc46d587127007b0` | `sha-256:4dfaebf3ba1860b3c8d83cc4362b88c928f4342d9e6a8f3d4c17f4dd35fbc15c` |
| `m10-theta1-composition.qrec4` | 6926 | `sha3-384:8542fda9f4f763c260961b1f8e977c72e7efb53ed64a138fbe344b3da66fb8218d0012cbc78afcdb7d84a5e98c927904` | `sha-256:a699a908d186aa32a96f0c141e75f0f97a8f90455804bcb1581b85b85194b891` |

## Notes

- Sealed JSON receipts (`m0..m10`) remain immutable authoritative archives; v3 `*.qrecord` remain immutable rejected-experiment bytes.
- L1 qrec4 aligns with M11c direct-positional result class (positional rows, no JSON flattening).
- No global completeness claim. BOC_Card remains `TENTATIVE / UNFIXED`.
