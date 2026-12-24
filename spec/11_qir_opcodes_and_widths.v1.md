# Spec 11 — Concrete `qir:v1` Opcodes, Fixed Byte Widths & Test Vectors

- **File:** `spec/11_qir_opcodes_and_widths.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,250` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v2.md`, `spec/02_artifacts_and_qexpr.v3.md`, `spec/03_carrier_and_numerics.v2.md`, `spec/06_compiler_kernel_receipts.v2.md`, `spec/07_low_level_primitives.v2.md`, `spec/09_qir_primitives_and_explicitness.v1.md`

## 1. Fixed Binary Header Layout (19-Byte Prefix, Little-Endian)
Matches `spec/02_artifacts_and_qexpr.v3.md` byte-for-byte:

| Offset | Width | Field | Value / Constraint |
| :--- | :--- | :--- | :--- |
| `0..7` | `7 B` | `magic` | `QNL\0WAL` \| `QNL\0QIR` \| `QNL\0WTC` |
| `7` | `1 B` | `version_u8` | `0x01` (reject unknown versions) |
| `8` | `1 B` | `alg_id_u8` | Must appear in active allowlist (§2) |
| `9..17` | `8 B` | `payload_len_u64` | Unsigned LE byte count of payload |
| `17..19` | `2 B` | `sig_len_u16` | Unsigned LE byte count (`0` allowed only on local unsigned cache) |
| `19..` | `sig_len` | `sig` | Signature/MAC bytes, followed by `payload[payload_len]` |

- **Algorithm-tagged digest encoding:** `alg_id_u8 (1 B) | digest_len_u16_le (2 B) | digest[digest_len]`.
- **Node identity (`id_a`) encoding:** Length-prefixed `len_u8 (1 B) | pk_bytes[len]` (preserves key-size agility; `32 B` for Ed25519).

## 2. `alg_id` Registry (`u8`, Pinned Output Lengths)

| ID | Algorithm | Fixed Output | Notes |
| :--- | :--- | :--- | :--- |
| `0x00`, `0xFF` | reserved / invalid | — | Always reject |
| `0x01` | `sha256` | `32 B` | Legacy/compat only; removable via profile allowlist |
| `0x02` | `sha3-256` | `32 B` | Recommended default digest |
| `0x03` | `blake3-256` | `32 B` | Fast software digest |
| `0x04` | `shake256-256` | `32 B` | Pinned XOF length |
| `0x05` | `shake256-512` | `64 B` | Pinned XOF length |
| `0x10` | `ed25519` | `sig 64 B / pk 32 B` | Baseline signature |
| `0x11..0x1F` | reserved | — | Future PQC / hybrid suites |

## 3. Minimal `qir:v1` Opcode Table

| Code | Mnemonic | Role & Explicit Requirements |
| :--- | :--- | :--- |
| `0x01` | `const` | Literal `Val` (emits no `→_dep` edge) |
| `0x02` | `to_rat` | Explicit conversion → `Rat` |
| `0x03` | `to_exact_real` | Explicit conversion → `ExactReal` |
| `0x04` | `refine` | `(%x, target_z, %f_in) → (%x', %f_out)` (fuel-billed zoom) |
| `0x05` | `unit_i` | Empty unit `I` (`supp = ∅`, zero cost) |
| `0x06` | `add` | Explicit mode: `wrap \| sat \| checked` |
| `0x07` | `sub` | Explicit mode: `wrap \| sat \| checked` |
| `0x08` | `mul` | Explicit mode: `wrap \| sat \| checked` |
| `0x09` | `div_qr` | Exact `(quot, rem)`; `0` → `Halted(Trap(DivByZero))` |
| `0x0A` | `cmp` | Returns `Bool` (exact discrete) or `Bool3` (`ExactReal`) |
| `0x0B` | `variant` | Construct tagged `⊕` sum |
| `0x0C` | `match` | Exhaustive explicit arms (incl. `Indeterminate`) |
| `0x0D` | `fn` | Opaque decl boundary (`fuel` + `Up_dep` hash) |
| `0x0E` | `call` | Invoke `@fn` with explicit tokens/fuel |
| `0x0F` | `loop` | 1 static vertex `loop(N, idx, state) { ... }` |
| `0x10` | `ret` | Explicit return tuple |
| `0x11` | `tensor_mk` | Bounded `Tensor[T, shape]` (`≤ b_max`) |
| `0x12` | `tensor_idx` | Checked index / slice |
| `0x13` | `tensor_contract` | Explicit axis contraction / fold |
| `0x14` | `share` | `Δ_A(X)` across explicit site set `A` (`A4` floor) |
| `0x20` | `rewrite` | Explicit `Qbypass` witness (`rule_id, %old → %new`) |
| `0x21` | `apply_lemma` | Explicit `Qreuse` witness (`@lemma_id, args...`) |
| `0xF0` | `mmio_read` | Profile-gated (`δ` token, `RO \| RW \| W1C`) |
| `0xF1` | `mmio_write` | Profile-gated (`δ` token, `WO \| RW \| W1C`) |
| `0xF2` | `mmio_rmw` | Profile-gated (`δ` token, `RW` only; banned on `W1C`) |
| `0xF3` | `dma_xfer` | Profile-gated (strictly linear `DmaOwned`, cache-line aligned) |
| `0xF4` | `atomic_fence` | Profile-gated (`Acquire..SeqCst \| OpaqueAtomic`, `Fence(scope)`) |
| `0xF5` | `raw_asm` | Profile-gated (`cap: priv`, `stack_bytes`, taints `TrustedRoot`) |

## 4. Deterministic Test Vectors (Stage-0 Acceptance)
1. **Binary `QIR` 19-byte header (`version=1`, `alg=sha3-256`, `payload_len=0`, `sig_len=0`):**
   `51 4E 4C 00 51 49 52 01 02 00 00 00 00 00 00 00 00 00 00`
2. **`div_qr` & `Int` check:** `div_qr(6, 2) = (3, 0)` (`Int`); `div_qr(7, 2) = (3, 1)` (non-`Int`); `div_qr(7, 0) = Halted(Trap(DivByZero))`.
3. **`ExactReal` width-2 & `Bool3`:** `[9/10, 19/10]` at `z=0` brackets into `[k_lo=0, k_hi=2]` (width `2 ≤ 2`, valid); `cmp(0, [-1, 1]) = Bool3::Indeterminate([-1, 1])`.
4. **Source `ev:` rejection:** `QNL:SRC:1\n%0 = const(1) [val: Int[32], supp: {s0}, cap: none, fuel: (steps: 1), ev: Proved]` → reject with `Err(ForbiddenSourceEv)`.

## Why We Do It This Way
- **Pinned `alg_id` table + `sha3-256` default:** Keeps hash/XOF lengths unambiguous and makes rotation away from legacy hashes zero-rewrite.
- **28 compact opcodes (`0x01–0x14`, `0x20–0x21`, `0xF0–0xF5`):** Small enough for a minimal Stage-0 bootstrap while covering systems, MCUs, tensors, exact numerics, and explicit `Qbypass`/`Qreuse` traces.
- **Length-prefixed `id_a` & digests:** Prevents concatenation ambiguity and preserves key-size agility across future signature schemes.
- **Frozen byte/hex test vectors:** Lets any future Stage-0 (Rust, C99, or self-hosted `Qexpr`) prove wire/parser conformance identically on day one.
