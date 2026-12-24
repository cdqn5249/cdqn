# Spec 07 — Target-Layer Low-Level Primitives (Below `A1–A9`)

- **File:** `spec/07_low_level_primitives.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,200` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v1.md`, `spec/01_scope_and_epistemics.v1.md`, `spec/04_types_and_axioms.v1.md`, `spec/05_halting_and_resume.v1.md`

## 0. Layer Placement
These 6 primitives sit **one layer below `A1–A9`** as profile-gated target intrinsics for kernels, bare-metal runtimes, and IoT/MCU firmware. They require **no `Qm` math** and make **zero changes to `A1–A9`**.

## 1. MMIO & Linear Device Token (`Mmio[addr, width, endian, access]`)
- Handle-only (never coerce to dereferenceable RAM references); disjoint provenance space from RAM.
- Emit fixed-width single-instruction ops (`mmio_read`, `mmio_write`, `mmio_rmw`) tagged `RO | WO | RW | W1C`.
- Ordered by a **linear device token `δ`** (distinct from network `τ`), blocking CSE, reordering, and dead-store elimination.

## 2. Static Regions, DMA & Stack Layout (`Own`, `Borrow`, `DmaOwned`, `[section, align]`)
- Affine/linear region tags inside `Caps`: transferring a buffer to `DmaOwned` revokes CPU R/W access until completion returns ownership, binding cache clean/invalidate to ownership transfer.
- Explicit `Layout` (`packed`, `align`, `endian`, zero implicit padding) and linker sections (`.isr_vector`, `.text`, `.rodata`, `.bss`, `.noinit`).
- Static stack budget checked in `Fuel` (`b_max`) = **worst-case call graph + context-switch overhead + max nested ISR stack**; prefer hardware guards (`SP_Limit` / MPU) where available.

## 3. ISRs, Atomics & Memory Barriers (`Atomic`, `Fence`, `cap: irq_off`)
- **Forbid racy non-atomic reads/writes unconditionally** (no UB-based race deletion).
- Expose `Atomic(Acquire | Release | AcqRel | SeqCst)`, single-location `OpaqueAtomic` (dependency-preserving, forbids speculative OOTA synthesis), and explicit `Fence(kind, scope)` across CPU/device/core domains.
- IRQ binding uses explicit `IrqHandler` capabilities. `cap: irq_off` is non-reentrant and forbids sleeping/blocking inside critical sections.

## 4. Privileged Escape Hatch (`raw_asm` + `cap: priv`)
- `raw_asm(template, ins, outs, clobbers, effects)` requires root capability `cap: priv` (minted only by `*.qnl.profile` under `A8`).
- Disables optimizer reordering across the node and taints its evidence tag (and `Down_dep` consumers) as **`TrustedRoot` / `Unproved`** unless bound to a target-model proof or `*.qnl.receipt`.

## 5. Bounded-Tick `reactor` (Real-Time Daemon)
- Top-level `reactor(watchdog, fault_slot)` runs `WFI/sleep → IRQ/tick → handler → repeat`.
- Every handler **must** still terminate within finite `F_tick` (`steps_max`, `T_max`, `stack_b_max`).
- Pair static WCET (`Proved` on deterministic in-order MCUs) with pinned receipts (`Measured`/`Grounded`) on cached/pipelined cores.
- Reserve a tiny static `.noinit` fault slot before triggering hardware watchdog reset.

## 6. Explicit Overflow & `mcu` Profile (`wrap | sat | checked`, `tier: mcu`)
- Every fixed-width integer op in `qir` **requires** `wrap` (exact mod `2^n`), `sat` (clamped), or `checked` (traps/halts, or elides check when `Proved` safe in `contract`/`total`).
- Setting `tier: mcu` in `*.qnl.profile` rejects `ExactReal`, `Rat`, heap allocation, recursion, and `*.qnl.wal` at compile time inside `qnlangc`.

## Why We Do It This Way
- **Below `A1–A9` (seL4 minimality):** Keeps the core axiom set small and unpolluted by chip-specific hardware details.
- **Handle-only MMIO + `δ`:** Compilers assume RAM references are dereferenceable and speculatively preload them (breaking FIFOs); `volatile` alone gives no atomicity or trapped-MMIO safety.
- **Exclusive `DmaOwned` + hardware stack guards:** DMA bypasses CPU caches/MMUs; software stack watermarks miss sudden jumps and fail after adjacent RAM is already corrupted.
- **Ban racy UB + unconstrained `Relaxed`:** Avoids C11 out-of-thin-air paradoxes and optimizer deletion of synchronization checks (e.g., seqlocks).
- **Tainted `raw_asm`:** Prevents inline assembly from silently invalidating proof assumptions across "safe" wrappers.
- **Per-tick `reactor` + `.noinit` fault slot:** Reconciles infinite bare-metal daemons with finite halting and avoids running heavy logging on a corrupted stack.
- **Explicit overflow + `tier: mcu`:** Eliminates signed-overflow UB and accidental pulling of heap, arbitrary-precision math, or WAL into kilobyte-scale firmware.
