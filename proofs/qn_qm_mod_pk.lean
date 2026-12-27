-- proofs/qn_qm_mod_pk.lean
-- Pure Init Lean 4 witness for Spec 19 (Mod[p,k], v_p^k, (z, p^k) coupling).
-- Zero Mathlib dependencies. External witness only.

namespace QnQmModPk

/-- Balanced signed lift from `[0, M - 1]` to `(-M/2, M/2]`. -/
def bal (M : Nat) (r : Nat) : Int :=
  if 2 * r < M then (r : Int) else (r : Int) - (M : Int)

/-- Canonical residue in `[0, M - 1]` for any integer `n` (`M > 0`). -/
def res (M : Nat) (n : Int) : Nat :=
  (n % (M : Int)).toNat

/-- Spec 19 §5.1 (soundness): strict `2 * |n| < M` gives lossless balanced lift. -/
theorem bal_res_eq_of_strict_bound (M : Nat) (n : Int) (hM : 0 < M) (h : 2 * n.natAbs < M) :
    bal M (res M n) = n := by
  unfold bal res
  by_cases hn : 0 ≤ n
  · have hmod : n % (M : Int) = n := Int.emod_eq_of_lt hn (by omega)
    rw [hmod]
    omega
  · have h1 : (n + (M : Int)) % (M : Int) = n + (M : Int) :=
      Int.emod_eq_of_lt (by omega) (by omega)
    have h2 : (n + (M : Int)) % (M : Int) = n % (M : Int) :=
      Int.add_emod_right n (M : Int)
    rw [← h2, h1]
    omega

/-- Spec 19 §5.1 boundary counterexample (`p = 2, k = 2, M = 4, n = 2`). -/
theorem bal_boundary_fails_m4 : bal 4 (res 4 2) = -2 ∧ bal 4 (res 4 2) ≠ 2 := by
  decide

/-- Spec 19 §5.2: `Scaled[β, z]` exact transfer when `2 * B * β^z < M`. -/
theorem scaled_transfer_exact (M : Nat) (n B scale : Int)
    (hM : 0 < M)
    (hB : 0 ≤ B)
    (hScale : 0 ≤ scale)
    (hn : n.natAbs ≤ (B * scale).toNat)
    (hBound : 2 * B * scale < (M : Int)) :
    bal M (res M n) = n := by
  have hnn : 0 ≤ B * scale := Int.mul_nonneg hB hScale
  have h2 : 2 * (B * scale) < (M : Int) := by
    rw [← Int.mul_assoc]
    exact hBound
  apply bal_res_eq_of_strict_bound M n hM
  omega

/-- Spec 19 §3: Ultrametric divisibility law `p^t ∣ a ∧ p^t ∣ b → p^t ∣ (a + b)`. -/
theorem vp_ultrametric_dvd (p t : Nat) (a b : Int)
    (ha : ((p ^ t : Nat) : Int) ∣ a)
    (hb : ((p ^ t : Nat) : Int) ∣ b) :
    ((p ^ t : Nat) : Int) ∣ (a + b) :=
  Int.dvd_add ha hb

/-- Spec 19 §3: Multiplicative valuation law `p^t1 ∣ a ∧ p^t2 ∣ b → p^(t1+t2) ∣ (a*b)`. -/
theorem vp_mul_dvd (p t1 t2 : Nat) (a b : Int)
    (ha : ((p ^ t1 : Nat) : Int) ∣ a)
    (hb : ((p ^ t2 : Nat) : Int) ∣ b) :
    ((p ^ (t1 + t2) : Nat) : Int) ∣ (a * b) := by
  have hpow : (((p ^ (t1 + t2) : Nat) : Int)) = ((p ^ t1 : Nat) : Int) * ((p ^ t2 : Nat) : Int) := by
    rw [Nat.pow_add]
    exact Int.natCast_mul (p ^ t1) (p ^ t2)
  rw [hpow]
  rcases ha with ⟨ka, hka⟩
  rcases hb with ⟨kb, hkb⟩
  refine ⟨ka * kb, ?_⟩
  rw [hka, hkb]
  simp only [Int.mul_assoc, Int.mul_left_comm]

/-- Spec 19 §4: Simple-root Hensel step uniqueness mod `p`. -/
theorem hensel_step_unique_mod_p (p d inv_d u1 u2 : Int)
    (hinv : p ∣ (d * inv_d - 1))
    (heq : p ∣ (d * (u1 - u2))) :
    p ∣ (u1 - u2) := by
  have h1 : p ∣ (inv_d * (d * (u1 - u2))) := Int.dvd_mul_of_dvd_right heq
  have h2 : p ∣ ((u1 - u2) * (d * inv_d - 1)) := Int.dvd_mul_of_dvd_right hinv
  have hcomm : inv_d * (d * (u1 - u2)) = (u1 - u2) * (d * inv_d) := by
    rw [← Int.mul_assoc, Int.mul_comm inv_d d, Int.mul_comm (d * inv_d) (u1 - u2)]
  have hdiff : (u1 - u2) * (d * inv_d) - (u1 - u2) * (d * inv_d - 1) = u1 - u2 := by
    rw [← Int.mul_sub]
    have h1eq : d * inv_d - (d * inv_d - 1) = 1 := by omega
    rw [h1eq, Int.mul_one]
  rw [hcomm] at h1
  rw [← hdiff]
  exact Int.dvd_sub h1 h2

end QnQmModPk
