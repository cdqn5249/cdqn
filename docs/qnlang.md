---
layout: default
title: QnLang — Rung-0 Candidate Specification (High-Level Authoring Language)
description: QnLang v0.1 Rung-0 — CAE-AST semantic model, operator hygiene, formal EBNF, six-domain type system, zero-concession compiler, and R11' lowering overview
version: 0.1.0-draft.45
updated: 2026-12-17
author: Christophe Duy Quang Nguyen
license: Scaling Source License (SSL) 1.0
license_file: LICENSE.md
license_location: repository root
file_repo_path: docs/qnlang.md
parent_repository: https://github.com/cdqn5249/cdqn
permalink: /qnlang.html
status: Candidate Specification — QnLang Rung-0 (Not Promoted; QnLang remains [PENDING])
terms_used:
  - boc-policy
  - cae-dag
  - causal-arrow
  - complexity-degree
  - computational-consistency
  - compute-unit-u
  - dcc-profile
  - dependencies-determinism
  - derivative-work
  - dimension-d
  - existential-invariant
  - hca-collapse
  - hash-consing
  - intent-contract
  - layer-0
  - layer-1
  - licensed-work
  - metric-envelope
  - metric-exhaustion
  - no-implicit-rule
  - open-core-invariant
  - paternity-reference
  - q-anchor
  - q-bypass
  - q-datastruc
  - q-patterns
  - q-reuse
  - q-workflows
  - q0
  - q1
  - qbio
  - qchem
  - qexpr
  - qlog
  - qm
  - qnir
  - qnlang
  - qphy
  - qs
  - qs-history-library
  - receipt
  - remainder-r
  - scaling-threshold
  - simemp
  - simemp-gateway
  - ssl
  - structural-indirection
  - terminal-exactness
  - universal-envelope
  - zoom-z
---

# QnLang — Rung-0 Candidate Specification (High-Level Authoring Language)

| Field | Specification |
|---|---|
| **Document Title** | QnLang — Rung-0 Candidate Specification (High-Level Authoring Language) |
| **Version** | 0.1.0-draft.45 |
| **Last Updated** | 2026-12-17 |
| **Author** | Christophe Duy Quang Nguyen |
| **License** | [Scaling Source License (SSL 1.0)](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) |
| **Status** | Candidate Specification — QnLang Rung-0 (Not Promoted; QnLang remains [PENDING]) |

This document materializes the Rung-0 candidate surface language of the Qn universe. It is a **new versioned artifact** under **Axiom 13** and a candidate construct under **Axiom 14**; no prior file is mutated in place. It records the separation demanded by F19: {% include term.html id="qnlang" text="QnLang" %} is a surface language with its own syntax, typing, and compilation relation, not an extension of `src/qnir/`, not a Rust or Python dialect, and not a shadow implementation of the intermediate representation. The program remains `[PENDING]` in `docs/index.md`; this candidate does not promote it.

---

## 1. Epistemic Stance, `F19` Separation & Bootstrap Boundary

### 1.1 Rung-0 stance

Rung-0 is a **minimal, total, human-authorable specification** sufficient to express exact computations with explicit profiles, budgets, and causal state. Its validity claim is internal consistency within declared finite boundaries under {% include term.html id="computational-consistency" %} — not a theorem, not promoted canon, and not an execution proof.

The language sits **outside Layer 3**. Layer 3 is the {% include term.html id="qexpr" text="Qexpr" %} / {% include term.html id="cae-dag" text="CAE-DAG" %} symbolic composition layer; QnLang authors surface terms which the compiler collapses into that layer and then lowers to {% include term.html id="qnir" text="QnIR" %}. It is a {% include term.html id="complexity-degree" text="Complexity Degree 2" %} authoring membrane, not a fourth execution layer. The {% include term.html id="boc-policy" text="BOC policy" %} of `docs/simemp.md` §7 governs later selection; none is made here.

### 1.2 F19 separation from `src/qnir/`

F19 bindingly requires: "QnIR is an execution and verification substrate; QnLang is a surface language with its own syntax, typing, and compilation relation." Therefore:

- No QnIR opcode, register schedule, or `qir-enc-4` / `qir-enc-5` byte rule is copied into surface syntax.
- `src/qnir/`, `src/qnir-py/`, and all QnIR artifacts are untouched by Rung-0.
- The only shared commitment is the declared lowering target (`qir-enc-4` or `qir-enc-5`, selected explicitly by `--target`) under the `R11'` simulation obligation.
- A Rust or Python oracle is not a QnLang generation.

### 1.3 Bootstrap boundary and deferred work

| Deferred item | Owner | Rung-0 boundary |
|---|---|---|
| `OP_SATURATE`, `Q(rsi)`, `Qn-SIM`, fixed-width bitwise ops | Step 6.3 | Named as the optimization surface that may later choose linear vs COW and `z_min`; not specified here. |
| Fork–join | Step 6.4 | No parallel construct; receipt order remains sequential. |
| Road proofs | Step 6.5 | No proof-system realization selected. |
| `Q1`–`Q4`, `Q6` | Standing Governance Queue | All `QUEUED`; zero new glossary slugs and zero new term includes here. |
| Final promotion | Loop-3 / BOC | QnLang stays `[PENDING]`. |

The bootstrap boundary is also the hardware boundary: {% include term.html id="layer-1" text="Layer 1" %} genesis and {% include term.html id="layer-0" text="Layer 0" %} physical execution are described by their owning documents; QnLang only names declared profiles and budgets.

---

## 2. Core Semantic Model — `CAE-AST`, `QO-24` NameMap, Affine Memory Purity

### 2.1 CAE-AST

The QnLang abstract syntax tree is a **hash-consed, content-addressed expression DAG** (`CAE-AST`) plus a **De-Bruijn control DAG** for bounded structured control. Nodes are immutable and identified by complete canonical bytes, not heap address; {% include term.html id="hash-consing" %} gives structural sharing and {% include term.html id="dependencies-determinism" %} gives zero conditional entropy at the commitment boundary. Every node cites its {% include term.html id="dcc-profile" text="DCC profile" %}, bounds, and causal parent edge under the {% include term.html id="causal-arrow" text="causal arrow" %} discipline; no implicit default is admitted under the {% include term.html id="no-implicit-rule" text="No Implicit Rule" %}.

Control uses De-Bruijn indices: a bound name is an index into the enclosing binder, never a mutable cell. No pointer arithmetic, no `&'a` lifetime, no implicit heap, and no garbage-collection pause exists. Physical realization belongs to the {% include term.html id="hca-collapse" text="HCA-Collapse Engine" %} and {% include term.html id="simemp-gateway" text="SIMEMP Gateway" %}.

### 2.2 NameMap sidecar (`QO-24`)

Value identity and derivation identity are separated. `NameMap` is an **optional deterministic sidecar** mapping a canonical value digest to human-facing names and provenance annotations; it is not consulted by equality, typing, or evaluation. Two values are equal only by full canonical encoding under minimal-zoom normalization. The sidecar may be emitted as a receipt annotation but never changes a commitment.

### 2.3 Affine memory purity and COW fallback

**Immutable scalars** (`Qm`, `Qleaf`, `rat`, `TermH`) are copyable: they carry no mutable state and can be referenced repeatedly. **Governed containers** (`Q(array)`, `Q(table)`) obey linear ownership across `Q(store)`, `Q(arr_set)`, and `Q(drop)`: every container value is consumed exactly once by its terminal transition. `Q(arr_set)` linearly consumes its source `Q(array)` and returns a fresh array version; it does not mutate in place. `Q(fold)`, `Q(load)`, `Q(arr_len)`, and `Q(arr_get)` take an immutable borrow and do not consume the container. SSA names are **never rebound**; a second mint of the same name is `E_NAMESPACE_COLLISION`, a standing well-formedness invariant enforced ahead of the 14 semantic gates.

Rung-0 default memory discipline is affine: a binding is consumed exactly once unless declared persistent. When structural sharing across versions is needed, the source names an admitted persistent container:

- `Q(array)` → `RRBTree-16` under `qir-enc-3` / `qir-prof-ext-containers-1`;
- `Q(table)` → `MerkleBTree-16` under the same profile;
- the general family is the {% include term.html id="q-datastruc" text="Q(dataStruc)" %} contract class, whose no-implicit-heap rule is inherited verbatim.

Choosing linear vs COW, and deciding when `z_min` normalization pays for itself, are Step-6.3 `Q(rsi)` obligations; neither is implicit.

**Affine evaluation rulings (v0.1.0-draft.13; `T182`).** Affine linearity is evaluated path-sensitively: `Q(match)` and `Q(load)` `or_else` arms evaluate on isolated consumption snapshots reconciled at the join — an outer container consumed in mutually exclusive arms is admitted, while consumption on only some arms rejects (`E_AFFINE_MISSING_DROP` at the first consuming span, reconciled to the unanimous state). `Q(2:split)` arms are **sequential**, not branches: the guarded-sum lowering evaluates both arms, so both-consume is `E_AFFINE_DOUBLE_CONSUME`. Inside `Q(loop)`/`Q(fold)` bodies, consuming an outer-scope linear container (drop, version-producing `Q(arr_set)`/`Q(store)`/`Q(batch)` without a carried result, or a consuming call) is rejected as a loop capture; loop-local containers, fold binders, and version chains whose result is rebound under the same name or flows to the loop tail (the T144 carried-bind shape) remain admitted. A bare expression statement (`expr;`) discarding a container-typed result (`Q(arr_new)`, `Q(tbl_new)`, `Q(arr_set)`, `Q(store)`, a container-returning call) rejects with `E_AFFINE_MISSING_DROP`. The standing `E_NAMESPACE_COLLISION` invariant governs **source** binds (per scope root): loop-carried threading is a lowering-internal mechanism that binds carried values to block arguments, not a source re-mint, so T144 carried shapes do not collide with it. `Q(2:if)` arms are lazy branches evaluated on isolated snapshots reconciled unanimously at the join (like `Q(match)`), never sequential like `Q(2:split)`; a tail-less `Q(2:if)` or `Q(match)` arm is admitted only when every non-halting arm is tail-less (arity-0 join) or the arm halts, and mixed value/no-value arms fail closed at lowering. `Q(break)` (T198) is admitted only inside a `trip_ceiling > 1` `Q(loop)` body (never in `Q(fold)`, `Q(2:split)` arms, or trip-1 profiles): its value, when present, replaces the loop tail on the break edge itself. **Loop-exit reconciliation (v0.1.0-draft.29; `T211`, superseding the T198 v1 restriction in this paragraph):** a governed container first declared inside a loop body is admitted iff it is consumed on every reachable exit — each `Q(break)` exit and the fallthrough/latch path (a body ending in an unconditional direct break has no fallthrough requirement); branch arms terminated by `Q(break)` do not flow to their join and are reconciled per-exit instead of by join unanimity; missing consumption on any exit is `E_AFFINE_MISSING_DROP`, double consumption stays `E_AFFINE_DOUBLE_CONSUME`, and the T182 loop-capture ban on outer containers is unchanged.

**Tail/break transfer clarification (v0.1.0-draft.33; `T220`).** Yielding a container as a branch-arm tail (`-> c`), loop tail, or `Q(break)(c)` value does not by itself consume the source name: consumption is recorded only by the consuming operations (`Q(store)`, `Q(arr_set)`, `Q(drop)`, consuming calls) on that path, reconciled by snapshot unanimity at joins and per-exit at loop finalize, plus the pattern-tail return transfer to the caller (§6.2, T150). The join/exit binding is a fresh owned name over the copy-on-write registration; the source name remains governed until consumed on the path, so a profile that yields an outer container and also consumes it after the join holds two owned names over one immutable body (per-`sid` invalidation only). Loop tails deliver their value only on exit edges (fallthrough and `Q(break)` exits); the latch re-feeds loop-input versions (pre-loop names and fold binders), so produced-version threading across iterations is the `Q(fold)` binder shape, while a body-local version yielded as the loop tail reaches the result only at exit. A `Q(halt_with)`-terminated arm is **not** excluded from join unanimity (contrast break-terminated arms): containers live in a halting arm must be consumed on that path like any other arm. A branch whose arms both break has no fallthrough path: consumption is reconciled on the break exits alone (draft.39; `T237`), and a break inside a nested loop does not count as an exit of the enclosing loop. Local tuple construction (`Q(2:cons)` and tuple literals) with a governed-container element rejects at gates with `E_UNSUPPORTED_TUPLE_CONTAINER` (T220); the call-boundary rejection of container-in-tuple shapes is unchanged.

### 2.4 Domain substrate

The six orthogonal domains are vertical projections across Layers 1–3: {% include term.html id="qm" text="Qm" %}, {% include term.html id="qs" text="Qs" %}, {% include term.html id="qlog" text="Qlog" %}, {% include term.html id="qphy" text="Qphy" %}, {% include term.html id="qchem" text="Qchem" %}, and {% include term.html id="qbio" text="Qbio" %}. All share the CAE-AST carrier, the work unit {% include term.html id="compute-unit-u" text="U" %}, and the receipt discipline of §6.

---

## 3. Operator Hygiene & `Q(0)..Q(9)` Structural Anchors

### 3.1 Zero overload

Rung-0 fixes one meaning per token; a collision is a compile-time diagnostic:

| Token | Rung-0 meaning | Forbidden reading |
|---|---|---|
| `expr -> name` | causal SSA mint: bind an exact value to a fresh name | assignment / mutation / rebinding |
| `:` | strict type and declaration separator (headers, top decls, annotations) | runtime inference |
| `=` | **exact value equality only** (`CMP EQ` in `binary`) | assignment, hash equality, declaration |
| `!=` | exact value inequality | pointer inequality |
| `~=` | hash equality over canonical bytes | value equality without pre-image |
| `cap(N)`, `trip(K)`, `budget(W U)` | declared ceilings/envelopes | automatic growth or elapsed time |
| `[lo..hi]`, `[lo..<hi]` | declared ranges | unspecified endpoint |
| `div_euc`, `mod_euc` | exact Euclidean quotient/remainder | floating division or `rat` |
| `rat` | exact rational node construction | decimal approximation |
| `-Q(k)` | negative literal of a declared digit | unary allocator or flag |

`=` occurs **only** in `binary`. No declaration uses `=`. The canonical zero is {% include term.html id="q0" text="Q(0)" %}; the canonical multiplicative identity is {% include term.html id="q1" text="Q(1)" %}. No naked numeral is admitted as a literal.

### 3.2 `Q(0)..Q(9)` anchor table

| Anchor | Rung-0 structural role |
|---|---|
| `Q(0)` | zero / empty / absolute; canonical {% include term.html id="q0" text="Q(0)" %} |
| `Q(1)` | unit / multiplicative identity / true |
| `Q(2:cons)` / `Q(2:split)` / `Q(2:chirality)` / `Q(2:if)` | pair construction, affine pair elimination, orientation bit, lazy two-way branch (T195; eager guarded-sum elimination remains `Q(2:split)` only) |
| `Q(3:cmp)` | exact trivalent comparison (`-1/0/1`) |
| `Q(4:zoom_cmp)` | comparison under minimal-zoom normal form |
| `Q(5:leaf)` | canonical content leaf (`0x00` domain) |
| `Q(6:sym)` | declared symmetry / `Q(bypass)` identity class |
| `Q(7)` | bounded fold anchor |
| `Q(8)` | frame/permutation anchor |
| `Q(9)` | agent/delegation anchor |

The {% include term.html id="q-bypass" text="Q(bypass)" %} suite of `Q(6:sym)` is the zero-cost identity surface; {% include term.html id="q-reuse" text="Q(reuse)" %} is the declared lookup surface; direct exact compute is the fallback under the two-axis breakeven of `docs/qnPrimitive.md` §1.15/§5.9. In the sealed `qnlangc` baseline this surface is `[PENDING]` (T207): the sixteen-rule suite is owned by `docs/qexpr.md` §4.6.1 at Layer 3, `Q(bypass)(e)` and bare `Q(bypass)` / `Q(6:sym)` values fail closed with `E_LOWERING_AMBIGUOUS`, and only the identity wrappers of §7.1 lower at zero cost.

---

## 4. Formal EBNF Grammar — Rung-0 Complete

The grammar is unambiguous and profile-bound. `:=` is the **meta-production** operator and never appears in source programs. `⟨...⟩` marks prose non-terminals; quoted tokens are literals; `[...]` is optional; `{...}` is repetition with a declared ceiling; `|` is alternation. Every bound is a source token, never an inferred default. The only `/` admitted in source is the dimensional ratio inside `unit(...)`; it is never value division. The only `..` admitted is inside `qtype` bounds and `range`. Two parser precedence rules are normative (v0.1.0-draft.33): `binary` admits **at most one** binary operator over `unary` operands — nesting requires explicit parentheses, and a second unparenthesized operator is a grammar rejection, there is no precedence or associativity table; and `primary` head dispatch tries constructors, then declared builtins, then structured heads, with `qprim` as the fallback, so a postfix call suffix on a non-builtin `qprim` head is a symbolic call with no declared lowering (fails closed, T207).

```ebnf
program          := { header_decl } { top_decl | stmt } ;

header_decl      := "Q(dcc)" ident ";"
                  | "Q(kappa)" ( "dyadic" | "dec" | "fact" ) ";"
                  | "Q(domain)" ( ident | "(" ident { "," ident } ")" ) ";"
                  | "Q(mode)" ( "L0" | "L1" | "L2" | "L3" ) ";"
                  | "Q(use)" ident ":" string "@" "sha-256:" hex64 ";" ;

top_decl         := "Q(type)" ident ":" qtype ";"
                  | "Q(anchor)" ident ":" qprim ":" qtype ";"
                  | "Q(metric)" ident ":" "eta(" sint "," sint "," sint ")" ";"
                  | "Q(blanket)" ident "{" "sense" ":" param_list ";"
                                              "state" ":" param_list ";"
                                              "act" ":" param_list ";" "}" [ ";" ]
                  | "Q(variant)" ident "{" variant_arm { "," variant_arm } "}" [ ";" ]
                  | "Q(pattern)" ident "(" [ param_list ] ")" "->" qtype contract_tag block [ ";" ]
                  | "Q(workflow)" ident "(" [ param_list ] ")" "->" qtype contract_tag block [ ";" ]
                  | "Q(conjecture)" ident "(" [ param_list ] ")" contract_tag block [ ";" ]
                  | "Q(falsify)" ident "(" [ param_list ] ")" contract_tag block [ ";" ]
                  | "Q(experiment)" ident "for" ident contract_tag "{"
                        { "case" ident ":" expr "->" ident ";" } "}" [ ";" ] ;

contract_tag     := "![" contract_item { "," contract_item } "]" ;
contract_item    := "Qs(" ident "," ident ")" | "Qphy(" ident ")" | "Qchem"
                  | "Qbio(" ident ")" | "Qlog"
                  | "budget(" uint "U)"
                  | "leash(" ident ":" uint ident ")"
                  | "metabolic_cap(" ident ")"
                  | "nonzero(" ident ")"
                  | "may_emit(" ident { "," ident } ")" | "promote" ;

param_list       := ident ":" qtype { "," ident ":" qtype } ;
variant_arm      := ident [ "(" [ param_list ] ")" ] ;
ident            := letter { letter | digit | "_" } ;
string           := "\"" { letter | digit | "_" | "-" | "." | "/" } "\"" ;   (* quoted module path *)
hex64            := ( digit | "a" | ... | "f" | "A" | ... | "F" ) 64 ;
qualified_ident  := ident { "::" ident } ;        (* a bare ident is the 1-segment case; alias::name imports *)
uint             := digit { digit } ;
sint             := [ "-" ] uint ;
digit            := "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" ;
bound            := sint ;
letter           := "a" | ... | "z" | "A" | ... | "Z" ;
unit_atom        := "J" | "s" | "kg" | "m" | "K" | "mol" | ident ;
unit_expr        := unit_atom { "/" unit_atom } ;   (* dimensional ratio only *)

qprim            := [ "-" ] "Q(" ( uint | ident ) [ ":" ident ] ")" [ "<unit(" unit_expr ")>" ] ;

qtype            := ident | "u8" | "u16" | "u32" | "u64" | "bool"
                  | "Qm[" bound ".." bound "]"
                  | "Qd[" bound ".." bound "," bound "]"
                  | "Qleaf<" "kappa(" ident ")" "," "z[" bound ".." bound "]"
                       "," "q[" bound ".." bound "]" "," "axis(" ident ")" ">"
                  | "rat[" bound "," bound "]"
                  | "Q(tuple)<" qtype { "," qtype } ">"
                  | "Q(array)<" qtype "," "cap(" uint ")" ">"
                  | "Q(table)<" qtype "," qtype "," "cap(" uint ")" ">"
                  | "Q(blade)<" "axes(" uint ")" "," qtype ">"
                  | "Qphy<" "unit(" unit_expr ")" "," qtype ">"
                  | "sim<" ident "," ident ">"
                  | qtype "![" contract_item { "," contract_item } "]" ;

container_ctor   := "Q(arr_new)<" qtype "," "cap(" uint ")" ">"
                  | "Q(tbl_new)<" qtype "," qtype "," "cap(" uint ")" ">" ;

target_pat       := ident | "(" ident { "," ident } ")" ;
expr_list        := expr { "," expr } ;

primary          := qprim | qualified_ident | "(" expr { "," expr } ")"
                  | container_ctor | builtin_call | structured ;

builtin_call     := "Q(metric_dot)" "(" expr "," expr ")"
                  | "Q(reuse)" "(" expr ")"
                  | "Q(store)" "(" expr "," expr ")"
                  | "Q(arr_len)" "(" expr ")"
                  | "Q(arr_get)" "(" expr "," expr ")"
                  | "Q(arr_set)" "(" expr "," expr "," expr ")"
                  | "Q(drop)" "(" expr ")"
                  | "Q(halt_with)" "(" expr ")"
                  | "Q(cut)" "(" expr ")"
                  | "Q(2:cons)" "(" expr "," expr ")"
                  | "Q(2:chirality)" "(" expr ")"
                  | "Q(3:cmp)" "(" expr "," expr ")"
                  | "Q(4:zoom_cmp)" "(" expr "," expr ")"
                  | ( "Q(band)" | "Q(bor)" | "Q(bxor)" | "Q(bshl)" | "Q(bshr)" )
                       "(" expr "," expr ")"        (* fixed-width bootstrap ops *)
                  | "Q(hash)" "(" expr "," qprim ")" (* declared static byte bound *)
                  | ( "Q(div_euc)" | "Q(mod_euc)" ) "(" expr "," expr ")"
                  | "emit" ident ;

structured       := "Q(2:split)" "(" expr ")" "{" "T" "->" block [ ";" ] "F" "->" block [ ";" ] "}"
                  | "Q(2:if)" "(" expr ")" "{" "T" "->" block [ ";" ] "F" "->" block [ ";" ] "}"
                  | "Q(match)" "(" expr ")" "{" { match_arm } "}"
                  | "Q(fold)" expr "over" range "init(" expr ")"
                       "as" "(" ident { "," ident } ")" block
                  | "Q(loop)" ( "trip(" uint ")" | "@[" "trip(" uint ")" "]" ) block
                  | "Q(break)" [ "(" expr ")" ]
                  | "Q(load)" "(" expr "," expr ")" "@[" "trip(" uint ")" "]"
                       "->" target_pat [ "or_else" block ] ;

match_arm        := match_head "->" ( block [ ";" ] | expr ";" ) ;
match_head       := qprim | "else" | qualified_ident ;

postfix          := primary { "." ( uint | ident | ident "?" ) | "(" [ expr_list ] ")" } ;
unary            := [ "-" | "~" ] postfix ;
binary           := unary [ ( "+" | "-" | "*" | "=" | "!=" | "~="
                         | "<" | "<=" | ">" | ">=" | "&&" | "||" ) unary ] ;
range            := "[" expr ( ".." | "..<" ) expr "]" ;
expr             := binary | range ;

bind             := expr "->" target_pat [ ":" qtype ] ";" ;
stmt             := bind | expr ";" ;
block            := "{" { stmt } [ "->" expr ] "}" ;
```

**Revision record (v0.1.0-draft.2, Axiom 13 — additive §4 reconciliation).** Three proven gaps between the literal §4 EBNF and the §6.4 worked programs are closed here without changing any §6.4 program: (1) `program` now admits top-level `stmt` alongside `top_decl`, matching the bare bindings in every §6.4 example; (2) `top_decl` now includes the `Q(falsify)` production already declared in §5.2, named in the §4 prose, and used by the `Qs + Qlog` example (`Q(conjecture)` and `Q(experiment)` were already present); (3) every braced declaration (`Q(blanket)`, `Q(variant)`, `Q(pattern)`, `Q(workflow)`, `Q(conjecture)`, `Q(falsify)`, `Q(experiment)`) ends in `}` with an optional `[ ";" ]`, so the `Qbio` blanket and the `Qchem`/`Qs + Qlog` variants follow one uniform rule. No semantic, type, or affine rule is relaxed.

No production introduces an implicit value, a pointer, a floating literal, an unbounded repetition, a Unicode multiplication dot, `===`, or a bare `/`. The `-` of `unary` does not apply to a `qprim`: `-Q(` is owned solely by the optional minus inside `qprim` (the parser's lookahead routes `-Q(...)` there and never through `unary_minus`), so `-Q(k)` has exactly one parse; unary `-` and `~` apply to non-`qprim` postfix expressions (v0.1.0-draft.13 clarification, matching `parser.rs`). `=` is admitted **only** in `binary`; declarations use `:`. `Q(conjecture)` / `Q(falsify)` / `Q(experiment)` are proof-shaped declarations; they emit receipts under §6 and never change a value without an explicit follow-on binding.

**Revision record (v0.1.0-draft.7, Axiom 13/14 — implementation synchronization).** This additive record aligns the specification with the verified compiler receipts `T86`–`T98` and the current Stage-1 seed; every prior record and table is preserved verbatim. §1.2/§6.1/§7.1 now state the explicit `--target qir-enc-4 | qir-enc-5` lowering surface instead of `qir-enc-4`-only wording. §5.1 records the structural `QType` representation (`T97`); §6.2 records the DCC registry/gate refinements (`T94`/`T96`/`T98`); §7.1 records the implemented `Q(3:cmp)`, `Q(4:zoom_cmp)`, `Q(variant)` constructor and `Q(match)` rows (`T86`–`T89`); §7.2 records the Stage-1 baseline and the `T99` revert post-mortem. No new glossary slug or term include is introduced, no `src/` or `docs/qnir*` change is made, and QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.6, Axiom 13/14 — additive array reads and linear update).** `Q(arr_len)`, `Q(arr_get)`, and `Q(arr_set)` are added as source built-ins, with no change to `Q(store)`, `Q(fold)`, `Q(load)`, `Q(batch)`, `Q(drop)`, `Q(arr_new)`, tuple `.0`/`.1`, `=`, or `Q(2:split)`. `Q(arr_len)`/`Q(arr_get)` are immutable borrows; `Q(arr_set)` linearly consumes its input array and returns a fresh version. The mappings are aligned to `docs/qnir_containers.md` §7.3–§7.5: `ARR_LEN=18`, `ARR_GET=19`, `ARR_SET=20`, `4 U`, `8 U`, `10 U`. No `Q(arr_batch)`, no byte/string literal sugar, no new glossary slug or term include, no `src/` or `docs/qnir*` change, and QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.8, Axiom 13 — DeepReview v0.7 QnLang/DCC alignment and T106–T112 sync).** This additive record preserves every prior record, table, digest, and §6.4 program verbatim and resolves the remaining review findings in three places. §4 makes `variant_arm` admit zero-argument unit variants, wires `qualified_ident` into `primary` (a bare `ident` is its 1-segment case), and makes the `unary` prefix and `binary` operator repetitions optional as implemented. §2.3/§6.1 drop the stale `Q(batch)` linear-consumer mention; §5.1 records T112's `Contract`-base alias resolution and bound/range/scalar delegation; §6.2 resolves the draft.4/draft.7 Gate-14 conflict (Cartesian `gates::check` for `qir-enc-4` vs T112 SCC-additive `gates::check_with_target` for `--target qir-enc-5`; `![budget(W U)]` checked against `P.work_budget` only when `Some`, never `S_max`, with `lower.rs` owning `B_hat <= declared budget`); §5.6 restores the `<unit(...)>` spelling. §7.1 escapes the SCC table pipes and records the T108 `zoom`/`Q(metric_dot)`/`Q(match)` rows plus the algorithm-agility boundary; §7.2 records T106's CBOR mask fix and refines the T99 post-mortem. No new glossary slug or term include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.9, Axiom 13 — T117–T142 candidate-code synchronization).** This additive record preserves every prior record, table, and §6.4 program verbatim (the §7.1 eager `Q(match)` row and the §6.4 historical budget listing below stand as history) and documents the verified candidate code of `T117`–`T142` in three places. §6.2 records the `dcc_loop_1` wiring (`T138`), the `trip_ceiling > 1` Gate-14 ceiling checks for `Q(loop)` trip counts and literal `Q(fold)` iteration counts with `fold_iters` SCC-additive counting and the static-vs-dynamic range split (`T139`/`T140`), and the lexical scope isolation of `Facts.types` (`T129`) and of the affine `consumed` set (`T132`) in `gates.rs`. §7.1 records the genuine multi-block `BR`/`JMP` lowering of `Q(match)` (`T117`), `Q(load)` in entry and callee streams (`T120`/`T142`), `Q(loop)` (`T139`), and `Q(fold)` (`T140`), with `Q(loop)`/`Q(fold)` gated on `trip_ceiling > 1` and the `trip_ceiling = 1` unrolled path preserved bit-for-bit; it also records the `T142` executable-fixture budget deltas relative to the §6.4 historical listing. §7.2 records the Stage-1 bounded increments `T128` (unsigned `0..99`) and `T134` (signed `-Q(0)`/`-Q(1)`/`-Q(42)`, `emit.qnl` untouched), superseding the `T99` post-mortem's blanket no-negation statement for that bounded set only. No new glossary slug or term include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.10, Axiom 13 — T144–T150 candidate-code synchronization).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents the verified candidate code of `T144`–`T150` in three places. §6.2 records the `OP_CALL` linear container admission and affine move modeling (`T150`, implementing `docs/qnir_calls.md` §8.2.1 `rtag = 2`). §7.1 records nested `Q(loop)`/`Q(fold)` recursive carried binds and emitting-block latch attribution (`T144`) and the absolute in-block branch-patch indexing fix exposed by post-call branches (`T150`). §7.2 records the Stage-1 bounded binary `+` increment (`T145`): lexer code `14`, parser state bits `28`/`29`, `emit.qnl` untouched, execution-equivalent parser-folded `CONST` envelopes. No new glossary slug or term include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.11, Axiom 13 — T155 Stage-1 genuine `OP_ADD` synchronization).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents the verified candidate code of `T155` in §7.2: genuine `OP_ADD` byte-exact CBOR emission in the Stage-1 seed (parser two-bind emission with `is_add` bind bit 9, `emit_add_*` template patterns, operand order by arena node-digest rank), superseding the T145 parser-folded interim path for the bounded single-digit set. `lexer.qnl` is unchanged (token code `14` from T145); `parser.qnl` is now `d32da327…` and `emit.qnl` `af1df81a…` (LF digests); the emit-driver budget bound is recalibrated to `31000` on measured timings, suite `158/158`. No new glossary slug or term include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.12, Axiom 13 — T158–T169 Stage-2 seed and `OP_MUL` synchronization).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in three places. §7.1 records the `T160` boolean-fold operand-order fix and the `T164` per-site `OP_CALL` `B_hat` counting fix. §7.2 records the modular pipeline seed (`T158`), the dynamic `dynemit` builder/framer (`T162`/`T165`/`T168`), and `OP_MUL` support (`T169`), with suite `181/181`. No new glossary slug or term include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.13, Axiom 13 — T181/T182 compiler synchronization and Deep Review v0.8 alignment).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in four places. The metadata table above is synchronized to this version. §4 gains the `-Q(k)` parse clarification (the `qprim` minus owns `-Q(`; `unary` minus applies to non-`qprim` postfix expressions only, matching `parser.rs`), and §5.2 gains the missing `Q(store)`, `Q(drop)`, and `Q(2:cons)` signature rows. §2.3 and §6.2 record T182's path-sensitive affine evaluation (branch snapshots reconciled at joins, sequential `Q(2:split)` arms, loop-capture ban with carried-version exemptions, bare-expression `E_AFFINE_MISSING_DROP`), the `E_NAMESPACE_COLLISION` versus loop-carried threading clarification, T181's in-DP `OP_CALL` folding with maximal-prefix terminals, and Gate 14's uniform `(trip_ceiling + 1)` back-edge pricing including dynamic folds; the §7.1 historical-listing direction is corrected to "above". §7.2 records the `dynemit.qnl` post-T169 LF digest confirmation (`a2becbb0…`), the `pad-64` capacity ceiling and fail-closed overflow gap, the single-digit second-operand limits, and silent no-bind drops tracked as a Stage-2 prerequisite. No new glossary slug or term include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.14, Axiom 13 — intra-frame block-argument container signatures; `T191`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in one place. §7.1 gains the intra-frame container block-argument note: loop-carried binds, fold accumulators, and loop/match/load results of container type now declare `rtag = 2` signature words via `sig_words_for_ty` (per `docs/qnir_calls.md` §8.2.1 as amended at draft.36.8 and the T188 copy-on-write edge transfer), where pre-T191 lowering declared them with scalar `(rtag, bound)` sigs — silently bound as opaque `0` pre-T188 and typed-rejected post-T188. Unbound container-typed carried binds (dead on first entry) are excluded from loop header arguments; scalar/tuple emission is bit-identical and all pins are unchanged. No new glossary slug or `term.html` include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.15, Axiom 13 — exact `f_max` peak-liveness parity; `T192`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in one place. §6.2 records that `lower_with_target` now enforces the exact per-callee `max(peak, max_b arity(b)) <= f_max` metric over the emitted blocks (QnIR T127+T177 parity), rejecting with `E_SMAX_OR_BUDGET` and no envelope on exceedance; Gate 14's pre-lowering `argc` conjunct is retained and gates-only `--check` remains `argc`-only. No opcode, charge, bound, fixture number, or pin changes; no new glossary slug or `term.html` include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.16, Axiom 13 — Stage-2 fail-closed hardening; `T193`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in one place. §7.2 records the fail-closed contract: `parser.qnl` emits a sentinel bind and latches poison (state bit 30) on invalid transitions instead of silently dropping the statement; `dynemit.qnl` `build_words` marks slot 63 with `u64::MAX` on sentinel binds, binds beyond slot 3, or word counts above 63, and `frame_envelope` returns an empty array on that marker; `pipeline.qnl` `emit_program` tail-selects an empty array on the same conditions. Valid-input envelopes remain bit-identical (283/291/364/412/420/428/436/492/500 B); seed LF digests updated (parser/pipeline/dynemit; lexer/emit/types/cbor unchanged). No new glossary slug or `term.html` include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.17, Axiom 13 — EBNF stub repair and per-variant match namespaces; `T194`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in one place. §4 adds the `Q(div_euc)` / `Q(mod_euc)` builtin productions and the `nonzero(ident)` contract item (the explicit G3 quotient proof; no prior contract item could satisfy G3), and notes that `Q(match)` arm heads admit `qualified_ident`. §5.2 adds rows for `~x`, `-x`, `&&`/`||`, and `Q(div_euc)`/`Q(mod_euc)`; §7.1 records their lowering. The compiler now lowers unary `~` to `BXOR(x, 2^w - 1)` under `qir-enc-5` only (fixed-width `u8`/`u16`/`u32`/`u64`; `E_TARGET_MISMATCH` under `qir-enc-4`, `E_BOUND_OVERFLOW` for non-fixed-width operands), unary `-` to `SUB(CONST 0, x)` under the declared bound, and `&&`/`||` as non-short-circuit exact-`{0,1}` boolean composition (each operand normalized through `CMP`/`MUL`). `Q(div_euc)` lowers over `DIV(8)` with the signed-remainder adjustment; `Q(mod_euc)` lowers over `MOD(9)` with the `a < 0 && r != 0` adjustment, both yielding `a = b*q + r` with `0 <= r < |b|`, Rust/Python parity. `Q(variant)` arm names are no longer merged into the top-level SSA namespace: same-named arms in distinct variants (including `Q(use)`-linked modules) coexist, `Q(match)` accepts `V::Arm` / `alias::V::Arm` heads, unqualified arms resolve through the scrutinee's declared variant, and ambiguous unqualified arms fail closed with `E_LOWERING_AMBIGUOUS`. No `src/qnir*` change, no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.18, Axiom 13 — structured control: `Q(2:if)` and `Q(match)` block/scalar arms; `T195`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in four places. §4 adds the `Q(2:if)` structured production (`T`/`F` block heads mirroring `Q(2:split)`) and the `match_arm`/`match_head` productions (`qualified_ident` | `qprim` | `else` heads; block or `expr;` bodies). §2.3 records that `Q(2:if)` arms are lazy branches reconciled unanimously at the join, never sequential like `Q(2:split)`, with tail-less arms admitted only when every non-halting arm is tail-less (arity-0 join) or the arm halts. §3.2 adds `Q(2:if)` to the `Q(2:*)` anchor row. §7.1 records the lazy `BR`/`JMP` lowering of `Q(2:if)` (single `CMP` against 0, arity-1 `block_sig_words` join admitting container results, arity-0 join for statement-only arms), `Q(match)` block arms, and scalar `Q(match)` cases on `u8`/`u16`/`u32`/`u64`/`bool`/`Qm[lo..hi]` scrutinees with at most one `else`, range/duplicate/exhaustiveness fail-closed at lowering; a `Q(2:if)` in a program carrying a `Q(use)` header fails closed at gates until the module arena-shift descends `If` (follow-up). `Q(break)` is queued as T198 and is not admitted here. No `src/qnir*` change, no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.19, Axiom 13 — `Q(break)` loop early-exit and `Q(use)` descent for `If`/`Break`; `T198`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in four places. §4 adds the `Q(break)` production (optional value). §2.3 records the admission rule (trip_ceiling>1 `Q(loop)` bodies only; never fold/split/trip-1) and the affine v1 restriction (no first-declared governed containers inside a break-containing loop body; carried rebinds admitted; full loop-exit reconciliation is a follow-up). §7.1 records the lowering: a `JMP` into the loop join carrying the break value (when the loop has a tail) plus current carried binds, terminating the current block with post-break tail/latch suppressed, and the lifting of the draft.18 `Q(use)`+`Q(2:if)` fail-closed guard now that module arena-shift and exposer reachability descend `If` and `Break`. A pre-existing T139 tail-less loop join-edge off-by-one (a dummy tail word emitted under a tail-less join arity, corrupting every downstream block header) is fixed in the same wave; no previously decodable envelope changes. Tuple-typed `OP_CALL` parameters remain unsupported by the QnIR substrate (`ref_int` argument path) and are unchanged. No `src/qnir*` change, no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.20, Axiom 13 — tuple boundary signatures in lowering; `T200`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in two places. §7.1 records that callee boundary signatures now carry the `rtag = 3` form for tuple-typed parameters and returns at all four boundary positions (callee block-0 `arg_bnds`, key-9 `arg_bnds`/`ret_bnds`, `OP_CALL` return signature) through the shared `boundary_sig_words` lowering, with scalar and container emission byte-identical and `OP_RET` (`retc = 1`) unchanged; QnLang functions still declare exactly one return type, so tuple returns are sole `rtag = 3` returns and multi-return packing remains a QnIR-level surface only. No gates change: container-inside-tuple parameters/returns were already rejected (`E_UNSUPPORTED_CALL_CONTAINER`) and stay rejected. Every previously emitted envelope without tuple-typed boundary signatures is byte-identical; no new glossary slug or `term.html` include is introduced, and QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.21, Axiom 13 — `--check` lowering parity; `T203`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified candidate code in two places. §6.2 records that `qnlangc --check` now runs the non-committing lowering analysis on gate-clean programs (mirroring `--expose`), so exact `F_max` peak-liveness, declared-budget, and lowering-admissibility diagnostics reject `--check` identically to the emission path, while gate-dirty programs short-circuit with unchanged diagnostics; the draft.15 gates-only residual is superseded for the current context. No opcode, charge, bound, fixture number, or pin changes; no new glossary slug or `term.html` include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.22, Axiom 13 — Stage-2 A3 reachability and pipeline sentinel coverage; `T204`).** This additive record preserves every prior record, table, and §6.4 program verbatim and documents verified seed behavior in one place. §7.2 records that the draft.16 mid-build residual is unreachable for admitted inputs (at most 3 statement binds; worst-case emission bounded near 51 measured words against the 63/64 thresholds, with the `eovf` marker branch dormant until the bind limit or statement set expands), that `pipeline.qnl` `emit_program` sentinel selection is now covered end-to-end at its nodes-array boundary, and the recorded boundary that invalid-transition streams through `lex_all -> parse_all` currently fatal inside `parse_all` before `emit_program` can select empty. No seed byte, pin, opcode, charge, or fixture number changes; no new glossary slug or `term.html` include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.23, Axiom 13 — `parse_all` short-stream padding; `T205`).** This additive record preserves every prior record, table, and §6.4 program verbatim and closes the draft.22 full-stream residual. §7.2 records that the fatal was a short-token-array bounds fault (`arr_get(toksx, j)` at `j == arr_len(toksx)` in the fixed `[1..<13]` fold; `lex_all` pads only deficits of 1–4), not poison arithmetic, cap overflow, or the sentinel value; that `parse_all` now pads `toks` to length 12 with twelve unrolled guarded appends before the terminator append (valid-path bytes bit-identical; `parser.qnl` untouched, pipeline LF digest updated to `40a05d33…`); and that via-stream sentinel selection (`3++4` -> `arr_len(words) == 0`) plus short-valid parse traversal are now covered end-to-end with Rust/Python parity. No opcode, charge, or fixture number changes; no new glossary slug or `term.html` include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.24, Axiom 13 — incomplete-bind fail-closed guards in both Stage-2 seeds; `T206`).** This additive record preserves every prior record, table, and §6.4 program verbatim and closes the draft.23 `emit_program` template residual (and its `dynemit` analogue). §7.2 records that the fatal was a value-bound rejection in the template word build, not an index or capacity fault: an absent AST slot decodes as byte `0`, which the digit lane reads as `0 - 48`, yielding word `-0x30000000`, and the container store rejects that write, so a program whose statements never complete a bind (`7;`, `3+4;`, or a bind followed by an unfinished statement) fataled with `EXPRESSION_TOO_COMPLEX` instead of selecting the documented empty result. Both seeds now OR an unpaired-bind predicate into their existing error selectors (`iserr` in `emit_program`, `eerr` in `build_words`), gate the ADD lane with the negation of that selector (`isadd = nzadd * niserr`, identical to the sealed `1 - nztga` whenever the guard is clear), and feed the build the constant `3145728` in place of the raw slot whenever the selector is set, so no absent byte is ever decoded; the existing tail-select then returns the empty array (`emit_program`) or the slot-63 `u64::MAX` marker with an empty frame (`dynemit`). Term isolation was measured on a temp-only copy: the new unpaired terms alone select empty on `7;`, `3+4;` and bind-then-op nodes (`uinc`/`iserr` = `1`) and stay clear (`0`) on the valid single-bind shape, while removing them lets `7;` and `3+4;` fault again and removing the sealed sentinel terms wrongly admits the invalid shapes — so the added terms are load-bearing and do not overlap the sentinel coverage. Every valid program keeps the guard clear and is byte-identical (all six byte-exact pipeline cases and all seventeen `dynemit` cases still match their reference envelopes, with lower `B_hat` == QnIR `B_hat`). Measured `B_hat`: pipeline drivers `38356 -> 38572` (bound `40000` unchanged), `pipeline -> dynemit` e2e `48028 -> 48192`/`48392` (caps `60000` unchanged). Seed LF digests: pipeline `ef55bf30…` (`748` lines), `dynemit` `2039bca0…` (`2451` lines); `types`/`lexer`/`parser`/`emit`/`cbor` untouched. Coverage adds two pipeline tests (via-stream `7;` and `3+4;`; synthetic bind-then-op nodes) and one `dynemit` test (three incomplete shapes), `256` tests total, run as four shards under the runbook's `300s` ceiling. No opcode, charge, or fixture number changes; no new glossary slug or `term.html` include is introduced; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.25, Axiom 13 — `Q(bypass)` contraction coverage and doc alignment; `T207`).** This additive record preserves every prior record, table, and §6.4 program verbatim and closes the recorded `Q(bypass)` zero-coverage residual. Verified at the sealed T206 baseline: the `lower.rs` normalization arm for a call literally named `Q(bypass)` was unreachable (the parser mints that head only as a symbolic `qprim`, never as a `Call`), so the map it filled was always empty, `Q(bypass)(e)` failed closed as an undeclared built-in call, and a bare symbolic `Q(bypass)` or `Q(6:sym)` value decoded silently as `Q(0)`. T207 deletes the dead arm and its resolver, makes a non-numeric symbolic `qprim` value fail closed (`E_LOWERING_AMBIGUOUS`, numeric anchors unchanged), and checks the declared arity of the nine-name zero-cost identity surface before its operand is read (a zero-argument application previously indexed an empty slice instead of diagnosing). The sixteen-rule `OP_BYPASS` suite remains a Layer-3 canonical contraction owned by `docs/qexpr.md` §4.6.1; `qnlangc` normalization does not apply it, and add-`Q(0)` / multiply-by-`Q(1)` shapes keep their ordinary emitted charges. §3.2 and §7.1 below record this sealed status. No opcode, charge, fixture, seed, or pin changes; no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.26, Axiom 13 — `may_emit` bool lowering and value-position `Q(drop)` rejection; `T208`).** This additive record preserves every prior record, table, and §6.4 program verbatim and closes the draft.25 `may_emit` result-type and `Q(drop)` value-form residuals. §5.2/§7.1 record that `may_emit(v, tag)` lowering now evaluates `v` under its own bound, discards the ref, and emits bool `CONST 1` at 4 U (the operand's value and bound no longer alias the result; `may_emit(Q(0), receipt)` and `may_emit(Q(42), receipt)` both execute as `Q(1)` and take the true arm of a `Q(2:if)`), and that `Q(drop)`/`drop` outside bare-statement position (bind target, operand, argument, or tail) is rejected at gates with `E_LOWERING_AMBIGUOUS` while statement-position consumption is unchanged. The affine consume switch now matches the effective callee name, so the plain `drop(c);` form consumes its container instead of the callee ident. Fixture envelopes for `qphy`/`qbio` change by the added bool `CONST` (recorded in the T208 receipt); no seed, pin, or opcode changes. No new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.27, Axiom 13 — AST-accurate Gate-8/11/13 enforcement; `T209`).** This additive record preserves every prior record, table, and §6.4 program verbatim. §6.2 records that gates 8 and 13 no longer scan raw source text for `may_emit(`: authorization comes from parsed contract tags and expression `may_emit(...)` calls by effective callee name, a `may_emit = false` profile rejects both forms (plus `emit` and `Q(halt_with)` in either call form, closing the plain-form `halt_with(x)` evasion), and gate 11 fires only on a real `Q(0)` node when no `Q(anchor)` is declared. The dead `halt_withs` collection is removed. Gate 4's textual `PROMOTE` witness and the §3.1 lexical hygiene scan are unchanged (residuals in the T208/T209 receipts). No seed, pin, opcode, or envelope changes; no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.28, Axiom 13 — `--verbose` deterministic telemetry and `u_op_crit`; `T210`).** This additive record preserves every prior record, table, and §6.4 program verbatim. §6.3/§7.1 record the strict telemetry workflow: `qnlangc --verbose` (all modes) reports exact-integer deterministic metrics already computed by gates and lowering (`b_hat`, `u_op_crit = b_hat − 20`, per-declaration budget pairs, per-callee `F_max` metrics, Gate-14 `S_max`/`C_max` counts against profile caps) plus observation-only host phase walls in integer ms, kept strictly separate from governed `U` accounting and never admitted into CBOR, the Exposer readback body, budgets, or any gate. Default output without `--verbose` is byte-identical. No seed, pin, opcode, charge, or envelope changes; no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.29, Axiom 13 — per-exit LoopExit affine reconciliation; `T211`).** This additive record preserves every prior record, table, and §6.4 program verbatim and closes the T198 loop-exit follow-up. §2.3/§7.1 record that the affine v1 blanket ban on first-declaring governed containers inside a `Q(break)` loop body is superseded: a body-local container is admitted iff consumed on every reachable exit (each break snapshot plus the fallthrough/latch path, unless the body ends in an unconditional direct break), break-terminated branch arms are excluded from join unanimity and reconciled per-exit at the loop frame, and nested-loop breaks attach only to their innermost loop. Missing consumption on any exit is `E_AFFINE_MISSING_DROP`; double consumption and the T182 outer-container loop capture are unchanged. No seed, pin, opcode, charge, or envelope changes for previously admitted programs; no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.30, Axiom 13 — three-digit literal lane and overflow sentinel; `T212`).** This additive record preserves every prior record, table, and §6.4 program verbatim. §7.2 records that seed literals now range `0..255` and `-Q(0)..-Q(255)`: the parser fold already accumulated multi-digit values by phase-1 re-entry, the accumulator overflow (`>255`, including 4+ digit forms) now invalidates into the existing sentinel `4294967295` + poison latch instead of wrapping mod 256, and the `lv` decode lanes in `emit.qnl`/`pipeline.qnl`/`dynemit.qnl` read the masked form identical to the sealed decode below 208 and correct through 255. Multi-digit operator operands remain sentinel-rejected. Seed LF digests updated (parser `98c4b622…`, emit `c988dd14…`, pipeline `0b937a85…`, dynemit `e58ef884…`); `lexer`/`types`/`cbor` untouched. No `src/qnlangc/src/*` or `src/qnir*` change; no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.31, Axiom 13 — dynemit wide-literal closure; `T213`).** This additive record preserves every prior record, table, and §6.4 program verbatim. §7.2 records that the draft.30 dynemit positive-≥128 frame divergence is closed: the seed was correct (`build_words` output dumps identical in structure for `Q(200)` and `-Q(255)` binds), and the 288-vs-291 B compare failure traced to the test harness `word_len` parameter (36 vs the required 37 output words for the 291 B envelope). `dynemit_lit200_byte_exact` and `dynemit_lit255_byte_exact` now pass byte-exact against the qnlangc reference with Rust/Python parity; `dynemit.qnl` bytes and LF digest `e58ef884…` are unchanged. No seed, pin, opcode, charge, or envelope changes; no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.32, Axiom 13 — dynamic `Q(store)` append index and minor corrections; `T218`).** This additive record supersedes the static-ordinal reading of the §7.1 `Q(store)(arr,v)` row and clarifies the §5.2 `Q(store)` row: the array append index is the dynamic `ARR_LEN(arr)` result, replacing the former source-order `CONST` ordinal, which miscompiled under `Q(2:if)` arms, `Q(fold)`/`Q(loop)` iterations, and interleaved containers. The charge is unchanged (`ARR_LEN` 4 U in place of `CONST` 4 U, plus `ARR_SET` 10 U) and `B_hat`/`F_max` peak liveness are unchanged; envelope bytes for array-store programs move and their test pins are re-harvested (`qchem` sha/bytes in `tests/fold.rs`). No seed `.qnl` uses `Q(store)`, so all seed pins are unchanged; the table form (`TBL_SET`) is unchanged. Minor corrections recorded here: the draft.29 record now cites §7.1 (not §7.2) for the LoopExit rows; the draft.13 §2.3 `Q(batch)` mention is superseded (draft.8 dropped it and no `Q(batch)` production exists in §4/§5.2); the §4 `arr_len`/`arr_get`/`arr_set` alternatives are realigned; the §5.2 `leash`/`metabolic_cap` second parameters read `qprim`; the §7.1 match charge cell reads `CMP 4` with the fold reusing the existing `CMP`; and the §6.4 `step` example (and its `qs_qlog.qnl` fixture) now tail-returns the joined `out : StepOut` instead of the hit-path-only `hit`. No new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.33, Axiom 13 — affine tail-transfer rules, tuple-container rejection, grammar precedence; `T220`).** This additive record preserves every prior record verbatim and closes the Q1/Q2/Q3 spec items of Deep Review v0.9. §2.3 gains the tail/break transfer clarification: a tail or break yield records no consumption by itself (consumption is by the consuming operations on the path, unanimity-reconciled, plus pattern-tail transfer), loop tails deliver only on exit edges while the latch re-feeds loop inputs (fold binders are the produced-version threading shape), `Q(halt_with)` arms participate in join unanimity, and the both-arms-break narrowing is recorded. §5.2 records that local tuple construction with a governed-container element rejects at gates with `E_UNSUPPORTED_TUPLE_CONTAINER` (previously admitted, packing the opaque scalar handle). §4 declares the parser precedence actually implemented: `binary` admits one operator over unary operands (nesting parenthesized), and head dispatch tries constructors, builtins, structured heads, then `qprim`. §5.7 gains the Rung-0 demarcation scoping `Q(bypass)` catalysis beyond Rung-0. Gates behavior for previously admitted legal programs is unchanged except the new container-in-tuple rejection; no seed, pin, opcode, or charge changes; no new glossary slug or `term.html` include; QnLang remains `[PENDING]`.

**Revision record (v0.1.0-draft.34, Axiom 13 — stale `Q(batch)` reference removal; `T231`).** This additive record preserves every prior record verbatim except the one correction it explicitly owns: the §2.3 tail/break transfer clarification (draft.33) listed `Q(batch)` among the consuming operations on a path. No `Q(batch)` production exists (§4/§5.2; draft.8 dropped it, as recorded at draft.32), so the listing is removed in place at §2.3. The draft.13 §2.3 mention and the draft.6/draft.8 records remain as historical text already superseded at draft.32. No grammar, charge, gate, seed, or pin change.

**Revision record (v0.1.0-draft.35, Axiom 13 — Gate-4/Gate-5 residual documentation; `T232`).** This additive record preserves every prior record verbatim and adds the two §6.2 residual notes owed since T209 (triage items Q6a/Q6b): Gate 4's `PROMOTE` witness is recorded as a raw-text substring test with an AST-witness prerequisite before any root lowering, and Gate 5's `proof` exemption is recorded as dead by design (no `proof` contract item exists in the parser's closed set; the substring test can fire only incidentally). No gate predicate, diagnostic, grammar, charge, seed, or pin changes; both behaviors remain fail-closed exactly as implemented.

**Revision record (v0.1.0-draft.36, Axiom 13 — AST-accurate Gate-4 `promote` witness; `T233`).** This additive record preserves every prior record verbatim except the Gate-4 trigger wording and the §6.2 residual paragraph it explicitly owns. Gate 4's raw-text `source.contains("PROMOTE")` witness is replaced by the parsed `promote` contract item (new `contract_item` alternative in §4; counted from `f.contracts` exactly as Gate 3 counts `nonzero`): a root/sqrt call without the item rejects `E_UNPROMOTED_ROOT`, and a textual `PROMOTE` in a string literal or comment authorizes nothing. This discharges the Q6a prerequisite recorded at draft.35; root lowering remains absent. No other gate, charge, seed, or pin changes.

**Revision record (v0.1.0-draft.37, Axiom 13 — Gate-5 dead `proof` exemption removal; `T234`).** This additive record preserves every prior record verbatim except the Gate-5 trigger wording and the §6.2 residual paragraph it explicitly owns. The G5 substring exemption (any contract string containing `proof`) is removed from `gates.rs`: no `proof` contract item exists in the parser's closed set, so the exemption could fire only incidentally (e.g. `Qs(proof, x)`). Container indices now reject `E_UNPROVED_INDEX` unconditionally, fail-closed, until a sanctioned AST proof item is designed; diagnostic expected/remedy text updated accordingly. This discharges the Q6b prerequisite recorded at draft.35/draft.36. No other gate, grammar, charge, seed, or pin changes.

**Revision record (v0.1.0-draft.38, Axiom 13 — agent-guidance completeness invariant; `T236`).** This additive record preserves every prior record verbatim. §6.3 gains the guidance-completeness invariant: every diagnostic carries non-empty `expected`/`actual`/`remedy`, and `modules.rs` import-site diagnostics now thread the `Q(use)` header span (root read/UTF-8 sites and the unclosed-meet site previously emitted the location-free `Span::default()`); the `diag()` span-less helper is removed so no future import diagnostic can silently lose its location. Static audit at this baseline: all 70 `Diag::new` sites carry non-empty guidance literals, with emptiness possible only through variables — now covered by the runtime invariant suite (`t236_diag_guidance`, parser/gates/modules batteries). No diagnostic code, gate predicate, grammar, charge, seed, or pin changes.

**Revision record (v0.1.0-draft.39, Axiom 13 — both-arms-break loop-tail reconciliation; `T237`).** This additive record preserves every prior record verbatim except the §2.3 both-arms-break sentence it explicitly owns. The T211 narrowing residual is closed: `tail_is_break` at loop walk now recognizes a branch tail whose every arm break-exits the enclosing loop (`node_break_exits`: direct breaks, blocks whose statements or tail break-exit, `If`/`Match` only when all arms do; nested loops/folds never count), so a body-local container consumed on every break snapshot is admitted with no fallthrough requirement — exactly the unconditional-direct-break rule generalized. A break arm that does not consume still rejects `E_AFFINE_MISSING_DROP` on its snapshot, and an inner-loop break does not waive the outer fallthrough. No other gate, grammar, charge, seed, or pin changes.

**Revision record (v0.1.0-draft.40, Axiom 13 — bypass identity elision subset; `T238`).** This additive record preserves every prior record verbatim and adds the §7.1 bypass-elision row: `A + Q(0)` / `A * Q(1)` (either side) with a direct numeric identity literal and a named simple-binding kept operand emit no binary op. The scope restrictions are normative, not incidental: literal–literal forms keep the emitted op because the Stage-2 seed emitters own that shape and byte parity with them is the self-bootstrap invariant (`pipeline_add00_byte_exact`, `dynemit_add00_byte_exact` stay green unmodified), and fold/loop/call results keep the emitted op because their block-arg registers are remapped at block boundaries (an unrestricted first cut broke `fold_lowering` and was narrowed same-task). The remaining `OP_BYPASS` rules (factorial, power, radical, geometric) have no Rung-0 surface ops and stay Layer-3 `[PENDING]`; the confluence certificate remains a QnIR v0.2 sealing prerequisite, so no confluent-suite claim is made.

**Revision record (v0.1.0-draft.41, Axiom 13 — SUB seed support; `T245`).** This additive record preserves every prior record verbatim. §7.2 gains the SUB seed-support paragraph: binary minus is encoded by `parser.qnl` (new `subp` state lane, bit-11 bind encoding, pending-lane suppression in `npact`) and selected by `dynemit.qnl` (per-slot sub flags threaded like the mul flag, tag `5 + issub + 2*ismul` at all three emission sites), verified byte-exact against the Rust reference on both the direct-bind and full-pipeline e2e paths; the three parked SUB probes are un-ignored as acceptance tests. Seed LF digests: parser `4fc0fcc6…`, pipeline `23e34169…` (import digest only), dynemit `8baf21db…`. The failed T244 surgical attempt and its byte-clean revert are of record in the T244 receipt; this landing differs by the `npact` pending suppression and parser-true bind encodings. No Rust lowering, gate, charge, or grammar change.

**Revision record (v0.1.0-draft.42, Axiom 13 — emit_program SUB fail-closed guard; `T248`).** This additive record preserves every prior record verbatim except the draft.41 pipeline digest it explicitly corrects. `pipeline.qnl` `emit_program` has no SUB selector (its instruction template selects ADD only), so a bit-11 SUB bind previously passed through and silently emitted `OP_ADD` (probe: `Q(9)-Q(4)` lowered to ADD, 9+4). The `iserr` fail-closed guard now ORs bit 11 from the four AST words, so SUB through this path yields the documented empty program (parity-tested), exactly like other invalid shapes; valid ADD paths are byte-identical. Related residual recorded, not fixed: `dynemit.qnl` canonicalizes binary operand order by rank for every op, so the non-commutative SUB is emitted in rank order (probe: `4-9` emits as `9-4`, evaluating `5` instead of `-5`); closing it requires regenerating the per-slot swap ladder with an `issub` gate (the T244-class structural edit), and a parked `#[ignore]` probe records it. New pipeline LF digest `d2e885cf…`.

**Revision record (v0.1.0-draft.43, Axiom 13 - SUB operand-order closure; `T249`).** This additive record preserves every prior record verbatim. T248 left the non-commutative SUB operand-order residual as a parked probe: `dynemit.qnl` canonicalized binary operands by rank for every op, so `4-9` emitted as `9-4` (evaluating `5`). T249 gates the rank-swap at each of the 3 slot sites by the pre-slot SUB flag (`sw_eff = sw * (1 - issub_pre)`; slot 1 uses `issub0`, slot 2 `t351s`, slot 3 `t522s`), adding 6 SSA lines and 18 RHS reference substitutions with zero renumbering. ADD/MUL/literal paths are unchanged because `issub_pre==0` preserves `sw_eff==sw`; SUB now keeps source `(lhs,rhs)` order. The parked `dynemit_sub49_byte_exact` (`Q(4)-Q(9) = -5`) passes un-ignored and `dynemit_mixed_sub_byte_exact` (`Q(2)->a; Q(4)-Q(9)->b = -5`, slot-2) passes direct byte-exact parity (Rust==Python, B_hat parity). Dynemit LF digest is now `2b94c1fdf3a44cf3ad40768fb5d819b47792925f5b0ae6f64d1fd0f3b883be36` (2479 lines, LF); other seed pins unchanged.

**Revision record (v0.1.0-draft.44, Axiom 13 - Stage-2 pipeline `cap(24)` stream widening; `T253`).** This additive record preserves every prior record verbatim. `pipeline.qnl` widens the `lex_all`/`parse_all` stream and token arrays from `cap(16)` to `cap(24)`: `lex_all` folds `[Q(1)..<Q(24)]`, `parse_all` pads tokens to 23 and appends the terminator at `tlen` before folding `[Q(1)..<Q(24)]` over the 23 parse steps, and a node-overflow guard (`hasroom = (plen < 16)`) holds the last `cap(16)` node slot once full so an invalid stream's repeated sentinel cannot write out of bounds; `emit_program` nodes stay `cap(16)` and its output stays `cap(56)`. The pipeline LF digest is now `15df1108a153023e3b6f7d3c6efdca258c39bad02a0f8cecd859bcd49bb6e3b3` (804 lines, LF); `lexer`/`parser`/`emit`/`dynemit`/`types`/`cbor` pins are unchanged. Stage-2 test harnesses raise the loud stream budget from 14 to 22 payload bytes (16 to 24 codes incl. terminators), add a valid 15-byte stream case (`3+4->x;200->y;;`, byte-exact against the reference with Rust==Python parity), and recalibrate measured `B_hat` bounds: pipeline drivers `64218` <= `65000` (was `40980` <= `42000`) and pipeline->dynemit e2e `73350`/`73550`/`73710` <= `74000` (was `60000`).

**Revision record (v0.1.0-draft.45, Axiom 13 - Stage-2 dynemit fixed-template 1-callee key-9 frame; `T258`).** This additive record preserves every prior record verbatim. `dynemit.qnl` adds `frame_envelope_callee1_fixed` (plus `patch_callee1_tail`/`keep80`) as a fixed-template Phase 2b.2 path: it calls the existing `frame_envelope` and patches 21 tail words (indices 46..66) to emit one precomputed callee record (callee 0, 1 scalar arg, 1 scalar ret, 1 block OP_RET), while `build_words`/`frame_envelope`/`frame_inner` remain bit-identical. This is explicitly **fixed-template framing, not general key-9/callee compilation** (no parser/pipeline callee syntax/plumbing). §7.2 records the updated dynemit LF digest and the bounded proof: qir-enc-5 reference 532B, Rust==Python QnIR SUCCESS scalar 42, exact trace parity, `B_hat_lower == B_hat_qnir == 13834`. No new glossary slugs or `{% include term.html %}` tags were introduced.

---

## 5. Type System, Built-in Signatures & Six Orthogonal Domains

### 5.1 Type system and `Q(variant)`

A QnLang type is a declared tuple `(domain, tag, bound, unit?, liveness)`; inference is absent. `Q(variant)` declares a closed sum, `Q(match)` eliminates it with exhaustive branches, and `Q(type)` names a structural type. A variant value carries its constructor tag and payload canonical bytes. Token-state transitions are explicit in source. The five-level `C|E|H|N|U` lattice is carried as a declared type attribute.

**[v0.1.0-draft.7; T112 update] Structural typing (`T97`/`T112`).** The compiler's type environment is a structural `QType` (`src/qnlangc/src/qtype.rs`), not raw strings: `QType::parse` is total (`Unknown` on unrecognized syntax), alias resolution chases `Q(type)` names with a visited-set cycle guard that terminates deterministically and fails closed (an unresolved cycle stays an `Alias` with no bound), and a `Contract` suffix (`T![...]`) **delegates `bound_hi`, `range`, and `is_known_scalar` to its base** (as `tuple_fields`/`array_parts` already did). Under **T112**, `resolve(env)` recurses into `Contract.base` using the same visited-set guard, so aliases inside a suffix (`T![...]`) resolve through the environment while a contract alias cycle still fails closed; the pre-T112 legacy non-scalar/`None` reading is superseded. No inference is introduced; the declared tuple remains authoritative.

### 5.2 Explicit built-in signatures

All built-ins used by §4 or §6 have exactly one declared signature:

| Built-in | Signature | Notes |
|---|---|---|
| `Q(anchor)` | `Q(anchor) a : qprim : qtype;` | Declares a local genesis anchor; no hardcoded genesis (`E_LOCAL_GENESIS_HARDCODE`). |
| `Q(metric)` | `Q(metric) m : eta(s : sint, p : sint, r : sint);` | Declares a metric tensor signature. |
| `Q(metric_dot)` | `(a : Qd[..], b : Qd[..]) -> Qm[..]` | Exact contraction; never `·`. |
| `Q(blanket)` | `Q(blanket) b { sense:P; state:P; act:P };` | Declares a three-phase blanket type. |
| `Q(mode)` | `Q(mode) L0..L3;` | Header declaring the permitted inference mode. |
| `Q(0)<unit(...)>` | `qprim` with unit suffix | Canonical typed zero; `/` inside unit is dimensional ratio. |
| `scale_leaf` | `(x : Qleaf<..>) -> Qleaf<..>` | Rescales leaf at declared zoom. |
| `align` | `(x : Qleaf<..>) -> Qleaf<..>` | Aligns zoom/axis tuple. |
| `zoom` | `(x : Qm[..], z : z_min) -> Qm[..]` | Exact zoom projection. |
| `z_min` | `ident` constant | Minimal-zoom selector. |
| `.exact?` | postfix `(Qm[..]) -> bool` | True iff remainder is `Q(0)`. |
| `modal_as` | `(v : T, m : ident) -> T!m` | Declares a modal view; no domain leak. |
| `Q(arr_new)` | `<T, cap(N)> -> Q(array)<T, cap(N)>` | Linear container constructor. |
| `Q(arr_len)` | `(arr : Q(array)<T, cap(N)>) -> u64` | Immutable borrow; does not consume `arr`; `0 <= len <= N`. |
| `Q(arr_get)` | `(arr : Q(array)<T, cap(N)>, idx : u64) -> T` | Immutable borrow; does not consume `arr`; static `idx >= N` or negative `idx` rejected by Gate 2/5; dynamic `idx >= len` resolves to `EXPRESSION_TOO_COMPLEX`. |
| `Q(arr_set)` | `(arr : Q(array)<T, cap(N)>, idx : u64, v : T) -> Q(array)<T, cap(N)>` | Linear consume of `arr`, returning a fresh version; overwrite `0 <= idx < len`, or contiguous append `idx == len && len < N`; `idx > len` or `idx >= N`, negative `idx`, or out-of-bounds value resolves to `EXPRESSION_TOO_COMPLEX`; static violations rejected by Gate 2/5. |
| `Q(store)` | `(arr : Q(array)<T, cap(N)>, v : T) -> Q(array)<T, cap(N)>` / `(tbl : Q(table)<K, V, cap(N)>, (k : K, v : V)) -> Q(table)<K, V, cap(N)>` | Linear consume returning a fresh version (array form appends at the dynamic `ARR_LEN` index; table form overwrites by key); lowers to `ARR_SET` (tag 20) / `TBL_SET` (tag 27). |
| `Q(drop)` | `(c : Q(array)<T, cap(N)> \| Q(table)<K, V, cap(N)>) -> !` | Terminal linear consumption point; unit result, never a value. As a statement it is the affine consumption point; its lowering is the same zero-cost identity (T207). Value-position uses (bind target, operand, argument, or tail) are rejected at gates (T208). |
| `Q(2:cons)` | `(a : T, b : U) -> Q(tuple)<T, U>` | Pair construction; lowers to `TUPLE` (tag 3) with two field bounds. Governed-container operands (and container elements of tuple literals) reject with `E_UNSUPPORTED_TUPLE_CONTAINER` (T220): no container-in-tuple representation exists, so `OP_TUPLE` would pack the opaque scalar handle. |
| `Q(tbl_new)` | `<K, V, cap(N)> -> Q(table)<K, V, cap(N)>` | Linear table constructor. |
| `Q(halt_with)` | `(r : receipt) -> !` | Terminal exit; requires `may_emit(r)`. |
| `Q(cut)` | `(v : T) -> T` | Declared proof/search cut; preserves value. |
| `Q(falsify)` | `Q(falsify) f(params) contract_tag block` | Proof-shaped declaration; requires `may_emit`. |
| `Q(reuse)` | `(v : T) -> T` | Two-axis memoized reuse at declared tier. |
| `may_emit` | `(v : T, tag : ident) -> bool` | Emission authorization under `Φ_status`. Lowering evaluates the operand under its own bound, discards its ref, and emits bool `CONST 1` (4 U, T208); the `bool` result is a lowered SSA value independent of the operand's value and bound. |
| `leash` | `(e : Qphy<unit(U),T>, Emax : qprim) -> Qphy<unit(U),T>` | Physical dissipation clamp. |
| `metabolic_cap` | `(b : Blanket, cap : qprim) -> Blanket` | Qbio metabolic clamp. |
| `Q(band)` / `Q(bor)` / `Q(bxor)` | `(a : u w, b : u w) -> u w`, `w ∈ {8,16,32,64}` | Fixed-width bitwise; both operands must satisfy `0 <= x < 2^w` (`G2`/`G14`). Lowers to `qir-enc-5` tags `32`/`33`/`34`. |
| `Q(bshl)` / `Q(bshr)` | `(a : u w, s : u w) -> u w`, `w ∈ {8,16,32,64}` | Logical shift; `0 <= s < w` (`G2`/`G14`); result masked to `w` bits. Lowers to tags `35`/`36`. |
| `Q(hash)` | `(x : T, b_bnd : Q(k)) -> Q(tuple)<u64, u64, u64, u64>` | Governed SHA-256 over canonical §2.6 bytes; static bound `1 <= b_bnd <= 65536`; F14 charge `160 + 130 * ceil(b_bnd / 64)` U; lowers to tag `37`. |
| `~x` | `(x : u w) -> u w`, `w ∈ {8,16,32,64}` | Fixed-width bitwise NOT; `0 <= x < 2^w` (`G2`/`G14`); `qir-enc-5` only. Lowers to `BXOR(x, 2^w - 1)` (tags `34`, `1`). |
| `-x` | `(x : scalar) -> scalar` | Unary negation of a declared scalar; lowers to `SUB(CONST 0, x)` (tags `1`, `6`) under the declared result bound. `-Q(k)` remains a signed `qprim` literal, not this production. |
| `a && b`, `a \|\| b` | `(a : scalar, b : scalar) -> bool` | Non-short-circuit logical composition; each operand normalizes to exact `{0,1}` (true iff nonzero), then `&&` is `MUL` and `\|\|` is `1 - (1-a)(1-b)` (tags `10`, `7`, `6`). |
| `Q(div_euc)` / `Q(mod_euc)` | `(a : T, b : T) -> T` | Exact Euclidean quotient/remainder over `DIV(8)` / `MOD(9)`; `a = b*q + r` with `0 <= r < \|b\|`; G3 requires an explicit `nonzero(b)` contract item. |

### 5.3 `Qs`

`Qs` authors intent and epistemic delegation: `Q(blade) <= 16`, `TermH`, the `C|E|H|N|U` lattice, `N` containment, `sim<C, H>`, `Q(agent)`, and the `I/P/S` grounding ladder of {% include term.html id="qs-history-library" text="Qs History Library" %}. Emission is mediated by `may_emit(...)` and projected through `Φ_status`; the projection is a reporting boundary. The intent carrier is the {% include term.html id="intent-contract" text="Intent Contract" %} of `docs/qs.md`.

### 5.4 `Qlog`

`Qlog` contributes `Q(pattern)` (`R_road` segment) and `Q(workflow)` (chained receipt vector), with `Q(mode) L0..L3`. `Q(abduce)`, `Q(anchor)`, `Q(prefetch)` are Rung 1 except where `Q(anchor)` is used as the local genesis built-in above. The two-axis `Q(reuse)` macro-hop is the only admitted Rung-0 compression morphism. The {% include term.html id="q-patterns" text="Q(pattern)" %} / {% include term.html id="q-workflows" text="Q(workflow)" %} glossary definitions bind these terms.

### 5.5 `Qm`

`Qm` provides exact arithmetic: `Q(kappa)`, `Qleaf`, `zoom`, `.exact?`, `z_min`, `align`, `scale_leaf`, `eta(p,q,s)`, `Q(root)`, `Q(cf)`. {% include term.html id="zoom-z" text="zoom z" %}, {% include term.html id="remainder-r" text="remainder r" %}, and {% include term.html id="dimension-d" text="dimension d" %} are canonical CAE node attributes; {% include term.html id="terminal-exactness" text="Terminal Exactness" %} discharges a remainder of `Q(0)`. `Q(root)` and `Q(cf)` are symbolic generators of `docs/qm.md`.

### 5.6 `Qphy`

`Qphy` declares `Qphy<unit(...), T>` and `Q(0)<unit(...)>` typed quantities, five declared physical anchors, and `leash(...)`. Units are part of the type; `Q(0)<unit(J)>` and `Q(0)<unit(s)>` are distinct. No wall-clock or unmetered energy source is admitted. The physical anchors are those registered in `docs/qphy.md`; QnLang names them, it does not re-derive them.

### 5.7 `Qchem`

`Qchem` requires `∩ C_Qs = empty`, `S·v = Q(0)` expressed in source as `Q(metric_dot)(S, v) = Q(0)` (zero Unicode dot), explicit `Q(2:chirality)`, and `Q(bypass)` catalysis. A `Q(domain) (Qchem, Qm)` header enforces abiotic isolation mechanically: no `Qs` identifier may appear in a `Qchem` example. Stoichiometry is exact under `Qm`. **Rung-0 demarcation (v0.1.0-draft.33):** the catalysis and chirality requirements above are scoped beyond Rung-0 — at Rung-0 `Q(bypass)` and bare symbolic `Q(6:sym)` values fail closed with `E_LOWERING_AMBIGUOUS` (T207, §3.2), so no Rung-0 program can satisfy the catalysis clause, and the §6.4 worked example is read under this demarcation.

### 5.8 `Qbio`

`Qbio` contributes `Q(blanket) { sense; state; act }` and `metabolic_cap`. The blanket partitions observation, internal state, and action; all three are explicit morphisms. `metabolic_cap` is a declared budget ceiling; it forbids implicit growth. {% include term.html id="qbio" text="Qbio" %} is an orthogonal projection, not a Layer 4.

### 5.9 Cross-domain contracts

`qs_history.md` contributes the `I/P/S` ladder, `Q̂(0)` schema portability, and a wall-clock ban. `qstructures.md` contributes the five-row contract schema; Rung-0 checks **Locality**, **Determinism**, and **Work** against the `QO-17` cache tiers. Footprint is checked through {% include term.html id="metric-envelope" text="Metric Envelope" %}, exhaustion through {% include term.html id="metric-exhaustion" text="metric exhaustion" %}, and all crossings through the {% include term.html id="simemp" text="SIMEMP" %} constraints. {% include term.html id="structural-indirection" text="Structural Indirection" %} lets these contracts evolve independently of concrete hardware.

---

## 6. Zero-Concession Compiler (`qnlangc`) & Dual-Channel Diagnostics (`R12'`)

### 6.1 Compiler principle

`qnlangc` admits no concession: every bound, unit, domain, and lifetime is declared. It lowers CAE-AST to `Qexpr` and then to the explicitly selected target `qir-enc-4` or `qir-enc-5`; it never invents a default and never silently drops a receipt. Diagnostic totality is the `R12'` obligation: every rejected program receives both a machine tuple and a human summary. Immutable scalars are copyable; governed containers are linear across `Q(store)` / `Q(arr_set)` / `Q(drop)`; SSA names are never rebound (`E_NAMESPACE_COLLISION`, enforced ahead of the 14 gates).

### 6.2 Fourteen semantic gates

| # | Gate | Trigger |
|---:|---|---|
| 1 | `E_NO_NAKED_NUM` | A numeral appears outside `Q(k)` / `-Q(k)`. |
| 2 | `E_BOUND_OVERFLOW` | A value or anchor exceeds its declared `qtype` bound; for `Q(arr_get)`/`Q(arr_set)`, also a statically known negative index, static `idx >= N`, or a `Q(arr_set)` value exceeding `elem_bnd`. |
| 3 | `E_POSSIBLE_DIV_ZERO` | A quotient is admitted without a nonzero proof. |
| 4 | `E_UNPROMOTED_ROOT` | A negative even root reaches an exit without a `promote` contract item. |
| 5 | `E_UNPROVED_INDEX` / `E_UNHANDLED_MISS` | An indexed/loaded access lacks an `or_else` branch (container indices have no sanctioned proof mechanism), except `Q(arr_get)`/`Q(arr_set)` dynamic indices, which are not rewritten to `Q(load)` miss routing; `Q(arr_get)` adds no `or_else`. For `Q(arr_get)`/`Q(arr_set)`, Gate 5 rejects a statically known negative index or static `idx >= N`, and Gate 5 rejects static `Q(arr_set)` `idx > len` when `len` is known; admitted dynamic out-of-bounds access has QnIR `EXPRESSION_TOO_COMPLEX`. `Q(load)` retains its required `or_else`. |
| 6 | `E_UNBOUNDED_CONTROL` | A loop or fold lacks `trip(K)` / `cap(N)`. |
| 7 | `E_UNCONSERVED_REMAINDER` / `E_UNALIGNED_ZOOM` | Zoom drops or misaligns a remainder. |
| 8 | `E_MODAL_OR_DOMAIN_LEAK` | A value crosses a declared domain or modal view. |
| 9 | `E_UNIT_MISMATCH` | A `Qphy<unit(...)>` operation mixes units. |
| 10 | `E_GROUNDING_VIOLATION` | An `I/P/S` or domain grounding declaration is absent. |
| 11 | `E_LOCAL_GENESIS_HARDCODE` | A genesis constant is used without `Q(anchor)`. |
| 12 | `E_IMPLICIT_WALLCLOCK` | Host time or unmetered energy is referenced. |
| 13 | `E_UNDECLARED_TERMINAL_STATUS` | A terminal exit lacks `may_emit(...)` authorization. |
| 14 | `E_SMAX_OR_BUDGET` | Structural DP states exceed `S_max = 4096` or declared budget is insufficient. |

Plus the standing invariant `E_NAMESPACE_COLLISION`: SSA names are never rebound. A program passing all gates is *admissible*, not proven.

**Gate-8/11/13 AST enforcement (v0.1.0-draft.27; `T209`).** Gates 8 and 13 authorization is AST-accurate: a contract tag `![may_emit(...)]` (counted from the parsed contract items) or an expression `may_emit(...)` call (either form, by effective callee name) authorizes; a textual `may_emit(` inside a string literal authorizes nothing. Under a `may_emit = false` profile both forms reject with gate 13, alongside `emit` and `Q(halt_with)` in either call form. Gate 11 fires only on a real `Q(0)` qprim node in the arena when no `Q(anchor)` is declared; a textual `Q(0)` in a string does not fire. Gate 4's `PROMOTE` witness remains a textual check (no AST form exists), and the §3.1 lexical hygiene scan remains textual by design.

**Bootstrap-profile gate refinements (v0.1.0-draft.4).** Under `--target qir-enc-5`, gate 2 (`E_BOUND_OVERFLOW`) rejects a bitwise operand outside `0..2^w-1` and a `Q(hash)` byte bound outside `1..=65536`; gate 14 (`E_SMAX_OR_BUDGET`) rejects `s >= w` on `Q(bshl)`/`Q(bshr)` and applies the SCC-additive structural count `Σ_i |SCC_i|·(trip+1)^|BE_i| <= 4096` to declared `trip(K)` loops. Under `--target qir-enc-4` the same constructs are rejected as target mismatches; no target is ever inferred from source.

**DCC-profile gate refinements (v0.1.0-draft.7; `T94`/`T96`/`T98`).** The `Q(dcc)` header is closed over the registry of `docs/dcc_profile.md` §3: `d`, `dc`, `dcc0`..`dcc4` are the baseline aliases; `dcc_pure_1` and `dcc_strict_1` are the tight profiles; an unregistered identifier is gate 10 `E_GROUNDING_VIOLATION`. Under a `may_emit = false` profile, `emit`, `Q(halt_with)`, and `![may_emit(...)]` are gate 13 `E_UNDECLARED_TERMINAL_STATUS`. Gate 14 uses the profile's `S_max` (`4096` or `1024`) for `![budget(W U)]`, `trip(K)`, and the declared trip product `∏(trip_i+1)`; it also rejects a longest `OP_CALL` chain above `c_max` or a callee parameter count above `f_max` (the callee count is never a depth bound). Lowering rejects a target encoding above the profile's `enc_max` with `E_TARGET_MISMATCH`. `Q(use)` imports attenuate by the meet `P_eff = P_inner ⊓ P_ctx`; an unclosed meet fails closed (`E_GROUNDING_VIOLATION`) and never escalates to the baseline `d` (see `docs/dcc_profile.md` §3.1/§4).

**Gate-14 conflict resolution (v0.1.0-draft.8; `T112`; `SUPERSEDES_FOR_CURRENT_CONTEXT` for the draft.4/draft.7 wording under `docs/boc.md` §9.8).** The draft.4 `Σ_i |SCC_i|·(trip+1)^|BE_i|` sentence recorded the Step-6.3a design target, not the implemented default checker; both earlier paragraphs remain valid in their original context. The current rule is target-explicit: `gates::check` (the default and every pre-T112 caller, i.e. `qir-enc-4`) applies the **Cartesian** structural bound `∏(trip_i + 1) <= s_max`; `--target qir-enc-5` calls `gates::check_with_target` (**T112**), which applies the **SCC-additive** count — nested loops within one SCC multiply `(trip+1)`, disjoint sequential loops sum, and the sum must be `<= s_max`. Both retain the per-site `trip(K) <= s_max`, the `c_max` call-chain ceiling, and the `f_max` callee-`argc` ceiling. `![budget(W U)]` is a work quantity: Gate 14 checks it against `P.work_budget` **only when `Some`**, never against the `S_max` state cardinality; `lower.rs` remains the authority for `B_hat <= declared budget` (`E_SMAX_OR_BUDGET`). For `Q(use)` imports the asymmetric `P_eff = P_root ◁ P_lib` of `T107` applies, not the symmetric meet (see `docs/dcc_profile.md` §4).

**Trip-ceiling and scope-isolation refinements (v0.1.0-draft.9; `T129`/`T132`/`T138`/`T139`/`T140`).** The `dcc_loop_1` profile (`qir-prof-loop-1`, `trip_ceiling = 8`) is registered in `dcc.rs` with full fieldwise meet `⊓` and attenuation `◁` closure (`T138`; `canonical_ident` discriminates on `trip_ceiling`, so a trip-8 tuple never canonicalizes to `d`). Under a profile with `trip_ceiling > 1`, `Q(loop)` and `Q(fold)` lower to real `BR` back-edge loops, so Gate 14 rejects a declared `trip(K)` above the ceiling, and a statically declared literal fold iteration count above the ceiling, with `E_SMAX_OR_BUDGET` and no envelope (`T139`/`T140`). Fold iteration counting is the `fold_iters` rule: `hi - lo` for `[lo..<hi]`, `hi - lo + 1` for inclusive `[lo..hi]`, `0` when empty or reversed; literal counts join the SCC-additive state sum exactly like `Q(loop)` trip sites **only** under `trip_ceiling > 1` (the `qir-enc-4` Cartesian product remains over `trip(K)` sites). Dynamic range endpoints carry no static count: they are evaluated at runtime by the lowering and bounded only by the back-edge DP budget (the static-vs-dynamic split). Gate state is lexically scope-isolated: `Facts.types` is keyed by `(scope, name)` with parent-chain resolution to program scope plus a separate alias map (`T129`), and the affine `consumed` set is keyed by declaring scope so same-named containers in sibling scopes neither cross-trigger nor mask `E_AFFINE_DOUBLE_CONSUME` / `E_AFFINE_USE_AFTER_CONSUME` / `E_AFFINE_MISSING_DROP` (`T132`). Trip-1 profiles keep every legacy admission exactly (Stage-1 folds such as `[1..<14]` are uncounted and unrolled as before).

**`OP_CALL` linear container refinements (v0.1.0-draft.10; `T150`, implementing `docs/qnir_calls.md` §8.2.1).** `E_UNSUPPORTED_CALL_CONTAINER` is lifted for scalar-element linear containers: `Q(array)<T, cap(N)>` and `Q(table)<K, V, cap(N)>` parameters and return types with `N >= 1` whose element/key/value types resolve to statically known scalars are admitted, emit `rtag = 2` boundary signatures matching §8.2.1, and cross frames by affine move. Caller-side, each container argument is a consuming move in its declaring scope: passing the same container twice in one call is `E_AFFINE_DOUBLE_CONSUME`, any post-call borrow or consuming use of the moved sid is `E_AFFINE_USE_AFTER_CONSUME`, and moved-out arguments need no caller `Q(drop)`. Callee-side, container parameters are owned linear containers in the callee scope: they must be consumed (`Q(drop)`/`Q(arr_set)`/`Q(store)`) or transferred out by the tail return, else `E_AFFINE_MISSING_DROP`; container-typed call results bind as fresh linear containers in the caller and likewise require consumption. Nested containers (container-of-container elements) and non-scalar element shapes remain fail-closed with `E_UNSUPPORTED_CALL_CONTAINER`, as do missing-capacity signatures.

**In-DP folding, maximal-prefix pricing, Gate-14 uniformity, and path-sensitive affine (v0.1.0-draft.13; `T181`/`T182`).** `lower::dp_charge` prices each `OP_CALL` site inside the DP at `base + folded[cid]` per traversal (callee interiors computed bottom-up, descending cid; the flat `direct[]`/`cur_direct` summation is removed) and prices pruned back-edge prefixes maximally (ending before the latch charge), so `lower B_hat == QnIR B_hat` exactly on loop-call, mutually-exclusive-arm, and nested loop-in-callee shapes (`T181` falsifiable parity tests; emitted bytes unchanged). Gate 14 under `trip_ceiling > 1` prices **every** emitted back-edge — loops and literal/dynamic folds alike — at the uniform `(trip_ceiling + 1)` factor (SCC-additive sum and Cartesian product alike), matching QnIR's pre-DP `S_max` gate; the separate `trip(K) <= trip_ceiling` and literal-`fold_iters <= trip_ceiling` range checks are unchanged, and `trip_ceiling = 1` unrolled behavior is unchanged. Affine consumption is path-sensitive per §2.3 (branch snapshots reconciled at joins; sequential `Q(2:split)` arms; loop-capture ban with fold-binder, loop-local, and carried-version exemptions; bare-expression `E_AFFINE_MISSING_DROP`). Honest residual gap: Gate 14's `f_max` check still covers callee `argc` only (compiler-side peak-liveness parity with QnIR T127/T177 remains open; see `docs/dcc_profile.md` §5 draft.6). Superseded in part at draft.15 (`T192`): `lower_with_target` now enforces the exact per-callee metric `max(peak, max_b arity(b)) <= f_max` over the emitted blocks on the emission path; Gate 14's pre-lowering `argc` conjunct is retained and gates-only `--check` remains `argc`-only (see `docs/dcc_profile.md` §5 draft.7).

**`--check` lowering parity (v0.1.0-draft.21; `T203`).** `qnlangc --check` now runs the non-committing lowering analysis (`analyze_with_target`, mirroring `--expose`) on gate-clean programs and merges its diagnostics: exact `F_max` peak-liveness exceedances and declared-budget overruns reject `--check` with `E_SMAX_OR_BUDGET` identically to the emission path, and lowering-only diagnostics (`E_LOWERING_AMBIGUOUS`, target mismatch) likewise surface at check time. Gate-dirty programs short-circuit without lowering, so their diagnostic sets are unchanged. The draft.15 gates-only residual is superseded for the current context; Gate 14's pre-lowering `argc` conjunct is retained verbatim.

**Gate-4 `PROMOTE` witness residual (v0.1.0-draft.35; `T209`/`T232`; closed at draft.36/`T233`).** Gate 4's authorization witness was the raw-text test `source.contains("PROMOTE")` in `gates.rs` (G4), under which the token `PROMOTE` inside a string literal or comment satisfied the gate exactly as a deliberate promotion marker would (the false-positive class closed for Gates 8/11/13 at draft.27). **Closed at draft.36 (`T233`):** the witness is now the parsed `promote` contract item counted from contract items, exactly as Gate 3 counts `nonzero`; a textual `PROMOTE` authorizes nothing. Root lowering remains absent, so the AST witness presently guards a path with no admission riding on it; any future root-lowering work inherits the counted-item witness, never the textual one.

**Gate-5 `proof` exemption residual (v0.1.0-draft.35; `T209`/`T232`).** Gate 5's exemption tests whether any declared contract string contains the substring `proof` (`gates.rs` G5). The parser's closed contract-item set (`parse_contract_item`: `Qs`, `Qphy`, `Qbio`, `Qchem`, `Qlog`, `budget`, `leash`, `metabolic_cap`, `may_emit`, `nonzero`) contains no `proof` item, so the exemption is dead by design — satisfiable only incidentally, e.g. by naming a `Qs(proof, ...)` identifier, and never through a designed proof-carrying contract (the Gate-3 `nonzero(...)` item is distinct and does not contain the substring). Ordinary indexed access without `or_else` therefore rejects `E_UNPROVED_INDEX` fail-closed. **Prerequisite:** any future proof-carrying index admission MUST replace the substring test with an AST proof witness first; until then the exemption is inert documentation of intent, not an admission path. **Closed at draft.37 (`T234`):** the substring test is removed from `gates.rs` G5; container indices reject `E_UNPROVED_INDEX` unconditionally (fail-closed), and any future proof item must be AST-counted like `nonzero`/`promote` before it can exempt.

### 6.3 Dual-channel diagnostics

**Channel A — agent tuple:** `(code, span, term_id, expected, actual, remedy, receipt_ref)`.

**Channel B — `qir-verbalizer-1` NL summary:**

```text
qir-verbalizer-1: <code> at <file>:<line>:<col> — <short>; expected <expected>, got <actual>; remedy <remedy>
```

Both channels are emitted for every diagnostic. The {% include term.html id="receipt" text="receipt" %} is the shared evidence boundary; the NL summary is a rendering, not a second diagnosis.

**Agent-guidance completeness (v0.1.0-draft.38; `T236`).** Every diagnostic emitted on either channel carries non-empty `expected`, `actual`, and `remedy` fields: a rejection always states what was expected, what was found, and the concrete next step, so a generative agent can act on the feedback without guessing (the corrective signal for the `Q(rsi)` loop). Import-site diagnostics (`Q(use)` read, digest, cycle, path-safety, and unclosed-meet failures in `modules.rs`) carry the declaring header's span; the only location-free diagnostics are root file read/UTF-8 failures, whose `actual` names the file. Stricter-than-host-compiler is the Alpha direction (T233–T236): authorization witnesses are AST-counted, dead exemptions are removed rather than left as traps, and guidance-field completeness is invariant-tested (`t236_diag_guidance`).

**Verbose telemetry (v0.1.0-draft.28; `T210`).** `qnlangc --verbose` (all modes) adds deterministic telemetry — `b_hat`, `u_op_crit` (= `b_hat − 20`, the critical-path compute term; the tier-hits term of `U_crit` is 0 in the flat per-op charge model, and no tier table is declared in the DCC profile), per-declaration budget pairs, per-callee `F_max` metrics, and Gate-14 `S_max`/`C_max` counts against profile caps, all exact integers — plus observation-only host phase walls (integer ms) kept in a separate `observation` object. Telemetry never enters CBOR, the Exposer readback body, budgets, or any admission decision; default output without `--verbose` is unchanged.

### 6.4 Worked reference examples

Each example below is a complete `program` under §4 and satisfies all 14 gates plus the standing namespace invariant.

**Qm** — exact arithmetic, declared bounds, ranges, remainders:

```text
Q(dcc) dcc0;
Q(kappa) dyadic;
Q(domain) Qm;
Q(mode) L0;
Q(type) T : Qm[-255..255];
Q(anchor) zero : Q(0) : T;
Q(metric) met : eta(2,3,5);
Q(1) -> lo : T;
Q(4) -> hi : T;
[lo..hi] -> rng : Qm[-255..255];
-Q(3) -> a : T;
scale_leaf(a) -> sl : T;
align(sl) -> al : T;
zoom(al, z_min) -> v : T;
v.exact? -> exact : bool;
emit receipt;
```

**Qphy** — typed physical quantity with leash:

```text
Q(dcc) dcc1;
Q(kappa) dyadic;
Q(domain) Qphy;
Q(mode) L0;
Q(type) Jt : Qphy<unit(J), Qm[-255..255]>;
Q(anchor) jzero : Q(0)<unit(J)> : Jt;
Q(metric) ph : eta(1,1,1);
Q(0)<unit(J)> -> energy : Jt;
leash(energy, Q(4)) -> leashed : Jt;
may_emit(leashed, receipt) -> authorized : bool;
emit receipt;
```

**Qchem** — abiotic stoichiometry, linear array, metric_dot flux fold:

```text
Q(dcc) dcc2;
Q(kappa) fact;
Q(domain) (Qchem, Qm);
Q(mode) L1;
Q(type) Stoich : Qm[-255..255];
Q(type) Pair : Q(tuple)<Stoich, Stoich>;
Q(anchor) zero : Q(0) : Stoich;
Q(metric) ch : eta(1,1,1);
Q(variant) Species { A(s : Stoich), B(s : Stoich) }
Q(2:cons)(Q(0), Q(1)) -> pa : Pair;
Q(2:cons)(Q(1), Q(0)) -> pb : Pair;
Q(arr_new)<Pair, cap(2)> -> arr : Q(array)<Pair, cap(2)> ![budget(20 U)];
Q(store)(arr, pa) -> arr1 : Q(array)<Pair, cap(2)>;
Q(store)(arr1, pb) -> arr2 : Q(array)<Pair, cap(2)>;
Q(fold) arr2 over [Q(0)..<Q(2)] init(Q(0)) as (acc, i) { -> acc + Q(1) } -> flux : Stoich;
Q(drop)(arr2);
Q(metric_dot)(pa, pb) = zero -> balanced : bool;
emit receipt;
```

**Qbio** — blanket phases and metabolic clamp:

```text
Q(dcc) dcc3;
Q(kappa) dyadic;
Q(domain) Qbio;
Q(mode) L2;
Q(type) BioT : Qm[0..255];
Q(blanket) Blanket {
  sense : x : BioT;
  state : s : BioT;
  act : a : BioT;
}
Q(anchor) bzero : Q(0) : BioT;
Q(metric) bio : eta(1,1,1);
Blanket -> inst : BioT;
metabolic_cap(inst, Q(64)) -> clamped : BioT;
may_emit(clamped, receipt) -> ok : bool;
emit receipt;
```

**Qs + Qlog** — pattern/workflow, table, load miss, modal view, authorized exits:

```text
Q(dcc) dcc4;
Q(kappa) dyadic;
Q(domain) (Qs, Qlog);
Q(mode) L3;
Q(type) KeyT : u64;
Q(type) StepOut : Q(tuple)<bool, u64>;
Q(anchor) kzero : Q(0) : KeyT;
Q(metric) lg : eta(1,1,1);
Q(variant) Step { Hit(o : StepOut), Miss(o : StepOut) }
Q(falsify) bad(k : KeyT) ![Qlog, may_emit(receipt)] {
  Q(halt_with)(receipt);
}
Q(pattern) step(k : KeyT) -> StepOut ![Qlog, budget(64 U)] {
  Q(tbl_new)<KeyT, bool, cap(2)> -> tbl : Q(table)<KeyT, bool, cap(2)> ![budget(20 U)];
  Q(store)(tbl, (k, Q(1))) -> tbl1 : Q(table)<KeyT, bool, cap(2)>;
  Q(load)(tbl1, k) @[trip(1)] -> hit or_else {
    Q(cut)(Q(0));
    -> (Q(0), Q(0))
  } -> out : StepOut;
  Q(drop)(tbl1);
  -> out
}
Q(workflow) route(k : KeyT) -> StepOut ![Qlog, budget(80 U), may_emit(receipt)] {
  step(k) -> res : StepOut;
  Q(reuse)(res) -> memo : StepOut;
  -> memo
}
modal_as(route, Qlog) -> view : Qlog;
emit receipt;
```

The {% include term.html id="terminal-exactness" text="Terminal Exactness" %} rule is exercised when a remainder is `Q(0)`; the {% include term.html id="universal-envelope" text="Universal Envelope" %} carries receipt bytes; {% include term.html id="derivative-work" text="Derivative Works" %} and {% include term.html id="scaling-threshold" text="scaling threshold" %} governance remain under the SSL, not source syntax.

---

## 7. `R11'` Lowering Overview & Self-Bootstrap Ladder

### 7.1 Lowering overview

`R11'` requires a simulation relation from source to QnIR. Rung-0 expresses it as three deterministic steps, not a proof of a theorem:

1. **CAE-AST normalization** — hash-cons, apply `Q(bypass)` identities bottom-up, sort commutative children, freeze `z_min`. (The `Q(bypass)` clause is `[PENDING]` in `qnlangc`; see the §7.1 table row below and `docs/qexpr.md` §4.6.1 for the Layer-3 suite, T207.)
2. **Domain erasure** — `Qm`/`Qs`/`Qlog`/`Qphy`/`Qchem`/`Qbio` annotations become declared bounds, units, and receipt tags.
3. **Encoding lowering** — normalized DAG flattens to the explicitly selected target (`qir-enc-4` or `qir-enc-5`) with explicit `trip(K)`, `cap(N)`, `budget(W U)`; byte grammar is owned by QnIR companions. `qnlangc --target qir-enc-4|qir-enc-5` is explicit; no target is guessed.

**Closed Rung-0 `R11'` Lowering Table [v0.1.0-draft.4; additive bootstrap rows].** Each row is the one declared mapping for its construct; nothing below is resolved by convention or implementation accident. Stage 0B emits a single entry block (block 0): bounded structured control is flattened into that block with explicit declared ceilings, and the fallback block id of a load is carried as an operand witness. Multi-block CFG synthesis remains a Step-6.3 obligation and is not improvised here. Charges are `qir-prof-ext-calls-1` (§8.4): `gateway = 20 U`; core `4 U`; `ARR_NEW`/`TBL_NEW`/`ARR_LEN`/`*_ROOT` `4 U`; `ARR_GET`/`TBL_GET`/`TBL_AT` `8 U`; `ARR_SET`/`TBL_SET` `10 U`; `*_BATCH` `16 U`; `OP_CALL = 4 + 2·argc`; `OP_RET = 4 + 2·retc`. `B_hat` of a declaration is `gateway + Σ` site charges; at a call site the callee's **interior** bound is folded as one site-stable charge (§8.4), never its gateway twice. A `![budget(W U)]` on a top declaration is checked as `B_hat <= W`; one embedded in a `qtype` constrains only that container site. No budget is silently raised.

| Source construct | Declared `qir-enc-4` / `qir-enc-5` lowering | Charge |
|---|---|---|
| `Q(k)`, `-Q(k)`, `Q(k)<unit(u)>` | `CONST` (tag 1) with `imm` = `INT_POS`/`INT_NEG` magnitude encoding and `bnd` from the declared qtype; the unit is erased into the bound, not an `EXT` payload | 4 U |
| `qprim` into an anchor type | same `CONST`, with the anchor's declared `bnd` | 4 U |
| `[lo..hi]`, `[lo..<hi]` | `TUPLE` (tag 3) of two `CONST` endpoint values with the declared qtype bound; `..<` records the exclusive endpoint as declared (no implicit decrement) | 4 + 2·4 U |
| `.exact?` on `Qm[..]` | `CMP` (tag 10) of the value against canonical zero `Q(0)` with `rng = [0..0]`, result `bnd bool <= 1` | 4 + 4 U |
| `scale_leaf`, `align` | §7.1 normalization identities: identity return of the operand ref (a static-constant application is also read by the zoom mantissa fold); no opcode, same SSA ref, one operand (T207) | 0 U |
| `Q(bypass)(e)`, bare `Q(bypass)`, `Q(6:sym)` | `[PENDING]` no lowering in `qnlangc`: fails closed `E_LOWERING_AMBIGUOUS` in both call and value forms (T207); the sixteen-rule `OP_BYPASS` contraction is Layer-3 canonical semantics (`docs/qexpr.md` §4.6.1), not a `qnlangc` normalization step | no artifact |
| `zoom(al, z_min)` | **T108**: normalize to `N(q, z_qnir)` with `z_qnir = -z_min` and odd mantissa (`z_min > 0` → `INT_NEG` exponent; canonical zero `(0,0)`). `z_qnir == 0` canonicalizes to an integer `CONST` (`INT_POS`/`INT_NEG`); `m > 0 && z_qnir != 0` emits `ZOOM(N(q), z_qnir)`; `m < 0 && z_qnir != 0` fails closed `E_LOWERING_AMBIGUOUS` under the frozen non-negative-mantissa contract (`value.rs:181–186`, qm.md §4.3) | 4 U |
| binary `+`/`*` with identity literal | **T238 bypass elision (subset):** `A + Q(0)`, `Q(0) + A`, `A * Q(1)`, `Q(1) * A` emit no binary op (the operand ref is the result at the declared bound) when the kept operand is a named simple binding (literal or exactly-once alias chain to a literal); literal–literal forms and fold/loop/call results keep the emitted op (Stage-2 seed byte parity and block-arg register remapping, respectively). The remaining `OP_BYPASS` rules stay Layer-3 `[PENDING]` (row above) | 0 U for the elided op |
| `leash`, `metabolic_cap`, `modal_as`, `cut`, `drop`, `reuse` | domain-erasure identities (§7.1 step 2): same SSA ref; no opcode and no receipt witness emitted (T207); declared arity is one operand for `cut`/`drop`/`reuse` and two (value plus declared witness) for `leash`/`metabolic_cap`/`modal_as` | 0 U |
| `may_emit(v, tag)` | evaluates `v` under its own bound, discards its ref, emits bool `CONST 1` (tag 1, `bnd 1`); two operands (T208) | 4 U |
| `Q(2:cons)(a,b)` | `TUPLE` (tag 3), `cnt = 2`, two field `bnd`s, refs `a, b` | 4 U |
| `Q(metric_dot)(a,b)` | **T108**: scalar operands lower to `OP_MUL` (tag 7) with the declared element bound, then the enclosing `=` becomes `CMP` (tag 10) against `Q(0)` with `rng = [-1..1]`, result `bnd bool <= 1`; equal-arity `Q(tuple)` operands contract element-wise via `FIELD` (tag 4) + `MUL` + `ADD` instead of applying `MUL` to the tuples | 4 + 4 U (scalar); tuple contraction adds `FIELD`/`MUL`/`ADD` per element |
| `Q(arr_new)<T,cap(N)>` | tag 17 with `bnd(cap N)`, `bnd(elem bound of T)`, `ext = 0` | 4 U |
| `Q(arr_len)(arr)` | tag `18` `ARR_LEN`, `ref(arr), bnd(len <= N), ext = 0` | 4 U |
| `Q(arr_get)(arr, idx)` | tag `19` `ARR_GET`, `ref(arr), ref(idx), bnd(val <= elem_bnd(T)), ext = 0` | 8 U |
| `Q(arr_set)(arr, idx, v)` | tag `20` `ARR_SET`, `ref(arr), ref(idx), ref(v), ext = 0` | 10 U |
| `Q(tbl_new)<K,V,cap(N)>` | tag 23 with `bnd(cap N)`, `bnd(elem bound of V)`, `ext = 0` | 4 U |
| `Q(store)(arr,v)` | tag 20 `ARR_SET`: ref(container), ref(append index), ref(value); the append index is the dynamic `ARR_LEN(arr)` result (tag 18, 4 U), never a static ordinal | 4 + 10 U |
| `Q(store)(tbl,(k,v))` | tag 27 `TBL_SET`: ref(table), ref(key), ref(value) — the tuple is the declared `(key,value)` pair | 10 U |
| `Q(fold) arr over [lo..<hi] init(e) as (acc,i)` | tag 18 `ARR_LEN`, then `hi-lo` fully unrolled iterations of tag 19 `ARR_GET(arr, CONST idx)` + tag 5 `ADD(acc, val)`; each iteration carries one `CMP` (tag 10) of `idx` against `hi` under `trip(1)` derived from `cap(N)`; result binds `acc` | 4 + n·(8 + 4 + 4) U |
| `Q(load)(tbl,k) @[trip(K)] -> hit or_else B -> out` | tag 25 `TBL_GET`: ref(table), ref(key), `fallback_blk` witness (declared id 1), `bnd(val)`, `ext = 0`; the `or_else` body `B` is emitted in the join continuation; `hit` names the hit-path binding and `out` binds the join result (`hit` on the hit path, `B`'s tail on the miss path); `Q(0)`/`Q(1)` inhabit `bool`/`u64` by the typed-zero rule of §3.2; `K` bounds the miss traversal | 8 U + body |
| `Q(halt_with)(r)` | `EMIT` (tag 15) `kind = 1` (the declared witness kind of X49), `k = 0`, then `HALT` (tag 16); admitted only in the caller entry (§8.3) | 4 + 4 U |
| `emit receipt;` | `EMIT` (tag 15) `kind = 1`, `k = 0`; a single terminal `HALT` (tag 16) closes the entry block | 4 + 4 U |
| `Q(pattern)`, `Q(workflow)`, `Q(falsify)` | one key-9 callee record `[UInt id, Bytes arg_bnds, Bytes ret_bnds, Bytes blocks]`; call sites use `OP_CALL` (tag 30), callee exits `OP_RET` (tag 31), dense ascending acyclic ids | as charged above |
| `Q(band)(a,b)`, `Q(bor)(a,b)`, `Q(bxor)(a,b)` (`qir-enc-5` only) | tags `32`/`33`/`34` with `ref(a)`, `ref(b)`, `bnd(w)` (`w` from the declared `u8`/`u16`/`u32`/`u64` type), `ext` | 4 U |
| `Q(bshl)(a,s)`, `Q(bshr)(a,s)` (`qir-enc-5` only) | tags `35`/`36` with `ref(a)`, `ref(s)`, `bnd(w)`, `ext`; `0 <= s < w` enforced by gate 14; result masked to `w` bits | 4 U |
| `Q(hash)(x, Q(b))` (`qir-enc-5` only) | tag `37` with `ref(x)`, one-word static `b_bnd = b`, `ext`; binds a 4-word `TUPLE` of 64-bit digest words (`§9.3` layout); `1 <= b <= 65536` | `160 + 130·ceil(b/64)` U |
| `Q(loop) trip(K) B` / `Q(loop) @[trip(K)] B` | declared BR/JMP back-edge block with `trip(K)` ceiling; the branch condition is a `CMP` of the loop counter against `K`, the back edge carries the incremented counter, and the exit block binds the tail. Under `--target qir-enc-5` admission uses the SCC-additive count `Σ\|SCC_i\|·(K+1)^\|BE_i\| <= S_max = 4096`; under `qir-enc-4` the Cartesian `∏(K+1) <= S_max` applies (§6.2). Stage 0 emits the equivalent straight-line `trip(K)` unrolling in block 0 with the same charge and ceiling witness | `K·(body charge + CMP 4 + CONST 4)` U |
| `Q(variant) V { A(a:T), B(b:T) }` / `Q(match)(v) { A -> eA; B -> eB; }` | variant value is a tagged `TUPLE [tag_idx, payload]` (`FIELD` tag 4 reads the tag); match emits one `CONST arm_idx` + `CMP(tag == arm_idx, rng [0..0])` + `MUL(cmp, lowered arm)` per arm and sums the guarded results with `ADD` — exhaustive deterministic dispatch with no implicit fallthrough. **T108**: the raw `OP_CMP` (`-1/0/1`) is first folded to `{0,1}` via `1 - cmp * cmp` before arm weighting/sum; Stage 0B evaluates all arm bodies eagerly in the single entry block, while future `BR`/`JMP` multi-block dispatch remains a separate structural task | `n·(CONST 4 + CMP 4 + MUL 4 + arm) + (n−1)·ADD 4` (T108 adds `CMP 4`, `MUL 4`, `CONST 4`, `SUB 4` per arm; the `1 - cmp * cmp` fold reuses the existing `CMP`) |

**Algorithm-Agility Boundary.** The `sha-256:` digest in `Q(use)` and the `4×u64` digest layout in `Q(hash)` are only the Rung-0 / `qir-enc-5` initial baseline; future hash algorithms extend through versioned profiles, migration receipts, and re-witnessing under `docs/simemp.md` §4.3 and `docs/boc.md` §9.6, never by silently changing a committed byte. **`u_op_crit` (T210):** `B_hat = 20` (gateway) `+ U_op_crit`, where `U_op_crit` is the `max_path_charge` DP value (longest causal path including callee interiors folded per traversal); `qnlangc` reports it under `--verbose` only.

Two §6.4 ambiguities are resolved here explicitly, not by inference:

- **`Qbio`, `Blanket -> inst : BioT`.** A zero-argument `Q(blanket)` instantiation lowers to `CONST` with `imm = Q(0)` and the `bnd` of the blanket's declared field type (`BioT` = `Qm[0..255]`); the blanket name is erased to that bound. The declared `Q(anchor) bzero : Q(0) : BioT` supplies genesis, so no implicit constant is introduced.
- **`Qs + Qlog`, `Q(load)(tbl1,k) @[trip(1)] -> hit or_else { … } -> out : StepOut`.** `hit` is the `TBL_GET` hit binding; `-> out : StepOut` binds the join result; `(Q(0), Q(0))` inhabits `StepOut = Q(tuple)<bool,u64>` through the typed-zero rule of §3.2. The declared `![budget(64 U)]` on `step` and `![budget(80 U)]` on `route` are checked mechanically against compositional `B_hat` (§8.4) by `qnlangc --emit-qir`; a genuine exceedance is reported as `E_SMAX_OR_BUDGET` and the §6.4 annotation is flagged rather than silently raised. No `Q(pattern)`/`Q(workflow)` is admitted above its declared ceiling.

{% include term.html id="q-anchor" text="Q(anchor)" %} commitments from `qs_history.md` may be cited as provenance; {% include term.html id="existential-invariant" text="Existential Invariants" %} reject a lowering that introduces approximate arithmetic, implicit state, or non-deterministic ordering through the {% include term.html id="simemp-gateway" text="SIMEMP Gateway" %}.

**`Q(use)` content-addressed module linking (v0.1.0-draft.5, Axiom 13).** A `Q(use) alias : "<path.qnl>" @ sha-256:<hex64> ;` header links a pure `Library`. 

- **Path.** The file path is relative to the importing `.qnl` file; file bytes MUST match the declared `@ sha-256:<hex64>` exactly, else `E_DIGEST_MISMATCH`. No semver range, no version solving, no silent substitution.
- **Pure `Library`.** The imported module MUST export only `Q(type)`, `Q(anchor)`, `Q(variant)`, `Q(pattern)`, `Q(workflow)`, `Q(falsify)`; it contains **zero top-level `emit`** and zero top-level statements with side effects; else `E_IMPURE_LIBRARY_IMPORT`.
- **Acyclicity.** Imports form a DAG; a cycle is statically rejected `E_CYCLIC_IMPORT`.
- **Domain match.** The imported `Q(domain)` must match the importer's or be a valid sub-domain (e.g. `(Qchem, Qm)` cannot import a module using `Qs`); else `E_MODAL_OR_DOMAIN_LEAK`.
- **Checker + Exposer first.** Every imported module undergoes `Checker` (`G1`–`G14` + `E_NAMESPACE_COLLISION`) and `Exposer` before linking.
- **Namespace.** Imported symbols merge under `<alias>::<name>`; calls resolve as `lib_math::square`.
- **Key-9 callee deduplication.** Functions in imported modules emit into `qir-enc-5` `callees` (key `9`) **once across all callers**; no duplicate callee record is emitted.

**Implemented comparison and variant rows (v0.1.0-draft.7; `T86`–`T89`).** These are the verified lowerings now in `src/qnlangc/src/lower.rs`; they add no spec rule beyond the receipts:
- `Q(3:cmp)(a,b)` and `Q(4:zoom_cmp)(a,b)` lower to a raw `OP_CMP` (tag 10) with `rng = [-1..1]`, `bnd = 1` and output `-1/0/1` (`4 U`), **not** boolean-folded; `Q(4:zoom_cmp)` compares under minimal-zoom normal form `N` (`T86` `t86-q3-cmp-lowering`, `T87` `t87-q4-zoom-cmp-lowering`).
- `Q(variant)` constructors lower to `OP_TUPLE` (`k = 2`) `[CONST arm_idx, payload]`, `arm_idx` = 0-based declaration index: `A`/`A()` -> payload `CONST 0`; `A(e)` -> `e`; `A(e1..ek)` -> nested `OP_TUPLE k=k`; `V::Arm` disambiguates (`T88` `t88-variant-constructors`).
- `Q(match)` dispatches on `FIELD tag` against the `Q(variant)` declaration index (not match order), requires every declared arm exactly once (unknown/duplicate/mixed-variant/missing arm -> `E_LOWERING_AMBIGUOUS`), and keeps the guarded `CMP`/`MUL`/`ADD` sum (`T89` `t89-qmatch-decl-tag-exhaustiveness`).

**Multi-block CFG rows (v0.1.0-draft.9; `T117`/`T120`/`T139`/`T140`/`T142`).** The eager rows above are preserved as Stage-0 history; the verified candidate lowering in `src/qnlangc/src/lower.rs` is now genuinely multi-block. `Q(match)` dispatches lazily (`T117`): one check block per non-final arm, each arm lowered exclusively in its own block, joining through an arity-1 block (the table's eager guarded-sum row is superseded in code, not in text). `Q(load)` `or_else` is lazy in the entry stream (`T120`) and, since `T142`, identically inside callees: `TBL_GET` carries the real fallback block id, the hit arm branches to the arity-1 join without executing `or_else`, and the miss arm alone evaluates the fallback (the frozen table's literal fallback witness `1` is historical). `Q(loop)` (`T139`) and `Q(fold)` (`T140`) lower to reducible single-header `BR`/`JMP` loops **only** under `trip_ceiling > 1` (preheader ceiling check, loop block carrying the counter plus loop-carried binds — `(acc, i)` for folds — arity join carrying the tail/result; folds emit `ARR_LEN` once pre-loop and honor inclusive/exclusive limits, empty ranges returning `init`); under `trip_ceiling = 1` both keep the Stage-0 unrolled single-block path bit-for-bit, and the trip-aware `max_path_charge` DP bounds entry and callee interiors alike. Executable-fixture budget deltas (`T142`, measured `B_hat`): the §6.4 historical listing above declares `step` budget `64 U` and `route` budget `80 U`; the executable fixtures now declare `qs_qlog.qnl` `step` `92 U` / `route` `176 U` and `call_worked.qnl` `step` `80 U`, with the `call_worked` envelope at `1320` bytes (was `856` under the single-block callee). No budget is silently raised: each delta is the measured admission bound of the lazy multi-block shape. Container-typed block arguments (loop-carried binds, fold accumulators, loop/match/load results) declare `rtag = 2` signatures via `sig_words_for_ty` per `docs/qnir_calls.md` §8.2.1 (draft.36.8 intra-frame positions; T188 copy-on-write edge transfer) (T191).

**Nested-loop and patch-index refinements (v0.1.0-draft.10; `T144`/`T150`).** Nested `Q(loop)`/`Q(fold)` under `trip_ceiling > 1` now match unrolled semantics exactly: loop-carried binds are collected recursively across nested loop/match/load/split bodies (fold bodies excluded — their binds stay iteration-local), so an accumulator rebound only inside an inner loop threads the outer back-edge instead of reading the stale pre-loop sid; and every latch `BR` records its outgoing CFG edges on the emitting block (`self.cur`), so the trip-aware `max_path_charge` DP sees the exact emitted CFG and `B_hat` matches QnIR on nested shapes (pre-fix nested example: lower `244` vs QnIR `692`). Branch-target patching (`note_target_word`) likewise uses absolute in-block indices, fixing a desync where anchor words flushed into entry block 0 at callee emission shifted every later entry-branch patch (any `OP_CALL` before an entry `Q(load)`/`Q(loop)`/`Q(fold)`/`Q(match)` branch). Programs without callees are byte-identical under the fix.

**Boolean-fold and `B_hat` parity fixes (v0.1.0-draft.12; `T160`/`T164`).** `emit_bool_sub_const` in `lower.rs` emitted `SUB(a, CONST(1))` (`a - 1`) where its contract requires `1 - a`: `=`/`~=`/`<`/`>` true cases evaluated to `-1` (root-caused in the T163 audit; the T60 outcome-index test could not distinguish `-1` from `1`). The operand-order fix restores exact `{0, 1}` semantics for all seven comparison operators (28 direct-value cases, Rust and Python) with `B_hat` unchanged. Separately, callee `direct[]` fold counting now records per-emitted-`OP_CALL`-site interiors (mirroring QnIR `callee_calls` over decoded blocks) instead of one count per AST node, restoring exact lower `B_hat` == QnIR `B_hat` parity for callees calling helpers inside unrolled folds (`pipeline.qnl` drivers `16030 -> 35956`; `pipeline -> dynemit` e2e `20784 -> 40710` at pre-generalization measurement). Emitted envelope bytes are untouched by both fixes.

**Stub-repair lowering rows (v0.1.0-draft.17; `T194`).** These candidate rows complete constructs that were previously parsed but unlowered, plus the two Euclidean builtins. `~x` requires an operand bound to a declared fixed-width `u8`/`u16`/`u32`/`u64` under `qir-enc-5` (the width is the declared width; a bare literal must be bound first): `CONST mask` with `mask = 2^w - 1` then `BXOR(x, mask)` (tag `34`) carrying `bnd(w)`; `qir-enc-4` rejects with `E_TARGET_MISMATCH` and a non-fixed-width or undeclared operand rejects with `E_BOUND_OVERFLOW`. Unary `-x` emits `CONST 0` then `SUB(0, x)` (tag `6`) under the enclosing declared bound; `-Q(k)` keeps its single signed-`qprim` parse and is not routed through `unary_minus`. `a && b` and `a || b` are strict binary forms (non-short-circuit): each operand becomes exact `{0,1}` via `CMP` (tag `10`) against `0` followed by `MUL` (tag `7`) of the sign with itself; `&&` is `MUL(a,b)` and `||` is `1 - (1-a)(1-b)`. `Q(div_euc)(a,b)` uses `DIV(8)` (truncating toward zero) and recovers `rem = a - b*q`; when `rem < 0` it subtracts `sign(b)` from the quotient. `Q(mod_euc)(a,b)` uses `MOD(9)` (`r = |a % b|`); when `a < 0` and `r != 0` it returns `|b| - r`. Both satisfy `a = b*q + r`, `0 <= r < |b|`, with Rust/Python parity; `G3` admits a quotient only under an explicit `nonzero(b)` contract item. `Q(match)` arm heads admit `qualified_ident` (`V::Arm`, `alias::V::Arm`); arm names are scoped to their declaring variant and are not merged into the top-level SSA namespace, unqualified arms resolve through the scrutinee's declared variant, and an ambiguous unqualified arm fails closed with `E_LOWERING_AMBIGUOUS`. No `src/qnir*` change is made.

**Structured-control rows (v0.1.0-draft.18; `T195`).** `Q(2:if)(cond){T->block;F->block;}` is a lazy branch, never the `Q(2:split)` guarded sum: the condition is compared once (`CMP(cond, Q(0))`, `BR NE` to the T arm block, fallthrough to the F arm block, both arity-0 edges), each arm lowers exclusively in its own block, and the arms join through one block argument when any non-halting arm yields a value (`block_sig_words` of the declared result type, so container results cross the join under T191) or through an arity-0 join when every non-halting arm is tail-less; mixed value/tail-less non-halting arms and halting arms emit no join jump for the halting path only, with mixed shapes failing closed `E_LOWERING_AMBIGUOUS`. `Q(match)` arms additionally admit block bodies (`{ stmt; -> expr }`, lowered statement-by-statement with the same join discipline) and, on a scrutinee declared `u8`/`u16`/`u32`/`u64`/`bool`/`Qm[lo..hi]`, scalar `qprim` case heads with at most one `else` arm: cases dispatch by a `CONST`+`CMP`+`BR EQ` check chain over the scrutinee (the last case reached by fallthrough `JMP` only when the case set exactly covers the declared range, otherwise the `else` arm is the fallthrough), duplicates, out-of-range cases, mixed variant/scalar heads, and non-exhaustive case sets without `else` all fail closed `E_LOWERING_AMBIGUOUS`, and an undeclared or complex scrutinee admits no scalar mode. A `Q(2:if)` anywhere in a program carrying a `Q(use)` header fails closed at gates until the module arena-shift and exposer walks descend `If` (follow-up); `Q(break)` is not admitted and is queued as T198. No `src/qnir*` change is made.

**Loop-break and module-descent rows (v0.1.0-draft.19; `T198`).** `Q(break)` / `Q(break)(expr)` is admitted only inside a `trip_ceiling > 1` `Q(loop)` body: it lowers to a `JMP` into that loop's join block carrying the break value when the loop has a tail (a bare break requires a tail-less loop and a valued break requires a tail) plus the current carried binds — the latch exit edge's shape — and terminates the current block, so post-break statements, the body tail, and the latch are not emitted on that path (dead emission would desync the block-granular admission charge from QnIR's terminator-stopping block charge). Consumption inside the break value rides the enclosing loop's affine capture rules; body-local governed containers in a break-containing loop are reconciled per exit under §2.3 (draft.29; `T211`), superseding the affine v1 restriction. Module arena-shift and exposer reachability now descend `NodeKind::If` and `NodeKind::Break`, lifting the draft.18 fail-closed guard: `Q(2:if)`, block/scalar `Q(match)` arms, and loop+break patterns inside `Q(use)`-linked libraries execute end-to-end with Rust/Python parity. The same wave fixes a pre-existing tail-less-loop join-edge encoding defect (an unconditional dummy tail word under a tail-less join arity); every previously decodable envelope is byte-identical. No `src/qnir*` change is made.

**Tuple boundary-signature rows (v0.1.0-draft.20; `T200`).** Callee boundary signatures carry the `rtag = 3` form for tuple-typed parameters and returns at all four boundary positions — callee block-0 `arg_bnds`, key-9 `arg_bnds`/`ret_bnds`, and the `OP_CALL` return signature — through the shared `boundary_sig_words` lowering (container layout for container shapes, legacy scalar words otherwise; every previously emitted envelope without tuple-typed boundary signatures is byte-identical). A QnLang function declares exactly one return type, so a tuple return is a sole `rtag = 3` return bound at `OP_RET` (`retc = 1`, unchanged emission) and multi-return packing remains a QnIR-level surface only; tuple parameters bind positionally into block 0 and unpack with `FIELD` as before. Container-inside-tuple parameters and returns remain gate-rejected (`E_UNSUPPORTED_CALL_CONTAINER`). No `src/qnir*` change is made.

### 7.2 Self-bootstrap ladder

| Stage | Input | Output | Status |
|---|---|---|---|
| **Stage 0** | Hand-authored Rung-0 source | `Qexpr` CAE-DAG + `qir-enc-4` stream | Specified; no implementation claimed. |
| **Stage 1** | Rung-0 source describing the AST writer | Seed `lexer -> parser -> emit` in `src/qnlangc-stage1/` | **Implemented seed (current baseline)**: single-digit non-negative `Q(0)..Q(9)` envelope lowering under `qir-enc-5` (`283`/`291` bytes), with digest-pinned `types`/`cbor`/`lexer`/`parser`/`emit`. Generalization (multi-digit, `-Q(k)` negation, arithmetic envelopes) and Stage 2 remain open Alpha / post-Alpha work; QnLang stays `[PENDING]`. |

Dynemit seed LF digest (draft.45, T258; fixed-template 1-callee key-9 frame): `4b1ac7c9164c145871cef625d242a7ee2aa7180b69339d97201c97f6b30a735b` (2539 lines, LF). Prior draft.43 digest `2b94c1fdf3a44cf3ad40768fb5d819b47792925f5b0ae6f64d1fd0f3b883be36` (2479 lines) remains the pre-T258 reference. Lexer/parser/emit/pipeline/types/cbor pins unchanged.
| **Stage 2** | Stage-1 generator | Self-hosted `qnlangc` reproducing Stage-0 bytes | Future; requires Step-6.3 prerequisites. |

The iterative compiler uses `Q(array)` as arena and `Q(variant)` as tagged union; recursion is a trip-bounded worklist under `C_max = 8`.

**Stage-1 `T106` CBOR additional-info fix.** `cbor.qnl`'s `cbor_uint_head` used `Q(23)` (`0b10111`), whose cleared bit 3 mapped CBOR additional-info `8..15` to `0..7`; it is now `Q(31)` (`0x1f`), so `8..15` are preserved while `0..7` and `16..23` are unchanged. The falsifiable probe asserts `cbor_uint_head(Q(8)) == 8`, `cbor_uint_head(Q(15)) == 15`, and `cbor_array_header(Q(8)) == 136` (`t106-cbor-mask-fix.md`).

**Stage-1 `T99` post-mortem (reverted).** A single-digit negation slice (`-Q(k)`, `k ∈ 1..9`) was attempted across `types -> lexer -> parser -> emit`: the lexer can tag a bare `-` distinctly from `->`, the parser can latch a sign bit, and `emit` can mask it off the digit. The end-to-end negative driver failed twice at fold entry: in the unrolled Block 0, `ARR_LEN` (tag 18) checks `bnd(hi)` against the per-instance container store, and the re-minted negative-slice instance is rejected there with `EXPRESSION_TOO_COMPLEX` at `pc=(0,404)`. All changes were reverted under the 2-try STOP gate. No `-Q(k)` support is claimed; Stage-1 generalization remains open.

**Stage-1 bounded increments (v0.1.0-draft.9; `T128`/`T134`).** Two bounded increments have since landed in the seed, superseding the post-mortem's blanket statement for exactly these bounded sets. `T128` adds bounded unsigned multi-digit decimals `0..99` in `parser.qnl` (digit-at-phase-1 accumulation into the biased 8-bit `lv` by mod-256 addition; `emit.qnl` untouched). `T134` adds bounded signed literals `-Q(0)`, `-Q(1)`, `-Q(42)`: a lone `-` token (code `2`) and sign-bit accumulation in `lexer.qnl`/`parser.qnl`, with `emit.qnl` untouched (`-Q(0)` lowers byte-identically to `Q(0)`; the sign rides the computed emit slot). Arithmetic envelopes (`+`/`*`), wider literals, and Stage 2 remain open; QnLang stays `[PENDING]`.

**Stage-1 bounded binary `+` (v0.1.0-draft.10; `T145`).** A third bounded increment has landed in the seed: bounded unsigned single-digit binary `+` (`Q(a)+Q(b)` with `a, b` single digits) in `lexer.qnl`/`parser.qnl` (`emit.qnl` untouched): the lexer emits token code `14` for `+`, and the parser folds the second digit into `lv` via state bits `28` (plus-pending) and `29` (second-digit-consumed), accepting `+` only at phase `1` with an unsigned single-digit first operand and clearing phase/sign/plus bits on any invalid transition (signed-first, double-plus, stray minus), so invalid syntax emits no bind. The emitted envelope is the parser-folded single-`CONST` shape (283/291 bytes), execution-equivalent to the genuine `OP_ADD` reference envelopes (412/428 bytes: identical `SUCCESS` and final scalar in both QnIR artifacts) but not byte-equal to them; the emit-driver `B_hat` assert is recalibrated to `27000` on measured timings (driver baselines re-measured at T145, suite `157/157`). Genuine `OP_ADD` byte-exact emission, `*`, wider literals, and Stage 2 remain open; QnLang stays `[PENDING]`.

**Stage-1 genuine `OP_ADD` emission (v0.1.0-draft.11; `T155`).** The bounded `+` increment now emits genuine `OP_ADD` CBOR byte-for-byte, superseding the T145 parser-folded interim for this bounded set: `parser.qnl` emits two binds (first operand at the `+` token, second operand at `;` with `is_add` at bind bit 9 = `512` — a previously free bit, so every literal bind stays bit-identical), and `emit.qnl`'s `emit_add_*` masked-template patterns plus `cap(56)`/54-chunk drivers reproduce the exact reference envelopes (412 B for `Q(0)+Q(0)`, 420 B asymmetric-zero, 428 B otherwise; length law `396 + 8·(a!=0) + 8·(b!=0)`, stream insn count `6`, executed `Work(E) = 44 U`, `n = 6` in both artifacts). Operand order matches `qnlangc`'s commutative normalization (arena node-digest order over digits `9 < 8 < 1 < 0 < 3 < 2 < 5 < 4 < 7 < 6`, computed in-driver). `lexer.qnl` is untouched (code `14` from T145; LF digest `9dc8d381…`); `parser.qnl` LF digest is now `d32da327…` and `emit.qnl` `af1df81a…`; the emit-driver budget bound is recalibrated to `31000` (measured ADD drivers `30792`), suite `158/158`. `*`, wider literals/operands, and Stage 2 remain open; QnLang stays `[PENDING]`.

**Stage-2 modular seed (v0.1.0-draft.12; `T158`/`T162`/`T165`/`T168`).** `pipeline.qnl` (LF digest `38a735c1…`) modularizes the Stage-1 driver folds into `lex_all -> parse_all -> emit_program` stages passing `Q(array)` containers across `OP_CALL`/`OP_RET` (T150 `rtag = 2` moves), and `dynemit.qnl` (LF digest `a2becbb0…`) replaces the hardcoded 37/54-chunk templates with a dynamic instruction-word builder plus a word-packed multi-byte CBOR framer (shortest-form heads incl. info 24/25, key-6 stream bytes packed big-endian, empty key-9), leaving `types`/`cbor`/`emit` untouched. `build_words` loops over statement binds (pending-ADD state in array slots, rank-table operand order, pad-64 frame with true count in slot 63) and emits multi-statement envelopes byte-for-byte (364 B two-statement, 436 B three-statement, 492 B mixed literal+ADD), wired end-to-end with `pipeline.qnl` (`lex_all -> parse_all -> build_words -> frame_envelope`, DP == QnIR `B_hat`); all single-statement envelopes (283/291/412/420/428 B) and the literal/ADD `emit.qnl` paths stay byte-identical.

**Stage-1/2 `OP_MUL` (v0.1.0-draft.12; `T169`).** `lexer.qnl` (LF digest `b768079d…`) tokenizes `*` as code `15`; `parser.qnl` (LF digest `bfc13d1a…`) generalizes the pending-operator state (`isop` over bits 28/29, bits 30–31 still free) and stamps op kind on the first-operand bind from the operator token class (`isplus*512 + ismul*1024`: bit 9 = ADD, bit 10 = MUL; second-operand and literal binds keep bits 9–10 = 0) — superseding the T155 paragraph's bit-9-on-second-bind description, which the T158 trace proved structurally zero. `dynemit.qnl` extracts `ismul` from the pending bind and selects opcode `5 + 2*ismul`. Verified envelopes: `Q(3)*Q(4)` 428 B, `Q(0)*Q(0)` 412 B, mixed literal+`OP_MUL` 500 B (re-executed scalars 12/0/12 in both artifacts); signed-first, double-operator, and mixed `3+4*5` forms emit no bind. Suite `181/181` (full wall 384.63 s post-T166 memoization). Key-9 callee emission in the seed, wider literals/operands, and Stage-2 self-hosting remain open; QnLang stays `[PENDING]`.

**Stage-2 seed boundaries (v0.1.0-draft.13; `T181`/`T182` alignment).** The `dynemit.qnl` post-T169 LF digest is confirmed unchanged at `a2becbb0…` (the `OP_MUL` paragraph above). Documented dynamic-emitter boundaries, all currently silent or implicit in the seed: the builder frame is `pad-64` — at most 3 statement binds and a 63-word capacity ceiling (slot 63 stores the true word count); exceeding 63 emitted words has **no fail-closed diagnostic** in the seed (slot overwrite / runtime fault instead of a typed error), tracked here as an open gap. The pending-operator rank table covers single-digit operands `0..9` only: an unsigned single-digit first operand paired with a multi-digit or signed second operand (for example `Q(3)+Q(12)`, `Q(3)+-Q(4)`) is outside the verified set, as are signed-first and mixed `3+4*5` forms, which emit no bind. Replacing those silent no-bind drops with explicit error codes is a prerequisite for Stage-2 self-hosting and remains open. (**Superseded at draft.16 (`T193`):** the parser now emits a sentinel bind (`4294967295`, unreachable by any valid bind, which stays below `2^24`) on invalid transitions and latches poison in state bit 30 (phase stays 0, emission stays sentinel); `dynemit.qnl` `build_words` detects sentinel bind words, binds beyond slot 3, and word counts above 63, marking slot 63 with `u64::MAX`, and `frame_envelope` returns an empty array on that marker; `pipeline.qnl` `emit_program` tail-selects an empty array on the same conditions. Remaining residual: word counts above 64 still surface as a mid-build cap-fatal runtime rejection (loud, untyped) rather than the clean marker. Seed LF digests now: lexer `b768079d…` (unchanged), parser `39bb0068…`, pipeline `40a05d33…` (updated at draft.23; `T205`), dynemit `64861649…`.)

**A3 reachability and pipeline sentinel coverage (v0.1.0-draft.22; `T204`).** The mid-build residual above is unreachable for every admitted input: `build_words` admits at most 3 statement binds (the beyond-bind check dominates word count), and worst-case emission is bounded by the fixed header plus at most 9 words per bind (maximum-size immediate/bound encodings) plus the emit/halt tail — the largest verified admitted shape (`mixedmul`, 500 B) measures 51 words, below both the 63-word marker threshold and the 64-word write ceiling; the overflow branch is dormant until the bind limit or statement set expands, and fails safe (empty frame) whenever it does fire. The `pipeline.qnl` `emit_program` sentinel selection is now covered end-to-end with Rust/Python parity (`T204`, nodes-array boundary: `arr_len(words) == 0` on a sentinel bind). One boundary remains recorded: invalid-transition *streams* through `lex_all -> parse_all` currently fatal inside `parse_all` on poisoned-state slot arithmetic before `emit_program` can select empty (all five probed streams; `parse_step` itself emits sentinel binds cleanly at Stage-1), so the guard is exercised at its designed input boundary while full-stream sentinel traversal remains open.

**`parse_all` short-stream padding (v0.1.0-draft.23; `T205`).** The recorded boundary is closed. Root cause, verified against execution traces: the fatal instruction was `arr_get(toksx, j)` (`pipeline.qnl` `parse_all`, line 190 pre-fix) at fold index `j == arr_len(toksx)` — the fixed `[Q(1)..<Q(13)]` fold requires a token array of length at least 13 (`tlen >= 12` after the terminator append), while `lex_all`'s pad chain only fires for deficits of 1–4, so streams with `tlen <= 7` walked off the end (the poisoned state, sentinel binds, and cap-16 capacity were all uninvolved; a short *valid* stream faulted identically). `parse_all` now pads `toks` to length 12 before the terminator append with twelve unrolled guarded appends (`arr_set(acc, arr_len(acc) * (arr_len(acc) < 12), Q(0))` — append while short, overwrite slot 0 with 0 once at length); an equivalent fold was rejected during implementation because fold lowering materializes an implicit `arr_get(source, k)` fetch that faults on the short source itself. For every previously admitted stream (`tlen >= 12`, and the ln 8–11 range `lex_all` already pads) the padded array is byte-identical, so all valid-path envelopes are unchanged; `parser.qnl` is untouched and the pipeline LF digest is now `40a05d33…` (measured pipeline driver `B_hat` 38356, bound 40000 unchanged). Coverage: via-stream sentinel end-to-end (`3++4` through lex/parse/emit selects empty, exact trace parity in both artifacts) and short-valid parse traversal (`3+4` completes all twelve parse steps; the `emit_program` template build on the missing second bind remains a separate recorded residual). Advisory probe (no test asserted): `3+*4` also selects empty post-fix — the `*` in pending-plus phase takes the parser's pending-bad invalid path (`pendbad`), not the multiply path — recorded here without a `parser.qnl` change.

**Incomplete-bind fail-closed guards (v0.1.0-draft.24; `T206`).** The draft.23 residual and its `dynemit` analogue are closed. Trace-verified root cause: the fault was a **value** rejection, not an index or capacity fault. `emit_program`'s template build derives each word from an AST slot's bytes through the digit lane (`val = byte - 48`), so an absent slot (state `0`) decodes to `-48`, and byte 16 of that slot then contributes `-48 * 2^24 = -805306368`; the negative word reaches `arr_set`, whose value bound rejects it, and the run fataled with `EXPRESSION_TOO_COMPLEX` (trace: `pc=612 MUL out=0`, `pc=613 MUL out=-805306368`, `pc=614 ADD`, `pc=615 CONST(1)`, `pc=616 ARR_SET` fatal) instead of selecting the documented empty program. The pad blocks and their `pt*` guards behave correctly on length-1 node arrays, so no index clamp was needed. Both seeds now OR an unpaired-bind predicate over the inspected slots (low-byte and zero tests) into their error selectors (`iserr` in `emit_program`, `eerr` in `build_words`), gate the ADD lane with the selector's negation (`isadd = nzadd * niserr`, which equals the sealed `1 - nztga` whenever the guard is clear, so valid programs keep their exact lane), and substitute the constant `3145728` for the raw slot word whenever the selector is set, so no absent byte is ever decoded; the existing tail-select then returns the empty array (`emit_program`) or the slot-63 `u64::MAX` marker with an empty frame (`dynemit`). Term isolation, measured on a temp-only copy: the added unpaired terms report `uinc`/`iserr` = `1` for `7;`, `3+4;` and bind-then-op nodes and `0` for the valid single-bind shape; removing them restores the fault on `7;`/`3+4;`, and removing the sealed sentinel terms admits the invalid shapes (both `54` words), so the two coverages are disjoint and both load-bearing. Valid paths are bit-identical: all six byte-exact pipeline cases still match their reference envelopes and all seventeen `dynemit` cases still pass, with lower `B_hat` == QnIR `B_hat` on every case. Measured `B_hat`: pipeline drivers `38356 -> 38572` (bound `40000` unchanged, the smallest round bound above the measurement), `pipeline -> dynemit` e2e `48028 -> 48192`/`48392` (caps `60000` unchanged). Seed LF digests: pipeline `ef55bf30…` (`748` lines), `dynemit` `2039bca0…` (`2451` lines); `types`/`lexer`/`parser`/`emit`/`cbor` untouched, no `src/qnlangc/src/*` and no `src/qnir*` change. Coverage: `pipeline_incomplete_bind_streams_fail_closed` (`7;` and `3+4;` through `lex_all -> parse_all -> emit_program`, `arr_len(words) == 0`, both artifacts), `pipeline_bind_then_op_nodes_fail_closed` (synthetic bind-then-op nodes array, same empty result), and `dynemit_incomplete_bind_fails_closed_empty_frame` (`[]`, `[op]`, `[bind, op]` -> slot 63 `u64::MAX`, frame length `0`). Recorded residual: malformed multi-statement shapes longer than the `16`-code store chain can only be built synthetically at the nodes boundary (`1->x;3+4;` parses to the right nodes but cannot be replayed through a `16`-slot stream), so via-stream coverage stays limited to short forms; the `3+*4` pending-bad advisory from draft.23 is unchanged.

**Three-digit literal lane and overflow sentinel (v0.1.0-draft.30; `T212`).** The seed digit fold already accumulated multi-digit literals by re-entering phase 1 per digit (temp-copy probes: `123` binds lv=171 correctly; values 0..207 byte-exact through pipeline), but two gaps remained, both probe-verified: values 208..255 wrap the `lv` byte below `48`, making every `lv - 48` decode lane in `emit.qnl`/`pipeline.qnl`/`dynemit.qnl` produce a negative word the container store rejects (`EXPRESSION_TOO_COMPLEX`), and values >255 silently wrapped mod 256 (`256` bound exactly as `0`). `parser.qnl` now guards the accumulator (`acc0 >> 8 != 0` at the literal latch) into the existing invalid chain — sentinel `4294967295` plus poison bit 30, no wraparound — and the 76 decode lanes read the masked form `(lv + 208) & 255`, identical to `lv - 48` for values 0..207 and correct through 255. Contract: literals `0..255` and `-Q(0)..-Q(255)` are supported (byte-exact through emit/pipeline; dynemit negative lane byte-exact, positive ≥128 dynemit frame divergence recorded in the T212 receipt); multi-digit operator operands remain sentinel-rejected as before. Seed LF digests now: parser `98c4b622…`, emit `c988dd14…`, pipeline `0b937a85…`, dynemit `e58ef884…`; `lexer`/`types`/`cbor` untouched. Measured `B_hat`: stage1_parser driver `21340 -> 21592` (exact assert recalibrated); pipeline and emit drivers remain within their asserted bounds (`40000`/`33000`).

**Dynemit wide-literal closure (v0.1.0-draft.31; `T213`).** The draft.30 dynemit positive-≥128 frame divergence is closed as a test-harness artifact, not a seed defect. Temp-copy probes dump `build_words` output for the `Q(200)` and `-Q(255)` binds: identical structure (`wl` slot 63 = 26, imm slots `[tag, TT-occ, nz, val]` with only the sign/magnitude words differing), so `frame_envelope` framing is correct for both; the failing compare came from the harness driver reading 36 of the 37 output words the 291 B envelope requires (`word_len` parameter). With `word_len=37`, `dynemit_lit200_byte_exact` and `dynemit_lit255_byte_exact` pass byte-exact against the qnlangc reference (291 B, Rust/Python parity, lower `B_hat` == QnIR `B_hat` within the existing caps); `dynemit.qnl` bytes are unchanged (LF digest `e58ef884…`).

**SUB seed support (v0.1.0-draft.41; `T245`).** Binary minus is now encoded and selected through the full seed path. `parser.qnl` carries a `subp` pending lane (state bit 31) mirroring `plusp`, suppresses the lhs-accumulation lane while a minus is pending (`npact` excludes `subp`, without which the rhs digit double-counts phase), and encodes binary minus on the emitted bind at bit 11 (`tsubr * 2048`), distinct from the phase-0 sign lane (negative literals unchanged). `dynemit.qnl` threads a per-slot sub flag from bit 11 exactly as the mul flag is threaded from bit 10, and the emitted tag generalizes from `5 + 2*ismul` to `5 + issub + 2*ismul` at all three slot emission sites. Verified byte-exact against the Rust reference on both paths: direct binds (`dynemit_sub94_byte_exact`, `dynemit_sub00_byte_exact` — parser-true bind words, un-ignored at T245) and the full pipeline e2e stream (`dynemit_pipeline_e2e_sub94_byte_exact`, plus the first ADD e2e case). `pipeline.qnl` changes only in its parser import digest. Seed LF digests now: parser `4fc0fcc6…`, pipeline `d2e885cf…` (corrected at draft.42: the draft.41 figure predates the T248 emit_program guard), dynemit `8baf21db…`; `lexer`/`emit`/`types`/`cbor` untouched. The T244 surgical-regeneration attempt and its revert are of record in the T244 receipt.

**Pipeline `cap(24)` stream widening (v0.1.0-draft.44; `T253`).** The Stage-2 `pipeline.qnl` stream/token surface now carries 24 codes instead of 16: `lex_all` takes its source array and returns its token array at `cap(24)` and folds `[Q(1)..<Q(24)]`; `parse_all` takes `cap(24)` tokens, pads the token array to length 23 before appending the terminator, and folds `[Q(1)..<Q(24)]` over the 23 parse steps while its output node array remains `cap(16)` (`emit_program` and the `cap(56)` word frame are untouched). The node-overflow guard (`hasroom = (plen < 16)`, `padd = hasroom * pnz`, `pskip = 1 - padd`, `pidx = plen * padd + (plen - 1) * pskip`, `pval = pout * padd + plast * pskip`) makes the 23rd-and-later parse result overwrite the last node slot with itself once the 16-slot node array is full, so invalid-stream sentinels cannot exceed the `cap(16)` bound. Pipeline seed LF digest is now `15df1108a153023e3b6f7d3c6efdca258c39bad02a0f8cecd859bcd49bb6e3b3` (804 lines, LF); `lexer`/`parser`/`emit`/`dynemit`/`types`/`cbor` pins are unchanged. Stage-2 harnesses assert a 22-byte (24-code) stream budget and measure pipeline `B_hat` `64218` (bound `65000`) and pipeline->dynemit e2e `B_hat` `73350`/`73550`/`73710` (bound `74000`).

### 7.3 Step-6.3 / Bootstrap-Profile prerequisites

1. **Per-site `trip(K)` + SCC-additive `bhat`.**
2. **Fixed-width bitwise operations.**
3. **Governed `Q(hash)`** with profile-bound cost and collision-bucket discipline.

The three prerequisites now have read-only BOC evidence: the Step-6.3a study (`docs/logs/qnir/step6-3-bootstrap-trade-study.md`) priced SCC-additive `bhat`, fixed-width bitwise ops, and governed `Q(hash)`; the Step-6.3b study (`docs/logs/qnir/step6-3b-saturation-trade-study.md`) recorded `qir-enc-5` as the provisional fallback floor with `P_gap = UNRESOLVED` and left `OP_SATURATE`/`SAT_*` open to multi-host re-evaluation (Axiom 13 / `docs/boc.md` §2.3). `qnlangc` lowers the three prerequisites to `qir-enc-5`/`qir-prof-ext-bootstrap-1` under an explicit `--target`; `qir-enc-4` output and the §6.4 programs remain byte-compatible under their own target. Until multi-host evidence seals Stage 1 and Stage 2, they remain design targets. QnLang stays `[PENDING]`.

---

## License and Invariant Lineage

This companion is part of the {% include term.html id="licensed-work" text="Licensed Work" %} and aligns with the {% include term.html id="ssl" text="Scaling Source License (SSL 1.0)" %}. Derivatives must preserve the canonical {% include term.html id="paternity-reference" text="Paternity Reference" %}; non-scaling access is governed by the {% include term.html id="open-core-invariant" text="Open Core Invariants" %}. Its lineage is the committed Qn universe at `92487c2`: it adds a Rung-0 candidate under **Axiom 13/14**, changes no byte of `src/qnir/`, `docs/qnir*.md`, `docs/qnir_goldens.md`, the glossary, or `docs/index.md`, and leaves QnLang `[PENDING]` and `Q6` `QUEUED`.
