# V2-T05 — QIR2 Spec, M3 Native ELF64 Receipt, Logs, and Root v2 Pointers

| Field | Value |
|---|---|
| Task | `V2-T05` |
| Status | Sealed |
| Baseline | `d3bf1f2cd52dc0c171d4d1fa2a3463be2e5c847b` (`HEAD == origin/main`) |
| Scope | Docs/receipts only; lock QIR2 v1 spec, persist M3 receipt, update logs/index/README/docs pointers, add minimal root v2 banners |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == d3bf1f2cd52dc0c171d4d1fa2a3463be2e5c847b`, clean tree.
- Frozen Qnv1 baseline: `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` (unchanged).
- Qnv1 parity files frozen/untouched (`src/qnir/tests/t259_dcc_profile_parity.rs`, `src/qnlangc/tests/dcc_profile.rs`).
- Upstream: `Qnv2/CHARTER_DES0_1.md`, M2 receipt (`m2-des0-1.json`), QIR2 64B+16B layout, M3 isolated probe.
- Downstream: M3 native ELF64 receipt -> future `V2-T06` / `G0` native seed work.
- DCC gate: profile `des0-ref-0` (`uncalibrated`, `taint_strict=1`, `alg_tag=1:sha3-384`); Qnv1 parity untouched.

## Changed artifacts (9 allowlisted files)

- Created `Qnv2/QIR2_SPEC.md` — QIR2 v1 minimal binary spec (64B header offsets, 16B instruction with `res:u16=0`, closed ops `0..=22`, trailer SHA3-384, fail-closed rules, Θ₃ finite simulation note, multi-platform L1 map, DCC-gated extensions).
- Created `Qnv2/receipts/m3-qir2-elf64.json` — canonical M3 receipt (3630 bytes, no trailing newline).
- Created `Qnv2/logs/v2-t05-m3-qir2-elf64.md` — this task log.
- Edited `Qnv2/logs/index.md` — appended V2-T05 row and M3 lineage line.
- Edited `Qnv2/README.md` — linked QIR2 spec + M3 receipt; noted M3 8/8 native ELF64.
- Edited `docs/v2/index.md` — added M3 quick fact + QIR2 spec link.
- Edited `docs/v2/des0_1.md` — added concise M3 8/8 native ELF64 summary + QIR2 64B+16B layout + `H_pub` digests.
- Edited `docs/index.md` — inserted minimal 3-line top Qnv2 banner after H1 (only banner lines changed).
- Edited `README.md` — inserted minimal 3-line top Qnv2 banner after H1 (only banner lines changed).

No other files touched.

## M3 result (from isolated probe; persisted)

- Target: raw native `x86-64` `ELF64` bytes emitted directly from validated QIR2 (no gcc/clang/as/ld/nasm/rustc/cargo/wasmtime; WSL2 `/usr/bin/python3` stdlib used only as temporary G0 byte-packer).
- Cases: **8/8 pass**.
  - `PASS1_QIR2_ARITH_DIV_EUC`: exit `34` (`q=14,r=2` witness checked; `(14+3)*2=34`), ELF64 `453 B` (<512B).
  - `PASS2_QIR2_BRANCH_LOOP`: exit `15` (`5+4+3+2+1`), ELF64 `316 B`.
  - `PASS3_QIR2_BRANCHLESS_SECRET`: exit `170` (`0xAA`), branchless secret-tainted select, no BR, ELF64 `312 B`.
  - `PASS4_DETERMINISTIC_REBUILD`: byte-identical QIR2 and ELF64; identical SHA3-384 for both runs.
  - `FAIL1_BAD_WITNESS_RUNTIME`: validator VALID but bad DIV_EUC witness `(100,7,q=14,r=3)` traps at native runtime, exit `127` (not 0/34).
  - `FAIL2_RESERVED_BIT_REJECT`: non-zero reserved header field -> `REJECTION_BY_GATEWAY`, no binary emitted.
  - `FAIL3_SECRET_BR_REJECT`: `taint=Secret` on `BR` -> `REJECTION_BY_GATEWAY`, no binary emitted.
  - `FAIL4_BAD_TRAILER_DIGEST`: flipped trailer digest byte -> `REJECTION_BY_GATEWAY`, no binary emitted.

## QIR2 layout note (`res:u16=0`)

The listed instruction fields (`op:u8, flags:u8, w:u16, dst:u16, a:u16, b:u16, imm:u32`) sum to 14 bytes; M3 locks a 16-byte instruction by adding trailing `res:u16=0` (validated fail-closed). The 64B header is fixed by explicit offsets 0..64.

## Canonical receipt hashes (verified)

- `Qnv2/receipts/m3-qir2-elf64.json`: 3630 bytes, no trailing newline.
- `H_pub(sha3-384) = sha3-384:cff0336195ed5cefbc98457ce20350023978e90dee4f3bb34d606cca955d1a651e80ca3d7a2153b9576cdf188e8fffd2`
- `H_pub(sha-256) = sha-256:0df49ed57a4e965c4fabc857ba62c176a492c03c8a8d4149ae3feec0643b3b77`
- `python -m json.tool` EXIT=0.

## Verification

- `python -m json.tool` EXIT=0: `Qnv2/receipts/m3-qir2-elf64.json`.
- Receipt byte/hash verification recorded above.
- `git diff --check` EXIT=0 (pre-stage and staged).
- `git status -s -uall` shows only the 9 allowlisted files before commit.
- Minimal banner check: `git diff` for `docs/index.md` and `README.md` limited to top banner insertion.
- Post-push: `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `HEAD == origin/main`; `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` unchanged; `git status -s` empty.
