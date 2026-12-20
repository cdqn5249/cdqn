# V2-T14 — M10-THETA1: `Θ₁` Composition from `L₁–L₆` + `BOC_Card` Compatibility Meet

| Field | Value |
|---|---|
| Task | `V2-T14` |
| Status | Sealed |
| Baseline | `65ecd69673a945caabff117ea6989fd9b0cd7b4a` (`HEAD == origin/main`) |
| Scope | Docs/receipts only; persist M10-THETA1 `Θ₁` composition receipt, verify sealed `L₁–L₆` receipts + tentative `BOC_Card` compatibility meet, promote `Θ₁`, and sync logs/boot/README/docs |
| Ledger | [`index.md`](index.md) |

## D(Session) / lineage / dependency gate (T260)

- Preflight: `HEAD == origin/main == 65ecd69673a945caabff117ea6989fd9b0cd7b4a`, clean tree (`git status -s` empty).
- Frozen Qnv1 baseline: `qnv1-archive` annotated tag object `496b57d958387369c0814b4c3205f173909f41ac`; target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` (unchanged).
- Qnv1 parity files frozen/untouched (`src/qnir/tests/t259_dcc_profile_parity.rs`, `src/qnlangc/tests/dcc_profile.rs`).
- Governing profile: `des0-ref-0` (`uncalibrated`, `alg_tag=1:sha3-384`, `taint_strict=1`, `frame_cap_enforced`, `zero_uninit`).
- DCC gate checked fields: `U_max`, `s_rem`, `seal_reserve`, `W_gate`, `taint`, `epoch`, `valid_until_epoch`, `breaker`, `d(t,t,hold)=0`, `alg_tag`; profile binding plus upstream sealed receipts and `BOC_Card` status recorded.
- Upstream artifacts consumed: `Qnv2/LEMMAS_DES0_1.md`, `Qnv2/CHARTER_DES0_1.md`, `Qnv2/QIR2_SPEC.md`, sealed `Qnv2/receipts/m4-l1-rep-closure.json` through `m9-l6-frame-bounds.json`, `Qnv2/profiles/des0-ref-0*.json`, `docs/boc.md` v0.4.8, `docs/simemp.md` v1.5.1.
- Downstream artifacts affected: M10-THETA1 canonical composition receipt, `Θ₁` status/evidence in `LEMMAS_DES0_1.md`, future `Θ₃` finite simulation and `K₁` bounded hybrid DAG hypothesis (`K₁` remains `HYPOTHESIS`). `BOC_Card` remains `TENTATIVE / UNFIXED`.

## Step-0 lemma assertion

- Read `Qnv2/LEMMAS_DES0_1.md` lines 118–122 directly at baseline. Exact committed ID: `Θ₁ — Structural Halting, `S_crit <= tau <= U`, Frame & Taint Safety`.
- Exact committed status at baseline: `SKETCHED (L₁–L₆ RECEIPT_VERIFIED; ready for M10-THETA1)`.
- Exact committed dependency list: `L1, L2, L3, L4, L5, L6`.
- Exact committed statement (preserved verbatim, not rewritten): `Claim (sketch): for a validated program under finite budgets and fail-closed rules, execution halts by strict budget decrement and satisfies `S_crit <= tau <= U`, with frame/taint safety preserved.`
- Only status/evidence/scope were promoted after the probe; the statement text was not changed. `BOC_Card` remains `TENTATIVE / UNFIXED`; no new glossary slug or `{% include term.html %}` tag was added.

## Changed artifacts (7 allowlisted files)

- Created `Qnv2/receipts/m10-theta1-composition.json` — canonical M10-THETA1 `Θ₁` composition receipt (13158 bytes UTF-8, LF, no BOM, no trailing newline).
- Created `Qnv2/logs/v2-t14-theta1-composition.md` — this task log.
- Edited `Qnv2/LEMMAS_DES0_1.md` — promoted `Θ₁` status, added receipt/hashes, `COVERED_DOMAIN`, and conditional scope; statement unchanged.
- Edited `Qnv2/logs/index.md` — appended `V2-T14` row and receipt lineage line.
- Edited `Qnv2/logs/CONTEXT_BOOT.md` — refreshed baseline/phase/sealed receipts/lemma ladder/next, `26` lines (`<= 40`).
- Edited `Qnv2/README.md` — added M10-THETA1 receipt row, public hashes, and results status.
- Edited `docs/v2/des0_1.md` — updated `Θ₁` ladder status, added M10-THETA1 summary/hashes, refreshed next queue.

No other files were touched; sealed JSON receipts, charters, profiles, and Qnv1 files are byte-for-byte unchanged.

## Isolated probe (persisted receipt source)

- Probe location: `$env:TEMP\opencode\cdqn_des0_theta1_probe\` (temporary; deleted after use). Pure Python 3 stdlib, exact integers, no floating point, no wall clock in canonical payload, no source/build/runtime additions; `C:\cdqn` read-only during the probe.
- Step 0 checks: exact Θ₁ heading, depends list, and verbatim claim present in `Qnv2/LEMMAS_DES0_1.md` (`4` checks).
- Dependency verification: `6/6` sealed `m4`–`m9` JSON receipts checked byte-exact against expected length and `sha3-384` + `sha-256`, UTF-8/LF/no BOM/no trailing newline, canonical minified re-encode byte-equal (`42` checks); all six are `RECEIPT_VERIFIED`.
- `BOC_Card` compatibility meet: `L₁–L₄` index-summary requirements from immutable receipts, `L₅` embedded `proof_card`, `L₆` embedded `boc_card`; meet = `{alg_tag: sha3-384, calibration: uncalibrated, taint_strict: true, frame_cap_enforced: true, zero_uninit: true}` (`5` keys, `15` card pairs, `0` pairwise conflicts, `0` merge conflicts, `0` unsatisfied embedded deps, both embedded `deps=[]`); `t_phys_proj` identical (`uncalibrated (L1-only, excluded from H_pub)`) and excluded from `H_pub`; L6 `mode=check`; `boc_card_status = TENTATIVE / UNFIXED`; finite binding sweep `64` vectors over `{alg_tag∈{sha3-384,sha-256,blake3,sha3-512}, calibration∈{uncalibrated,calibrated}, taint_strict, frame_cap_enforced, zero_uninit}`, `1` admissible / `63` rejected; `des0-ref-0` binding satisfies the meet (grounded in profile + `QIR2_SPEC.md`).
- Serial trace sweep: all `2801` traces of length `0..4` over `7`-symbol runtime alphabet `{ADD, DIV_EUC, MOVE_D_GT_0, BR, AND, ALLOC_FRAME, ALLOC_FRAME_M9_COST}` followed by zero-cost `HALT`; `2801` exact-budget runs all halt with `u_rem=0, s_rem=0` and `S_crit<=tau<=U` (`13539` executed steps incl. `HALT`); `2800` one-unit `u_rem` deficit runs and `2800` one-unit `s_rem` deficit runs all end in typed `E_BUDGET_EXHAUSTED` without overspend (`8401` runs total).
- Fork-join sweep: all `400` ordered pairs over `20` runtime descriptors (`19` M7-L4 runtime ops + M9-cost `ALLOC_FRAME` variant) preserve `S_crit<=tau<=U` with `U=U_A+U_B`, `tau=max(tau_A,tau_B)`, `S_crit=max(S_A,S_B)`.
- Atomic boundary sweep: `64` cases = `20` runtime descriptors × `{exact boundary OK, u_rem shortfall, s_rem shortfall}` + `4` zero-cost static/hold/terminal descriptors admitted at zero budgets with no state change.
- Composed witness programs (`3`):
  - All-lemma witness (`L₁–L₆`): ADD `u8` 200+55, MUL 15*17, `DIV_EUC` 14=3*4+2, `ALLOC_FRAME` 8/8 zero-init, `STORE`/`LOAD` 16-bit at offset 2 = `0x1234`, branchless secret-tainted select, `MOVE` L1→DRAM cost 158, same-tier `HOLD` zero-cost, `DROP`, `HALT`; final `U=tau=186`, `S_crit=13`, `u_rem=29814`, `s_rem=37`, `seal_reserve=800`, `taint_out=Secret`, `14` zero-uninit checks, halted.
  - Branchless non-interference pair: identical trace signature and memory offsets for `cond=0`/`cond=1`, `taint_out=Secret`, distinct results `[52, 18]` (`0x34`, `0x12`).
  - Parallel join: branch A `(U,tau,S_crit)=(7,7,2)`, branch B `(15,15,4)`, join `(22,15,4)` satisfying `S_crit<=tau<=U`.
- Fail-closed composition: `22` cases covering `E_BUDGET_EXHAUSTED` (work/step/move/alloc), `E_WIDTH_OVERFLOW`, `E_INPUT_OUT_OF_RANGE`, `E_DIV_ZERO`, `E_DIV_EUC_WITNESS`, `E_INVALID_MOVE_MODE`, `E_INVALID_SYNC_TARGET`, `E_TIER_MISMATCH`, `E_UNKNOWN_TIER`, `E_TAINT_BR`, `E_TAINT_SECRET_ADDR`, `E_FRAME_OOB` (negative and partial-tail), `E_ALLOC_BOUNDS`, `E_FRAME_CAP_EXCEEDED`, `E_USE_AFTER_FREE`, `E_DOUBLE_FREE`, `E_INVALID_FID`; every reject preserves state and `seal_reserve=800` and obeys the invariant.
- Diagnostics/replay: witness canonical result bytes with diagnostics off vs on are identical (`TRACE_OFF == TRACE_ON`), hashes identical; diagnostics channels `metrics`, `error`, `opt_in_trace`, `causal_event`; `causal_event` uses logical epoch `0` only; zero wall clock in `H_pub`.
- Recorded discrepancy (not reconciled): `M9-L6` `alloc_base=8, L1=4` (ALLOC cost `12`) vs `M7-L4` `ALLOC_FRAME=1` / `L1=3`; both positive costs keep `S_crit<=tau<=U` and strict decrement (`2` checks).

## Results

```text
M10-THETA1 receipt: Qnv2/receipts/m10-theta1-composition.json
schema = des0.1/m10-theta1-receipt-v1
status = RECEIPT_VERIFIED (conditional des0-ref-0; COVERED_DOMAIN finite composition)
profile = des0-ref-0 (uncalibrated, alg_tag=sha3-384)
depends_on = L1, L2, L3, L4, L5, L6
totals = 8977 cases / 154189 checks / 0 failures
```

Check breakdown: `step0_lemma 4`, `dependency_receipts 42`, `compatibility_meet 122`, `serial_trace_sweep 151618`, `fork_join_sweep 2001`, `atomic_boundary 188`, `witness 101`, `non_interference 7`, `fork_join_witness 7`, `fail_closed 88`, `diagnostics_replay 9`, `discrepancy 2` = `154189` checks, `0` failures.

Case breakdown: `atomic_boundary_cases 64`, `compatibility_finite_bindings 64`, `compatibility_pairs 15`, `dependency_receipts 6`, `diagnostics_replay_pairs 1`, `fail_closed_cases 22`, `fork_join_pairs 400`, `non_interference_pairs 1`, `serial_runs 8401`, `witness_programs 3` = `8977` cases.

No global completeness or unconditional promotion is claimed; result is conditional `COVERED_DOMAIN` under `des0-ref-0` over the declared finite domain only.

## Hashes (verified)

```text
Qnv2/receipts/m10-theta1-composition.json = 13158 bytes, UTF-8, LF, no BOM, no trailing newline, `python -m json.tool` EXIT=0
full-file sha3-384 = sha3-384:dcb60806e259136aab920583f322088e2cde28418a942a5274ac5ef5f4cd18798bfea848fcb1507f03d16d9d915aad04
full-file sha-256 = sha-256:3b76235da13b39cf025ee468f6c6b3e2d088703ebd7d8df7a1266067559bfdde
```

Composed witness trace replay (`TRACE_OFF == TRACE_ON`):

```text
sha3-384 trace = sha3-384:26fc7713be4abb1f9adc8b67dc19e74b0264805ce87ec488c7a51f7a0254e82d5f4bb3d9f0b2e5d25626f589f12cccc3
sha-256  trace = sha-256:960db2c226506e5bb9d96bdc8877fd71705fe15710de287d28ca92c24a47e5b2
```

Sealed dependency receipts re-verified unchanged: `m4-l1-rep-closure.json` 3456 B, `m5-l2-div-euc.json` 5990 B, `m6-l3-move-hold.json` 4335 B, `m7-l4-work-span.json` 5373 B, `m8-l5-qcc-taint.json` 4370 B, `m9-l6-frame-bounds.json` 5545 B (all canonical, exact `sha3-384`/`sha-256` matches).

## Verification

- Receipt byte checks: UTF-8, LF only, no BOM, no trailing newline; canonical sorted-key minified re-encode matches raw bytes; `python -m json.tool` EXIT=0; sha3-384/sha-256 re-verified above.
- Probe determinism: two independent from-scratch Python runs produced byte-identical receipts (len `13158`, SHA-256 `3b7623…fdde`, SHA-384 `dcb608…ad04`); internal second build also byte-identical.
- No probe temp files in repo; `C:\cdqn` was read-only during probe; temporary probe directory deleted after verification.
- `Qnv2/logs/CONTEXT_BOOT.md` = `26` lines (`<= 40`).
- `git diff --check` EXIT=0 (pre-stage and staged); `git status -s -uall` shows only the 7 allowlisted files before commit.
- Post-push checks to run at seal: `git fetch origin --tags`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD == origin/main`; `qnv1-archive` target commit `8230484d1660f67b7ce52e2b840a0a47cf294325` unchanged; `git status -s` empty.
