# Task Log: 2026-12-30_stage0-m32b-eol-readme

- **Task ID:** 2026-12-30_stage0-m32b-eol-readme
- **Date:** 2026-12-30
- **Scope:** stage0-m32b-eol-readme
- **Goal:** Normalize tracked `src/src/*.rs` and `examples/*.qnl` to LF matching `.gitattributes`, and sync `README.md` / `docs/BOC_CONTEXT.md` for M32a/M32b (`73/73`).

## Changes
- Normalized CRLF -> LF (pure byte replace, UTF-8 preserved) on 14 files: `src/src/cache.rs`, `src/src/eval.rs`, `src/src/expose_full.rs`, `src/src/exposer.rs`, `src/src/kernel.rs`, `src/src/main.rs`, `src/src/module.rs`, `src/src/qir_bin.rs`, `src/src/receipt.rs`, `src/src/wal.rs`, `src/src/wtc.rs`, `examples/01_div_qr_exact_int.qnl`, `examples/02_exact_real_refine_e.qnl`, `examples/03_tensor_share_loop.qnl`.
- `README.md`: updated status to `73/73` with `01-08 + lib + pkg.qnl.lock`, refreshed `src/` summary, added `ex08` run/expose quick-start commands.
- `docs/BOC_CONTEXT.md`: updated Stage-0 count to `73/73` and range to `M19..M32b`, appended `M32a` and `M32b` bullets.

## Verification
- `git diff --ignore-all-space -- src/src examples`: empty, exit 0 (zero non-whitespace diffs).
- `cargo test --manifest-path src\Cargo.toml`: 73 passed; 0 failed; 0 warnings; exit 0.
- `ex06` run: `qir_bytes=1209 qir_sha3=0xad8e4535448ac355 ... io_bytes=9 out=[Ok(Bytes(cap=679, len=679, sha3=0x4a065f343635f898, head="QNL:SRC:1\n# Exam...")), Bytes(cap=9, len=9, text="QNL:SRC:1", sha3=0x587c26798be1c125), IoTok(2), Fuel(3)]`.
- `ex08` run: unchanged `qir_bytes=1631 qir_sha3=0x135421a7bc7532da ... out=[Int(18), Fuel(9)]`.

## Push Method
- GitHub MCP `push_files` to `cdqn5249/cdqn` branch `main`.
- Code commit: `ef9142708901157c93bd2bcde1e368f6bc46769d`.

## Status
- **Status:** DONE
- **Commit:** ef9142708901157c93bd2bcde1e368f6bc46769d
