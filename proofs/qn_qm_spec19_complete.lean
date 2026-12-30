-- proofs/qn_qm_spec19_complete.lean
-- Pure Init Lean 4 witness completing Spec 19 gaps:
--   1. Constructive CRT existence (via Bezout coefficients) + example05 check
--   2. Hensel uniqueness mod p^(k+1) + lower-digit compatibility
--   3. Exact p-adic ultrametric equality when v_p(a) < v_p(b)
-- Pure ASCII. Zero Mathlib. Zero axioms. Zero sorry. External witness only.

namespace QnQmSpec19Complete

/-! ## 1. Spec 19 s4: Constructive CRT existence via Bezout coefficients -/

private theorem nat_mod_eq_of_int_shift (r r1 m : Nat) (k : Int)
    (hr1 : r1 < m) (h : (r : Int) = (r1 : Int) + (m : Int) * k) :
    r % m = r1 := by
  have hcast : ((r % m : Nat) : Int) = (r : Int) % (m : Int) := Int.natCast_emod r m
  have hmod1 : ((r1 : Int) + (m : Int) * k) % (m : Int) = (r1 : Int) % (m : Int) :=
    Int.add_mul_emod_self_left (r1 : Int) (m : Int) k
  have hmod2 : (r1 : Int) % (m : Int) = (r1 : Int) :=
    Int.emod_eq_of_lt (by omega) (by omega)
  have heq : ((r % m : Nat) : Int) = (r1 : Int) := by
    rw [hcast, h, hmod1, hmod2]
  omega

theorem crt_exists (m1 m2 r1 r2 : Nat) (u v : Int)
    (hm1 : 0 < m1) (hm2 : 0 < m2)
    (hr1 : r1 < m1) (hr2 : r2 < m2)
    (hbez : u * (m1 : Int) + v * (m2 : Int) = 1) :
    Exists (fun r : Nat => r < m1 * m2 /\ r % m1 = r1 /\ r % m2 = r2) := by
  let M : Int := ((m1 * m2 : Nat) : Int)
  let x : Int := (r1 : Int) * (v * (m2 : Int)) + (r2 : Int) * (u * (m1 : Int))
  let r : Nat := (x % M).toNat
  have hMnat : 0 < m1 * m2 := Nat.mul_pos hm1 hm2
  have hMpos : (0 : Int) < M := by
    show (0 : Int) < ((m1 * m2 : Nat) : Int)
    omega
  have hrem_nn : 0 <= x % M := Int.emod_nonneg x (by omega)
  have hrem_lt : x % M < M := Int.emod_lt_of_pos x hMpos
  have hr_cast : (r : Int) = x % M := Int.toNat_of_nonneg hrem_nn
  have hr_lt : r < m1 * m2 := by
    have : (r : Int) < ((m1 * m2 : Nat) : Int) := by rw [hr_cast]; exact hrem_lt
    omega
  have hdiv : x % M + M * (x / M) = x := Int.emod_add_mul_ediv x M
  have hM_mul : M = (m1 : Int) * (m2 : Int) := Int.natCast_mul m1 m2
  have hvm2 : v * (m2 : Int) = 1 - u * (m1 : Int) := by omega
  have hum1 : u * (m1 : Int) = 1 - v * (m2 : Int) := by omega
  have hmod1 : r % m1 = r1 := by
    have hx1 : x = (r1 : Int) + (m1 : Int) * (((r2 : Int) - (r1 : Int)) * u) := by
      show (r1 : Int) * (v * (m2 : Int)) + (r2 : Int) * (u * (m1 : Int)) =
        (r1 : Int) + (m1 : Int) * (((r2 : Int) - (r1 : Int)) * u)
      have hc1 : (r1 : Int) * (u * (m1 : Int)) = (m1 : Int) * ((r1 : Int) * u) := by
        simp only [Int.mul_assoc, Int.mul_comm, Int.mul_left_comm]
      have hc2 : (r2 : Int) * (u * (m1 : Int)) = (m1 : Int) * ((r2 : Int) * u) := by
        simp only [Int.mul_assoc, Int.mul_comm, Int.mul_left_comm]
      rw [hvm2, Int.mul_sub, Int.mul_one, hc1, hc2, Int.sub_mul, Int.mul_sub]
      omega
    have hMx : M * (x / M) = (m1 : Int) * ((m2 : Int) * (x / M)) := by
      rw [hM_mul, Int.mul_assoc]
    have hshift : (r : Int) = (r1 : Int) + (m1 : Int) * (((r2 : Int) - (r1 : Int)) * u - (m2 : Int) * (x / M)) := by
      have hd := hdiv
      rw [hMx, hx1] at hd
      rw [hr_cast, Int.mul_sub]
      omega
    exact nat_mod_eq_of_int_shift r r1 m1 _ hr1 hshift
  have hmod2 : r % m2 = r2 := by
    have hx2 : x = (r2 : Int) + (m2 : Int) * (((r1 : Int) - (r2 : Int)) * v) := by
      show (r1 : Int) * (v * (m2 : Int)) + (r2 : Int) * (u * (m1 : Int)) =
        (r2 : Int) + (m2 : Int) * (((r1 : Int) - (r2 : Int)) * v)
      have hc1 : (r1 : Int) * (v * (m2 : Int)) = (m2 : Int) * ((r1 : Int) * v) := by
        simp only [Int.mul_assoc, Int.mul_comm, Int.mul_left_comm]
      have hc2 : (r2 : Int) * (v * (m2 : Int)) = (m2 : Int) * ((r2 : Int) * v) := by
        simp only [Int.mul_assoc, Int.mul_comm, Int.mul_left_comm]
      rw [hum1, Int.mul_sub, Int.mul_one, hc1, hc2, Int.sub_mul, Int.mul_sub]
      omega
    have hMx : M * (x / M) = (m2 : Int) * ((m1 : Int) * (x / M)) := by
      rw [hM_mul, Int.mul_comm (m1 : Int) (m2 : Int), Int.mul_assoc]
    have hshift : (r : Int) = (r2 : Int) + (m2 : Int) * (((r1 : Int) - (r2 : Int)) * v - (m1 : Int) * (x / M)) := by
      have hd := hdiv
      rw [hMx, hx2] at hd
      rw [hr_cast, Int.mul_sub]
      omega
    exact nat_mod_eq_of_int_shift r r2 m2 _ hr2 hshift
  exact Exists.intro r (And.intro hr_lt (And.intro hmod1 hmod2))

/-- Concrete Bezout witness check matching examples/05: 2*3 + (-1)*5 = 1 -> r = 8. -/
theorem crt_bezout_example05 :
    (2 : Int) * 3 + (-1 : Int) * 5 = 1 /\ (8 : Nat) < 3 * 5 /\ 8 % 3 = 2 /\ 8 % 5 = 3 := by
  decide

/-! ## 2. Spec 19 s4: Hensel uniqueness mod p^(k+1) and lower-digit compatibility -/

private theorem int_dvd_cancel_left {c a b : Int} (hc : Not (c = 0))
    (h : Dvd.dvd (c * a) (c * b)) : Dvd.dvd a b := by
  cases h with
  | intro q hq =>
    have h1 : c * b = c * (a * q) := by
      rw [hq, Int.mul_assoc]
    have h2 : b = a * q := Int.eq_of_mul_eq_mul_left hc h1
    exact Exists.intro q h2

private theorem dvd_cancel_inv_mod_p (p d inv_d u : Int)
    (hinv : Dvd.dvd p (d * inv_d - 1))
    (heq : Dvd.dvd p (d * u)) : Dvd.dvd p u := by
  have h1 : Dvd.dvd p (inv_d * (d * u)) := Int.dvd_mul_of_dvd_right heq
  have h2 : Dvd.dvd p (u * (d * inv_d - 1)) := Int.dvd_mul_of_dvd_right hinv
  have hcomm : inv_d * (d * u) = u * (d * inv_d) := by
    simp only [Int.mul_comm, Int.mul_left_comm]
  have hdiff : u * (d * inv_d) - u * (d * inv_d - 1) = u := by
    rw [<- Int.mul_sub]
    have h1eq : d * inv_d - (d * inv_d - 1) = 1 := by omega
    rw [h1eq, Int.mul_one]
  rw [hcomm] at h1
  rw [<- hdiff]
  exact Int.dvd_sub h1 h2

/-- Hensel lift preserves all lower digits mod p^k. -/
theorem hensel_step_compat_mod_pk (p k : Nat) (r f_r inv_d r_next : Int)
    (hroot : Dvd.dvd ((p ^ k : Nat) : Int) f_r)
    (hstep : r_next = r - f_r * inv_d) :
    Dvd.dvd ((p ^ k : Nat) : Int) (r_next - r) := by
  have heq : r_next - r = -(f_r * inv_d) := by omega
  rw [heq]
  exact Int.dvd_neg.mpr (Int.dvd_mul_of_dvd_left hroot)

/-- Full simple-root uniqueness mod p^(k+1) upgrading hensel_step_unique_mod_p. -/
theorem hensel_step_unique_mod_pk1 (p k : Nat) (r f_r d inv_d u1 u2 r1 r2 : Int)
    (hp : 0 < p)
    (hr1 : r1 = r + ((p ^ k : Nat) : Int) * u1)
    (hr2 : r2 = r + ((p ^ k : Nat) : Int) * u2)
    (hinv : Dvd.dvd (p : Int) (d * inv_d - 1))
    (hlift1 : Dvd.dvd ((p ^ (k + 1) : Nat) : Int) (f_r + d * (((p ^ k : Nat) : Int) * u1)))
    (hlift2 : Dvd.dvd ((p ^ (k + 1) : Nat) : Int) (f_r + d * (((p ^ k : Nat) : Int) * u2))) :
    Dvd.dvd ((p ^ (k + 1) : Nat) : Int) (r1 - r2) := by
  have hsub_lift : Dvd.dvd ((p ^ (k + 1) : Nat) : Int)
      ((f_r + d * (((p ^ k : Nat) : Int) * u1)) - (f_r + d * (((p ^ k : Nat) : Int) * u2))) :=
    Int.dvd_sub hlift1 hlift2
  have hsimp : (f_r + d * (((p ^ k : Nat) : Int) * u1)) - (f_r + d * (((p ^ k : Nat) : Int) * u2)) =
      ((p ^ k : Nat) : Int) * (d * (u1 - u2)) := by
    have h1 : d * (((p ^ k : Nat) : Int) * u1) = ((p ^ k : Nat) : Int) * (d * u1) := by
      simp only [Int.mul_assoc, Int.mul_comm]
    have h2 : d * (((p ^ k : Nat) : Int) * u2) = ((p ^ k : Nat) : Int) * (d * u2) := by
      simp only [Int.mul_assoc, Int.mul_comm]
    rw [h1, h2, Int.mul_sub, Int.mul_sub]
    omega
  rw [hsimp] at hsub_lift
  have hpow : ((p ^ (k + 1) : Nat) : Int) = ((p ^ k : Nat) : Int) * (p : Int) := by
    rw [Nat.pow_succ, Int.natCast_mul]
  rw [hpow] at hsub_lift
  have hpk_pos : 0 < p ^ k := Nat.pow_pos hp
  have hpk_ne : Not (((p ^ k : Nat) : Int) = 0) := by omega
  have hdu : Dvd.dvd (p : Int) (d * (u1 - u2)) := int_dvd_cancel_left hpk_ne hsub_lift
  have hu : Dvd.dvd (p : Int) (u1 - u2) := dvd_cancel_inv_mod_p (p : Int) d inv_d (u1 - u2) hinv hdu
  have hr_diff : r1 - r2 = ((p ^ k : Nat) : Int) * (u1 - u2) := by
    rw [hr1, hr2, Int.mul_sub]
    omega
  rw [hpow, hr_diff]
  exact Int.mul_dvd_mul (Int.dvd_refl ((p ^ k : Nat) : Int)) hu

/-! ## 3. Spec 19 s3: Exact ultrametric equality when v_p(a) < v_p(b) -/

theorem vp_ultrametric_exact_of_lt (p t1 t2 : Nat) (a b : Int)
    (hlt : t1 < t2)
    (ha_dvd : Dvd.dvd ((p ^ t1 : Nat) : Int) a)
    (ha_not : Not (Dvd.dvd ((p ^ (t1 + 1) : Nat) : Int) a))
    (hb_dvd : Dvd.dvd ((p ^ t2 : Nat) : Int) b) :
    Dvd.dvd ((p ^ t1 : Nat) : Int) (a + b) /\
    Not (Dvd.dvd ((p ^ (t1 + 1) : Nat) : Int) (a + b)) := by
  have hb_t1 : Dvd.dvd ((p ^ t1 : Nat) : Int) b :=
    Int.dvd_trans (Int.natCast_dvd_natCast.mpr (Nat.pow_dvd_pow p (by omega))) hb_dvd
  have hb_t1s : Dvd.dvd ((p ^ (t1 + 1) : Nat) : Int) b :=
    Int.dvd_trans (Int.natCast_dvd_natCast.mpr (Nat.pow_dvd_pow p (by omega))) hb_dvd
  refine And.intro (Int.dvd_add ha_dvd hb_t1) ?_
  intro hsum
  have ha_s : Dvd.dvd ((p ^ (t1 + 1) : Nat) : Int) a := by
    have heq : (a + b) - b = a := by omega
    rw [<- heq]
    exact Int.dvd_sub hsum hb_t1s
  exact ha_not ha_s

end QnQmSpec19Complete
