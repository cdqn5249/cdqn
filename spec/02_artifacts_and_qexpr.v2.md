# Spec 02 — Artifacts, Magic Headers, `Qexpr` & Notation Split

- **File:** `spec/02_artifacts_and_qexpr.v2.md`
- **Version:** `v2`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,250` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/02_artifacts_and_qexpr.v1.md`
- **Depends On:** `spec/00_index.v2.md`, `spec/01_scope_and_epistemics.v2.md`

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
- **Parser rule:** Extensions never confer trust. Parsers MUST verify header, role tag, version, `alg_id` allowlist, and digest/signature before decoding; mismatches reject immediately.

## 2. `Qexpr` Canonical Grammar & IR Round-Trip
`*.qnl` uses flat prefix records (no infix precedence, no implicit casts, no hidden macros):

- **Statement:** `%id = op(arg1, arg2, ...) [key: val, ...]`
  - Arguments starting with `%` (`%a`) emit explicit **`→_dep`** data-dependency edges.
  - Literals/sets (`1`, `3`, `{s0, s1}`) are static parameters and emit **no** `→_dep` edge.
- **Scope block:** `scope name [supp: {s0}, fuel: ...] { ... }` defines inheritable defaults for child records.
- **Static loop block:** `%L = loop(N, idx: %i, state: %s = %init) { ... } [durable: true]` keeps `%L` as **1** static `qir` vertex holding a local acyclic body region, loop index `%i`, and loop-carried state `%s` (no unrolling blowup).
- **Card keys:** `val`, `supp`, `cap`, `fuel`, `tau`, `spec`, `durable`, `section`, `align`, `prec` (for explicit `≺` ordering edges where needed).
- **Unforgeable `Ev` rule:** Untrusted `*.qnl` source files **MUST NOT** carry `Ev` tags (`Proved`/`Measured`/`Grounded`); parsers reject any `ev:` key in `QNL:SRC:1` inputs. `Ev` is emitted solely by the kernel/runner into `*.qnl.ir` / `*.qnl.proof` / `*.qnl.receipt`.
- **Canonical round-trip:** `parse(Qexpr) ⇄ serialize(qir)` is lossless at the **canonical IR level** (materializing inherited scope defaults explicitly; 1-hop diagnostics retain source line/span tables separately from semantic equality).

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
- **Printable UTF-8 headers (`v2` fix):** Raw NUL (`\0`) bytes in `v1` text files make `git diff` and editors treat `*.qnl` source as binary; reserving `\0` strictly for binary formats fixes human reviewability.
- **Concrete header framing + per-record receipt signing (`v2` fix):** A single leading file signature conflicts with append-only `*.qnl.receipt` writes; fixed binary widths remove parser ambiguity.
- **Explicit `%` vs. literal args, `loop`/`scope` blocks, and banning source `ev:` (`v2` fix):** Closes the `v1` round-trip, loop-state, and `Ev`-forgery gaps while preserving 1-vertex static loops.
- **Consistent `Δ_A(X)` / `E_{x,y}(X)` notation (`v2` fix):** Eliminates unused `E_{x,y}(n)` and matches Spec 04's object notation.
