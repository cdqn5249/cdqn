---
layout: page
title: QnIR T180 in-DP OP_CALL interior folding
description: Fold callee interiors inside the B_hat/bhat_scc DP site charges in Rust and Python (bottom-up, per-traversal), removing the flat post-DP summation; per-program runtime trip ceilings; goldens and K/B/F27/F6 unchanged
nav_exclude: true
---

# T180 — `OP_CALL` interiors folded inside the DP (Rust == Python)

- Date: 2026-12-13.
- Baseline: `8d89c36856bb9d6a642d21aa1d4855185abeeabe` (`main == origin/main`, clean; T179 sealed; T180 preflight confirmed the flat-fold false admissions).
- Scope (F19 QnIR-only, explicitly unfrozen): `src/qnir/` (`bhat.rs`, `interp.rs`, `insn.rs` + new `tests/t180_in_dp_call_folding_parity.rs` and 4 fixtures), `src/qnir-py/qnir_ref.py`, `docs/logs/qnir/` (this receipt + `index.md`), `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc*` edits (read-only targeted verification only, tree left clean), no spec edits, no corpus/digest edits. Note: the QnLang compiler-side `lower.rs` estimator still folds interiors flat per emitted site; loop-call programs now price higher in QnIR than in `lower` — compiler-side alignment is a follow-up task (all existing qnlangc targeted suites pass unchanged).

## Change

One composition rule, identically in both artifacts: an `OP_CALL` site's DP charge is its base charge plus the callee's folded interior extra (`folded[cid] - gateway`), priced **per traversal** inside `b_hat`/`bhat_scc`, with callees computed bottom-up (descending cid; nested targets are higher ids under K6a) so nesting folds transitively inside callee CFGs. The former post-DP flat summation over emitted sites is removed; gateway `B_hat` and the runtime reserve are the same computed value. Straight-line programs price bit-identically to before (per-site fold executed once), preserving the corpus and K fixtures.

- Rust: `bhat.rs` gains `b_hat_fold`/`bhat_scc_fold` (old signatures wrap with an empty fold) with `charge_ins_f` threading `fold[cid]` through block/SCC/cont charge sums; `insn.rs` `Insn` gains a `callee: Option<u64>` field populated by the `OP_CALL` decoder (separate from `addr`, whose static-check meaning is unchanged); `interp.rs` Machine init stashes decoded callee streams and computes interiors descending, then the entry bound in one DP — `callee_calls` and the flat post-sum are deleted.
- Python: `Machine.__init__` defers `BH` until after the callee loop, computes interiors descending with a fold-aware `charge_of`, and prices the entry DP with the same extras; flat block removed.
- Runtime trip ceilings per program (required for the nested fixture to execute its priced bound): back-edge sets and traversal counts are now per-program (entry + each callee) in both artifacts (`check_ceiling(prog, ...)`), so loops inside callees are ceiling-enforced exactly as the DP prices them. Previously only the entry stream's back-edges were enforced.

## Tests

- **New parity fixtures** (`t180_in_dp_call_folding_parity.rs`, 4 `.cbor.b64`): loop-call at `trip(8)` (`B_hat = 456`, `Work(E) = 412`, SUCCESS — was 344 with fuel exhaustion), huge-interior loop `trip(3)` (`B_hat = 1248`, SUCCESS — was 432 fuel-exhausted), mutually exclusive match arms (`B_hat = 112` = max arm, was flat-sum 130, `Work(E) = 112`), nested loop-in-callee (`B_hat = 126`, `Work(E) = 122`, trip-ceiling rejection at the latch). Rust==Python key lines identical in all four.
- Straight-line invariance is covered by the unchanged suites: K1–K6 (`50/76/356/44/54`), C1/C2 (`106`/`94`), B, F27, F6, and the 84/84 corpus all reproduce bit-identically.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | Baseline verify `8d89c36` clean + pre-reads (all folding/DP sites both artifacts, §8.4, t179/t118/t149 receipts, boot) | complete | 0 | <60 s |
| SUCCESS | Debug build after DP/folding edits | clean | 0 | 3.8 s |
| SUCCESS | Fixture sanity (both artifacts): loop-call shapes, match arms, nested loop-in-callee | 456/1248/112/126 bounds, parity, `Work(E) <= B_hat` | 0 | <10 s |
| SUCCESS | `cargo test --offline -q --test t180_in_dp_call_folding_parity` | **4/4** | 0 | 1.1 s |
| SUCCESS | Full `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnir`, 90 s cap) | **96/96** | 0 | 11.5 s |
| SUCCESS | `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` | 84/84 PASS, `E = 5a438424…15da`, trace `369ada2b…5866` | 0 | 0.5 s |
| SUCCESS | Python `--fixture K/C/B/F27/F6` (goldens path) | all PASS | 0 | <10 s |
| SUCCESS | `cargo build --release --offline -q` (`src/qnir`) | current release binary | 0 | 9.6 s |
| SUCCESS | Read-only `cargo test --offline -q --test calls --test call_containers --test loop_lowering --test fold_lowering --test bootstrap --test worked` (`src/qnlangc`, 90 s cap) | **51/51**; `git status` in `src/qnlangc*` clean afterwards | 0 | 9.7 s |
| SUCCESS | `git diff --check` / F19 scope (`git status -s`) | EXIT=0; only `src/qnir/`, `src/qnir-py/`, `docs/logs/qnir/`, `docs/logs/CONTEXT_BOOT.md` | 0 | — |

No `FAILURE`/`UNDECIDABLE` events. All processes awaited.

## Frozen artifacts

84/84 corpus both artifacts; `E = 5a438424…15da`, trace root `369ada2b…5866`, K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, F27/F6 unchanged (C1/C2 `106`/`94` as sealed at T179). QnIR `[PENDING]`, QnLang `[PENDING]`.
