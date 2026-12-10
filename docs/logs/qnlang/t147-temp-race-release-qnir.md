---
layout: page
title: QnLang T147 gates temp-dir race fix & release-preferring qnir in tests
description: AtomicU64-uniquified temp dirs kill the helper-first parallel race; nine test files switch from hardcoded debug qnir to the release-preferring lookup (lexer 28.41s->14.06s, parser 186.74s->92.77s, full 747.84s->657.73s)
nav_exclude: true
---

# T147 — `gates_scope_collision` temp-dir race fix & release-preferring `qnir` in tests

- Date: 2026-12-10.
- Baseline: `2ff7e8feed720430369df710499290c976cd8b59` (`main == origin/main`, clean; T146 sealed).
- Scope (F19 QnLang-only, tests & logs): `src/qnlangc/tests/*.rs` (10 files), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc/src/*`, no Stage-1 content (CRLF checkout form restored; status clean), no QnIR source edits (release binary rebuilt only). No test, variant, or Python parity check dropped or weakened.
- Pre-read (incl. §2 lineage lookup): T145 full-gate flake + T146 read-only audit (sink measurements: lower 0.1s, Rust release eval 28.49s, Rust debug 201.36s, Python eval ~107s per emit driver); complete audit of `src/qnlangc/tests/` for hardcoded `target/debug/qnir` sites and temp-dir naming.

## Change

- **`gates_scope_collision.rs` race fix:** `check_program` temp dirs now append a process-local `AtomicU64` counter (`qnlangc-gates-scope-{pid}-{name}-{n}`), and the duplicated literal name is deduped (`"helper-first"` in the scalar-acc test vs `"helper-first-arr"` in the illegal-arr test). Root cause of the T145 full-gate flake: two parallel test threads shared one temp dir via the duplicate literal, racing `remove_dir_all`/`create_dir_all`/`write`.
- **Release-preferring `qnir_cmd` everywhere:** audit found hardcoded debug-only sites in 9 files — `stage1_lexer.rs` (3), `stage1_parser.rs` (3), `arrays.rs` (2), `fold.rs` (2), `t60_cmp_ops.rs` (3), `calls.rs`, `t55_fold_paths.rs`, `t56_safety_gates.rs`, `modules.rs` — each now uses the `stage1_emit.rs` lookup verbatim (`target/release/qnir` first, `target/debug/qnir` fallback, bare `target/release/qnir` last). Eight further files already had the helper and are untouched. Temp-dir naming in the touched files was audited: remaining `{pid}-{tag}` patterns use per-test-distinct tags (no other same-binary duplicates found; `modules.rs` already used that counter pattern).
- **Measured effect:** full `src/qnlangc` **747.84s -> 657.73s**; `stage1_lexer` 28.41s -> 14.06s; `stage1_parser` 186.74s -> 92.77s (targeted) / 96.87s (in full). The remaining sink is Python `qnir_ref.py` interpretation (~107s per emit driver) — unchanged by design here (no coverage traded).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| SUCCESS | `cargo build --release --offline -q` in `src/qnir` (no source edits) | release binary current | 0 | — |
| SUCCESS | `--test gates_scope_collision` ×3 consecutive | **5/5** each (flake gone under parallel threads) | 0 | 1.09s / 0.11s / 0.10s |
| SUCCESS | `--test stage1_lexer` (90 s cap) | **4/4** (was 28.41s at T145) | 0 | 14.06s |
| SUCCESS | `--test stage1_parser` (270 s cap) | **4/4** (was 186.74s at T145) | 0 | 92.77s |
| SUCCESS | full `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnlangc` (900 s cap), once | **153/153** (was 747.84s at T145) | 0 | 657.73s |
| SUCCESS | Stage-1 CRLF checkout form restored (`git checkout` of the two disk-normalized sources; content diff empty); `git diff --check`; forbidden paths clean | EXIT=0; only `src/qnlangc/tests/*` edited | 0 | not timed |

No `FAILURE` or `UNDECIDABLE` events. All processes awaited; exit codes captured unmasked.

## Frozen artifacts

No source, fixture, pin, digest, or budget changed (tests-only diff). `src/qnlangc` **153/153**. QnIR `[PENDING]`, QnLang `[PENDING]`. Sealed by the T147 commit recorded in `git log` (no self-hash amend).
