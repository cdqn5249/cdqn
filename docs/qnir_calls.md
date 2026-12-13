---
layout: default
title: QnIR Calls — The Step-6.2 Call Extension Specification (v0.3.0-draft.36)
description: QnIR v0.3 draft, §8 Step-6.2 extension share 1 — qir-enc-4, the acyclic callee table, OP_CALL/OP_RET frame stack, compositional B_hat, sub-budget conservation, and hand-derived K1–K6 fixtures
version: 0.3.0-draft.36.9
updated: 2026-12-13
author: Christophe Duy Quang Nguyen
license: Scaling Source License (SSL 1.0)
license_file: LICENSE.md
license_location: repository root
file_repo_path: docs/qnir_calls.md
parent_repository: https://github.com/cdqn5249/cdqn
permalink: /qnir_calls.html
status: Working Draft — Step 6.2 Extension Share 1 (Not Promoted; QnIR remains [PENDING])
terms_used:
  - boc-policy
  - receipt
  - computational-consistency
---

# QnIR Calls — The Step-6.2 Call Extension Specification (v0.3.0-draft.36)

This file carries §8 of the QnIR v0.3 working draft, introduced at v0.3.0-draft.35 as **Step 6.2, Share 1** under the committed multi-file convention with global section numbering preserved. The program of record — status, Wave records, repair ladder, and References — lives in [`docs/qnir.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/qnir.md); this companion inherits its DRAFT status and is not promoted to the canon. Like `docs/qnir_containers.md`, this companion is a **new section**, not a moved monolith block: it has no predecessor in the v0.3.0-draft.5 monolith, and the §8 body below is its initial committed content. It is grounded in the measured trade study of [`docs/logs/qnir/step6-2-call-trade-study.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/logs/qnir/step6-2-call-trade-study.md), in `QO-21`/Obj 6 of [`docs/AiReviews/AiReviewQnIRv0.2.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/AiReviews/AiReviewQnIRv0.2.md), and in the BOC policy of `docs/simemp.md` §7; it does not edit any of them.

**Revision record (v0.3.0-draft.36.1 — Axiom 13 implementation-alignment amendment, 2026-12-07).** This additive, documentation-only record clarifies §8.4 in two places: the folded site-stable callee bound at an `OP_CALL` site is `B_callee_body + charge(OP_RET)`, matching §3.3's escrow coverage and every `K1`–`K5` derivation; and the `52/28/24` figures are the standalone trade-study benchmark template, while the canonical `qir-enc-4` fixture `K4` is `44/30/14` under `qir-prof-ext-calls-1`. A clarity note in §8.6 makes `K3`'s §2.6 edge block-argument bindings explicit. No opcode, tag, word sequence, charge, bound, frame rule, token, instruction count, or fixture number changes: `K3`'s `356 / 260 / 51 / 96` and the `--fixture K` block digest `e83189cb00a56497` remain as committed, and the §8 body stays the v0.3.0-draft.36 Share-2 text. No new glossary slug or `term.html` include is introduced, and QnIR remains `[PENDING]`.

**Revision record (v0.3.0-draft.36.2 — Axiom 13 / DeepReview v0.7 documentation alignment, 2026-12-08).** This additive, documentation-only record **supersedes for the current context** (`docs/boc.md` §9.8) the earlier §8.4 clause that folded `B_callee_body + charge(OP_RET)` with `B_callee_body = 46 U` in `K3`, which double-counted `OP_RET` (`46 + 6 = 52 U`). The v0.3.0-draft.36.1 record above is preserved verbatim and was correct for its own artifact context; the standardized reading is that `B_callee_body` **excludes** `charge(OP_RET)` in both §8.4 and §8.6, so `K3`'s `B_callee_body = 40 U` and the folded site-stable charge is `40 + 6 = 46 U`, yielding `B_hat(K3) = 356 U` as committed. This record also documents the implemented `OP_CALL` frame-binding status: frames bind integer values only (`bnd` cannot encode a `TAG_CONTAINER` signature; `K5`'s `t0` is a static ambient input), and `f_max` is checked over declared callee `argc` with runtime `depth >= 8` / `argc > 64` backstops, while full frame-live-value enforcement remains an open hardening item. No opcode, tag, word sequence, charge, bound, frame rule, token, instruction count, or fixture number changes: `K3`'s `356 / 260 / 51 / 96` and the `--fixture K` block digest `e83189cb00a56497` remain as committed. No new glossary slug or `term.html` include is introduced, and QnIR remains `[PENDING]`.

**Revision record (v0.3.0-draft.36.3 — `F_max` frame-live-value adjudication, 2026-12-10).** This additive, documentation-only record **supersedes for the current context** (`docs/boc.md` §9.8) the underdetermined `F_max` comparisons in §8.3, §8.5, and §8.6 K6c, whose baseline text is preserved verbatim below. Normative reading: **frame live values are the peak simultaneously live SSA value count over all program points of the callee's CFG under exact backward dataflow liveness**, and `F_max` admits a callee exactly when that peak is `<= F_max` **and** `argc <= F_max`. Program points are each block entry and the point before and after every instruction. A static value id is defined at its definition point — block 0's argument ids `0..argc-1` at callee entry, each later block's declared argument ids at that block's entry (bound from the predecessor edge's argument refs, §8.2/§2.4), and each value-defining instruction's dense P10 id at that instruction — and is live at a point exactly when a use of it is reachable from that point without an intervening redefinition, i.e. `live_in = uses ∪ (live_out − defs)` and `live_out = ∪ live_in(successors)` over the block CFG (successors from `BR`/`JMP` terminators and from `CLOAD`/`TBL_GET` fallback edges, whose edge-argument lists are empty). Counting is per static value id, not per instance: re-minting fresh instances on each traversal (§2.4) does not multiply the count. A definition no reachable use consumes (a dead definition) is live at no program point, so unrelated definitions do not accumulate. This peak is **not** the callee's total static definition count (block-0 `argc` + later block-argument ids + value-defining instructions): that total is bounded separately by the `B_hat`/`S_max` structural gates of §3.4/§8.4/§9.4 and is not the `F_max` quantity. Clarifications: K2's "(1 live value, `<= 64`)" counts the top frame's argument environment (`active_args`, §8.3) at the P2 commitment point; under this record `frame2`'s peak is 2 (`a0`, `c2` live before `ADD a0, c2 -> c3`), still admitted. K6c's "callee frame declaring `> F_max = 64` live values" now reads: a callee whose peak simultaneously live count (or `argc`) exceeds `F_max` is statically illegal — `F_max` exceedance, with the same `B_hat = null`, `Work(E) = 0`, `n = 0` shape. The declared figures are unchanged: `F_max = 64` under `qir-prof-ext-calls-1`, `C_max · F_max = 512`, every charge, fixture number, and digest (including `--fixture K` `e83189cb00a56497`); what changes is only the quantity compared against `F_max`. Implementation status: T123 (2026-12-09) enforced the total-definition surrogate (`frame_live_values` in `src/qnir/src/calls.rs` / `src/qnir-py/qnir_ref.py`, with runtime `callee_live` backstops) — that surrogate is **superseded by this record pending T127**, which will implement exact backward liveness identically in Rust and Python (static gateway plus runtime backstop) with genuinely-simultaneous peak fixtures; until T127 lands, the shipped artifacts still enforce the T123 surrogate, and its four fixtures (peak simultaneously live = 1 in all four; the `65`/`33` cases are sequential dead definitions) must be replaced or reinterpreted. Measured consequence (T126 preflight, exact backward liveness on emitted Stage-1 envelopes): `lex2` peak 17 (total 150), `parse_step` peak 19 at HEAD (total 134), `emit_tail_word` peak 5 (total 120), every other Stage-1 callee peak `<= 3` — all satisfy this record's `F_max`, which unblocks the T125 Stage-1 multi-digit increment once T127 lands. No opcode, tag, word sequence, charge, bound, token, instruction count, or fixture number changes; no new glossary slug or `term.html` include is introduced, and QnIR remains `[PENDING]`.

**Revision record (v0.3.0-draft.36.4 — linear container `OP_CALL` convention specified, 2026-12-10).** This additive, documentation-only record adds §8.2.1, the `rtag = 2` container `bnd` signature and affine move convention for `OP_CALL`/`OP_RET`, specified against the `allow_ext` word grammar (`qir-enc-4`/`qir-enc-5` key-9 positions only) with subtype/capacity/element-bound signatures mirroring §7 `ARR_NEW`/`TBL_NEW` metadata, caller-sid invalidation at `OP_CALL` (double-move deterministically `EXPRESSION_TOO_COMPLEX`), checked move-back at `OP_RET`, and unchanged `F_max`/`B_hat` accounting (one live value per handle, no transfer surcharge). The T111 integer-only note in §8.2 is preserved verbatim as the pre-convention implementation status; this record supersedes its forward-looking clause ("none is claimed") for the specified-but-unimplemented convention only. No opcode, tag, word sequence, charge, bound, token, instruction count, or fixture number changes (`K1`–`K6`, `--fixture K` `e83189cb00a56497`, and the `84/84` corpus remain bit-identical); no new glossary slug or `term.html` include is introduced, and QnIR remains `[PENDING]` pending T149 (QnIR Rust+Python) and T150 (QnLang).

**Revision record (v0.3.0-draft.36.5 — linear container convention implemented in candidate code, 2026-12-10).** This additive, documentation-only record preserves every prior record and subsection verbatim and updates only the implementation status of §8.2.1: the `rtag = 2` convention specified at draft.36.4 is now **implemented in candidate code** — T149 in QnIR Rust and Python identically (`src/qnir` 84/84 tests, `qnir_ref.py` 84/84 corpus, K/C/B/F27/F6 bit-identical) and T150 in QnLang (`src/qnlangc` 157/157, gates admitting scalar-element containers by affine move and lowering emitting exact §8.2.1 signatures). The specified-but-not-implemented framing in the §8.2.1 intro and the QUEUED register bullet below are **superseded for the current context** by the implementation-status paragraph closing §8.2.1 and the discharged register bullet in §8.7; their baseline text stands. No opcode, tag, word sequence, charge, bound, token, instruction count, fixture number, or digest changes; no new glossary slug or `term.html` include is introduced, and QnIR remains `[PENDING]` (candidate code, not promoted canon).

**Revision record (v0.3.0-draft.36.6 — `F_max` arity term extended to all callee blocks, 2026-12-13).** This additive, documentation-only record appends the §8.2.1 implementation-status paragraph and the §8.7 register bullet below, recording T177: the static gateway, the `OP_CALL` backstop, and block-entry binding enforce `max_b arity(b) <= f_max` across all callee blocks in both artifacts, closing the T176 non-entry-block bypass. Prior text is preserved verbatim; no opcode, tag, word sequence, charge, bound, token, instruction count, fixture number, or digest changes; no new glossary slug or `term.html` include is introduced, and QnIR remains `[PENDING]`.

**Revision record (v0.3.0-draft.36.7 — container-return restriction, `key_bnd` enumeration, and stale-note supersession, 2026-12-13).** This additive, documentation-only record appends the §8.2.1 amendment below (sole-return restriction for `rtag = 2` returns; `key_bnd` in the mismatch enumeration; normative block-0 signature agreement), the §8.3 implementation-status paragraph below (T127/T177/T180 landed; nested `OP_CALL` admitted for `callee_id > i`), corrects `dp_bound(callee)` to `dp_states(callee)` in §8.4, and appends the §8.4 accounting-convention clarification. Prior text is preserved verbatim except that one-token correction; no opcode, tag, word sequence, charge, bound, token, instruction count, fixture number, or digest changes; no new glossary slug or `term.html` include is introduced, and QnIR remains `[PENDING]`.

**Revision record (v0.3.0-draft.36.8 — intra-frame container block-argument positions, 2026-12-13).** This additive, documentation-only record expands the §8.2.1 admitted `rtag = 2` positions in place below to include intra-frame block-argument signatures (blocks `>= 0`, entry and callee streams), appends the frame-boundary vs intra-frame contrast paragraph, and adds the §8.7 register bullet. The sole-return restriction, `key_bnd` enumeration, block-0 agreement rule, and unchanged `F_max` accounting (one live value per handle) are retained verbatim. Prior text is otherwise preserved; no opcode, tag, word sequence, charge, bound, token, instruction count, fixture number, or digest changes, and no committed byte moves (no committed program declares a container block argument); no new glossary slug or `term.html` include is introduced, and QnIR remains `[PENDING]`. Code implementation follows in a later task.

**Revision record (v0.3.0-draft.36.9 — §8.7 intra-frame transfer status synchronization, 2026-12-13).** This additive, documentation-only record appends the §8.7 register bullet below, recording that T188 has landed the intra-frame container edge transfer specified at draft.36.8 (symmetric Rust+Python decode widening and copy-on-write `bind_edge_args` registration; governed-to-scalar edge binding rejects typed; wire C1 executes with `Work(E) = 94 U` and `B_hat = 106 U`). The draft.36.8 QUEUED bullet is preserved verbatim as history and superseded for the current context. Prior text is preserved verbatim; no opcode, tag, word sequence, charge, bound, token, instruction count, fixture number, or digest changes; no new glossary slug or `term.html` include is introduced, and QnIR remains `[PENDING]`.

---

## 8. Call Extension (Step 6.2 — Extension Share 1)

This section declares the **Step-6.2 Call Extension**: encoding version **`qir-enc-4`** and profile version **`qir-prof-ext-calls-1`**. It is a specification share only; the artifact/validator share that implements tags `30`–`31`, envelope key `9`, and the `--fixture K` surface is **Share 2**, forward of this wave. The extension is admitted to the deferral register under the default-deny closure rule of `docs/qnir.md` §1.1, adjudicated under the {% include term.html id="boc-policy" text="BOC policy" %} with the Step-6.2 study as the binding evidence. The retained candidate is **bounded acyclic calls only**: unbounded recursion and implicit stack growth are rejected as findings, not silently admitted.

### 8.1 Core and Container Preservation; the `V.encoding` Dispatch Gap

`qir-enc-4` **strictly extends `qir-enc-3`**. Every frozen core and container surface is byte-unchanged:

| Frozen surface | Status under `qir-enc-4` |
|---|---|
| Core opcodes `1`–`16` and container opcodes `17`–`29` | Unchanged; no opcode is re-tagged, removed, or redefined |
| Value tags `1`–`5` | Unchanged; no sixth value tag is introduced |
| Envelope keys `0`–`8` | Unchanged; key `9` is added only under `qir-enc-4` (§8.2) |
| The 10-component configuration of §2.2 and the 14-field record of §2.6 | Unchanged in component count, field order, domain tags, and widths |
| `qir-enc-2` core-only Intents | Remain valid and byte-identical; key `9` and tags `30`–`31` are illegal there |
| `qir-enc-3` container Intents | Remain valid and byte-identical; key `9` and tags `30`–`31` are illegal there |
| The 84 core vectors plus the `C1`–`C6` container fixtures | Remain valid under their own encoding versions; no envelope, record, {% include term.html id="receipt" text="receipt" %}, or golden byte is re-versioned |

**Mandatory validator rule (closing the dispatch gap).** The Gate-0 inspection of the committed artifacts showed that `decode_envelope` reads envelope key `2` only as text and stores it as `V.encoding`; extension behavior is selected by CLI fixture mode, not by the envelope. Under `qir-enc-4` this is closed: `decode_envelope` and `dec_insn` MUST inspect `V.encoding` and reject envelope key `9` and opcode tags `30`–`31` whenever `V.encoding` is `qir-enc-2` or `qir-enc-3`; conversely an envelope with key `9` or tags `30`–`31` is admissible only when `V.encoding = qir-enc-4`. A tag outside `1`–`31`, or an envelope key outside `0`–`9` under `qir-enc-4` (`0`–`8` under the earlier versions), is malformed under §2.6's total unknown-field rejection. No new status token is introduced: the closed token vocabulary of §2.5 and the four terminal outcomes remain total over the extension's rejection surfaces.

### 8.2 Envelope Callee Table and the Acyclic Call-Graph Rule

The Intent envelope gains exactly one **closed** key under `qir-enc-4`:

- **Key `9 = callees`**: an ordered array of callee records, each a four-element CBOR array with the exact types **`[callee_id: UInt, arg_bnds_bytes: Bytes, ret_bnds_bytes: Bytes, blocks_bytes: Bytes]`**:
  - `callee_id` a dense word `>= 0`, unique, ordered ascending;
  - `arg_bnds_bytes` carries the canonical §2.6 `bnd` word sequences (the same word grammar key `6` uses) for the callee's typed argument signature, in declared order;
  - `ret_bnds_bytes` carries the canonical §2.6 `bnd` word sequences for the callee's typed return signature, in declared order;
  - `blocks_bytes` carries the §2.6 block-stream byte string in the callee's own static-id space, with length a multiple of 8.

The caller entry remains outside the `callees` array and uses the existing key `6` instruction stream. **Strict topological acyclicity** is a static legality rule: an `OP_CALL` inside callee `i` may only target `callee_id > i`; the caller entry may target any `callee_id >= 0`. A self-call (`callee_id <= i` inside callee `i`), a cycle, an unknown `callee_id`, an arity mismatch against `arg_bnds`, or a return-count/type mismatch against `ret_bnds` makes the Intent statically illegal. There is **no runtime recursion**: F26 retired depth ceilings because no operational nesting measure existed, so finiteness is certified here by the static call graph plus the declared `C_max` bound, not by a runtime depth counter with unbounded growth (Obj 2). The call graph is a DAG; `C_max = 8` bounds the longest admitted chain.

**Callee entry binding and P10 return binding.** `callee.blocks[0]` MUST have block-argument arity exactly equal to `argc`, and `OP_CALL` binds `arg_refs[0..argc]` **positionally** into `callee.blocks[0]`'s argument environment (§2.2 component (2)) inside the callee's fresh frame; an arity mismatch is the static illegality named above. Under P10 (dense static value ids over value-defining instructions in block-then-index scan order), `OP_CALL` defines **at most one** static value id: `retc == 0` defines **0** ids and therefore has no `-> vN` target; `retc == 1` defines **1** id binding the returned value directly; and `retc >= 2` defines **1** id binding a single canonical `TAG_TUPLE` of `retc` fields in declared `ret_bnds` order, whose members are unpacked with the core `FIELD` opcode. This preserves P10's one-id-per-defining-instruction discipline without multi-result renumbering, and it mirrors the container extension's `TBL_AT`/`*_ROOT` tuple convention (§7.3).

**Frame binding is integer-only (T111 implementation-status note).** `OP_CALL` binds each declared callee argument as an exact integer: the interpreter reads `arg_values: Vec<i128>` through `ref_int` before replacing the caller's instance context and mints them into callee ids `0..argc-1` (`src/qnir/src/interp.rs:1854–1861`). The declared `bnd` operand carries a type tag plus an `INT_POS` upper bound and has no encoding for a `TAG_CONTAINER` subtype/capacity signature, so a container handle cannot be passed through a key-9 frame; `K5`'s table `t0` is the invocation's declared static `TABLE_MBTREE16` input (§8.6), present to the callee by declaration, and only the integer key `a0` crosses the frame. This records implementation status, not a new opcode rule: no container-argument convention is admitted by §8.2 and none is claimed.

### 8.2.1 Linear container arguments (`rtag = 2`; specified v0.3.0-draft.36.4, `[PENDING]` implementation)

This subsection specifies the additive convention by which a linear container (`ARRAY_RRB16`, subtype word `1`, or `TABLE_MBTREE16`, subtype word `2`, §7) crosses an `OP_CALL`/`OP_RET` frame boundary. It is **specified but not implemented**: both artifacts still bind integers only (the T111 note above records the pre-convention status and is preserved), and the QnLang checker still rejects container parameters/returns statically. Implementation is queued as T149 (QnIR Rust+Python) and T150 (QnLang); until T149 lands, every `rtag = 2` signature below rejects as an unknown result type tag exactly like any other undeclared tag. Nothing here changes any committed byte: the convention is reachable only under `allow_ext` (`qir-enc-4`/`qir-enc-5`) key-9 decoding, and the `qir-enc-2` corpus (`84/84`, K/C/B/F27/F6) is untouched.

**Signature encoding.** A container `bnd` signature is a `bnd` word sequence whose type-tag word (rtag) is `2`. The rtag namespace is the `bnd` type-tag position only and is distinct from the value-form tag namespace: `TAG_CONTAINER = 5` (§7) names the container value form inside the §2.2 dynamic store and its P2 canonical shape `[5, subtype, cap_bnd, elem_bnd, members]`, and never appears as an rtag; the two word positions have separate decoders and are never confused. Layout is positional and closed:

| Signature | Word layout |
|---|---|
| array | `rtag=2, subtype(=1), cap_bnd, elem_bnd` |
| table | `rtag=2, subtype(=2), cap_bnd, key_bnd, val_bnd` |

Each bound field is one §2.6 `INT_POS` value encoding (`cnt` word followed by `cnt` magnitude words, minimal big-endian), exactly as the bound operand of an ordinary `bnd`. `cap_bnd` is the declared static capacity ceiling (a declared `cap_bnd > max_cap` is statically illegal, as §7 `ARR_NEW`/`TBL_NEW`); `elem_bnd` (array) and `key_bnd`/`val_bnd` (table) are the declared element/key/value upper bounds, mirroring the §7 `cap_bnd`/`elem_bnd` metadata conventions. Admitted positions, and only these (as amended at draft.36.8, the last class is new): key-9 `arg_bnds` entries, callee block-0 `arg_bnds` entries, key-9 `ret_bnds` entries, `OP_CALL` `ret_bnds` entries, and **intra-frame block-argument signatures** (`arg_bnds` on blocks `>= 0` in entry and callee streams, bound by `bind_edge_args` under `docs/qnir_semantics.md` §2.4) — each under `allow_ext` decoding (`qir-enc-4`/`qir-enc-5`). An `rtag = 2` word in any other position (core streams, `qir-enc-2`/`qir-enc-3` decoding, ordinary instruction `bnd` operands) is malformed and rejects deterministically like any other undeclared tag. `OP_RET` itself carries bare refs (§8.3) and no signature words; a returned container is checked against the key-9 `ret_bnds` signature at the frame boundary.

**Move semantics and anti-aliasing.** Container arguments **move**; they do not copy.

- At `OP_CALL`, each container argument ref resolves in the caller's instance context to its live container instance `(sid, iid)`; that instance is rebound into the callee's block-0 parameter sid (positional, `0..argc-1`, §8.2) in the callee's fresh frame, and the caller's `sid` is **invalidated** in the saved caller context held by the suspended frame. Any post-call access to a moved caller `sid` (before any rebinding definition of that sid in the caller) fails deterministically with `EXPRESSION_TOO_COMPLEX`. Passing the same container `sid` twice in one `OP_CALL` likewise fails with `EXPRESSION_TOO_COMPLEX` (second move of an already-invalidated instance).
- Inside the callee the container is an ordinary linear value: `ARR_SET`/`TBL_SET` and friends mint fresh versions by the §7 COW rule and never mutate the incoming instance in place, so callee writes cannot corrupt the caller's suspended instance.
- At `OP_RET`, a returned container moves back: its live callee instance is checked against the declared `ret_bnds` signature (subtype, capacity, element bounds) and rebound to the caller's `OP_CALL` destination sid, transferring live ownership cleanly; the callee frame's binding dies with the frame. Scalar returns keep the existing `ref_int` discipline, and `retc >= 2` tuple packing (§8.2) applies to scalar/tuple members; a container member of a multi-return tuple moves by this same rule.
- **Mismatch rejection.** A subtype, capacity, or element-bound mismatch between a moved instance's declared signature and the signature at the boundary (argument position at `OP_CALL`, return position at `OP_RET`) rejects deterministically: statically (`REJECTION_BY_GATEWAY`, malformed Intent) when the signature words themselves are illegal (unknown subtype word, `cap_bnd > max_cap`, non-`INT_POS` bound encoding), and at the binding transition (`EXPRESSION_TOO_COMPLEX`) when a runtime instance does not satisfy its declared signature.

**Amendment (v0.3.0-draft.36.7 — sole-return restriction, `key_bnd` enumeration, and block-0 agreement; supersedes the clauses replaced here for the current context).** First, container returns are restricted to **sole returns (`retc == 1`)**: the baseline sentence stating that a container member of a multi-return tuple moves by the same rule is withdrawn for the current context. Both artifacts reject any container signature in a multi-return position at `OP_RET` with `EXPRESSION_TOO_COMPLEX` (`interp.rs` OP_RET arm; `qnir_ref.py` `do_OP_RET`), because the non-consuming `FIELD` unpacking of a `TAG_TUPLE` member would alias the handle; multi-return tuples continue to carry scalar/tuple members only. Lifting this restriction requires a specified container-in-tuple representation and affine `FIELD` semantics. Second, the mismatch enumeration above is corrected to **subtype, capacity, key-bound, or element-bound mismatch**: for `TABLE_MBTREE16` signatures `[rtag=2, subtype=2, cap_bnd, key_bnd, val_bnd]`, both artifacts enforce `key_bnd` at move boundaries by checking every existing key (`any(k > key_bnd)` fails the move; `check_container_sig` in both artifacts) — an `O(len)` boundary check against the §3.2 static cost domain. Tightening that check to `O(1)` metadata, or constraining `key_bnd` statically to `2^64 - 1`, is an open cost-domain item if tighter per-instance key bounds are ever admitted. Third, the block-0 agreement rule is normative here rather than only in the implementation-status paragraph below: for a container-bearing callee, the callee block-0 `arg_bnds` MUST equal the key-9 declared `arg_bnds` exactly (count and per-position signatures — subtype words and every bound value disagreeing in any position is a static reject at the gateway, `REJECTION_BY_GATEWAY`); No charge, opcode, fixture number, or digest changes; QnIR remains `[PENDING]`.

**Intra-frame edge binding vs frame-boundary moves (v0.3.0-draft.36.8).** The two container transfers are distinct disciplines over the same governed-instance representation (`docs/qnir_containers.md` §7.3.1): at a frame boundary (`OP_CALL`/`OP_RET`) the instance **moves** — re-keyed into the other frame, signature-checked, and the source sid invalidated in the suspended context; on an intra-frame edge (`BR`/`JMP` into a container-declaring block, entry or callee stream) the instance is **registered copy-on-write** under the target argument's fresh `(target_sid, new_iid)`, validated against the target signature (subtype, capacity, key-bound, element-bound), with the source instance preserved and no invalidation. Binding a governed container to a scalar block argument, or a scalar source to a container block argument, rejects typed at the binding transition. The sole-return restriction above and the `F_max` accounting below (one live value per handle) are unchanged by this widening.

**Accounting.** Each live container handle is one static value id and counts as exactly `1` live value in the draft.36.3 peak-liveness `F_max` quantity (counting is per static id; instance identity is not separately counted). `OP_CALL`/`OP_RET` charges are unchanged (`4 + 2·argc`, `4 + 2·retc`): transferring container references posts no extra per-container work surcharge, and the compositional interior fold (`B_callee_body + charge(OP_RET)`, §8.4) is unaffected. `depth <= C_max = 8` and the `C_max · F_max = 512` memory ceiling apply exactly as before.

**Implementation status (v0.3.0-draft.36.5; supersedes the specified-but-not-implemented framing above for the current context).** The convention is implemented identically in both QnIR artifacts (T149: signature decode at the four positions, affine move with caller-sid invalidation at `OP_CALL`, checked move-back at `OP_RET`, block-0 signature agreement for container-bearing callees; `src/qnir` 84/84 tests, `qnir_ref.py` 84/84 corpus, K/C/B/F27/F6 bit-identical) and wired in QnLang (T150: gates admit scalar-element containers by move, lowering emits exact `rtag = 2` signatures; `src/qnlangc` 157/157). This is candidate code only: QnIR remains `[PENDING]` and nothing here is promoted to canon.

**Implementation status (v0.3.0-draft.36.6 — `F_max` arity term extended to all blocks; supersedes the block-0 reading above for the current context).** The draft.36.3 metric `max(peak, argc)` is superseded by `max(peak, max_b arity(b))` over **all** blocks of the callee: the static gateway refuses a callee declaring any block with `arity(b) > f_max` (`REJECTION_BY_GATEWAY`), the runtime `OP_CALL` backstop folds the same maximum into `callee_live`, and block-entry binding (`bind_edge_args`) rejects any edge binding more than `f_max` arguments, so `active_args` can never exceed the profile ceiling on any execution path. This closes the non-entry-block bypass confirmed at T176 (a callee with `argc = 1` jumping to a block of arity 65 was admitted under `f_max = 64` with 65 bound arguments) in both artifacts identically (T177; parity fixtures `t177_*`; `src/qnir` 88/88, corpus and digests unchanged). No charge, opcode, fixture number, or digest changes; QnIR remains `[PENDING]`.

### 8.3 The Two Call Opcodes and the Hash-Chained Frame Stack

Two opcode words are added, both using §2.6's uniform trailing `ext` word:

| Tag | Opcode | §2.6 64-bit word sequence |
|---:|---|---|
| `30` | `OP_CALL` | `30, cnt(callee_id), cnt(argc), argc × ref(arg_refs), cnt(retc), retc × bnd(ret_bnds), ext` |
| `31` | `OP_RET` | `31, cnt(retc), retc × ref(ret_refs), ext` |

Explicit §2.6 expansion: **`cnt` = 1 word**, **`ref` = 1 word**, **each `bnd` = variable `1 + (1 + len)` words** (one type-tag word, one count word, then `len` magnitude words under §2.6's INT_POS value grammar), and **`ext` = 1 word**; the opcode tag itself is 1 word. Thus `OP_CALL` occupies `5 + argc + Σ_bnd_words(ret_bnds)` words (tag + `cnt(callee_id)` + `cnt(argc)` + `argc × ref` + `cnt(retc)` + `retc × bnd` + `ext`) and `OP_RET` occupies `3 + retc` words, the same closed word grammar as the core instruction stream.

`OP_CALL` binds the callee's declared return values as fresh value instances in the caller's §2.2 component (3) store. `OP_RET` is the **terminator of a callee exit block**; it binds nothing in the caller beyond the declared returns and settles the sub-budget (§8.4). A `HALT` inside a callee is statically malformed unless a typed fatal rejection seals the execution directly at that transition (§2.5): a callee cannot successful-halt the whole program, because only the caller entry owns the terminal receipt. `OP_CALL` in the caller entry and `OP_RET` in any callee are the only new control surfaces; no call frame, closure value, or continuation object is admitted as a value form.

**Hash-chained frame stack (P2).** The stack is a persistent commitment carried inside the §2.6 canonical configuration encoding P2, never a new configuration component:

- `stack_root_0 = SHA-256(0x02)` is the empty base (the same domain byte the empty-trace constant uses).
- Pushing a frame with serialized bytes `suspended_frame_bytes` yields **`stack_root_{d+1} = SHA-256(0x30 || stack_root_d || suspended_frame_bytes)`** — the `0x30` byte domain-separates the frame chain from the `0x00`/`0x20` leaf/node domains and the `0x01` trace domain.
- At `depth == 0`, existing **P2 Component (2)** remains exactly its canonical `active_args` encoding, so core and container P2 bytes stay **100% invariant**. At `depth > 0`, Component (2) is the two-element array **`[active_args, parent_stack_root]`**, where `parent_stack_root = stack_root_d` and `active_args` is the current top frame's argument environment; the suspended frame bytes are **not** duplicated in live P2 but are retained in the execution's F15 pre-image chain and are reconstructible deterministically. P2 size is therefore `O(F_top)` rather than `O(C · F)`.
- Frame `d` binds its arguments in its own §2.4 instance context: every value is keyed by `(static value id, instance id)`, instance ids are minted in transition order and never reused, so a callee can never alias or overwrite a suspended caller binding. On `OP_RET` the top frame is popped by restoring `parent_stack_root` as the current stack root; the suspended caller frame bytes ride in the retained pre-image, not in the live P2.

`depth <= C_max = 8` is enforced at `OP_CALL` before any effect posts; frame live values `<= F_max = 64` are enforced by the frame's declared bounds; and `C_max · F_max = 512` is the declared memory ceiling for frame storage. Exceeding any of them is the typed `EXPRESSION_TOO_COMPLEX` rejection of §2.5. The trade study measured the cost of this choice directly: Candidate C's P2 grows from 111 B at `C=1` to **5,512 B at `C=8, F=64`**, which is why high-depth calls lose to inlining on P1 hashing even when the callee body is large.

**`f_max` implementation status (T111).** The validator's `calls_ok_with_limits` checks `f_max` over the **declared callee `argc`** in `--eval-cbor` (`docs/logs/qnir/t93-profile-registry-parity.md`), not a full frame-live-value analysis; the interpreter additionally keeps hardcoded runtime backstops `depth >= 8` and `argc > 64` (`src/qnir/src/interp.rs:1837–1844`). Full frame-live-value enforcement against `F_max = 64` remains an open hardening item. The declared ceiling, the `C_max · F_max = 512` memory bound, the charges, and all `K1`–`K6` figures are unchanged by this note.

**Implementation status (v0.3.0-draft.36.7 — T127/T177/T180 landed; supersedes the open-hardening phrasing above for the current context).** The draft.36.3 record's "pending T127" framing and the T111 status paragraph above are superseded: exact backward-dataflow peak liveness is implemented identically in both artifacts (T127, superseding the T123 total-count surrogate), the arity term covers every block (T177, draft.36.6), and callee interiors fold inside the compositional DP per traversal (T180). Nested calls are admitted exactly under the acyclic rule already governing §8.2: `OP_CALL` inside callee `i` may target only `callee_id > i` (`K6a`), exercised by fixture K2's callee-to-callee call; the sentence above naming only entry `OP_CALL` and callee `OP_RET` as new control surfaces is clarified accordingly — the new control surfaces are `OP_CALL` at any admitted site (entry or inside a callee) and `OP_RET` in any callee. No charge, opcode, fixture number, or digest changes; QnIR remains `[PENDING]`.

### 8.4 Compositional `B_hat`, Sub-Budget Conservation, Failure and Token Rules

The profile `qir-prof-ext-calls-1` declares **`gateway = 20 U`, `trip_ceiling = 1`, `S_max = 4096`, `C_max = 8`, `F_max = 64` (so `C_max · F_max = 512`), `max_cap = 65536`, and `max_batch = 64`**. Core opcodes keep `4 U`; container opcodes keep their `qir-prof-ext-containers-1` charges under §7.5. The two new charges are **site-stable and positive**:

- `charge(OP_CALL) = 4 + 2 · argc` U
- `charge(OP_RET) = 4 + 2 · retc` U

**Compositional `B_hat`.** Compute `bhat(callee_id)` once per callee in reverse topological order of the key-9 DAG; each callee's own trip-ceiling DP must satisfy `dp_states(callee) <= S_max` and its state product `|B_callee| · Π_i(ceil_i + 1) <= S_max`. At each `OP_CALL` site in a caller, fold the callee's worst-case interior bound `B_callee_body` as one site-stable charge; the caller's DP therefore needs one state per call site rather than one copy of the callee's CFG per site. Under the Axiom 13 alignment with the §3.3 sub-budget paragraph below, the folded site-stable charge is **`B_callee_body + charge(OP_RET)`** — exactly the amount the escrow must cover before any effect posts, and the value folded at every `K1`–`K5` site — with `B_callee_body` **standardized to exclude `charge(OP_RET)`** in both §8.4 and §8.6: `4 + 6 = 10 U` in `K1`, and `40 + 6 = 46 U` in `K3` (the earlier `46 + 6 = 52 U` double-counted `OP_RET`; `B_hat(K3) = 356 U` is unchanged, since the formula already folded `8 + 46 U` per call site). `charge(OP_RET)` is not lost or billed twice: it is posted by the executing `OP_RET` out of that covered sub-budget, and any residue is refunded at settlement. The total DP stays `<= S_max` even when `m >= 5`: inline state product is `4m · 2^(2m)` and refuses at `m = 5` (20,480 > 4096), while compositional states are `Σ dp_states(callee) + #call_sites + caller_states` — 22 states at `m = 6` in the recorded study. `B_hat(P) = B_cfg(P) >= B_sem(P)` and `S_max` are otherwise unchanged; a `None` bound still refuses with `EXPRESSION_TOO_COMPLEX`. **Accounting convention clarification (v0.3.0-draft.36.7).** The `+ #call_sites` term in the compositional state sum above counts one caller-side DP state per emitted call site in the recorded study template (`22` states at `m = 6`); the canonical K3 derivation in §8.6 counts DP states only (`caller + callee DP states 1 + 16 = 17 <= 4096`), without a separate per-site state term, because each call site's folded charge is already priced in the caller's DP block charges. Both accountings admit the same fixtures; `17` is the canonical K3 figure and the `#call_sites` term is the study-template convention, not an additional admission requirement.

**§3.3 sub-budget settlement.** `OP_CALL` checks that the caller's open admission escrow covers `B_callee_body + charge(OP_RET)` before any effect posts, then allocates a transition-local reserve `r_sub` equal to that covered amount. The callee executes inside `r_sub`; `OP_RET` refunds the unused residue `r_sub − (charged_inside + charge(OP_RET))` back to the caller's escrow. The four §3.3 verbs are inherited without redefinition: reserve, charge, refund, and terminal residue settlement. At every settlement boundary, including the final one, **`reserved = charged + refunded`** exactly; the harness verified this on 270/270 execution rows. Frame escrows are transition-local reserves in the sense of §3.3, not a second ledger and not a second budget.

**Failure propagation.** A typed rejection inside a callee (including a zero divisor or a bound exceedance) is fatal at its own transition: it births `DOMAIN_ERROR` or `EXPRESSION_TOO_COMPLEX`, seals the fatal state in that transition's own record, and prevents any later `OP_RET` or caller `HALT` from re-sealing it (F7). The sub-budget residue is still settled by that final transition, and the outer caller's refund accounting is not corrupted. The `reserved=52, charged=28, refunded=24` figures quoted here are the **standalone trade-study benchmark template** (the `step6-2-call-trade-study.md` / `call_trade_results.json` valuation); the canonical `qir-enc-4` fixture `K4` under `qir-prof-ext-calls-1` is **`reserved=44, charged=30, refunded=14`** (`44 = 30 + 14`), as hand-derived in §8.6 and asserted by both artifacts. The two sets belong to different artifacts — benchmark template versus canonical fixture — and are not a contradiction; no charge or conservation rule differs between them. Unconsumed tokens — Tier-S `STATUS_NEG_EVEN_ROOT` and Tier-O `STATUS_LOOKUP_MISS` — stay in the **global** token pool across `OP_RET`; they are not frame-local. A Tier-S token determines the terminal outcome by the §2.5 earliest-birth rule (`NO_SOLUTION` for an unpromoted `STATUS_NEG_EVEN_ROOT`), while a Tier-O miss carries no verdict and is consumed only by a successful fallback completion. Zero new token types are introduced.

**Memoization rule (`QO-21`).** `CLOAD`-style verified-receipt reuse at an `OP_CALL` site is admitted only when the callee is typed, context-independent, and its receipt is valid at the call site — the amortization condition `QO-21` declares. The reuse key is the content digest of `(callee_id, arg bytes, qir-prof-ext-calls-1 version)`; a hit charges the `CLOAD` path (including its fallback-edge trip ceiling) instead of re-executing the callee body, and the retained receipt is checked under §6.7's complete-artifact rule before reuse. When the callee is context-dependent, the receipt is invalid, or the measured lookup cost is not below re-execution, direct `OP_CALL` execution is used. The study found reuse wins broadly at `m = 8, C = 1` (26–79% below Inline) but dynamic calls still lose at `C = 8` without reuse (+171% at `P = 64, m = 8`); memoization is therefore a declared optimization rule, not an unconditional default.

### 8.5 The Five Binding Obligations

The Step-6 Containers row fixes five rules; the call extension inherits them and adds its frame rule:

1. **Canonical serialization.** callee tables and frame bytes use the §2.6 word grammar and deterministic CBOR; a `(callee_id, arg bytes)` pair has one canonical encoding.
2. **Hash function.** SHA-256, 32 bytes: `0x02` empty/root base, `0x00` leaf, `0x20` pairwise, `0x01` trace nodes, `0x30` suspended frame-stack pre-images (`SHA-256(0x30 || S_d || frame_d)`) — matching P1 and `qir-trace-root-1`.
3. **Persistence.** COW structural persistence with no in-place mutation; a frame push creates a new commitment, and the suspended frame's pre-image is retained per F15.
4. **Cache model.** the `QO-17` tiers (L1d 3.4 ns, L2 4.8 ns, L3 11.2 ns, DRAM 125.0 ns) bound the access path; the 5,512 B P2 at `C=8,F=64` is a DRAM-bound measurement, not a core constant.
5. **Batch / frame rules.** sorted `batch_cnt` behavior is unchanged from §7; frame live values `<= F_max`, depth `<= C_max`, and `C_max · F_max` memory are declared profile ceilings (Obj 2).

### 8.6 Hand-Derived Fixtures `K1`–`K6` (Share 2 `--fixture K`)

The fixtures below are **test-only**, outside the 84-vector declared seed and the `C1`–`C6` container fixture set; they require no edit to `docs/qnir_goldens.md`. Listing notation is `block:index MNEMONIC operands -> bound value id`; `aN` are callee argument ids in their own instance space, `cN` are callee-local ids, `vN` caller ids. `B_hat` is the declared admission surrogate; `Work(E)` is the exact charged path; `n` counts executed transitions including a fatal rejection record where applicable. All amounts are U.

**`K1` — basic `OP_CALL`/`OP_RET` (`argc = 2 → retc = 1`).**

```
B0:0  CONST imm=5, bnd INT_POS<=255 -> v0
B0:1  CONST imm=7, bnd INT_POS<=255 -> v1
B0:2  OP_CALL callee_id=0, argc=2, arg_refs=(v0,v1), retc=1, ret_bnds=(INT_POS<=255) -> v2
B0:3  HALT
C0:0  ADD a0, a1, bnd INT_POS<=255 -> c2
C0:1  OP_RET retc=1, ret_refs=(c2)
```

Declared `C_max=8`, `F_max=64`, `W_budget=60`. Hand-derived `B_hat = 50` (gateway 20 + 2·CONST 8 + CALL 8 + ADD 4 + RET 6 + HALT 4), `Work(E) = 50`, `n = 6`, outcome `SUCCESS`, tokens none. Sub-budget `r_sub = B_callee_body + charge(RET) = 4 + 6 = 10`; RET residue `10 − (4+6) = 0`; ledger `reserved=50, charged=50, refunded=0`.

**`K2` — nested acyclic calls, `depth = 3 <= C_max`; hash chain and SSA isolation.**

```
B0:0  CONST imm=5, bnd INT_POS<=255 -> v0
B0:1  CONST imm=7, bnd INT_POS<=255 -> v1
B0:2  OP_CALL callee_id=0, argc=1, arg_refs=(v1), retc=1, ret_bnds=(INT_POS<=255) -> v2
B0:3  HALT
C0:0  OP_CALL callee_id=1, argc=1, arg_refs=(a0), retc=1, ret_bnds=(INT_POS<=255) -> c0
C0:1  OP_RET retc=1, ret_refs=(c0)
C1:0  OP_CALL callee_id=2, argc=1, arg_refs=(a0), retc=1, ret_bnds=(INT_POS<=255) -> c1
C1:1  OP_RET retc=1, ret_refs=(c1)
C2:0  CONST imm=1, bnd INT_POS<=255 -> c2
C2:1  ADD a0, c2, bnd INT_POS<=255 -> c3
C2:2  OP_RET retc=1, ret_refs=(c3)
```

Declared `W_budget=90`. `B_hat = Work(E) = 76` (gateway 20 + caller CONST 8 + 3·CALL 18 + C2 CONST/ADD 8 + 3·RET 18 + HALT 4), `n = 11`, outcome `SUCCESS`. Frame roots: `S0 = SHA-256(0x02)`, `S1 = SHA-256(0x30 || S0 || frame0)`, `S2 = SHA-256(0x30 || S1 || frame1)`, `S3 = SHA-256(0x30 || S2 || frame2)`; P2 carries only `frame2` plus `parent_stack_root = S2` (1 live value, `<= 64`). Instance ids are monotone across all frames, so `v0/v1`, `c0/c1`, and `c2/c3` never alias; ledger `reserved=76, charged=76, refunded=0`.

**`K3` — `m = 6` sequential calls to a `k = 2`-loop callee; compositional admission.**

```
B0:0  CONST imm=5, bnd INT_POS<=255 -> v0
B0:1  CONST imm=7, bnd INT_POS<=255 -> v1
B0:2  OP_CALL callee_id=0, argc=2, arg_refs=(v0,v1), retc=1, ret_bnds=(INT_POS<=255) -> v2
B0:3  OP_CALL callee_id=0, argc=2, arg_refs=(v0,v1), retc=1, ret_bnds=(INT_POS<=255) -> v3
B0:4  OP_CALL callee_id=0, argc=2, arg_refs=(v0,v1), retc=1, ret_bnds=(INT_POS<=255) -> v4
B0:5  OP_CALL callee_id=0, argc=2, arg_refs=(v0,v1), retc=1, ret_bnds=(INT_POS<=255) -> v5
B0:6  OP_CALL callee_id=0, argc=2, arg_refs=(v0,v1), retc=1, ret_bnds=(INT_POS<=255) -> v6
B0:7  OP_CALL callee_id=0, argc=2, arg_refs=(v0,v1), retc=1, ret_bnds=(INT_POS<=255) -> v7
B0:8  HALT
C0:0  ADD a0, a1, bnd INT_POS<=255 -> c0
C0:1  BR cc=LT ref=c0 true=C0 false=C1          (true edge self-loop = back-edge site 0)
C1:0  ADD c0, c0, bnd INT_POS<=255 -> c1
C1:1  BR cc=LT ref=c1 true=C1 false=C2          (true edge self-loop = back-edge site 1)
C2:0  ADD c1, c1, bnd INT_POS<=255 -> c2
C2:1  JMP C3
C3:0  OP_RET retc=1, ret_refs=(c2)
```

Declared `W_budget=400`. The callee's worst-case interior bound is `B_callee_body = 16 + 16 + 8 = 40 U` with `dp_states(C0) = 16` — **excluding** `charge(OP_RET) = 6 U`, per the standardized definition of §8.4, so the folded site-stable charge is `40 + 6 = 46 U` (`8 + 46 U` per call site). Inline state product `24 · 2^12 = 98,304 > 4096` → **refused**; compositional `B_hat(K3) = 20 + 4 + 4 + 6·(8 + 46) + 4 = 356 U` with caller + callee DP states `1 + 16 = 17 <= 4096` → **admitted**. On the fast non-looping runtime path (`8 + 8 + 8 + 6 = 30 U` per call), `Work(E) = 20 + 8 + 6·(8 + 30) + 4 = 260 U`, `n = 2 + 6·(1 + 7) + 1 = 51`, outcome `SUCCESS`. Ledger `reserved=356, charged=260, refunded=96` (`356 = 260 + 96`), using `charge(OP_CALL) = 4 + 2·2 = 8 U` and `charge(OP_RET) = 4 + 2·1 = 6 U` exactly. The first inline refusal remains `m = 5`.

**Edge block-argument bindings (Axiom 13 clarity note).** Each `BR`/`JMP` edge in the listing above is the §2.6 `edge` form `(blk, arity cnt, arity × ref)`: `C0:1` supplies its target's declared argument values on the true edge to `C0` and on the false edge to `C1`; `C1:1` supplies them on the true edge to `C1` and on the false edge to `C2`; `C2:1 JMP C3` supplies `(c2)` to `C3`'s single argument, which `C3:0 OP_RET` returns. The callee entry `C0` receives its two arguments positionally from the caller's `arg_refs=(v0,v1)` as `a0, a1` under §8.2, and every traversal re-mints fresh instances for its target block's arguments under §2.4. The compact `true=C0` / `false=C1` notation abbreviates these value lists, not their arity; no instruction count, charge, `B_hat`, `Work(E)`, `n`, or `356 / 260 / 51 / 96` ledger figure changes.

**`K4` — inner fatal propagation and sub-budget conservation (two variants).**

```
K4a (DOMAIN_ERROR):
B0:0  CONST imm=0, bnd INT_POS<=255 -> v0
B0:1  OP_CALL callee_id=0, argc=1, arg_refs=(v0), retc=1, ret_bnds=(INT_POS<=255) -> v1
B0:2  HALT
C0:0  DIV a0, a0, bnd INT_POS<=255 -> c0        (a0 = 0: zero divisor, fatal DOMAIN_ERROR)
C0:1  OP_RET retc=1, ret_refs=(c0)
K4b (EXPRESSION_TOO_COMPLEX):
B0:0  CONST imm=1, bnd INT_POS<=255 -> v0
B0:1  OP_CALL callee_id=0, argc=1, arg_refs=(v0), retc=1, ret_bnds=(INT_POS<=255) -> v1
B0:2  HALT
C0:0  CONST imm=256, bnd INT_POS<=255 -> c0     (pre-dispatch bound exceedance, fatal EXPRESSION_TOO_COMPLEX)
C0:1  OP_RET retc=1, ret_refs=(c0)
```

Declared `W_budget=60`. Both variants: `B_hat = 20 + 4 + 6 + (4 + 6) + 4 = 44 U` (gateway + caller CONST + `OP_CALL` at `argc=1` + callee interior `DIV`/`CONST` 4 U + `OP_RET` at `retc=1` 6 U + caller HALT), `Work(E) = 20 + 4 + 6 + 0 = 30 U`, `n = 3`, no `OP_RET` and no caller `HALT` executed; terminal outcome `DOMAIN_ERROR` (tag 4) for `K4a` and `EXPRESSION_TOO_COMPLEX` (tag 3) for `K4b`, sealed at the fatal transition. Ledger `reserved=44, charged=30, refunded=14` (`44 = 30 + 14`) — conservation PASS with the outer caller's escrow intact. Zero new tokens.

**`K5` — token propagation across `OP_RET`.**

```
B0 initial token pool: [STATUS_NEG_EVEN_ROOT]
B0:0  CONST imm=0, bnd INT_POS<=2^64-1 -> v0
B0:1  OP_CALL callee_id=0, argc=1, arg_refs=(v0), retc=0, ret_bnds=()   (no -> target: P10 defines 0 ids)
B0:2  HALT
C0:0  TBL_GET t0, a0, fallback_blk=C1, bnd INT_POS<=255 -> c0   (t0 = declared static empty-table input; a0 = key; hit -> C0:1, miss -> C1)
C0:1  OP_RET retc=0, ret_refs=()
C1:0  CONST imm=9, bnd INT_POS<=255 -> c9
C1:1  JMP C2                  (block id; arity 0, successful fallback completion)
C2:0  OP_RET retc=0, ret_refs=()
```

Declared `W_budget=70`, `cap_bnd=16` (so `TBL_GET` charges `4 + 4·depth_16(16) = 8 U`). `t0` is the invocation's declared static `TABLE_MBTREE16` input (`cap_bnd=16`, `elem_bnd=255`, the ambient static-value precedent of `I3`), not an instruction, so it adds no charge; `a0` is the caller-supplied key `v0 = 0`. The listing declares two `OP_RET` exit blocks (`C0:1` hit exit, `C2:0` fallback exit); the measured miss path executes exactly one, so the declared figures are unchanged. `B_hat = Work(E) = 20 + 4 + 6 + 8 + 4 + 4 + 4 + 4 = 54 U` (gateway + caller CONST + `OP_CALL` at `argc=1` + `TBL_GET` + fallback CONST + JMP + `OP_RET` at `retc=0` 4 U + caller HALT), `n = 7`, outcome `NO_SOLUTION`, tokens: `STATUS_NEG_EVEN_ROOT` outstanding from the initial pool and never consumed; `STATUS_LOOKUP_MISS` born at `C0:0`, consumed only after `C1` completes successfully, and absent from the terminal verdict. No new token types; ledger `reserved=54, charged=54, refunded=0`. With no successful fallback completion the miss token stays outstanding and the outcome is still `NO_SOLUTION` — Tier O never alters the outcome.

**`K6` — static rejections (no execution).**

| Subcase | Declared input | Expected validator verdict |
|---|---|---|
| `K6a` | `OP_CALL callee_id=i` inside callee `i` (self-call), or any cycle `callee_id <= caller_id` | statically illegal — acyclic call-graph violation |
| `K6b` | call chain of length `9 > C_max = 8` | statically illegal — `C_max` exceedance |
| `K6c` | callee frame declaring `> F_max = 64` live values | statically illegal — `F_max` exceedance |
| `K6d` | `V.encoding = qir-enc-2` or `qir-enc-3` with envelope key `9` or opcode tag `30`/`31` | malformed / statically illegal — encoding-version dispatch |

Each: `B_hat = null`, `Work(E) = 0`, `n = 0` (zero inner postings), no terminal receipt beyond the declared refusal. These are validator-side checks; no execution transition is counted.

The fixture transcript's fixture blocks must be byte-identical between the two artifacts under §4.4's read-back discipline; their digests will be published in the Share 2 log. No fixture is a golden, and no fixture changes `E`, `n`, the corpus identity, or the 52 published trace-root lines of normal mode.

### 8.7 Acceptance Condition and Non-Discharge Register

Share 1 is **DISCHARGED** when this section is committed: the extension version pair is declared, preservation and the `V.encoding` dispatch gap are fixed, the key-9 callee table and acyclic rule are closed, the two opcode word grammars and frame commitment are fixed, the profile bounds/charges/compositional surrogate/sub-budget rules are declared, and `K1`–`K6` are hand-derived before implementation. The register remains open:

- **Share 2 — artifact/validator share**: **DISCHARGED at v0.3.0-draft.36**. Both implementations accept `qir-enc-4`/`qir-prof-ext-calls-1`, enforce key-9/tag-30–31 version gating, emit the byte-identical `K1`–`K6` fixture block (SHA-256[:16] `e83189cb00a56497`), and reproduce every §8.6 check exactly. The verification record is [`docs/logs/qnir/step6-2-call-artifact-share.md`](https://github.com/cdqn5249/cdqn/blob/main/docs/logs/qnir/step6-2-call-artifact-share.md).
- **Linear container convention (§8.2.1)**: SPECIFIED at v0.3.0-draft.36.4 (`rtag = 2` signatures, move semantics, unchanged accounting); implementation **QUEUED** — T149 (QnIR Rust+Python) then T150 (QnLang). Until T149 lands, both artifacts keep the integer-only frame binding of the T111 note, and every `rtag = 2` signature rejects as an unknown result type tag.
- **Linear container convention (§8.2.1)**: IMPLEMENTED in candidate code at v0.3.0-draft.36.5 — T149 (QnIR Rust+Python, `84/84` + `84/84`, corpus/digests bit-identical) and T150 (QnLang, `157/157`). The QUEUED bullet above is preserved as history and superseded for the current context; promotion remains `[PENDING]`.
- **Non-entry block arity (`F_max`)**: CLOSED at v0.3.0-draft.36.6 — T177 enforces `max_b arity(b) <= f_max` at the static gateway, the `OP_CALL` backstop (via `callee_live`), and block-entry binding in both artifacts; the T176 arity-65 bypass probe now rejects `REJECTION_BY_GATEWAY` identically in Rust and Python.
- **Intra-frame container edge transfer (§8.2.1)**: SPECIFIED at v0.3.0-draft.36.8 (`rtag = 2` admitted on intra-frame block arguments in entry and callee streams; copy-on-write edge registration preserving the source, distinct from frame-boundary move invalidation); implementation **QUEUED** — both artifacts currently bind only scalar edge arguments (a governed source into a scalar argument still passes as opaque `0` until the queued fix lands it as a typed rejection).
- **Intra-frame container edge transfer (§8.2.1)**: IMPLEMENTED in candidate code at v0.3.0-draft.36.9 — T188 (QnIR Rust+Python parity; wire C1 `SUCCESS` with `Work(E) = 94 U`, `B_hat = 106 U`). The QUEUED bullet above is preserved as history and superseded for the current context: decode admits `rtag = 2` on intra-frame block arguments, edge binding registers the governed instance copy-on-write, and a governed source into a scalar block argument rejects typed. Promotion remains `[PENDING]`.
- **Remaining Step-6 extensions**: FUTURE — Saturation, Fork–join, and Road proofs, each with its own evidence.
- **`Q1` / `Q3`**: `QUEUED` — long-term multi-tier retention/residency remains deferred.
- **`Q6`**: `QUEUED` — this section introduces no term include for any unregistered slug; the only term includes used are `boc-policy`, `receipt`, and `computational-consistency`, all already in `docs/qnir.md`/`docs/qnir_semantics.md`.
- **Sealing / promotion**: not claimed. Under {% include term.html id="computational-consistency" %}, the validity claimed here is internal consistency within the declared extension boundary: §8 is additive to §1–§7, its call graph is statically acyclic and depth-bounded, its sub-budgets inherit §3.3 exactly, and nothing in it amends a canon file, a committed vector, or a glossary entry.

---

## License and Invariant Lineage

This companion is licensed under the [Scaling Source License (SSL 1.0)](https://github.com/cdqn5249/cdqn/blob/main/LICENSE.md) (`LICENSE.md` at the repository root) and introduces no license-relevant divergence from the program of record. Its invariant lineage is the program of record's committed state at v0.3.0-draft.36: this file adds a new section (§8) whose declared semantics bind the committed §1–§7 and change no byte of them — no core or container opcode is re-tagged, no record field is added, no state component is introduced, no corpus or container fixture byte is re-versioned, and no glossary or navigation term is created. The step's own acceptance register in §8.7 is the sole discharge path for Share 1; the landing conditions are those of the draft — no promotion, no canon mutation, and QnIR remains `[PENDING]`.
