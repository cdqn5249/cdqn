# Spec 07 — Target-Layer Low-Level Primitives (Below `A1–A9`)

- **File:** `spec/07_low_level_primitives.v2.md`
- **Version:** `v2`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,350` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/07_low_level_primitives.v1.md`
- **Depends On:** `spec/00_index.v2.md`, `spec/01_scope_and_epistemics.v2.md`, `spec/04_types_and_axioms.v2.md`, `spec/05_halting_and_resume.v2.md`

## 0. Layer Placement
These 6 primitives sit **one layer below `A1–A9`** as profile-gated target intrinsics for kernels, runtimes, and MCUs. Zero `Qm` math required; zero changes to `A1–A9`.

## 1. MMIO & Linear Device Token (`Mmio[addr, width, endian, access]`)
- Handle-only (never RAM refs); disjoint provenance from RAM.
- Ordered by linear device token `δ` (compiler-side CSE/reordering/DCE barrier, distinct from `τ`). On weakly ordered buses, CPU↔device ordering between RAM/DMA and doorbells requires explicit **`Fence(device)`**.
- **Legal `(op, access)` matrix:** `RO` (`read` only), `WO` (`write` only), `RW` (`read | write | rmw`), `W1C` (`read | write` mask only — **`rmw` banned** so unrelated pending bits are not cleared).
- `mmio_rmw` does **not** assume single-instruction atomicity on RISC/MCU buses; lower as guarded `read → modify → write` unless the target explicitly supports atomic device RMW.

## 2. Static Regions, DMA & Post-Lowering Stack (`Own`, `Borrow`, `DmaOwned`)
- **`DmaOwned` is strictly linear** (not droppable on abort or `F_tick` timeout). On abort/timeout, hardware DMA channel **must quiesce/reset** before cache invalidate and CPU reuse.
- Non-coherent `DmaOwned` buffers **must align and pad to target cache-line size** (or use non-cacheable MPU/MMU regions) to prevent false-sharing clobbering.
- Explicit `Layout` (`packed`, `align`, `endian`, zero implicit padding) + linker sections (`.isr_vector`, `.text`, `.rodata`, `.bss`, `.noinit`).
- Physical **`b_max`** stack budget is checked **post-lowering** (machine frames, spills, ABI red zones, nested ISR + context-switch overhead, explicit `raw_asm` `stack_bytes`, and banned/bounded indirect calls); pair with hardware `SP_Limit`/MPU guards where present.

## 3. ISRs, Atomics & Memory Barriers (`Atomic`, `Fence`, `cap: irq_off`)
- **Zero data races statically:** `qnlangc` enforces exclusivity via `Own`/`Borrow` across threads and `IrqHandler`s (no UB-based race deletion).
- `Atomic(Acquire | Release | AcqRel | SeqCst)`, `OpaqueAtomic` (governed by a **global** memory-model rule forbidding cross-location `dep ∪ rf` / `ppo ∪ rf` cycles while preserving compiler dependencies), and explicit `Fence(kind, scope)`.
- **`cap: irq_off` is core-local only** (does not exclude other cores, NMIs, or unmasked faults; multicore needs `Atomic`/`Fence`). Prior IRQ mask is saved/restored automatically on exit, `checked` trap, or `F_tick` exhaustion. No blocking inside `irq_off`.

## 4. Privileged Escape Hatch (`raw_asm` + `cap: priv`)
- `raw_asm(template, ins, outs, clobbers, effects, stack_bytes)` requires root `cap: priv` (minted by `*.qnl.profile` under `A8`).
- Must consume/produce linear tokens for mutated global domains (MMU/MPU, caches, IRQ mask, SP, CSRs) or taint the **entire enclosing execution scope**.
- Marked **`TrustedRoot(id)` / `Unproved`**. Per Spec 01 v2, a **`*.qnl.receipt` NEVER clears `TrustedRoot` taint** (it only attaches `Measured` stats alongside it).

## 5. Bounded-Tick `reactor` (Real-Time Daemon)
- Runs `WFI/sleep → IRQ/tick → handler → repeat`. Every handler must terminate within finite `F_tick` (`steps_max`, `T_max`, **`b_max`**).
- Static WCET (`Proved` on deterministic in-order cores) must include **max nested IRQ preemption and inter-arrival rate bounds**, with an explicit overload/drop policy so IRQ storms cannot starve watchdogs. Pair with `Measured`/`Grounded` receipts on cached/pipelined cores.
- On `F_tick` exhaustion: write tiny static `.noinit` `fault_slot` and trigger watchdog/reset (or configured fault handler — never resume corrupted state silently).

## 6. Explicit Overflow & `tier: mcu` Profile
- Fixed-width integer ops require explicit `wrap` (mod `2^n`), `sat` (clamped), or `checked`. **`checked` maps to `Halted(Trap(Overflow))`** (`Spec 05 v2`), writing `.noinit` `fault_slot` on bare metal; `total` dialect must prove trap absence.
- `tier: mcu` bans `ExactReal`, `Rat`, heap allocation, recursion, and `*.qnl.wal`. **`Scaled[β, z]` is restricted to fixed-width backing integers with zero Tier-3 fallback** (or banned if profile disables it).

## Why We Do It This Way
- **Receipt never clears `TrustedRoot` + state-token taint (`v2` fix):** Resolves the Spec 01 contradiction; finite tests cannot prove privileged `raw_asm` safe across untested paths or hidden global register side effects.
- **No single-insn `mmio_rmw` + `W1C` ban + `Fence(device)` (`v2` fix):** Load-store RISC/MCU buses lack atomic device RMW, `rmw` on `W1C` drops pending IRQs, and `δ` alone does not order posted bus writes.
- **Cache-line-aligned strictly linear `DmaOwned` (`v2` fix):** Prevents dirty adjacent-byte cache clobbering and live DMA writing into reclaimed memory after aborts.
- **Global `OpaqueAtomic` model, core-local `irq_off`, post-lowering `b_max`, overload-aware `reactor` (`v2` fix):** Closes OOTA, multicore mask, frame-spill, and IRQ-storm loopholes.
- **Fixed-width `Scaled` on `mcu` + `Halted(Trap(Overflow))` (`v2` fix):** Eliminates hidden unbounded `ℤ` / Tier-3 dependencies and aligns traps with Spec 05 v2.
