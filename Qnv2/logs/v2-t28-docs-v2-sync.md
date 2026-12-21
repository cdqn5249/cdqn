# V2-T28 — Sync docs/v2 with M17-PE32PLUS & BOC_Card_v1_SPEC / M18-BOC-CARD-V1 (docs-only, F19)

| Field | Value |
|---|---|
| Task | `V2-T28` |
| Status | Sealed |
| Baseline | `0daaf3dd214cc18e4315a4901efda6097c0c3729` (`HEAD == origin/main`) |
| Scope | Docs-only publication sync of `docs/v2/` with `M17-PE32PLUS` and `BOC_Card_v1_SPEC` / `M18-BOC-CARD-V1`; zero receipt/spec/lemma/runtime mutation. |
| Ledger | [`index.md`](index.md) |

## D(Session) / T260 gate (READ-ONLY)

- Preflight: `HEAD == origin/main == 0daaf3dd214cc18e4315a4901efda6097c0c3729`, clean tree before task.
- Frozen Qnv1 baseline unchanged: `qnv1-archive` -> `8230484d1660f67b7ce52e2b840a0a47cf294325`.
- DCC/BOC gate: docs-only publication sync under `des0-ref-0` (`uncalibrated`, `taint_strict=1`, `alg_tag=1:sha3-384`); no runtime/profile/receipt/lemma statement changed; `qnv1-archive` untouched.
- Step 0 read: `Qnv2/logs/CONTEXT_BOOT.md`, `Qnv2/logs/OPENCODE_RUNBOOK.md`, `Qnv2/logs/index.md`, `Qnv2/BOC_Card_v1_SPEC.md`, `Qnv2/logs/v2-t26-m17-pe32plus.md`, `Qnv2/logs/v2-t27-m18-boc-card-v1.md`, `docs/v2/index.md`, `docs/v2/des0_1.md`.

## Truth-source verification (before editing)

- `m17-pe32plus-sim.qrec4`: 6667 B; `sha3-384:4ca4499f4485fe342cc6f5ff6594ceee62bca68e0537a7820749600d75cddd8bff4f1fd397df87fe230a33983c4faa5f`; `sha-256:c10cd07fe7b6b335b62efc8cfc2804558aeb6514a36bf2c847ccbc940ca38759`; schema `des0.1/pe32sim-v1`; 19/19 pass (dep 13/13, pos 8/8, traps 5/5, gates 6/6, fc 6/6).
- `m18-boc-card-v1.qrec4`: 4741 B; `sha3-384:71da4075595cc3cc819936ec3336b082071bc555a1e0d02daee2c9f3e4628300f589f48f1953dd81d43f57c7f9e019fa`; `sha-256:4905b27a549dab789afbd24cb3f468d1e5ca6b7751f0e9fd14e46814c4b1eb02`; schema `des0.1/boccard-v1`; 25/25 pass (dep 14/14, map 2/2, modes 4/4, meet 9/9, DAG 1/1, gates 9/9, fc 6/6).
- Logs `v2-t26-m17-pe32plus.md` / `v2-t27-m18-boc-card-v1.md` corroborate all counts and obs-only bench medians.

## Changes

- `docs/v2/index.md`: extended active canonical index to `m4..m18` (m17 `pe32sim-v1` 6667 B, m18 `boccard-v1` 4741 B with exact `sha3-384`); added `BOC_Card_v1_SPEC.md` entry point; added M17/M18 quick facts; updated open list.
- `docs/v2/des0_1.md`: extended Qrecord v4 index to `m4..m18` with m17/m18 rows; added M17/M18 receipt bullets; added M17-PE32PLUS summary (second native L1 target, 1024 B minimal images, 19/19 pass, `P_gap: 1 -> 0` on 8-case subset over `R={ELF64-x86_64, PE32+-x86_64}`, obs-only Windows medians ~7.6-8.2 ms vs WSL2 ~170 ms, emit+validate ~18.2-18.7 us, `OBS-ONLY / UNCALIBRATED / EXCLUDED FROM H_pub`); added M18-BOC-CARD-V1 summary (`BOC_Card` promoted to `v1 LOCKED CONTRACT (M18-BOC-CARD-V1)` for `m18+`, pre-`m18` archive remains `TENTATIVE / UNFIXED`, 25/25 pass, `t_phys_proj` L1-only/uncalibrated/excluded from `H_pub`); updated open/unresolved list (`ARM64`/`Mach-O`/`RV64I`, physical calibration, `T_vram`, cold NVMe, `wifi_rtt_loss`, `M6-L3` T5 split remain open).
- `Qnv2/logs/index.md`: added V2-T28 row.
- `Qnv2/logs/CONTEXT_BOOT.md`: refreshed to post-V2-T28 state (<= 40 lines).

## Checks

- F19: no new glossary slugs and no new `{% include term.html %}` tags in changed docs.
- Link check: local repo blob/relative targets in changed docs resolve on disk; missing = 0.
- Zero new `.json`/`.qrec4`/`.py`/`.c`/`.wasm`/`.exe`; no edits to receipts, specs, `LEMMAS_DES0_1.md`, profiles, `src/*`, or `qnv1-archive`.
- `git diff --check` / staged `--check` EXIT=0; LF, UTF-8, no BOM.

## Scope / limits

- Docs-only sync. No global completeness claim; no general proof.
- `COVERED_DOMAIN`, `SIMEMP sufficiency only`, `uncalibrated`, `OBS-ONLY / excluded from H_pub`, and `P_gap: 1 -> 0` strictly scoped to the 8-case subset over `R = {ELF64-x86_64, PE32+-x86_64}`.
