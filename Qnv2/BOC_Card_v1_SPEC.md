# `BOC_Card` v1 Specification (Canonical Contract, `boccard-v1`)

| Field | Value |
|---|---|
| Status | `CANDIDATE` (Axiom 13) — locked v1 contract for future receipts `m18+` |
| Profile binding | `des0-ref-0` (`uncalibrated`, `taint_strict=1`, `alg_tag=1:sha3-384`) unless a receipt states otherwise |
| Schema tag | `boccard-v1` (Qrecord v4 `C|` row extension) |
| Scope | Single canonical, machine-checkable `BOC_Card` v1 contract. `COVERED_DOMAIN` / declared-outcome evidence only; no global completeness claim. |
| Compat | Pre-`m18` receipts are not rewritten. Historical `m8` `proof_card` and `m9` `boc_card` map losslessly into canonical `C|` row syntax as reference vectors. |

This spec locks the shape and semantics of the `BOC_Card` row. The `BOC_Card` status is promoted from `TENTATIVE / UNFIXED` (pre-`m18` free-form shape) to **`v1 LOCKED CONTRACT (M18-BOC-CARD-V1)`** for future receipts only; historical receipts (`m0..m17`) keep their exact bytes (Axiom 13). No lemma statement/status/receipt hash in `LEMMAS_DES0_1.md` is changed.

## 1. Canonical `C|` row (fixed positional columns)

Exactly **12** pipe-delimited columns (zero padding whitespace, no empty fields, zero `{ } " %` bytes):

```
C|<mode>|<target_id>|<family>|<dcc_req_kv>|<deps_csv>|<u_budget>|<tau_span>|<steps>|<space_bytes>|<t_phys_proj>|<outcome>
```

| # | field | allowed values / rule |
|---|---|---|
| 1 | `C` | literal row tag |
| 2 | `mode` | closed set `{build, check, find, compose}` |
| 3 | `target_id` | non-empty lemma/theorem/card target ID (`[A-Za-z0-9_.-]+`) |
| 4 | `family` | non-empty proof family tag (`[A-Za-z0-9_.-]+`) |
| 5 | `dcc_req_kv` | non-empty `key=value;key=value` requirements; every token has `=` and a non-empty key/value; no `|` or whitespace |
| 6 | `deps_csv` | `none` or comma-separated upstream IDs (`[A-Za-z0-9_.-]+`), no spaces |
| 7 | `u_budget` | non-negative decimal integer (`0` allowed) |
| 8 | `tau_span` | non-negative decimal integer, and `tau_span <= u_budget` |
| 9 | `steps` | non-negative decimal integer |
| 10 | `space_bytes` | non-negative decimal integer |
| 11 | `t_phys_proj` | closed set `{none, uncal_l1_excl}` — **never numeric; never wall-clock** |
| 12 | `outcome` | closed set `{COVERED_DOMAIN, HOLE_FREE_CERT, UNRESOLVED, INCONCLUSIVE, BUDGET_EXHAUSTED, FALSIFIED}` |

### Closed `mode` semantics

- `build`: construct/assemble a card-bound proof object for `target_id` under `dcc_req_kv`; must declare all `deps_csv`; emits `COVERED_DOMAIN` / `HOLE_FREE_CERT` only on declared finite domain.
- `check`: verify an existing proof object/receipt against `dcc_req_kv`, budgets, and outcome; no new construction.
- `find`: search a declared finite space for a proof/counterexample/card meeting `dcc_req_kv`; must terminate within `u_budget`/`tau_span`/`steps`, else typed `BUDGET_EXHAUSTED` / `UNRESOLVED`.
- `compose`: combine dependency cards via `deps_csv` under monotone meet of their `dcc_req_kv`; cycle or conflict => `REJECTION_BY_GATEWAY`.

Only `COVERED_DOMAIN` and `HOLE_FREE_CERT` are positive outcomes, and both remain bounded to the declared finite domain. `UNRESOLVED`, `INCONCLUSIVE`, `BUDGET_EXHAUSTED`, `FALSIFIED` are permanent typed outcomes where applicable. No global completeness claim is ever emitted.

## 2. Monotone `dcc_req` meet

`dcc_req_kv` is a finite partial lattice per key. Each key value has an explicit domain; `unset` (key absent) is the **top** element for that key:

- `meet(unset, x) = x`, `meet(x, unset) = x`
- `meet(x, x) = x` (idempotent)
- `meet(x, y)` for distinct non-unset values of the same key = `CONFLICT` (absorbing; meet with anything stays `CONFLICT`)
- `meet` is key-wise and therefore commutative and associative; a `CONFLICT` in any key makes the whole meet `CONFLICT`

A conflicting meet (`calibrated` vs `uncalibrated`, differing `alg_tag`, differing `taint_strict`, etc.) is **`REJECTION_BY_GATEWAY`** (fail-closed), never silently relaxed. Meeting a card's `dcc_req_kv` with the active profile `des0-ref-0` binding must yield the declared finite binding vector; an exact profile binding passes only when no key conflicts and the bound profile is satisfied. No calibration upgrade is claimed (`uncalibrated` stays `uncalibrated`).

## 3. `t_phys_proj` / wall-clock exclusion

`t_phys_proj` is strictly `none` or `uncal_l1_excl`. It denotes an `L1`-only physical projection that is **uncalibrated and excluded from `H_pub`**. Numeric nanoseconds/milliseconds/wall-clock values (e.g. `1234ns`) are forbidden in `C|` rows and inside `H_pub`; any numeric or wall-clock-valued `t_phys_proj` => `REJECTION_BY_GATEWAY`. Observation-only benchmark wall-clock numbers may appear only in `Qnv2/logs/*.md`, labelled `OBS-ONLY / UNCALIBRATED / EXCLUDED FROM H_pub`, never in canonical receipts or `H_pub`.

## 4. `deps` and acyclicity

- `deps_csv=none` means no upstream dependency.
- `deps_csv` must reference known/existing upstream IDs; a missing `deps` reference => `REJECTION_BY_GATEWAY`.
- The dependency graph over all cards must be acyclic; a dependency cycle (direct or transitive) => `REJECTION_BY_GATEWAY`.
- Declared ladder `L1..L6 -> Theta1 -> K1` is acyclic and resolves fully within the covered set.

## 5. Fail-closed validator rules (`REJECTION_BY_GATEWAY`)

Reject with typed reason and mutate no state/output when any of:
- wrong column count (not 12),
- unknown `mode` (outside `{build, check, find, compose}`),
- unknown `outcome` (outside the closed set),
- empty `target_id` / `family` / `dcc_req_kv`,
- missing `=` or empty key/value in `dcc_req_kv`,
- negative or non-integer `u_budget` / `tau_span` / `steps` / `space_bytes`, or `tau_span > u_budget`,
- `deps_csv` missing reference (unknown ID) or dependency cycle,
- conflicting `dcc_req` meet (`uncalibrated` vs `calibrated` etc.),
- `t_phys_proj` outside `{none, uncal_l1_excl}`, or any numeric/wall-clock `t_phys_proj` leak (e.g. `1234ns`),
- any `{ } " %` byte, trailing LF, CR, BOM, non-UTF-8, or bad `P|sha3-384` digest.

## 6. Backwards compatibility (non-mutating)

- Pre-`m18` receipts (including `m8` embedded `proof_card`, `m9` embedded `boc_card`, and `m10` tentative `dcc_req` meet evidence) are **historical bytes, untouched**. Their `C|` rows in `m8`/`m9`/`m10` are not rewritten.
- Reference mapping into canonical v1 `C|` syntax is lossless:
  - `m8` `proof_card` -> `C|check|L5|qcc_taint|alg_tag=sha3-384;calibration=uncalibrated;taint_strict=1|none|10|10|10|0|uncal_l1_excl|COVERED_DOMAIN`
  - `m9` `boc_card` -> `C|check|L6|frame_mem|alg_tag=sha3-384;calibration=uncalibrated;frame_cap_enforced=1;taint_strict=1;zero_uninit=1|none|2996|2996|598|64|uncal_l1_excl|COVERED_DOMAIN`
- `m18+` receipts MUST use this fixed-column `C|` row and `boccard-v1` schema; no free-form `dcc_req` maps.
- Existing `LEMMAS_DES0_1.md` lemma/theorem statuses and receipt hashes are unchanged; only the `BOC_Card` section status note points here.
