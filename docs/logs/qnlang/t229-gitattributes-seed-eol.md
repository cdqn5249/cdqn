---
layout: page
title: QnLang T229 gitattributes seed line-ending fix (GAP-7)
description: Docs-only reproducibility fix closing T224 GAP-7 - root .gitattributes pins the five raw-pin-asserted Stage-1 seeds to their pin-exact line endings (lexer/parser/emit/cbor eol=lf, types eol=crlf) so fresh autocrlf checkouts pass the stage1 pin asserts with no manual normalization; runbook section 5 updated; blobs, pins, and counts unchanged
nav_exclude: true
---

# T229 — `.gitattributes` seed line-ending fix (GAP-7)

- Date: 2026-12-16.
- Baseline: `1a283bf3dece573cd87ccf5b991c327b52f00df4` (`main == origin/main`, clean; T228 dossier errata sealed first under the standing check-last-sealing rule).
- Scope (F19 strict, checkout mechanics only): `.gitattributes` (new, repo root), `docs/logs/OPENCODE_RUNBOOK.md` (section 5 line-ending bullet only), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md` (pointer-level lines only). Forbidden untouched: `src/*` bytes and blobs, every specification file, `docs/index.md`, `README.md`, glossary. **Stopped uncommitted for review.**
- BOC rationale: item 5 of the ranked remainder queue in the sealed T224 audit receipt (GAP-7: a plain Windows checkout could not pass the suite — 14 `E_DIGEST_MISMATCH` failures on the LF pins under `core.autocrlf=true` with no `.gitattributes`). Severity is medium (every fresh clone needed the manual mixed-ending protocol), coupling is zero: attributes change only how git materializes working-tree bytes, never blob content, pins, charges, or digests, so ΔW is zero by construction.
- Preflight past-log check (anti-loop): GAP-7 was diagnosed at T224 with the remedy already named there (`.gitattributes` with `eol=lf`/`eol=crlf`); the runbook protocol at section 5 is the manual workaround this task retires. Source check confirms the split the attributes encode: `stage1_emit.rs` hashes raw bytes (`sha256_file` over `fs::read`, pin asserts at lines 267–271) for types/cbor/lexer/parser/emit, while the stage2 harnesses hash LF-normalized bytes (`lf_hex`/`normalized`) for lexer/parser/emit/pipeline and raw bytes only for cbor/types. No prior task added `.gitattributes` (file absent at baseline).

## Changes

- **`.gitattributes` (new):** `src/qnlangc-stage1/{lexer,parser,emit,cbor}.qnl text eol=lf` and `src/qnlangc-stage1/types.qnl text eol=crlf`, with a comment recording why `pipeline.qnl`/`dynemit.qnl` are deliberately unlisted (stage2 harnesses LF-normalize, so either disk form passes; minimal attribute surface).
- **`docs/logs/OPENCODE_RUNBOOK.md` section 5:** the manual normalize-and-restore protocol is replaced by the attribute-governed statement (fresh autocrlf checkouts materialize pin-exact bytes; disk-only normalization remains fallback only if attributes are stripped/ignored; re-materialize after attribute changes by deleting the seed and `git restore -- <file>`; never re-pin from CRLF bytes).

## Verification (all events)

| Event | Command | Result | Exit |
|---|---|---:|---:|
| SUCCESS | Seal check: T228 4-path diff + `git diff --check`, commit, push (ASKPASS shim, deleted after), fetch + empty `diff -w` + `reset --hard` | T228 sealed `1a283bf3dece573cd87ccf5b991c327b52f00df4`; 0 paths after reset | 0 |
| SUCCESS | Preflight: `.gitattributes` absence, `core.autocrlf=true`, runbook section 5 read, raw-vs-normalized pin handling read in stage1/stage2 harnesses, seed disk hashes | attribute split confirmed as above | 0 |
| SUCCESS | `git check-attr text eol` over all seven seeds | lexer/parser/emit/cbor `set`/`lf`, types `set`/`crlf`, pipeline/dynemit `unspecified` | 0 |
| SUCCESS | Re-materialization: delete the five attributed seeds, `git restore`, recompute SHA-256 | lexer `b768079d`, parser `98c4b622`, emit `c988dd14`, types `be1e5d89` (CRLF 54), cbor `67e02e42` — all MATCH their pins with no manual normalization | 0 |
| SUCCESS | `git status --short` / `git diff --stat` after re-materialization | seeds clean (normalized content equals blobs); only `.gitattributes` (new) and the runbook bullet dirty | 0 |
| SUCCESS | Targeted pin binaries: `cargo test --offline -q --test stage1_emit` | 15 passed, 0 failed (99.64 s) | 0 |
| SUCCESS | Targeted pin binaries: `cargo test --offline -q --test stage1_parser --test stage1_lexer` | 4 + 6 passed, 0 failed | 0 |
| SUCCESS | Hygiene on added lines; `git diff --check`; scope audit | EXIT=0; exactly the 5 scoped paths; boot ≤ 40 lines | 0 |

No full-suite rerun: the attributes change no blob, so the T224 executed counts (`src/qnir` 126/126, `src/qnlangc` 301/301) are unaffected by construction; the targeted binaries above execute the exact pin asserts that failed on a plain checkout at T224. No `FAILURE` or `UNDECIDABLE` events.

## Residuals carried

- Next ranked waves from the T224 queue: the GAP-1/GAP-2/GAP-5/GAP-8 small-docs wave (two bijection drifts, `qnir.md` umbrella stamps, index parity incl. the dead T92 link and 5 unlisted `qnir` receipts, the stale C7 residual sentence in `t223`), the Q7 remainder at `qnlang.md:140`, and Q6a/Q6b documentation notes.
- Hosts or tools that ignore `.gitattributes` still fall back to the runbook's disk-only normalization note; the attribute file is the primary mechanism, not a pin change.
- QnIR and QnLang remain `[PENDING]`; no promotion claim is made.
