# CONTEXT_BOOT (Qnv2)

Truth-source-first. Verify `git rev-parse HEAD`, `git status -s`, read source/logs/receipts before claiming. F19.

## Current
- Baseline: `65ecd69` (V2-T13 sealed, pre-V2-T14). `qnv1-archive` frozen at `8230484` (`src/qnir` 134/134, `src/qnlangc` 348/348).
- Phase: Qnv2 `des0.1` (`des0-math-1`) theory/receipt building (language-neutral). No Wasm/C/Rust runtime or QnLang frontend locked; direct native L1 `ELF64` WSL2 verified (M3); `PE32+`/`ARM64`/`Mach-O`/`RV64I` later.
- Sealed receipts: M0 (`1792 B`, `sha-256:efc34e6e...`), M1 (`2470 B`, `sha-256:4389a98c...`), M2 (`23670 B`, `sha3-384:50c79129...`, 15/15, `Θ₂` 482/482 0 counterexamples), M3 (`3630 B`, `sha3-384:cff03361...`, 8/8 native ELF64 312–453 B), M4-L1 (`3456 B`, `sha3-384:064bb003...`, `L₁` 2508), M5-L2 (`5990 B`, `sha3-384:4616ec3d...`, `L₂` 3874), M6-L3 (`4335 B`, `sha3-384:0c84412b...`, `L₃` 1451), M7-L4 (`5373 B`, `sha3-384:2baa41a0...`, `L₄` 7386), M8-L5 (`4370 B`, `sha3-384:f5bdb1e7...`, `L₅` 131398, 0 failures), M9-L6 (`5545 B`, `sha3-384:7b98dbbd...`, `L₆` 228/228, 0 failures), M10-THETA1 (`13158 B`, `sha3-384:dcb60806...`, `Θ₁` 8977 cases/154189 checks, 0 failures).
- Lemma ladder (`Qnv2/LEMMAS_DES0_1.md`): `L₁–L₆` `RECEIPT_VERIFIED`; `Θ₁` `RECEIPT_VERIFIED (M10-THETA1; CONDITIONAL des0-ref-0; COVERED_DOMAIN finite composition)`; `Θ₂` `0_COUNTEREXAMPLES (M2)`; `Θ₃` sketched; `K₁` hypothesis. `BOC_Card` = `TENTATIVE / UNFIXED` (embedded `proof_card` L5 + `boc_card` L6; compatibility meet over `L₁–L₆` = `{sha3-384, uncalibrated, taint_strict, frame_cap_enforced, zero_uninit}`, 0 conflicts).
- Qrecord v2b (`V2-T13`, candidate): `L₆` text receipt `Qnv2/receipts/m9-l6-frame-bounds.qrecord` 1767 B vs JSON 5545 B (-68.13%; 147/147 leaves, frame round-trip `H=0`); grammar `Qnv2/Qrecord_v2b_SPEC.md` (scoped contract 2432 B; spec+receipt 7570 B; shared reuse required for efficiency; no compression).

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
- `Θ₃` finite simulation / `K₁` bounded hybrid DAG hypothesis (remains `HYPOTHESIS`); Qrecord v2b contract extension/amortization is a follow-up, not a locked format. `Θ₁` conditional over the declared finite composition domain only; no unconditional/global promotion.
