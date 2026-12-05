---
layout: default
title: QnLang Artifact Logs
description: Run transcripts and receipts for the QnLang `qnlangc` Stage-0/Stage-1 work
nav_exclude: true
---

# QnLang Artifact Logs

`src/qnlangc/` (+ `src/qnlangc-stage1/`); F19-separated; QnLang `[PENDING]`.

- [Stage 0 `qnlangc` I"A�A Rung-0 parser, gates, R11' (`stage0-qnlangc-rung0.md`)](stage0-qnlangc-rung0.html) I"A�A `v0.1.0-draft.3`; `qir-enc-4`; `R12'`; `call_worked` 78/78 `Rust==Python`.
- [Stage 0 `qir-enc-5` bootstrap (`stage0-qir-enc5-bootstrap.md`)](stage0-qir-enc5-bootstrap.html) I"A�A `v0.1.0-draft.4`; `qir-enc-5/qir-prof-ext-bootstrap-1`; tags 32-37; `Q(band/bor/bxor/bshl/bshr)`,`Q(hash)`,`Q(loop)`,`Q(variant)/Q(match)`,`Q(array)`.
- [Stage 0 `Exposer` `qir-verbalizer-1` + `R12'` (`stage0-exposer-r12.md`)](stage0-exposer-r12.html) I"A�A CheckerI"A�A+ExposerI"A�A+Compiler; `readback_sha256`; `--certify-readback`; `READBACK_CERTIFIED`.
- [Stage 1 `T33+T34+T37` (`stage1-t33-t34-t37-modules-calls-parity.md`)](stage1-t33-t34-t37-modules-calls-parity.html) I"A�A `src/qnlangc-stage1/`; `modules.rs` arena merge + intra-lib `alias::`; topological `callees` + nested `b_hat`; `driver_test` 124/124/0 n=23; `nested_ab` 60/60/0 n=8; `Rust==Python`.
- [Stage 1 readiness audit `T39+T40` (`stage0-t39-t40-readiness-audit.md`)](stage0-t39-t40-readiness-audit.html) I"A�A read-only exact-status; `Q(reuse)`/`Q(bypass)`/`Q(6:sym)`/`Q(2:split)`/`.0`/`.1`/`Q(loop)`/`Q(fold)`/`ARR_GET`/`CLOAD`/`S_max`/`F_max`.
- [T44 	mp_dir atomic isolation + Q(use) �"�A�7.1 (stage1-t44-tmpdir-isolation-qnuse.md)](stage1-t44-tmpdir-isolation-qnuse.html) - modules.rs tests AtomicU64+nanos unique; 33/33 5x + modules 6/6 5x; Q(use) sha256/\u0007lias::/E_NAMESPACE_COLLISION.
- [T45 Q(2:split) + .0/.1 (stage1-t45-2split-postfix.md)](stage1-t45-2split-postfix.html) - SplitI"A�A+guarded CMP/MUL/ADD; Postfix .0/.1I"A�A+FIELD; 37/37; SUCCESS Rust==Python.
- [T49 QnLang v0.1.0-draft.6 array primitives (t49-array-primitives-draft6.md)](t49-array-primitives-draft6.html) - additive `Q(arr_len)`/`Q(arr_get)` immutable borrow + `Q(arr_set)` linear update; `ARR_LEN=18`/`ARR_GET=19`/`ARR_SET=20`; `4`/`8`/`10 U`; docs/qnir_containers �"�A�7.3-�"�A�7.5; F19; QnLang `[PENDING]`.
- [T50 Q(arr_len)/Q(arr_get)/Q(arr_set) lowering (t50-array-builtins-lowering.md)](t50-array-builtins-lowering.html) - parser+gates+lowering; `ARR_LEN=18`/`ARR_GET=19`/`ARR_SET=20`; `4`/`8`/`10 U`; borrow vs linear consume; static OOB/value rejection; dynamic OOB `EXPRESSION_TOO_COMPLEX`; 45/45; `Rust==Python`.
- [T52 Q(fold) ARR_GET elem_bnd (t52-fold-arr-get-elem-bound.md)](t52-fold-arr-get-elem-bound.html) - fold uses `array_elem_hi(seq).unwrap_or(hi)`; byte values > range ceiling now succeed; �"�A�6.4 `Pair` fold byte-stable; accumulator scalar/tuple/array admitted; 48/48; `Rust==Python`.
- [T53 Stage-1 lexer.qnl (t53-stage1-lexer-partial.md)](t53-stage1-lexer-partial.html) - pure `lex2` mask classifier; scalar `SUCCESS` `Rust==Python`; array integration blocked by verified stage-0 call/arr_set lowering defects; 51/51.
- [T54 OP_CALL lowering fixes (t54-call-lowering-fixes.md)](t54-call-lowering-fixes.html) - multi-arg argc encoded; OP_RET returns tail; callee/entry value-id separation; 3 repros now `SUCCESS` `Rust==Python`; 55/55.
- [T55 fold Binds / array params / I_Sec paths (t55-fold-binds-array-params-paths.md)](t55-fold-binds-array-params-paths.html) - per-iteration fold local SSA; array-typed pattern params gated; `sub/lib.qnl` imports admitted with traversal rejection; 60/60.
- [T56 container safety gates (t56-container-safety-gates.md)](t56-container-safety-gates.html) - reject containers across OP_CALL/OP_RET and in split arms; affine leak gates confirmed; 64/64; `Rust==Python`.
- [T57 Stage-1 array lexer parity (t57-stage1-array-lexer-parity.md)](t57-stage1-array-lexer-parity.html) - full `Q(array)` fold driver; 5 packed tokens; `B_hat=7236`; `SUCCESS` `Rust==Python`; 64/64.
- [T58 Stage-1 parser.qnl parity (t58-stage1-parser-parity.md)](t58-stage1-parser-parity.html) - pure scalar `parse_emit`; lexerI"A�A+parser array driver; `B_hat=6134`; `SUCCESS` `Rust==Python`; 66/66.
- [T60 exact comparison booleans (t60-exact-comparison-booleans.md)](t60-exact-comparison-booleans.html) - all 7 comparisons lowered to {0,1}; 56 value-asserting cases; `Rust==Python`; 67/67.
- [T61 exact Stage-1 lexer (t61-exact-stage1-lexer.md)](t61-exact-stage1-lexer.html) - mask/nibble classification fixed; 25 exact packed-token value assertions; `Rust==Python`; 68/68.
- [T64 diamond Q(use) dedup (t64-diamond-use-dedup.md)](t64-diamond-use-dedup.html) - shared imports merge once; distinct aliases resolve; value-asserted Rust==Python; 72/72
- [T65 Stage-1 parser state machine (t65-stage1-parser-state-machine.md)](t65-stage1-parser-state-machine.html) - real parse_step state machine; exact AST value assertions; malformed no-Bind; Rust==Python; 73/73
- [T67 Stage-1 emit round trip (t67-stage1-emit-roundtrip.md)](t67-stage1-emit-roundtrip.html) - emit.qnl pure library; end-to-end lexerI"A�A+parserI"A�A+emit parity; `B_hat=15704`; `SUCCESS` `Rust==Python`; 75/75.
- [T71 Stage-1 emit envelope bytes (t71-stage1-emit-envelope.md)](t71-stage1-emit-envelope.html) - exact 283/291-byte `qir-enc-5` envelope via direct `u64` word chunks (`emit_envelope_word`, no per-byte call loop); lexer->parser->emit fold; trace `ARR_SET(cap=40)` chunk extraction; emitted envelope `SUCCESS` `Work(E)=36 U` `n=4` in Rust and Python.
- [T74 nested-call b_hat compositional fix (t74-nested-call-bhat.md)](t74-nested-call-bhat.html) - `lower.rs` folds callee interiors in reverse topo order with split `hash_bnds`/`charge_at`; budgets use compositional `20+folded[cid]`; padding callees valid OP_RET; 4 parity/boundary tests; `cargo test --offline` 3x exit 0.
- [T76 entry sid offset / remove dummy padding callees (t76-entry-sid-offset.md)](t76-entry-sid-offset.html) - entry value-defining sids start at `n_callees` (no dummy padding); removed invalid T54 padding; restored strict Rust==Python nested-call parity on all 4 t74 tests; added nonzero entry-arg nested-call value/parity test; adjusted padding-only pins; `cargo test --offline` 3x exit 0.
- [T78 Q(2:split) and tuple projection Rust==Python parity closure (t78-split-tuple-parity.md)](t78-split-tuple-parity.html) - split T/F and `.0/.1/.0.1/.1.0` projection parity tests under qir-enc-4/5; Rust==Python `key_lines` + qnlangc `b_hat==qnir B_hat`; 82/82 ×3; `.2+` lowering deferred (`E_LOWERING_AMBIGUOUS`).
- [T79 Stage-1 emit.qnl Q(0) repair and scalar byte parity (t79-stage1-emit-zero-and-scalars.md)](t79-stage1-emit-zero-and-scalars.html) - zero selector `(lv != Q(48))`; Q(0)/Q(1)/Q(7)/Q(9) byte-for-byte qir-enc-5 envelopes (283/291/291/291 B); Rust==Python parity, Work(E)=36 U, n=4, distinct P1; driver B_hat=17764; 82/82 x3.
- [T80 Tuple field .uint lowering (t80-tuple-field-uint-lowering.md)](t80-tuple-field-uint-lowering.html) - single-op postfix `.<uint>` -> `OP_FIELD [base, idx]`; 4-tuple `.0..3` under qir-enc-4/5 and Q(hash) digest `.0..3` under qir-enc-5; Rust==Python parity, distinct P1, qir-enc-4 hash rejection; bootstrap pins unchanged; 84/84 x3.
- [T81 Static tuple-arity and non-tuple projection gate (t81-tuple-arity-gate.md)](t81-tuple-arity-gate.html) - Gate 2 E_BOUND_OVERFLOW for statically known .<uint> OOB / non-tuple bases; aliases, nested tuples, Q(hash) arity 4; Gate 5 array behavior preserved; 85/85 x3.\n
- [T84 Q(match)/Q(loop)/Q(metric_dot) Rust==Python execution parity (t84-match-loop-metric-dot-parity.md)](t84-match-loop-metric-dot-parity.html) - parity-only; Q(loop)@trip(3)+Q(match) both arms via Q(2:cons) tags + Q(metric_dot)(pa,pb)=zero orthogonal/non-orthogonal scalar Qd; SUCCESS + r.b_hat==Some(qnir_bhat) + identical key_lines + distinct P1 under qir-enc-4/qir-enc-5; reuses eval_parity; no src edits; 87/87 x1.
