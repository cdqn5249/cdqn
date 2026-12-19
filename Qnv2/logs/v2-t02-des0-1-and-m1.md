# V2-T02 — `des0.1`, M1 Receipt, Empirical Addendum, and `Qcc` Split

| Field | Value |
|---|---|
| Task | `V2-T02` |
| Status | Sealed |
| Commit | `861af62c2141847f34fc980d49665a4e164c9c3c` |
| Commit subject | `docs(Qnv2): V2-T02 persist des0.1 spec, M1 canonical receipt, empirical addendum, and Qcc alg_tag split` |
| Scope | Docs-only `des0.1` persistence and M1 receipts; zero Qnv1 edits |
| Ledger | [`index.md`](index.md) |

## Changed artifacts (6 allowlisted files)

- Created `Qnv2/CHARTER_DES0_1.md` — `des0.1` (`des0-math-1`) direct-native-L1 charter.
- Created `Qnv2/receipts/m1-des0-1.json` — canonical M1 receipt payload.
- Created `Qnv2/profiles/des0-ref-0-m1-addendum.json` — empirical M1 `pi_env` bounds.
- Created `docs/v2/des0_1.md` — GitHub Pages publication at `/v2/des0_1.html`.
- Edited `Qnv2/README.md` — `des0.1` supersession, M1 links, empirical addendum, and `Qcc` split.
- Edited `docs/v2/index.md` — `des0.1` entry point and M1/M0 quick facts.

Total: 6 files changed, 333 insertions, 18 deletions. `Qnv2/CHARTER_DES0.md`, `Qnv2/profiles/des0-ref-0.json`, `Qnv2/receipts/m0-des0-math-0.json`, `Qnv2/receipts/community/README.md`, and `docs/v2/des0.md` remained untouched.

## `des0.1` supersession

`des0.1` supersedes `des0` v0.1 at the specification level under Axiom 13 while keeping the v0.1 charter, baseline profile, M0 receipt, and community guide immutable. The implementation workflow is locked to direct native L1 machine bytes (`PE32+`/`ELF64` common integer core first, DCC-gated SoC extensions, minimal `G0` seed), with no Wasm/C/Rust runtime dependency and no required QnLang frontend syntax yet.

## M1 receipt and replay facts

- Canonical payload: 2470 UTF-8 bytes, no trailing newline, no timestamps or wall-ms fields.
- `H_pub = sha-256:4389a98cc95016759dd97872e66f6f822d77b830887321c8ac049af9b78b5224`.
- Cases: 11/11 pass (5 positive, 5 fail-closed, 1 deterministic replay); two independent runs produced byte-identical canonical payloads and identical `H_pub`.
- `PASS1_ACCUM_MOVE`: add `1 U`, mul `1 U`, move `T3 -> T0` `158 U` accumulates to `U = 160`, `tau = 160`; `S_crit = 158` is recorded as the M1 work-step residual for M2.
- `PASS2_SAME_TIER_HOLD`: `move(T3 -> T3)` charges `0 U`; `d(a, a) = 0`.
- `PASS3_DIV_EUC_AND_SIGNED`: separate `Unsigned`/`Signed` widths; `r_euc` and `r_z` isolated.
- `PASS4_PARALLEL_AND_HALT`: fork-join verifies `S_crit = 1 <= tau = 1 < U = 2`; `(u_rem, step_rem)` strictly decreases to typed exhaustion.
- `PASS5_ZOOM_REUSE`: `z 0 -> 1 -> 2` with clean `(v, r_z)`, preserved `r_euc`, and monotone `U`.
- Fail-closed cases: `FAIL1_U8_256` (unsigned `u8` `250 + 10 = 260` rejected; signed `i8` `127 + 1 = 128` rejected), `FAIL2_BAD_WITNESS`, `FAIL3_DIV_ZERO`, `FAIL4_FREE_ZOOM`, `FAIL5_BUDGET_HALT`.

## Empirical bounds (`des0-ref-0`, uncalibrated `pi_env`)

- `T_vram`: `UNDECIDABLE (NO_CUDA_SDK)` — no `nvcc`, no `cudart*.dll`, no Python CUDA/OpenCL bindings; nothing installed; VRAM transfer timing remains `UNRESOLVED`.
- Cold NVMe read: `UNRESOLVED`.
- 4 KB warm cached read: 3254 ns median; buffered write: 3419 ns median; write + `sync_all()`: 1,442,320 ns median.
- SHA-256 64 B / 4096 B: 857 / 18,517 ns median; SHA3-384: 584 / 17,637 ns median; BLAKE3: 105 / 5,661 ns median.
- Same-run ADD baseline: 1 ns (integer-ns resolution).

## `Qcc` + `alg_tag` split

- `sha3-384:` — primary Outer Ring / `Qcc` custody and Inner-Ring root KDF; FIPS 202, 192-bit PQC collision margin, length-extension immune.
- `blake3:` — fast non-secret node-local `T_nvm` / local `CAE-DAG` integrity; non-FIPS and strictly forbidden on secret-tainted `Q(reuse)`.
- `sha-256:` — legacy M0/M1 interoperability floor.
- `sha3-512:` / `sha-512:` — optional reserved tags; speed `UNRESOLVED` on `des0-ref-0`.
