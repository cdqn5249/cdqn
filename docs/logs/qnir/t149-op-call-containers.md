---
layout: page
title: QnIR T149 OP_CALL/OP_RET rtag=2 linear containers (Rust==Python parity)
description: Implement the §8.2.1 container boundary convention identically in Rust and Python — signature decode at the four allow_ext positions, affine move with caller-sid invalidation, checked move-back at OP_RET — with 8 falsifiable parity fixtures
nav_exclude: true
---

# T149 — `OP_CALL`/`OP_RET` `rtag = 2` linear containers in QnIR

- Date: 2026-12-10.
- Baseline: `5845f28542ba79974b58672107f78057c2f33120` (`main == origin/main`, clean; T148 sealed).
- Scope (F19 QnIR-only, explicitly unfrozen): `src/qnir/src/{insn,calls,interp,main}.rs`, `src/qnir-py/qnir_ref.py`, `src/qnir/tests/t149_op_call_containers_parity.rs` + 8 `.cbor.b64` fixtures, this receipt, `docs/logs/qnir/index.md`, `docs/logs/CONTEXT_BOOT.md`. No `src/qnlangc*` (T150), no spec edits (`qnir_calls.md` §8.2.1 is the implemented text), corpus untouched.
- Pre-read (incl. §2 lineage lookup): T148 receipt + §8.2.1; `t118` (multi-block callee decode), `t121` (callee-frame miss consumption — the frame model this builds on), `t127` (exact peak liveness), `t137` (fixture/parity harness pattern); decode sites in `insn.rs` (`skip_bnd`, `dec_one_block`, OP_CALL arm), `interp.rs` (`dec_bnd`, `decode_exec_stream`, callee records, `OP_CALL`/`OP_RET`, `Transfer`), `calls.rs` (block-arg walk), `main.rs` (gateway argc), Python mirrors.

## Implementation (identical in Rust and Python)

- **Signature decode (`rtag = 2`):** new `BoundSig` (`Scalar{rtag,bound}` | `Container{subtype,cap,bounds}`) decoded by `dec_bound_sig` at exactly the §8.2.1 positions — key-9 `arg_bnds`/`ret_bnds`, callee block-0 `arg_bnds`, `OP_CALL` `ret_bnds` — with subtype ∈ {1,2} and `cap <= MAX_CAP` validated at decode; elsewhere rtag 2 rejects as an undeclared tag. Scalar decoding is byte-identical to the pre-T149 `dec_bnd` path. Key-9 arity/retc now come from parsed signatures (variable-length container sigs; the old bytes/4 assumption is gone). Container-bearing signature sets must match callee block-0 `arg_bnds` exactly (gateway rejection); pure-scalar legacy callees keep the pre-T149 tolerance (shipped fixtures declare block-0 arity independently — bit-preserved). `insn.rs`/`calls.rs` walkers skip container signatures subtype-deterministically to stay in sync.
- **Move semantics:** at `OP_CALL`, each container argument resolves its live `(sid, iid)` instance in the caller context, is checked against the declared signature (subtype equal; instance `cap_bnd`/`elem_bnd` within declared bounds; table keys within `key_bnd`), and is rebound into the callee's positional parameter sid; the caller sid is removed from the suspended `saved_current` (post-call access or a duplicate pass of the same sid is deterministically `EXPRESSION_TOO_COMPLEX`). Callee COW minting never mutates the incoming instance. At `OP_RET`, a sole container return is signature-checked and moved back into the caller's destination sid (`Transfer::RetContainer`); a container signature in any multi-return position rejects. Scalar discipline (`ref_int`, first-return bound) unchanged.
- **Accounting:** unchanged — handles are ordinary live sids in `peak_live_values`/`F_max`; `OP_CALL`/`OP_RET` charges untouched; compositional fold untouched.
- **Error mapping parity:** decode-time tag/signature illegality surfaces as the shipped `E_WIRE_MISMATCH (unknown …)` decode verdict in both artifacts; block-0 signature mismatch surfaces as the shipped `EVAL_FAIL callee block-0 arg_bnds mismatch (K6a)` line in both.

## Tests (`t149_op_call_containers_parity.rs`, 8 fixtures)

1. `t149_arr_pass_return` — array in, callee `ARR_SET` append + `ARR_LEN`, array return, caller `ARR_LEN`: `SUCCESS`, `B_hat = 84`, parity.
2. `t149_tbl_pass_return` — table in, callee `TBL_SET`, caller `TBL_GET` hit on returned table: `SUCCESS`, `B_hat = 88`, parity.
3. `t149_arr_alias_after_move` — caller reads the moved sid after return: `EXPRESSION_TOO_COMPLEX` (`undefined sid 4`), parity.
4. `t149_arr_duplicate_arg` — same container sid twice in one call: `EXPRESSION_TOO_COMPLEX`, parity.
5. `t149_subtype_mismatch` / `t149_cap_mismatch` — instance vs signature: `EXPRESSION_TOO_COMPLEX`, parity.
6. `t149_block0_sig_mismatch` — key-9 cap 8 vs block-0 cap 16: identical `EVAL_FAIL … (K6a)` line, parity.
7. `t149_rtag2_const_disallowed` — `rtag = 2` in a CONST bound: identical `E_WIRE_MISMATCH (unknown result type tag)`, parity.

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| FAILURE | targeted `--test t149_op_call_containers_parity` build attempt 1 | `E0061` — second `dec_one_block` caller missed the new `first_block` arg | 101 | — |
| FAILURE | full `src/qnir` suite try 1 | 5 main.rs unit tests rejected by the new static argc/retc check (legacy hand-built fixtures declare empty sig bytes) → check scoped to non-empty signature sets | 101 | 7.17 s |
| FAILURE | full suite try 2 | 2 t123 fixtures: strict block-0 equality vs shipped declarations (block-0 arity 0 vs key-9 argc 1) → equality scoped to container-bearing sig sets | 101 | 6.99 s |
| SUCCESS | `--test t149_op_call_containers_parity` | **8/8** | 0 | 1.24 s |
| SUCCESS | full `CARGO_INCREMENTAL=0 cargo test --offline -q` in `src/qnir` (90 s cap) | **84/84** (76 + 8 new) | 0 | 9.69 s |
| SUCCESS | `python src/qnir-py/qnir_ref.py docs/qnir_goldens.md` | `result: PASS`, 84/84 vectors; E digest `5a438424…15da` | 0 | — |
| SUCCESS | `--fixture K/C/B/F27/F6` (Rust + Python, correct arg order) | all PASS rc=0 both artifacts | 0 | — |
| SUCCESS | `cargo build --release --offline -q` in `src/qnir` + release eval of `t149_arr_pass_return` | built; `B_hat = 84`, `SUCCESS` | 0 | — |
| SUCCESS | `git diff --check` + scope | EXIT=0; only `src/qnir/`, `src/qnir-py/`, qnir logs/boot | 0 | not timed |

Each failure was diagnosed from the exact compiler/test trace before the next try. All processes awaited; exit codes captured unmasked. No `UNDECIDABLE` events.

## Frozen artifacts

`84/84` golden corpus and K/C/B/F27/F6 digests bit-identical (verified above); no corpus/fixture byte changed. `src/qnir` **84/84**. QnIR `[PENDING]`, QnLang `[PENDING]`. Sealed by the T149 commit recorded in `git log` (no self-hash amend). T150 (QnLang gate/lowering) is next.
