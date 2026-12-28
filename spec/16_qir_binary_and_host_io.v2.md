# Spec 16 — `QNL\0QIR` Binary Payload Layout, Bounded `Bytes` & Host I/O

- **File:** `spec/16_qir_binary_and_host_io.v2.md`
- **Version:** `v2`
- **Status:** `ACTIVE`
- **Visibility:** `PUBLIC`
- **Est. Tokens:** `~1,350` (limit: `1,500` tokens / `~6,000` chars / `~180` lines)
- **Supersedes:** `spec/16_qir_binary_and_host_io.v1.md`
- **Depends On:** `spec/00_index.v2.md`, `spec/02_artifacts_and_qexpr.v4.md`, `spec/07_low_level_primitives.v2.md`, `spec/09_qir_primitives_and_explicitness.v1.md`, `spec/11_qir_opcodes_and_widths.v3.md`, `spec/15_modules_imports_and_packages.v1.md`, `spec/19_qm_mod_pk_and_coupling.v1.md`

## 1. `QNL\0QIR` Binary Payload Layout (Little-Endian)
Immediately follows the 19-byte header (`Spec 11 v3` §1). All indices are `u32_le`; variable bytes use `u32_le len | bytes[len]` (no implicit NUL terminators):

1. **Constant Pool (`const_pool`):** `count_u32`, then `(kind_u8 | data_len_u32 | data[])`: `0x01=int_le`, `0x02=rat(p,q)`, `0x03=scaled(β,z,k)`, `0x04=symexpr`, `0x05=utf8_bytes`, `0x06=site_set`. Decoders MUST reject truncated `data` slices (never panic).
2. **Type Table (`type_pool`):** `count_u32`, then `(ty_tag_u8 | arg0_u32 | arg1_u32)`: `0x01=Bit`, `0x02=UInt`, `0x03=Int`, `0x04=Scaled`, `0x05=Rat`, `0x06=ExactReal`, `0x07=Bool`, `0x08=Bool3`, `0x09=Fuel`, `0x0A=Mod`, `0x0B=Tensor`, `0x0C=Variant`, `0x0D=Tuple`, `0x0E=Bytes`, `0x0F=DevTok`, `0x10=IoTok`.
   - **`Mod<p,k>` (`0x0A`) encoding (`v2`):** `arg0_u32` = `const_pool` index holding `CONST_INT` prime `p` (avoids 32-bit truncation of large primes); `arg1_u32` = exponent `k ≥ 1`.
3. **Function Table (`fn_pool`):** `fn_count_u32`, then per `fn`:
   - `name_const_u32 | export_flag_u8 | param_count_u16 | param_ty_ids[param_count] | ret_ty_id_u32 | site_const_u32 | cap_mask_u32 | fuel_6xu64(48B) | up_dep_alg_u8 | up_dep_len_u16 | up_dep_bytes | node_count_u32 | nodes[...]`.
4. **Node Record (`node`):**
   - `out_count_u8 | out_ty_ids[out_count] | opcode_u8 | mode_u8 | arg_count_u16 | args[arg_count]` (`(is_node_u8, idx_u32)`: `1=node %id`, `0=const_pool idx`) `| site_const_u32 | cap_mask_u32 | fuel_6xu64(48B) | sub_region_len_u32 | sub_region[...]`.
   - **`sub_region`:** used only for `loop` (`0x0F`: `iter_u64 | body_node_count_u32 | body_nodes[...]`) and `match` (`0x0C`: `arm_count_u16 | arms[...]`); `0` bytes otherwise (including `0x15 proj` and `0x22–0x2B Mod[p,k]`).
   - **Strict exclusion:** `#` comments, `why=`, `use_tpl` names, and source line numbers are never encoded in `QNL\0QIR` payloads.

## 2. Bounded `Bytes<max_len>` (Zero Dynamic Heap/GC)
- **`Bytes<N>`** (`ty_tag=0x0E`): fixed-capacity `(len: UInt<32>, cap: N, data: Tensor<Bit<8>, N>)`, accounted inside `Fuel.b_max`.
- Exceeding `N` traps deterministically (`Halted(Trap(Overflow))` or explicit `Result` variant); zero silent reallocation.

## 3. Host I/O Capabilities (`0x30–0x33`) & Non-Replayable Execution
- **New `Caps` bits:** `fs_ro`, `fs_rw`, `stdio` (minted solely by host `*.qnl.profile`, `A8`; attenuated via `Spec 15` `cap_grant`).
- **Linear `IoTok` (`ι`):** Passed and returned explicitly on `0x31–0x33` (prevents reordering/CSE/elision).
- **Opcodes (banned unconditionally on `tier: mcu` for `0x31–0x33`):**
  - `0x30 bytes_slice(%buf, %off, %len)` — pure bounded byte slice (`cap: none`).
  - `0x31 io_read(%path_bytes, %io_in) -> (%res_bytes, %io_out)` — `cap: fs_ro`, workspace-confined (no `..`).
  - `0x32 io_write(%path_bytes, %data_bytes, %io_in) -> (%res_bool, %io_out)` — `cap: fs_rw`, output-root confined.
  - `0x33 io_print(%data_bytes, %io_in) -> %io_out` — `cap: stdio`.
- **Non-replayable `(τ, Fuel)` rule (`v2`):** Any conformant runtime executing `QNL\0QIR` (or an equivalent interpreter) MUST bind `fuel_6xu64`, `up_dep` digests, monotonic `τ = (epoch, seq)` (`A6`), and `sub_region` linear-token checks identically — skipping validation or replaying stale `(τ, steps, W, T)` across epochs is forbidden.

## Why We Do It This Way
- **`Mod<p,k>` via `const_pool` index (`v2` fix):** Avoids silently truncating primes `> u32::MAX` while reusing the existing 9-byte `type_pool` record layout.
- **Explicit non-replayable `(τ, Fuel)` & truncated-const rejection (`v2` fix):** Closes the semantics-gap holes where unchecked paths or malformed pools could panic, skip `Fuel`/`Caps`, or replay stale timing/step state.
- **Retains `v1` guarantees:** Fixed `u32`/`u64` widths, prose-free IR hashes, bounded `Bytes<N>`, and `tier: mcu` OS syscall ban.
