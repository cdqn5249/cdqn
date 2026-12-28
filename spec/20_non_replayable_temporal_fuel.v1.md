# Spec 20 — Non-Replayable Temporal Identity (`τ`), Monotonic Fuel & Timing Boundary

- **File:** `spec/20_non_replayable_temporal_fuel.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,250` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v2.md`, `spec/01_scope_and_epistemics.v2.md`, `spec/03_carrier_and_numerics.v2.md`, `spec/04_types_and_axioms.v3.md`, `spec/05_halting_and_resume.v2.md`, `spec/06_compiler_kernel_receipts.v2.md`, `spec/16_qir_binary_and_host_io.v2.md`, `spec/17_opcode_type_signatures.v2.md`

## 1. Scope & Honest Security Boundary
Defines **non-replayable semantic accounting** for logical time `τ`, execution steps, work `W`, span `T`, and empirical receipts so no execution path can silently reset, skip, or replay stale state.
- **What this prevents:** Budget resets, stale-epoch/stale-profile receipt reuse, duplicate relay hops, and dual-path validation bypasses inside the `qir`/WAL/receipt model.
- **What this does NOT claim:**
  1. **Aperiodicity ≠ secrecy:** Deterministic aperiodic `(W, T, d)` schedules may reduce periodic NoC/cache/power resonance, but do **not** prevent timing attacks by themselves.
  2. **Secret-independence requires constant-envelope ops:** Eliminating observable timing leakage in the abstract model requires prohibiting secret-dependent branching, variable-exit division/inverse, and secret-indexed memory reads.
  3. **Silicon boundary:** Cache, speculation, DVFS, and throttling leaks remain empirical (`A2`/`A3` `[HYPOTHESIS]`, reconciled via `*.qnl.receipt`, never assumed `Proved`). Security hardness assumptions stay `[ASSUMPTION]` (`A9b`).

## 2. Monotonic Logical Event Identity (`τ = (epoch, seq)`)
- **Node-local strict monotonicity (`Spec 03 v2`, `A6`):** Each node persists `epoch ∈ ℕ` and MUST increment `epoch` strictly before emitting any event after reboot/crash. Within an `epoch`, `seq ∈ ℕ` strictly increases per event (`τ₁ < τ₂` lexicographically).
- **Cross-node order:** Message receipt enforces `τ_send(X, src) ≺ τ_in(X, dst)` using each node's own clock; global `≺` MUST remain acyclic (no cross-epoch clock merging).
- **Single-use relay tokens:** A relay/wire hop consumes `τ` linearly (at most once; duplicate `(id_a, epoch, seq)` rejected within dedup scope). Local `→_dep` fan-out and `Share` mint fresh distinct tokens.

## 3. Non-Replayable Fuel & Recovery Ordering
- **Strict lexicographic decrease:** Every execution transition (`loop` iteration, `call`, `refine`, `mod_pow` bit-step, `match` dispatch) MUST decrement `steps_rem` (and crash-restart decrements `recovery_rem`), enforcing strict decrease on `(recovery_rem, steps_rem)` (matching `proofs/qn_core_theorems_part2.lean`).
- **Monotonic `F_spent` across resume:** Durable `*.qnl.wal` checkpoints record cumulative `F_spent`. Restoring an older checkpoint MUST NOT reset `F_spent` or refund spent `(steps, W, T, recovery)`.
- **Non-negative work/span accounting:** `b, H, W, T, d, γ, fuel ≥ 0` (`Spec 03 v2` §2). Transport/sharing durations between `Qn` nodes respect `W(e) ≥ H(X) · d(site(u), site(v))`; unbilled transfers are non-conformant.

## 4. Receipt & Witness Freshness (Anti-Replay Grounding)
- Every `*.qnl.receipt` record links sequentially via `prev_digest → digest` under an allowlisted `alg_id` (`Spec 11 v3` §2) and MUST be bound to its `(Up_dep / decl digest, profile_digest, kernel_version, dialect)`.
- **Stale rejection rule:** Replaying a valid-signature receipt produced under an older `profile_digest`, `kernel_version`, or superseded `Up_dep` MUST NOT promote `Ev` to `Grounded` and invalidates only affected `A7` `Down_dep` cones (`Spec 04 v3`, `Spec 06 v2`).
- **Revoked rule/opcode invalidation:** Adding an entry to `opcode_revoked` or `rule_revoked` invalidates dependent cached proofs and receipts immediately (`Spec 11 v3` §4).

## 5. Dual-Path Parity & Tracked Stage-0 Gaps
- **Conformance invariant:** Any runtime (binary `QNL\0QIR` VM or direct `Qexpr` evaluator) MUST enforce identical `Caps`, `Fuel`, linear-token single-use across `sub_region`s/`call`s, `rule_revoked`, `opcode_revoked`, checked traps (`DivByZero`, `Overflow`, `NonInvertible`, `SingularLift`), and monotonic `(τ, F_spent)`.
- **Honest Stage-0 gaps (not yet conformant in `src/`):**
  1. `runner.rs` `exec_qnl_structured` bypasses `validate_module` and card `cap=`/`fuel=`/`rule_revoked` checks.
  2. `match` dispatches in `runner.rs` do not yet debit `Fuel`.
  3. `QNL\0QIR` runtime does not yet enforce persistent `τ = (epoch, seq)` replay rejection end-to-end (covered separately in `wal.rs` / `receipt.rs` demos only).

## Why We Do It This Way
- **Unforgeable accounting over heuristic randomness:** Non-replayable `(τ, F_spent, Up_dep, prev_digest)` closes real rollback, stale-receipt, and dual-path bypass bugs instead of relying on unproved claims about aperiodic schedules.
- **Strict honest separation of model vs. silicon:** Keeps timing-attack claims falsifiable via `*.qnl.receipt` rather than mislabeling `A2`/`A3`/`A9b` as deductive axioms.
- **Explicit gap listing:** Documents exact current Stage-0 divergences so `qnlangc` tracks progress toward true `qir:v1` parity without hiding incomplete enforcement.
