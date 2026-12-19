# CDQN — Chained and Distributed Quang Numbers

> **Qnv2 (CANDIDATE, Axiom 13):** [Qnv2/](Qnv2/) · [Qnv2 portal](https://cdqn5249.github.io/cdqn/v2/) · [qnv1-archive](https://github.com/cdqdn5249/cdqn/tree/qnv1-archive) (frozen Qnv1 baseline).
> Qnv2 adds receipts/spec docs only; Qnv1 unchanged.

**Author:** Christophe Duy Quang Nguyen  
**Portal:** [https://cdqn5249.github.io/cdqn/](https://cdqn5249.github.io/cdqn/)  
**License:** [Scaling Source License (SSL) 1.0](LICENSE.md)  

---

## The Inquiry

> *Can a discrete number system abstract any computable phenomenon in physical reality if every operation is strictly bound by finite physical laws?*

CDQN reconstructs computation from the ground up on that question: exact discrete rationals instead of IEEE 754 drift, no unmeasured state across abstraction boundaries, every state transition metered to thermodynamic limits, and all artifacts sealed inside a governed envelope. The full architectural thesis lives on the documentation portal — this repository hosts its sources.

*Status: specification and candidate-implementation phase. The portal sources are canonical or candidate artifacts; the conformance artifacts under `src/` are implementation evidence only. QnIR and QnLang both remain `[PENDING]`, and no pre-compiled binaries or runtimes are hosted here.*

---

## Documentation Map

Each specification exists as a source `.md` (this repository) and a rendered `.html` (the portal). Details, definitions, and reading order live there.

| Document | Specification (.md) | Portal (.html) |
|---|---|---|
| Documentation Portal & Roadmap | [docs/index.md](https://github.com/cdqn5249/cdqn/blob/main/docs/index.md) | [Portal](https://cdqn5249.github.io/cdqn/) |
| SIMEMP Constraints | [docs/simemp.md](https://github.com/cdqn5249/cdqn/blob/main/docs/simemp.md) | [simemp.html](https://cdqn5249.github.io/cdqn/simemp.html) |
| BOC Policy & Adjudication | [docs/boc.md](https://github.com/cdqn5249/cdqn/blob/main/docs/boc.md) | [boc.html](https://cdqn5249.github.io/cdqn/boc.html) |
| Abstraction Layers | [docs/abstractionLayers.md](https://github.com/cdqn5249/cdqn/blob/main/docs/abstractionLayers.md) | [abstractionLayers.html](https://cdqn5249.github.io/cdqn/abstractionLayers.html) |
| Qn Primitive Envelope | [docs/qnPrimitive.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qnPrimitive.md) | [qnPrimitive.html](https://cdqn5249.github.io/cdqn/qnPrimitive.html) |
| Q(0) Origin & Q(1) Calibration | [docs/q0_q1.md](https://github.com/cdqn5249/cdqn/blob/main/docs/q0_q1.md) | [q0_q1.html](https://cdqn5249.github.io/cdqn/q0_q1.html) |
| Single-Digit Integers Q(2)…Q(9) | [docs/q2_q9.md](https://github.com/cdqn5249/cdqn/blob/main/docs/q2_q9.md) | [q2_q9.html](https://cdqn5249.github.io/cdqn/q2_q9.html) |
| Qm — Quang Mathematics | [docs/qm.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qm.md) | [qm.html](https://cdqn5249.github.io/cdqn/qm.html) |
| Qm Geometry | [docs/qm_geometry.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qm_geometry.md) | [qm_geometry.html](https://cdqn5249.github.io/cdqn/qm_geometry.html) |
| Qm Calculus | [docs/qm_calculus.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qm_calculus.md) | [qm_calculus.html](https://cdqn5249.github.io/cdqn/qm_calculus.html) |
| Qexpr — CAE-DAG | [docs/qexpr.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qexpr.md) | [qexpr.html](https://cdqn5249.github.io/cdqn/qexpr.html) |
| Qs — Quang Semantics | [docs/qs.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qs.md) | [qs.html](https://cdqn5249.github.io/cdqn/qs.html) |
| Qlog — Quang Logics | [docs/qlog.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qlog.md) | [qlog.html](https://cdqn5249.github.io/cdqn/qlog.html) |
| Qphy — Quang Physics | [docs/qphy.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qphy.md) | [qphy.html](https://cdqn5249.github.io/cdqn/qphy.html) |
| Qchem — Quang Chemistry | [docs/qchem.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qchem.md) | [qchem.html](https://cdqn5249.github.io/cdqn/qchem.html) |
| Qbio — Quang Biology | [docs/qbio.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qbio.md) | [qbio.html](https://cdqn5249.github.io/cdqn/qbio.html) |
| Chronosa Vision | [docs/chronosa.md](https://github.com/cdqn5249/cdqn/blob/main/docs/chronosa.md) | [chronosa.html](https://cdqn5249.github.io/cdqn/chronosa.html) |
| Local Qn Node / cdqn Conduit (design paper) | [docs/cdqn.md](https://github.com/cdqn5249/cdqn/blob/main/docs/cdqn.md) | [cdqn.html](https://cdqn5249.github.io/cdqn/cdqn.html) |
| Qcc — Quang Cryptographic Chains (design paper) | [docs/qcc.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qcc.md) | [qcc.html](https://cdqn5249.github.io/cdqn/qcc.html) |
| Qs History Library | [docs/qs_history.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qs_history.md) | [qs_history.html](https://cdqn5249.github.io/cdqn/qs_history.html) |
| Qn Structures Proposal | [docs/qstructures.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qstructures.md) | [qstructures.html](https://cdqn5249.github.io/cdqn/qstructures.html) |
| History Library | [docs/history_library.md](https://github.com/cdqn5249/cdqn/blob/main/docs/history_library.md) | [history_library.html](https://cdqn5249.github.io/cdqn/history_library.html) |
| QnLang — Rung-0 Candidate Specification | [docs/qnlang.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qnlang.md) | [qnlang.html](https://cdqn5249.github.io/cdqn/qnlang.html) |
| QnLang Custody | [docs/qnlang_custody.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qnlang_custody.md) | [qnlang_custody.html](https://cdqn5249.github.io/cdqn/qnlang_custody.html) |
| DCC Profile Registry | [docs/dcc_profile.md](https://github.com/cdqn5249/cdqn/blob/main/docs/dcc_profile.md) | [dcc_profile.html](https://cdqn5249.github.io/cdqn/dcc_profile.html) |
| QnIR — Program of Record | [docs/qnir.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qnir.md) | [qnir.html](https://cdqn5249.github.io/cdqn/qnir.html) |
| QnIR — Semantics | [docs/qnir_semantics.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qnir_semantics.md) | [qnir_semantics.html](https://cdqn5249.github.io/cdqn/qnir_semantics.html) |
| QnIR — Work Accounting | [docs/qnir_accounting.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qnir_accounting.md) | [qnir_accounting.html](https://cdqn5249.github.io/cdqn/qnir_accounting.html) |
| QnIR — Conformance Oracle | [docs/qnir_conformance.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qnir_conformance.md) | [qnir_conformance.html](https://cdqn5249.github.io/cdqn/qnir_conformance.html) |
| QnIR — Commitments | [docs/qnir_commitments.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qnir_commitments.md) | [qnir_commitments.html](https://cdqn5249.github.io/cdqn/qnir_commitments.html) |
| QnIR — Containers | [docs/qnir_containers.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qnir_containers.md) | [qnir_containers.html](https://cdqn5249.github.io/cdqn/qnir_containers.html) |
| QnIR — Calls | [docs/qnir_calls.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qnir_calls.md) | [qnir_calls.html](https://cdqn5249.github.io/cdqn/qnir_calls.html) |
| QnIR — Bootstrap | [docs/qnir_bootstrap.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qnir_bootstrap.md) | [qnir_bootstrap.html](https://cdqn5249.github.io/cdqn/qnir_bootstrap.html) |
| QnIR — Golden Corpus | [docs/qnir_goldens.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qnir_goldens.md) | [qnir_goldens.html](https://cdqn5249.github.io/cdqn/qnir_goldens.html) |
| QnLang Toolchain | [docs/qnlang_toolchain.md](https://github.com/cdqn5249/cdqn/blob/main/docs/qnlang_toolchain.md) | [qnlang_toolchain.html](https://cdqn5249.github.io/cdqn/qnlang_toolchain.html) |
| Reflection — H10 & Finite Computation | [docs/reflections/h10_finite_computation.md](https://github.com/cdqn5249/cdqn/blob/main/docs/reflections/h10_finite_computation.md) | [h10_finite_computation.html](https://cdqn5249.github.io/cdqn/reflections/h10_finite_computation.html) |
| Unified Glossary | [docs/glossary.md](https://github.com/cdqn5249/cdqn/blob/main/docs/glossary.md) | [glossary.html](https://cdqn5249.github.io/cdqn/glossary.html) |

---

## Repository Structure

```
cdqn/
├── docs/                  # Portal sources, specifications, design papers, and receipts (docs/logs/)
├── src/
│   ├── qnir/              # QnIR assembler / validator / reference interpreter (Rust)
│   ├── qnir-py/           # QnIR second implementation (Python)
│   ├── qnlangc/           # Stage-0 QnLang compiler (Checker -> Exposer -> Compiler)
│   └── qnlangc-stage1/    # Stage-1 lexer -> parser -> emit seed (QnLang sources)
├── LICENSE.md             # Scaling Source License (SSL) 1.0 terms
└── README.md              # Project inquiry and entry points
```

---

## Implementation Progress (Milestone 2 substrate)

The following is **implementation evidence only**; it does not promote either specification to canon. `QnIR` and `QnLang` both remain `[PENDING]` in the portal milestone diagram. No roadmap claim is made here, and `ImplicitDeps = 0` remains a gating discipline of `docs/simemp.md` §1 rather than a measured result of this README.

- **QnIR conformance substrate (`src/qnir/`)** — `126/126` Rust tests pass at the verified baseline (`5ed5098`, T252 sealed), including T115 `BR`/`JMP` block-entry edge-argument binding, T118 multi-block key-9 callee decoding, T149 linear container `OP_CALL`/`OP_RET` moves (`docs/qnir_calls.md` §8.2.1, `rtag = 2`), T188 intra-frame container edge transfer, T197 `OP_TUPLE`/non-int trace-render parity, T199 `rtag = 3` tuple `OP_CALL` arguments and returns with `rtag = 4` zoom-boundary rejection, T202 O(1) `key_bnd` tail check, T217 recursive `rtag = 3` tuple validation with key-9/block-0 agreement, T222 folded call charge as `V_callee(entry)` reserve alignment, and T252 lossless eval_cbor record-hashing/SHA/store_enc optimization (E/trace/fixtures unchanged). The Rust reference and `src/qnir-py/qnir_ref.py` both replay the full **84/84** committed golden corpus with unchanged evidence digest `E = 5a438424…15da` and run trace root `369ada2b…5866`; fixtures `K` (`e83189cb00a56497`), `C` (`2c96b152f38a7d44`), `B` (`b6e8626488aa936a`), `F27`, and `F6` reproduce in both artifacts. Both artifacts carry lossless store-encoding memoization (T166; P1 bit-identical, Python driver evals ~15x faster).
- **QnIR v0.3 Step 6.1–6.3a** — Containers (`qir-enc-3`), calls (`qir-enc-4`), and bootstrap primitives (`qir-enc-5`: `BAND`/`BOR`/`BXOR`/`BSHL`/`BSHR`/`Q_HASH`, SCC-additive `B_hat`) are implemented and differentially verified in Rust and Python.
- **QnIR v0.3 Step 6.3b** — `OP_SATURATE` / fixed-width saturating arithmetic remain provisional as a Layer-3 `Q(rsi)` compile-time transform under `docs/boc.md` §2.3 / Axiom 13; `qir-enc-5` remains the safe fallback, with `P_gap = UNRESOLVED` until multi-host evidence exists.
- **QnLang Rung-0 Stage 0 (`src/qnlangc/`)** - `335/335` compiler tests pass at the verified baseline (`7d132a6`, T253 sealed; 0 ignored, 0 dropped, full §4.1 gate sequential). The Rust seed implements the three-part `Checker` -> `Exposer` -> `Compiler` pipeline, 14 semantic gates, `R12'` dual-channel diagnostics, `--target qir-enc-4|qir-enc-5`, contract-bound propagation, target-aware Gate 14, T117 multi-block CFG lowering with lazy `Q(match)` `BR`/`JMP` dispatch, T120/T142 lazy `Q(load)`, T139/T140 multi-block `Q(loop)`/`Q(fold)` (nested included, T144), and T150 linear `OP_CALL` container arguments/returns, with T160 exact `{0, 1}` comparison folding, T164 per-site `B_hat` parity, T195 structured control (`Q(2:if)` lazy branches, `Q(match)` block/scalar arms), T198 `Q(break)` early exit, T200 `rtag = 3` boundary signatures, T203 `--check` lowering parity, T204-T206 Stage-2 fail-closed sentinel guards, T207-T209 `Q(bypass)`/symbolic-qprim and `may_emit`/`Q(drop)` soundness with AST-accurate Gate-8/11/13, T210 `--verbose` deterministic telemetry with observation-only phase walls, T211 per-exit LoopExit affine reconciliation, the `0..255` literal lane with overflow sentinel and dynemit wide-literal closure (T212-T213), dynamic `Q(store)` append index (T218), affine tail-transfer rules with tuple-container rejection (T220), the roadmap and documentation GAP cleanup with `.gitattributes` seed line-ending pins (T224-T230), AST-accurate Gate-4 `promote` and Gate-5 dead-exemption removal (T233-T234), DCC telemetry composition with agent-guidance diagnostic spans (T235-T236), both-arms-break LoopExit reconciliation and the bypass-elision subset (T237-T238), a dormant `P_gap` predicate (T239), SUB seed support in the parser and dynemit seeds (T245), emit_program SUB fail-closed guard (T248), dynemit SUB source-order swap gate (T249), and T253 pipeline cap(24) 22-byte/24-code stream budget with node-overflow guard (pipeline LF `15df1108...`, B_hat 64218 <= 65000, e2e <= 74000); emitted programs are checked across both QnIR artifacts under `--eval-cbor`.
- **QnLang Stage 1 (`src/qnlangc-stage1/`)** - the `lexer -> parser -> emit` QnLang source seed is present with digest-pinned `types.qnl`, `cbor.qnl`, `driver_test.qnl`, `lexer.qnl`, `parser.qnl`, `emit.qnl`, `pipeline.qnl`, and `dynemit.qnl`; bounded increments landed: multi-digit `0..255` with `>255` overflow sentinel (T128/T212), signed literals `-Q(0)`..`-Q(255)` (T134/T212), genuine `OP_ADD` byte-exact emission (T155), modular `pipeline.qnl` container stages (T158), the `dynemit.qnl` multi-statement dynamic CBOR emitter wired end-to-end with `pipeline.qnl` (T162/T165/T168), `OP_MUL` (T169), fail-closed sentinel/overflow hardening (T193-T206), binary SUB encoding and selection through parser and dynemit (T245), emit_program SUB fail-closed guard (T248), dynemit SUB source-order swap gate (T249, qnlang draft.43, dynemit LF `2b94c1fd`), and pipeline cap(24) 22-byte/24-code stream budget with node-overflow guard (T253, pipeline LF `15df1108...`, B_hat 64218 <= 65000).

- **Open Alpha gaps** — key-9 callee emission in the Stage-2 seed, DIV seed support (the Stage-1 parser has no comma lane for `div_euc(a, b)` call forms), seed-cap Phase 2b raise from cap(24) to cap(32) (budget and shard recalibration required; cap(16)->cap(24) landed T253), Stage 2 self-hosting (wider literals landed: `0..255` with `>255` sentinel, T212); Step 6.3b saturation (`P_gap = UNRESOLVED`; the `P_gap` predicate itself is implemented dormant, T239); formal soundness proof of the SCC-additive surrogate. Landed and no longer open: `Q(loop)`/`Q(fold)` multi-block lowering (nested included), `OP_CALL` containers (`rtag = 2` moves), irreducible multi-entry SCC gating, exact frame-live-value `f_max` enforcement, genuine `OP_ADD` byte-exact emission (T155), `OP_MUL` (T169), the `dynemit.qnl` multi-statement dynamic CBOR emitter (T168), Stage-2 fail-closed sentinel/overflow hardening (T193–T206), the `0..255` literal lane with `>255` sentinel (T212), and pipeline cap(24) 22-byte/24-code stream budget (T253). The `cdqn` node contract (`Q4`) remains `QUEUED`; `Chronosa` and `QnKernel` are deferred post-Alpha.

### Attribution

> Derived from the original work by Christophe Duy Quang Nguyen under the Scaling Source License (SSL).  
> Parent Repository: [https://github.com/cdqn5249/cdqn](https://github.com/cdqn5249/cdqn)
