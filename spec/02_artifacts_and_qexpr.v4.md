# Spec 02 — Artifacts, Magic Headers & Bijective 1:1 `Qexpr` Syntax

- **File:** `spec/02_artifacts_and_qexpr.v4.md`
- **Version:** `v4`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,350` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/02_artifacts_and_qexpr.v3.md`
- **Depends On:** `spec/00_index.v2.md`, `spec/01_scope_and_epistemics.v2.md`, `spec/09_qir_primitives_and_explicitness.v1.md`, `spec/10_exposer_contract.v1.md`

## 1. Artifact Namespace, Headers & Record Signing
All artifacts live under `.qnl` with explicit suffixes (`.qn` deprecated):

| Pattern | Format | Leading Header | Signing | Git |
| :--- | :--- | :--- | :--- | :--- |
| `*.qnl` | UTF-8 `Qexpr` | `QNL:SRC:1\n` | Unsigned | Tracked |
| `*.qnl.profile` | UTF-8 `Qexpr` | `QNL:PRF:1 alg=<id> sig=<hex>\n` | Whole-file sig | Signed |
| `*.qnl.receipt` | UTF-8 `Qexpr` | `QNL:RCP:1\n` + per-record chain | Per-record hash+sig | Append-only |
| `*.qnl.wal` | Binary WAL+CoW | `QNL\0WAL` + 19B prefix | Per-record MAC/sig | `.gitignore` |
| `*.qnl.ir` | Binary DAG | `QNL\0QIR` + 19B prefix | `alg_id ∥ digest` | `.gitignore` |
| `*.qnl.proof` | Binary DAG | `QNL\0WTC` + 19B prefix | `alg_id ∥ digest` | `.gitignore` |

- **Parser rule:** Never trust extensions; verify header, role, version, `alg_id` allowlist, digest/sig, and **`max_source_bytes`** (reject oversized inputs before lexing).

## 2. Bijective 1:1 Sigil Table (Zero Overloading)
Each symbol has **one** semantic role and is forbidden elsewhere inside `Qexpr` bodies:

| Sigil | Sole Role | Forbidden Elsewhere |
| :--- | :--- | :--- |
| `%name` | SSA value / `qir` vertex ID | Never modulo/wrap |
| `$name` | Declared `fn`, `template`, `lemma`, or import alias | Never values or sites |
| `@s0` / `@(s0,s1)` | Metric site or site set | Never zoom or functions |
| `<...>` | Type params (`Int<64>`, `Scaled<2,4>`, `Tensor<T,4>`) | Never comparisons/cards |
| `[...]` | Card metadata (`[use=$cpu, cap=share]`) | Never tensor shapes/idx |
| `{...}` | Code / `match` block body (indentation ignored) | Never site sets |
| `(...)` | Argument, parameter, tuple, or site list | — |
| `:` | Value type annotation (`%x : Int<64>`) | Never key-value sep |
| `=` | SSA binding or card `key=val` | Never equality (`cmp_eq`) |
| `->` | `fn` return signature only | Never `rewrite` |
| `=>` | `match` arm only | Never assignments |
| `#` | Line comment (stripped at lex; zero fuel) | Never fuel |

## 3. Zero-Synonym Canonical Forms (1 Line = 1 `qir` Vertex)
- **Single literal op:** `lit(0)`, `lit(2718/1000)`, `lit(e, z=4)`, `lit(pi, z=4)` (no `const`/`const_rat`/`SymExpr::*` synonyms).
- **Explicit overflow opcodes (no `+?`/`-%` symbol soup):** `add_chk`, `add_wrap`, `add_sat`, `sub_chk`, `sub_wrap`, `sub_sat`, `mul_chk`, `mul_wrap`, `mul_sat`, `div_qr`, `cmp_eq`, `cmp_lt`, `cmp_gt`, `to_rat`, `to_real`, `refine`, `tensor_mk`, `tensor_idx`, `tensor_fold`, `share`, `rewrite(rule_id, %old, %new)`, `apply_lemma($id, args)`.
- **Explicit positional fuel tuple:** `fuel=(steps, W, T, recovery, b_max, z_max)`.
- **Statement:** `%id : Type = op(args) [use=$tpl | site=..., cap=..., fuel=(...)]`
  - `%` args emit **`→_dep`** edges; literals emit none. Tokens (`δ`, `τ`, `Caps`, `F`) pass/return explicitly.
  - No silent inheritance: every node carries explicit required card keys or explicit `use=$tpl` (defined via `template $tpl [...]`).
- **Structural forms:** `fn $name(params) -> (ret) [card] { ... }`, `%L = loop(N, idx=%i, state=%s=%init) { ... } [card]`, `%m = match(%v) { Case(x) => ..., Indeterminate(b) => ... } [card]`.
- **Comments & `why`:** `#` costs `0` runtime/proof fuel and is dropped from `qir`; prefer `why="..."` on cards so `exposer` preserves rationale (still excluded from proof hashes).
- **Unforgeable `Ev`:** `QNL:SRC:1` rejects any `ev=` key.
- **Canonical round-trip:** `parse(Qexpr) ⇄ serialize(qir)` is lossless at canonical IR level (explicit `use=` expanded deterministically).

## 4. Collision-Free Notation Split (`Qm` vs. `qir` vs. HW)
- **`Qm` math:** sites `x, y, w, s ∈ S`; scalars `q` (`u₀ = 1, u_z = β^(-z)·u₀`); objects `X, Y, E_{x,y}(X), Δ_A(X)`; ops `▷, ⊗, ⊕`; `d, γ, φ`; places `|·|_∞` (`z`), `|·|_p` (`p^k`).
- **`qir`:** `%0, %1` values, `$fn` declarations. **HW/Net:** `id_a, pk_a`.

## Why We Do It This Way
- **1:1 sigils & zero synonyms (`v4` fix):** Earlier drafts overloaded `@`, `%`, `[]`, and `->` and had multiple `const` synonyms. Eliminating overloading removes parser-differential bugs and speeds deterministic auditing (a key lesson from 2026 supply-chain and decoder RCE incidents).
- **Canonical ASCII opcodes over symbol soup or Unicode:** Standard 1–2 BPE-token words (`add_chk`, `cmp_eq`, `lit`) are shorter and clearer than verbose `mode: checked` or multi-byte math glyphs.
- **Zero-fuel `#` bounded by `max_source_bytes`:** Comments never skew runtime/proof fuel, while a raw byte cap blocks lexer DoS attacks.
- **Retains `v2`/`v3` fixes:** Printable UTF-8 headers, 19B binary prefix, per-record receipt sigs, banned source `ev=`, explicit `template`/`use=`, and explicit tokens.
