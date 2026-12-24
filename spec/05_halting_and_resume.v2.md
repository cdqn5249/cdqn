# Spec 05 — Halting, Gödel Boundary & Durable Resume (`*.qnl.wal`)

- **File:** `spec/05_halting_and_resume.v2.md`
- **Version:** `v2`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,300` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/05_halting_and_resume.v1.md`
- **Depends On:** `spec/00_index.v2.md`, `spec/02_artifacts_and_qexpr.v2.md`, `spec/03_carrier_and_numerics.v2.md`, `spec/04_types_and_axioms.v2.md`

## 1. Failure & Halt Matrix

| Event | Trigger | Outcome |
| :--- | :--- | :--- |
| **Compile-time reject** | Static bound exceeds `F` or invalid `[durable]` secret. | Nothing runs; `qnlangc` rejects with 1-hop diagnostic. |
| **Runtime fuel exhaustion** | Any consumable budget hits `0` (or `z == z_max` unguarded). | `Halted(Exhausted(r), ckpt_id, F_spent, state)` (or `Indeterminate`). |
| **Explicit arithmetic trap** | `DivByZero`, `Scaled` overflow, `checked` op trap, unguarded `Bool3`. | `Halted(Trap(kind), ckpt_id, F_spent, state)`. |
| **Power burst / crash** | Volatile RAM lost; no cleanup runs. | Recover from latest valid CoW root in `*.qnl.wal`. |

## 2. Halting Fuel Split & Gödel Boundary
- **Runtime (total & decidable):** Split `F` cleanly into:
  - **Consumable budgets:** `(steps_max, W_max, T_max, recovery_max)` — strictly decremented (`≥ 1` per step / recovery attempt); obey cumulative `F_spent ≤ F_total`. Reserve `W_reserve` headroom so terminal `Halted` records can always commit.
  - **High-water ceilings:** `(b_max, z_max)` — per-run / per-value caps, **never subtracted across reboots**.
- **Proof layer (Gödel-incomplete):** Unbounded claims over Peano-strength arithmetic (`ℕ, +, ×`) run in the deterministic kernel. **Assuming consistency of its base logic**, by Gödel's First Incompleteness Theorem the kernel is **incomplete**: true statements exist that it cannot prove.

## 3. Durable Checkpoint / Resume (`*.qnl.wal`, Optional on MCU)
Persist **only at `[durable]` seams** (`Anchor` roots, loop strides, external I/O); WAL write cost is billed to `W`.
- **Format:** Magic `QNL\0WAL`, append-only WAL + double-buffered CoW root slots (`gen_u64` + integrity tag). **Flush WAL record (`fsync`/barrier) before swapping the inactive CoW root slot.**
- **Authentication:** Use **MAC/signature (`alg_id ∥ tag`)** whenever `F_total` is a security boundary (CRC alone catches flips, not rollback/tampering).
- **Non-volatile `epoch`:** Increment and durably sync a monotonic `epoch` counter **before** emitting any `τ` on boot.
- **Record schema:**
  `(wf_id, epoch, qir_hash, anchor_digests, %completed, loop_path, loop_state, result_val_or_sealed, F_spent, F_total, grant_ref, parent_ckpt_hashes, alg_id, mac_or_sig)`
  - Persist `result_val` (or sealed state) whenever uncommitted downstream nodes consume `%completed` (hashes alone cannot replay).

### Recovery Sequence
1. Pick the valid CoW root with highest `gen`; drop torn/invalid tail records failing integrity checks.
2. **Durably debit `recovery_max`** (and log epoch-advance) **before** executing any uncommitted work — prevents infinite crash-restart loops.
3. Diff per-anchor `anchor_digests` against current `*.qnl.profile`; invalidate only affected DAG nodes (via `parent_ckpt_hashes` and `Down_dep`) while preserving monotonic `F_spent` from the latest committed record.
4. Replay saved results for valid completed nodes and resume at the first uncommitted node.

## 4. Consistency Rules
1. **Cumulative fuel cap:** Resume spends only `F_total - F_spent`. Raising `F_total` requires a signed `grant_ref` persisted in the WAL.
2. **Fresh `τ` (`A6`):** Post-reboot operations emit `τ = (epoch+1, seq')` using the persisted monotonic `epoch`; completed nodes never re-sign under old `τ`.
3. **Scoped idempotency key:** Key external I/O by full nested loop/call path `(wf_id, %id, [idx_1, …, idx_d], anchor_ver)`. Carry encrypted/PRF-blinded on public wires (never leak plaintext `%id` or loop indices). Auto-retry applies **only to stateful deduplicating receivers/controllers** — stateless physical actuators require explicit ACK/manual gate.
4. **Static secret hygiene:** `qnlangc` statically rejects `[durable]` on nodes holding unsealed secret material or raw threshold shares (no plaintext secrets in `*.qnl.wal`).

## Why We Do It This Way
- **Split consumable vs. ceiling fuel (`v2` fix):** Subtracting `b_max`/`z_max` across reboots falsely shrinks memory/precision after crashes; debiting `recovery_max` up front blocks infinite uncommitted crash-restart loops.
- **Persist `epoch`, `loop_path`, `result_val`, `F_total`, and `anchor_digests` (`v2` fix):** Eliminates `v1` replay gaps (pre-commit `τ` reuse, scalar `loop_idx` collisions, hash-only replay failure, and unidentifiable profile changes).
- **MAC/sig + flush ordering + static secret taint (`v2` fix):** Bare CRC cannot defend `F_total` against rollback, CoW swaps without write barriers corrupt roots, and runtime prose alone does not keep secrets out of WAL.
- **Gödel premise fix (`v2` fix):** Consistency is a *premise* of Gödel's First Incompleteness Theorem, not a conclusion derived from it.
