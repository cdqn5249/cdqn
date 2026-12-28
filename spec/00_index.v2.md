# Spec 00 — Master Index, Naming & Token-Limit Versioning

- **File:** `spec/00_index.v2.md`
- **Version:** `v2`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,050` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/00_index.v1.md`
- **Depends On:** `none` *(workflow rules live in repo `logs/PREAMBLE.md`, not a normative spec dependency)*

## 1. File Naming Convention
Every specification file follows:

`spec/<NN>[a-z]_<snake_slug>.v<M>.md`

- `<NN>`: two-digit domain slot (`00`–`99`).
- `[a-z]`: optional split suffix (`a`, `b`, ...) when a topic exceeds the token limit.
- `<snake_slug>`: lowercase identifier (1–3 words).
- `v<M>`: positive integer version starting at `v1`.

## 2. Token-Limit Versioning & Strict Immutability
- **Hard cap per file:** **1,500 tokens** (proxy: **6,000 characters** or **180 lines**, whichever comes first).
- **Strict immutability rule:** Published `.v<M>.md` files are **never edited in place** (including their header). When superseded:
  1. Create `<NN>_<slug>.v<M+1>.md` with `Supersedes: spec/<NN>_<slug>.v<M>.md`.
  2. Mark the old file `ARCHIVED` **solely in this index table** (preserves exact content hashes of all historical versions).
- **On overflow:** Split into `<NN>a_<slug>.v1.md`, `<NN>b_<slug>.v1.md` (each `<= 1,500` tokens) and register both below.
- **Required sections in every spec file:** Metadata header, concise normative spec, and **`## Why We Do It This Way`**.

## 3. Visibility & Dependency Hygiene Policy
- **`PUBLIC`:** Core architecture, syntax, numeric/type/axiom rules, halting/resume, compiler/kernel/receipt schemas, and target-layer primitives.
- **`LOCAL` (gitignored):** `logs/CHAT_BOOT.md`, `review/`, real host/PUF calibration files, secrets/keys, and draft security/wire specs awaiting publication review.
- **No dangling `PUBLIC → LOCAL` normative dependencies:** A `PUBLIC` spec must be semantically self-contained without requiring any `LOCAL` file. References to `LOCAL` files are permitted only as *optional/non-normative* notes or clearly isolated extension slots.

## 4. Specification Registry

| Active File | Scope | Visibility | Status | Archived Versions |
| :--- | :--- | :--- | :--- | :--- |
| `00_index.v2.md` | Index, naming, immutability, visibility, dep hygiene | `PUBLIC` | `ACTIVE` | `00_index.v1.md` |
| 01_scope_and_epistemics.v2.md | Formal Code vs. Qm vs. Measured/Grounded (complete table, refutation) | PUBLIC | ACTIVE | 01_scope_and_epistemics.v1.md |
| 02_artifacts_and_qexpr.v4.md | *.qnl suffixes, headers, bijective 1:1 zero-overloading Qexpr, notation | PUBLIC | ACTIVE | 02_artifacts_and_qexpr.v1.md, 02_artifacts_and_qexpr.v2.md, 02_artifacts_and_qexpr.v3.md |
| 03_carrier_and_numerics.v2.md | Unit I, sign rules, subadditive γ, W floor, happens-before ≺, Scaled/Rat/ExactReal/Mod | PUBLIC | ACTIVE | 03_carrier_and_numerics.v1.md |
| 04_types_and_axioms.v3.md | 5-axis type, classified A1–A9 (axiom/def/thm/hyp/rule/assump), bounds | PUBLIC | ACTIVE | 04_types_and_axioms.v1.md, 04_types_and_axioms.v2.md |
| 05_halting_and_resume.v2.md | Fuel split, traps, Gödel premise, authenticated *.qnl.wal resume | PUBLIC | ACTIVE | 05_halting_and_resume.v1.md |
| 06_compiler_kernel_receipts.v2.md | qnlangc, Up_dep cache key, dialect TCBs, trust-bound *.qnl.receipt | PUBLIC | ACTIVE | 06_compiler_kernel_receipts.v1.md |
| 07_low_level_primitives.v2.md | 6 target primitives below A1-A9 (hardened MMIO/DMA/atomics/taint/mcu) | PUBLIC | ACTIVE | 07_low_level_primitives.v1.md |
| 08_security_and_wire.v2.md | Optional wire/QCC extension (quorum fix, transcript KDF, allowlist) | LOCAL | ACTIVE (LOCAL) | 08_security_and_wire.v1.md |
| 09_qir_primitives_and_explicitness.v1.md | 4 qir:v1 primitives, zero-implicity rule, open Qbypass/Qreuse contracts | PUBLIC | ACTIVE | — |
| 10_exposer_contract.v2.md | Deterministic exposer, per-Qn card metric persistence, hash framing | PUBLIC | ACTIVE | 10_exposer_contract.v1.md |
| `11_qir_opcodes_and_widths.v3.md` | qir:v1 opcodes (0x01–0x15, 0x20–0x2B, 0x30–0x33, 0xF0–0xF5), alg_id, revocation, vectors | PUBLIC | ACTIVE | 11_qir_opcodes_and_widths.v1.md, 11_qir_opcodes_and_widths.v2.md |
| 12_symexpr_and_constructive_reals.v1.md | Closed SymExpr AST, proved e/pi/sqrt bounds, safe interval ops, refine | PUBLIC | ACTIVE | — |
| 13_spec_logic_and_qm_rules.v1.md | Constructive/classical Spec logic, limits, prime conventions, Qm phi laws | PUBLIC | ACTIVE | — |
| 14_qfootprint_and_proof_metrics.v2.md | Domain-general Qfootprint (workflows/SoC/Qnn/proofs) & proof-path metrics | PUBLIC | ACTIVE | 14_qfootprint_and_proof_metrics.v1.md |
| 15_modules_imports_and_packages.v1.md | Hash-pinned import, cap_grant, acyclic modules, QNL:PKG:1, scope/view axes | PUBLIC | ACTIVE | — |
| `16_qir_binary_and_host_io.v2.md` | QNL\0QIR binary layout, Mod pool encoding, Bytes<N>, host I/O 0x30–0x33, non-replay rule | PUBLIC | ACTIVE | 16_qir_binary_and_host_io.v1.md |
| `17_opcode_type_signatures.v2.md` | Exact qir:v1 signatures (incl. proj, Mod[p,k] 0x22–0x2B), linearity, dual-path parity | PUBLIC | ACTIVE | 17_opcode_type_signatures.v1.md |
| `18_wtc_proof_terms.v2.md` | QNL\0WTC binary proof-term layout, rule_tag 0x01–0x18 & 0x80–0x82, 0x82 schema | PUBLIC | ACTIVE | 18_wtc_proof_terms.v1.md |
| `19_qm_mod_pk_and_coupling.v1.md` | Qm Mod[p,k] ring, v_p/|·|_p, Hensel/CRT, (z, p^k) coupling, WTC 0x15–0x18 | PUBLIC | ACTIVE | — |
| `20_non_replayable_temporal_fuel.v1.md` | Non-replayable τ, monotonic Fuel/F_spent, anti-replay receipts, timing boundary | PUBLIC | ACTIVE | — |

## Why We Do It This Way
- **Never edit superseded `.v<M>.md` headers (`v2` fix):** In-place edits to mark `ARCHIVED` mutate historical content hashes and break audit/proof references. Keeping archive state strictly inside `00_index` preserves true file immutability.
- **No hard `PUBLIC → LOCAL` dependencies (`v2` fix):** External readers and public verifiers cannot inspect gitignored files; keeping `PUBLIC` specs self-contained avoids broken links and hidden semantics.
- **Standardized `Scaled` naming (`v2` fix):** Replaces mixed `Scale`/`Scaled` references across specs.
- **1,500-token cap + `"Why We Do It This Way"`:** Keeps every doc single-pass readable for small tools and prevents re-introducing already rejected flaws.
