# CONTEXT_BOOT (Qnv2)

Truth-source-first. Verify `git rev-parse HEAD`, `git status -s`, read source/logs/receipts before claiming. F19.

## Current
- Baseline: `40a0f7c` (V2-T09 sealed, pre-V2-T10). `qnv1-archive` frozen at `8230484` (`src/qnir` 134/134, `src/qnlangc` 348/348).
- Phase: Qnv2 `des0.1` (`des0-math-1`) theory/receipt building (language-neutral). No Wasm/C/Rust runtime or QnLang frontend locked; direct native L1 `ELF64` WSL2 verified (M3); `PE32+`/`ARM64`/`Mach-O`/`RV64I` later.
- Sealed receipts: M0 (`1792 B`, `sha-256:efc34e6e...`), M1 (`2470 B`, `sha-256:4389a98c...`), M2 (`23670 B`, `sha3-384:50c79129...`, 15/15, `Θ₂` 482/482 0 counterexamples), M3 (`3630 B`, `sha3-384:cff03361...`, 8/8 native ELF64 312–453 B), M4-L1 (`3456 B`, `sha3-384:064bb003...`, `L₁` 2508), M5-L2 (`5990 B`, `sha3-384:4616ec3d...`, `L₂` 3874), M6-L3 (`4335 B`, `sha3-384:0c84412b...`, `L₃` 1451), M7-L4 (`5373 B`, `sha3-384:2baa41a0...`, `L₄` 7386, 0 failures).
- Lemma ladder (`Qnv2/LEMMAS_DES0_1.md`): `L₁`,`L₂`,`L₃`,`L₄` `RECEIPT_VERIFIED`; `L₅`,`L₆` `PENDING_LEMMA_RECEIPT`; `Θ₁` sketched; `Θ₂` `0_COUNTEREXAMPLES (M2)`; `Θ₃` sketched; `K₁` hypothesis.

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
- Isolated lemma receipts `L₅` → `L₆` (start `M8-L5`: Lemma `L₅` `Qcc` §5 Constant-Time Taint Non-Leakage) → prove `Θ₁` → `Θ₃` / L1 safety & ABI contracts.
