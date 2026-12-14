---
layout: page
title: QnIR T202 O(1) key_bnd tail check (sorted-pairs maximum)
description: Table key_bnd enforcement at every container boundary is now the single O(1) tail comparison (maximum key = last pair of the strictly-ascending canonical sequence) in both artifacts, discharging the draft.36.7 open cost-domain item with verdicts, P2 bytes, charges, and digests unchanged; src/qnir 120/120
nav_exclude: true
---

# T202 — O(1) `key_bnd` tail check

- Date: 2026-12-15.
- Baseline: `812bf82cdaf20ef767442a48fa55334bf7b08b0e` (`main == origin/main`, clean; T201 sealed).
- Scope (Tier-1 / F19 strict): `src/qnir/src/interp.rs` (one line), `src/qnir-py/qnir_ref.py` (one line), new `src/qnir/tests/t202_keybnd_o1.rs`, new `src/qnir/tests/fixtures/t202_*.cbor.b64` (3 fixtures), `docs/qnir_calls.md` (draft.36.11), this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden untouched: `src/qnlangc*`, `docs/qnlang*`, `docs/qnir_containers.md`, `docs/qnir_goldens.md`, `docs/index.md`, glossary. **Stopped uncommitted for review.**
- Pre-read (linchpin lineage): draft.36.7 amendment text (the open item), AiReview v0.8 Q-4 (lines 187–191: constrain statically to `2^64-1` **or** specify an O(1) metadata mechanism), receipts t148 (convention specified), t149 (boundary moves implemented; `key_bnd` checked by scan), t188 (intra-frame edges through the same check; residual recorded), T184 docs-reconcile commit `465f879` (no standalone receipt exists), `containers.rs`/`Container` (Rust+Python) mutators, `canonical_bytes`, and every `check_container_sig` call site.

## Design (Option 1 from preflight; Options 2a/2b rejected there)

- **The sorted tail is the metadata.** Container `pairs` are strictly ascending by construction at every mutation site in both artifacts: array `set_index` overwrites in place or contiguously appends (`idx == len` is the largest key); table `set_key` binary-inserts; `batch` validates strictly-ascending unique items then inserts in order; `clone`/COW copies preserve order; `put_container` registers whole instances without content change. Therefore `max_key = pairs.last().0` (empty table: no tail, passes), and the table branch of `check_container_sig`/`_check_container_sig` becomes that single comparison — verdict-identical to the former `any(k > key_bnd)` scan on every reachable instance. No new field, no mutator changes, no serialization surface: `canonical_bytes` (P2) is untouched, so P1/E/trace-root cannot move.
- **Why not a maintained `key_max` field:** it would need syncing across clone + three mutators × two languages to store a value the sorted tail already encodes — pure divergence risk for zero semantic gain. The tail *is* the O(1) metadata mechanism Q-4 asked for.
- **Why not the alternatives (preflight):** statically constraining `key_bnd = 2^64-1` would break typed-key programs qnlangc emits today and convert runtime rejections to decode rejections; an O(len) charge surcharge would violate §7.5's static cost domain (charges are pure functions of declared bounds, never runtime len) and move every K/C digest.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Baseline verify `812bf82` clean + pre-reads (draft.36.7 open item, Q-4, t148/t149/t188 receipts, both `check_container_sig` sites and all mutators) | complete | 0 | <300 s |
| SUCCESS | Pre-change dual-binary probe on new fixtures (reject/pass/empty shapes) | verdicts already identical pre-change (scan semantics), establishing the equivalence baseline | 0 | <5 s |
| SUCCESS | `--test t202_keybnd_o1` | **4/4** (tail [5,200]>128 rejects — first key passes, tail rejects; [5,100] passes; empty vs 0 passes; t188_key_mismatch unchanged) | 0 | 4.66 s wall |
| SUCCESS | `CARGO_INCREMENTAL=0 cargo test --offline -q` (src/qnir, 90 s cap) | **120/120** (116 prior + 4 new) | 0 | 16.93 s |
| SUCCESS | Python golden replay + Rust corpus replay | PASS **84/84** both; `E = 5a438424...15da`; trace root `369ada2b...5866` | 0 | 0.53 s |
| SUCCESS | `--fixture K/C/B/F27/F6` both artifacts | PASS all | 0 | <5 s |
| SUCCESS | `cargo build --release --offline` (src/qnir) | finished | 0 | 10.06 s |
| SUCCESS | Hygiene: `git diff --check`; qnir_calls bijection 3/3; backticks even; dollar 0 in docs; no BOM; boot ≤ 40 lines | EXIT=0 | 0 | — |

No `FAILURE`/`UNDECIDABLE` events. All processes awaited; exit codes captured unmasked.

## Frozen artifacts

84/84 corpus, `E = 5a438424...15da` (n = 336), run trace root `369ada2b...5866`, and K/C/B/F27/F6 verdicts unchanged in both artifacts — `canonical_bytes` does not serialize any new state (there is none), charges do not move, and the check's verdicts are identical by the sorted invariant. Implementation-identity lines move by construction (source bytes). QnIR `[PENDING]`, QnLang `[PENDING]`.

## Residuals carried

- **Sorted-pairs proof obligation (recorded in spec + code comments):** if any future mutator breaks strict ascending order, `canonical_bytes` is already malformed under §7.3.1 independent of this check; the tail read adds no new invariant beyond the one P2 already depends on.
- Python `get_key` remains a linear scan (Rust uses binary search) — behavioral parity unaffected, out of Q-4 scope; noted for a future perf-parity pass.
- `key_bnd` tighter-than-`2^64-1` bounds remain fully supported (now O(1) to enforce), so no static constraint was adopted.
