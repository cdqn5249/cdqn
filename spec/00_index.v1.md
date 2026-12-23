# Spec 00 — Master Index, Naming & Token-Limit Versioning

- **File:** `spec/00_index.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~950` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `logs/PREAMBLE.md`

## 1. File Naming Convention
Every specification file follows:

`spec/<NN>[a-z]_<snake_slug>.v<M>.md`

- `<NN>`: two-digit domain slot (`00`–`99`), fixed ordering for fast search.
- `[a-z]`: optional split suffix (`a`, `b`, `c`, ...) used only when one topic exceeds the token limit and splits into parts.
- `<snake_slug>`: short lowercase identifier (1–3 words).
- `v<M>`: integer version starting at `v1` (immutable once superseded).

## 2. Token-Limit Versioning Policy
To keep every doc readable in one pass by low-context tools and fast to search:
- **Hard cap per file:** **1,500 tokens** (proxy when no tokenizer is available: **6,000 characters** or **180 lines**, whichever comes first).
- **On overflow or semantic change:**
  1. **Semantic update (same scope):** Create `<NN>_<slug>.v<M+1>.md`. Do not overwrite `.v<M>.md`; change the old file header to `Status: ARCHIVED (superseded by v<M+1>)` and update this index.
  2. **Scope split (too much detail):** Split into `<NN>a_<slug>.v1.md`, `<NN>b_<slug>.v1.md` (each `<= 1,500` tokens), archive the monolithic file, and register both parts below.
- **Required sections in every spec file:**
  1. Metadata header (`File`, `Version`, `Status`, `Visibility`, `Est. Tokens`, `Supersedes`, `Depends On`).
  2. Concise normative specification (no prose filler).
  3. **`## Why We Do It This Way`** (design rationale, real-world traps avoided, rejected alternatives).

## 3. Visibility Policy (Push vs. Local-Only)
- **`PUBLIC` (push to live GitHub):** Specs for naming/versioning, epistemics, `*.qnl` formats and magic headers, `Qexpr` grammar, carrier/numeric/type/axiom rules, halting/resume contracts, compiler/kernel/receipt schemas, and target-layer low-level primitives. Establishes timestamped prior art and lineage under `LICENSE.md`.
- **`LOCAL` (gitignored, never push):** `logs/CHAT_BOOT.md`, real machine calibration files containing hardware identifiers or PUF data, secrets/keys, raw private benchmarks, and unverified draft crypto parameters or patent-sensitive math notes pending owner review.

## 4. Planned Spec Map

| File | Scope | Visibility | Status |
| :--- | :--- | :--- | :--- |
| `00_index.v1.md` | Index, naming, token-limit versioning, visibility | `PUBLIC` | `ACTIVE` |
| `01_scope_and_epistemics.v1.md` | Formal Code vs. Applied Maths (`Qm`) vs. `Measured`/`Grounded` | `PUBLIC` | `PLANNED` |
| `02_artifacts_and_qexpr.v1.md` | `*.qnl` suffixes, magic headers, `Qexpr` 1:1 grammar, notation split | `PUBLIC` | `PLANNED` |
| `03_carrier_and_numerics.v1.md` | Unit `I`, sign rules, `d`/`γ`, `≺` vs `→_dep`, `Scale`/`Rat`/`ExactReal`/`Mod` | `PUBLIC` | `PLANNED` |
| `04_types_and_axioms.v1.md` | 5-axis graded linear type, decidability split, `A1–A9`, derived bounds | `PUBLIC` | `PLANNED` |
| `05_halting_and_resume.v1.md` | Fuel `F`, Gödel boundary, `*.qnl.wal` durable checkpoint/replay | `PUBLIC` | `PLANNED` |
| `06_compiler_kernel_receipts.v1.md` | `qnlangc`, witness kernel, opaque caching, dialects, `*.qnl.receipt` | `PUBLIC` | `PLANNED` |
| `07_low_level_primitives.v1.md` | 6 target-layer primitives below `A1–A9` (MMIO, DMA, atomics, `asm`, `reactor`, `mcu`) | `PUBLIC` | `PLANNED` |
| `08_security_and_wire.v1.md` | Wire envelopes, `PRF` dedup, threshold boundary, crypto assumptions | `LOCAL` (until reviewed) | `PLANNED` |

## Why We Do It This Way
- **Fixed 1,500-token cap (with char/line proxy):** Large monolithic specs degrade retrieval and reasoning quality on small free models and waste context in high-context chats. A char/line proxy lets local tooling check size without installing a tokenizer.
- **Immutable `v<M>` files + explicit `Status: ARCHIVED`:** Prevents silent drift and broken references between code, logs, proofs, and older tasks. Agents can filter straight to `ACTIVE` rows in this index.
- **Mandatory `"Why We Do It This Way"` section:** Stops future models/contributors from re-introducing already rejected flaws (e.g., `.qn` extension collisions, `QN_AGENT.md` premature bloat, mixing causal order `≺` with data dependency `→_dep`, or promoting empirical receipts to `∀` proofs).
- **Explicit `PUBLIC` vs. `LOCAL` tags:** Removes guesswork during pushes so private host calibration, secrets, and sensitive drafts never leak to the public repo.
- **One task per spec file:** Keeps git history clean, diffs reviewable, and OpenCode retries isolated to a single file.
