-- Core Qn v2/v3/v4 pure derivations — Part 1 (pure Lean 4 Init, no Mathlib, no sorry)
-- Verified on live.lean-lang.org (Lean v4.38.0-rc2): 0 errors, 0 warnings.
-- Covers:
--   1. A8 capability non-expansion by structural induction over qir:v1 node kinds
--      + 28-opcode requirement check (Spec 04 v3 / Spec 11 v2)
--   2. General ExactReal width-2 bound for ALL M > 0 using floor/ceil (Spec 03 v2 / 12 v1)
--   3. Sound signed interval arithmetic (Neg, Add, Sub, Mul, Div zero-exclusion)
--   4. Self-certifying Sqrt bracket soundness (Spec 12 v1)
--   5. Constructive e tail-bound comparison core: (n+2)*n < (n+1)*(n+1) (Spec 12 v1)

namespace QnCorePart1

-- ============================================================
-- 1. A8 Capability Non-Expansion (Structural Induction)
-- ============================================================
inductive Cap where
  | fuse
  | share
  | relaySign
  | threshold
  | mmio
  | dma
  | atomic
  | priv
  deriving DecidableEq, Repr

abbrev CapSet := Cap → Bool

def subset (a b : CapSet) : Prop :=
  ∀ c, a c = true → b c = true

def meet (a b : CapSet) : CapSet :=
  fun c => a c && b c

theorem subset_refl (a : CapSet) : subset a a :=
  fun _ h => h

theorem subset_trans {a b c : CapSet} (h1 : subset a b) (h2 : subset b c) :
    subset a c :=
  fun x hx => h2 x (h1 x hx)

theorem meet_sub_left (a b : CapSet) : subset (meet a b) a := by
  intro c h
  exact (Bool.and_eq_true (a c) (b c) |>.mp h).1

theorem meet_sub_right (a b : CapSet) : subset (meet a b) b := by
  intro c h
  exact (Bool.and_eq_true (a c) (b c) |>.mp h).2

inductive QirNode where
  | root (granted : CapSet)
  | leaf (req : CapSet)
  | unary (req : CapSet) (a : QirNode)
  | binary (req : CapSet) (a b : QirNode)
  | loopNode (req : CapSet) (init body : QirNode)
  | matchNode (req : CapSet) (scrut a1 a2 a3 : QirNode)
  | rawAsm (req : CapSet) (ctx : QirNode)

def effCaps (profile : CapSet) : QirNode → CapSet
  | .root g => meet g profile
  | .leaf r => meet r profile
  | .unary r a => meet r (effCaps profile a)
  | .binary r a b => meet r (meet (effCaps profile a) (effCaps profile b))
  | .loopNode r i b => meet r (meet (effCaps profile i) (effCaps profile b))
  | .matchNode r s a1 a2 a3 =>
      meet r (meet (effCaps profile s)
        (meet (effCaps profile a1)
          (meet (effCaps profile a2) (effCaps profile a3))))
  | .rawAsm r ctx => meet r (effCaps profile ctx)

theorem a8_never_exceeds_profile (profile : CapSet) (n : QirNode) :
    subset (effCaps profile n) profile := by
  induction n with
  | root g => exact meet_sub_right g profile
  | leaf r => exact meet_sub_right r profile
  | unary r _ ih => exact subset_trans (meet_sub_right r _) ih
  | binary r _ _ iha _ =>
      exact subset_trans (meet_sub_right r _) (subset_trans (meet_sub_left _ _) iha)
  | loopNode r _ _ ihi _ =>
      exact subset_trans (meet_sub_right r _) (subset_trans (meet_sub_left _ _) ihi)
  | matchNode r _ _ _ _ ihs _ _ _ =>
      exact subset_trans (meet_sub_right r _) (subset_trans (meet_sub_left _ _) ihs)
  | rawAsm r _ ih => exact subset_trans (meet_sub_right r _) ih

theorem a8_unary_non_expanding (profile r : CapSet) (a : QirNode) :
    subset (effCaps profile (.unary r a)) (effCaps profile a) :=
  meet_sub_right r (effCaps profile a)

theorem a8_binary_non_expanding (profile r : CapSet) (a b : QirNode) :
    subset (effCaps profile (.binary r a b)) (effCaps profile a) ∧
    subset (effCaps profile (.binary r a b)) (effCaps profile b) :=
  ⟨subset_trans (meet_sub_right r _) (meet_sub_left _ _),
   subset_trans (meet_sub_right r _) (meet_sub_right _ _)⟩

theorem a8_raw_asm_non_expanding (profile r : CapSet) (ctx : QirNode) :
    subset (effCaps profile (.rawAsm r ctx)) (effCaps profile ctx) :=
  meet_sub_right r (effCaps profile ctx)

-- Explicit mapping across the 28 qir:v1 opcodes (Spec 11 v2)
inductive Opcode where
  | opConst | opToRat | opToExactReal | opRefine | opUnitI
  | opAdd | opSub | opMul | opDivQr | opCmp
  | opVariant | opMatch | opFn | opCall | opLoop | opRet
  | opTensorMk | opTensorIdx | opTensorContract | opShare
  | opRewrite | opApplyLemma
  | opMmioRead | opMmioWrite | opMmioRmw | opDmaXfer | opAtomicFence | opRawAsm
  deriving DecidableEq, Repr

def capOnly (target : Cap) : CapSet := fun c => c == target
def capNone : CapSet := fun _ => false

def opcodeReq : Opcode → CapSet
  | .opShare => capOnly .share
  | .opMmioRead | .opMmioWrite | .opMmioRmw => capOnly .mmio
  | .opDmaXfer => capOnly .dma
  | .opAtomicFence => capOnly .atomic
  | .opRawAsm => capOnly .priv
  | _ => capNone

theorem a8_raw_asm_requires_priv (profile : CapSet) (ctx : QirNode) :
    (effCaps profile (.rawAsm (opcodeReq .opRawAsm) ctx) .priv = true) →
    effCaps profile ctx .priv = true :=
  fun h => a8_raw_asm_non_expanding profile (opcodeReq .opRawAsm) ctx .priv h

-- ============================================================
-- 2. General ExactReal Width-2 Bound (ALL M > 0)
-- ============================================================
theorem exact_real_floor_ceil_width2 (M a b : Int)
    (hM : 0 < M) (hab : a ≤ b) (hw : b - a ≤ M) :
    0 ≤ (b + M - 1) / M - a / M ∧ (b + M - 1) / M - a / M ≤ 2 := by
  have hne : M ≠ 0 := by omega
  have h1 : M * (a / M) + a % M = a := Int.mul_ediv_add_emod a M
  have h2 : 0 ≤ a % M := Int.emod_nonneg a hne
  have h3 : a % M < M := Int.emod_lt_of_pos a hM
  have h4 : M * ((b + M - 1) / M) + (b + M - 1) % M = b + M - 1 :=
    Int.mul_ediv_add_emod (b + M - 1) M
  have h5 : 0 ≤ (b + M - 1) % M := Int.emod_nonneg (b + M - 1) hne
  have h6 : (b + M - 1) % M < M := Int.emod_lt_of_pos (b + M - 1) hM
  have hd : M * ((b + M - 1) / M - a / M) = M * ((b + M - 1) / M) - M * (a / M) :=
    Int.mul_sub M ((b + M - 1) / M) (a / M)
  constructor
  · if hlt : (b + M - 1) / M - a / M < 0 then
      have hle : (b + M - 1) / M - a / M ≤ -1 := by omega
      have hm : M * ((b + M - 1) / M - a / M) ≤ M * (-1) :=
        Int.mul_le_mul_of_nonneg_left hle (by omega)
      have hn : M * (-1) = -M := by rw [Int.mul_neg, Int.mul_one]
      omega
    else
      omega
  · if hle : (b + M - 1) / M - a / M ≤ 2 then
      exact hle
    else
      have hge : (3 : Int) ≤ (b + M - 1) / M - a / M := by omega
      have hm : M * 3 ≤ M * ((b + M - 1) / M - a / M) :=
        Int.mul_le_mul_of_nonneg_left hge (by omega)
      have hc : M * 3 = 3 * M := Int.mul_comm M 3
      omega

-- ============================================================
-- 3. Sound Signed Interval Arithmetic (Spec 12 v1)
-- ============================================================
theorem interval_neg {a_lo a_hi x : Int} (h1 : a_lo ≤ x) (h2 : x ≤ a_hi) :
    -a_hi ≤ -x ∧ -x ≤ -a_lo := by omega

theorem interval_add {a_lo a_hi b_lo b_hi x y : Int}
    (hx1 : a_lo ≤ x) (hx2 : x ≤ a_hi) (hy1 : b_lo ≤ y) (hy2 : y ≤ b_hi) :
    a_lo + b_lo ≤ x + y ∧ x + y ≤ a_hi + b_hi := by omega

theorem interval_sub {a_lo a_hi b_lo b_hi x y : Int}
    (hx1 : a_lo ≤ x) (hx2 : x ≤ a_hi) (hy1 : b_lo ≤ y) (hy2 : y ≤ b_hi) :
    a_lo - b_hi ≤ x - y ∧ x - y ≤ a_hi - b_lo := by omega

private theorem mul_linear_bound (u a b c : Int) (ha : a ≤ b) (hb : b ≤ c) :
    min (u * a) (u * c) ≤ u * b ∧ u * b ≤ max (u * a) (u * c) := by
  if hu : 0 ≤ u then
    have h1 : u * a ≤ u * b := Int.mul_le_mul_of_nonneg_left ha hu
    have h2 : u * b ≤ u * c := Int.mul_le_mul_of_nonneg_left hb hu
    omega
  else
    have hnu : 0 ≤ -u := by omega
    have h1 : (-u) * a ≤ (-u) * b := Int.mul_le_mul_of_nonneg_left ha hnu
    have h2 : (-u) * b ≤ (-u) * c := Int.mul_le_mul_of_nonneg_left hb hnu
    have e1 : (-u) * a = -(u * a) := Int.neg_mul u a
    have e2 : (-u) * b = -(u * b) := Int.neg_mul u b
    have e3 : (-u) * c = -(u * c) := Int.neg_mul u c
    omega

theorem interval_mul {a_lo a_hi b_lo b_hi x y : Int}
    (hx1 : a_lo ≤ x) (hx2 : x ≤ a_hi) (hy1 : b_lo ≤ y) (hy2 : y ≤ b_hi) :
    min (min (a_lo * b_lo) (a_lo * b_hi)) (min (a_hi * b_lo) (a_hi * b_hi)) ≤ x * y ∧
    x * y ≤ max (max (a_lo * b_lo) (a_lo * b_hi)) (max (a_hi * b_lo) (a_hi * b_hi)) := by
  have hy := mul_linear_bound x b_lo y b_hi hy1 hy2
  have hlo := mul_linear_bound b_lo a_lo x a_hi hx1 hx2
  have hhi := mul_linear_bound b_hi a_lo x a_hi hx1 hx2
  have c1 : x * b_lo = b_lo * x := Int.mul_comm x b_lo
  have c2 : x * b_hi = b_hi * x := Int.mul_comm x b_hi
  have c3 : a_lo * b_lo = b_lo * a_lo := Int.mul_comm a_lo b_lo
  have c4 : a_hi * b_lo = b_lo * a_hi := Int.mul_comm a_hi b_lo
  have c5 : a_lo * b_hi = b_hi * a_lo := Int.mul_comm a_lo b_hi
  have c6 : a_hi * b_hi = b_hi * a_hi := Int.mul_comm a_hi b_hi
  omega

theorem interval_div_guard {b_lo b_hi y : Int}
    (hy1 : b_lo ≤ y) (hy2 : y ≤ b_hi) (hz : 0 < b_lo ∨ b_hi < 0) :
    y ≠ 0 := by omega

-- ============================================================
-- 4. Self-Certifying Sqrt Bracket Soundness (Spec 12 v1)
-- ============================================================
theorem sqrt_cert_sound (lo hi r a : Nat)
    (hlo : lo * lo ≤ a) (hhi : a ≤ hi * hi) (hsq : r * r = a) :
    lo ≤ r ∧ r ≤ hi := by
  constructor
  · if hlt : r < lo then
      have h1 : r + 1 ≤ lo := by omega
      have h2 : (r + 1) * (r + 1) ≤ lo * lo := Nat.mul_le_mul h1 h1
      have h3 : (r + 1) * (r + 1) = r * r + 2 * r + 1 := by
        rw [Nat.add_mul, Nat.mul_add, Nat.mul_add]; omega
      omega
    else
      omega
  · if hgt : hi < r then
      have h1 : hi + 1 ≤ r := by omega
      have h2 : (hi + 1) * (hi + 1) ≤ r * r := Nat.mul_le_mul h1 h1
      have h3 : (hi + 1) * (hi + 1) = hi * hi + 2 * hi + 1 := by
        rw [Nat.add_mul, Nat.mul_add, Nat.mul_add]; omega
      omega
    else
      omega

-- ============================================================
-- 5. Constructive e Tail-Bound Comparison Core (Spec 12 v1)
-- ============================================================
theorem e_tail_bound_algebra (n : Nat) :
    (n + 2) * n < (n + 1) * (n + 1) := by
  rw [Nat.add_mul, Nat.add_mul, Nat.mul_add, Nat.mul_add]
  omega

end QnCorePart1
