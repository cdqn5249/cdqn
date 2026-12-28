# Spec 17 — Exact `qir:v1` Opcode Type, Token & Trap Signatures

- **File:** `spec/17_opcode_type_signatures.v2.md`
- **Version:** `v2`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,450` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/17_opcode_type_signatures.v1.md`
- **Depends On:** `spec/00_index.v2.md`, `spec/04_types_and_axioms.v3.md`, `spec/07_low_level_primitives.v2.md`, `spec/11_qir_opcodes_and_widths.v3.md`, `spec/16_qir_binary_and_host_io.v2.md`, `spec/19_qm_mod_pk_and_coupling.v1.md`

## 1. Global Typing, Linearity & Non-Replay Parity
- **Move-by-value linearity (no `'a` lifetimes):** `Own<T>`, `DmaOwned<T>`, `DevTok` (`δ`), `IoTok` (`ι`), `RelayTok` (`τ`), and `Fuel` are linear — moved or explicitly returned; borrowed refs in structs/tuples are forbidden.
- **Mode byte (`mode_u8`):** `0x00=none`, `0x01=wrap`, `0x02=sat`, `0x03=checked`, `0x04..0x06=cmp(eq|lt|gt)`, `0x10..0x13=mmio(RO|WO|RW|W1C)`.
- **Dual-path parity (`v2`):** Any conformant runner (binary `QNL\0QIR` VM or direct `Qexpr` evaluator) MUST enforce identical `Caps`, `Fuel`, `rule_revoked`, linear-token, and monotonic `τ` semantics so no alternate execution path creates replayable semantics gaps.

## 2. Core & Numeric Opcodes (`0x01–0x15`, `0x20–0x21`)
| Code | Op | Signature `(Inputs) -> Outputs` | Cap / Fuel / Trap Rule |
| :--- | :--- | :--- | :--- |
| `0x01` | `const` | `(const_pool_idx) -> T` (`T ∈ {Bit,UInt,Int,Scaled,Rat,ExactReal,Bool,Bytes}`) | `none`; `ExactReal` requires `0 ≤ z ≤ z_max` |
| `0x02` | `to_rat` | `(T) -> Rat` (`T ∈ {UInt,Int,Scaled}`) | `none`; `b ≤ b_max` |
| `0x03` | `to_exact_real` | `(T, z: UInt<32>) -> ExactReal` (`T ∈ {Int,Scaled,Rat}`) | `none`; `0 ≤ z ≤ z_max` |
| `0x04` | `refine` | `(ExactReal, target_z: UInt<32>, Fuel) -> (ExactReal, Fuel)` | Debits `Fuel`; `0 ≤ target_z ≤ z_max` |
| `0x05` | `unit_i` | `() -> UnitI` | `none`; zero cost |
| `0x06..0x08` | `add`/`sub`/`mul` | `(T, T) -> T` (`sub` also debits `Fuel`) | Explicit `wrap\|sat\|checked`; `Overflow`/`Exhausted` |
| `0x09` | `div_qr` | `(T, T) -> (T, T)` (`T ∈ {UInt,Int}`) | `den==0→DivByZero`; signed `MIN/-1→Overflow` |
| `0x0A` | `cmp` | `(T, T) -> Bool` (`ExactReal→Bool3`) | Requires `eq\|lt\|gt` in `mode_u8` |
| `0x0B` | `variant` | `(tag_u16, Payload) -> Variant<...>` | `none`; tag must exist in `Variant` |
| `0x0C` | `match` | `(Variant\|Bool3, sub_region) -> RetTuple` | Exhaustive (incl. `Indeterminate` on `Bool3`) |
| `0x0D` | `fn` | Decl `(Params) -> RetTuple` | Declares `site`, `cap`, `fuel`, `Up_dep` |
| `0x0E` | `call` | `(@fn, Args..., Fuel) -> (Ret..., Fuel)` | Caller `Caps` covers callee `Caps` (`A8`) |
| `0x0F` | `loop` | `(N: u64, State..., sub_region) -> OutState...` | Static 1 vertex; body must decrement `Fuel` |
| `0x10` | `ret` | `(Values...) -> RetTuple` | Matches enclosing `fn`/`loop`/`match` ret type |
| `0x11` | `tensor_mk` | `(Elems...) -> Tensor<T, shape>` | `sizeof ≤ b_max` |
| `0x12` | `tensor_idx` | `(Tensor<T, shape>, idx...) -> T` | Bounds check → `Trap(Overflow)` |
| `0x13` | `tensor_contract` | `(Tensor, Tensor, axes) -> Tensor` | Shape compatibility + `b_max` check |
| `0x14` | `share` | `(T, site_set) -> T` (`supp` → `site_set`) | `cap: share`; `A4` floor checked |
| `0x15` | `proj` | `(Tuple<T₀..T_{n-1}>, slot: UInt<32>) -> T_slot` | `none`; static `slot < n` |
| `0x20` | `rewrite` | `(rule_id, %old, %new) -> T` (`type(%old)==type(%new)`) | Exact precondition + not in `rule_revoked` |
| `0x21` | `apply_lemma` | `(@lemma_id, Args...) -> Witness` | Pure `Qreuse` (`Up_dep` key match) |

## 3. `Mod[p,k]` (`0x22–0x2B`, `Spec 19 v1`), Host I/O (`0x30–0x33`) & Target (`0xF0–0xF5`)
All `Mod[p,k]` ops reject cross-ring operands (`p₁≠p₂` or `k₁≠k₂`) with zero implicit casts; `p` must be prime, `k ≥ 1`.

| Code | Op | Signature `(Inputs) -> Outputs` | Cap / Fuel / Trap Rule |
| :--- | :--- | :--- | :--- |
| `0x22..0x24` | `mod_add`/`sub`/`mul` | `(p, k, a, b) -> Mod<p,k>` | `none`; closed mod `p^k` |
| `0x25` | `mod_neg` | `(p, k, a) -> Mod<p,k>` | `none`; `(-a) mod p^k` |
| `0x26` | `mod_inv` | `(p, k, a) -> Mod<p,k>` | `gcd(a,p)≠1` → `NonInvertible(p)` |
| `0x27` | `mod_pow` | `(p, k, a, exp: UInt<64>, Fuel) -> (Mod<p,k>, Fuel)` | Debits 1 fuel/bit; `Exhausted` |
| `0x28` | `bal` | `(p, k, a) -> Int` | Exact iff `2\|n\| < p^k` (`OutOfRange`/`Overflow`) |
| `0x29` | `vp_k` | `(p, k, a) -> UInt<32>` | `min(v_p(a), k)` (`0 → k`) |
| `0x2A` | `hensel_step` | `(p, k, r, f_r, df_r) -> Mod<p,k+1>` | `NotARoot` / `SingularLift(p)` |
| `0x2B` | `crt_pair` | `(p1, k1, r1, p2, k2, r2) -> (Int, Int)` | `NotCoprime` if `p1 == p2` |
| `0x30` | `bytes_slice` | `(Bytes<N>, off, len) -> Bytes<M>` | `none`; `off+len ≤ len` (`Overflow`) |
| `0x31..0x33` | `io_read`/`write`/`print` | `(Bytes..., IoTok) -> (Res..., IoTok)` | `fs_ro`/`fs_rw`/`stdio`; banned on `tier: mcu` |
| `0xF0..0xF2` | `mmio_read`/`write`/`rmw` | `(Mmio<W>, ..., DevTok) -> (..., DevTok)` | `cap: mmio`; `rmw` bans `W1C` |
| `0xF3..0xF5` | `dma_xfer`/`atomic_fence`/`raw_asm` | See `Spec 07 v2` | `dma`/`atomic`/`priv` (`TrustedRoot`) |

## Why We Do It This Way
- **Codify `0x15 proj` & `0x22–0x2B Mod[p,k]` (`v2` fix):** Unifies `Spec 11 v3`, `Spec 16 v2`, `mod_pk.rs`, and `runner.rs` under one type table with strict cross-ring rejection.
- **Explicit dual-path & `div_qr` `MIN/-1` parity (`v2` fix):** Prevents alternate execution paths from drifting on `Caps`/`Fuel`/`τ`/`rule_revoked` or panicking on signed edge cases.
- **Retains `v1` guarantees:** Move-by-value linearity (no `'a` lifetimes) and `IoTok`-gated `tier: mcu` isolation.
