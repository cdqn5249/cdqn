# V2-T17 ? Forward Corrective Cleanup After V2-T13..V2-T16 Audit

| Field | Value |
|---|---|
| Task | `V2-T17` |
| Status | Sealed |
| Baseline | `031fcc6d7de73333567bcf4238fdbb5239e1b3c7` (`HEAD == origin/main`) |
| Scope | Docs/logs/metadata cleanup only (6 allowlisted files). No receipt bytes changed. |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == 031fcc6d7de73333567bcf4238fdbb5239e1b3c7`, clean tree before this task.
- Frozen Qnv1 baseline unchanged: `qnv1-archive` annotated tag `496b57d9...` -> commit `8230484d1660f67b7ce52e2b840a0a47cf294325`.
- Qnv1 parity files frozen/untouched.
- DCC gate (recorded): governing profile `des0-ref-0` (`uncalibrated`), checked fields `U_max/s_rem/seal_reserve/W_gate/taint/epoch/valid_until_epoch/breaker/d(t,t,hold)=0/alg_tag` remain bound by sealed profile/receipts; no runtime/code/profile changes in this task.
- Upstream consumed (read-only): `Qnv2/logs/CONTEXT_BOOT.md`, `Qnv2/logs/index.md`, `Qnv2/README.md`, `Qnv2/Qrecord_v3_SPEC.md`, `docs/v2/des0_1.md`, audit evidence for V2-T13..V2-T16.
- Downstream affected: documentation/index/boot/spec-status only; no lemma/receipt/runtime semantics changed.

## Audit findings addressed

- V2-T16 replaced `.qrecord` filenames in place (created by V2-T13/V2-T15), leaving stale hash/size references in index/README for current files. This is an Axiom-13/process defect (candidate bytes overwritten in place).
- Qrecord v3 was JSON-isomorphic and token-proxy lower but larger in bytes than canonical-minified JSON on 6/7 receipts; it is not an acceptable replacement format.
- V2-T14 `M10-THETA1` remained intact and sealed (no receipt byte change).

## Byte comparison (Qrecord v3 vs canonical-minified JSON)

| Receipt | JSON B | QRv3 B | Delta | JSON tok* | QRv3 tok* | Tok reduction |
|---|---:|---:|---:|---:|---:|---:|
| L1 m4 | 3456 | 3610 | +4.5% | 1327 | 847 | 36.17% |
| L2 m5 | 5990 | 6149 | +2.7% | 2085 | 1398 | 32.95% |
| L3 m6 | 4335 | 4385 | +1.2% | 1427 | 974 | 31.74% |
| L4 m7 | 5373 | 5342 | -0.6% | 1874 | 1209 | 35.49% |
| L5 m8 | 4370 | 4394 | +0.5% | 1203 | 775 | 35.58% |
| L6 m9 | 5545 | 5601 | +1.0% | 1757 | 1142 | 35.00% |
| Theta1 m10 | 13158 | 13668 | +3.9% | 3682 | 2131 | 42.12% |

\*Token proxy: regex lexical tokens (`[A-Za-z0-9_]+|[^\sA-Za-z0-9_]`), not a vendor tokenizer claim.

## Preserved / verified artifacts (no byte changes)

- `Qnv2/receipts/m10-theta1-composition.json` (V2-T14, sealed, authoritative): 13158 B, `sha3-384:dcb60806e259136aab920583f322088e2cde28418a942a5274ac5ef5f4cd18798bfea848fcb1507f03d16d9d915aad04`, `sha-256:3b76235da13b39cf025ee468f6c6b3e2d088703ebd7d8df7a1266067559bfdde`, canonical JSON bytes == file bytes.
- `Qnv2/receipts/m9-l6-frame-bounds.qrecord` (current on-disk V2-T16 v3 bytes, preserved for audit; REJECTED_EXPERIMENT): 5601 B, `sha3-384:cdf1ec7e2140bc7e599729cbbeaf6bc9704fe56487c3484cd16a34adc5b4d440766968e8199b3c3deb7e2333aa3124ee`, `sha-256:caebead78a234d2d38f8e511d34e0d94d0822d77966e5b245e1fe4ebdb7bdb8c`.
- No `Qnv2/receipts/*.json` or `Qnv2/receipts/*.qrecord` bytes modified by V2-T17.

## Corrections applied (allowlisted)

- `Qnv2/Qrecord_v3_SPEC.md`: prepended `REJECTED_EXPERIMENT` status/notice; kept v3 content immutable for audit.
- `Qnv2/README.md`: fixed stale m9 qrecord current-file size/hash; marked v3 rejected; clarified `m0..m10` JSON receipts authoritative and V2-T14 M10-THETA1 sealed.
- `Qnv2/logs/index.md`: normalized V2-T13/V2-T15/V2-T16 historical notes (old hashes/sizes marked historical-at-commit; current on-disk v3 hashes noted); appended V2-T17 row.
- `Qnv2/logs/CONTEXT_BOOT.md`: refreshed baseline to `031fcc6` pre-V2-T17; marked v3 rejected; added rule "never overwrite committed receipt/candidate filenames in place; use versioned filenames"; set next BOC.
- `docs/v2/des0_1.md`: marked Qrecord v3 `REJECTED_EXPERIMENT`; kept M10-THETA1 13158 B verified status accurate.
- `Qnv2/logs/v2-t17-qrecord-audit-cleanup.md`: this log.

## Verification

- `git status -s -uall` before commit: only the 6 allowlisted files.
- `git diff --check` EXIT=0; `git diff --cached --check` EXIT=0.
- `Qnv2/logs/CONTEXT_BOOT.md` <= 40 lines; all edited files UTF-8, no BOM, LF.
- No receipt bytes changed; no forbidden files touched; `qnv1-archive` unchanged.
