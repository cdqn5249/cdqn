-- proofs/qn_spec12_e_and_machin.lean
-- Pure Init Lean 4 witness for Spec 12 (constructive e nested intervals,
-- dyadic bracket soundness, and Machin pi/4 rational tangent identity).
-- Pure ASCII. Zero Mathlib. Zero axioms. Zero sorry. External witness only.

namespace QnSpec12EAndMachin

/-! ## 1. Constructive e partial sums S_n and upper bounds U_n = S_n + 1/(n * n!) -/

def fact : Nat -> Nat
  | 0 => 1
  | n + 1 => (n + 1) * fact n

def eNum : Nat -> Nat
  | 0 => 1
  | n + 1 => (n + 1) * eNum n + 1

def uNum (n : Nat) : Nat := n * eNum n + 1
def uDen (n : Nat) : Nat := n * fact n

theorem fact_pos (n : Nat) : 0 < fact n := by
  induction n with
  | zero => decide
  | succ n ih =>
    unfold fact
    exact Nat.mul_pos (Nat.succ_pos n) ih

/-- Lower partial sums strictly increase: S_n < S_{n+1}. -/
theorem e_lower_strict_mono (n : Nat) :
    eNum n * fact (n + 1) < eNum (n + 1) * fact n := by
  have hf : 0 < fact n := fact_pos n
  change eNum n * ((n + 1) * fact n) < ((n + 1) * eNum n + 1) * fact n
  have hL : eNum n * ((n + 1) * fact n) = (n + 1) * eNum n * fact n := by
    rw [<- Nat.mul_assoc, Nat.mul_comm (eNum n) (n + 1)]
  have hR : ((n + 1) * eNum n + 1) * fact n = (n + 1) * eNum n * fact n + fact n := by
    rw [Nat.add_mul, Nat.one_mul]
  rw [hL, hR]
  omega

/-- Every upper bound lies strictly above its lower bound: S_n < U_n (for n >= 1). -/
theorem e_lower_lt_upper (n : Nat) :
    eNum n * uDen n < uNum n * fact n := by
  have hf : 0 < fact n := fact_pos n
  unfold uDen uNum
  have hL : eNum n * (n * fact n) = n * eNum n * fact n := by
    rw [<- Nat.mul_assoc, Nat.mul_comm (eNum n) n]
  have hR : (n * eNum n + 1) * fact n = n * eNum n * fact n + fact n := by
    rw [Nat.add_mul, Nat.one_mul]
  rw [hL, hR]
  omega

/-- Upper bounds strictly decrease: U_{n+1} < U_n, with exact gap 1 / (n * (n+1)^2 * n!). -/
theorem e_upper_strict_anti (n : Nat) :
    uNum (n + 1) * uDen n < uNum n * uDen (n + 1) := by
  have hf : 0 < fact n := fact_pos n
  unfold uNum uDen
  change ((n + 1) * ((n + 1) * eNum n + 1) + 1) * (n * fact n) <
    (n * eNum n + 1) * ((n + 1) * ((n + 1) * fact n))
  have hA : (n + 1) * ((n + 1) * eNum n + 1) + 1 =
      (n + 1) * (n + 1) * eNum n + (n + 2) := by
    rw [Nat.mul_add, Nat.mul_one, <- Nat.mul_assoc]
    omega
  have hL2 : ((n + 1) * (n + 1) * eNum n + (n + 2)) * (n * fact n) =
      ((n + 1) * (n + 1) * eNum n * n + (n + 2) * n) * fact n := by
    rw [<- Nat.mul_assoc, Nat.add_mul]
  have hR2 : (n * eNum n + 1) * ((n + 1) * ((n + 1) * fact n)) =
      (n * eNum n * ((n + 1) * (n + 1)) + (n + 1) * (n + 1)) * fact n := by
    rw [<- Nat.mul_assoc (n + 1) (n + 1) (fact n), <- Nat.mul_assoc (n * eNum n + 1), Nat.add_mul, Nat.one_mul]
  have hComm : (n + 1) * (n + 1) * eNum n * n = n * eNum n * ((n + 1) * (n + 1)) := by
    simp only [Nat.mul_assoc, Nat.mul_comm, Nat.mul_left_comm]
  have hGap : (n + 1) * (n + 1) = (n + 2) * n + 1 := by
    rw [Nat.mul_add, Nat.add_mul, Nat.mul_one, Nat.one_mul, Nat.add_mul]
    omega
  rw [hA, hL2, hR2, hComm]
  rw [Nat.add_mul (n * eNum n * ((n + 1) * (n + 1))) ((n + 2) * n) (fact n)]
  rw [Nat.add_mul (n * eNum n * ((n + 1) * (n + 1))) ((n + 1) * (n + 1)) (fact n)]
  have hlt : (n + 2) * n * fact n < (n + 1) * (n + 1) * fact n := by
    rw [hGap, Nat.add_mul ((n + 2) * n) 1 (fact n), Nat.one_mul]
    omega
  exact Nat.add_lt_add_left hlt _

/-- Concrete n=8 certificate matching eval.rs e_enclosure(8) and examples/02:
    2718/1000 < S_8 < U_8 < 2719/1000. -/
theorem e_n8_encloses_2718_to_2719 :
    2718 * fact 8 < 1000 * eNum 8 /\
    1000 * uNum 8 < 2719 * uDen 8 := by
  decide

/-! ## 2. Rat.to_dyadic_bracket(z) exact integer bracketing (Spec 12 / eval.rs) -/

def dyadicLo (p : Int) (q z : Nat) : Int :=
  (p * ((2 ^ z : Nat) : Int)) / (q : Int)

def dyadicHi (p : Int) (q z : Nat) : Int :=
  let num := p * ((2 ^ z : Nat) : Int)
  let lo := num / (q : Int)
  if num % (q : Int) = 0 then lo else lo + 1

theorem dyadic_bracket_sound (p : Int) (q z : Nat) (hq : 0 < q) :
    dyadicLo p q z * (q : Int) <= p * ((2 ^ z : Nat) : Int) /\
    p * ((2 ^ z : Nat) : Int) <= dyadicHi p q z * (q : Int) /\
    dyadicHi p q z - dyadicLo p q z <= 1 := by
  unfold dyadicLo dyadicHi
  dsimp only
  have hqI : (0 : Int) < (q : Int) := by omega
  have hdiv : (p * ((2 ^ z : Nat) : Int)) % (q : Int) + (q : Int) * ((p * ((2 ^ z : Nat) : Int)) / (q : Int)) = p * ((2 ^ z : Nat) : Int) :=
    Int.emod_add_mul_ediv (p * ((2 ^ z : Nat) : Int)) (q : Int)
  have hcomm : ((p * ((2 ^ z : Nat) : Int)) / (q : Int)) * (q : Int) = (q : Int) * ((p * ((2 ^ z : Nat) : Int)) / (q : Int)) :=
    Int.mul_comm _ _
  have hrem_nn : 0 <= (p * ((2 ^ z : Nat) : Int)) % (q : Int) := Int.emod_nonneg _ (by omega)
  have hrem_lt : (p * ((2 ^ z : Nat) : Int)) % (q : Int) < (q : Int) := Int.emod_lt_of_pos _ hqI
  by_cases hz : (p * ((2 ^ z : Nat) : Int)) % (q : Int) = 0
  case pos =>
    rw [ite_eq_left hz]
    exact And.intro (by omega) (And.intro (by omega) (by omega))
  case neg =>
    rw [ite_eq_right hz]
    have hadd : ((p * ((2 ^ z : Nat) : Int)) / (q : Int) + 1) * (q : Int) =
        ((p * ((2 ^ z : Nat) : Int)) / (q : Int)) * (q : Int) + (q : Int) := by
      rw [Int.add_mul, Int.one_mul]
    rw [hadd]
    exact And.intro (by omega) (And.intro (by omega) (by omega))

/-! ## 3. Exact rational tangent-addition certificate for Machin's pi/4 identity:
       4 * arctan(1/5) - arctan(1/239) = pi/4 (tan = 1) -/

structure QPair where
  num : Int
  den : Int

def tanAdd (a b : QPair) : QPair :=
  { num := a.num * b.den + b.num * a.den
    den := a.den * b.den - a.num * b.num }

def tanSub (a b : QPair) : QPair :=
  { num := a.num * b.den - b.num * a.den
    den := a.den * b.den + a.num * b.num }

def qEq (a b : QPair) : Prop :=
  a.den != 0 /\ b.den != 0 /\ a.num * b.den = b.num * a.den

/-- Double-angle and quad-angle rational checks plus Machin identity tan = 1. -/
theorem machin_tan_eq_one :
    let t1 : QPair := { num := 1, den := 5 }
    let t2 : QPair := tanAdd t1 t1
    let t4 : QPair := tanAdd t2 t2
    let u  : QPair := { num := 1, den := 239 }
    let res : QPair := tanSub t4 u
    qEq t2 { num := 5, den := 12 } /\
    qEq t4 { num := 120, den := 119 } /\
    qEq res { num := 1, den := 1 } := by
  unfold qEq tanAdd tanSub
  decide

end QnSpec12EAndMachin
