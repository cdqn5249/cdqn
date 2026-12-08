---
layout: page
title: QnIR T111 — QnIR documentation alignment with src/qnir ground truth
description: Axiom 13 successor records for the QnIR companions and linked errata on immutable historical QnIR receipts
nav_exclude: true
---

# QnIR T111 — QnIR documentation alignment (DOCS-ONLY, F19)

- Date: 2026-12-08.
- Baseline: `2dfefbf74945b86694a2ad4f14d4521d0ff3303b` (`main == origin/main`, `git diff HEAD --stat` empty; T110 sealed).
- Explicit scope (F19 strict): edit/create ONLY `docs/qnir.md`, `docs/qnir_semantics.md`, `docs/qnir_accounting.md`, `docs/qnir_calls.md`, `docs/qnir_bootstrap.md`, `docs/logs/qnir/t111-qnir-doc-alignment.md` (this receipt), `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md` (<= 40 lines). NOT `src/*`, `docs/qnir_goldens.md`, `docs/qnir_containers.md`, `docs/logs/qnir/{t95*,step6-3*}.md`, `docs/logs/qnlang/*`, `docs/qnlang.md`, `docs/dcc_profile.md`, `docs/simemp.md`..`docs/qbio.md`, `docs/_data/glossary/`, `docs/index.md`. No `cargo test`; no commit or push.
- Step-0 pre-read: `docs/logs/OPENCODE_RUNBOOK.md`, `docs/logs/CONTEXT_BOOT.md`, all five QnIR companions listed above in full, and the read-only truth slices `src/qnir/src/{interp,value,bhat}.rs` (`interp.rs:480,1438,1492,1577,1593,1891`; `value.rs:181–186`; `bhat.rs:70–85`), `src/qnir/tests/t91_panic_to_typed_fatal_parity.rs:71–76`, and `docs/logs/qnir/{index,t91*,t93*,t95*,step6-3*}.md`.

## 1. Companion updates (Axiom 13; every prior record, table, and digest preserved verbatim)

| File | New stamp | Changes of record |
|---|---|---|
| `docs/qnir_semantics.md` | `0.3.0-draft.8.5.1` → `0.3.0-draft.8.5.2` | §2.3 `DIV`/`MOD` state the truncating identity `n = d · q + sgn(n) · r` and that Euclidean `div_euc`/`mod_euc` lowering needs an explicit sign adjustment; `MOD`'s `\|...\|` rendering replaced by `abs(...)`; §2.5 `Φ_status` gains a row for every execution-time typed `EXPRESSION_TOO_COMPLEX` birth (bound exceedance, `i128` overflow, `MIN / -1`, non-int operand, `FIELD` OOB/non-tuple, non-dyadic zoom, container OOB/batch, bitwise width/shift, `Q_HASH` bound); §2.7 supersedes the open `Exec::Const` note with T91's fixed `const_min`/`div_min`/`mod_min`, records the `i128::MIN` `CONST`-vs-`SUB` asymmetry, `put_container` opaque `Value::int(0)`, and `ZOOM` `neg: false`. |
| `docs/qnir_accounting.md` | `0.3.0-draft.8.3.1` → `0.3.0-draft.8.3.2` | §3.1 and §3.5 qualify the unqualified rejection-posting wording so it cites the two-class rule: pre-dispatch `0 U` versus in-operation container charge (`C4b` `68 U`, `C5` `54 U`). |
| `docs/qnir_calls.md` | `0.3.0-draft.36.1` → `0.3.0-draft.36.2` | §8.4/§8.6 standardize `B_callee_body` to exclude `charge(OP_RET)`: `40 + 6 = 46 U` in `K3`, `B_hat(K3) = 356 U` unchanged (the earlier `46 + 6 = 52 U` double-counted). §8.2 records integer-only frame binding (`bnd` cannot encode `TAG_CONTAINER`; `K5`'s `t0` is static); §8.3 records `f_max` `argc`-only checking with `depth >= 8` / `argc > 64` runtime backstops and open frame-live-value enforcement. |
| `docs/qnir_bootstrap.md` | `0.3.0-draft.37` → `0.3.0-draft.37.1` | §9.2: `bnd(w)` directly encodes `w ∈ {8,16,32,64}` via `dec_bnd()`; operands `0 <= val <= 2^w - 1`, shifts `0 <= s < w`; two `A§2.6` headers corrected. §9.4: SCC-additive `B_hat` composes with key-9 callees under `Σ dp_states(callee) + #call_sites + caller_scc_states <= S_max`; formal soundness proof / irreducible-multi-entry-SCC gating remains open. §9.5: `Q_HASH` `4.43×` anchor sensitivity with `P_gap = UNRESOLVED`. §9.6: `B3b` listing restores `B0:2 HALT`. |
| `docs/qnir.md` | `0.3.0-draft.36.1` → `0.3.0-draft.36.2` | New v0.3.0-draft.36.2 wave record; Document Map version stamps `8.5.2`/`8.3.2`/`36.2`/`37.1`; legacy `V.prof` aliases `qir-prof-golden-1` and `qir-prof-bootstrap-1` and the unexercised `s_max = 1024` DP-refusal nuance recorded. QnIR `[PENDING]` and `84/84` untouched. |
| `docs/logs/qnir/index.md` | — | One additive index line for this receipt. |
| `docs/logs/CONTEXT_BOOT.md` | — | Current baseline `2dfefbf + T111`; stale panic-corner wording replaced with the verified `put_container`, `f_max`, `s_max`, and `ZOOM` nuances. |

## 2. Linked errata on immutable historical receipts (`docs/boc.md` §9.8)

Corrections are new linked records; the original bytes are retained verbatim and were valid in their original context. No `docs/logs/qnir/{t95*,step6-3*}.md` byte is touched.

- **`t95-pure-strict-lattice-parity.md:47`** — `SUPERSEDES_FOR_CURRENT_CONTEXT`. The stale note "Rust `Exec::Const` `i128::MIN` immediate and raw `DIV/MOD i128::MIN / -1` panic corners remain (T91 scope; no fixture exercises them)" is superseded: T91 made `const_min`, `div_min`, and `mod_min` typed fatal with canonical cause in Rust and Python, parity-tested at `t91_panic_to_typed_fatal_parity.rs:71–76`. The genuine asymmetry is narrower: `i128::MIN` is rejected as a `CONST` immediate but constructible via `SUB`. The T95 receipt's lattice and test results remain applicable.
- **`step6-3-bootstrap-trade-study.md:117`** — erratum (`REASSESSES` the notation only). `perm_Ĩ` is a glyph typo for `perm_π` in the Stage-2 lexicographic key `LexKey = (ImplicitDeps, perm_π(W_worst, M_coupling, P_gap))`; π = Efficiency, Modularity, Portability under the standing `docs/boc.md` §7 order. The recorded Tier-1 verdicts and measurements are unaffected.
- **`step6-3b-saturation-trade-study.md:15`** — erratum (`REASSESSES` the notation only). `β_dcc, β_t` should read `κ_dcc, κ_t` for the `Q(reuse)` two-axis admission coefficients. The measured placements (Layer-3 `Q(rsi)` transform; macro-lowered `SAT_*`) and `P_gap = UNRESOLVED` are unaffected.
- **`step6-3a-bootstrap-artifact-share.md:45–51`** — `POST_MORTEM_OF`. The `sha16=` values on the `normal`/`F27`/`F6`/`C`/`K` mode lines hash the **full mode stdout**, not an isolated fixture block; the isolated `--fixture B` block digest remains `b6e8626488aa936a`, and the mode-line equality checks remain valid as written. No fixture byte or digest is reissued.

## 3. Verification of record

- LF line endings (`CRLF = 0`), UTF-8 without BOM on every touched file; `docs/logs/CONTEXT_BOOT.md` <= 40 lines.
- Zero new glossary slugs and zero new term-include tags across the five companions.
- `git diff --check` EXIT=0; `git diff --stat` lists only the eight allowed files.
- No `cargo test` run; no commit or push made by T111.
- Frozen artifacts unchanged: 84/84 goldens, `E = 5a438424…15da`, trace root `369ada2b…5866`, fixture digests K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, F27/F6. QnIR remains `[PENDING]`; the promotion criterion is unchanged and unmet.
