# V2-T22 — M14-RECON Versioned Spec & Cost Reconciliation (des0.1, Qrecord v4 only)

| Field | Value |
|---|---|
| Task | `V2-T22` |
| Status | Sealed |
| Baseline | `4a51c996d0e26e9d7b4882fb3cc84b99ef2eb420` (`HEAD == origin/main`) |
| Scope | Reconcile QIR2 opcode/cost/tier spec drift via new versioned spec + Qrecord v4 receipt only; no mutation of existing specs/receipts/JSON. |
| Outputs | `Qnv2/QIR2_RECON_v1_1.md`, `Qnv2/receipts/m14-recon-des0-1.qrec4` (`recon-v1`) |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == 4a51c996d0e26e9d7b4882fb3cc84b99ef2eb420`, clean tree before this task.
- Frozen Qnv1 baseline unchanged: `qnv1-archive` annotated tag -> commit `8230484d1660f67b7ce52e2b840a0a47cf294325`.
- Qnv1 parity files frozen/untouched.
- DCC/BOC gate (recorded before editing):
  - profile = `des0-ref-0` (`uncalibrated`, `taint_strict=1`, `alg_tag=1:sha3-384`)
  - required target-profile set `R = {des0-ref-0}`
  - `ImplicitDeps = 0` (sealed gateway Stage-1 requirement)
  - checked fields: `U_max`, `s_rem`, `seal_reserve=800` (pre-reserved per `docs/boc.md` §10.3), `W_gate=20` (outer charge per `docs/simemp.md` §6), `taint`, `epoch` (logical only), `valid_until_epoch`, `breaker`, `d(t,t,hold)=0`, `alg_tag=1:sha3-384`
- Step-0 read: `Qnv2/logs/CONTEXT_BOOT.md`, `Qnv2/logs/OPENCODE_RUNBOOK.md`, `Qnv2/logs/index.md`, `Qnv2/LEMMAS_DES0_1.md`, `Qnv2/QIR2_SPEC.md`, `Qnv2/Qrecord_v4_SPEC.md`, `Qnv2/profiles/des0-ref-0-m2-addendum.json`.
- Upstream -> downstream: sealed `m4..m13` `*.qrec4` + immutable `QIR2_SPEC.md` + immutable M2 addendum -> `QIR2_RECON_v1_1.md` + `m14-recon-des0-1.qrec4` (reconciliation evidence, COVERED_DOMAIN).

## Reconciliation scope (Axiom 13, new versioned spec; no mutation)

- `Qnv2/QIR2_SPEC.md` and all old receipts/JSON remain immutable.
- Created `Qnv2/QIR2_RECON_v1_1.md`.

### 1) Opcode table `0..=22` (canonical, closed, zero collision)
- `0..=12` identical to `QIR2_SPEC.md` (`CONST..HALT`).
- `13..=22` fixed canonically: `13 ALLOC_FRAME`, `14 LOAD`, `15 STORE`, `16 MOVE` (mode distinguishes HOLD/READ/WRITE/SYNC), `17 JOIN`, `18 ZOOM`, `19 HASH`, `20 SEND`, `21 RECV`, `22 ASSERT_CONTRACT`.
- M7-L4 historical probe numbering drift recorded as superseded alias note (not mutated): M7 used `12=ALLOC_FRAME`, `17=HASH`, `20=ASSERT_CONTRACT`, `21=HALT`, `22=MOVE_HOLD` (sequential table) colliding with canonical `12=HALT/17=JOIN/22=ASSERT_CONTRACT`.
- Bijection: 23/23 unique, zero collision, `JOIN=17`, `ASSERT_CONTRACT=22`.

### 2) ALLOC_FRAME / L1 cost reconciliation
- M7-L4 / m2 addendum historical: `ALLOC_FRAME=1, L1=3` (valid historical positive cost; preserved).
- M9-L6 historical: `alloc_base=8 + L1=4 = 12` (valid historical positive cost; preserved).
- Canonical future frame-aware binding: `ALLOC_FRAME = alloc_base + tier_lat[tier]` (`alloc_base=8, L1=4, DRAM=158`) when frame allocation is modeled; non-frame abstract op-cost sweeps keep M2/M7 costs only when explicitly labeled historical-op-cost-model.
- Both historical models satisfy Theta1 invariant (`ΔS <= Δtau <= Δu`, strict budget decrement, `S_crit <= tau <= U`).

### 3) M6-L3 symmetric read/write residual
- Recorded (not hidden, not mutated): `cross_tier_read_write_ok=60`, `same_tier_read_write_rejected=12`.
- Canonical asymmetric schema for future probes (profile-relative, des0-ref-0 uncalibrated): `HOLD d(t,t)=0`; cross-tier HOLD rejected; `READ d>=1`; `WRITE d_write>=1` (may differ from READ); `SYNC` only to `NVM_SYNC`, `d_sync=2400000` dominates DRAM. T5 split remains profile-relative residual until hardware onboarding receipt lands.

### 4) V2-T21 report arithmetic note (non-mutating)
- V2-T21 report/log text uses case total `5+19=24` with dep `9/9` shown separately (not part of case sum). Any reading as `9+5+19=33` is a misread of categories; authoritative sealed receipt is `m13-k1-hybrid-dag.qrec4` (`T|5|19|24|24|0|1`). No v2-t21 log edited.

## Verification (isolated, pure Python 3 stdlib; temp deleted)

- Dependency check (m4..m13 qrec4 inputs): 10/10 PASS (P|sha3-384, zero forbidden chars, no trailing LF, schema/order/digest/column sanity). No redundant duplicate hashes outside R|dep rows.
- Opcode bijection: 23/23 unique, zero collision, 0..12 byte-for-byte consistent with QIR2_SPEC.md, JOIN=17, ASSERT_CONTRACT=22. PASS.
- Cost/invariant checks: 23/23 opcode invariant rows PASS (`ΔS <= Δtau <= Δu` for runtime ops; strict budget decrement; `S_crit <= tau <= U` preserved). Historical ALLOC_FRAME models M7/M9 both PASS. Tier checks 8/8 PASS (hold=0, cross-tier d>=1, sync dominates DRAM, SYNC target NVM only). Fail-closed rules 5/5 PASS (unknown opcode >22, duplicate opcode, negative runtime cost, zero runtime cost where prohibited, non-durable SYNC target -> reject).
- Determinism/replay: receipt double-run byte-identical PASS; TRACE_OFF == TRACE_ON (logical epoch 0, zero wall clock in H_pub).
- Qrecord v4 recon-v1: UTF-8 no BOM/LF/no trailing LF/zero `{ } " %`/valid P|sha3-384/H=0. Fail-closed validator 6/6 REJECTION_BY_GATEWAY.

## Totals

- Dep check: 10/10 pass
- Opcode/invariant rows: 23/23 pass
- Historical ALLOC_FRAME models: 2/2 pass
- Tier checks: 8/8 pass
- Fail-closed rules: 5/5 pass
- Qrec4 fail-closed validator: 6/6 reject
- Matrix total: 38/38 pass, 0 fail
- `all_pass = 1`

## Receipt

- File: `Qnv2/receipts/m14-recon-des0-1.qrec4`
- Bytes: `4124`
- sha3-384: `sha3-384:0d83be978dccc04dcfe3a7a453c8235fea5e8977e1e2e554f65d74f64037240193ac94d6fdd7c82ea23896d2e5e4e29e`
- sha-256: `sha-256:8ab816fb322889293828115ea74d61cfc34b72745c4739e6888d224a9e80547d`

## Scope / limits

- COVERED_DOMAIN / reconciliation only. No general proof. No global completeness claim.
- QIR2_SPEC.md, old JSON/qrecord/qrec4 receipts, and profiles remain immutable (Axiom 13).
