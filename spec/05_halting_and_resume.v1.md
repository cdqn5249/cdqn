# Spec 05 — Halting, Gödel Boundary & Durable Resume (`*.qnl.wal`)

- **File:** `spec/05_halting_and_resume.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,050` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v1.md`, `spec/02_artifacts_and_qexpr.v1.md`, `spec/03_carrier_and_numerics.v1.md`, `spec/04_types_and_axioms.v1.md`

## 1. Failure & Halt Matrix

| Event | Trigger | Outcome |
| :--- | :--- | :--- |
| **Compile-time budget fail** | Static bound exceeds declared `F`. | Nothing runs; `qnlangc` rejects with 1-hop diagnostic to the `Qexpr` line. |
| **Runtime fuel exhaustion** | Any counter in `F` reaches `0` (or `z == z_max`). | Deterministic halt: `Halted(Exhausted(r), ckpt_id, F_spent, state)` or `Indeterminate([k_lo, k_hi] · β^(-z_max))`. |
| **Power burst / host crash** | Volatile RAM lost; no cleanup handler runs. | Recover from last integrity-verified durable record in `*.qnl.wal`; discard uncommitted work. |

## 2. Halting Guarantee & Gödel Incompleteness Split
- **Object runtime (total & decidable):** Every computation carries finite fuel `F = (steps_max, W_max, T_max, b_max, z_max) ∈ ℕ⁵`. Each step (including every iteration of `loop(N, body)`) strictly decrements `≥ 1` fuel unit. No negative costs, no unbounded recursion, no unbounded retries. *(Reactive firmware/kernels keep per-tick halting via `reactor` in `07_low_level_primitives.v1.md`.)*
- **Proof layer (sound & Gödel-incomplete):** Unbounded symbolic claims (`∀n ∈ ℕ. W(P(n)) ≤ g(n)`, `∀n. r(n) == 0`, real equivalences) operate over Peano-strength arithmetic (`ℕ, +, ×`). By Gödel's First Incompleteness Theorem, the deterministic proof kernel is consistent (relative to its base logic) and **incomplete**: true statements exist that it cannot prove.

## 3. Temporal-Style Durable Resume (`*.qnl.wal`)
Checkpoints persist **only at explicit `[durable]` seams** (`Anchor` roots, loop strides, external I/O boundaries) — never on every instruction. WAL write cost is billed directly to `W`. (`*.qnl.profile` may disable WAL on diskless/MCU targets.)

- **Format:** Magic header `QNL\0WAL`, append-only WAL + double-buffered Copy-on-Write (CoW) root pointer + CRC/cryptographic hash per record.
- **Record schema:**
  `(wf_id, qir_hash, profile_digest, %completed, result_hash_or_val, F_spent, parent_ckpt_hash, crc_or_sig)`

### Recovery Sequence on Restart
1. Walk backward from the latest valid CoW root; drop torn writes or bit-flipped entries failing CRC/hash checks and fall back to the prior valid record.
2. Verify `profile_digest`; if calibration changed across reboot, invalidate only checkpoints inside affected `Down_dep` cones and retain unaffected records.
3. Replay deterministically: return recorded results for completed `%id` nodes and resume execution at the first uncommitted node.

## 4. Five Consistency Rules for Durable Resume
1. **Cumulative fuel cap:** Track lifetime `F_spent` durably against hard outer ceiling `F_total`. Resume may only spend `F_total - F_spent`. Raising `F_total` requires an explicit signed grant capability (caller or `*.qnl.profile`).
2. **Fresh `τ` after reboot (`A6`):** Reboot advances `epoch`. Resumed operations emit new `τ = (epoch+1, seq')` chained via `parent_ckpt_hash`; completed nodes are served from cache and never re-signed under pre-crash `τ`.
3. **Idempotency key for external I/O:** If power fails after an external effect (packet send, DB write, actuator) and before committing `*.qnl.wal`, replay can retry it. Attach a stable key `(wf_id, %id, loop_idx)` (separate from fresh wire `τ`) so receivers deduplicate retries.
4. **No secret leakage:** Never persist assembled secrets or raw threshold shares in `*.qnl.wal`; store sealed/encrypted state or re-derive via `k` peers on recovery.
5. **No hidden fuel reset on crash:** Crash recovery must never discard already-logged `F_spent` for a committed step.

## Why We Do It This Way
- **Split runtime halting from proof completeness:** Single fueled runs are finite-state and decidable; universal math claims remain Gödel-incomplete. Trying to force both into one property causes contradictions.
- **Cumulative `F_spent ≤ F_total`:** Automatically refilling fuel on every resume silently re-creates the Halting Problem (infinite execution loop).
- **Fresh `τ` + separate idempotency key:** Preserves strict `A6` replay rejection on the network while safely handling the unavoidable at-least-once window across crashes.
- **Append-only WAL + CoW root + CRC:** Electric bursts and brownouts cause torn writes and bit flips; verifying backward to the last clean root avoids corrupted recovery state.
- **Explicit `[durable]` seams:** Checkpointing every register/ALU op destroys performance and exhausts `W_max`; durable seams restrict disk writes to workflow/anchor boundaries.
- **No plaintext secrets in WAL:** Preserves threshold no-assembly security across host restarts and disk imaging.
