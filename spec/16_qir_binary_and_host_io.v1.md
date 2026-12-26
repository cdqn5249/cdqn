# Spec 16 — `QNL\0QIR` Binary Payload Layout, Bounded `Bytes` & Host I/O

- **File:** `spec/16_qir_binary_and_host_io.v1.md`
- **Version:** `v1`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,200` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `none`
- **Depends On:** `spec/00_index.v2.md`, `spec/02_artifacts_and_qexpr.v4.md`, `spec/07_low_level_primitives.v2.md`, `spec/09_qir_primitives_and_explicitness.v1.md`, `spec/11_qir_opcodes_and_widths.v2.md`, `spec/15_modules_imports_and_packages.v1.md`

## 1. `QNL\0QIR` Binary Payload Layout (Little-Endian)
Immediately follows the 19-byte header (`Spec 11 v2` §1). All indices are `u32_le`; variable bytes use `u32_le len | bytes[len]` (no implicit NUL terminators):

1. **String / Constant Pool (`const_pool`):** `count_u32`, then entries `(kind_u8 | data_len_u32 | data[])` where `kind`: `0x01=int_le`, `0x02=rat(p,q)`, `0x03=scaled(β,z,k)`, `0x04=symexpr`, `0x05=utf8_bytes`, `0x06=site_set`.
2. **Type Table (`type_pool`):** `count_u32`, then `(ty_tag_u8 | arg0_u32 | arg1_u32)` (`0x01=Bit`, `0x02=UInt`, `0x03=Int`, `0x04=Scaled`, `0x05=Rat`, `0x06=ExactReal`, `0x07=Bool`, `0x08=Bool3`, `0x09=Fuel`, `0x0A=Mod`, `0x0B=Tensor`, `0x0C=Variant`, `0x0D=Tuple`, `0x0E=Bytes`, `0x0F=DevTok`, `0x10=IoTok`).
3. **Function Table (`fn_pool`):** `fn_count_u32`, then per `fn`:
   - `name_const_u32 | export_flag_u8 | param_count_u16 | param_ty_ids[param_count] | ret_ty_id_u32 | site_const_u32 | cap_mask_u32 | fuel_6xu64(48B) | up_dep_alg_u8 | up_dep_len_u16 | up_dep_bytes | node_count_u32 | nodes[...]`.
4. **Node Record (`node`):**
   - `out_count_u8 | out_ty_ids[out_count] | opcode_u8 | mode_u8 | arg_count_u16 | args[arg_count]` (`(is_node_u8, idx_u32)`: `1=node %id`, `0=const_pool idx`) `| site_const_u32 | cap_mask_u32 | fuel_6xu64(48B) | sub_region_len_u32 | sub_region[...]`.
   - **`sub_region`:** used only for `loop` (`0x0F`: `iter_u64 | body_node_count_u32 | body_nodes[...]`) and `match` (`0x0C`: `arm_count_u16 | arms[...]`); `0` bytes otherwise.
   - **Strict exclusion:** `#` comments, `why=`, `use_tpl` names, and source line numbers are **never** encoded inside `QNL\0QIR` payloads (kept in optional sidecar debug spans).

## 2. Bounded `Bytes<max_len>` (Zero Dynamic Heap/GC)
To let a self-hosted `qnlangc` parse source files and emit binaries without unbounded heap allocation:
- **`Bytes<N>`** (`ty_tag=0x0E`): fixed-capacity byte buffer `(len: UInt<32>, cap: N, data: Tensor<Bit<8>, N>)`, statically accounted inside `Fuel.b_max`.
- Exceeding capacity `N` during append/slice traps deterministically (`Halted(Trap(Overflow))` or explicit `Result` variant); zero silent reallocation.

## 3. Host I/O Capabilities & Additive Opcodes (`0x30–0x33`)
Self-hosting requires reading `*.qnl` inputs and writing `*.qnl.ir`/`*.qnl.proof`/binaries on hosted OSes while keeping `tier: mcu` pure:
- **New `Caps` bits:** `fs_ro` (read confined paths), `fs_rw` (write confined paths), `stdio` (stdout/stderr). Minted solely by host `*.qnl.profile` (`A8`) and subject to `import` `cap_grant` attenuation (`Spec 15`).
- **Linear host-I/O token `ι` (`IoTok`):** Passed and returned explicitly on every host-I/O op (prevents reordering/CSE/elision, analogous to MMIO `δ`).
- **Opcodes (host profile only — banned unconditionally on `tier: mcu`):**
  - `0x30 bytes_slice(%buf, %off, %len)` — pure bounded byte slice (`cap: none`).
  - `0x31 io_read(%path_bytes, %io_in) -> (%res_bytes, %io_out)` — requires `cap: fs_ro`, confined to workspace root (no `..` escape).
  - `0x32 io_write(%path_bytes, %data_bytes, %io_in) -> (%res_bool, %io_out)` — requires `cap: fs_rw`, confined to output root.
  - `0x33 io_print(%data_bytes, %io_in) -> %io_out` — requires `cap: stdio`.

## Why We Do It This Way
- **Fixed binary payload before Stage-1 self-hosting:** `Spec 11 v2` left `payload[...]` opaque; locking exact `u32`/`u64` widths and pool ordering lets Rust Stage-0 and `Qexpr` Stage-1 read/write identical `QNL\0QIR` files.
- **Exclude `why=`/comments/lines from `QNL\0QIR`:** Keeps binary IR hashes invariant to formatting and prose edits (`Spec 10 v2`).
- **Fixed-capacity `Bytes<N>` over unbounded `String`/`Vec`:** Gives self-hosted `qnlangc` predictable buffer handling inside `b_max` with zero GC or hidden `malloc`.
- **Linear `IoTok` + `tier: mcu` ban on `0x31–0x33`:** Preserves zero implicity on host OS file/console effects while ensuring bare-metal/MCU profiles never pull OS syscalls.
