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
- **Receipt:** `Qnv2/receipts/m4-l1-rep-closure.json` (3456 bytes; `sha3-384:064bb003972c65496d7a2539d20ff14f5b6a101b415b163ec96b4b3de4d005a504bfeac7d7300d2966485f8174fcc318`; `sha-256:103f09ed58919af8d97693b0f6f587d5246373803a40d40ac0ad168af14b1c52`).
- **COVERED_DOMAIN:** exhaustive `w∈{1,2,4}` over all `(a,b)∈Rep(s,w)^2 × {ADD,SUB,MUL} × {Unsigned,Signed}` = 1656/1656 cases (921 OK, 735 overflow, 0 failures); boundary matrix `w∈{8,16,32,64}` = 824/824 (0 failures) including explicit overflow probes; invalid-input rejects = 28/28 (0 failures); replay `TRACE_OFF == TRACE_ON` canonical bytes/hash identical.
- **Statement:** `Rep(Unsigned,w)=[0,2^w-1]`, `Rep(Signed,w)=[-2^(w-1),2^(w-1)-1]`.
- **Preconditions:** `a,b ∈ Rep(s,w)`; `op ∈ {ADD,SUB,MUL}`; budgets admit one step (`u_rem >= c_op`, `s_rem >= 1`, with `c_op=1` in M4-L1 probe).
- **Postcondition (OK):** let `v = a ⊙ b` in `ℤ` (`⊙ ∈ {+,-,*}`); if `v ∈ Rep(s,w)` then return `OK(v)` with `(ΔU,Δtau,ΔS)=(c_op,c_op,1)` and budgets decremented by 1.
- **Postcondition (overflow, fail-closed):** if `v ∉ Rep(s,w)` then fail closed with `E_WIDTH_OVERFLOW` record `{code,pc,op,expected=[lo,hi],observed=v,remedy:"widen w or split/check"}` and **no wrapped value**.
- **Postcondition (invalid input, fail-closed):** if input `a ∉ Rep(s,w)` or `b ∉ Rep(s,w)` then fail closed with `E_INPUT_OUT_OF_RANGE` (no arithmetic result).

### L₂ — Witnessed `DIV_EUC` Isolation

- **Status:** `PENDING_LEMMA_RECEIPT` (covered once in M2/M3, not yet exhaustively verified).
- **Statement (to verify):** for integers with divisor `b != 0`, `DIV_EUC` accepts only a witness `(q,r_euc)` satisfying `a == b*q + r_euc` and Euclidean remainder bounds; accepted result is deterministic and budget/accounting effects are explicit. Invalid witness/divisor/overflow is fail-closed (typed reject/trap, no silent quotient).

### L₃ — Monotone `MOVE` / Hold-Zero

- **Status:** `PENDING_LEMMA_RECEIPT`.
- **Statement (to verify):** `qn_move` is monotone and accumulating on `U`/`tau` (`U := U + delta`, `tau := tau + delta`, never reset); same-tier hold is zero-cost (`d(a,a)=0` / `hold=0`); tier costs are asymmetric and profile-bound.

### L₄ — Step-Level Work–Span & Strict Budget Decrement

- **Status:** `PENDING_LEMMA_RECEIPT`.
- **Statement (to verify):** every admitted step strictly decreases remaining budgets (`u_rem`, `s_rem`) by declared positive cost; replay with identical canonical inputs yields identical bytes/`H_pub`; observation-only diagnostics do not affect canonical result.

### L₅ — `Qcc` §5 Constant-Time Taint Non-Leakage

- **Status:** `PENDING_LEMMA_RECEIPT`.
- **Statement (to verify):** secret-tainted values MUST NOT influence `BR` condition or `LOAD` address/offset (gateway reject / fail-closed). Public-safe selection requires branchless/masked form; no timing/branch/address leakage path is accepted.

### L₆ — Frame Bounds & Zero-Uninit Safety

- **Status:** `PENDING_LEMMA_RECEIPT`.
- **Statement (to verify):** frame/register/const-pool accesses are bounds-checked against declared caps; uninitialized or out-of-range access is fail-closed (reject/trap), never undefined read.

## Theorems / Corollaries

### Θ₁ — Structural Halting, `S_crit <= tau <= U`, Frame & Taint Safety

- **Status:** `SKETCHED (awaits L₂–L₆)`.
- **Depends on:** `L1, L2, L3, L4, L5, L6`.
- **Claim (sketch):** for a validated program under finite budgets and fail-closed rules, execution halts by strict budget decrement and satisfies `S_crit <= tau <= U`, with frame/taint safety preserved.

### Θ₂ — Asymmetric Tier `Price_tier` & Crossover Laws

- **Status:** `0_COUNTEREXAMPLES (M2, 482 checks)`.
- **Evidence:** M2 bounded sweep (`0` counterexamples) for cold bypass, reuse/`Θ₂(2)` crossover, batching gain, codec win condition. Not a general proof.

### Θ₃ — Finite Simulation Lemma (`SIMEMP` sufficiency only)

- **Status:** `SKETCHED`.
- **Claim (sketch):** bounded finite simulation evidence (M3 QIR2->ELF64) supports sufficiency for declared cases only; no general proof and no global completeness claim.

### K₁ — Corollary: bounded hybrid AI DAG obeys `Θ₁`

- **Status:** `HYPOTHESIS`.
- **Depends on:** `Θ₁` (and its lemma closure).
- **Claim (hypothesis):** a bounded hybrid AI DAG whose nodes obey the des0.1 checked-step contracts inherits bounded-halt/work/span/frame/taint safety obligations of `Θ₁` within its declared domain.
