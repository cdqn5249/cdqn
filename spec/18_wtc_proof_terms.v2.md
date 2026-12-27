# Spec 18 — `QNL\0WTC` Binary Proof-Term Encoding & Kernel Rules

- **File:** `spec/18_wtc_proof_terms.v2.md`
- **Version:** `v2`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,350` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/18_wtc_proof_terms.v1.md`
- **Depends On:** `spec/00_index.v2.md`, `spec/01_scope_and_epistemics.v2.md`, `spec/06_compiler_kernel_receipts.v2.md`, `spec/10_exposer_contract.v2.md`, `spec/11_qir_opcodes_and_widths.v2.md`, `spec/13_spec_logic_and_qm_rules.v1.md`, `spec/14_qfootprint_and_proof_metrics.v2.md`, `spec/19_qm_mod_pk_and_coupling.v1.md`

## 1. `QNL\0WTC` Payload Layout (Little-Endian)
Immediately follows the 19-byte header (`Spec 11 v2` §1: `magic=QNL\0WTC`, `version_u8=0x01`, `alg_id_u8`, `payload_len_u64`, `sig_len_u16`, `sig`):

1. **`flags_u8`:** bit `0` = `has_classical` (`1` iff any step uses `0x80–0x8F`); bit `1` = `is_counterexample`.
2. **`kernel_version_u32`:** pinned axiom/kernel revision (bound in `Spec 06 v2` cache keys).
3. **`claim_digest`:** `alg_id_u8 (1B) | len_u16 | digest[len]` of the proved target proposition.
4. **`hyp_count_u16` + `hyps[hyp_count]`:** explicit `Up_dep` assumptions/axioms (same length-prefixed digest encoding).
5. **`step_count_u32` + `steps[step_count]`:** sequential DAG of proof steps.

### Step Record Layout
`step_id_u32 | rule_tag_u8 | prem_count_u16 | premises[prem_count] (u32) | goal_len_u32 | goal_bytes | aux_len_u32 | aux_bytes`
- **Acyclicity invariant:** `step_id` equals array index `0..step_count-1`; every premise MUST satisfy `prem < step_id`.
- **Non-hashed exclusion:** `why=` prose and `#` comments are **never** stored inside `QNL\0WTC` (attached by `step_id` in optional sidecar metadata for `exposer`).

## 2. Closed `rule_tag_u8` Table (`Spec 13 v1` + `Spec 19 v1`)
- **Constructive (`0x01–0x18` — allowed for runtime/witness extraction):**
  - `0x01 hyp_ref` (cite hypothesis `i`), `0x02 refl` (`a = a`), `0x03 cong_subst` (congruence/substitution)
  - `0x04 imp_intro`, `0x05 imp_elim` (modus ponens)
  - `0x06 and_intro`, `0x07 and_elim` (`aux=0|1`)
  - `0x08 or_intro` (`aux=0|1`), `0x09 or_elim`
  - `0x0A forall_intro`, `0x0B forall_elim`
  - `0x0C exists_intro` (explicit witness), `0x0D exists_elim`
  - `0x0E nat_ind` (base `P(0)` + step `∀k. P(k)→P(k+1)`)
  - `0x0F finite_exhaust` (bounded check over finite type; `aux=case_count_u32`)
  - `0x10 lin_arith_cert` (non-negative Farkas/multiplier certificate — O(k) check, no SMT replay)
  - `0x11 rewrite_qbypass` (`rule_id` not in `rule_revoked`; purity/trap-free checked)
  - `0x12 apply_lemma` (references verified `@lemma` witness digest)
  - `0x13 quot_eq` (equivalence-class step, `Spec` layer only)
  - `0x14 limit_modulus` (constructive `ε–N` / `z–N` tail-bound certificate)
  - `0x15 mod_ring_eq` (`Spec 19` §2 canonical `ℤ/p^kℤ` equality; `aux=p_u64|k_u32`)
  - `0x16 hensel_lift` (`Spec 19` §4 simple-root lift `f'(r) ≢ 0 (mod p)`; `aux=p_u64|k_u32|inv_digest`)
  - `0x17 crt_recon` (`Spec 19` §4 pairwise-coprime CRT step; `aux=count_u16|moduli_bytes`)
  - `0x18 vp_ultrametric` (`Spec 19` §3 `v_p^k` / `|·|_p` strong triangle or mul bound; `aux=p_u64|k_u32`)
- **Explicit `[classical]` (`0x80–0x82` — pure `Prop` only, forbidden for runtime extraction):**
  - `0x80 lem` (`P ∨ ¬P`), `0x81 by_contra` (`(¬P → ⊥) → P`), `0x82 choice_duality` (tagged classical schema; see §3 rule 6).

## 3. Deterministic Kernel Verification Rules
1. Reject unknown `rule_tag`, trailing bytes, `prem ≥ step_id`, or any `rule_id` in `rule_revoked`.
2. Require `flags.has_classical == 1` iff at least one step has `rule_tag ∈ [0x80, 0x8F]` (no hidden classicality).
3. Reject any witness with `has_classical == 1` when used to justify runtime extraction (`SeriesDef`, `Qbypass`, or elided `checked` ops).
4. Final step `steps[step_count - 1].goal_bytes` must hash to `claim_digest` under the declared `alg_id`.
5. Record `(b(P), steps(P), has_classical, |hyps|)` directly for `Spec 14 v2` Pareto proof selection and `Spec 10 v2` `audit` sheets.
6. **`0x82 choice_duality` schema check (`v2`):** Reject empty `aux_bytes`. First byte of `aux_bytes` MUST be a known schema ID: `0x01` (Hahn–Banach extension/separation), `0x02` (compactness/Tychonoff), or `0x03` (dual-cone/minimax), followed by `prem_count ≥ 1` prior steps discharging its stated preconditions. Kernel does **not** replay ZFC/AC internally; it records `choice_duality(schema_id)` in `Up_dep` and surfaces it explicitly in `exposer` Honest Boundaries.

## Why We Do It This Way
- **Activate `0x15–0x18` (`v2` fix):** Promotes `Spec 19`'s reserved `Qm` tags into the closed `rule_tag_u8` table while keeping all modular/Hensel/CRT steps constructive (`0x01–0x7F`).
- **Explicit `0x82 choice_duality` schema (`v2` fix):** Prevents `0x82` from acting as an opaque escape hatch while honestly bounding what a linear-time kernel verifies (schema tag + precondition links + mandatory `[classical]` taint).
- **Retains `v1` guarantees:** Flat linear-time checkable proof terms, `has_classical` isolation, `lin_arith_cert` over opaque `omega`, and zero hashed prose.
