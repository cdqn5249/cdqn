# CONTEXT_BOOT (Qnv2)

Truth-source-first. Verify `git rev-parse HEAD`, `git status -s`, read source/logs/receipts before claiming. F19.

## Current
- Baseline: `6b5542f` (V2-T18 sealed, pre-V2-T19). `qnv1-archive` frozen at `8230484` (`src/qnir` 134/134, `src/qnlangc` 348/348).
- Phase: Qnv2 `des0.1` (`des0-math-1`) theory/receipt building (language-neutral). No Wasm/C/Rust runtime or QnLang frontend locked; direct native L1 `ELF64` WSL2 verified (M3/M11). `PE32+`/`ARM64`/`Mach-O`/`RV64I` later.
- Authoritative sealed JSON receipts (immutable archive): M0-M3 + M4-L1 (`3456 B`), M5-L2 (`5990 B`), M6-L3 (`4335 B`), M7-L4 (`5373 B`), M8-L5 (`4370 B`), M9-L6 (`5545 B`), M10-THETA1 (`13158 B`, `sha3-384:dcb60806...`, 8977 cases/154189 checks, 0 failures). M3 JSON read-only historical cross-check only.
- **Active canonical receipts (Qrecord v4):** `m4..m10` `*.qrec4` direct positional (l1-v1..theta1-v1, V2-T18, H=0). `m11-theta3-sim.qrec4` (theta3-v1, V2-T19, 5097 B, sha3-384:f87bc1bb743b788980235022901c43ccf9190012610e239a27ee22f23e403e59440c727ac4b5ad6b77a30eec12197862) = Theta3 SIMEMP sufficiency only / COVERED_DOMAIN. JSON remains immutable archive. **No new JSON receipts.**
- Lemma ladder (`Qnv2/LEMMAS_DES0_1.md`): `L1-L6` `RECEIPT_VERIFIED`; `Theta1` `RECEIPT_VERIFIED (M10-THETA1; CONDITIONAL des0-ref-0; COVERED_DOMAIN)`; `Theta2` `0_COUNTEREXAMPLES (M2)`; `Theta3` `RECEIPT_VERIFIED (M11-THETA3; SIMEMP sufficiency only; COVERED_DOMAIN)`; `K1` hypothesis. `BOC_Card` = `TENTATIVE / UNFIXED`.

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
- `K1` bounded hybrid DAG (`HYPOTHESIS`) on `des0-ref-0` (SIMEMP/COVERED_DOMAIN only), or QIR2-native `L1` bridge (profile-bound). Keep v4 receipts as active canon; JSON immutable.
