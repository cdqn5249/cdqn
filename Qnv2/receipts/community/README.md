# Community Receipts — `des0` (Language-Neutral)

This directory defines the language-neutral submission schema for independent `des0` receipts. Any implementation language, runtime, or host is eligible; no language is assumed or required. A submission is data, not a patch to `Qnv2/`.

## Schema

A community receipt is a UTF-8 JSON object with these required top-level fields:

| Field | Type | Meaning |
|---|---|---|
| `schema` | string | `des0-math-0/community-receipt-v1` |
| `host_profile` | object or string ref | Measured host profile (inline object, or a reference to a profile such as `Qnv2/profiles/des0-ref-0.json` plus any local overrides). Must record CPU/OS/memory/accelerator/tooling as observed, calibration status, and unresolved items honestly. |
| `verdict` | enum | Exactly one of `SUCCESS`, `FAILURE`, `UNDECIDABLE`. |
| `semantic_check` | object | Exact semantic channel: canonical payload byte length, SHA-256 of canonical payload bytes, whether it matches the recorded `H_pub` (`efc34e6ec67424daa24a4821dba3cf27154fc3c1b45a9ad929ce6c9a0d479b43`), and per-case results. No random seed, timestamp, or wall time may enter the canonical payload. |
| `cost_receipt` | object | One-sided cost channel: declared profile costs, measured median/min/max and ratios where available, and the bound checks (`pass`/`fail` per bound). Wall timings are evidence only and are excluded from semantic `H_pub`. |
| `lineage_ref` | object | Boundary-only lineage: `qnv1_archive_commit` (`8230484d1660f67b7ce52e2b840a0a47cf294325`), `qnv1_archive_tag` (`qnv1-archive`), `des0_version` (`0.1`), and `m0_receipt_h_pub` (`efc34e6ec67424daa24a4821dba3cf27154fc3c1b45a9ad929ce6c9a0d479b43`). |

Recommended additional fields: `submitted_at` (metadata only, excluded from `H_pub`), `implementation` (language/version, free-form), `notes`, and `replay` (commands or procedure). Additional fields must not alter the canonical M0 payload or its hash.

### Verdicts

- `SUCCESS` — every canonical case reproduces the exact semantic result and `H_pub`, and all one-sided cost-bound checks pass.
- `FAILURE` — at least one semantic or cost-bound check is violated and the violation is reproducible.
- `UNDECIDABLE` — the host or harness cannot establish a required check (for example missing admin access, missing hardware entropy source, or unresolved measurement); the receipt must state what could not be decided.

A submission must never upgrade `FAILURE` or `UNDECIDABLE` to `SUCCESS`, hide a skipped test, or replace an exact check with a statistical approximation.

## Falsification rule

A community receipt is **falsified** if any of the following holds:

1. **Semantic mismatch:** its canonical payload bytes or `H_pub` differ from the recorded canonical M0 receipt `H_pub` (`efc34e6ec67424daa24a4821dba3cf27154fc3c1b45a9ad929ce6c9a0d479b43`), or it includes random, timestamp, or wall-time data in the semantic payload.
2. **Case mismatch:** any PASS or FAIL-CLOSED case outcome or exact state tuple disagrees with the canonical M0 receipt (including mutation of the `qn_move` accumulation rule: `move_delta` must be added to prior `u_work` and `tau_span`, never reset).
3. **Cost-bound violation:** an observed measurement contradicts the receipt's declared one-sided bound, or a declared profile cost is misrepresented relative to the declared `host_profile`.
4. **Profile/method misrepresentation:** the host profile, calibration status, unresolved fields, or measured units are misstated, or wall timings are presented as semantic proof.
5. **Lineage failure:** the required `qnv1-archive` commit/tag or M0 `H_pub` lineage reference is absent or wrong.
6. **Irreproducibility:** an independent replay following the receipt's stated procedure contradicts the claimed verdict without an acknowledged `UNDECIDABLE` explanation.

Falsification is language-neutral: the canonical bytes and the declared checks are the arbiter. Disputed receipts should be reported with the exact payload bytes, host profile, and replay procedure so an independent party can decide between `SUCCESS`, `FAILURE`, and `UNDECIDABLE`.

## Minimal illustration

```json
{
  "schema": "des0-math-0/community-receipt-v1",
  "host_profile": "Qnv2/profiles/des0-ref-0.json",
  "verdict": "SUCCESS",
  "semantic_check": {
    "canonical_payload_bytes": 1792,
    "canonical_payload_sha256": "efc34e6ec67424daa24a4821dba3cf27154fc3c1b45a9ad929ce6c9a0d479b43",
    "h_pub_match": true,
    "cases": {"total": 9, "pass": 9, "fail": 0}
  },
  "cost_receipt": {
    "bounds_checked": true,
    "wall_ms_included_in_h_pub": false
  },
  "lineage_ref": {
    "qnv1_archive_tag": "qnv1-archive",
    "qnv1_archive_commit": "8230484d1660f67b7ce52e2b840a0a47cf294325",
    "des0_version": "0.1",
    "m0_receipt_h_pub": "efc34e6ec67424daa24a4821dba3cf27154fc3c1b45a9ad929ce6c9a0d479b43"
  }
}
```

The illustration is a schema example only; a real submission must carry its own measured `host_profile`, `cost_receipt`, and evidence.
