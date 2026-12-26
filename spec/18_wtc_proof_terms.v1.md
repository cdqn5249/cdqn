# Spec 18 — `QNL\0WTC` Binary Proof-Term Encoding & Kernel Rules

- **File:** `spec/18_wtc_proof_terms.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,250` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v2.md`, `spec/01_scope_and_epistemics.v2.md`, `spec/06_compiler_kernel_receipts.v2.md`, `spec/10_exposer_contract.v2.md`, `spec/11_qir_opcodes_and_widths.v2.md`, `spec/13_spec_logic_and_qm_rules.v1.md`, `spec/14_qfootprint_and_proof_metrics.v2.md`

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

## 2. Closed `rule_tag_u8` Table (`Spec 13 v1`)
- **Constructive (`0x01–0x14` — allowed for runtime/witness extraction):**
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
- **Explicit `[classical]` (`0x80–0x82` — pure `Prop` only, forbidden for runtime extraction):**
  - `0x80 lem` (`P ∨ ¬P`), `0x81 by_contra` (`(¬P → ⊥) → P`), `0x82 choice_duality` (Hahn–Banach / compactness for `Qm` `φ` existence)

## 3. Deterministic Kernel Verification Rules
1. Reject unknown `rule_tag`, trailing bytes, `prem ≥ step_id`, or any `rule_id` in `rule_revoked`.
2. Require `flags.has_classical == 1` iff at least one step has `rule_tag ∈ [0x80, 0x8F]` (no hidden classicality).
3. Reject any witness with `has_classical == 1` when used to justify runtime extraction (`SeriesDef`, `Qbypass`, or elided `checked` ops).
4. Final step `steps[step_count - 1].goal_bytes` must hash to `claim_digest` under the declared `alg_id`.
5. Record `(b(P), steps(P), has_classical, |hyps|)` directly for `Spec 14 v2` Pareto proof selection and `Spec 10 v2` `audit` sheets.

## Why We Do It This Way
- **Linear-time checkable proof terms:** Strategies and provers stay untrusted; the kernel verifies flat `step_id`-ordered records in one deterministic pass without embedding an SMT solver or Lean runtime.
- **Explicit `has_classical` bit:** Enforces `Spec 13`'s separation so non-constructive `¬¬∃` proofs never silently justify executable code.
- **Checkable `lin_arith_cert` over opaque `omega`:** Turns automated arithmetic solving into small, independently verifiable coefficient certificates.
- **Shared format for `Qbypass`, `Qreuse`, and `Qm` theorems:** Lets `kernel.rs` move beyond hardcoded rule strings while feeding `exposer` step trees directly.
