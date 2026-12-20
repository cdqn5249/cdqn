# CONTEXT_BOOT (Qnv2)

Truth-source-first. Verify `git rev-parse HEAD`, `git status -s`, read source/logs/receipts before claiming. F19.

## Current
- Baseline: `7f74dd2` (V2-T20 sealed, pre-V2-T21). `qnv1-archive` frozen at `8230484` (`src/qnir` 134/134, `src/qnlangc` 348/348).
- Phase: Qnv2 `des0.1` (`des0-math-1`) theory/receipt building (language-neutral). No Wasm/C/Rust runtime or QnLang frontend locked; direct native L1 `ELF64` WSL2 verified (M3/M11). `PE32+`/`ARM64`/`Mach-O`/`RV64I` later.
- Authoritative sealed JSON receipts (immutable archive): M0-M3 + M4-L1..M10-THETA1 (`m0..m10` JSON). M2/M3 JSON read-only historical cross-checks only.
- **Active canonical receipts (Qrecord v4, v4-only new):** `m4..m10` `*.qrec4` (V2-T18); `m11-theta3-sim.qrec4` (Theta3 SIMEMP/COVERED_DOMAIN); `m12-theta2-price-tier.qrec4` (Theta2, CONDITIONAL/COVERED_DOMAIN); `m13-k1-hybrid-dag.qrec4` (K1, CONDITIONAL/COVERED_DOMAIN, 4384 B, sha3-384:6449f4bbf38fcde989d87e39fd9d3ccb5754b118e266f84af8423d22ba6bfa2b1ee0a7edf1c42de62e1d2e84afad49cb). JSON immutable. **No new JSON receipts.**
- Lemma ladder (`Qnv2/LEMMAS_DES0_1.md`): `L1-L6` `RECEIPT_VERIFIED`; `Theta1/Theta2/K1` `RECEIPT_VERIFIED (CONDITIONAL des0-ref-0; COVERED_DOMAIN)`; `Theta3` `RECEIPT_VERIFIED (SIMEMP sufficiency only; COVERED_DOMAIN)`. `BOC_Card` = `TENTATIVE / UNFIXED`.

## Rules
- No global "completeness" (only `HOLE_FREE_CERT` / `COVERED_DOMAIN` / SIMEMP sufficiency only); typed `UNRESOLVED/INCONCLUSIVE/BUDGET_EXHAUSTED/FALSIFIED` remain.
- `Qcc` `alg_tag`: `sha3-384:` Outer/KDF, `blake3:` local non-secret only, `sha-256:` interop; no unvetted `Qn` crypto hash.
- 4 obs-only diagnostic channels (`metrics`, `error`, `opt_in_trace`, `causal_event` logical epoch) never affect `H_pub`/`U`/`tau`/`S`/verdict.
- DCC: `P` authored at L4, qualified L1, read-only L3, enforced L2. Qnv1 frozen. F19 (no new glossary slugs/`{% include term.html %}`).
- Every future lemma task reads `Qnv2/LEMMAS_DES0_1.md` in Step 0 and asserts exact lemma ID/statement.
- **Never overwrite committed receipt/candidate filenames in place.** Use versioned filenames (Axiom 13). New receipts: Qrecord v4 only.

## Entrypoints
1. `Qnv2/README.md`, `Qnv2/CHARTER_DES0_1.md`, `Qnv2/QIR2_SPEC.md`, `Qnv2/LEMMAS_DES0_1.md`
2. `Qnv2/profiles/des0-ref-0*.json`, `Qnv2/receipts/`, `Qnv2/logs/index.md`
3. `Qnv2/logs/OPENCODE_RUNBOOK.md`, `docs/logs/OPENCODE_RUNBOOK.md` (Qnv1 frozen ref)
4. `docs/simemp.md`, `docs/boc.md`, `docs/qcc.md`

## Next (BOC)
- QIR2-native `L1` bridge (profile-bound) or broader BOC coverage under des0-ref-0; keep all claims bounded (`COVERED_DOMAIN`/SIMEMP only). Keep v4 receipts as active canon; JSON immutable.
