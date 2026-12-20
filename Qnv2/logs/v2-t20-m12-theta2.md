# V2-T20 — M12-THETA2 Asymmetric Tier Price_tier & Crossover Laws (Theta2, COVERED_DOMAIN)

| Field | Value |
|---|---|
| Task | `V2-T20` |
| Status | Sealed |
| Baseline | `4d997b1f3b180b60f32b9731d0ca5c09498f5b77` (`HEAD == origin/main`) |
| Scope | Verify Theta2 Price_tier & crossover laws (M12-THETA2) as Qrecord v4 only; no new JSON. |
| Receipt | `Qnv2/receipts/m12-theta2-price-tier.qrec4` (schema `theta2-v1`) |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == 4d997b1f3b180b60f32b9731d0ca5c09498f5b77`, clean tree before this task.
- Frozen Qnv1 baseline unchanged: `qnv1-archive` annotated tag -> commit `8230484d1660f67b7ce52e2b840a0a47cf294325`.
- Qnv1 parity files frozen/untouched.
- DCC/BOC gate (recorded before editing):
  - profile = `des0-ref-0` (`uncalibrated`, `taint_strict=1`, `alg_tag=1:sha3-384`)
  - required target-profile set `R = {des0-ref-0}` (non-empty per `docs/boc.md` §2/§7.4)
  - `ImplicitDeps = 0` (sealed gateway Stage-1 requirement)
  - checked fields: `U_max`, `s_rem`, `seal_reserve=800` (pre-reserved per `docs/boc.md` §10.3), `W_gate=20` (outer charge per `docs/simemp.md` §6), `taint`, `epoch` (logical only), `valid_until_epoch`, `breaker`, `d(t,t,hold)=0`, `alg_tag=1:sha3-384`
- Step-0 read: `Qnv2/logs/CONTEXT_BOOT.md`, `Qnv2/logs/OPENCODE_RUNBOOK.md`, `Qnv2/logs/index.md`, `Qnv2/LEMMAS_DES0_1.md`, `Qnv2/Qrecord_v4_SPEC.md`.
- Exact Theta2 assertion (verbatim from `Qnv2/LEMMAS_DES0_1.md`): heading `### Θ₂ - Asymmetric Tier \`Price_tier\` & Crossover Laws`; status line before this task: `0_COUNTEREXAMPLES (M2, 482 checks)`; evidence: `M2 bounded sweep (\`0\` counterexamples) for cold bypass, reuse/\`Θ₂(2)\` crossover, batching gain, codec win condition. Not a general proof.` (lemma ID/statement not renamed).
- Upstream -> downstream: sealed `m4..m11` `*.qrec4` (L1-L6,Theta1,Theta3) + M2 JSON read-only historical cross-check -> M12-THETA2 Theta2 Price_tier/crossover receipt (CONDITIONAL des0-ref-0, COVERED_DOMAIN).

## Execution (isolated, no repo runtime/code mutation)

- Pure Python 3 stdlib finite sweep in `$env:TEMP\cdqn_des0_v2t20\` (deleted before finishing).
- `C:\cdqn` read-only during probes. No Wasm/C/Rust/QnLang-frontend dependencies. No new `.json` files.

## Verification matrix (M12-THETA2, COVERED_DOMAIN only)

### 1) Dependency check (m4..m11 qrec4 inputs only)
- 8/8 validated: `P|sha3-384`, zero forbidden chars `{ } " %`, no trailing LF, schema/order/digest/column sanity checks OK.
- `m11-theta3-sim.qrec4` sha3-384: `sha3-384:f87bc1bb743b788980235022901c43ccf9190012610e239a27ee22f23e403e59440c727ac4b5ad6b77a30eec12197862`.

### 2) Cold `Q(bypass)` law
- 8/8 PASS. O(1) algebraic identity contractions (`x+0,x*1,x-x,x^x,x&x,x|x,-(-x),x*0`) decoupled from `(tau_U, tau_t)` calibration gate; zero memory-bus transfer; holds under uncalibrated profile (`des0-ref-0`).

### 3) `Q(reuse)` / `Θ₂(2)` crossover sweep
- 147/147 PASS (exact integer arithmetic, zero float). Two-axis condition: `(ΔW_compute > κ_dcc*(τ_U[tier]+ε_U)) ∧ (Δt_compute_bound > κ_t*(τ_t[tier]+ε_t))` with `κ_dcc,κ_t ∈ [1,64]` (incl. preset `κ_dcc=2, κ_t=4`).
- Exact crossover boundary: at threshold = reject, threshold+1 = admit under qualified profile.
- Uncalibrated profile fail-closed gate: `Q(reuse)` lookup-advantage admission on `des0-ref-0` (`uncalibrated`) rejects (`REJECTION_BY_GATEWAY`).
- Qcc §5 taint gate: 4/4 PASS (`blake3 + Secret` => `E_TAINT_QREUSE_FORBIDDEN` fail-closed; `blake3+Public`, `sha3-384+Secret/Public` admitted by this gate).

### 4) Batching gain law
- 7/7 PASS. Finite sweep `k ∈ {1,2,4,8,16,32,64}` vs per-item commit/sync barrier cost (`NVM_SYNC=2400000`); monotone per-item amortized saving when `k > 1`; exact accounting (`U_op + U_move` never resets).

### 5) Three-term codec win condition
- 8/8 PASS. Finite sweep `(DeltaH,U_codec,DeltaU_move)`: codec admitted iff total `<` unencoded baseline; exact break-even rejects.

### 6) Asymmetric tier `Price_tier` monotonicity
- 47/47 PASS. `hold=0` (6/6 tiers), cross-tier `d>=1` (30/30), sync to `NVM_SYNC` strictly dominates DRAM move (5/5 source tiers), `S_crit <= tau <= U` preserved (6/6 representative checks).
- M6-L3 symmetric `read/write` residual explicitly recorded (not hidden, not mutated): `cross_tier_read_write_ok=60`, `same_tier_read_write_rejected=12`.

### 7) Historical M2 cross-check (read-only)
- `Qnv2/receipts/m2-des0-1.json` (23670 bytes, `sha3-384:50c791292a1aef8bc24afa817c4a5a58b653be78897f1b4f3819a0b4f7e7510e6e0f4646dfd567788cc145b96fd94812`): theta2 `482` checks, `0` counterexamples, status `0_COUNTEREXAMPLES`. Not modified, not copied.

### 8) Determinism / replay
- Receipt double-run byte-identical: PASS.
- TRACE_OFF == TRACE_ON: PASS (logical epoch only; zero wall clock in `H_pub`; 4 obs-only diagnostic channels isolated).

### 9) Qrecord v4 theta2-v1 validation
- `m12-theta2-price-tier.qrec4`: UTF-8, no BOM, LF only, NO trailing LF, no whitespace padding around `|`, zero `{ } " %`, valid `P|sha3-384`, H=0 internal consistency.
- Fail-closed validator test (6/6 REJECTION_BY_GATEWAY): unknown tag, wrong col count, out-of-order row, trailing LF, padded whitespace, bad P digest.

## Totals

- Cold Q(bypass): 8/8 pass
- Crossover sweep: 147/147 pass
- Taint gate: 4/4 pass
- Batching: 7/7 pass
- Codec: 8/8 pass
- Tier monotonicity: 47/47 pass
- Dep check: 8/8 pass
- Qrec4 fail-closed validator: 6/6 reject
- Matrix total: 221/221 pass, 0 fail
- `all_pass = 1`

## Receipt

- File: `Qnv2/receipts/m12-theta2-price-tier.qrec4`
- Bytes: `6212`
- sha3-384: `sha3-384:84b8150c2ce0601a8e1cc7832a4e4bcce7d1d7211274fd00abde5339707d5e5bf76bcb2714a37d42c5127b16f4626197`
- sha-256: `sha-256:7019d92297cd2731a83ba14a5bdc4d0bf038396062740836b8535524cb4342df`

## Scope / limits

- CONDITIONAL (`des0-ref-0`, uncalibrated), `COVERED_DOMAIN` only. No general proof. No global completeness claim.
- Q(reuse) lookup-advantage admission remains fail-closed on uncalibrated profile (`REJECTION_BY_GATEWAY`).
- M6-L3 symmetric read/write residual remains recorded (not mutated).
