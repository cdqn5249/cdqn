# Task Log: 2026-12-28_stage0-m21b-remove-dummy-exec

- **Task ID:** 2026-12-28_stage0-m21b-remove-dummy-exec
- **Date:** 2026-12-28
- **Scope:** stage0-m21b-remove-dummy-exec
- **Goal:** Add strict executor-only policy to `logs/PREAMBLE.md`, remove bogus `if nodes_executed == 0` double-execution branch added in `M21`, and gate test-only `exec_qir_module` under `#[cfg(test)]`.

## Resume Context (previous BLOCKED run)

The first attempt stopped because local `HEAD` was stale (`a4e13207228b0930ccc67cf2aea393147937b1d1`) vs `origin/main` (`d056b6659a5219e62a922397ce664f8a80fac655`), so `git diff` against local HEAD showed the whole M13..M21 delta. On resume, the two requested edits were already present in the working tree; this run verified them against `origin/main` and did not edit `src/src/runner.rs` or `logs/PREAMBLE.md` further.

## Status

- **Status:** DONE
- **Commit:** fc692dc3c3c3a8a19acb16233323314d0c1acbfc

## Verbatim Command Outputs

Working directory notes: commands 1–2 run from `C:\cdqn`; commands 3–5 run from `C:\cdqn\src`.

### Command 1: `git diff origin/main -- src/src/runner.rs` (exit 0)

Raw stdout is a **whole-file diff** (every line `-` then `+`) caused by line-ending normalization, not by content changes: `origin/main` stores this file as CRLF (1938 CRLF / 1938 LF lines) while local `core.autocrlf=true` normalizes the working-tree side to LF for diffing. First lines of raw stdout (verbatim):

```
diff --git a/src/src/runner.rs b/src/src/runner.rs
index 1904dda..5631e9e 100644
--- a/src/src/runner.rs
+++ b/src/src/runner.rs
@@ -1,1938 +1,1936 @@
-//! End-to-end Qexpr -> QNL\0QIR binary lowering, validation, and exact VM execution.
-//! Pure Rust std, zero external crates, zero unsafe code.
-
-use std::collections::HashMap;
-use std::time::Instant;
-
-use crate::eval::{e_enclosure, EvalHalt, Rat, Scaled2};
-use crate::mod_pk::{crt_recon, ModPkError, ModPkRing};
-use crate::receipt::{sha3_256, to_hex};
-use crate::qexpr::{check_qexpr, DEFAULT_MAX_SOURCE_BYTES};
```

Raw output is ~110 KB; full stdout saved locally (not pushed) at `C:\Users\dd_an\.local\share\opencode\shell\3c6a400fe9498890b33091d3ea986464d04ff2b6\sh_2bfb57a5c001MKLgERMyzjpyIm.out`. Raw diffstat:

```
 logs/PREAMBLE.md  |   61 +-
 src/src/runner.rs | 3874 ++++++++++++++++++++++++++---------------------------
 2 files changed, 1969 insertions(+), 1966 deletions(-)
```

Content verification diff (same command with `-c core.autocrlf=false` so both sides are compared as stored CRLF; exit 0), showing **only** the two requested M21b edits:

```
diff --git a/src/src/runner.rs b/src/src/runner.rs
index 1904dda..6f5c0e8 100644
--- a/src/src/runner.rs
+++ b/src/src/runner.rs
@@ -759,6 +759,7 @@ fn exec_qir_module_traced(
 }
 
 /// Executes a decoded + validated Spec 16 QirModule's first function.
+#[cfg(test)]
 pub fn exec_qir_module(m: &QirModule, inputs: &[RuntimeVal]) -> Result<Vec<RuntimeVal>, RunError> {
     exec_qir_module_traced(m, inputs).0
 }
@@ -891,9 +892,6 @@ pub fn run_qnl_file_monitored(path: &str, raw_args: &[i64]) -> (String, bool) {
 
     let t_exec = Instant::now();
     let (res, nodes_executed) = exec_qir_module_traced(&decoded, &inputs);
-    if nodes_executed == 0 {
-        let _ = exec_qir_module(&decoded, &inputs);
-    }
     let exec_us = t_exec.elapsed().as_micros();
 
     match res {
EXIT=0
```

### Command 2: `git diff origin/main -- logs/PREAMBLE.md` (exit 0)

Same CRLF normalization artifact on raw diff (every line `-` then `+`); raw diffstat for this file: `61 +-` (33 insertions, 28 deletions). Content verification diff (`-c core.autocrlf=false`, exit 0), showing **only** the appended Strict Executor-Only Policy section:

```
diff --git a/logs/PREAMBLE.md b/logs/PREAMBLE.md
index a51e771..19037d7 100644
--- a/logs/PREAMBLE.md
+++ b/logs/PREAMBLE.md
@@ -26,3 +26,8 @@ Read this file and the target list below **before** executing any task in `C:\cd
 - **Never hide compiler/runtime diagnostics:** Paste raw stdout, stderr, warnings, errors, and exact process exit codes verbatim. Never alter code merely to silence a diagnostic with `#[allow(...)]` or fake output.
 - **No pass-only expectations:** Treat non-zero exits, traps, warnings, and rejected inputs as valuable monitoring signals, not failures to conceal.
 - **Workflow metrics over unit-test count:** Prioritize end-to-end CLI workflow runs with explicit counters (`bytes`, `nodes`, `steps_spent`, `caps_checked`, `duration_ms`, `outcome`, `reject_code`, `receipt_tip`) recorded in task logs and receipts.
+
+## Strict Executor-Only Policy (Added 2026-12-28)
+- **Executor, not fixer/designer:** Apply ONLY the exact verbatim edits specified in the task prompt.
+- **No self-directed code edits:** Never modify task code to fix compiler errors, borrow errors, warnings, or test failures on your own initiative.
+- **STOP & report verbatim:** On any compile error, unexpected warning, test failure, or mismatch against the task text, STOP immediately, mark `BLOCKED` in `logs/index.md`, paste the exact raw stdout/stderr + exit code, and hand control back to the maintainer.
EXIT=0
```

### Command 3: `cargo build --release` (exit 0)

```
   Compiling qnlangc-stage0 v0.1.0 (C:\cdqn\src)
    Finished `release` profile [optimized] target(s) in 5.24s
EXIT=0
```

### Command 4: `cargo test --quiet` (exit 0)

```
running 58 tests
..........................................................
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

EXIT=0
```

### Command 5: `target/release/qnlangc-stage0 run ../examples/01_div_qr_exact_int.qnl 6 2 10` (exit 0)

```
OK run: qir_bytes=1049 qir_sha3=0x79112cf9dff5a37b validated_nodes=10 caps_checked=10 nodes_executed=10 steps_spent=4 lower_us=811 validate_us=39 exec_us=12 outcome=Val reject_code=none out=[Bool(true), Fuel(6)]
EXIT=0
```

## Files Created / Updated
- Updated `logs/PREAMBLE.md` (strict executor-only policy section appended)
- Updated `src/src/runner.rs` (removed `if nodes_executed == 0` double-execution block; added `#[cfg(test)]` on `exec_qir_module`)
- Created `logs/2026-12-28_stage0-m21b-remove-dummy-exec.md`
- Updated `logs/index.md` (existing row updated, not duplicated)

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `logs/PREAMBLE.md`, `src/src/runner.rs`, `logs/2026-12-28_stage0-m21b-remove-dummy-exec.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.
