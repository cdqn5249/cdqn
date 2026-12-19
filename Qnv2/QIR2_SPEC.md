# QIR2 v1 — Minimal Binary Spec (des0.1 / M3)

| Field | Value |
|---|---|
| Status | `CANDIDATE` (Axiom 13), docs-only spec |
| Profile binding | `des0-ref-0` (`uncalibrated`, `taint_strict=1`, `alg_tag=1:sha3-384`) |
| Scope | OS-free, CPU-free L2 (`QnIR v2`) binary container; native L1 emission is profile-bound |
| Upstream | `Qnv2/CHARTER_DES0_1.md`, M2 receipt, M3 receipt |
| M3 receipt | `Qnv2/receipts/m3-qir2-elf64.json` (8/8 pass, native ELF64 x86-64) |

This document fixes the minimal `QIR2` v1 binary layout used by M3. It is a versioned spec artifact (not code). Unknown/reserved fields reject fail-closed.

## 1. Endianness and container

- Endianness: little-endian (`LE`) for all integer fields.
- Container: `header || code || const_pool || trailer`.
- `code_count` instructions, each 16 bytes. `const_count` constants, each 8 bytes.
- Trailer digest is `sha3-384(header || code || const_pool)` (deterministic, zero secret seed).

## 2. Header (64 bytes, offsets 0..64)

| Off | Size | Field | Rule |
|---:|---:|---|---|
| 0 | 4 | `magic` | ASCII `QIR2` |
| 4 | 2 | `version` | `1` |
| 6 | 2 | `alg_tag` | `1 = sha3-384` |
| 8 | 4 | `profile_id` | profile binding id (`0` = des0-ref-0 in M3) |
| 12 | 4 | `u_max` | work budget bound |
| 16 | 4 | `s_max` | step budget bound |
| 20 | 4 | `seal_reserve` | reserved seal budget (M3 profile value `800`) |
| 24 | 4 | `flags` | bit0=`taint_strict`, bit1=`deterministic_seal`; other bits must be 0 |
| 28 | 4 | `code_count` | number of 16-byte instructions |
| 32 | 4 | `frame_cap` | virtual register/frame slot cap |
| 36 | 4 | `const_count` | number of 8-byte constants |
| 40 | 4 | `reserved0` | must be 0 |
| 44 | 4 | `reserved1` | must be 0 |
| 48 | 4 | `reserved2` | must be 0 |
| 52 | 4 | `reserved3` | must be 0 |
| 56 | 4 | `reserved4` | must be 0 |
| 60 | 4 | `reserved5` | must be 0 |

Header field sum is 64 bytes. M3 note: a prose summary may elide field names; the exact 64-byte offset table above is normative.

## 3. Instruction (16 bytes)

| Off | Size | Field | Rule |
|---:|---:|---|---|
| 0 | 1 | `op` | `u8`, closed range `0..=22` |
| 1 | 1 | `flags` | bit0=`signed`, bit1=`taint`, bit2..4=`subop`, bit5..6=`mode`, bit7=`0` (reserved) |
| 2 | 2 | `w` | width hint/binding (profile-validated) |
| 4 | 2 | `dst` | destination register |
| 6 | 2 | `a` | source register A / cond |
| 8 | 2 | `b` | source register B |
| 10 | 4 | `imm` | immediate / target / register index (op-specific) |
| 14 | 2 | `res` | must be `0` (`res:u16=0` fix; reserved) |

Exact sum: `1+1+2+2+2+2+4+2 = 16` bytes.

## 4. Opcodes (closed, v1)

| Op | Name | Minimal semantics |
|---:|---|---|
| 0 | `CONST` | `dst = imm` (mode may select const-pool) |
| 1 | `ADD` | `dst = a + b` (checked) |
| 2 | `SUB` | `dst = a - b` (checked) |
| 3 | `MUL` | `dst = a * b` (checked) |
| 4 | `DIV_EUC` | witness-checked Euclidean division: `b!=0 && a==b*q+r && 0<=r<|b|` |
| 5 | `AND` | bitwise and |
| 6 | `OR` | bitwise or |
| 7 | `XOR` | bitwise xor |
| 8 | `SHIFT` | shift by `imm` (`subop` selects direction) |
| 9 | `CMP` | compare (`subop` selects predicate), writes 0/1 |
| 10 | `BR` | conditional branch to `imm` (QIR pc) if `a!=0` |
| 11 | `JMP` | unconditional jump to `imm` |
| 12 | `HALT` | halt/exit with value in `a` |
| 13..22 | reserved | valid range for future closed ops; unsupported by current emitter/validator => fail-closed |

## 5. Const pool and trailer

- Const pool: `const_count` entries, each `i64` LE (8 bytes), appended after code.
- Trailer:
  - `alg_tag` (`u16`, must be `1` / `sha3-384`)
  - `digest_len` (`u16`, must be `48`)
  - `digest` (`48` bytes, SHA3-384 over `header||code||const_pool`)

## 6. Fail-closed decode/validation rules

Validator MUST reject (`REJECTION_BY_GATEWAY` / fail-closed) on:
- bad magic/version/`alg_tag`;
- non-zero reserved header fields or reserved header flag bits;
- non-zero instruction reserved bit7 or non-zero instruction `res:u16`;
- `op > 22`;
- length mismatch (`len != 64 + code_count*16 + const_count*8 + 52`);
- trailer `alg_tag` / `digest_len` mismatch;
- trailer SHA3-384 digest mismatch;
- `taint=Secret` on `BR` (`Qcc §5`);
- `taint=Secret` on `LOAD` offset (`Qcc §5`; when LOAD opcode is present in a profile mapping).

No silent fallback, no implicit default, no partial acceptance.

## 7. Θ₃ finite simulation lemma (M3 evidence shape)

M3 provides finite evidence (not a general proof): for the declared QIR2 subset and test programs, a validated QIR2 program is deterministically lowered to raw ELF64 x86-64 bytes and executed with observed exits matching the L2-level intent (`PASS1/2/3`), while invalid/forbidden cases are rejected (`FAIL2/3/4`) or trapped at runtime (`FAIL1` bad witness). This supports the `Theta_3` queue item as bounded simulation evidence; general proof remains open.

## 8. Multi-platform L1 map (normative direction)

- Same QIR2 L2 container can target multiple L1 emitters: `ELF64` / `PE32+` / `Mach-O` / bare-metal.
- CPU classes (profile/DCC-gated): `x86-64`, `ARM64`, `RV64I` (and extensions only via DCC).
- M3 realized: `ELF64 + x86-64 + Linux sys_exit(60)` only.
- Signed-app constraint: iOS and restricted Android require signed app packaging/distribution; raw unsandboxed ELF execution is not assumed.

## 9. DCC-gated SoC extensions

Extensions (`AVX2`, `AES-NI`, `SHA-NI`, `CUDA`, CRT/Ozaki-II, etc.) are unavailable unless profile-bound and DCC-admitted. Missing/unbound extension => fail-closed rejection, never silent emulation.
