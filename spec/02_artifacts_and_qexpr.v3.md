# Spec 02 — Artifacts, Magic Headers, Strict `Qexpr` & Notation Split

- **File:** `spec/02_artifacts_and_qexpr.v3.md`
- **Version:** `v3`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,300` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/02_artifacts_and_qexpr.v2.md`
- **Depends On:** `spec/00_index.v2.md`, `spec/01_scope_and_epistemics.v2.md`, `spec/09_qir_primitives_and_explicitness.v1.md`

## 1. Artifact Namespace, Printable vs. Binary Headers & Record Signing
All Qn artifacts live under `.qnl` with explicit trailing suffixes (`.qn` deprecated):

| Pattern | Format | Leading Header | Signing Model | Git / Mutability |
| :--- | :--- | :--- | :--- | :--- |
| `*.qnl` | UTF-8 `Qexpr` | `QNL:SRC:1\n` | Unsigned (repo-tracked) | Human / Tracked |
| `*.qnl.profile` | UTF-8 `Qexpr` | `QNL:PRF:1 alg=<id> sig=<hex>\n` | Whole-file signature | Generated / Signed |
| `*.qnl.receipt` | UTF-8 `Qexpr` | `QNL:RCP:1\n` + per-record framing | **Per-record hash-chain + sig** | Append-only / Signed |
| `*.qnl.wal` | Binary WAL+CoW | `QNL\0WAL` + binary header | Per-record MAC/sig + CoW root | Mutable / `.gitignore` |
| `*.qnl.ir` | Binary DAG | `QNL\0QIR` + binary header | `alg_id ∥ digest` | Cache / `.gitignore` |
| `*.qnl.proof` | Binary DAG | `QNL\0WTC` + binary header | `alg_id ∥ digest` | Cache / `.gitignore` |

- **Binary header layout (little-endian):** `magic[7] | version_u8 | alg_id_u8 | payload_len_u64 | sig_len_u16 | sig[sig_len] | payload[payload_len]`.
- **Append-only receipt record:** Each `*.qnl.receipt` entry carries `record_id`, `prev_record_digest`, `alg_id`, `sig`, and its `Qexpr` payload, so appending never invalidates earlier records.
- **Parser rule:** Extensions never confer trust. Verify header, role tag, version, `alg_id` allowlist, and digest/signature before decoding; mismatches reject immediately.

## 2. Strict Explicit `Qexpr` Canonical Grammar (1:1 with `qir`)
Flat prefix records with **zero implicity** (no infix precedence, no implicit casts, no hidden macros, no silent default inheritance, no ambient tokens):

- **Statement:** `%id1, %id2, ... = op(arg1, arg2, ...) [key: val, ...]`
  - Arguments starting with `%` (`%a`) emit explicit **`→_dep`** edges; literals/sets (`1`, `3`, `{s0, s1}`) emit **no** `→_dep` edge.
  - Required card keys (`val`, `supp`, `cap`, `fuel`) MUST appear explicitly on every node (or via explicit `use: @tpl_id`, materialized in `qir`).
  - State/control tokens (`δ`, `τ`, `Caps`, `F`) are passed and returned explicitly (e.g., `%v, %d2 = mmio_read(%h, %d1) [...]`).
- **Explicit templates (replaces silent `scope` inheritance):** `template @tpl_id [supp: {s0}, cap: ..., fuel: ...]` — referenced only via explicit `use: @tpl_id`.
- **Core structural forms:**
  - `fn @name(params) -> ret_types [fuel: ...] { ... }` and `%r = call @name(args)` (opaque caching boundary).
  - `%L = loop(N, idx: %i, state: %s = %init) { ... } [durable: bool]` (1 static `qir` vertex; acyclic body region).
  - `%m = match(%v) { CaseA(x) => ..., Indeterminate(b) => ... }` (exhaustive explicit arms on `Variant`/`Bool3`).
  - `Tensor[T, shape]` ops (`index`, `slice`, `contract`) and explicit `%x2 = refine(%x1, target_z, %f)` for `ExactReal`.
- **Card keys:** `val`, `supp`, `cap`, `fuel`, `tau`, `spec`, `durable`, `section`, `align`, `prec`, `use`.
- **Unforgeable `Ev` rule:** Untrusted `*.qnl` source files **MUST NOT** carry `ev:` tags; parsers reject any `ev:` key in `QNL:SRC:1`. `Ev` is emitted solely by the kernel/runner.
- **Canonical round-trip:** `parse(Qexpr) ⇄ serialize(qir)` is lossless at canonical IR level (explicit `use:` templates expanded deterministically; source line/span tables kept separately for 1-hop diagnostics).

## 3. Collision-Free Notation Split

| Layer | Concept | Notation |
| :--- | :--- | :--- |
| **`Qm` (Math)** | Sites / points in `(S, d)` | `x, y, w, s ∈ S` |
| **`Qm` (Math)** | Scalar Quang number | `q` (`u₀ = 1`, `u_z = β^(-z) · u₀`) |
| **`Qm` (Math)** | Objects / 2-site wire / shared object | `X, Y`, `E_{x,y}(X)` (wire `x→y`), `Δ_A(X)` |
| **`Qm` (Math)** | Composition operators | `▷` (seq), `⊗` (parallel/tensor), `⊕` (direct sum) |
| **`Qm` (Math)** | Metric, diversity & spectral price | `d`, `γ`, `φ` |
| **`Qm` (Math)** | Dual places (ATG-style) | `\|·\|_∞` (zoom `z`), `\|·\|_p` (mod `p^k`) |
| **`qir` (IR)** | Graph card / vertex ID | `%0, %1, %2` |
| **Runtime / Net** | Hardware / PUF node identity | `id_a, id_r` (`pk_a`) |

## Why We Do It This Way
- **Replace silent `scope` inheritance with explicit `template`/`use:` (`v3` fix):** Removes the last implicit behavior noted after Spec 09 while keeping boilerplate manageable and explicitly visible in `qir`.
- **Explicit token threading & `fn`/`loop`/`match`/`Tensor`/`refine` (`v3` fix):** Aligns `Qexpr` grammar directly with Spec 09's 4 `qir:v1` primitives and zero-implicity contract.
- **Retains all `v2` fixes:** Printable UTF-8 headers (text git-diff safe), binary header layout, per-record `*.qnl.receipt` signing, banned source `ev:`, `%` vs. literal arg split, and collision-free notation.
