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
- **Workflow telemetry over unit-test count:** Prioritize end-to-end monitored CLI runs (`qir_bytes`, `qir_sha3`, `validated_nodes`, `caps_checked`, `nodes_executed`, `steps_spent`, `lower_us`, `validate_us`, `exec_us`, `outcome`, `reject_code`, `--write-receipt`).
- **Single execution pipeline:** Dual-path `exec_qnl_structured` permanently retired (`M26`, `46d781d`). All `*.qnl` execution goes through `lower_qexpr_to_qir ? encode/decode_module_qir ? validate_module ? exec_qir_module_traced`.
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
- **Fixtures (`examples/01`?`05`):** All 5 run through `check` / `expose` / `QNL\0QIR` `run`:
  - `01_div_qr_exact_int.qnl` (`qir_sha3=0x79112cf9dff5a37b`), `02_exact_real_refine_e.qnl` (`0xa788400308628aa1`), `03_tensor_share_loop.qnl` (`0xa8ccaa06f50fe143`), `04_mod_pk_hensel.qnl` (`0xbdde96783cc4124d`), `05_crt_wrap_sat_audit.qnl` (`0x6931bfb4d276d84e`, counter-validation).
- **Stage-0 `src/` (`58/58` tests, `M19`?`M26` + `ex05`):**
  - `M20` (`09e984b`), `M21` (`04d9831`), `M21b` (`fc692dc`): `PREAMBLE.md` raw-output + strict executor-only guards; structured `run` telemetry (`lower_us`/`validate_us`/`exec_us`, `nodes_executed`, `steps_spent`, `outcome`, `reject_code`).
  - `M22` (`520ea9c`), `M24` (`35d419e`), `M25` (`7e9cf74`), `M26` (`46d781d`): `Mod[p,k]`, `OP_LOOP`/`OP_TENSOR_IDX`/`OP_REWRITE`/`OP_SHARE`, `OP_VARIANT`/`OP_MATCH`/`ExactReal` `e - r` lowered & executed on `QNL\0QIR`; per-slot `OP_PROJ` linear check; dual-path `exec_qnl_structured` retired (`+41/?563` lines).
  - `M23` (`eb4a0a5`): `run --write-receipt <path>` appends hash-chained `QNL:RCP:1` records (`Val`/`Trap`/`Reject`), verified via `expose-full-demo --receipt` (`records=4` on `ex05` `257acd7`).
- **Tracked Stage-0 Gaps / Next `qir:v1` Freeze Blockers:**
  1. `ModPkError::ExhaustedFuel` currently reports `outcome=Reject` (`ModPk(ExhaustedFuel)`) instead of `outcome=Trap` (`Exhausted(steps)`).
  2. `sub_wrap`/`sub_sat`/`mul_wrap`/`mul_sat` lower in `lower_qexpr_to_qir` but are unimplemented in `exec_nodes_traced`.
  3. `expose-full-demo --receipt` verifies chain integrity without cross-checking `record.qir_sha3` vs exposed module.
  4. `Bytes<N>` + Host I/O (`0x30?0x33`), `OP_CALL` (`0x0E`) multi-fn validation/execution, variant-scrutinee `OP_MATCH`, `tensor_mk`/`contract`, and per-card `b_max`/`z_max` enforcement.
