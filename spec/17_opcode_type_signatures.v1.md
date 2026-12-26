# Spec 17 — Exact `qir:v1` Opcode Type, Token & Trap Signatures

- **File:** `spec/17_opcode_type_signatures.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,350` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v2.md`, `spec/04_types_and_axioms.v3.md`, `spec/07_low_level_primitives.v2.md`, `spec/11_qir_opcodes_and_widths.v2.md`, `spec/16_qir_binary_and_host_io.v1.md`

## 1. Global Typing & Ownership Rules
- **Move-by-value linearity (no `'a` lifetimes):** `Own<T>`, `DmaOwned<T>`, `DevTok` (`δ`), `IoTok` (`ι`), `RelayTok` (`τ`), and `Fuel` are linear — moved or explicitly returned; storing borrowed refs inside structs/tuples is forbidden in `qir:v1`.
- **Mode byte (`mode_u8`):** `0x00=none`, `0x01=wrap`, `0x02=sat`, `0x03=checked`, `0x04..0x06=cmp(eq|lt|gt)`, `0x10..0x13=mmio(RO|WO|RW|W1C)`.

## 2. Core & Numeric Opcodes (`0x01–0x14`, `0x20–0x21`)

| Code | Op | Signature `(Inputs) -> Outputs` | Cap / Fuel / Trap Rule |
| :--- | :--- | :--- | :--- |
| `0x01` | `const` | `(const_pool_idx) -> T` (`T ∈ {Bit,UInt,Int,Scaled,Rat,ExactReal,Bool,Bytes}`) | `none`; `ExactReal` requires `z ≤ z_max` |
| `0x02` | `to_rat` | `(T) -> Rat` (`T ∈ {UInt,Int,Scaled}`) | `none`; `b ≤ b_max` |
| `0x03` | `to_exact_real` | `(T, z: UInt<32>) -> ExactReal` (`T ∈ {Int,Scaled,Rat}`) | `none`; `z ≤ z_max` |
| `0x04` | `refine` | `(ExactReal, target_z: UInt<32>, Fuel) -> (ExactReal, Fuel)` | Debits `Fuel`; `target_z ≤ z_max` |
| `0x05` | `unit_i` | `() -> UnitI` | `none`; zero cost |
| `0x06` | `add` | `(T, T) -> T` (`T ∈ {UInt,Int,Scaled,Rat,ExactReal}`) | Requires explicit `wrap\|sat\|checked`; `checked` traps `Overflow` |
| `0x07` | `sub` | `(T, T) -> T` (incl. `Fuel` debit `sub_chk`) | Same as `add`; `Fuel < rhs` → `Exhausted` |
| `0x08` | `mul` | `(T, T) -> T` | Same as `add` (`Scaled` `|z1+z2| > z_max` → `Exhausted(z_max)`) |
| `0x09` | `div_qr` | `(T, T) -> (T, T)` (`T ∈ {UInt,Int}`) | `den == 0` → `Trap(DivByZero)` |
| `0x0A` | `cmp` | `(T, T) -> Bool` (`ExactReal` → `Bool3`) | Requires `eq\|lt\|gt` in `mode_u8` |
| `0x0B` | `variant` | `(tag_u16, Payload) -> Variant<...>` | `none`; checks tag in declared `Variant` |
| `0x0C` | `match` | `(Variant\|Bool3, sub_region) -> RetTuple` | Exhaustive arms (incl. `Indeterminate` on `Bool3`) |
| `0x0D` | `fn` | Decl `(Params) -> RetTuple` | Declares `site`, `cap`, `fuel`, `Up_dep` |
| `0x0E` | `call` | `(@fn, Args..., Fuel) -> (Ret..., Fuel)` | Caller `Caps` must cover callee `Caps` (`A8`) |
| `0x0F` | `loop` | `(N: u64, State..., sub_region) -> OutState...` | Static 1 vertex; body must decrement `Fuel` |
| `0x10` | `ret` | `(Values...) -> RetTuple` | Matches enclosing `fn`/`loop`/`match` ret type |
| `0x11` | `tensor_mk` | `(Elems...) -> Tensor<T, shape>` | `sizeof ≤ b_max` |
| `0x12` | `tensor_idx` | `(Tensor<T, shape>, idx...) -> T` | Static proof or bounds check → `Trap(Overflow)` |
| `0x13` | `tensor_contract` | `(Tensor, Tensor, axes) -> Tensor` | Shape compatibility + `b_max` static check |
| `0x14` | `share` | `(T, site_set) -> T` (`supp` updated to `site_set`) | `cap: share`; single-source `A4` floor checked |
| `0x20` | `rewrite` | `(rule_id, %old, %new) -> T` (`type(%old)==type(%new)`) | Kernel-checked `Qbypass`; not in `rule_revoked` |
| `0x21` | `apply_lemma` | `(@lemma_id, Args...) -> Witness` | Pure `Qreuse` (`Up_dep` key match) |

## 3. Host I/O (`0x30–0x33`) & Target-Layer (`0xF0–0xF5`) Opcodes

| Code | Op | Signature `(Inputs) -> Outputs` | Cap / Profile Gate |
| :--- | :--- | :--- | :--- |
| `0x30` | `bytes_slice` | `(Bytes<N>, off: UInt<32>, len: UInt<32>) -> Bytes<M>` | `none`; bounds `off+len ≤ buf.len` (`Trap(Overflow)`) |
| `0x31` | `io_read` | `(path: Bytes<P>, IoTok) -> (Variant<Ok(Bytes<M>),Err(UInt<16>)>, IoTok)` | `cap: fs_ro`; banned on `tier: mcu` |
| `0x32` | `io_write` | `(path: Bytes<P>, data: Bytes<M>, IoTok) -> (Bool, IoTok)` | `cap: fs_rw`; banned on `tier: mcu` |
| `0x33` | `io_print` | `(data: Bytes<M>, IoTok) -> IoTok` | `cap: stdio`; banned on `tier: mcu` |
| `0xF0` | `mmio_read` | `(Mmio<W>, DevTok) -> (UInt<W>, DevTok)` | `cap: mmio`; `mode ∈ {RO,RW,W1C}` |
| `0xF1` | `mmio_write` | `(Mmio<W>, UInt<W>, DevTok) -> DevTok` | `cap: mmio`; `mode ∈ {WO,RW,W1C}` |
| `0xF2` | `mmio_rmw` | `(Mmio<W>, mask: UInt<W>, val: UInt<W>, DevTok) -> DevTok` | `cap: mmio`; `mode = RW` ONLY (`W1C` banned) |
| `0xF3` | `dma_xfer` | `(DmaOwned<T>, Mmio<W>, DevTok) -> (DmaOwned<T>, DevTok)` | `cap: dma`; line-aligned, strictly linear |
| `0xF4` | `atomic_fence` | `(Atomic<T>\|UnitI, order_scope) -> (T\|UnitI)` | `cap: atomic`; no racy UB |
| `0xF5` | `raw_asm` | `(tmpl, Ins..., stack_bytes, DevTok?) -> (Outs..., DevTok?)` | `cap: priv`; taints scope `TrustedRoot` |

## Why We Do It This Way
- **Move-by-value linearity instead of `'a` lifetimes:** Gives deterministic memory/DMA/race safety with far simpler `qnlangc` checking and self-hosting than Rust's borrow-checker lifetime inference.
- **Explicit signatures for all 32 opcodes:** Closes the `[A]` prerequisite so Stage-0 `M10`, `QNL\0QIR` codecs, `QNL\0WTC` proof terms, and future `Qexpr` self-hosting share one unambiguous type table.
- **Host I/O (`0x31–0x33`) isolated via `IoTok` and `tier: mcu` ban:** Enables self-hosted file reading/writing on OS hosts without leaking OS assumptions onto bare-metal MCUs.
