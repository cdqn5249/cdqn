# Task Log: 2026-12-28_process-hardening-m20

- **Task ID:** 2026-12-28_process-hardening-m20
- **Date:** 2026-12-28
- **Scope:** process-hardening-m20
- **Goal:** Lock anti-cheating verbatim reporting, spec freeze (`00`–`20`), `exec_qnl_structured` freeze, and workflow-metrics rules in `logs/PREAMBLE.md`; capture unfiltered end-to-end CLI workflow baseline (stdout + stderr + exit codes).

## Raw Workflow Outputs (verbatim, unfiltered)

### 1. `cargo build --release`
```
    Finished `release` profile [optimized] target(s) in 0.01s
EXIT=0
```

### 2. `target/release/qnlangc-stage0 check ../examples/01_div_qr_exact_int.qnl`
```
OK file=../examples/01_div_qr_exact_int.qnl templates=1 imports=0 fns=1 bindings=5 why_notes=1
EXIT=0
```

### 3. `target/release/qnlangc-stage0 run ../examples/01_div_qr_exact_int.qnl 6 2 10`
```
OK run: qir_bytes=1049 validated_nodes=10 out=[Bool(true), Fuel(6)]
EXIT=0
```

### 4. `target/release/qnlangc-stage0 run ../examples/01_div_qr_exact_int.qnl 7 0 10`
```
ERR Halt(TrapDivByZero)
EXIT=1
```

### 5. `target/release/qnlangc-stage0 qir-demo`
```
OK qir_demo: bytes=651 roundtrip=true validated_nodes=5
EXIT=0
```

### 6. `target/release/qnlangc-stage0 wtc-demo`
```
OK wtc_demo: bytes=227 steps=3 classical=false claim=0xdef0bc60f1b8c860 class_prop_ok=true class_extract_blocked=true
EXIT=0
```

### 7. `target/release/qnlangc-stage0 qm-demo`
```
OK qm_demo: ex02=[Variant { tag: "Exact", payload: Bool(true) }, Fuel(4)] ex03=[Scaled(Scaled2 { k: 10, z: 4 }), Fuel(6)] ex04=[ModPk { p: 7, k: 2, r: 10 }, Int(-5), Fuel(8)]
EXIT=0
```

### 8. `target/release/qnlangc-stage0 mod-pk-demo`
```
OK mod_pk_demo: bal(-5)=-5 m4_bal(2)=-2 hensel(7->49)=10 crt=8/15
EXIT=0
```

### 9. `target/release/qnlangc-stage0 guide`
```
=== qnlangc-stage0 guide (offline, Spec 02 v4 / 03 v2 / 18 v2 / 19 v1) ===
Header: QNL:SRC:1 (max_source_bytes=1MiB). NEVER write ev= or ev: in source.
Zero synonyms: use lit(...) (never const(...) or const_rat(...)).
Sigils (1:1, no overloading):
  %v SSA val | $f fn/tpl/lemma | @s0 site | <T> type param | [k=v] card
  {..} body  | (..) args/tuple | : type   | = bind/kv    | -> ret | => arm | # comment
Cards: site=@(s0), cap=none|share, fuel=(steps,W,T,rec,b_max,z_max), use=$tpl, why="..."
Halting: DivByZero, Exhausted, Indeterminate(Bool3), NonInvertible(p), SingularLift(p).
No implicit casts across Int / Scaled / Rat / ExactReal / Mod<p,k>.
CLI: check <p> | run <p> [args] | qm-demo | mod-pk-demo | wtc-demo
     expose <p> [summary|audit] | expose-full-demo [--receipt <p>] | guide | op-sig [name]
Note: guide/op-sig cover language rules only; follow repo logs/PREAMBLE.md for workflow.
EXIT=0
```

### 10. `target/release/qnlangc-stage0 op-sig mod_pk`
```
[mod_pk] mod_add: mod_add(p, k, a, b) -> Mod<p,k>
[mod_pk] mod_sub: mod_sub(p, k, a, b) -> Mod<p,k>
[mod_pk] mod_mul: mod_mul(p, k, a, b) -> Mod<p,k>
[mod_pk] mod_neg: mod_neg(p, k, a) -> Mod<p,k>
[mod_pk] mod_inv: mod_inv(p, k, a) -> Mod<p,k> (NonInvertible(p) if gcd(a,p)!=1)
[mod_pk] mod_pow: mod_pow(p, k, a, exp, f:Fuel) -> (Mod<p,k>, Fuel)
[mod_pk] bal: bal(p, k, a) -> Int<64> (exact lift iff 2|n| < p^k)
[mod_pk] vp_k: vp_k(p, k, a) -> Int<64> (min(v_p(a), k); 0 -> k)
[mod_pk] hensel_step: hensel_step(p, k, r, f_r, df_r) -> Mod<p,k+1> (NotARoot / SingularLift)
[mod_pk] crt_pair: crt_pair(p1, k1, r1, p2, k2, r2) -> (Int<64>, Int<64>) (NotCoprime if p1=p2)
EXIT=0
```

### 11. `target/release/qnlangc-stage0 expose-full-demo`
```
=== Qn Full Exposure (audit): $is_exact_int ===
Ev: Proved + ReceiptAttached (reconcile per bound) | wtc_bytes=209 steps=3 hyps=1 classical=false counterexample=false
Cards: 4 | Receipt chain: verified (records=1)
Rationale [author note, non-verified]: Inside Q, p/q is an integer iff remainder r is 0; den of 0 halts Trap(DivByZero)
Linked counterexample: den=0 triggers Halted(Trap(DivByZero))
--- Per-Qn Cards (audit) ---
L9 %z : Int<64> = lit | up_deps=[none] | use=$cpu | site=@(s0) cap=none fuel=(1,1,1,0,64,0) | sha3-256=0x0866a5bd798e0b34
L10 %q,%r : Int<64>, Int<64> = div_qr | up_deps=[%den, %num] | use=$cpu | site=@(s0) cap=none fuel=(1,1,1,0,64,0) | sha3-256=0x3792fb42d0763d18
L11 %ok : Bool = cmp_eq | up_deps=[%r, %z] | use=$cpu | site=@(s0) cap=none fuel=(1,1,1,0,64,0) | sha3-256=0x37f6f2f36ec014fc
L12 %f1 : Fuel = sub_chk | up_deps=[%f0] | use=$cpu | site=@(s0) cap=none fuel=(1,1,1,0,64,0) | sha3-256=0x09f71ae475080b56
--- QNL\0WTC Proof Steps (audit) ---
claim_digest=0x2c1edc1c955e9087
S0 rule=hyp_ref prems=[none] goal="den != 0" | why=[author note, non-verified] Precondition prevents Trap(DivByZero)
S1 rule=rewrite_qbypass prems=[0] goal="6 = 3 * 2 + 0" | why=automated decision step — no rationale note attached
S2 rule=refl prems=[1] goal="div_qr(6, 2).rem = 0" | why=automated decision step — no rationale note attached
--- Receipt Chain (audit) ---
record alg=sha3-256 prev=0x0000000000000000000000000000000000000000000000000000000000000000 digest=0x080b1d6e3ae37818aa92d5175fc2314d95267a7ae5681f16f0c505fd5dfd15ff sig=local-unsigned id=0 name=eval_examples_exact dialect=local warmup=1 N=5 outcome=Val min_ms=0.0020 p50_ms=0.0020 p99_ms=0.0020 max_ms=0.0020 var=0.000000 energy_J=NOT_AVAILABLE pmu_misses=NOT_AVAILABLE
Honest Boundaries:
- Author why= notes are non-hashed and non-verified prose.
- Deductive proof holds within model assumptions; Goedel/Richardson limits apply.
EXIT=0
```

## Observed Monitoring Gaps
- **`duration_ms`:** Absent from all 11 commands. Only command 11 prints synthetic receipt timing (`min_ms/p50_ms/p99_ms/max_ms=0.0020` hardcoded), and command 1 prints cargo's `Finished ... in 0.01s` (not a workflow counter).
- **`steps_spent`:** Absent from all commands. Command 3 prints `out=[Bool(true), Fuel(6)]` (remaining fuel only); commands 6/11 print WTC `steps=3` (proof steps, not execution steps).
- **`caps_checked`:** Absent from all 11 commands (no capability counter emitted even by `validate_module`).
- **`reject_code`:** Absent as a structured field. Command 4 emits `ERR Halt(TrapDivByZero)` + `EXIT=1` (unstructured stderr; no `reject_code=` key).
- **`receipt_tip`:** Absent from all 11 commands. Command 11 verifies a receipt chain (`verified (records=1)`) but does not print `tip=0x...`; `tip` is printed only by the `receipt` command (not in this 11-command set).
- **`bytes` / `nodes`:** Present on command 3 (`qir_bytes=1049 validated_nodes=10`), command 5 (`bytes=651 ... validated_nodes=5`), command 6 (`bytes=227`), and command 11 (`wtc_bytes=209`); absent from commands 2, 4, 7, 8, 9, 10.
- **Structured dual-path metrics:** Commands 7 (`qm-demo`) and 8 (`mod-pk-demo`) print `Fuel(...)` values in outputs but no explicit `duration_ms`, `caps_checked`, `reject_code`, or receipt linkage.

## Files Created / Updated
- Updated `logs/PREAMBLE.md`
- Created `logs/2026-12-28_process-hardening-m20.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `logs/PREAMBLE.md`, `logs/2026-12-28_process-hardening-m20.md`, `logs/index.md`.
- NOT pushed: `logs/CHAT_BOOT.md`, `src/Cargo.lock`, `src/target/`, `spec/08*`, `review/`, `profiles/`, `receipts/`.

## Status
- **Status:** DONE
- **Commit:** 09e984ba699e0ec0fa7236aa0a59fd99df00ea19
