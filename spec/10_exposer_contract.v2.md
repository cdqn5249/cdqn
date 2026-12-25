# Spec 10 — Deterministic `exposer`, Per-`Qn` Card Metrics & Hash Persistence

- **File:** `spec/10_exposer_contract.v2.md`
- **Version:** `v2`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,200` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/10_exposer_contract.v1.md`
- **Depends On:** `spec/00_index.v2.md`, `spec/01_scope_and_epistemics.v2.md`, `spec/02_artifacts_and_qexpr.v4.md`, `spec/06_compiler_kernel_receipts.v2.md`, `spec/09_qir_primitives_and_explicitness.v1.md`, `spec/11_qir_opcodes_and_widths.v2.md`

## 1. Purpose & Non-AI Guarantee
The `qnlangc` **`exposer`** renders `qir`, per-`Qn` card metrics, `*.qnl.proof`, and `*.qnl.receipt` deterministically — zero LLM, zero hallucinated steps, no opaque tactic dumps. It sits as a peer pillar alongside builder, checker, and kernel.

## 2. Explicit Per-`Qn` Card Persistence Schema
Every `%id` statement in `qir` projects directly to one **per-`Qn` card** (no separate manifest file):

| Field | Persisted In `card_hash`? | Role |
| :--- | :--- | :--- |
| `op` | **Yes** | Canonical `qir:v1` opcode mnemonic |
| `val_type` | **Yes** | Explicit `: Type` signature |
| `up_deps` | **Yes** *(count + sorted)* | Incoming `%` `→_dep` edges (literals excluded) |
| `site`, `cap`, `fuel` | **Yes** | Expanded explicit values (`fuel=(steps,W,T,recovery,b_max,z_max)`) |
| `use_tpl` | No *(expanded first)* | Source provenance (`$tpl` or `inline`) for readability |
| `line` | No | 1-hop source span for diagnostics |
| `why=` / `#` comments | No | Non-verified author rationale / scratch notes |

- **Canonical `card_hash` framing:** `SHA3-256` (`alg_id=0x02`, or active allowlisted `alg_id`) over length-prefixed (`u64_le len | bytes`) sequence: `(op, val_type, up_deps_len, sorted up_deps..., site, cap, fuel)`.
- **Static vs. empirical separation:** Per-`Qn` cards persist **static declared budgets** (`fuel`, `site`, `cap`, `up_deps`). Measured silicon timing/bandwidth/energy (`[min, p50, max]`, `N`, `outcome`) persist strictly in **`*.qnl.receipt`** — never mixed silently into static card declarations.

## 3. Four Mandatory Sections of Every Exposure Sheet
1. **Claim, Preconditions & Evidence Tag:** Exact statement, `Up_dep` list, and unforgeable `Ev` tag. Raw `QNL:SRC:1` inputs **always** render `Ev: Unproved`.
2. **Rationale (`why=` Block — Tagged Non-Verified Prose):** Prints author `why=` note visually separated from verified fields; if absent, prints literally:
   `"automated decision step — no rationale note attached"`
3. **Per-`Qn` Card List / Step Tree & Counterexamples:** Canonical line per node (Stage-0 M5 format):
   `L<line> <id> : <type> = <op> | up_deps=[...] | use=<tpl|inline> | site=<...> cap=<...> fuel=<...> | sha3-256=0x<prefix>`
   (Paired with derivation steps, `witness_hash`, and linked counterexamples when witnesses exist.)
4. **Honest Boundaries Block:** Explicitly lists unproved islands (`TrustedRoot`/`Unproved`), computational assumptions (`λ`), `Measured` noise intervals, `Indeterminate` brackets, and Gödel/Richardson limits.

## 4. Two Deterministic Views & Future `Qnn` Boundary
- **`summary` (Beginner View):** Claim + `Ev`, `why=` rationale, node count, counterexample intuition, Honest Boundaries.
- **`audit` (PhD / Reviewer View):** Full `summary` plus every per-`Qn` card, `up_deps`, `card_hash`, witness steps, and `*.qnl.receipt` stats.
- **Future `Qnn` boundary:** Any neural explainer sits strictly downstream of this sheet and may never alter `Ev`, `card_hash`, preconditions, or Honest Boundaries.

## Why We Do It This Way
- **Explicit persisted `card_hash` table (`v2` fix):** Removes ambiguity over which per-`Qn` metric fields affect identity/cache invalidation vs. human provenance (`line`, `why=`, `use_tpl`).
- **Expand `use_tpl` before hashing (`v2` fix):** Renaming a template without changing resolved `(site, cap, fuel)` preserves semantic card identity.
- **Separate static `fuel` cards from empirical `*.qnl.receipt`s (`v2` fix):** Prevents declared budgets from masquerading as measured silicon timings.
- **Lock Stage-0 M5 `audit` format:** Keeps specification and working Rust implementation byte-aligned.
