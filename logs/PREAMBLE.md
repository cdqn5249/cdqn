# OpenCode Task Preamble (Read First)

Read this file and the target list below **before** executing any task in `C:\cdqn`.

## Boot Checklist (Every New Task / After Model Swap)
1. Read `logs/index.md`.
2. Read the most recent log file(s) in `logs/` matching the task's `SCOPE`.
   - If the same `SCOPE` is already marked `DONE` and the user did not write `OVERRIDE`, **STOP** and report it.
3. Read ONLY the files explicitly named by the current task (do not scan unrelated folders).
4. Record `IN_PROGRESS` in `logs/index.md` before making edits.

## Execution Guards
- Keep diffs minimal and scoped strictly to the task.
- Never modify `README.md`, `LICENSE.md`, or past task logs unless explicitly instructed.
- Never commit `logs/CHAT_BOOT.md` (local-only handoff file).
- Max **2 retries** on any failing command or MCP tool call. On 2nd failure, write the exact error into `logs/<task-id>.md`, mark `BLOCKED` in `logs/index.md`, and **STOP**.
- Never claim a push succeeded without a real commit SHA returned by the tool.

## Closeout Checklist
1. Write `logs/<task-id>.md`: Goal, Scope, Files Changed, Push Method, Commit SHA (or error), Status (`DONE` | `BLOCKED`).
2. Update the row in `logs/index.md` with final Status and Commit SHA.

## Verbatim Monitoring & Anti-Sycophancy Guards (Added 2026-12-28)
- **Specs `00`–`20` frozen:** Do not create new `spec/*.md` files unless the maintainer explicitly writes `OVERRIDE_SPEC`.
- **`exec_qnl_structured` frozen:** Do not add new features to the text interpreter in `runner.rs`; converge runtime work onto `Qexpr -> QNL\0QIR -> validate_module -> exec_qir_module`.
- **Never hide compiler/runtime diagnostics:** Paste raw stdout, stderr, warnings, errors, and exact process exit codes verbatim. Never alter code merely to silence a diagnostic with `#[allow(...)]` or fake output.
- **No pass-only expectations:** Treat non-zero exits, traps, warnings, and rejected inputs as valuable monitoring signals, not failures to conceal.
- **Workflow metrics over unit-test count:** Prioritize end-to-end CLI workflow runs with explicit counters (`bytes`, `nodes`, `steps_spent`, `caps_checked`, `duration_ms`, `outcome`, `reject_code`, `receipt_tip`) recorded in task logs and receipts.

## Strict Executor-Only Policy (Added 2026-12-28)
- **Executor, not fixer/designer:** Apply ONLY the exact verbatim edits specified in the task prompt.
- **No self-directed code edits:** Never modify task code to fix compiler errors, borrow errors, warnings, or test failures on your own initiative.
- **STOP & report verbatim:** On any compile error, unexpected warning, test failure, or mismatch against the task text, STOP immediately, mark `BLOCKED` in `logs/index.md`, paste the exact raw stdout/stderr + exit code, and hand control back to the maintainer.
