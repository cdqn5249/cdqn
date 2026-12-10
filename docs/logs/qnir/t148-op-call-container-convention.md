---
layout: page
title: QnIR T148 OP_CALL/OP_RET linear container convention (rtag = 2) specified
description: Additive specification of container bnd signatures, affine move semantics with caller-sid invalidation, and unchanged f_max/B_hat accounting in qnir_calls §8.2.1; implementation queued T149/T150
nav_exclude: true
---

# T148 — `OP_CALL`/`OP_RET` linear container convention (`rtag = 2`) specified

- Date: 2026-12-10.
- Baseline: `cb53b4a328d3229c7565cd309a88afca56dfdb1c` (`main == origin/main`, clean; T147 sealed).
- Scope (F19 QnIR docs-only): `docs/qnir_calls.md`, this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/*`, no other spec (incl. `qnir_containers.md`), no glossary/navigation edits.
- Pre-read (incl. §2 lineage lookup): T148-preflight audit — `qnir_calls.md` §8.2/§8.3/draft.36.3 record, `qnir_containers.md` subtype/cap metadata (`TAG_CONTAINER = 5` value form; `ARRAY_RRB16 = 1`, `TABLE_MBTREE16 = 2` subtype words), `insn.rs` `enc_bound`/`dec_bnd` grammar and rtag validation sites (`{1,3}` block args, `{1,3,4,5}` ret bnds — rtag 2 free in the bnd type-tag namespace), `interp.rs`/`calls.rs` container store and frame binding, receipts `t111` (integer-only status note), `t126`/`t127` (exact peak liveness), `CONTEXT_BOOT.md`.

## Specification (`docs/qnir_calls.md`, draft.36.3 -> draft.36.4)

- **Revision Record (v0.3.0-draft.36.4)** added after the draft.36.3 record; all prior records/text preserved verbatim (incl. the T111 integer-only note, §8.2, now read as pre-convention implementation status).
- **New §8.2.1 "Linear container arguments (`rtag = 2`)"**:
  - *Encoding:* container `bnd` signature word layout `rtag=2, subtype, cap_bnd, elem_bnd` (array) / `2, subtype, cap_bnd, key_bnd, val_bnd` (table); each bound field one §2.6 `INT_POS` value encoding (cnt + magnitude words) mirroring §7 `ARR_NEW`/`TBL_NEW` metadata; positional closed grammar. The rtag namespace is explicitly separated from the value-form namespace (`TAG_CONTAINER = 5` in the store/P2 shape). Admitted positions only: key-9 `arg_bnds`, callee block-0 `arg_bnds`, key-9 `ret_bnds`, `OP_CALL` `ret_bnds` — all under `allow_ext` (`qir-enc-4`/`qir-enc-5`); anywhere else the tag rejects as undeclared. `OP_RET` carries bare refs; return containers check against `ret_bnds` at the boundary.
  - *Move semantics:* `OP_CALL` moves each container instance `(sid, iid)` into the callee's positional block-0 parameter and **invalidates** the caller `sid` in the suspended caller context (post-call access or double-pass of the same sid is deterministically `EXPRESSION_TOO_COMPLEX`); callee COW minting never mutates the incoming instance; `OP_RET` moves the returned instance back to the caller's destination sid after subtype/capacity/element-bound checking. Signature mismatches reject statically (`REJECTION_BY_GATEWAY`) for illegal signature words and at the binding transition (`EXPRESSION_TOO_COMPLEX`) for runtime instance mismatch. Scalar discipline (`ref_int`) unchanged.
  - *Accounting:* each live container handle counts as 1 live value in the draft.36.3 peak (`F_max`); `OP_CALL`/`OP_RET` charges unchanged (`4 + 2·argc` / `4 + 2·retc`, no per-container transfer surcharge); compositional interior fold, `C_max`, and the `C_max · F_max = 512` ceiling unchanged.
  - *Honest status:* specified but **not implemented** — `[PENDING]`; T149 (QnIR Rust+Python) then T150 (QnLang). Until T149 lands, `rtag = 2` signatures reject as unknown result type tags in both artifacts.
- **§8.7 register:** one additive bullet recording §8.2.1 as SPECIFIED with T149/T150 queued.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | baseline verify + preflight reads (spec sections, `insn.rs`/`calls.rs`/`interp.rs` decode + binding sites, `t111`/`t126`) | complete; rtag 2 confirmed free in bnd namespace | 0 | not timed |
| SUCCESS | script check: include-tag delta, `$` delta, backtick balance, boot lines/BOM/UTF-8 | delta `{% include` = 0, `$` delta = 0 (0→0), backticks even, boot 37 lines no-BOM UTF-8 | 0 | <5 s |
| SUCCESS | `git diff --check` + scope | EXIT=0; only `qnir_calls.md` + `CONTEXT_BOOT.md` modified pre-seal | 0 | not timed |
| SUCCESS | commit `docs(T148): specify OP_CALL linear container rtag=2 convention in qnir_calls`, push, fetch, `diff -w` empty, `reset --hard origin/main` | `HEAD == origin/main` clean | 0 | not timed |

No `FAILURE` or `UNDECIDABLE` events. No cargo test (docs-only task; no code changed).

## Frozen artifacts

`K1`–`K6`, `--fixture K` `e83189cb00a56497`, `84/84` corpus, and all digests untouched (no committed byte changes; `rtag = 2` is unreachable until T149). QnIR `[PENDING]`, QnLang `[PENDING]`. Sealed by the T148 commit recorded in `git log` (no self-hash amend). T149 (QnIR Rust+Python implementation) is next.
