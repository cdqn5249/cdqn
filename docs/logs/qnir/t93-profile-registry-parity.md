---
layout: page
title: QnIR T93 closed V.prof profile registry in --eval-cbor (Rust==Python)
description: Replace the hardwired golden profile in --eval-cbor with a closed named-profile registry enforcing enc_max, may_emit, s_max, trip_ceiling, call limits; parity tests; frozen corpus unchanged.
nav_exclude: true
---

# QnIR T93 — closed `V.prof` registry & enforcement in `--eval-cbor`

- Date: 2026-12-06
- HEAD before work: `bc3f8828148abf7ab1ce37733cf113bd8b634c42` (`main == origin/main`, `git diff HEAD --stat` empty; verified). Read-only T93 `D(Task)` preflight completed first.
- Scope (F19 strict): edit/create ONLY `src/qnir/src/bhat.rs`, `src/qnir/src/calls.rs`, `src/qnir/src/main.rs`, `src/qnir-py/qnir_ref.py`, `src/qnir/tests/t93_profile_registry_parity.rs`, text `.cbor.b64` fixtures, `docs/logs/qnir/t93-profile-registry-parity.md`, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. NOT `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/dcc_profile.md`, `docs/_data/glossary`, `docs/index.md`. No `src/qnir/src/interp.rs` change. No golden change. 2-try STOP not triggered. No `UNDECIDABLE`.
- Pre-read: `OPENCODE_RUNBOOK`, `CONTEXT_BOOT`, `docs/dcc_profile.md`, `docs/logs/qnir/index`, `t91-panic-to-typed-fatal-parity`, `src/qnir/src/{bhat,calls,insn,main}.rs`, `src/qnir-py/qnir_ref.py` (`eval_cbor`, `Machine.__init__`, calls validation), `src/qnlangc-stage1/types.qnl`.

## Step 1 — registry & enforcement (Rust + Python)
### `src/qnir/src/bhat.rs`
- `Profile` extended with `name: String`, `enc_max: u32`, `may_emit: bool`, `c_max: u64`, `f_max: u64` (existing `gateway`, `charge`, `trip_ceiling`, `s_max` unchanged). `golden_profile()` keeps the committed values (`gateway=20`, `charge[1..16]=4`, `trip_ceiling=1`, `s_max=4096`) + `enc_max=2`, `may_emit=true`, `c_max=8`, `f_max=64`.
- `enc_rank(enc)`: `qir-enc-1..5 -> 1..5`; unknown `None`.
- `profile_for_name(prof)`: closed registry from `docs/dcc_profile.md` §3: `qir-prof-golden-2` (+ alias `qir-prof-golden-1`) `enc_max=2`; `qir-prof-ext-containers-1` `3`; `qir-prof-ext-calls-1` `4`; `qir-prof-ext-bootstrap-1` (+ legacy fixture alias `qir-prof-bootstrap-1`) `5`; `qir-prof-pure-1` `enc_max=5, may_emit=false, s_max=1024, c_max=4, f_max=32`; `qir-prof-strict-1` `enc_max=4, may_emit=true, s_max=1024, c_max=4, f_max=32`. All `gateway=20`, `charge=4`, `trip_ceiling=1`.
### `src/qnir/src/calls.rs`
- `call_targets(stream, n_blocks, allow_ext)`: exact `OP_CALL` callee ids. `dec_insn_gated` discards the callee id from its operand summary, so the tag word is peeked before each decode (`WordReader.words`/`.i` are public) and the next word read as the callee id; block headers are skipped first.
- `declared_depth(entry_targets, callee_targets)`: longest `OP_CALL` chain (ascending topological pass).
- `calls_ok_with_limits(depth, max_argc, c_max, f_max)`: depth/frame ceiling check.
### `src/qnir/src/main.rs` (`eval_cbor` only; golden replay untouched)
- `profile_for_name(&intent.prof)` replaces `golden_profile()`; unknown profile, `enc_rank(enc) > enc_max`, `!may_emit` with `OP_EMIT`, or call-limit violation prints `outcome: REJECTION_BY_GATEWAY` + `cause: REJECTION_BY_GATEWAY` and returns.
- `intent_has_emit` scans entry blocks and every callee stream (key-9 record f[3]) for `OP_EMIT` (tag 15). `envelope_stream_bytes` reads entry key 6 for the depth scan. Resolved `Profile` (`s_max`, `trip_ceiling`, `gateway`, `charge`) is passed to `run_vector`.
### `src/qnir-py/qnir_ref.py`
- Mirrored `ENC_RANK`, `profile_for_name`, `calls_ok_with_limits`, `declared_depth`, `call_targets(blocks)` (Python retains `ins["callee_id"]`). `eval_cbor` replaces the hardcoded `qir-prof-ext-calls-1` dict with the registry lookup and the same four rejection classes (`outcome: REJECTION_BY_GATEWAY` + `cause: REJECTION_BY_GATEWAY`), then passes the resolved profile to `Machine`.
- Frozen numeric data is identical for all profiles used by committed fixtures, so golden replay and existing `--eval-cbor` outputs are byte-identical.

## Step 2 — `src/qnir/tests/t93_profile_registry_parity.rs` + 6 text `.cbor.b64` fixtures
`qnir --eval-cbor --budget 100000` vs `python qnir_ref.py --eval-cbor --budget 100000`; identical `outcome`/`cause` and identical key lines (`B_hat`, `outcome`, `cause`, `Work(E)`, `n`, `final P1`, `qir-trace-root-1`) for `SUCCESS` cases. Fixtures are `qnlangc`-emitted envelopes with the key-3 profile text swapped to the test profile (read-only scratch re-encoder outside the repo).
1. `t93_unknown_prof.cbor`: `qir-prof-unknown-99` -> `REJECTION_BY_GATEWAY` both.
2. `t93_pure_emit.cbor`: `qir-prof-pure-1` (`may_emit=false`) + `OP_EMIT` -> `REJECTION_BY_GATEWAY` both. `t93_pure_no_emit.cbor`: `CONST`+`HALT`, no `OP_EMIT` -> `SUCCESS` both, `B_hat=32`, `Work(E)=32 U`, `n=3`, `final P1=cda7f5c17abce82e760aa7f1dbaa01a1bab84a1f0501120f1e74c420ceb2e77e`, trace root `d4579099...223bf4`.
3. `t93_strict_enc5.cbor`: `qir-prof-strict-1` (`enc_max=qir-enc-4`) on a `qir-enc-5` envelope -> `REJECTION_BY_GATEWAY` both. `t93_strict_depth5.cbor`: 5-callee `OP_CALL` chain -> `REJECTION_BY_GATEWAY` both (`c_max=4`). `t93_strict_ok.cbor`: valid `qir-enc-4` within bounds -> `SUCCESS` both, `B_hat=44`, `Work(E)=44 U`, `n=6`, `final P1=cc66eac04dfcac1816cfa8b8b0004a41234bd58a215503c9084efad162d0e300`, trace root `5562c9a6...c2b706`.

## Step 3 — staged verification (all waited; real exit codes; hard limits; no UNDECIDABLE)
1. `CARGO_INCREMENTAL=0 cargo test --offline -q` `src/qnir` (90s): **44/44 `SUCCESS`, EXIT=0** (41 + 3 T93). ~4.6s. `cargo build --release --offline` (90s): EXIT=0.
2. `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` (90s): `result: PASS` **84/84**, `E=5a438424...15da`, `trace=369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`, `F27/F6 PASS`.
3. Read-only `src/qnlangc/` full suite ONCE (540s): **91/91 `SUCCESS`, EXIT=0**. ~377.1s.
4. `git diff --check`: EXIT=0. (`core.whitespace=cr-at-eol`; CRLF files preserved, new text LF, no BOM.)

## Honest intermediate failures and fixes
- First full `src/qnlangc` run failed `stage1_emit::lexer_parser_emit_round_trip_in_rust_and_python`: my initial depth measure was the callee count (`24 > c_max=8`). A callee count is not a depth bound (the Stage-1 driver declares 24 callees at actual depth 1). Fixed to the exact longest `OP_CALL` chain via `calls::call_targets`/`declared_depth`.
- A second full run still failed because the `qnir` **release** binary was stale (depth fix built in debug only); rebuilt `--release` and the same driver is `SUCCESS` (`B_hat=17764`). Final full run 91/91.
- A debug-binary diagnostic execution of the 107 KB Stage-1 driver was started and then terminated after confirming admission (background exit code `4294967295` = killed); it was a read-only diagnostic, not a task process.

## Frozen artifacts (unchanged)
14-field CBOR `Rec`, `E`, `trace_root`, **84/84**, K/C/B/F27/F6; `E=5a438424...15da`, trace `369ada2b...5866`, `K=e83189cb00a56497`, `C=2c96b152f38a7d44`, `B=b6e8626488aa936a`. No `src/qnlangc*`, `docs/qnir*`, `docs/qnir_goldens.md`, `docs/dcc_profile.md`, `docs/_data/glossary`, `docs/index.md` edits. No `git gc`/`reflog expire`/reset-to-drop/delete.

## Step 4 — sync
Push via MCP `tools.github.push_files` if available, else authenticated `git push` (`GITHUB_PERSONAL_ACCESS_TOKEN`). `git fetch origin`; `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty; `git reset --hard origin/main`; `HEAD==origin/main` + `git diff HEAD --stat` empty.

## Remaining nuance (honest; not T93)
- `f_max` is enforced on the declared callee `argc` (the frame's declared argument values), not a full live-value analysis; `interp.rs` keeps its hardcoded runtime backstop (`depth >= 8`, `argc > 64`) because `src/qnir/src/interp.rs` is outside this task's edit list.
- `may_emit` is checked over entry and callee `OP_EMIT`; receipts born only through other paths are governed by the existing terminal-status rules.
- The `s_max=1024` DP-refusal path is shared (`b_hat` receives `profile.s_max` in both artifacts) but is not exercised by a committed T93 fixture: pure/strict profiles are unused by existing vectors, and a BR/JMP program exceeding 1024 DP states is not producible from QnLang (loops unroll straight-line). s_max=4096 behavior for every committed fixture is unchanged.
- `qir-prof-bootstrap-1` remains a legacy fixture alias of the bootstrap extension (T77 fixture); `qir-prof-golden-1` is a historical alias (comment only).
