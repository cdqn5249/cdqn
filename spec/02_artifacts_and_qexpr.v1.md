# Spec 02 — Artifacts, Magic Headers, `Qexpr` & Notation Split

- **File:** `spec/02_artifacts_and_qexpr.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,050` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v1.md`, `spec/01_scope_and_epistemics.v1.md`

## 1. Artifact Namespace & Magic Headers (`.qn` Deprecated)
All Qn artifacts live under the clean `.qnl` prefix with explicit trailing role suffixes so `qnlangc *.qnl` matches **only** executable source:

| Pattern | Format | Magic Header | Role | Git / Mutability |
| :--- | :--- | :--- | :--- | :--- |
| `*.qnl` | UTF-8 `Qexpr` | `QNL\0SRC` | Executable source input | Human / Tracked |
| `*.qnl.profile` | Signed UTF-8 `Qexpr` | `QNL\0PRF` | Calibration, `u₀`, metrics, root caps | Generated / Signed |
| `*.qnl.receipt` | Signed UTF-8 `Qexpr` | `QNL\0RCP` | Pinned empirical run receipt | Append-only / Signed |
| `*.qnl.wal` | Binary WAL + CoW + CRC | `QNL\0WAL` | Durable crash checkpoint | Mutable / `.gitignore` |
| `*.qnl.ir` | Binary / canonical DAG | `QNL\0QIR` | Content-addressed cached `qir` | Cache / `.gitignore` |
| `*.qnl.proof` | Binary / canonical DAG | `QNL\0WTC` | Proof witness artifact | Cache / `.gitignore` |

- **Parser rule:** Extensions never confer trust. Parsers MUST verify the leading magic header, role tag, format version, and signature/hash (where required) before decoding; mismatches reject immediately.

## 2. `Qexpr` Canonical Form (1:1 with `qir`)
`*.qnl` uses **Quang Expressions (`Qexpr`)** — flat prefix node records with no infix precedence, no implicit casts, and no hidden macro sugar:

```text
%id = op(%a1, %a2, ...) [key: val, ...]
```

- **Example:**
  ```text
  %0 = const_rat(1, 3) [supp: {s0}]
  %1 = share(%0, {s0, s1, s2}) [cap: share, fuel: (W<=10, T<=4)]
  %2 = loop(8, %step_body) [durable: true]
  ```
- **Two-Layer Balance (`*.qnl` ⇄ `qir`):**
  1. **1:1 node ratio:** Each `Qexpr` statement maps to exactly one `qir` vertex (`|V(qir)| / |AST(*.qnl)| ≈ 1`).
  2. **Lossless round-trip:** `parse(Qexpr) ⇄ serialize(qir)` preserves graph structure and per-node card metadata without separate manifest files.
  3. **Explicit `→_dep` edges:** Positional arguments `%a1, %a2` define data-dependency edges directly.
  4. **Static loops:** `loop(N, body)` stays **1** static vertex (no unrolling blowup).
  5. **1-hop diagnostics:** Every `qnlangc` or kernel rejection points straight to one `Qexpr` line/span.
- **Per-Qn card (`[...]`):** Optional inline metadata block (`supp`, `cap`, `fuel`, `spec`, `durable`, `section`, `align`); omitted fields inherit scope defaults.
- **Human UI:** Views (math notation, pseudo-code, DAG diagram) are generated solely by a **deterministic pretty-printer** from `qir`.

## 3. Collision-Free Notation Split

| Layer | Concept | Notation |
| :--- | :--- | :--- |
| **`Qm` (Math)** | Sites / points in `(S, d)` | `x, y, w, s ∈ S` |
| **`Qm` (Math)** | Scalar Quang number | `q` (`u₀ = 1`, `u_z = β^(-z) · u₀`) |
| **`Qm` (Math)** | Objects / wires / shared indices | `X, Y`, `E_{x,y}(n)`, `Δ_A(n)` |
| **`Qm` (Math)** | Composition operators | `▷` (seq), `⊗` (parallel/tensor), `⊕` (direct sum) |
| **`Qm` (Math)** | Metric, diversity & spectral price | `d`, `γ`, `φ` |
| **`Qm` (Math)** | Dual places (ATG-style) | `\|·\|_∞` (zoom `z`), `\|·\|_p` (mod `p^k`) |
| **`qir` (IR)** | Graph card / vertex ID | `%0, %1, %2` |
| **Runtime / Net** | Hardware / PUF node identity | `id_a, id_r` (`pk_a`) |

## Why We Do It This Way
- **Dropped `.qn` extension:** `.qn` already collides with real languages/tooling (Quilon, Quon, ARM NEON `.qn` directive), and `.qnp`/`.qnc`/`.qnb` also collide. `.qnl` is clean; compound suffixes keep globs safe.
- **Magic headers over trusting extensions:** Prevents rename-spoofing attacks from feeding calibration data, receipts, or binary WALs into the source parser.
- **`Qexpr` over infix or Lisp S-expressions:** Prefix `op(...)` removes operator-precedence bugs and implicit coercions while avoiding deep paren-counting soup; one statement equals one `qir` vertex.
- **Keep `qir` instead of direct source-to-machine compilation:** Compiling straight to machine bytes removes the exact artifact needed for decidable checks, `→_dep` anchor cones, witness checking, and wire stripping.
- **Strict notation split:** Earlier drafts overloaded `Q0/Q1/Q2` for hardware IDs, IR vertices, and numeric ticks simultaneously. Separating `q`/`X`/`φ`, `%0`/`%1`, and `id_a` eliminates ambiguity between papers and compiler code.
- **Deterministic pretty-printer UI:** Ensures human views never hallucinate bounds, remainders, or `Indeterminate` intervals.
