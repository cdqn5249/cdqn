---
layout: page
title: QnIR T188 intra-frame container edge-transfer implementation
description: Symmetric Rust+Python implementation of the T187 intra-frame container block-edge specification (decode widening, COW bind_edge_args registration, fail-closed governed/scalar confusion rejects) with 9 parity fixtures including wire C1 (Work=94, B_hat=106, SUCCESS); 105/105 tests, 84/84 goldens, digests frozen
nav_exclude: true
---

# T188 — Intra-frame container block-edge transfer (implementation)

- Date: 2026-12-13.
- Baseline: `1b010e4ab3d752721e3eb244ffe62417e1540ace` (`main == origin/main`, clean; T187 sealed — committed and pushed at this task's pre-check, T187 having been left uncommitted for review).
- Scope (Tier-1 / F19 QnIR-only): `src/qnir/src/interp.rs`, `src/qnir/src/insn.rs`, `src/qnir-py/qnir_ref.py`, `src/qnir/tests/t188_edge_container_parity.rs`, `src/qnir/tests/fixtures/t188_*.cbor.b64` (9 fixtures), this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md` (≤ 40 lines). No `src/qnlangc*`, no `docs/qnir*.md` edits (spec frozen at T187), no glossary.
- Pre-read (linchpin lineage): receipts `t115` (edge binding), `t118` (multiblock callee), `t121` (frame indexing), `t148`/`t149` (boundary moves), `t177` (bind backstop), `t179`/`t180` (maximal-prefix DP + in-DP folding), `t187` (this feature's specification), the Candidate-1 read-only preflight and targeted check (bind/P2/T166/F_max/run_c1), `docs/chronosa.md` v0.3.1 (differential-oracle parity: both references change together; corpus unchanged because no committed program declares a container block argument).

## Finding closed

Candidate 1: intra-frame container edge transfer was inexpressible (decode admitted `rtag = 2` only at callee block 0) and lossy (`bind_edge_args` minted the opaque handle `0` without registering the governed instance; a governed source into a scalar argument silently passed as scalar `0`). The §7.6 C1 wire form is now executable in both artifacts.

## Implementation (symmetric)

- **Decode admission** (Rust `decode_exec_stream`: `rtag == 2 && max_tag >= 29`; `insn.rs` `dec_one_block` + `validate_stream_edges`: `t == 2 && allow_ext`; Python `decode_stream`: `allow_ext and ws[i] == 2`). Extension-tier streams only (enc-3+); legacy enc-2 still rejects `rtag = 2` at argument positions, per §8.2.1.
- **`bind_edge_args`** (both artifacts): snapshot every source's governed instance **before** any mint (self-loop simultaneity preserved); a container target requires a governed source and validates it with the existing `check_container_sig`/`_check_container_sig` (subtype, `cap_bnd`, `elem_bnd`, table `key_bnd`); a scalar target rejects a governed source typed (never passes handle `0` as scalar zero); after minting, the same immutable body is registered under `(target_sid, new_iid)` — source instance preserved (copy-on-write), distinct from frame-boundary move invalidation. `F_max` accounting unchanged (one live value per handle; target arg sids already counted).
- Hygiene: the widening orphaned `decode_exec_stream`'s `callee` parameter (compiler warning) — renamed `_callee`; callers positional, no behavior change. Pre-existing warnings untouched (`skip_value` unused import at `interp.rs:31` verified present identically at baseline; `callee_bh` unused).

## Parity fixtures (9, T149-style harness driving both binaries)

| Fixture | Shape | Outcome | B_hat | Work(E) | n |
|---|---|---:|---:|---:|---:|
| `t188_c1_wire_loop` | entry loop `B0->B1->B2->B1->B3`, `rtag=2` args, `ARR_GET` on carried instance | SUCCESS | 106 | 94 | 16 |
| `t188_cont_into_scalar` | governed source → scalar arg | EXPRESSION_TOO_COMPLEX | 32 | 24 | 2 |
| `t188_scalar_into_cont` | scalar source → container arg | EXPRESSION_TOO_COMPLEX | 32 | 24 | 2 |
| `t188_subtype_mismatch` | ARRAY instance → TABLE sig on edge | EXPRESSION_TOO_COMPLEX | 32 | 24 | 2 |
| `t188_cap_mismatch` | instance cap 16 → sig cap 8 | EXPRESSION_TOO_COMPLEX | 32 | 24 | 2 |
| `t188_elem_mismatch` | instance elem_bnd 255 → sig 128 | EXPRESSION_TOO_COMPLEX | 32 | 24 | 2 |
| `t188_key_mismatch` | table key 200 → sig key_bnd 128 | EXPRESSION_TOO_COMPLEX | 50 | 42 | 5 |
| `t188_callee_interior_edge` | callee `B0->B1` carry + `ARR_GET` (T118 shape + container) | SUCCESS | 74 | 74 | 10 |
| `t188_self_loop_cont` | self-edge simultaneous transfer, one trip then exit | SUCCESS | 106 | 106 | 18 |

Key lines (B_hat, outcome, cause, Work(E), n) are byte-identical Rust vs Python on all 9 (harness asserts equality; no panic/traceback/EVAL_FAIL anywhere).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Baseline verify `1b010e4` clean; complete pre-reads (t115/t118/t121/t148/t149/t177/t179/t180/t187, Candidate-1 reports, chronosa v0.3.1, decoder/layout/DP reads) | complete | 0 | <120 s |
| SUCCESS | `cargo build --offline` (src/qnir) | finished, pre-existing warnings only | 0 | 8.96 s |
| SUCCESS | 9-fixture dual-binary probe (key-line parity) | 9/9 MATCH | 0 | <10 s |
| FAILURE | First self-loop probe: redesigned fixture exited on its first `CMP` (limit was the runtime `ARR_LEN` = 1, so the self-edge never traversed; Work=82) | fixture-design error caught by hand-trace, not a code defect | — | — |
| SUCCESS | Self-loop correction (explicit limit constant 2, arr value 1: trip 1 passes the back-edge, trip 2 exits; n=18 proves the self-edge traversed) + re-probe | SUCCESS parity, B_hat=106/Work=106 | 0 | <5 s |
| SUCCESS | `CARGO_INCREMENTAL=0 cargo test --offline -q` (src/qnir, 90 s cap) | 105/105 passed (96 prior + 9 new), 20 suites | 0 | 13.2 s |
| SUCCESS | Python golden replay `qnir_ref.py docs/qnir_goldens.md` | PASS — E 11 + I 3 + R 4 + M 15 + X 51 = 84/84; E digest and run trace root frozen | 0 | 0.5 s |
| SUCCESS | Fixture modes `--fixture K/C/B/F27/F6` | all PASS (digests recomputed-and-compared inside the replay; any divergence exits 1) | 0 | <5 s |
| SUCCESS | `git diff --check`; BOM scan (all touched/new files none); CONTEXT_BOOT 38 lines | EXIT=0; scope = allowed set only | 0 | — |

No `UNDECIDABLE` events. One `FAILURE` event (fixture-design), corrected and re-verified in-task as recorded above.

## Frozen artifacts

84/84 corpus, E (`5a438424…15da`), run trace root (`369ada2b…5866`), and K/C/B/F27/F6 verdicts unchanged (no committed program exercises the new path). Stage-1 pins and `src/qnlangc` untouched (last verified 201/201 at T182; qnlangc emits scalar edge arguments only, so it is unaffected by construction). QnIR `[PENDING]`, QnLang `[PENDING]`.

## Residuals carried (out of T188 scope)

- `key_bnd` validation is O(len) per bind (inherited from `check_container_sig`; tightening still open).
- Python `bind_edge_args` empty-refs early return (pre-existing; arity soundness is enforced upstream by the gateway edge validator in both artifacts).
- qnlangc Gate-14 `f_max` `argc`-only gap (compiler peak-liveness) — unchanged, recorded at dcc draft.6.
