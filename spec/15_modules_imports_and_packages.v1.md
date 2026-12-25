# Spec 15 — Modules, Hash-Pinned `import`, Packages & Scope/View Axes

- **File:** `spec/15_modules_imports_and_packages.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,200` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v2.md`, `spec/02_artifacts_and_qexpr.v4.md`, `spec/04_types_and_axioms.v2.md`, `spec/06_compiler_kernel_receipts.v2.md`, `spec/10_exposer_contract.v1.md`, `spec/11_qir_opcodes_and_widths.v2.md`, `spec/13_spec_logic_and_qm_rules.v1.md`

## 1. Explicit Hash-Pinned `import` (Zero Ambient Paths)
Every cross-file dependency uses the bijective `02-v4` sigil rules (no `PATH`, no `node_modules` resolution, no silent namespace merging):

`import $reals = "lib/reals.qnl" [alg=sha3-256, digest=0x..., cap_grant=(none)]`

- **Explicit alias:** Imported declarations are called solely via `$reals.sym` (prevents shadowing and synonym collisions).
- **Content pinning:** `alg` must sit in `*.qnl.profile`'s allowlist (`Spec 11 v2`). A 1-byte mismatch rejects immediately with `Err(ImportDigestMismatch)`.
- **Path confinement:** Relative paths must stay inside the workspace/lock root (reject `..` escapes).
- **Capability attenuation (`A8`):** Effective capabilities granted to the imported module are `cap_grant ∩ profile_caps`. Any op inside the imported module exceeding `cap_grant` rejects with `Err(CapabilityDenied)`.

## 2. Pure Module Semantics & Acyclic DAG
- **Declarations only:** Modules contain only `fn`, `template`, and `lemma` definitions — **zero mutable global variables** and **zero top-level executable `init()` side effects**.
- **Explicit export:** Only symbols declared `export fn` / `export template` / `export lemma` are visible to importers; all others stay module-private.
- **Acyclic module graph:** Circular imports between `*.qnl` files are rejected unconditionally with `Err(CyclicImport)`.
- **Per-declaration opaque caching:** Imported symbols integrate directly into Spec 06 v2 `Up_dep` cache keys (hash includes transitive imported declaration digests) for early cutoff across packages.

## 3. Package Lockfile (`pkg.qnl.lock`, Header `QNL:PKG:1`)
Printable UTF-8 header: `QNL:PKG:1 alg=<id> sig=<hex>\n` (or unsigned during dev).
- Every entry pins exact fields: `(pkg_id, exact_version, source, alg_id, digest, license_lineage, parent_url)`.
- Floating version ranges (`^`, `*`, `latest`) are rejected unconditionally.
- `license_lineage` and `parent_url` preserve downstream attribution and open-core lineage metadata required by `LICENSE.md` across derived packages.

## 4. Local vs. Global, Tactic vs. Strategy & Small vs. Big Views

| Axis | Local / Small / Atomic | Global / Big / Plan |
| :--- | :--- | :--- |
| **State & Scope** | `%id` SSA values, `site=@(s0)` (`A5`), core-local `irq_off`, local `Qfootprint`. | No mutable globals; global state lives only in `*.qnl.profile`, `≺`, `share`, `OpaqueAtomic`, and `*.qnl.wal`. |
| **Proofs** | **Tactic:** one deterministic `rule_id` step (`rewrite`, `apply_lemma`, `induction_step`, `finite_exhaust`) verified by the kernel. | **Strategy:** untrusted macro plan ordering tactics (`min_W_extract`, e-graph schedule, `why=`). Only tactic witnesses enter `*.qnl.proof`. |
| **Zoom / View** | `Scaled` `z > 0`, unfolded `fn`/`loop` body, `exposer` `summary` (beginner). | `Scaled` `z < 0`, opaque `fn` / `Down_dep` / `Qfootprint`, `exposer` `audit` (PhD). |

## Why We Do It This Way
- **Hash-pinned `import` + exact lockfile:** Eliminates dependency confusion and silent supply-chain replacement (a primary 2026 vulnerability vector).
- **Explicit `cap_grant` on `import`:** Prevents a third-party math library from silently acquiring `mmio`, `raw_asm`, or network `share` capabilities.
- **No mutable globals or `init()` hooks:** Preserves determinism, `*.qnl.wal` replay, `Up_dep` caching, and `tier: mcu` predictability.
- **Separate untrusted strategies from kernel-checked tactics:** Allows humans, heuristics, or future `Qnn` planners to propose proof strategies without enlarging the trusted kernel.
