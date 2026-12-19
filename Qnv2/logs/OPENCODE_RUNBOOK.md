# Qnv2 OpenCode Runbook

Qnv2-specific workflow. `docs/logs/OPENCODE_RUNBOOK.md` remains the frozen Qnv1 runbook; do not rewrite it for Qnv2.

## 1) Session Boot (`D(Session)`)

- Read: `Qnv2/logs/CONTEXT_BOOT.md`, `Qnv2/logs/OPENCODE_RUNBOOK.md`, `docs/simemp.md`, `docs/boc.md` (Point 1), `Qnv2/logs/index.md`.
- Verify: `git rev-parse HEAD`, `git rev-parse origin/main`, `git status -s`, `git diff HEAD --stat`, `git rev-list -n 1 qnv1-archive` (must be `8230484d1660f67b7ce52e2b840a0a47cf294325`).
- State baseline/phase from evidence (no guessing).

## 2) Mandatory Lineage Lookup & Lemma Rule

- Before designing/editing, search `Qnv2/logs/index.md` for all past matching `V2-T*` / `M*` / lemma tasks and read them completely.
- **For any lemma-verification task (`L₁..L₆`, `Θ₁..Θ₃`, `K₁`): MUST read `Qnv2/LEMMAS_DES0_1.md` in Step 0 and assert the exact committed lemma ID & statement** (never infer from chat text). New/changed statements require a new versioned artifact (Axiom 13).

## 3) Mandatory T260 DCC + Dependency Gate

Record before any edit:
- Governing profile: `des0-ref-0` (`uncalibrated`) unless a task explicitly binds another profile.
- Checked fields: `U_max`, `s_rem`, `seal_reserve`, `W_gate`, `taint`, `epoch`, `valid_until_epoch`, `breaker`, `d(t,t,hold)=0`, `alg_tag`.
- Upstream artifacts consumed -> downstream artifacts affected.
- Qnv1 freeze confirmation (`qnv1-archive` 8230484 unchanged).

## 4) No-Assumed-Stack / Epistemic Rules

- Do NOT introduce Rust/C/Wasm/`QnLang`-frontend dependencies into `Qnv2/` without explicit user decision.
- Isolated probes run in `$env:TEMP\` (+ WSL2 `/tmp/` for `ELF64` when needed); delete temp dirs after use; keep `C:\cdqn` read-only during probes.
- **Never** claim global "completeness"; use `HOLE_FREE_CERT` / `COVERED_DOMAIN` only for declared finite domains.
- Never invent crypto hashes. `Qcc` split: `sha3-384:` Outer/KDF, `blake3:` local non-secret only (forbidden on secret-tainted `Q(reuse)`), `sha-256:` interop floor.
- Keep 4 diagnostic channels observation-only (`metrics`, `error`, `opt_in_trace`, `causal_event` logical epoch); no wall clock in `H_pub`/canonical payload.
- Prefer visible typed errors/fallbacks (`REJECTION_BY_GATEWAY`, `BUDGET_EXHAUSTED`, `UNRESOLVED`, etc.); no silent pass/fallback.

## 5) Per-Task Persistence Rule

- Every committed `Qnv2` task MUST write `Qnv2/logs/v2-tXX-*.md` and update `Qnv2/logs/index.md` before sealing.
- Refresh `Qnv2/logs/CONTEXT_BOOT.md` when baseline/phase/next changes (`<= 40` lines, no self-hash amend loops).
- Update `docs/v2/` when publishing new milestones/receipts.
- Verify every persisted canonical receipt JSON: exact raw byte length + `sha3-384` + `sha-256`, no trailing newline, no BOM, `python -m json.tool` EXIT=0. If bytes differ from an expected string, record actual verified digests honestly.

## 6) Safety Gates

- Explicit strict allowlist per task; touch only allowlisted files.
- Hard 2-Try STOP Gate: on 2 failures, revert to clean allowlisted state and report.
- Wait for all processes before seal/push.
- `git diff --check` EXIT=0 and `git diff --cached --check` EXIT=0.
- LF, UTF-8, no BOM.
- Push with temp askpass if no TTY (never print token, delete shim). Post-push: `git fetch origin --tags`, `git diff -w --ignore-cr-at-eol --stat HEAD origin/main` empty, `git reset --hard origin/main`, confirm `HEAD == origin/main`, `qnv1-archive` unchanged, `git status -s` empty.
