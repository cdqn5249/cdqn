# BOC Policy & Overall Project Context Complement

- **Visibility:** `PUBLIC` (zero local paths, secrets, or gitignored data)
- **Purpose:** Durable context complement for contributors and AI agent sessions working on `cdqn` (`Qn` / `Qm`).

## 1. Best of Choices (`BOC`) Policy
When choosing between valid implementation or specification options:
1. Choose the option that best preserves or improves **`Qn` universe consistency**.
2. Among those, choose the **most explicit** option (zero implicit casts, zero hidden assumptions, deterministic traps/halting).
3. If still undecidable, choose by **dependency priority** (specs before proofs/implementations; foundation layers before extensions).

## 2. Verified `Qn` Universe Roots
- **Spec depth-0 roots (`Spec 03 v2`, `Spec 04 v3`):**
  1. Metric/unit structure `(S, d, γ, u₀ = 1)` with `site : NodeID → S`.
  2. Unit entity `I` (`supp = ∅`, `b = H = W = T = 0`, no `τ`) and `A1 [AXIOM]` (`I ▷ X = X ▷ I = X ⊗ I = I ⊗ X = X`).
  3. Scale quantum `u_z = β^(-z)·u₀` (`β = 2` internal, `10` display) generating `Scaled[β,z]`, `Rat`, `ExactReal` (`k_hi - k_lo ≤ 2`, `Bool3`), and `Mod[p,k]` (`Spec 19 v1`).
- **Lean 4 (`proofs/`):** Pure `Init` (zero `axiom` declarations). Zero-dependency roots: `Ev`, `Cost`, `Caps`, `Cap`, `Opcode`, `SpGraph`, `PureExpr`, `Reach`.

## 3. Terminology & Hygiene Rules
- **`Anchor` = `A7` only:** Data-dependency dominance node (`Down_dep(%a)`, `|Down_dep(%a)| ≥ m ≥ 2`, `Spec 04 v3` §2.A.2). Do **not** reuse `anchor` for unrelated future `Qnn` concepts.
- **Immutability:** Never edit published `spec/*.v<M>.md` files in place; supersede with `.v<M+1>.md` and update `spec/00_index.v2.md`.
- **Size limit:** Every `spec/` file stays `≤ 1,500` tokens (`≤ 6,000` chars and `≤ 180` lines).
- **Visibility:** Never add normative `PUBLIC → LOCAL` dependencies (`spec/08*`, `profiles/`, `receipts/`, `review/`, `logs/CHAT_BOOT.md` are local-only/gitignored).
- **Known stale `Depends On` pins (tracked for future v-bumps):** `spec/02.v4` (`10.v1`→`v2`), `spec/03.v2` (`02.v2`→`v4`), `spec/13.v1` (`04.v2`/`10.v1`→`v3`/`v2`).

## 4. `Qm` & Agent-Doc Status
- **Active `Qm` design track:** `Spec 19 v1` (`Mod[p,k]`, `v_p`, `|·|_p`, Hensel lift, CRT, `(z, p^k)` coupling). Next dependencies: `proofs/qn_qm_mod_pk.lean`, `Spec 18 v2` (activating `0x15–0x18`), concrete `φ` existence (`Spec 13` §5), Machin `π` tail-bound.
- **Stage-0 prototype (`src/`):** `qnlangc-stage0`, zero external crates, `#![forbid(unsafe_code)]`, 42/42 tests passing. Next runtime milestone: `loop`/`match`/`refine` in `runner.rs` + real `--receipt <path>` in `expose_full.rs`.
- **Offline agent CLI docs:** Planned (no `SKILL.md` or `guide`/`op-sig` subcommand exists yet).
