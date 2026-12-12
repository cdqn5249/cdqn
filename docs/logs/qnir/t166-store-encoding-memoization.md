---
layout: page
title: QnLang T166 lossless store-encoding memoization in QnIR Rust and Python (P1 bit-identical)
description: Per-(sid,iid) CBOR entry memoization + incremental sorted-key/pool assembly in config_p2 (both artifacts); dynemit lit0 Python 32.88s->2.19s, Rust 12.19s->5.22s, stdout byte-identical; 84/84 + digests unchanged
nav_exclude: true
---

# T166 — Lossless Store-Encoding Memoization (QnIR Rust + Python)

- Date: 2026-12-12.
- Baseline: `d2ba4d407039f2e05d4b8f23aff2b18e584d6a30` (clean; the 4 uncommitted T165 files were stashed as `wip-T165-before-T166-qnir-perf` before any QnIR edit and remain stashed, untouched).
- Scope (F19 QnIR-only, explicitly unfrozen for T166): `src/qnir-py/qnir_ref.py`, `src/qnir/src/{interp.rs,cbor.rs}`, this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. Forbidden-and-untouched: `src/qnlangc*`, `docs/qnir*` specs, goldens, runbook.
- Pre-read (incl. §2 lineage lookup): T163 profiling audit (cProfile: `config_root` = 142.4s/143.8s = 99% on a 2937-step dynemit driver; `enc_int` 12.5M calls), `config_root`/`config_p2` in both artifacts, container clone-on-write semantics.

## Root cause

Per step, both interpreters recompute the P1 state root by serializing the **entire immutable mint store**: sorted keys + CBOR-encode every value/container version + pool rows, then sha256. The store never evicts, so cost is O(steps × store) with full re-encoding — Python `enc_int`/`canonical_bytes` alone were ~122s of a 143.8s profiled run; Rust release showed the same shape (dynemit lit0 driver 12.19s, byte-array framer variant 518s due to ~430 large container versions re-encoded per step).

## Fix (both artifacts, mirrors)

- **Per-`(sid, iid)` entry memoization**: store-segment entries `[sid, iid, value_bytes]` are encoded once and cached (`_store_entry_cache` in Python; `store_enc: BTreeMap<(u64,u64),(bool,Vec<u8>)>` in Rust). Entries are pure functions of immutable minted values — containers are clone-on-write (`set_index`/`set_key` clone first; moves re-key the same object without mutation), verified in source. Container moves (`OP_CALL`/`OP_RET` pops) invalidate via cache-pop at the two move sites plus an is-container flag check on every assembly, so a popped key recomputes as `enc_value` exactly as before.
- **Incremental sorted order**: store keys maintained sorted via `bisect.insort` at mint/_put_container/move-insert sites (Python); Rust keeps the per-step key sort (cheap integer sort) but drops all per-entry re-encoding.
- **Segment assembly**: `store_c`/`pool_c` segments are `_cbor_head(4, n)` + joined cached entry bytes, spliced into the P2 preimage in place of the nested-list `cbor_encode` — byte-identical by RFC 8949 array encoding definition. Pool rows memoized by full token-field tuple (state/tier transitions miss once and recompute); pool order maintained by `tid` insort at birth (Python) / existing sort (Rust).
- `config_p2`/`state_root` take `&mut self` in Rust (cache fill); the one unit-test binding updated to `let mut m`. `cbor::head` made `pub(crate)` for segment assembly.
- No semantic change anywhere: same preimage bytes → same P1, same trace, same H_pub.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | baseline capture on unmodified `d2ba4d40`: dynemit lit0 driver (`%TEMP%`, 36-word gets) Rust release + Python | stdout SHA-256 `5D50DD56…D617` identical in both artifacts (Rust==Python pre-edit) | 0 | Rust 12.19 s, Python 32.88 s |
| SUCCESS | differential after edit, same envelope | **byte-identical stdout** (SHA `5D50DD56…D617` both artifacts) | 0 | Rust 12.19→**5.22 s**, Python 32.88→**2.19 s** |
| SUCCESS | `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnir` (90 s cap) | **84/84** | 0 | 12.68 s |
| SUCCESS | `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` before/after | EXIT=0 both; outputs identical except the single `implementation identity` line, which is by construction the sha256 of the implementation sources (changed because the sources changed); E=`5a438424…15da`, trace=`369ada2b…5866`, K/C/B/F27/F6 lines unchanged | 0 | 0.57 s → 0.43 s |
| SUCCESS | `cargo build --release --offline -q` in `src/qnir` | release binary rebuilt with memoization (used for the Rust differential above) | 0 | 12.3 s |
| SUCCESS | `git diff --check` EXIT=0; scope = exactly `src/qnir{,-py}` code + qnir log/boot docs; `src/qnlangc*` untouched; T165 stash intact | EXIT=0 | 0 | not timed |

One compile iteration was needed (`let m` → `let mut m` in an interp.rs unit test for the `&mut self` signature); no test assertion changed.

## Frozen artifacts

Corpus 84/84 bit-identical in both artifacts (goldens output byte-identical except the source-identity line); K `e83189cb00a56497`, C `2c96b152f38a7d44`, B `b6e8626488aa936a`, F27/F6 PASS unchanged. QnIR `[PENDING]`. Sealed by the T166 commit recorded in `git log` (no self-hash amend). The `wip-T165-before-T166-qnir-perf` stash remains intact for the following step.
