# QIR2_RECON_v1_1 — Opcode/Cost/Tier Reconciliation (des0.1, V2-T22)

| Field | Value |
|---|---|
| Status | `CANDIDATE` (Axiom 13), docs-only reconciliation spec (new versioned file; does **not** mutate `QIR2_SPEC.md`) |
| Baseline | `4a51c996d0e26e9d7b4882fb3cc84b99ef2eb420` (V2-T21) |
| Profile binding | `des0-ref-0` (`uncalibrated`, `taint_strict=1`, `alg_tag=1:sha3-384`) |
| Scope | Canonical conflict-free binding table for future v2 emitters/probes; records historical drift as superseded aliases. No runtime/Wasm/C/Rust change. No global completeness claim. |
| Upstream (read-only) | `Qnv2/QIR2_SPEC.md` (immutable), `Qnv2/profiles/des0-ref-0-m2-addendum.json` (immutable), `Qnv2/receipts/m4..m13 *.qrec4` (validated inputs), M7-L4/M9-L6 historical receipts |

## 1. Canonical opcode table (closed, `0..=22`, zero collision)

`0..=12` are byte-for-byte identical to `QIR2_SPEC.md` §4. `13..=22` are fixed canonically here (reconciling M7-L4 sequential drift). Unknown opcode (`>22`) => `REJECTION_BY_GATEWAY` (fail-closed). Duplicate opcode id => `REJECTION_BY_GATEWAY`.

| Op | Name | Kind | Minimal semantics / operand rule | Fail-closed rule |
|---:|---|---|---|---|
| 0 | `CONST` | static | `dst = imm` (mode may select const-pool) | const-pool OOB reject |
| 1 | `ADD` | runtime | `dst = a + b` (checked) | width overflow -> typed error |
| 2 | `SUB` | runtime | `dst = a - b` (checked) | width overflow -> typed error |
| 3 | `MUL` | runtime | `dst = a * b` (checked) | width overflow -> typed error |
| 4 | `DIV_EUC` | runtime | witness-checked Euclidean division: `b!=0 && a==b*q+r && 0<=r<|b|` | div0 / bad witness -> typed error |
| 5 | `AND` | runtime | bitwise and | width/taint rules per profile |
| 6 | `OR` | runtime | bitwise or | width/taint rules per profile |
| 7 | `XOR` | runtime | bitwise xor | width/taint rules per profile |
| 8 | `SHIFT` | runtime | shift by `imm` (`subop` selects direction) | bad subop/width -> typed error |
| 9 | `CMP` | runtime | compare (`subop` selects predicate), writes 0/1 | bad subop -> typed error |
| 10 | `BR` | runtime | conditional branch to `imm` if `a!=0` | target OOB / Secret taint -> reject |
| 11 | `JMP` | runtime | unconditional jump to `imm` | target OOB -> reject |
| 12 | `HALT` | terminal | halt/exit with value in `a` | double-halt/invalid state -> reject |
| 13 | `ALLOC_FRAME` | runtime | allocate frame `dst` with `imm=size`, `mode=tier` | `size==0 || size>cap` -> `E_ALLOC_BOUNDS`; cap exceeded -> `E_FRAME_CAP_EXCEEDED`; budget deficit -> `E_BUDGET_EXHAUSTED` |
| 14 | `LOAD` | runtime | `dst = frame[a].slot[imm]` (checked bounds/init/ownership) | OOB/uninit/use-after-free/invalid fid/Secret addr -> typed reject |
| 15 | `STORE` | runtime | `frame[a].slot[imm] = b` (checked bounds/ownership) | OOB/use-after-free/invalid fid -> typed reject |
| 16 | `MOVE` | runtime/hold | move/copy/sync between tiers; `mode` distinguishes `HOLD(d=0)`, `READ/WRITE(cross-tier d>=1)`, `SYNC(to NVM_SYNC only)` | invalid tier/mode, cross-tier HOLD, non-NVM SYNC, budget deficit -> typed reject |
| 17 | `JOIN` | runtime | parallel fork-join barrier; `U=U_a+U_b`, `tau=max(tau_a,tau_b)`, `S_crit=max(S_a,S_b)` | cycle/unbounded join/budget deficit -> reject |
| 18 | `ZOOM` | runtime | bounded zoom step over declared domain | domain/contract violation -> reject |
| 19 | `HASH` | runtime | hash/commit step; `alg_tag`/mode bound by profile (`sha3-384` allowed; `blake3` local non-secret only) | unvetted alg / taint violation -> reject |
| 20 | `SEND` | runtime | send with charged cost (idempotent by `op_id`) | duplicate replay must be idempotent (zero double charge) |
| 21 | `RECV` | runtime | receive/ack (zero-charge ack of already-charged SEND per residual note) | standalone RECV semantics/cost remain profile-residual until follow-up receipt |
| 22 | `ASSERT_CONTRACT` | static | static contract/assertion check (no runtime budget mutation) | contract false/missing -> `REJECTION_BY_GATEWAY` |

### 1.1 Historical alias / drift note (Axiom 13, non-mutating)

- `QIR2_SPEC.md` v1 remains immutable: it defines `0..=12` and reserves `13..=22` (no canonical names for 13..22).
- M7-L4 historical probe numbering drift (superseded, not mutated): `0..11` align by name, but M7 used `12=ALLOC_FRAME`, `17=HASH`, `20=ASSERT_CONTRACT`, `21=HALT`, `22=MOVE_HOLD` (sequential table) which collides with this reconciliation's canonical `12=HALT`, `17=JOIN`, `22=ASSERT_CONTRACT` and omits explicit `JOIN` slot naming.
- Canonical reconciliation mapping for future emitters/probes: keep `0..=12` as QIR2_SPEC; use `13=ALLOC_FRAME`, `16=MOVE(mode=HOLD/READ/WRITE/SYNC)`, `17=JOIN`, `22=ASSERT_CONTRACT`. M7 historical rows remain valid historical evidence only.

## 2. Cost table reconciliation (`ALLOC_FRAME` / `L1`)

| Source | ALLOC_FRAME cost | L1 latency | Notes |
|---|---:|---:|---|
| M7-L4 / m2 addendum (historical) | 1 (op cost) | 3 | valid historical positive cost model; preserved |
| M9-L6 (historical) | `alloc_base=8 + tier_lat.L1=4 = 12` | 4 | valid historical positive cost model; preserved |

**Canonical binding for future des0.1 probes (profile-bound, explicit):** use M9-L6 frame-aware accounting where frame allocation is modeled: `ALLOC_FRAME = alloc_base + tier_lat[tier]`, with `alloc_base=8`, `tier_lat.L1=4`, `tier_lat.DRAM=158` (from M9); for non-frame abstract op-cost sweeps keep M2/M7 op costs only when explicitly labeled `historical-op-cost-model`. Both historical values remain recorded as valid positive costs under Axiom 13; no old receipt is mutated.

Invariant check (both models): runtime ops satisfy `ΔS <= Δtau <= Δu` and strict `(u_rem,s_rem)` decrement under finite budgets; `S_crit <= tau <= U`.

## 3. Tier cost schema reconciliation (M6-L3 residual)

M6-L3 recorded symmetric `read/write` cross-tier cost behavior (`cross_tier_read_write_ok=60`, `same_tier_read_write_rejected=12`) — **residual kept, not hidden, not mutated**.

**Canonical asymmetric schema for future probes (profile-relative, des0-ref-0 uncalibrated):**

| Mode | Rule |
|---|---|
| `HOLD` | `d(t,t,hold)=0`; cross-tier HOLD rejected |
| `READ` | `d(src,dst) >= 1` for `src!=dst`; profile-bound directional cost |
| `WRITE` | `d_write(src,dst) >= 1` for `src!=dst`; profile-bound directional cost; may differ from READ (asymmetry allowed) |
| `SYNC` | only to `NVM_SYNC`; `d_sync = 2400000` dominates DRAM (`158`) |

Residual: until hardware onboarding receipt lands, des0-ref-0 keeps T5 split as profile-relative residual; symmetric M6 read/write remains valid historical covered-domain evidence. No global completeness claim.

## 4. V2-T21 report note (non-mutating)

V2-T21 chat/report text included `9+5+19=33` while case total is `5+19=24`; this is a report-text arithmetic typo only. The sealed receipt `m13-k1-hybrid-dag.qrec4` is authoritative (`T|5|19|24|24|0|1`) and is not mutated.

## 5. Fail-closed rules

- Unknown opcode (`>22`) -> `REJECTION_BY_GATEWAY`.
- Duplicate opcode id in canonical table -> `REJECTION_BY_GATEWAY`.
- Negative or zero runtime cost where prohibited (runtime op must have positive bounded cost except explicit HOLD/static/terminal zero cases) -> `REJECTION_BY_GATEWAY`.
- `SYNC` target not `NVM_SYNC` / non-durable target -> typed reject.
- Unmodeled tier/cost field -> fail-closed (no implicit default).
