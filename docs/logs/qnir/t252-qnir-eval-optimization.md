---
layout: page
title: QnIR T252 eval-cbor, SHA-256, and store-path performance optimization
description: QnIR-only performance pass removing redundant envelope hashing, padded-message allocation, per-step store key sorting, double-lookup encoding cache hits, and per-step instruction/sid clones; P1/P2/E/trace/Work(E)/B_hat and 84/84 outputs unchanged; src/qnir 128/128
nav_exclude: true
---

# T252 - QnIR eval-cbor / SHA-256 / store-path optimization

- Date: 2026-12-17.
- Baseline: `220a058f09f520d0e4ab4db991b951a1ad631d5d` (`main == origin/main`, clean; T251 sealed). **Stopped uncommitted for review.**
- Scope (F19 strict, QnIR-only): `src/qnir/src/main.rs`, `src/qnir/src/sha256.rs`, `src/qnir/src/interp.rs`, this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden and untouched: `src/qnlangc*`, `src/qnlangc-stage1/*`, `src/qnir-py/*`, `docs/qnir*.md`, `docs/qnir_goldens.md`, `docs/index.md`, `README.md`, glossary. Zero `src/qnlangc*` diff.

## Design

- **Envelope root hoisted (`main.rs`)**: `eval_cbor` computed `sha256(&bytes)` inside the per-record `run.records.iter().map(...)` closure, rehashing the full envelope once per emitted record (a dominant post-run cost in the prior diagnosis). The program root is record-independent, so it is now computed once before mapping. `eval_cbor` output uses a locked `BufWriter`, and `to_hex` uses a nibble lookup table; stdout remains byte-identical (the writer is flushed before both `process::exit` paths).
- **Zero-copy streaming SHA-256 (`sha256.rs`)**: full 64-byte blocks are compressed directly from the input slice with no `msg.to_vec()` copy; only the final padded one or two blocks are staged in a stack `[u8; 128]` buffer. The block compressor uses a 64-word schedule and eight-round rotating-variable groups, with no `unsafe` and no intrinsics; the public signature `pub fn sha256(&[u8]) -> [u8; 32]` is unchanged. Added NIST known-answer tests and boundary KATs for lengths 0, 55, 56, 63, 64, 65, 119, 120, 128 (reference digests from hashlib).
- **Store-path memoization (`interp.rs`)**:
  - Removed the per-step `store.keys().copied().collect()` + `sort()` by maintaining `store_keys_sorted` incrementally in exact ascending `(sid, iid)` order at every store insertion (mint, returned container bind, `put_container`, callee container move), mirroring Python `_store_keys_sorted`. The store never removes keys; container moves retain the old key and insert the new key only if absent.
  - Switched `store_enc` from `BTreeMap` double lookup (`get` plus index) to a single-lookup `HashMap<(u64, u64), (bool, Vec<u8>)>` via `entry`, retaining the `is_cont` flag check that recomputes a moved-out key as a scalar encoding (matching Python cache invalidation).
  - Preallocates `store_seg` from the previous segment length (`store_seg_cap`) without changing any bytes.
  - Run loop no longer clones the full `sids` tables or deep-clones `ExecInsn` each step: `ExecInsn.op` is `Rc<Exec>` and dispatch receives only the current instruction sid instead of the full sid table. All charges, events, traces, and receipts are unchanged.

## Performance (same host, same two stage2 drivers)

| Driver | Rust before T252 | Rust after T252 (3 runs) | Python after (1 run) |
|---|---:|---:|---:|
| pipeline lit0 (`driver.cbor`, 9047 steps) | 27.15 s | 9.497 s / 9.924 s / 10.055 s (median 9.924 s) | 15.505 s |
| dynemit e2esub (`driver.cbor`, 9047 steps) | 42.86 s | 10.870 s / 10.923 s / 11.027 s (median 10.923 s) | 16.675 s |

The table lists three consecutive warm sequential runs; other post-T252 measurements ranged 9.5-15.9 s (lit0) and 10.2-17.5 s (e2esub) under host variance, still below baseline. Rust release is about 2.74x faster on lit0 and 3.92x faster on e2esub at the medians than the pre-T252 baseline; the remaining hot path is the per-step store-segment scan and scalar SHA compression (both semantics-preserving).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | `CARGO_INCREMENTAL=0 cargo test --offline -q` (`src/qnir`, 90 s cap) | **128/128** (126 prior + 2 new SHA test functions; 9 boundary lengths plus NIST vectors included) | 0 | 14.48 s |
| SUCCESS | `cargo build --release --offline` (`src/qnir`) | release binary rebuilt | 0 | 21.0 s |
| SUCCESS | Rust release corpus replay from repo root (`src/qnir/target/release/qnir.exe docs/qnir_goldens.md`) | PASS **84/84**; E = `5a438424...15da`; trace root = `369ada2b...5866`; new Rust implementation identity = `635a6a4f75142007c45c692dfcf36c75865f6dc9b8e8d8db40ff2765be6d095b` | 0 | 0.16 s |
| SUCCESS | Rust `--fixture K/C/B/F27/F6` replay | PASS all five modes (K 6/6, C 8/8, B 6/6, F27, F6) | 0 | <1 s each |
| SUCCESS | Python golden replay (`python src/qnir-py/qnir_ref.py docs/qnir_goldens.md`) | PASS **84/84**; same E/trace; Python implementation identity unchanged `b00f075bde474a859c2800f28716d126b9afc243278bc04de6538c46ea096c30` | 0 | 0.89 s |
| SUCCESS | Stage2 driver differential, Rust vs Python, lit0 and e2esub | All summary/key lines identical across artifacts: B_hat = 37792/50468, Work(E)=37776/38656 U, n=9047/9047, reserved/charged/refunded = 37792/37776/16 and 50468/38656/11812 U, outcome EXPRESSION_TOO_COMPLEX, final P1 = `06051a14...3e34` / `80a3d20e...86d5`, trace root = `ebfb983a...6220` / `89cc11cd...45b3`; full output comparison differs only on trace[9047] `events=[(1,[...])]` whitespace (known Rust/Python trace-render residual, 1 line per driver) | 0 | 11.74/13.07 s Rust; 22.26/23.32 s Python (capture run) |
| SUCCESS | `cargo test --offline --manifest-path src/qnlangc/Cargo.toml --test stage2_pipeline_seed -- pipeline_lit_zero_byte_exact` (read-only) | 1/1 pass (14 filtered out) | 0 | 50.50 s (test 32.67 s) |
| SUCCESS | `cargo test --offline --manifest-path src/qnlangc/Cargo.toml --test stage2_dynemit -- dynemit_pipeline_e2e_lit_zero_byte_exact` (read-only) | 1/1 pass (26 filtered out) | 0 | 26.91 s (test 24.25 s) |
| SUCCESS | Hygiene: `git diff --check`; no BOM; `CONTEXT_BOOT.md` <=40 lines; only allowed paths changed; zero `src/qnlangc*` diff | EXIT=0 | 0 | not timed |

No `FAILURE` or `UNDECIDABLE` events.

## Residuals carried

- The store segment remains O(steps x store entries) by design (each P2 preimage serializes the full persistent store); T252 removes the redundant key sort, double cache lookup, and allocation overhead without changing P1/P2/E/trace/Work(E)/B_hat.
- No Python or QnLang edits were made; `docs/qnir*.md`, `docs/qnir_goldens.md`, and `src/qnlangc*` remain untouched.
- QnIR and QnLang remain `[PENDING]`; corpus, fixtures, digests, charges, and ledgers unchanged.
