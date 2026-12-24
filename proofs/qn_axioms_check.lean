-- Standalone coherence sanity check for core Qn v2/v3 invariants.
-- Pure Lean 4 Init (no Mathlib, no sorry).
-- Covers: epistemic composition, A1-A4 cost/span/subadditivity,
-- ExactReal width-2 bracket bound, Up_dep vs Down_dep cache key,
-- generic union-seam quorum set cardinality, A8 capability meet,
-- and finite fueled halting / recovery debit.

namespace QnCheck

-- 1. Epistemic composition safety (Spec 01 v2)
inductive Ev where
  | refuted
  | unproved
  | trustedRoot
  | measured
  | grounded
  | proved
  deriving DecidableEq, Repr

def composeEv : Ev -> Ev -> Ev
  | .refuted, _ => .refuted
  | _, .refuted => .refuted
  | .unproved, _ => .unproved
  | _, .unproved => .unproved
  | .trustedRoot, _ => .trustedRoot
  | _, .trustedRoot => .trustedRoot
  | .measured, _ => .measured
  | _, .measured => .measured
  | .grounded, .grounded => .proved
  | .grounded, .proved => .proved
  | .proved, .grounded => .proved
  | .proved, .proved => .proved

theorem composeEv_comm (a b : Ev) : composeEv a b = composeEv b a := by
  cases a <;> cases b <;> rfl

theorem no_escalation_to_proved (a b : Ev) :
    composeEv a b = .proved ->
      (a = .proved \/ a = .grounded) /\ (b = .proved \/ b = .grounded) := by
  cases a <;> cases b <;> simp [composeEv]

-- 2. A1 monoidal unit laws on a minimal cost model (Spec 04 v2)
structure Cost where
  w : Nat
  t : Nat
  deriving DecidableEq, Repr

def unitI : Cost := { w := 0, t := 0 }
def seqC (a b : Cost) : Cost := { w := a.w + b.w, t := a.t + b.t }
def parC (a b : Cost) : Cost := { w := a.w + b.w, t := max a.t b.t }

theorem a1_left_seq (x : Cost) : seqC unitI x = x := by
  cases x; simp [seqC, unitI]

theorem a1_right_seq (x : Cost) : seqC x unitI = x := by
  cases x; simp [seqC, unitI]

theorem a1_left_par (x : Cost) : parC unitI x = x := by
  cases x; simp [parC, unitI]

theorem a1_right_par (x : Cost) : parC x unitI = x := by
  cases x; simp [parC, unitI]

-- 3. A3 contention-safe span vs v1 critical-path counterexample (Spec 04 v2)
theorem span_v1_counterexample :
    exists t1 t2 tpar : Nat,
      t1 = 10 /\ t2 = 10 /\ max t1 t2 <= tpar /\ tpar <= t1 + t2 /\ tpar > max t1 t2 :=
  ⟨10, 10, 20, by omega⟩

theorem span_v2_envelope (t1 t2 : Nat) : max t1 t2 <= t1 + t2 := by
  omega

-- 4. A2 + A4 coherence under overlapping subadditivity of gamma (Spec 03 v2 / 04 v2)
theorem gamma_subadditive_coherent (h gA gB gAB : Nat) (hsub : gAB <= gA + gB) :
    h * gAB <= h * gA + h * gB := by
  calc
    h * gAB <= h * (gA + gB) := Nat.mul_le_mul_left h hsub
    _ = h * gA + h * gB := Nat.mul_add h gA gB

-- 5. ExactReal overlapping bracket bound: width <= 1 tick implies k_hi - k_lo <= 2 (Spec 03 v2)
theorem exact_real_width2_scale100 (a b : Int) (hab : a <= b) (hw : b - a <= 100) :
    (b + 99) / 100 - a / 100 <= 2 := by
  omega

theorem exact_real_width1_fails_on_boundary :
    (19 + 9) / 10 - (9 : Int) / 10 > 1 := by
  omega

-- 6. Up_dep vs Down_dep cache key soundness (Spec 06 v2)
-- Node A feeds B (B = A + 1); Down_dep(B) is empty.
def evalB (a : Nat) : Nat := a + 1

theorem down_dep_cache_bug_counterexample :
    evalB 1 != evalB 2 := by
  decide

theorem up_dep_determinism (a1 a2 : Nat) (h : a1 = a2) : evalB a1 = evalB a2 := by
  rw [h]

-- 7. Generic union-seam quorum set cardinality
theorem seam_only_bound_fails :
    exists g1 g2 b k : Nat, b <= g1 /\ b <= g2 /\ k > b /\ g1 >= k /\ g2 >= k :=
  ⟨4, 4, 2, 3, by omega⟩

theorem max_side_bound_safe (g1 g2 b k : Nat)
    (hb1 : b <= g1) (hb2 : b <= g2) (hk : k > max g1 g2) :
    k > g1 /\ k > g2 /\ k > b := by
  omega

-- 8. A8 capability non-expansion under meet
structure Caps where
  fuse : Bool
  share : Bool
  sign : Bool
  thr : Bool
  deriving DecidableEq, Repr

def meetCaps (a b : Caps) : Caps :=
  { fuse := a.fuse && b.fuse
    share := a.share && b.share
    sign := a.sign && b.sign
    thr := a.thr && b.thr }

theorem a8_meet_non_expanding (a b : Caps) :
    ((meetCaps a b).fuse = true -> a.fuse = true /\ b.fuse = true) /\
    ((meetCaps a b).share = true -> a.share = true /\ b.share = true) /\
    ((meetCaps a b).sign = true -> a.sign = true /\ b.sign = true) /\
    ((meetCaps a b).thr = true -> a.thr = true /\ b.thr = true) := by
  cases a; cases b; simp [meetCaps]

-- 9. Finite fueled halting & crash-recovery debit (Spec 05 v2)
def runFuel (step : Nat -> Nat) : Nat -> Nat -> Nat
  | 0, s => s
  | f + 1, s => runFuel step f (step s)

theorem recovery_strict_decrease (r : Nat) (hr : r > 0) : r - 1 < r := by
  omega

end QnCheck
