# Spec 11 — `qir:v1` Opcodes, Byte Widths, Revocation & Test Vectors

- **File:** `spec/11_qir_opcodes_and_widths.v2.md`
- **Version:** `v2`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,350` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/11_qir_opcodes_and_widths.v1.md`
- **Depends On:** `spec/00_index.v2.md`, `spec/02_artifacts_and_qexpr.v3.md`, `spec/03_carrier_and_numerics.v2.md`, `spec/06_compiler_kernel_receipts.v2.md`, `spec/07_low_level_primitives.v2.md`, `spec/09_qir_primitives_and_explicitness.v1.md`

## 1. Fixed Binary Header (19-Byte Prefix, Little-Endian)
| Offset | Width | Field | Value / Rule |
| :--- | :--- | :--- | :--- |
| `0..7` | `7 B` | `magic` | `QNL\0WAL` \| `QNL\0QIR` \| `QNL\0WTC` |
| `7` | `1 B` | `version_u8` | `0x01` (reject unknown versions) |
| `8` | `1 B` | `alg_id_u8` | Must be in signed allowlist (§2) |
| `9..17` | `8 B` | `payload_len_u64` | LE byte count of payload |
| `17..19` | `2 B` | `sig_len_u16` | `0` allowed only on local unsigned cache |
| `19..` | `sig_len` | `sig` | Signature/MAC, then `payload[payload_len]` |

- **Digest:** `alg_id_u8 (1 B) | digest_len_u16_le (2 B) | digest[digest_len]`.
- **Node ID (`id_a`):** `len_u8 (1 B) | pk_bytes[len]` (`32 B` for Ed25519).

## 2. `alg_id` Registry (`u8`, Pinned Lengths)
| ID | Algorithm | Output | Notes |
| :--- | :--- | :--- | :--- |
| `0x00`, `0xFF` | invalid | — | Always reject |
| `0x01` | `sha256` | `32 B` | Legacy; removable via allowlist |
| `0x02` | `sha3-256` | `32 B` | Default digest |
| `0x03` | `blake3-256` | `32 B` | Fast software digest |
| `0x04` | `shake256-256` | `32 B` | Pinned XOF length |
| `0x05` | `shake256-512` | `64 B` | Pinned XOF length |
| `0x10` | `ed25519` | `sig 64B / pk 32B` | Baseline signature |
| `0x11..0x1F` | reserved | — | Future PQC/hybrid suites |

## 3. Minimal `qir:v1` Opcode Table
| Code | Mnemonic | Contract |
| :--- | :--- | :--- |
| `0x01` | `const` | Literal `Val` (no `→_dep`) |
| `0x02` | `to_rat` | Explicit cast → `Rat` |
| `0x03` | `to_exact_real` | Explicit cast → `ExactReal` |
| `0x04` | `refine` | `(%x, target_z, %f_in) → (%x', %f_out)` |
| `0x05` | `unit_i` | Empty unit `I` (`supp = ∅`, zero cost) |
| `0x06` | `add` | Explicit `wrap \| sat \| checked` |
| `0x07` | `sub` | Explicit `wrap \| sat \| checked` |
| `0x08` | `mul` | Explicit `wrap \| sat \| checked` |
| `0x09` | `div_qr` | Exact `(quot, rem)`; `0` → `Halted(Trap(DivByZero))` |
| `0x0A` | `cmp` | `Bool` (discrete) or `Bool3` (`ExactReal`) |
| `0x0B` | `variant` | Construct tagged `⊕` sum |
| `0x0C` | `match` | Exhaustive explicit arms (incl. `Indeterminate`) |
| `0x0D` | `fn` | Opaque decl (`fuel` + `Up_dep` hash) |
| `0x0E` | `call` | Invoke `@fn` with explicit tokens/fuel |
| `0x0F` | `loop` | 1 static vertex `loop(N, idx, state)` |
| `0x10` | `ret` | Explicit return tuple |
| `0x11` | `tensor_mk` | Bounded `Tensor[T, shape]` (`≤ b_max`) |
| `0x12` | `tensor_idx` | Checked index / slice |
| `0x13` | `tensor_contract` | Explicit axis contraction / fold |
| `0x14` | `share` | `Δ_A(X)` across site set `A` (`A4` floor) |
| `0x20` | `rewrite` | Explicit `Qbypass` (`rule_id, %old → %new`) |
| `0x21` | `apply_lemma` | Explicit `Qreuse` (`@lemma_id, args...`) |
| `0xE0..0xEF` | reserved | Replacement core opcodes (additive) |
| `0xF0` | `mmio_read` | `δ` token, `RO \| RW \| W1C` |
| `0xF1` | `mmio_write` | `δ` token, `WO \| RW \| W1C` |
| `0xF2` | `mmio_rmw` | `δ` token, `RW` only (banned on `W1C`) |
| `0xF3` | `dma_xfer` | Strictly linear `DmaOwned`, line-aligned |
| `0xF4` | `atomic_fence` | `Acquire..SeqCst \| OpaqueAtomic`, `Fence` |
| `0xF5` | `raw_asm` | `cap: priv`, `stack_bytes`, `TrustedRoot` |
| `0xF6..0xFE` | reserved | Replacement target intrinsics |

## 4. Explicit Compile/Load-Time Revocation & Replacement (No Runtime Dispatch)
- **No mutable runtime vtables/indirection** for core opcodes (preserves `tier: mcu` speed, static `b_max`/WCET, and avoids table-hijack surfaces).
- **Default-deny policy in signed `*.qnl.profile`:**
  - `opcode_allowlist`: explicit set of permitted opcodes (unlisted opcodes reject).
  - `opcode_revoked`: explicit denylist overriding allowlist; `qnlangc` and the `QNL\0QIR` loader reject immediately with `Err(RevokedOpcode(code))`.
  - `rule_revoked`: explicit list of disabled `Qbypass` `rule_id`s (invalidates dependent cached proofs).
  - `replace`: explicit compile-time mapping `old_op → new_op` (e.g., `0xF2 → 0xF6`) paired with `min_kernel_version`; **never auto-remap silently at load time** — require explicit recompile and fresh proof witnesses.

## 5. Deterministic Test Vectors
1. **Binary `QIR` 19-byte header (`v1`, `sha3-256`, len `0`, sig `0`):** `51 4E 4C 00 51 49 52 01 02 00 00 00 00 00 00 00 00 00 00`
2. **`div_qr`:** `(6,2) → (3,0)` (`Int`); `(7,2) → (3,1)` (non-`Int`); `(7,0) → Halted(Trap(DivByZero))`.
3. **`ExactReal` & `Bool3`:** `[9/10,19/10]` at `z=0` → `[0,2]` (width `2 ≤ 2`); `cmp(0,[-1,1]) → Indeterminate([-1,1])`.
4. **Source `ev:` reject:** `QNL:SRC:1` node with `ev: Proved` → `Err(ForbiddenSourceEv)`.
5. **Revoked opcode:** `QNL\0QIR` containing `0xF2` with `opcode_revoked: [0xF2]` → `Err(RevokedOpcode(0xF2))`.

## Why We Do It This Way
- **Compile/load-time revocation over runtime dispatch (`v2` fix):** Gives clean zero-day kill-switch and additive opcode replacement without adding mutable function-pointer hijack targets or WCET unpredictability.
- **Explicit default-deny allowlist + no silent remapping (`v2` fix):** Matches Spec 09 zero implicity; old binaries cannot silently run under new opcode semantics without explicit recompilation and witness renewal.
- **Retains all `v1` decisions:** Pinned `alg_id` table (`sha3-256` default), length-prefixed `id_a`/digests, 28 compact core opcodes, and frozen hex/vector acceptance tests.
