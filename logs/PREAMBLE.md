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
