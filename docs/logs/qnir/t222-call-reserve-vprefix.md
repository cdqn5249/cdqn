---
layout: page
title: QnIR T222 folded call charge defined as V_callee(entry), reserve aligned
description: The OP_CALL folded charge and frame reserve are now defined directly as the callee maximal-prefix DP value V_callee(entry) excluding the gateway, superseding the B_callee_body + charge(OP_RET) decomposition that cannot represent pruned-latch prefixes; both artifacts align the runtime reserve computation with verdicts, charges, and digests unchanged; src/qnir 126/126
nav_exclude: true
---

# T222 — Folded call charge / frame reserve as `V_callee(entry)` (R4)

- Date: 2026-12-16.
- Baseline: `3cdf26968a67bf937596bb15a1103f81335156e8` (`main == origin/main`, clean; T221 sealed first under the standing check-last-sealing rule).
- Scope (F19 strict, QnIR-only): `src/qnir/src/interp.rs`, `src/qnir-py/qnir_ref.py`, new `src/qnir/tests/t222_call_reserve_vprefix.rs`, new `src/qnir/tests/fixtures/t222_loop_callee.cbor.b64`, `docs/qnir_calls.md` (draft.36.13), this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer-level updates only). Forbidden untouched: `src/qnlangc*`, `src/qnlangc-stage1/*`, all other specs, `docs/qnir_goldens.md`, `docs/index.md`, `README.md`, glossary. **Stopped uncommitted for review.**
- BOC draft rationale: last open QnIR-class item from the T216 matrix (R4, B; deferred explicitly at T217). Severity is admission soundness near budget edges (spec decomposition cannot represent latch-terminated maximizing prefixes under maximal-prefix pricing, T179/T180); coupling is low because the DP already computes `V_callee(entry)` and the runtime reserve is transition-local with unposted residue.
- Preflight past-log check: R4 appears in prior logs only as the T216 triage row, the T217 deferral record, and the T180 folding implementation context — no prior task sealed the decomposition change; sequencing continues the T216 ranking without reopening closed R1-R3/R5-R12 items.

## Design (verified against both artifacts)

- `callee_bh[cid]` (Rust) / `interior` (Python) is the callee maximal-prefix DP value **including** the gateway (`bhat_fold`/`bhat_scc_fold` return `gateway + V`); the admission fold already uses `V = callee_bh − gateway` at `OP_CALL` sites (T180). The runtime frame reserve was `callee_bh + 6`, double-counting `charge(OP_RET)` on exit-dominated prefixes and over-reserving by 6 on latch-dominated ones; its residue is computed and discarded in both artifacts (never enforced, never posted, never printed), so aligning it is verdict-identical by construction.
- Change (symmetric): reserve := DP value excluding gateway (`callee_bh − gateway` Rust, `interior − gateway` Python) — exactly `V_callee(entry)`, inclusive of `charge(OP_RET)` only on exit-dominated prefixes. Residue formulas at `OP_RET` transfers are unchanged textually (`reserve − used − 6` still subtracts the pending `OP_RET` charge at settlement).
- Spec: §8.4 amendment defines folded charge and `r_sub` directly as `V_callee(entry)`, states residue settlement for normal `OP_RET` and fatal-inside-callee termination, and records coincidence with the former decomposition on exit-dominated `K1`–`K5` (`4 + 6 = 10 U`, `40 + 6 = 46 U`). §8.6 fixture text is unchanged (coinciding numerals).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---:|---:|---:|
| SUCCESS | Seal check: T221 5-path diff + `git diff --check`, commit, push (ASKPASS shim retry, shim deleted), fetch + empty `diff -w` + `reset --hard` | T221 sealed `3cdf26968a67bf937596bb15a1103f81335156e8` | 0 | <300 s |
| SUCCESS | Preflight past-log scan + code reads (`callee_bh` fold, OP_CALL reserve, OP_RET residue discards, Python mirror) | R4 open; reserve unobservable; fix shape confirmed | 0 | read-only |
| SUCCESS | `cargo test --offline -q --test t222_call_reserve_vprefix --test t180_in_dp_call_folding_parity --test t199_call_tuple_and_sid0` | **13/13** (new loop-callee parity: `B_hat = 386`, `Work(E) = 206 U`, exact trace parity) | 0 | 3.97 s |
| SUCCESS | `cargo test --offline -q` (`src/qnir`) | **126/126** (125 prior + 1 new) | 0 | 13.2 s |
| SUCCESS | `cargo build --release --offline` + Rust corpus replay (release, repo root) | PASS **84/84**; `E = 5a438424...15da`; trace `369ada2b...5866` | 0 | 10.45 s build |
| SUCCESS | Rust `--fixture K/C/B/F27/F6` replay | PASS all five modes | 0 | 0.51 s |
| SUCCESS | Python golden replay | PASS **84/84**; same E/trace | 0 | 0.52 s |
| SUCCESS | Hygiene: `git diff --check`; qnir_calls bijection preserved (no include changes); dollar 0 and even backticks in docs/receipt/index/boot; no BOM; boot at most 40 lines | EXIT=0 | 0 | — |

No `FAILURE` or `UNDECIDABLE` events. (One corpus invocation from the wrong working directory panicked on relative source-set paths before producing verdicts; rerun from the repository root passed as recorded above.)

## Residuals carried

- The frame reserve remains transition-local and unposted by design (residue discarded in both artifacts); if a future task makes `r_sub` enforced against the caller escrow, the `V_callee(entry)` definition stated here is the normative value to enforce.
- Next ranked waves: domain wave D1/D3-D12, dossier errata P1-P7 regeneration, roadmap C6 corrections.
- QnIR and QnLang remain `[PENDING]`; corpus, fixtures, digests, charges, and ledgers unchanged.
