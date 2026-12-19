# `cdqn des0.1` (`des0-math-1`) — Theory Charter (Direct Native L1 Workflow)

| Field | Value |
|---|---|
| Identity | `cdqn des0.1` / `des0-math-1` |
| Status | `CANDIDATE` working hypothesis under **Axiom 13** |
| Supersedes | `cdqn des0` v0.1 (`Qnv2/CHARTER_DES0.md`, immutable) |
| Baseline | Qnv1 frozen at annotated tag `qnv1-archive`, commit `8230484d1660f67b7ce52e2b840a0a47cf294325` |
| Normative references | `docs/simemp.md` v1.5.1; `docs/boc.md` v0.4.8 |
| Immutable receipts | M0 `receipts/m0-des0-math-0.json` (1792 B, `sha-256:efc34e6ec67424daa24a4821dba3cf27154fc3c1b45a9ad929ce6c9a0d479b43`); M1 `receipts/m1-des0-1.json` (2470 B, `sha-256:4389a98cc95016759dd97872e66f6f822d77b830887321c8ac049af9b78b5224`) |
| Implementation workflow | **Locked** to direct native L1 machine bytes; no Wasm/C/Rust runtime dependency and no QnLang frontend syntax required yet |

This charter is a new versioned artifact under **Axiom 13**. It supersedes `des0` v0.1 at the specification level while leaving `Qnv2/CHARTER_DES0.md`, `Qnv2/profiles/des0-ref-0.json`, `Qnv2/receipts/m0-des0-math-0.json`, `Qnv2/receipts/community/README.md`, and `docs/v2/des0.md` **completely immutable**. `des0.1` adds no code, build file, runtime binary, or new glossary slug to `Qnv2/`.

## 1. Locked implementation workflow

`des0.1` locks the implementation route for L2 without adding a runtime dependency or a front-end language requirement:

- **No Wasm / C / Rust runtime dependency.** The verification law must not depend on a Wasm host, C runtime, Rust toolchain, or any interpreter being present at verification time. This is a specification constraint, not a choice of implementation language.
- **No QnLang frontend syntax required yet.** QnLang source syntax is not part of the `des0.1` conformance surface; any future front end is an unverified producer whose output must still satisfy the L2 law.
- **L2 (`QnIR` v2 ~21-op law) targets direct native L1 machine bytes.** The first target class is the common integer core in `PE32+` and `ELF64` executables. Arithmetic is exact checked integer arithmetic; no floating-point core is required.
- **DCC-gated `QnIR` SoC extensions.** Hardware-specific operations are admitted only through explicit DCC profiles: `AVX2`, `AES-NI`, `SHA-NI`, `CUDA`, and optional CRT / Ozaki-II adapters. An unavailable or unbound extension rejects fail-closed; it is never emulated silently or assumed.
- **Minimal `G0` seed bootstrap path.** Verification starts from a tiny, auditable `G0` seed responsible only for loading the L2 law, checking the profile binding `(contract_id, binding_version, tagged_ref)`, and establishing the exact canonical byte path. `G0` has no ambient network access, no implicit clock, and no hidden state. The verifier remains a single tiny deterministic L2 law; its implementation language is not fixed by this charter.

## 2. Locked audit findings and M0 corrections

### 2.1 Ban on global completeness claims

`des0.1` explicitly bans any claim of global logical, epistemic, or physical "completeness." A certificate may assert only:

- **`HOLE_FREE_CERT`** — for the declared finite search/proof domain, no unchecked hole remains under the stated profile and bound; and
- **`COVERED_DOMAIN`** — the declared finite domain is covered by the stated check.

The result tokens **`UNRESOLVED`**, **`INCONCLUSIVE`**, **`BUDGET_EXHAUSTED`**, and **`FALSIFIED`** are permanent, typed outcomes. They never decay into `SUCCESS`, are never silently retried into acceptance, and are never hidden by changing the declared domain after the fact. A failure outside the declared bound remains unresolved, not "complete."

### 2.2 Separate sign and separate remainders

The `M0` merged-range defect is corrected:

1. **`Rep(s, w)` carries `Sign::{Unsigned, Signed}` explicitly.** Unsigned `w = 8` has range `0..=255`; signed `w = 8` has range `-128..=127`. There is no merged interval. `u8` `250 + 10 = 260` rejects, and `i8` `127 + 1 = 128` rejects; `M1` verifies both.
2. **`r_euc` and `r_z` are distinct fields.** `r_euc` is the Euclidean division witness remainder subject to `0 <= r_euc < |b|` and `a == b*c + r_euc` in exact checked arithmetic. `r_z` is the zoom/interval residual subject to `0 <= r_z < kappa(z)` for the declared finite bound `kappa`. Division never writes `r_z`; zoom refinement never overwrites `r_euc`.

### 2.3 Accumulating moves and asymmetric move costs

- **`qn_move` accumulates:** `U' = U + delta` and `tau' = tau + delta`. It never resets `U` or `tau`. This corrects the `M0` bug; `M1` `PASS1_ACCUM_MOVE` yields `U = 160` and `tau = 160` after add `1 U`, mul `1 U`, and move `T3 -> T0` of `158 U`.
- **`d(a, a) = 0` for local hold**, while structural step and work budgets still strictly decrease.
- **Asymmetric cost classes:** `hold`, `read`, `write`, and `sync` are separately classified. For ordered tiers `T0..Tk`, a read from a slower source tier is charged the source latency, a write to a slower destination tier is charged the destination latency, and a `sync` to `NVM_SYNC` is charged the sum of both endpoint latencies. A hold charges `0`. The resulting matrix is not a symmetric `max` table; `M1` fixes `M0`'s symmetric table and records the exact asymmetric matrix in the M1 receipt.

### 2.4 Three-level `Qn` hierarchy

1. **Genesis basis.** `{0, 1}`, step `1 U`, with predicate `P`; every primitive bit is represented exactly.
2. **`Qn_atom`.** The atomic datum is `((v, w, s), (z, r_z), T_i, (U, tau))` with the sign field included inside `(v, w, s)` and with `r_euc` retained only as an operation-local witness component, not as the scale residual.
3. **Composed layers.**
   - `Qn_tensor` = atom plus composed `shape`;
   - `Qn_boundary` = composed datum plus boundary-only `lineage`;
   - upper **`CAE-DAG`** = causal composition graph whose nodes are tensors/boundaries and whose edges carry explicit transitions, receipts, and profile bindings.

Only boundary events mint lineage. Interior tensor arithmetic may change values and shape but cannot create implicit causal history.

## 3. Accounting, timing, and the M1 residual

- **Work accounting:** `U = U_op + U_move`, where `1 U` is defined as one `T_0` register operation. Operation work and move work are separately visible and additive.
- **Step accounting:** `S` is the integer step count. A trace carries `(u_rem, step_rem)` as structural halting fuel.
- **Logical timing:** `tau` is the logical critical-path duration. Every accepted PASS trace must satisfy `S_crit <= tau <= U`, where `S_crit` is the critical-path lower bound.
- **L1 physical time bounds:** `T_phys_max` (deadline) and `T_phys_min` are exact rationals in `L1` (no floating point). For a declared deadline `D`, acceptance requires `T_phys_max <= D`. For energy/power, the finite bound is `E_phys <= P_thermal * T_phys_min`. On `des0-ref-0`, calibration is explicitly `uncalibrated`; `P_thermal` and calibrated physical constants remain profile-relative and `UNRESOLVED` where not measured.
- **M1 residual for M2 cleanup:** `M1` `PASS1_ACCUM_MOVE` records `S_crit = 158` (the move cost as the work-step residual) while `tau = U = 160`. The invariant `S_crit <= tau <= U` holds, and the residual is recorded explicitly rather than hidden; cleanup of this `S = 158` work-step residual is queued for `M2`.
- **M1 verification status:** `11/11` cases pass (`5` positive `PASS`, `5` `FAIL-CLOSED`, `1` replay case); canonical M1 payload is `2470` UTF-8 bytes with no trailing newline and `H_pub = sha-256:4389a98cc95016759dd97872e66f6f822d77b830887321c8ac049af9b78b5224`; two from-scratch runs are byte-identical. Empirical bounds are recorded in `Qnv2/profiles/des0-ref-0-m1-addendum.json`.

## 4. Proof and theory rules

### 4.1 Proof ladder and `pi_math` separation

All `des0.1` claims use the chain:

`Axiom -> Lemma -> Theorem (Theta) -> Corollary (K)`.

- `pi_math` denotes universal mathematical facts (checked integers, finite widths, Euclidean division, structural induction).
- `Theta(P | pi_env)` is a **conditional** theorem under the profile `P` and environment `pi_env` (tier latencies, hardware feature flags, calibration status).
- A `Theta` may never be promoted to an unconditional universal claim. Every receipt states its profile and all unresolved environmental fields. `K` is valid only under the same `Theta` premises.

### 4.2 Structural halting

Every operation must strictly decrease `(u_rem, step_rem)`; the two budgets must reach zero under an accepted run only through typed `HALT`/return or fail-closed `BUDGET_EXHAUSTED`. Exhaustion is not acceptance. Structural halting is the basis of `Theta_1`.

### 4.3 Deterministic `Qn(P)` information bounds

A deterministic `Qn(P)` borrow (not a probabilistic secrecy claim) uses:

- Hartley bound `H <= w` for a width-`w` cell;
- conditional fixedness `H(S_t | D(S_t)) = 0` for deterministic state given its derivation;
- explicit **Axis-5** channel bounds for finite noisy channels.

Full probabilistic Shannon secrecy and asymptotic hardness remain **external** to this deterministic borrow. No `ETH`/`SETH`-style asymptotic assumption is introduced.

### 4.4 Three-term layer-transition law and six compute multipliers

A layer transition is accounted by the three-term law:

`(DeltaH, U_codec, DeltaU_move)`,

where `DeltaH` is the finite information/state change across the transition, `U_codec` is the encoding/decoding work, and `DeltaU_move` is the explicit tier/transfer work. These three terms are kept separate; none may absorb another silently.

The transition is scaled by six profile-declared finite **compute multipliers**:

| Multiplier | Domain |
|---|---|
| `m_width` | Bit-width / integer-core expansion |
| `m_zoom` | Zoom/interval refinement and residual growth |
| `m_move` | Tier move and locality amplification |
| `m_parallel` | Parallel span and critical-path amplification |
| `m_codec` | Codec / serialization transition |
| `m_hash` | Commitment / hash transition |

All six are exact rationals or nonnegative integers in a declared profile; unset multipliers are rejected rather than defaulted.

### 4.5 Visible-only typed fallback, swappable L3, emergent receipts

- **Visible-only typed fallback:** every fallback transition is typed, recorded in the frame, and visible in the receipt. There is no hidden retry, no silent fallback, and no downgrade of a rejection to success.
- **Multi-vendor swappable L3:** L3 runtime/backend implementations may be supplied by multiple vendors and swapped under explicit profile bindings. The L2 law and receipt schema remain vendor-neutral.
- **Composed emergent-behavior receipts:** when components are composed in the `CAE-DAG`, receipts record the composed result, boundary lineage, and transition terms. Emergent behavior is accepted only through explicit composition receipts, never inferred from component tests alone.
- **SIMEMP sufficiency-vs-necessity scope:** SIMEMP Tier-1 exactness checks are necessary and sufficient only for the declared finite semantic channel under the stated profile; BOC Tier-2 cost bounds are necessary one-sided checks and are not claimed sufficient for universal performance. Every sufficiency statement carries its domain; outside it the result is `UNRESOLVED`.

## 5. `Qcc` + `alg_tag` BOC split (December 2026 PQC, M1-backed)

Hash and commitment tags are explicit, profile-bound, and domain-separated. The M1 measurements on `des0-ref-0` (`SHA-NI=N`, `AVX2=Y`, uncalibrated) back the initial split:

| `alg_tag` | Role | Status and constraints | M1 evidence |
|---|---|---|---|
| **`sha3-384:`** | **Primary Outer Ring / `Qcc` custody and Inner-Ring root KDF** | `FIPS 202`; 192-bit PQC collision margin; immune to length extension; compact 48-byte output; sponge rate 104 B/perm vs `SHA3-512`'s 72 B/perm; default for custody and key derivation boundaries | 584 ns at 64 B; 17,637 ns at 4 KB; **1.47× faster** than SHA-256 at 64 B |
| **`blake3:`** | Fast node-local non-secret `T_nvm` / local `CAE-DAG` integrity | Non-FIPS with 128-bit security target; **strictly forbidden on secret-tainted `Q(reuse)` per `Qcc` §5**; only non-secret local integrity and cache-resident DAG checks; never custody | 105 ns at 64 B (**8.2× faster** than SHA-256); 5,661 ns at 4 KB (**3.3× faster**) |
| **`sha-256:`** | Legacy `M0`/`M1` interoperability floor | Required to replay M0/M1 receipts exactly; not the future custody default | 857 ns at 64 B; 18,517 ns at 4 KB; used for both M0 and M1 `H_pub` |
| **`sha3-512:`** | Optional reserved `alg_tag` | Reserved; not selected by default; speed on `des0-ref-0` is **`UNRESOLVED`** | Not timed |
| **`sha-512:`** | Optional reserved `alg_tag` | Reserved; not selected by default; speed on `des0-ref-0` is **`UNRESOLVED`** | Not timed |

### 5.1 No unvetted `Qn` cryptographic hash

- Small `Qn_atom`s use **exact canonical bytes**, not hash-only equality.
- Hardware entropy (`RDRAND`/`RDSEED`) is used **strictly** for `Qcc` ephemeral keys/nonces and for non-secret local dynamic `Q(reuse)` tables (`arXiv:2612.15100`); it is **never** an input to `H_pub`.
- No ad-hoc or unvetted cryptographic hash is promoted into the `Qn` law. A new `alg_tag` requires a versioned `Qcc` review, a finite-bound profile entry, and a replay receipt.

### 5.2 M1 empirical basis (`des0-ref-0-m1-addendum.json`)

- 4 KB warm-cache read: **3254 ns**; buffered write: **3419 ns**; write + `sync_all()`: **1,442,320 ns**. Cold NVMe read remains **`UNRESOLVED`**.
- Same-run ADD baseline: **1 ns** (integer-ns resolution); no formal worst-case claim.
- `T_vram`: **`UNDECIDABLE (NO_CUDA_SDK)`** — `nvcc` absent, no `cudart*.dll`, no Python CUDA/OpenCL bindings, no SDK installed; `nvidia-smi` and driver `nvcuda.dll` visible. No VRAM copy was timed; `T_vram` remains **`UNRESOLVED`**.

## 6. Next theoretical queue

1. **`Theta_1`** — structural halting and the invariant `S_crit <= tau <= U`, including cleanup of the M1 `PASS1` `S = 158` work-step residual.
2. **`Theta_2`** — asymmetric tier `Price_tier` conjecture and `Q(reuse)` / `BLAKE3` phase transitions under explicit profile bounds.
3. **`Theta_3`** — finite simulation lemma linking L1 native machine-byte traces to the L2 law.
4. **Small-`n` automated conjecture / counterexample loop** — finite search over declared widths, tiers, budgets, and profile bindings; counterexamples are preserved as `FALSIFIED` receipts, never overwritten.

## 7. Compatibility statement

`des0.1` supersedes `des0` v0.1 only by adding this new versioned charter, the M1 canonical receipt, the empirical addendum, and the documentation links. All v0.1 artifacts and Qnv1 (`qnv1-archive`, `8230484d1660f67b7ce52e2b840a0a47cf294325`) remain byte-for-byte unchanged. Implementation language remains outside the conformance claim; the locked route is direct native L1 machine bytes with a minimal `G0` seed path.
