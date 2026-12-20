# Qnv2 Task Ledger

This ledger tracks `Qnv2` work by task. Each task owns one immutable log receipt under `Qnv2/logs/` and one row in the chronological table below.

## Mandatory logging rule

Every future `Qnv2` task MUST write a task log under `Qnv2/logs/` and update this index **before sealing** (commit/push). A task log records its baseline `HEAD`, scope/allowlist, created or edited artifacts, receipt hashes and test counts, verification results, and unresolved items. Sealed logs and receipts are not rewritten under Axiom 13; corrections or follow-ups are new versioned artifacts.

Logs are documentation only. They add no source code, build files, runtime binaries, glossary slugs, or `{% include term.html %}` tags, and they do not modify sealed charters, profiles, or receipts.

## Chronological index

| Task | Commit | Scope | Status | Receipt / Artifact |
|---|---|---|---|---|
| `V2-T01` | `c4e675c814eb3030b5f6b3e2d7e2060a1906e556` | Scaffold `des0` v0.1 charter, `des0-ref-0` baseline profile, M0 receipt, community receipt guide, and `docs/v2/` portal | Sealed | [`v2-t01-des0-scaffold.md`](v2-t01-des0-scaffold.md) |
| `V2-T02` | `861af62c2141847f34fc980d49665a4e164c9c3c` | Persist `des0.1` (`des0-math-1`) charter, M1 canonical receipt, M1 empirical addendum, `Qcc`/`alg_tag` split, and `docs/v2/des0_1.md` | Sealed | [`v2-t02-des0-1-and-m1.md`](v2-t02-des0-1-and-m1.md) |
| `V2-T03` | `7f632d899f52839de77a5e26416769bf70b7df74` | Create `Qnv2/logs/` ledger and backfill `V2-T01`/`V2-T02` logs; establish mandatory per-task log rule | Sealed | [`v2-t03-logs-ledger.md`](v2-t03-logs-ledger.md) |
| `V2-T04` | `d3bf1f2cd52dc0c171d4d1fa2a3463be2e5c847b` | Persist M2 canonical receipt, M2 profile addendum, and task log/index/docs links (docs/receipts only) | Sealed | [`v2-t04-m2-receipt.md`](v2-t04-m2-receipt.md) |
| `V2-T05` | `099bfdd1ea5cab3a4407c6ef4967d13ff84be1d4` | Lock QIR2 v1 spec, persist M3 native ELF64 receipt, update logs and root v2 pointers | Sealed | [`v2-t05-m3-qir2-elf64.md`](v2-t05-m3-qir2-elf64.md) |
| `V2-T06` | `02747f43c09e7a6f9f4a70cdb8e25d4d7b03f5ba` | Add canonical `LEMMAS_DES0_1.md`, persist M4-L1 receipt, and update logs/docs | Sealed | [`v2-t06-lemmas-and-m4-l1.md`](v2-t06-lemmas-and-m4-l1.md) |
| `V2-T07` | `ee574a86e80f499430cdcd1f01c9c6c23f4a9b70` | Add dedicated Qnv2 `CONTEXT_BOOT.md` and `OPENCODE_RUNBOOK.md`; update index/README | Sealed | [`v2-t07-boot-and-runbook.md`](v2-t07-boot-and-runbook.md) |
| `V2-T08` | `4433ca19a2bc86a0dfe2399dc29f755c2ab6e765` | Persist M5-L2 receipt, promote `L₂` to `RECEIPT_VERIFIED`, and sync logs/boot/docs | Sealed | [`v2-t08-m5-l2-receipt.md`](v2-t08-m5-l2-receipt.md) |
| `V2-T09` | `40a0f7c95b4490d6bd09220e8d325675b4f18b37` | Persist M6-L3 receipt, promote `L₃` to `RECEIPT_VERIFIED`, and sync logs/boot/docs | Sealed | [`v2-t09-m6-l3-receipt.md`](v2-t09-m6-l3-receipt.md) |
| `V2-T10` | `d59451b286f56556270ff44c5445116804c21ff0` | Persist M7-L4 receipt, promote `L₄` to `RECEIPT_VERIFIED`, and sync logs/boot/docs | Sealed | [`v2-t10-m7-l4-receipt.md`](v2-t10-m7-l4-receipt.md) |
| `V2-T11` | Seal commit for this task (baseline `d59451b286f56556270ff44c5445116804c21ff0`) | Persist M8-L5 receipt, promote `L₅` to `RECEIPT_VERIFIED`, note tentative `BOC_Card`, and sync logs/boot/docs | Sealed by this commit | [`v2-t11-m8-l5-receipt.md`](v2-t11-m8-l5-receipt.md) |
| `V2-T12` | Seal commit for this task (baseline `f71701dee128476ed9613a860276246e6f4b9a63`) | Persist M9-L6 receipt, promote `L₆` to `RECEIPT_VERIFIED`, index `L₁–L₆` `BOC_Card` metadata, and sync logs/boot/docs | Sealed by this commit | [`v2-t12-m9-l6-receipt.md`](v2-t12-m9-l6-receipt.md) |
| `V2-T13` | Seal commit for this task (baseline `99dbf0a6843da3593f598a0ce9be0e722cc5ec1c`) | Add candidate Qrecord v2b grammar/contract and `L₆` text receipt, verify lossless/token checks, and sync logs/boot/docs | Sealed by this commit | [`v2-t13-l6-qrecord-receipt.md`](v2-t13-l6-qrecord-receipt.md) |
| `V2-T14` | Seal commit for this task (baseline `65ecd69673a945caabff117ea6989fd9b0cd7b4a`) | Persist M10-THETA1 `Θ₁` composition receipt, verify dependency receipts + `BOC_Card` compatibility meet, promote `Θ₁`, and sync logs/boot/README/docs | Sealed by this commit | [`v2-t14-theta1-composition.md`](v2-t14-theta1-composition.md) |
| `V2-T15` | Seal commit for this task (baseline `9fc61cb1a7548c78cf230115d226e6d8057c8132`) | Add generic Qrecord v2b candidate receipts for `L1-L5` and `Theta1`, redo verification tests from Qrecord against sealed JSON, extend spec, sync logs/boot/README/docs | Sealed by this commit | [`v2-t15-qrecord-all-lemmas-theta1.md`](v2-t15-qrecord-all-lemmas-theta1.md) |

## Lineage baseline

- Frozen Qnv1 baseline tag: `qnv1-archive` at commit `8230484d1660f67b7ce52e2b840a0a47cf294325`.
- `V2-T01` receipt: [`../receipts/m0-des0-math-0.json`](../receipts/m0-des0-math-0.json) — 1792 bytes, `sha-256:efc34e6ec67424daa24a4821dba3cf27154fc3c1b45a9ad929ce6c9a0d479b43`.
- `V2-T02` receipt: [`../receipts/m1-des0-1.json`](../receipts/m1-des0-1.json) — 2470 bytes, `sha-256:4389a98cc95016759dd97872e66f6f822d77b830887321c8ac049af9b78b5224`.
- `V2-T04` receipt: [`../receipts/m2-des0-1.json`](../receipts/m2-des0-1.json) — 23670 bytes, `sha3-384:50c791292a1aef8bc24afa817c4a5a58b653be78897f1b4f3819a0b4f7e7510e6e0f4646dfd567788cc145b96fd94812`, `sha-256:a03ea95e3d737c8ccf157533fb4badadadecc682b6f04e523aa00a197b7b7c5a`.
- `V2-T05` receipt: [`../receipts/m3-qir2-elf64.json`](../receipts/m3-qir2-elf64.json) — 3630 bytes, `sha3-384:cff0336195ed5cefbc98457ce20350023978e90dee4f3bb34d606cca955d1a651e80ca3d7a2153b9576cdf188e8fffd2`, `sha-256:0df49ed57a4e965c4fabc857ba62c176a492c03c8a8d4149ae3feec0643b3b77`.
- `V2-T06` receipt: [`../receipts/m4-l1-rep-closure.json`](../receipts/m4-l1-rep-closure.json) — 3456 bytes, `sha3-384:064bb003972c65496d7a2539d20ff14f5b6a101b415b163ec96b4b3de4d005a504bfeac7d7300d2966485f8174fcc318`, `sha-256:103f09ed58919af8d97693b0f6f587d5246373803a40d40ac0ad168af14b1c52`.
- `V2-T08` receipt: [`../receipts/m5-l2-div-euc.json`](../receipts/m5-l2-div-euc.json) — 5990 bytes, `sha3-384:4616ec3dcc3c87bd5f6da21f769afddf2b3c388f7d0a0c1068f24abd47a7a4eadad9a60693650cb7f2b05fadcfb21a7d`, `sha-256:c77aa5b93d174a1c5e80caf641f17444809a8c199e42fb6397e0039de5ca40bc`.
- `V2-T09` receipt: [`../receipts/m6-l3-move-hold.json`](../receipts/m6-l3-move-hold.json) — 4335 bytes, `sha3-384:0c84412b3fb2527ff82189fd79b4032c137adda19eb4895ca3f74a4e423bac9f187984ffa137e49fed6ad7c187ef8d5d`, `sha-256:44ea5d62ada630db067b0efc10fffaea1cfd2073a556e4e9de0bd7ed3776f5bc`.
- `V2-T10` receipt: [`../receipts/m7-l4-work-span.json`](../receipts/m7-l4-work-span.json) — 5373 bytes, `sha3-384:2baa41a0877c5eb101b33faf0a1d0ed5e955afdeec998091631b4d8b8759f22088280d4ec061ccb9740abe05f201f311`, `sha-256:75649cdf147772835fcbf7fd91dd49dbc2f1b5377d82abcd1e79e445cec97b92`.
- `V2-T11` receipt: [`../receipts/m8-l5-qcc-taint.json`](../receipts/m8-l5-qcc-taint.json) — 4370 bytes, `sha3-384:f5bdb1e776595b750ef67d4345abdd0f200f045349e0016ad37f8334f156ac62f4a8fe10ac9bdbb5250b9b31ca822b49`, `sha-256:36375381f4598473725022c2dfc47c8c42263b52da9cbb10cfa160bc3d7ebdc9`.
- `V2-T12` receipt: [`../receipts/m9-l6-frame-bounds.json`](../receipts/m9-l6-frame-bounds.json) — 5545 bytes, `sha3-384:7b98dbbd5d383dfbf47e6bef583102b9289e20f5e2cf582262093555d893b5efdf5ef0e535648b7231fa568c12344fb2`, `sha-256:fd30e00f1a0206761538af4cd897689cca21a4b30350f5429e876332951c7e93`.
- `V2-T13` candidate Qrecord receipt: [`../receipts/m9-l6-frame-bounds.qrecord`](../receipts/m9-l6-frame-bounds.qrecord) — 1767 bytes, payload `#h_pub` `sha3-384:9c110d6df67f7fba0c6b86856b666a3fe7cfa95487e7f4b337aee5d8c02ca9f42c364defb1a529272b9ec35a8ea8b01c`, full-file `sha3-384:09e681c1075a654c0982e29d5a08d60f74c581f051f0d8f12ad7bacae9c09b149e7fb29ce3b2844c468d79466fc8a75d`, `sha-256:56a8e7c67b927d408965a366654f99f4ea7f408ca54a7b5d6ec9c311934ea830`; grammar `../Qrecord_v2b_SPEC.md`.
- `V2-T14` receipt: [`../receipts/m10-theta1-composition.json`](../receipts/m10-theta1-composition.json) — 13158 bytes, `sha3-384:dcb60806e259136aab920583f322088e2cde28418a942a5274ac5ef5f4cd18798bfea848fcb1507f03d16d9d915aad04`, `sha-256:3b76235da13b39cf025ee468f6c6b3e2d088703ebd7d8df7a1266067559bfdde`; schema `des0.1/m10-theta1-receipt-v1` (`Θ₁` conditional composition `COVERED_DOMAIN`, 8977 cases / 154189 checks, 0 failures).
- `V2-T15` Qrecord receipts (generic v2b, lossless decode verified against sealed JSON; 100 checks, 0 failures): [`../receipts/m4-l1-rep-closure.qrecord`](../receipts/m4-l1-rep-closure.qrecord) (3911 B), [`../receipts/m5-l2-div-euc.qrecord`](../receipts/m5-l2-div-euc.qrecord) (6441 B), [`../receipts/m6-l3-move-hold.qrecord`](../receipts/m6-l3-move-hold.qrecord) (4788 B), [`../receipts/m7-l4-work-span.qrecord`](../receipts/m7-l4-work-span.qrecord) (5826 B), [`../receipts/m8-l5-qcc-taint.qrecord`](../receipts/m8-l5-qcc-taint.qrecord) (4823 B), [`../receipts/m10-theta1-composition.qrecord`](../receipts/m10-theta1-composition.qrecord) (13624 B); L6 bespoke remains [`../receipts/m9-l6-frame-bounds.qrecord`](../receipts/m9-l6-frame-bounds.qrecord) (1767 B).
