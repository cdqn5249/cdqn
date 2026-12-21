# CONTEXT_BOOT (Qnv2)

Truth-source-first. Verify `git rev-parse HEAD`, `git status -s`, read source/logs/receipts before claiming. F19.

## Current
- Baseline: `0daaf3d` (V2-T27 sealed, pre-V2-T28). `qnv1-archive` frozen at `8230484` (`src/qnir` 134/134, `src/qnlangc` 348/348).
- Phase: Qnv2 `des0.1` (`des0-math-1`) theory/receipt building (language-neutral). No Wasm/C/Rust runtime or QnLang frontend locked; direct native L1 verified: ELF64 x86-64 (M3/M11/M15 subset) + PE32+ x86-64 (M17 covered subset). `ARM64`/`Mach-O`/`RV64I` later.
- Authoritative sealed JSON receipts (immutable archive): M0-M3 + M4-L1..M10-THETA1 (`m0..m10` JSON). M2/M3 JSON read-only historical cross-checks only.
- **Active canonical receipts (Qrecord v4, v4-only new):** `m4..m10`; `m11` Theta3; `m12` Theta2; `m13` K1; `m14` RECON; `m15` QIR2EXT; `m16` BOCBENCH; `m17` PE32PLUS (6667 B, sha3-384:4ca4499f4485fe342cc6f5ff6594ceee62bca68e0537a7820749600d75cddd8bff4f1fd397df87fe230a33983c4faa5f); `m18-boc-card-v1.qrec4` (boccard-v1, 4741 B, sha3-384:71da4075595cc3cc819936ec3336b082071bc555a1e0d02daee2c9f3e4628300f589f48f1953dd81d43f57c7f9e019fa). JSON immutable. **No new JSON receipts.**
- Lemma ladder (`Qnv2/LEMMAS_DES0_1.md`): `L1-L6` `RECEIPT_VERIFIED`; `Theta1/Theta2/K1` `RECEIPT_VERIFIED (CONDITIONAL des0-ref-0; COVERED_DOMAIN)`; `Theta3` `RECEIPT_VERIFIED (SIMEMP sufficiency only; COVERED_DOMAIN)`. `BOC_Card` v1 locked for `m18+` (`Qnv2/BOC_Card_v1_SPEC.md`); pre-`m18` rows `TENTATIVE / UNFIXED` archive.
- Reconciliation: `Qnv2/QIR2_RECON_v1_1.md` (V2-T22, Axiom 13) canonicalizes 0..=22 opcode/cost/tier bindings; does not mutate QIR2_SPEC.md or old receipts.

## Rules
- No global "completeness" (only `HOLE_FREE_CERT` / `COVERED_DOMAIN` / SIMEMP sufficiency only); typed `UNRESOLVED/INCONCLUSIVE/BUDGET_EXHAUSTED/FALSIFIED` remain.
- `Qcc` `alg_tag`: `sha3-384:` Outer/KDF, `blake3:` local non-secret only, `sha-256:` interop; no unvetted `Qn` crypto hash.
- 4 obs-only diagnostic channels (`metrics`, `error`, `opt_in_trace`, `causal_event` logical epoch) never affect `H_pub`/`U`/`tau`/`S`/verdict. Wall-clock perf is OBS-ONLY/UNCALIBRATED and excluded from H_pub.
- DCC: `P` authored at L4, qualified L1, read-only L3, enforced L2. Qnv1 frozen. F19 (no new glossary slugs/`{% include term.html %}`).
- Every future lemma task reads `Qnv2/LEMMAS_DES0_1.md` in Step 0 and asserts exact lemma ID/statement.
- **Never overwrite committed receipt/candidate filenames in place.** Use versioned filenames (Axiom 13). New receipts: Qrecord v4 only.

## Entrypoints
1. `Qnv2/README.md`, `Qnv2/CHARTER_DES0_1.md`, `Qnv2/QIR2_SPEC.md`, `Qnv2/QIR2_RECON_v1_1.md`, `Qnv2/LEMMAS_DES0_1.md`, `Qnv2/BOC_Card_v1_SPEC.md`
2. `Qnv2/profiles/des0-ref-0*.json`, `Qnv2/receipts/`, `Qnv2/logs/index.md`
3. `Qnv2/logs/OPENCODE_RUNBOOK.md`, `docs/logs/OPENCODE_RUNBOOK.md` (Qnv1 frozen ref)
4. `docs/v2/index.md`, `docs/v2/des0_1.md`, `docs/simemp.md`, `docs/boc.md`, `docs/qcc.md`

## Next (BOC)
- Docs/v2 now reflects M17/M18; build future `m18+` cards/receipts against `BOC_Card_v1_SPEC.md` (`boccard-v1` fixed `C|` row); broaden PE32+ coverage / QIR2-native `L1` bridge under des0-ref-0. Keep claims bounded (`COVERED_DOMAIN`/SIMEMP only); `P_gap: 1 -> 0` only on the 8-case subset over `R={ELF64-x86_64, PE32+-x86_64}`. `t_phys_proj` excluded from H_pub.
