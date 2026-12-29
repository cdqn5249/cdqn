# BOC Policy & Overall Project Context Complement

- **Visibility:** `PUBLIC` (zero local paths, secrets, or gitignored data)
- **Updated:** `2026-12-29`
- **Purpose:** Durable context complement for contributors and AI agent sessions working on `cdqn` (`Qn` / `Qm`).

## 1. Best of Choices (`BOC`) Policy
When choosing between valid implementation or specification options:
1. Choose the option that best preserves or improves **`Qn` universe consistency**.
2. Among those, choose the **most explicit** option (zero implicit casts, zero hidden assumptions, deterministic traps/halting).
3. If still undecidable, choose by **dependency priority** (specs before proofs/implementations; foundation layers before extensions).

## 2. Verified `Qn` Universe Roots
- **Spec depth-0 roots (`Spec 03 v2`, `Spec 04 v3`):**
  1. Metric/unit structure `(S, d, ?, u? = 1)` with `site : NodeID ? S`.
  2. Unit entity `I` (`supp = ?`, `b = H = W = T = 0`, no `?`) and `A1 [AXIOM]` (`I ? X = X ? I = X ? I = I ? X = X`).
  3. Scale quantum `u_z = ?^(-z)?u?` (`? = 2` internal, `10` display) generating `Scaled[?,z]`, `Rat`, `ExactReal` (`k_hi - k_lo ? 2`, `Bool3`), and `Mod[p,k]` (`Spec 19 v1`).
- **Lean 4 (`proofs/`):** Pure `Init` (zero `axiom` declarations, checked externally on `live.lean-lang.org` v4.38.0-rc2; Lean not required locally). Zero-dependency roots: `Ev`, `Cost`, `Caps`, `Cap`, `Opcode`, `SpGraph`, `PureExpr`, `Reach`.

## 3. Architectural & Process Rules (Locked)
- **Specs `00`?`20` frozen:** No new `spec/*.md` files without explicit `OVERRIDE_SPEC` while Stage-0 catches up.
- **Strict Executor-Only Policy (`logs/PREAMBLE.md`):** Automated executors apply only exact verbatim edits, never invent fixes/workarounds or silence warnings (`#[allow(...)]` / dummy calls), and report raw unfiltered stdout/stderr + exit codes.
- **Always dump raw bytes before editing:** Never trust AI-summarized file reads; use line-numbered shell output to verify edit anchors.
- **Workflow telemetry over unit-test count:** Prioritize end-to-end monitored CLI runs (`qir_bytes`, `qir_sha3`, `validated_nodes`, `caps_checked`, `nodes_executed`, `steps_spent`, `lower_us`, `validate_us`, `exec_us`, `io_bytes`, `outcome`, `reject_code`, `--write-receipt`).
- **Single execution pipeline:** Dual-path `exec_qnl_structured` permanently retired (`M26`, `46d781d`). All `*.qnl` execution goes through `lower_qexpr_to_qir ? encode/decode_module_qir ? validate_module ? exec_qir_module_traced`.
- **Unified Module Manifest (`M28a`, `8c66a46`):** Keep per-Qn `QnCard` hashes minimal/cache-invariant; surface module-level `Dependencies / Capabilities / Constraints / Lineage / Limitations` once per module at the top of `expose <file> [summary|audit]`.
- **`Constraints` vs `Limitations`:** Keep distinct (`Constraints` = enforceable budgets/invariants; `Limitations` = inherent G?del/Richardson/silicon boundaries).
- **`Anchor` = `A7` only:** Data-dependency dominance node (`Down_dep(%a)`, `Spec 04 v3` ?2.A.2). Competing `anchor` term discarded.
- **Human UI deferred (pure `qnlang` only):** No HTML/JS/browser renderer; UI waits until `qnlangc` matures (`Qn ? Qn` + minimal `Spec 16 v2` host sink).
- **Built-in agent docs in `exposer`:** Offline `guide` and `op-sig [name]` live in `exposer.rs`.
- **Non-replayable `(?, steps, W, T)` (`Spec 20 v1`):** Security target is unforgeable monotonic accounting and anti-replay receipts?not deterministic aperiodicity as crypto. Silicon leaks remain empirical (`A2`/`A3`, `A9b`).
- **Immutability, caps & visibility:** Never edit published `spec/*.v<M>.md` in place; `? 1,500` tokens (`? 6,000` chars / `? 180` lines); zero `PUBLIC ? LOCAL` deps.
- **Known stale `Depends On` pins (deferred until spec unfreeze):** `spec/02.v4` (`10.v1`?`v2`), `spec/03.v2` (`02.v2`?`v4`), `spec/13.v1` (`04.v2`/`10.v1`?`v3`/`v2`).

## 4. Compute-Efficiency Principles (Real Measurements Only)
1. **Amortize data movement & sharing** (`?(A)`, `Up_dep` cache reuse, link floor `W(e) ? H(X)?d(e)`).
2. **Keep local places separate from global size** (`Mod[p,k]` / `v_p^k` vs `Scaled[?,z]` via explicit coupling; avoid naive averages).
3. **Approximate/modular work ? exact O(k) recovery** (`ExactReal` zoom, CRT, Hensel lift, `lin_arith_cert`) measured via `*.qnl.receipt`.

## 5. Current Verified Baseline (as of `2026-12-29`)
- **Specs:** `00`?`20` active (`08` local-only), incl. `11.v3`, `16.v2`, `17.v2` (`d3cac0a`), `18.v2` (`3d0dcfd`), `19.v1` (`81cb236`), `20.v1` (`413b252`).
- **Lean 4 (`proofs/`):** 4 pure-`Init` files incl. `qn_qm_mod_pk.lean` (`8b7a2a8`).
- **Fixtures (`examples/01`?`07`):** All 7 run through `check` / `expose` (with Module Manifest) / single `QNL\0QIR` `run`:
  - `01_div_qr_exact_int.qnl` (`qir_sha3=0x79112cf9dff5a37b`), `02_exact_real_refine_e.qnl` (`0xa788400308628aa1`), `03_tensor_share_loop.qnl` (`0xa8ccaa06f50fe143`), `04_mod_pk_hensel.qnl` (`0xbdde96783cc4124d`), `05_crt_wrap_sat_audit.qnl` (`0x6931bfb4d276d84e`), `06_bytes_host_io.qnl` (`0xb636a9d72c5c446e`), `07_multi_fn_call.qnl` (`0xfc8a8bc9e38df184`).
- **Stage-0 `src/` (`64/64` tests, `M19`?`M28b`):**
  - `M20`?`M21b` (`09e984b`, `04d9831`, `fc692dc`): `PREAMBLE.md` raw-output + strict executor-only policy; structured `run` telemetry.
  - `M22`?`M26` (`520ea9c`, `eb4a0a5`, `35d419e`, `7e9cf74`, `46d781d`): `Mod[p,k]`, `run --write-receipt`, `OP_LOOP`/`OP_TENSOR_IDX`/`OP_REWRITE`/`OP_SHARE`, `OP_VARIANT`/`OP_MATCH`/`ExactReal` `e - r`, per-slot `OP_PROJ` linear check, dual-path retired (`+41/?563` lines).
  - `ex05` (`257acd7`): counter-validation (`add_wrap`/`add_sat`, `mod_inv`, `mod_pow`, `crt_pair`, `Int` `loop`, `records=4` receipt chain).
  - `M26b` (`856d3f7` / `2fcea3d`): `ModPkError::ExhaustedFuel` ? `Trap(Exhausted("steps"))`, `sub_wrap`/`sub_sat`/`mul_wrap`/`mul_sat`, `expose_full.rs` `qir_sha3` receipt binding check (`matched`/`MISMATCH`/`unpinned`).
  - `M27` (`76230fa` / `d0cdcb9`): `Bytes<N>` (`0x0E`), `IoTok` (`0x10`), `bytes_slice` (`0x30`), workspace-confined `io_read`/`io_write`/`io_print` (`0x31?0x33`), MCU ban & traversal denial.
  - `M28a` (`8c66a46` / `b4a21ca`): `module.rs` 64-hex `sha3-256`, `|`-split/comment-aware `cap=`, `parse_imports`/`extract_module_caps`; unified Module Manifest header in `exposer.rs` + `main.rs` (`render_audit` marked `#[cfg(test)]`).
  - `M28b` (`41bfada` / `3fad876`): multi-function `OP_CALL` (`0x0E`) lowering, duplicate-fn/arity/`A8` capability checks in `qir_bin.rs`, `entry_fn` selection, `MAX_CALL_DEPTH=32` execution in `runner.rs`, `examples/07_multi_fn_call.qnl`.
- **Remaining `qir:v1` Freeze Blockers / Next Candidates:**
  1. `M29`: `Variant` `OP_MATCH` (`Ok`/`Err` for `io_read`), per-card `b_max`/`z_max` bounds (replacing hardcoded `Scaled2` `(24, 64)`), `io_read` size cap & symlink check.
  2. `M30`: Cross-module `import` elaboration (`Spec 15` `pcr_prev` + `export`-site cap intersection + `call($alias.fn, ...)` + `QNL:PKG:1` semver/binding).
  3. Remaining runtime ops (`tensor_mk`/`contract`, `unit_i`, `apply_lemma`).
