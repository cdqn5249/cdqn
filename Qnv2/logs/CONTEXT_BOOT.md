# CONTEXT_BOOT (Qnv2)

Truth-source-first. Verify `git rev-parse HEAD`, `git status -s`, read source/logs/receipts before claiming. F19.

## Current
- Baseline: `9fc61cb` (V2-T15 sealed, pre-next). `qnv1-archive` frozen at `8230484` (`src/qnir` 134/134, `src/qnlangc` 348/348).
- Phase: Qnv2 `des0.1` (`des0-math-1`) theory/receipt building (language-neutral). No Wasm/C/Rust runtime or QnLang frontend locked; direct native L1 `ELF64` WSL2 verified (M3); `PE32+`/`ARM64`/`Mach-O`/`RV64I` later.
- Sealed receipts (JSON canonical): M0 (`1792 B`), M1 (`2470 B`), M2 (`23670 B`), M3 (`3630 B`), M4-L1 (`3456 B`), M5-L2 (`5990 B`), M6-L3 (`4335 B`), M7-L4 (`5373 B`), M8-L5 (`4370 B`), M9-L6 (`5545 B`), M10-THETA1 (`13158 B`, `sha3-384:dcb60806...`, 8977 cases/154189 checks, 0 failures).
- Qrecord v2b candidate (lossless, no compression): L6 bespoke `m9-l6-frame-bounds.qrecord` (1767 B) + generic `m4..m8,m10` `.qrecord` files (3911/6441/4788/5826/4823/13624 B). V2-T15 redid verification from Qrecord: 7/7 decoded to sealed JSON bytes, 100 checks, 0 failures.
- Lemma ladder (`Qnv2/LEMMAS_DES0_1.md`): `L1-L6` `RECEIPT_VERIFIED`; `Theta1` `RECEIPT_VERIFIED (M10-THETA1; CONDITIONAL des0-ref-0; COVERED_DOMAIN finite composition)`; `Theta2` `0_COUNTEREXAMPLES (M2)`; `Theta3` sketched; `K1` hypothesis. `BOC_Card` = `TENTATIVE / UNFIXED`.
- Qrecord spec: `Qnv2/Qrecord_v2b_SPEC.md` (candidate; bespoke L6 + generic canonical-JSON envelope mode).

## Rules
- No global "completeness" (only `HOLE_FREE_CERT` / `COVERED_DOMAIN`); typed `UNRESOLVED/INCONCLUSIVE/BUDGET_EXHAUSTED/FALSIFIED` remain.
- `Qcc` `alg_tag`: `sha3-384:` Outer/KDF, `blake3:` local non-secret only, `sha-256:` interop; no unvetted `Qn` crypto hash.
- 4 obs-only diagnostic channels (`metrics`, `error`, `opt_in_trace`, `causal_event` logical epoch) never affect `H_pub`/`U`/`tau`/`S`/verdict.
- DCC: `P` authored at L4, qualified L1, read-only L3, enforced L2. Qnv1 frozen. F19 (no new glossary slugs/`{% include term.html %}`).
- Every future lemma task reads `Qnv2/LEMMAS_DES0_1.md` in Step 0 and asserts exact lemma ID/statement.

## Entrypoints
1. `Qnv2/README.md`, `Qnv2/CHARTER_DES0_1.md`, `Qnv2/QIR2_SPEC.md`, `Qnv2/LEMMAS_DES0_1.md`
2. `Qnv2/profiles/des0-ref-0*.json`, `Qnv2/receipts/`, `Qnv2/logs/index.md`
3. `Qnv2/logs/OPENCODE_RUNBOOK.md`, `docs/logs/OPENCODE_RUNBOOK.md` (Qnv1 frozen ref)
4. `docs/simemp.md`, `docs/boc.md`, `docs/qcc.md`

## Next (BOC)
- `Theta3` finite simulation / `K1` bounded hybrid DAG hypothesis (remains `HYPOTHESIS`); Qrecord v2b remains candidate (bespoke+generic modes verified for L1-L6,Theta1; no locked format). `Theta1` conditional finite-domain only.
