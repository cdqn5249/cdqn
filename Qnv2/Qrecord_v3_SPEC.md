# Qrecord v3 ? Canonical Self-Describing Record (REJECTED_EXPERIMENT)

Status `REJECTED_EXPERIMENT` (Axiom 13; kept immutable for audit only; do not use as canonical replacement).

> **V2-T17 audit notice (forward-corrective, no rewrite of v3 bytes):** Qrecord v3 was JSON-isomorphic and token-proxy lower (31.74%-42.12%) but was **larger in bytes than canonical-minified JSON on 6/7 receipts** (m4 +4.5%, m5 +2.7%, m6 +1.2%, m7 -0.6%, m8 +0.5%, m9 +1.0%, m10 +3.9%). V2-T16 also overwrote `.qrecord` filenames in place, creating stale-hash references (Axiom-13/process defect). Authoritative receipts remain `m0..m10` sealed JSON. Future Qrecord work must use versioned filenames and beat minified JSON on bytes for the target receipts, or be schema-referenced/compact by a different proven design.

Original status/context: `CANDIDATE` (Axiom 13). Scope of this task: `L1-L6, Theta1` (`m4`-`m10` receipts). No locked serialization, no global completeness claim, no compression algorithm/tool. Goal: a real, token-efficient replacement format for JSON receipts for AI-agent read/write (agent<->agent, agent<->user via exposer/contract), while remaining JSON-isomorphic.

## Goals
- JSON-isomorphic: represents the same JSON value model (object, array, string, number, bool, null). Round-trip must be exact: `decode(encode(obj)) == obj` and `canon_json(decode(file)) == canon_json(source_json)`.
- Self-describing: no external codebook / no per-field contract mapping required to decode.
- Token-efficient for AI agents: minimal punctuation/quoting, indentation-based structure, inline scalar arrays/objects where small.
- Deterministic canonical formatting: stable key order (source JSON key order preserved; our receipts are canonical-sorted JSON), stable scalar rendering, UTF-8 LF no BOM no trailing newline.

## Non-goals / honesty
- Not compression. Bytes may be slightly larger than minified JSON due to indentation/newlines.
- Not a replacement of sealed JSON hash references in existing logs; sealed JSON receipts remain immutable artifacts. Qrecord v3 is the candidate working/agent-facing form with isomorphism tests against sealed JSON.

## Grammar (v3)

File = one root value block.

### Scalars
- `null`, `true`, `false`
- numbers: JSON-decimal form (`-?(0|[1-9]\d*)(\.\d+)?([eE][+-]?\d+)?`)
- strings:
  - unquoted if safe: non-empty, no whitespace/control, no `" \ [ ] { } ,`, no `: ` sequence, not `-`, not reserved (`true|false|null`), not number-like. (Allows `:`, `/`, `.`, `-`, `_`, `@`, `%`, `+`, `=`, `<`, `>`, `*`, `#`, `?`, `~`, `|`, `$`, `&`, `(`, `)`, `!` as in receipts.)
  - otherwise JSON-quoted string (`"..."`, JSON escapes).

### Objects
- Block form (default):
  - `key: <scalar>` for scalar values
  - `key: <inline-array|inline-object>` for small all-scalar containers
  - `key:` then nested block indented +2 spaces
- Keys are safe unquoted tokens by same safe rule (must not contain `: ` and must not end with `:`); quoted JSON key only if unsafe (not used in current receipts).
- Key order preserved as encountered.

### Arrays
- Block form:
  - `- <scalar>`
  - `- <inline-array|inline-object>`
  - `-` then nested block indented +2 spaces
  - `- key: ...` object-item shorthand (first field on dash line; remaining fields indented +2 under item)
- Inline form for all-scalar arrays: `[v1, v2, ...]` (single line) when compact.
- Inline form for small all-scalar objects: `{k: v, ...}` (single line) when compact.

### Determinism
- 2-space indentation.
- Exactly one space after `:` and after `-`.
- No trailing spaces, no trailing newline, LF only.
- Inline container used only when all children scalar and rendered length <= 140 chars.

## Verification (isomorphism test)
For each receipt:
1. `obj = parse(sealed.json)`
2. `q = encode_v3(obj)`; write `.qrecord`
3. `obj2 = decode_v3(q)`
4. assert `obj2 == obj`
5. assert `canonical_json(obj2) == canonical_json(obj) == sealed_json_bytes` (where sealed JSON is canonical-minified)
6. re-run receipt invariant tests on `obj2` (`all_pass`, no nonzero failures, replay hash equality, schema-specific totals/status)
7. report bytes/tokens.

## Measured result (V2-T16, L1-L6 + Theta1)
Token proxy = regex tokens (`[A-Za-z0-9_]+|[^\sA-Za-z0-9_]`), measured over canonical-minified JSON vs Qrecord v3 text:

| Receipt | JSON B | QRv3 B | JSON tok | QRv3 tok | Tok reduction | Isomorphic | Checks |
|---|---:|---:|---:|---:|---:|:---:|---:|
| L1 m4 | 3456 | 3610 | 1327 | 847 | 36.17% | yes | 10 |
| L2 m5 | 5990 | 6149 | 2085 | 1398 | 32.95% | yes | 10 |
| L3 m6 | 4335 | 4385 | 1427 | 974 | 31.74% | yes | 10 |
| L4 m7 | 5373 | 5342 | 1874 | 1209 | 35.49% | yes | 10 |
| L5 m8 | 4370 | 4394 | 1203 | 775 | 35.58% | yes | 10 |
| L6 m9 | 5545 | 5601 | 1757 | 1142 | 35.00% | yes | 12 |
| Theta1 m10 | 13158 | 13668 | 3682 | 2131 | 42.12% | yes | 17 |

Total: 79 checks, 0 failures. All isomorphic to sealed JSON.
