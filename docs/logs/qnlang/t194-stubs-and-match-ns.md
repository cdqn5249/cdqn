---
layout: page
title: QnLang T194 EBNF stub repair and per-variant match namespaces
description: unary ~ (fixed-width BXOR mask), unary - (SUB 0-x), non-short-circuit && / || normalized to exact {0,1}, Q(div_euc)/Q(mod_euc) over DIV/MOD with Euclidean adjustment, nonzero contract item making G3 satisfiable, and Q(variant) arm names scoped per variant with V::Arm / alias::V::Arm dispatch; src/qnlangc 218/218
nav_exclude: true
---

# T194 — EBNF Stub Repair and Per-Variant Match Namespaces

- Date: 2026-12-14.
- Baseline: `3761a5004e76fb602fd376b6f6d790ad3b1d5e94` (`main == origin/main`, clean; T193 sealed).
- Scope (Tier-1 / F19 QnLang-only): `src/qnlangc/src/{parser,gates,lower}.rs`, new `src/qnlangc/tests/t194_stubs_and_match_ns.rs`, `docs/qnlang.md` (draft.17), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc-stage1/*`, `src/qnir*`, `docs/qnir*`, `docs/index.md`, glossary. Zero new glossary slugs or `term.html` tags (qnlang bijection 50/50 preserved). **Stopped before commit for review.**
- Pre-read (linchpin lineage): parser builtin/structured tables and match-arm head; gates variant name collection, G3 quotient admission, builtin arity, type-at helpers; lower Binary/Call lowering, boolean helpers, `emit_signed_cmp`, variant resolvers, `Q(match)` CFG; `modules.rs` `Q(use)` merge and alias renaming; QnIR `insn.rs`/`interp.rs` DIV/MOD/CMP/Bitwise semantics; `bootstrap.rs`/`modules.rs`/`worked.rs` harnesses; `qnlang.md` §3.1/§5.2/§7.1. Historical receipts consulted: T88b/T89 (`Q(variant)`/`Q(match)`), T117 (lazy multi-block match), T160 (`emit_bool_sub_const` operand order), T193 (seed pins and restore discipline).

## Design (measured against live constraints)

- **Parser surface.** `div_euc` and `mod_euc` join `BUILTINS_BINARY`, so `Q(div_euc)(a, b)` parses as a two-argument builtin call. Match arm heads now accept a `::` chain after the first ident (`V::Arm`, `alias::V::Arm`); the stored arm name keeps the full qualified text. A new contract item `nonzero(ident)` is parsed; before T194 no surface contract item could make G3 satisfiable, because G3 requires a contract containing `nonzero` and the grammar admitted none.
- **Gate scope.** `TopKind::Variant` no longer pushes its arm names into the flat `Facts.names` set; only the variant name is declared at top level. Two `Q(variant)` declarations (including linked modules) may therefore both declare `Hit`/`Miss` without tripping `E_NAMESPACE_COLLISION`, while duplicate variant names still collide as before. `div_euc`/`mod_euc` join the binary arity row. Unary gates: `~` requires an operand that resolves through `type_at`/alias resolution to a declared `u8`/`u16`/`u32`/`u64` (`E_BOUND_OVERFLOW` otherwise, including a bare literal with no declared width); unary `-` requires a declared scalar or a `qprim` literal.
- **Unary `~` lowering.** Under `qir-enc-5` only: `w` is the declared result width (`width_of_hi`), `mask = 2^w - 1`, emitted as `CONST mask` then `BXOR(x, mask)` with `bnd(w)`. `qir-enc-4` rejects with `E_TARGET_MISMATCH` and no envelope. Requiring a declared binding keeps the static gate and the emitted mask in agreement; a literal must be bound first.
- **Unary `-` lowering.** `CONST 0` then `SUB(0, x)` under the enclosing declared bound. QnIR arithmetic bound checking is one-sided, so Qm-bounded negatives pass as intended. `-Q(k)` keeps its existing single signed-`qprim` parse and is not routed through `unary_minus`.
- **`&&` / `||`.** Strict binary, non-short-circuit forms. Each operand is normalized to exact `{0,1}` via `CMP` against `0` followed by `MUL` of the sign with itself; `&&` is `MUL(a, b)` and `||` is `1 - (1-a)(1-b)`. This is documented as non-short-circuit in §5.2/§7.1.
- **Euclidean division.** `Q(div_euc)(a, b)`: `DIV(8)` truncates toward zero; `rem = a - b*q` recovers the signed remainder; when `rem < 0` the quotient is corrected by `sign(b)`. `Q(mod_euc)(a, b)`: `MOD(9)` yields `|a % b|`; when `a < 0` and that value is nonzero, the result is `|b| - r`. Both satisfy `a = b*q + r` with `0 <= r < |b|`; intermediates carry `bnd(u64::MAX)`, results the declared bound. G3 admits a quotient only under a `nonzero(...)` contract item.
- **Match namespaces.** `Q(match)` resolution splits qualified names with `rsplit_once("::")` and takes the penultimate segment as the variant, so `V::Arm` and `alias::V::Arm` both resolve to `V`. Unqualified arms resolve through the scrutinee's declared variant when the scrutinee is a variant-typed binding, otherwise they must be unique across all declarations. Duplicate detection uses the resolved declaration index (so `Hit` and `V::Hit` for the same variant are duplicates), arms mixing variants reject, and a scrutinee/arm variant mismatch rejects. Unresolvable or ambiguous names fail closed with `E_LOWERING_AMBIGUOUS`.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---|---:|
| SUCCESS | Baseline `3761a50` clean + full pre-reads (parser/gates/lower/modules/QnIR semantics/harnesses) | complete | 0 | <180 s |
| SUCCESS | `cargo check --tests` after compiler edits | compiles (pre-existing warnings only) | 0 | ~60 s |
| SUCCESS | Targeted `t194_stubs_and_match_ns`, first pass | 8/8 | 0 | ~3 s |
| SUCCESS | Adjacent regressions `bootstrap` + `modules` + `worked` | 13/13, 9/9, 16/16 | 0 | ~5 s |
| SUCCESS | Targeted after switching `mod_euc` to the `MOD(9)` path | 8/8 | 0 | ~3 s |
| SUCCESS | Targeted after narrowing `~` to declared-width operands and adding the literal-operand negative case | 8/8 | 0 | 2.8 s |
| SUCCESS | Full `cargo test` (final tree; seeds LF-normalized on disk, restored in `finally`; includes the post-gate-edit rebuild) | **218/218**, 31 suites | 0 | 450.6 s end-to-end |
| SUCCESS | Restore CRLF checkout bytes; `git diff --stat -- src/qnlangc-stage1`; hygiene (BOM, dollar, backtick, terms) | empty diff; checks clean | 0 | — |

No `UNDECIDABLE` events. The first `mod_euc` implementation derived the remainder from `DIV`; it was replaced with the task-specified `MOD(9)` path and the full parity matrix was re-run. The `~` gate was then narrowed from literal-width inference to declared-width only after noticing that the lowering masks by the declared width, which would have admitted a literal that only failed at QnIR run time.

## Frozen artifacts

New test file `t194_stubs_and_match_ns.rs` covers: `~x` on `u8` (170 -> 85) and `u64` (0 -> `u64::MAX`), `qir-enc-4` mismatch and `Qm`/literal static rejects, unary `-x` on `Qm[-255..255]` at two magnitudes, the full `&&`/`||` truth tables plus a comparison-fed case, Euclidean div/mod for seven sign combinations with the `a = b*q + r` and `0 <= r < |b|` invariants, G3 zero-divisor rejection without a `nonzero` item, two same-named `Q(variant)` declarations dispatched by qualified arms, unqualified scrutinee-preferred resolution, ambiguity fail-closed, and two `Q(use)`-linked modules each declaring `Hit`/`Miss` dispatched end to end. Every executable case asserts QnIR Rust scalar output, lower `B_hat == qnir B_hat`, and Rust/Python key-line and scalar parity.

Stage-1 files were only line-ending-normalized for the run and restored byte-for-byte; `src/qnlangc-stage1` has an empty diff. Pins unchanged: `types be1e5d89` (CRLF), `lexer b768079d`, `parser 39bb0068`, `emit af1df81a`, `cbor 67e02e42`, `driver_test 81838018`, `pipeline d0c95ac9`, `dynemit 64861649`. No `src/qnir*` change, so `src/qnir` remains 106/106 with the 84/84 corpus goldens. `src/qnlangc` **218/218** (T193's 210 plus the 8 new T194 tests). QnLang `[PENDING]`, QnIR `[PENDING]`.

## Residuals carried (out of T194 scope)

- G3 `nonzero` is program-scoped (any contract item containing `nonzero` admits every quotient in that program), not tied to the specific divisor expression; divisor-identified proofs remain open.
- `~` requires a declared fixed-width binding; a bare literal operand is rejected statically rather than inferring a width.
- `alias::V::Arm` is accepted, but `Q(use)` does not alias-rename `Q(variant)` declarations, so the alias prefix is cosmetic for variants today.
- Unary `-` relies on QnIR's one-sided arithmetic bound check to admit negative Qm values; a stricter signed-result check would be a QnIR change.
- Euclidean lowering uses several `DIV`/`MOD`/`MUL`/`SUB`/`CMP` operations with `bnd(u64::MAX)` intermediates; cost follows the existing op table, and `B_hat` parity is asserted rather than a new unit schedule.
- An unqualified arm shared across variants without a variant-typed scrutinee fails closed; annotating the scrutinee or qualifying the arm is required.
- The §7.1 historical eager `Q(match)` row (pre-T117) is preserved verbatim as history; the lazy multi-block dispatch note stands.
