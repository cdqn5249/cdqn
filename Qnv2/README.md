# Qnv2 — `des0` v0.1 Theory and Receipts (Language-Neutral)

Qnv2 begins after the frozen Qnv1 baseline. Qnv1 is sealed at annotated tag **`qnv1-archive`** on commit **`8230484d1660f67b7ce52e2b840a0a47cf294325`**; this directory is a **`CANDIDATE`** working hypothesis under **Axiom 13** and does not edit, normalize, or replace any Qnv1 file.

**Implementation language: `TBD / UNRESOLVED`.** This is a theory-and-receipts phase only. There is no Rust, Cargo, Python, C, or build artifact in `Qnv2/`; no implementation language is locked, and the single deterministic L2 verifier described by `des0` is deliberately language-neutral. `Wasm` is recorded only as the first portable target candidate, and `UDP`/`QUIC` only as the candidate network semantics replacing `HTTP`/`HTTPS` semantics.

## Contents

| Path | Purpose |
|---|---|
| [`CHARTER_DES0.md`](CHARTER_DES0.md) | Language-neutral `cdqn des0` v0.1 theory charter: IR-as-Law, L0–L4, six post-CMOS axes, two-role hashing, `Qn` datum, ~21-op L2 law, DCC profiles, temporal patterns, SIMEMP/BOC layers, concordance |
| [`profiles/des0-ref-0.json`](profiles/des0-ref-0.json) | Measured uncalibrated reference host profile `des0-ref-0`: i7-8565U / GTX 1050 Ti Max-Q, measured median/min/max and ratios, `T_vram`/`wifi_rtt_loss` unresolved |
| [`receipts/m0-des0-math-0.json`](receipts/m0-des0-math-0.json) | Canonical M0 receipt payload (1792 bytes UTF-8, no trailing newline) |
| [`receipts/community/README.md`](receipts/community/README.md) | Language-neutral community receipt schema and falsification rule |

## Recorded public hash

The canonical M0 receipt `receipts/m0-des0-math-0.json` is 1792 bytes and has:

```text
H_pub = sha-256:efc34e6ec67424daa24a4821dba3cf27154fc3c1b45a9ad929ce6c9a0d479b43
```

`H_pub` is deterministic SHA-256 over the canonical payload bytes with no random seed, timestamp, wall-time field, or local hardware state. Wall timings are deliberately excluded; the receipt is replayable.

## Status

- **Candidate, not frozen:** `cdqn des0` v0.1 is a CANDIDATE working hypothesis under Axiom 13, referencing `docs/simemp.md` v1.5.1 and `docs/boc.md` v0.4.8.
- **Qnv1 untouched:** `qnv1-archive` remains the final green Qnv1 baseline before Qnv2 work.
- **No code:** this directory intentionally contains no build files or source code.
- **Community receipts:** any language or host may submit according to `receipts/community/README.md`; the schema records `host_profile`, `verdict`, `semantic_check`, `cost_receipt`, and `lineage_ref`.
- **Unresolved:** verifier implementation language, `T_vram`, and `wifi_rtt_loss` remain explicitly unresolved.

GitHub Pages entry points for this material are published under [`docs/v2/`](../docs/v2/index.md).
