# `des0.1` Lemmas / Theorems / Corollaries (Canonical)

| Field | Value |
|---|---|
| Status | `CANDIDATE` (Axiom 13), docs-only canonical lemma source |
| Profile binding | `des0-ref-0` (`uncalibrated`, `alg_tag=1:sha3-384`) unless a receipt states otherwise |
| Upstream | `Qnv2/CHARTER_DES0_1.md`, `Qnv2/QIR2_SPEC.md`, M1/M2/M3 receipts |
| Scope | Exact statements/pre-postconditions/status for future stateless lemma probes |

This file is the **single canonical source** for `des0.1` lemma/theorem/corollary IDs and statements. It makes **no global completeness claim**. Only declared `COVERED_DOMAIN` / receipt evidence is claimed; `UNRESOLVED`, `INCONCLUSIVE`, `BUDGET_EXHAUSTED`, and `FALSIFIED` remain permanent typed outcomes where applicable.

## Mandatory rule (for every future lemma-verification task)

Every future lemma-verification task MUST read `Qnv2/LEMMAS_DES0_1.md` in Step 0 and assert the exact lemma ID and statement being probed. Probes must not invent or silently rename lemma IDs/statements. New or changed statements require a new versioned artifact under Axiom 13.

## Observation-only diagnostic channels (locked)

Diagnostics are observation-only and MUST NOT affect `H_pub`, `U`, `tau`, `S`, budgets, verdict, or canonical receipt bytes:

- `metrics` — counters/gauges (e.g., case counts, ok/overflow counts).
- `error` — typed record `{code, pc, op, expected, observed, remedy}`.
- `opt_in_trace` — opt-in trace records (disabled by default for canonical replay comparisons).
- `causal_event` — logical event record using logical epoch/index only (`epoch` is logical; **zero wall clock** inside `H_pub` / canonical payload).

Replay rule: enabling/disabling observation-only diagnostics must not change canonical receipt bytes or `H_pub`.

## Lemmas

### L₁ — `Rep(s,w)` Exactness & Zero-Overflow Closure

- **Status:** `RECEIPT_VERIFIED (M4-L1)`
- **Receipt (immutable archive):** `Qnv2/receipts/m4-l1-rep-closure.json` (3456 bytes; `sha3-384:064bb003972c65496d7a2539d20ff14f5b6a101b415b163ec96b4b3de4d005a504bfeac7d7300d2966485f8174fcc318`; `sha-256:103f09ed58919af8d97693b0f6f587d5246373803a40d40ac0ad168af14b1c52`).
- **Active canonical (Qrecord v4, V2-T18):** `Qnv2/receipts/m4-l1-rep-closure.qrec4` (1118 bytes; `sha3-384:386ba87df3e8a8f096924d7190ce3e3fd4d25b35e4eb1bb944b97544e386ed95cde7c96b4c62a43f1256d2374c8965f3`; `sha-256:22c73ab35ed8d9d43a372cee094e6ddfa23a81dc70470ce3464efd7318577660`; H=0 vs JSON).
- **COVERED_DOMAIN:** exhaustive `w∈{1,2,4}` over all `(a,b)∈Rep(s,w)^2 × {ADD,SUB,MUL} × {Unsigned,Signed}` = 1656/1656 cases (921 OK, 735 overflow, 0 failures); boundary matrix `w∈{8,16,32,64}` = 824/824 (0 failures) including explicit overflow probes; invalid-input rejects = 28/28 (0 failures); replay `TRACE_OFF == TRACE_ON` canonical bytes/hash identical.
- **Statement:** `Rep(Unsigned,w)=[0,2^w-1]`, `Rep(Signed,w)=[-2^(w-1),2^(w-1)-1]`.
- **Preconditions:** `a,b ∈ Rep(s,w)`; `op ∈ {ADD,SUB,MUL}`; budgets admit one step (`u_rem >= c_op`, `s_rem >= 1`, with `c_op=1` in M4-L1 probe).
- **Postcondition (OK):** let `v = a ⊙ b` in `ℤ` (`⊙ ∈ {+,-,*}`); if `v ∈ Rep(s,w)` then return `OK(v)` with `(ΔU,Δtau,ΔS)=(c_op,c_op,1)` and budgets decremented by 1.
- **Postcondition (overflow, fail-closed):** if `v ∉ Rep(s,w)` then fail closed with `E_WIDTH_OVERFLOW` record `{code,pc,op,expected=[lo,hi],observed=v,remedy:"widen w or split/check"}` and **no wrapped value**.
- **Postcondition (invalid input, fail-closed):** if input `a ∉ Rep(s,w)` or `b ∉ Rep(s,w)` then fail closed with `E_INPUT_OUT_OF_RANGE` (no arithmetic result).

### L₂ — Witnessed `DIV_EUC` Isolation

- **Status:** `RECEIPT_VERIFIED (M5-L2)`
- **Receipt (immutable archive):** `Qnv2/receipts/m5-l2-div-euc.json` (5990 bytes; `sha3-384:4616ec3dcc3c87bd5f6da21f769afddf2b3c388f7d0a0c1068f24abd47a7a4eadad9a60693650cb7f2b05fadcfb21a7d`; `sha-256:c77aa5b93d174a1c5e80caf641f17444809a8c199e42fb6397e0039de5ca40bc`).
- **Active canonical (Qrecord v4, V2-T18):** `Qnv2/receipts/m5-l2-div-euc.qrec4` (1596 bytes; `sha3-384:9cda51a32dab57c187e821f6794ed300ac29d2ffacb8885f6c07581aabc51cf6a43c54c5737f20f8961ad4ef45932d4b`; `sha-256:dc971496e721b8a556197189339ce40567ec7f1012988ad052615d6e84797ab9`; H=0 vs JSON).
- **COVERED_DOMAIN:** exhaustive `w∈{1,2,4}` over all `(a,b)∈Rep(s,w)^2` (Unsigned+Signed) with `b==0`, valid Euclidean witness, adversarial corrupted witnesses (`q*+1`,`r*+1`,`r=-1`,`r=|b|`), and non-Euclidean truncated C/Rust remainder cases when `a<0` = 2660 cases (505 OK, 2102/2102 adversarial rejected, `r_z` preserved on 505/505 OK, 0 failures); boundary matrix `w∈{8,16,32,64}` = 1188 cases (220 OK, 916/916 adversarial rejected, `r_z` preserved on 220/220 OK, 0 failures); `INT_MIN/-1` overflow/wrapped-witness rejects = 21/21; budget guard = 3/3; truncated-negative example (`-7/3`: Euclidean `q=-3,r=2` OK; truncated `q=-2,r=-1` rejected) = 2/2. Total 3874 exercised, 0 failures. Replay `TRACE_OFF == TRACE_ON` canonical bytes/hash identical.
- **Statement:** for integers with divisor `b != 0`, `DIV_EUC` accepts only a witness `(q,r_euc)` satisfying `a == b*q + r_euc` and Euclidean remainder bounds; accepted result is deterministic and budget/accounting effects are explicit. Invalid witness/divisor/overflow is fail-closed (typed reject/trap, no silent quotient).
- **Preconditions:** `a,b,q,r_euc ∈ Rep(s,w)` as supplied inputs/witness fields; budgets admit one step (`u_rem >= 6`, `s_rem >= 1`, `witness_div=6`).
- **Postcondition (OK):** if `b != 0`, `a == b*q + r_euc`, `0 <= r_euc < |b|`, and `q ∈ Rep(s,w)`, return `OK(q,r_euc)` with `(ΔU,Δtau,ΔS)=(6,6,1)` and `r_z` untouched.
- **Postcondition (fail-closed):** `b == 0` => `E_DIV_ZERO`; exact quotient outside `Rep(s,w)` (e.g. `INT_MIN/-1`) => `E_WIDTH_OVERFLOW` (wrapped witness also rejected); invalid witness => `E_DIV_EUC_WITNESS`; budget exhaustion => `E_BUDGET_EXHAUSTED`. No silent quotient, no wrapped value.

### L₃ — Monotone `MOVE` / Hold-Zero

- **Status:** `RECEIPT_VERIFIED (M6-L3)`
- **Receipt (immutable archive):** `Qnv2/receipts/m6-l3-move-hold.json` (4335 bytes; `sha3-384:0c84412b3fb2527ff82189fd79b4032c137adda19eb4895ca3f74a4e423bac9f187984ffa137e49fed6ad7c187ef8d5d`; `sha-256:44ea5d62ada630db067b0efc10fffaea1cfd2073a556e4e9de0bd7ed3776f5bc`).
- **Active canonical (Qrecord v4, V2-T18):** `Qnv2/receipts/m6-l3-move-hold.qrec4` (1630 bytes; `sha3-384:9fd2fbca6ae1e19add72bf0b9f2437162ffe38e1e7abef1a087cd936a963a2ea78444e173de902e2d08dc0cb20275813`; `sha-256:5d43ef70fd79d47f3b834b02e3fab9c9227faa8f217e27096bd6e2f875125a62`; H=0 vs JSON).
- **COVERED_DOMAIN:** exhaustive 6x6x4 tier/mode matrix = 144 cases (hold_ok=6, hold_cross_tier_rejected=30, cross_tier_read_write_ok=60, same_tier_read_write_rejected=12, sync_to_nvm_ok=5, invalid_sync_rejected=31, 0 failures); invalid tier/mode/source-mismatch rejects = 4/4; 3-hop chains 216 (1296 checks with interleaved ADD/MUL accounting, `U` never resets, `S<=tau<=U` at every step, 0 failures); asymmetry/budget guards = 7/7 (`read_d==write_d==158` to/from DRAM, `sync_d==2400000` to `NVM_SYNC`; `u_rem<d` / `s_rem==0` with `d>0` fail closed; hold with zero budgets allowed). Total 1451 checks, 0 failures. Replay `TRACE_OFF == TRACE_ON` canonical bytes/hash identical.
- **Statement:** `qn_move` is monotone and accumulating on `U`/`tau` (`U := U + delta`, `tau := tau + delta`, never reset); same-tier hold is zero-cost (`d(a,a)=0` / `hold=0`); tier costs are asymmetric and profile-bound.
- **Preconditions:** `src_tier == state.tier`; known tier/mode; budgets admit move (`u_rem>=d`, `s_rem>=1` when `d>0`).
- **Postcondition (OK):** `HOLD` valid iff `src==dst` => `d=0, ΔU=0, Δτ=0, ΔS=0`; cross-tier `READ/WRITE` valid iff `src!=dst` => `d=move_cost[src][dst]>=1`; `SYNC` valid only when targeting durable `NVM_SYNC` (`dst==5`, `src!=dst`) => `d=2400000`; state updates `U+=d, tau+=d, S+=(1 if d>0 else 0)`, decrements budgets when `d>0`, sets `tier=dst`, preserves `(v,w,sign,z,r_euc,r_z,taint,seal_reserve)`.
- **Postcondition (fail-closed):** invalid cross-tier HOLD / same-tier READ|WRITE|SYNC / non-durable SYNC / unknown tier/mode / source-tier mismatch / budget exhaustion => typed error (`E_INVALID_MOVE_MODE`/`E_INVALID_SYNC_TARGET`/`E_UNKNOWN_TIER`/`E_TIER_MISMATCH`/`E_BUDGET_EXHAUSTED`), state unchanged. Full T5 read/buffered-write/sync split remains tracked in M1/M2 addenda (profile matrix symmetric residual).

### L₄ — Step-Level Work–Span & Strict Budget Decrement

- **Status:** `RECEIPT_VERIFIED (M7-L4)`
- **Receipt (immutable archive):** `Qnv2/receipts/m7-l4-work-span.json` (5373 bytes; `sha3-384:2baa41a0877c5eb101b33faf0a1d0ed5e955afdeec998091631b4d8b8759f22088280d4ec061ccb9740abe05f201f311`; `sha-256:75649cdf147772835fcbf7fd91dd49dbc2f1b5377d82abcd1e79e445cec97b92`).
- **Active canonical (Qrecord v4, V2-T18):** `Qnv2/receipts/m7-l4-work-span.qrec4` (1354 bytes; `sha3-384:767a63f672015ae361174fe7e1e4e097821a427cd808cf6fabfea46b11013fe49f65c5235edc3614c0ddbd0bb330111c`; `sha-256:727816744c54be3f3929dbae9d2b0fa39660da4e4af0be007b445f388e5a067c`; H=0 vs JSON).
- **COVERED_DOMAIN:** single-op across all 23 modeled QIR2 ops = 23/23 (19 runtime with `ΔS==1 <= Δτ==Δu`, strict `(u_rem,s_rem)` decrement, `S'<=τ'<=U'`; 4 static/hold/terminal zero-cost, 0 failures); exhaustive `JOIN(q₁ ∥ q₂)` domain `0 <= S <= τ <= U <= 6` = 84 triples -> 7056/7056 pairs with 0 counterexamples; multi-step DAGs & bounded `BR/JMP` loops = 250 traces / 25 diamond fork-join cases, 0 failures; exact boundary exhaustion = 57/57 cases (fail-closed `E_BUDGET_EXHAUSTED`, state/seal_reserve unchanged; exact-boundary OK). Total 7386/7386 checks, 0 failures. Replay `TRACE_OFF == TRACE_ON` canonical bytes/hash identical.
- **Statement:** every admitted step strictly decreases remaining budgets (`u_rem`, `s_rem`) by declared positive cost; replay with identical canonical inputs yields identical bytes/`H_pub`; observation-only diagnostics do not affect canonical result.
- **Preconditions:** `u_rem >= Δu`, `s_rem >= Δs`; declared cost model (`ΔS <= Δτ <= Δu` on runtime ops; zero on static/hold/terminal).
- **Postcondition (OK):** runtime step decrements `(u_rem,s_rem)` strictly, updates `(U,τ,S)` monotonically, preserves `S<=τ<=U` and `seal_reserve`; static/hold/terminal step leaves budgets/accounting unchanged; replay is deterministic.
- **Postcondition (fail-closed):** `u_rem < Δu` or `s_rem < Δs` on a runtime step => typed `E_BUDGET_EXHAUSTED` with `(U,τ,S)` and `seal_reserve` unchanged. Note: isolated probe table assigned sequential opcodes `0..22` (splitting `MOVE_HOLD=22`; `QIR2_SPEC.md` keeps `JOIN=17`/`ASSERT_CONTRACT=22`) and used `SEND`/`RECV=67000` (wire move) without `W_gate=20` added; neither affects the verified `ΔS<=Δτ<=Δu` invariant.
- **V2-T22 reconciliation note (non-mutating):** see `Qnv2/QIR2_RECON_v1_1.md` + `Qnv2/receipts/m14-recon-des0-1.qrec4` for canonical opcode/cost/tier reconciliation (M7-L4 opcode drift superseded by alias note; M7/M9 ALLOC_FRAME models both preserved as valid historical costs; M6 symmetric read/write residual preserved). No existing status/hash changed.

### L₅ — `Qcc` §5 Constant-Time Taint Non-Leakage

- **Status:** `RECEIPT_VERIFIED (M8-L5)`
- **Receipt (immutable archive):** `Qnv2/receipts/m8-l5-qcc-taint.json` (4370 bytes; `sha3-384:f5bdb1e776595b750ef67d4345abdd0f200f045349e0016ad37f8334f156ac62f4a8fe10ac9bdbb5250b9b31ca822b49`; `sha-256:36375381f4598473725022c2dfc47c8c42263b52da9cbb10cfa160bc3d7ebdc9`).
- **Active canonical (Qrecord v4, V2-T18):** `Qnv2/receipts/m8-l5-qcc-taint.qrec4` (1316 bytes; `sha3-384:12c4a6bc450eda717405ee040b80437fd82a35cc3d0d2585eb7728022d47201503703a6a569d0c9ff191e52ff6c37b70`; `sha-256:ce7052310aaa16f114a2c58c33086bbbb42188a3afeb839b00b5c13052fb356d`; H=0 vs JSON).
- **COVERED_DOMAIN:** taint lattice (`Public=0 < Secret=1`, `t'=t_a|t_b`) over 12 ops × 4 taint pairs = 48 checks, 0 leaks; `Qcc` §5 gateway rejections = 22 cases / 11 rejects, 0 failures (`E_TAINT_BR` 2, `E_TAINT_SECRET_ADDR` 4, `E_TAINT_QREUSE_FORBIDDEN` 2, `E_TAINT_BYPASS_FORBIDDEN` 3; state `(S,U,τ)` unchanged, no memory offset observed); exhaustive branchless masked select `w=4`, `[0..15]² × cond∈{0,1}` = 512/512 value-correct, 130816/130816 pairwise non-interference comparisons bit-identical (`pc_sequence,S,U,τ,mem_offsets,taint_out`), `taint_out=Secret`; total 131398/131398 checks, 0 failures. Replay `TRACE_OFF == TRACE_ON` canonical bytes/hash identical.
- **Statement:** secret-tainted values MUST NOT influence `BR` condition or `LOAD` address/offset (gateway reject / fail-closed). Public-safe selection requires branchless/masked form; no timing/branch/address leakage path is accepted.
- **Preconditions:** taint domain `{Public,Secret}`; gateway-visible operands for `BR`/`LOAD`/`STORE`/`Q(reuse)`/`Q(bypass)`; branchless select over declared width `w`.
- **Postcondition (OK):** taint joins by `t' = t_a | t_b` (no `Secret`→`Public` downgrade); branchless select is value-correct, has a fixed `pc`/`(S,U,τ)`/memory-offset trace independent of secret inputs, and yields `Secret` output for secret inputs.
- **Postcondition (fail-closed):** secret-tainted `BR` condition / `LOAD`|`STORE` address / `Q(reuse)` key / `Q(bypass)` selection => `REJECTION_BY_GATEWAY` with typed code (`E_TAINT_BR`, `E_TAINT_SECRET_ADDR`, `E_TAINT_QREUSE_FORBIDDEN`, `E_TAINT_BYPASS_FORBIDDEN`), accounting unchanged, no memory offset recorded.

## `BOC_Card` — `TENTATIVE / UNFIXED` (pre-`m18` archive) / v1 contract locked (M18)

Status: **`v1 LOCKED CONTRACT (M18-BOC-CARD-V1)`** for future receipts `m18+` — see `Qnv2/BOC_Card_v1_SPEC.md` (fixed-column `C|` row, closed mode/outcome, monotone `dcc_req` meet, `t_phys_proj` excluded from `H_pub`, fail-closed rules). The pre-`m18` shape and rows below remain `TENTATIVE / UNFIXED` historical archive only (not rewritten). No lemma status or receipt hash above is changed.

- `mode ∈ {build, check, find}` (three modes proposed, semantics unfixed).
- `family` — proof family tag (e.g., `qcc_taint`).
- `dcc_req` — `{taint_strict, alg_tag, calibration}`.
- `deps` — upstream lemma/proof-card IDs.
- `u_budget` / `space_bytes` / `duration` — declared budgets and bounds.
- `t_phys_proj` — `L1`-only physical projection; **excluded from `H_pub`** (uncalibrated, never metered).
- The `proof_card` embedded in `M8-L5` and the `boc_card` embedded in `M9-L6` are tentative `mode="check"` examples only.

### `BOC_Card` summary index (`L₁`–`L₆`; `TENTATIVE / UNFIXED`)

Grounding: sealed receipts `m4`–`m9` only. `m4`–`m7` were sealed before `BOC_Card` existed, so their rows are **index summaries derived from the immutable receipts** (no embedded card; absent fields marked `—`); `m4`–`m8` JSON files are not altered. `L₅` grounds to the embedded `proof_card` (`m8`); `L₆` grounds to the embedded `boc_card` (`m9`).

| Lemma | Sealed receipt | Card source | `mode` | `family` | `dcc_req` | `deps` | `u_budget` / `space_bytes` / `duration` | `t_phys_proj` | `outcome` |
|---|---|---|---|---|---|---|---|---|---|
| `L₁` | `m4-l1-rep-closure.json` | index summary (pre-`BOC_Card`) | — | `rep_closure` | `{alg_tag: sha3-384, calibration: uncalibrated}` | — | — | — | `COVERED_DOMAIN` (2508 checks, 0 failures) |
| `L₂` | `m5-l2-div-euc.json` | index summary (pre-`BOC_Card`) | — | `div_euc` | `{alg_tag: sha3-384, calibration: uncalibrated}` | — | — (`witness_div=6` in receipt) | — | `COVERED_DOMAIN` (3874 exercised, 0 failures) |
| `L₃` | `m6-l3-move-hold.json` | index summary (pre-`BOC_Card`) | — | `move_hold` | `{alg_tag: sha3-384, calibration: uncalibrated}` | — | — (`move_cost_matrix` in receipt) | — | `COVERED_DOMAIN` (1451 checks, 0 failures) |
| `L₄` | `m7-l4-work-span.json` | index summary (pre-`BOC_Card`) | — | `work_span` | `{alg_tag: sha3-384, calibration: uncalibrated}` | — | — | — | `COVERED_DOMAIN` (7386 checks, 0 failures) |
| `L₅` | `m8-l5-qcc-taint.json` | embedded `proof_card` + index | `check` (tentative) | `qcc_taint` | `{alg_tag: sha3-384, calibration: uncalibrated, taint_strict: true}` | `[]` | `u_check=10` / `space_bytes=0` / `steps_check=10, tau_check=10` | `uncalibrated (L1-only, excluded from H_pub)` | `COVERED_DOMAIN` (131398 checks, 0 failures) |
| `L₆` | `m9-l6-frame-bounds.json` | embedded `boc_card` | `check` | `frame_mem` | `{alg_tag: sha3-384, calibration: uncalibrated, frame_cap_enforced: true, taint_strict: true, zero_uninit: true}` | `[]` | `u_budget=2996` / `space_bytes=64` / `steps=598, tau_span=2996` | `uncalibrated (L1-only, excluded from H_pub)` | `COVERED_DOMAIN` (228 cases, 0 failures) |

### L₆ — Frame Bounds & Zero-Uninit Safety

- **Status:** `RECEIPT_VERIFIED (M9-L6)`
- **Receipt (immutable archive):** `Qnv2/receipts/m9-l6-frame-bounds.json` (5545 bytes; `sha3-384:7b98dbbd5d383dfbf47e6bef583102b9289e20f5e2cf582262093555d893b5efdf5ef0e535648b7231fa568c12344fb2`; `sha-256:fd30e00f1a0206761538af4cd897689cca21a4b30350f5429e876332951c7e93`).
- **Active canonical (Qrecord v4, V2-T18):** `Qnv2/receipts/m9-l6-frame-bounds.qrec4` (1936 bytes; `sha3-384:9b29791658111133252d4f6010c2dae81e6318d5deba1746bf20f0be288f04deb487eb29239291fadc46d587127007b0`; `sha-256:4dfaebf3ba1860b3c8d83cc4362b88c928f4342d9e6a8f3d4c17f4dd35fbc15c`; H=0 vs JSON).
- **COVERED_DOMAIN:** exhaustive small-frame bounds `len∈{1,2,4,8} × off∈[-1..9] × w∈{8,16,32,64}` plus `u64` wraparound offsets = 204 cases (33 valid, 143 invalid, 28 wraparound; 342 `E_FRAME_OOB` rejects with memory unchanged; 33 zero-uninit checks; 0 failures); alloc guards = 4 cases (3 rejects: `E_ALLOC_BOUNDS` ×2, `E_FRAME_CAP_EXCEEDED` ×1; 1 exact-boundary OK; 0 failures); ownership/taint guards = 8 cases / 8 rejects (`E_INVALID_FID` 3, `E_USE_AFTER_FREE` 2, `E_DOUBLE_FREE` 1, `E_TAINT_SECRET_ADDR` 2; 0 failures); budget guards = 12 cases (8 `E_BUDGET_EXHAUSTED` rejects with memory unchanged, 4 exact-boundary OK; 0 failures); total 228/228 cases, 0 failures; replay `TRACE_OFF == TRACE_ON` canonical bytes/hash identical. Embedded `boc_card` (`TENTATIVE / UNFIXED`, `mode=check`).
- **Statement:** frame/register/const-pool accesses are bounds-checked against declared caps; uninitialized or out-of-range access is fail-closed (reject/trap), never undefined read.
- **Preconditions (modeled frame domain):** live frame identity with declared `cap`/frame length; `ALLOC_FRAME` requires `0 < bytes <= cap` and `live_bytes + cap <= frame_cap`; budgets admit the step (`u_rem >= cost`, `s_rem >= 1`); access offset taint is `Public`.
- **Postcondition (OK):** `ALLOC_FRAME` zero-initializes all bytes, assigns a unique `fid`, and charges `alloc_base + tier_lat`; `LOAD`/`STORE` with `off >= 0` and `off + ceil(w/8) <= len` (exact `ℤ`) read/write little-endian `Rep(s,w)` bit-identically while untouched/unread bytes stay `0`; `DROP` frees the frame (`live_bytes -= cap`) and marks it dead.
- **Postcondition (fail-closed):** out-of-range/negative/partial-tail or `u64` wraparound offset => `E_FRAME_OOB`; `bytes == 0` or `bytes > cap` => `E_ALLOC_BOUNDS`; `live_bytes + cap > frame_cap` => `E_FRAME_CAP_EXCEEDED`; unknown `fid` => `E_INVALID_FID`; use-after-drop `LOAD`/`STORE` => `E_USE_AFTER_FREE`; double drop => `E_DOUBLE_FREE`; `Secret`-tainted offset => `E_TAINT_SECRET_ADDR`; budget shortfall => `E_BUDGET_EXHAUSTED` with memory/state unchanged.
- **Note:** the isolated `M9-L6` probe used `alloc_base=8, L1=4` whereas `M7-L4` / `des0-ref-0-m2-addendum.json` record `alloc=1, L1=3`; the verified bounds/cap/accounting invariants hold for all positive costs (recorded, not reconciled).

## Theorems / Corollaries
- **V2-T22 reconciliation note (non-mutating):** see `Qnv2/QIR2_RECON_v1_1.md` + `Qnv2/receipts/m14-recon-des0-1.qrec4` for canonical opcode/cost/tier reconciliation (M7-L4 opcode drift superseded by alias note; M7/M9 ALLOC_FRAME models both preserved as valid historical costs; M6 symmetric read/write residual preserved). No existing status/hash changed.

### Θ₁ — Structural Halting, `S_crit <= tau <= U`, Frame & Taint Safety

- **Status:** `RECEIPT_VERIFIED (M10-THETA1; CONDITIONAL des0-ref-0; COVERED_DOMAIN finite composition)`.
- **Depends on:** `L1, L2, L3, L4, L5, L6`.
- **Receipt (immutable archive):** `Qnv2/receipts/m10-theta1-composition.json` (13158 bytes; `sha3-384:dcb60806e259136aab920583f322088e2cde28418a942a5274ac5ef5f4cd18798bfea848fcb1507f03d16d9d915aad04`; `sha-256:3b76235da13b39cf025ee468f6c6b3e2d088703ebd7d8df7a1266067559bfdde`).
- **Active canonical (Qrecord v4, V2-T18):** `Qnv2/receipts/m10-theta1-composition.qrec4` (6926 bytes; `sha3-384:8542fda9f4f763c260961b1f8e977c72e7efb53ed64a138fbe344b3da66fb8218d0012cbc78afcdb7d84a5e98c927904`; `sha-256:a699a908d186aa32a96f0c141e75f0f97a8f90455804bcb1581b85b85194b891`; H=0 vs JSON).
- **COVERED_DOMAIN (declared finite composition):** 6/6 dependency receipts byte/hash exact; tentative `BOC_Card` `dcc_req` compatibility meet over `L₁–L₆` = `{alg_tag: sha3-384, calibration: uncalibrated, taint_strict: true, frame_cap_enforced: true, zero_uninit: true}` (15 card pairs, 0 conflicts; 64 finite binding vectors, 1 admissible / 63 rejected; 0 unsatisfied deps; `t_phys_proj` excluded from `H_pub`); serial trace sweep 2801 traces / 8401 runs (2801 exact-budget runs halt; 5600 one-unit deficit runs typed `E_BUDGET_EXHAUSTED`; 13539 exact executed steps incl. 2801 `HALT`); 400 fork-join pairs preserve `S_crit <= tau <= U`; 64 atomic boundary/zero-cost cases; 3 composed witness programs (all-lemma witness `U=tau=186, S_crit=13`; branchless non-interference pair identical trace/`Secret`; parallel join `(U,tau,S_crit)=(22,15,4)`); 22 fail-closed cases (state and `seal_reserve=800` unchanged); observation-only diagnostics `TRACE_OFF == TRACE_ON`; total 8977 cases / 154189 checks, 0 failures. Recorded discrepancy: `M9-L6` `alloc_base=8, L1=4` (ALLOC cost 12) vs `M7-L4` `ALLOC_FRAME=1` / `L1=3`; invariant holds for both positive costs (not reconciled).
- **Scope:** conditional composition theorem under `des0-ref-0` over the declared finite domain only; no global completeness claim and no unconditional promotion. `BOC_Card` remains `TENTATIVE / UNFIXED`; `K₁` remains `HYPOTHESIS`.
- **Claim (sketch):** for a validated program under finite budgets and fail-closed rules, execution halts by strict budget decrement and satisfies `S_crit <= tau <= U`, with frame/taint safety preserved.
- **V2-T22 reconciliation note (non-mutating):** see `Qnv2/QIR2_RECON_v1_1.md` + `Qnv2/receipts/m14-recon-des0-1.qrec4` for canonical opcode/cost/tier reconciliation (M7-L4 opcode drift superseded by alias note; M7/M9 ALLOC_FRAME models both preserved as valid historical costs; M6 symmetric read/write residual preserved). No existing status/hash changed.

### Θ₂ — Asymmetric Tier `Price_tier` & Crossover Laws

- **Status:** `RECEIPT_VERIFIED (M12-THETA2; CONDITIONAL des0-ref-0; COVERED_DOMAIN)`.
- **Evidence:** M2 bounded sweep (`0` counterexamples, 482 checks) for cold bypass, reuse/`Θ₂(2)` crossover, batching gain, codec win condition. Not a general proof.
- **Receipt (active canonical, Qrecord v4 / V2-T20):** `Qnv2/receipts/m12-theta2-price-tier.qrec4` (6212 bytes; `sha3-384:84b8150c2ce0601a8e1cc7832a4e4bcce7d1d7211274fd00abde5339707d5e5bf76bcb2714a37d42c5127b16f4626197`; `sha-256:7019d92297cd2731a83ba14a5bdc4d0bf038396062740836b8535524cb4342df`; schema `theta2-v1`; H=0; 221/221 matrix pass).
- **Scope note:** bounded finite sweep / COVERED_DOMAIN only on `des0-ref-0`; M2 historical cross-check (23670 B, sha3-384:50c791292a1aef8bc24afa817c4a5a58b653be78897f1b4f3819a0b4f7e7510e6e0f4646dfd567788cc145b96fd94812, 482 checks, 0 counterexamples) read-only; no general proof, no global completeness.

### Θ₃ — Finite Simulation Lemma (`SIMEMP` sufficiency only)

- **Status:** `RECEIPT_VERIFIED (M11-THETA3; SIMEMP sufficiency only; COVERED_DOMAIN)`.
- **Claim (sketch):** bounded finite simulation evidence (M3 QIR2->ELF64) supports sufficiency for declared cases only; no general proof and no global completeness claim.

- **Receipt (active canonical, Qrecord v4 / V2-T19):** `Qnv2/receipts/m11-theta3-sim.qrec4` (5097 bytes; `sha3-384:f87bc1bb743b788980235022901c43ccf9190012610e239a27ee22f23e403e59440c727ac4b5ad6b77a30eec12197862`; `sha-256:0c2b28740376cc90b9d6c49bd7effc1b432226400ea5976cda92578d15f6d728`; schema `theta3-v1`; H=0; 23/23 matrix pass).
- **Scope note:** bounded finite simulation / SIMEMP sufficiency only on `des0-ref-0` covered domain; no general proof, no global completeness claim.
- **V2-T23 M15-QIR2-EXT note (non-mutating):** reconciled ops `13..=22` simulation evidence recorded in `Qnv2/receipts/m15-qir2-ext-sim.qrec4` (schema `qir2ext-v1`, 7014 B, sha3-384:f59b9e80e334fc9cf167bd42600cde90f21d36da64c1097986be7ec244f4a008a4acf3679f6f537995b1a1d26774cb8a; 27/27 pass; COVERED_DOMAIN / SIMEMP sufficiency only). No existing status/hash changed.
### K₁ - Corollary: bounded hybrid AI DAG obeys `Θ₁`

- **Status:** `RECEIPT_VERIFIED (M13-K1; CONDITIONAL des0-ref-0; COVERED_DOMAIN)`.
- **Depends on:** `Θ₁` (and its lemma closure).
- **Claim (hypothesis):** a bounded hybrid AI DAG whose nodes obey the des0.1 checked-step contracts inherits bounded-halt/work/span/frame/taint safety obligations of `Θ₁` within its declared domain.
- **Receipt (active canonical, Qrecord v4 / V2-T21):** `Qnv2/receipts/m13-k1-hybrid-dag.qrec4` (4384 bytes; `sha3-384:6449f4bbf38fcde989d87e39fd9d3ccb5754b118e266f84af8423d22ba6bfa2b1ee0a7edf1c42de62e1d2e84afad49cb`; `sha-256:d2661358689968de6ae6efa35a4d86fe64d930a35164ab950e5fcec713698f9e`; schema `k1-v1`; H=0; 24/24 matrix pass).
- **Scope note:** bounded finite DAG sweep / COVERED_DOMAIN only on `des0-ref-0`; deterministic unverified proposal model (no live LLM/network); no general proof, no global completeness.
