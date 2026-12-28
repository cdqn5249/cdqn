# Spec 11 — `qir:v1` Opcodes, Byte Widths, Revocation & Test Vectors

- **File:** `spec/11_qir_opcodes_and_widths.v3.md`
- **Version:** `v3`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,400` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/11_qir_opcodes_and_widths.v2.md`
- **Depends On:** `spec/00_index.v2.md`, `spec/02_artifacts_and_qexpr.v4.md`, `spec/03_carrier_and_numerics.v2.md`, `spec/06_compiler_kernel_receipts.v2.md`, `spec/07_low_level_primitives.v2.md`, `spec/09_qir_primitives_and_explicitness.v1.md`, `spec/19_qm_mod_pk_and_coupling.v1.md`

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

## 3. Canonical `qir:v1` Opcode Table
| Code | Mnemonic | Contract |
| :--- | :--- | :--- |
| `0x01` | `const` | Literal `Val` (no `→_dep`) |
| `0x02` | `to_rat` | Explicit cast → `Rat` |
| `0x03` | `to_exact_real` | Explicit cast → `ExactReal` |
| `0x04` | `refine` | `(%x, target_z, %f_in) → (%x', %f_out)` |
| `0x05` | `unit_i` | Empty unit `I` (`supp = ∅`, zero cost) |
| `0x06..0x08` | `add` / `sub` / `mul` | Explicit `wrap \| sat \| checked` |
| `0x09` | `div_qr` | Exact `(quot, rem)`; `0` → `DivByZero`; `MIN/-1` → `Overflow` |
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
| `0x15` | `proj` | Pure tuple slot projection (`slot < arity`) |
| `0x20` | `rewrite` | Explicit `Qbypass` (`rule_id, %old → %new`) |
| `0x21` | `apply_lemma` | Explicit `Qreuse` (`@lemma_id, args...`) |
| `0x22..0x25` | `mod_add`/`sub`/`mul`/`neg` | `Spec 19` closed `ℤ/p^kℤ` ring ops |
| `0x26` | `mod_inv` | `ℤ/p^kℤ` inverse; `gcd(a,p)≠1` → `NonInvertible(p)` |
| `0x27` | `mod_pow` | Fuel-bounded binary exp mod `p^k` |
| `0x28` | `bal` | Balanced lift `[0, M-1] → (-M/2, M/2]` |
| `0x29` | `vp_k` | Truncated valuation `min(v_p(a), k)` |
| `0x2A` | `hensel_step` | Simple-root lift `Mod[p,k] → Mod[p,k+1]` |
| `0x2B` | `crt_pair` | Coprime CRT reconstruction (`p₁ ≠ p₂`) |
| `0x30..0x33` | `bytes_slice` / `io_*` | Bounded `Bytes` & host I/O (`Spec 16 v2`, banned on MCU) |
| `0x40..0x4F` | reserved | Future additive concurrency (`spawn`/channels) |
| `0xE0..0xEF` | reserved | Replacement core opcodes (additive) |
| `0xF0..0xF5` | `mmio_*`/`dma`/`atomic`/`raw_asm` | Target primitives (`Spec 07 v2` / `Spec 17 v2`) |
| `0xF6..0xFE` | reserved | Replacement target intrinsics |

## 4. Compile/Load-Time Revocation & Replacement
- No mutable runtime vtables/indirection for core opcodes.
- Signed `*.qnl.profile` default-deny: `opcode_allowlist`, overriding `opcode_revoked` (`Err(RevokedOpcode(code))`), `rule_revoked`, and explicit compile-time `replace` (`old_op → new_op`, `min_kernel_version`; no silent remapping).

## 5. Deterministic Test Vectors
1. **19B `QIR` header (`v1`, `sha3-256`, len `0`, sig `0`):** `51 4E 4C 00 51 49 52 01 02 00 00 00 00 00 00 00 00 00 00`
2. **`div_qr`:** `(6,2)→(3,0)`; `(7,2)→(3,1)`; `(7,0)→DivByZero`; `(i64::MIN,-1)→Overflow`.
3. **`ExactReal` & `Bool3`:** `[9/10,19/10]` at `z=0` → `[0,2]`; `cmp(0,[-1,1]) → Indeterminate([-1,1])`.
4. **Source `ev:` reject:** `QNL:SRC:1` with `ev: Proved` → `Err(ForbiddenSourceEv)`.
5. **Revoked opcode:** `0xF2` with `opcode_revoked:[0xF2]` → `Err(RevokedOpcode(0xF2))`.

## Why We Do It This Way
- **Codify `0x15 proj` & `0x22–0x2B Mod[p,k]` (`v3` fix):** Eliminates unpublished opcode drift between `runner.rs` and `Spec 11`, while keeping `0x30–0x33` Host I/O and deferred `0x40–0x4F` disjoint.
- **Explicit `div_qr` `MIN/-1` trap (`v3` fix):** Aligns binary spec with `M17` checked division semantics.
- **Retains `v2` guarantees:** Pinned `alg_id`, compile/load-time default-deny revocation, zero silent remapping, and frozen test vectors.
