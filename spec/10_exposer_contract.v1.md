# Spec 10 — Deterministic `exposer` Contract & Non-Hashed Rationale (`why:`)

- **File:** `spec/10_exposer_contract.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,150` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v2.md`, `spec/01_scope_and_epistemics.v2.md`, `spec/02_artifacts_and_qexpr.v3.md`, `spec/06_compiler_kernel_receipts.v2.md`, `spec/09_qir_primitives_and_explicitness.v1.md`

## 1. Purpose & Non-AI Guarantee
The `qnlangc` **`exposer`** renders `qir`, `*.qnl.proof`, and `*.qnl.receipt` into readable mathematical/engineering sheets **deterministically** — zero LLM, zero hallucinated steps, and no opaque tactic dumps. It sits as a peer pillar alongside builder, checker, and kernel.

## 2. Four Mandatory Sections of Every Exposure Sheet
1. **Claim, Preconditions & Evidence Tag:** Exact formal statement, required preconditions, upstream `Up_dep` list, and unforgeable `Ev` tag (`Proved | Measured | Grounded | TrustedRoot(id_set) | Unproved | Refuted`).
2. **Rationale (`why:` Block — Tagged Non-Verified Prose):** Displays the author-written `why:` intuition/strategy note if present. **Mandatory fallback:** if absent (e.g., an automated decision step), print literally:
   `"automated decision step — no rationale note attached"`
   Never invent, infer, or paraphrase missing intuition.
3. **Structured Step Tree & Linked Counterexamples:** Lamport-style numbered steps (`step_id`, `rule_id`, `LHS → RHS`, `witness_hash`, explicit `rewrite`/`apply_lemma`/`refine` traces), paired with optional **verified counterexample links** showing *which failure occurs* when a precondition is dropped (e.g., contention span violation, `ExactReal` width-1 boundary failure, seam-only quorum failure).
4. **Honest Boundaries Block:** Explicitly enumerates what is **not** established: `TrustedRoot`/`Unproved` islands, computational assumptions in `λ`, `Measured` noise (`N`, `[min, max]`, `p50`, `p99`), `Bool3::Indeterminate` brackets, and Gödel/Richardson limits.

## 3. Metadata Hygiene & Hash Exclusion (`why:` Field)
- `why:` text and human display labels are **non-normative** and **strictly excluded** from semantic `decl_qir` hashes, `Up_dep` cache keys (Spec 06 v2), and `*.qnl.proof` witnesses. Improving prose clarity never invalidates proofs.
- Because `why:` is unverified prose, the `exposer` MUST visually separate it from kernel-verified claims, steps, and `Ev` tags so misleading author prose can never masquerade as a checked proof.
- Counterexample references (`counterexample: @id`) **are** checked declarations when tagged `Proved` (so linked counterexamples remain truthful, not hand-waved).

## 4. Two Deterministic Views (Same Source Data)
- **`summary` (Beginner / Onboarding View):** Claim + `Ev` tag, `why:` rationale, plain-format counterexample intuition, and Honest Boundaries (collapses dense witness hashes and inner steps).
- **`audit` (PhD / Reviewer View):** Full claim, complete step tree with exact `rule_id` and `witness_hash`, `Up_dep` digests, `*.qnl.receipt` context/statistics, counterexample proofs, and Honest Boundaries.

## 5. Boundary for Future `Qnn` Explainers
Any future neural/LLM explainer is **strictly downstream** of the deterministic `exposer` sheet: it may rephrase examples or analogies, never add/remove preconditions, alter `Ev` tags, rewrite step IDs, or hide Honest Boundaries.

## Why We Do It This Way
- **Beat both opaque tactics and AI slop:** Raw proof scripts hide the reasoning behind compressed tactics; LLM summaries fabricate steps detached from the checked witness. Deterministic structured rendering exposes exact verified steps plus human-written rationale.
- **Exclude `why:` from proof hashes:** Prevents wording edits from causing needless cache churn across `Up_dep` proofs.
- **Explicit visual separation of unverified prose:** Prevents a buggy or outdated `why:` comment from looking kernel-verified.
- **Verified counterexamples explain *why* preconditions exist:** Knowing what breaks without a precondition (e.g., width-1 boundary failure) communicates deeper understanding to both beginners and PhDs than repeating the proof alone.
- **Honest fallback when rationale is missing:** Forces transparency about opaque solver steps instead of pretending intuition exists.
