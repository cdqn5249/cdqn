//! Exact modular ring `Mod[p,k]` (`Z / p^k Z`), truncated `p`-adic valuation `v_p^k`,
//! simple-root Hensel lift, pairwise-coprime CRT, and `(z, p^k)` coupling checks (Spec 19 v1).
//! Pure Rust std, zero external crates, zero unsafe code.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModPkRing {
    pub p: u64,
    pub k: u32,
    pub m: u128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModPkError {
    NotPrime(u64),
    ZeroExponent,
    ModulusOverflow,
    NonInvertible(u64),
    ExhaustedFuel,
    NotARoot,
    SingularLift(u64),
    EmptyCrt,
    NotCoprime(u64, u64),
    OutOfRange,
}

pub fn is_prime_u64(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 || n == 3 {
        return true;
    }
    if n % 2 == 0 || n % 3 == 0 {
        return false;
    }
    let mut d = 5u64;
    while d.saturating_mul(d) <= n {
        if n % d == 0 || n % (d + 2) == 0 {
            return false;
        }
        d += 6;
    }
    true
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn mul_mod_u128(mut a: u128, mut b: u128, m: u128) -> u128 {
    let mut acc = 0u128;
    a %= m;
    b %= m;
    while b > 0 {
        if (b & 1) == 1 {
            acc = add_mod_u128(acc, a, m);
        }
        a = add_mod_u128(a, a, m);
        b >>= 1;
    }
    acc
}

fn add_mod_u128(a: u128, b: u128, m: u128) -> u128 {
    let a = a % m;
    let b = b % m;
    if a >= m - b {
        a - (m - b)
    } else {
        a + b
    }
}

fn sub_mod_u128(a: u128, b: u128, m: u128) -> u128 {
    let a = a % m;
    let b = b % m;
    if a >= b {
        a - b
    } else {
        m - (b - a)
    }
}

fn mod_inv_u128(a: u128, m: u128) -> Option<u128> {
    let mut t: i128 = 0;
    let mut new_t: i128 = 1;
    let mut r: u128 = m;
    let mut new_r: u128 = a % m;
    while new_r != 0 {
        let q = (r / new_r) as i128;
        let tmp_t = t - q * new_t;
        t = new_t;
        new_t = tmp_t;
        let tmp_r = r % new_r;
        r = new_r;
        new_r = tmp_r;
    }
    if r != 1 {
        return None;
    }
    let m_i = i128::try_from(m).ok()?;
    let res = if t < 0 { t + m_i } else { t };
    Some(res as u128)
}

impl ModPkRing {
    pub fn new(p: u64, k: u32) -> Result<Self, ModPkError> {
        if !is_prime_u64(p) {
            return Err(ModPkError::NotPrime(p));
        }
        if k == 0 {
            return Err(ModPkError::ZeroExponent);
        }
        let m = (p as u128)
            .checked_pow(k)
            .ok_or(ModPkError::ModulusOverflow)?;
        Ok(Self { p, k, m })
    }

    pub fn canon(&self, n: i128) -> u128 {
        let m_i = self.m as i128;
        let r = n % m_i;
        if r < 0 {
            (r + m_i) as u128
        } else {
            r as u128
        }
    }

    pub fn mod_add(&self, a: u128, b: u128) -> u128 {
        add_mod_u128(a, b, self.m)
    }

    pub fn mod_sub(&self, a: u128, b: u128) -> u128 {
        sub_mod_u128(a, b, self.m)
    }

    pub fn mod_neg(&self, a: u128) -> u128 {
        let a = a % self.m;
        if a == 0 { 0 } else { self.m - a }
    }

    pub fn mod_mul(&self, a: u128, b: u128) -> u128 {
        mul_mod_u128(a, b, self.m)
    }

    pub fn mod_pow(&self, base: u128, mut exp: u64, mut fuel: u64) -> Result<(u128, u64), ModPkError> {
        let mut acc = 1u128 % self.m;
        let mut b = base % self.m;
        while exp > 0 {
            if fuel == 0 {
                return Err(ModPkError::ExhaustedFuel);
            }
            fuel -= 1;
            if (exp & 1) == 1 {
                acc = self.mod_mul(acc, b);
            }
            exp >>= 1;
            if exp > 0 {
                b = self.mod_mul(b, b);
            }
        }
        Ok((acc, fuel))
    }

    pub fn mod_inv(&self, a: u128) -> Result<u128, ModPkError> {
        if gcd_u128(a, self.p as u128) != 1 {
            return Err(ModPkError::NonInvertible(self.p));
        }
        mod_inv_u128(a, self.m).ok_or(ModPkError::NonInvertible(self.p))
    }

    /// Balanced signed lift mapping `[0, M - 1]` into `(-M/2, M/2]` (Spec 19 §2).
    pub fn bal(&self, r: u128) -> Result<i128, ModPkError> {
        let rc = r % self.m;
        let two_r = rc.checked_mul(2);
        let in_pos = match two_r {
            Some(tr) => tr < self.m,
            None => false,
        };
        if in_pos {
            i128::try_from(rc).map_err(|_| ModPkError::OutOfRange)
        } else {
            let mag = self.m - rc;
            let mag_i = i128::try_from(mag).map_err(|_| ModPkError::OutOfRange)?;
            Ok(-mag_i)
        }
    }

    /// Truncated `p`-adic valuation `v_p^k(r) = min(v_p(r), k)` (Spec 19 §3).
    pub fn vp_k(&self, r: u128) -> u32 {
        let mut rc = r % self.m;
        if rc == 0 {
            return self.k;
        }
        let p = self.p as u128;
        let mut count = 0u32;
        while count < self.k && rc % p == 0 {
            rc /= p;
            count += 1;
        }
        count
    }

    /// Simple-root Hensel lift from `Mod[p,k]` to `Mod[p,k+1]` (Spec 19 §4).
    pub fn hensel_step(
        &self,
        r: u128,
        f_r: i128,
        df_r: i128,
    ) -> Result<(ModPkRing, u128), ModPkError> {
        if self.canon(f_r) != 0 {
            return Err(ModPkError::NotARoot);
        }
        if df_r % (self.p as i128) == 0 {
            return Err(ModPkError::SingularLift(self.p));
        }
        let next = ModPkRing::new(self.p, self.k + 1)?;
        let df_c = next.canon(df_r);
        let inv_df = next.mod_inv(df_c)?;
        let f_c = next.canon(f_r);
        let corr = next.mod_mul(f_c, inv_df);
        let r_next = next.mod_sub(r % self.m, corr);
        Ok((next, r_next))
    }

    /// Spec 19 §5.1: exact integer transfer holds iff `2 * |n| < p^k`.
    pub fn can_transfer_int(&self, n: i128) -> bool {
        match n.unsigned_abs().checked_mul(2) {
            Some(v) => v < self.m,
            None => false,
        }
    }

    /// Spec 19 §5.2: exact `Scaled[beta, z]` transfer holds iff `2 * B * beta^z < p^k`.
    pub fn can_transfer_scaled(&self, b_bound: u128, beta: u128, z: u32) -> bool {
        let Some(scale) = beta.checked_pow(z) else {
            return false;
        };
        let Some(prod) = b_bound.checked_mul(scale) else {
            return false;
        };
        match prod.checked_mul(2) {
            Some(v) => v < self.m,
            None => false,
        }
    }

    /// Spec 19 §5.3: dividing by `beta^z` inside `Mod[p,k]` requires `gcd(beta, p) == 1`.
    pub fn can_invert_beta(&self, beta: u64) -> bool {
        gcd_u128(beta as u128, self.p as u128) == 1
    }
}

/// Pairwise-coprime CRT reconstruction returning `(r, M_total)` with `0 <= r < M_total` (Spec 19 §4).
pub fn crt_recon(pairs: &[(ModPkRing, u128)]) -> Result<(u128, u128), ModPkError> {
    if pairs.is_empty() {
        return Err(ModPkError::EmptyCrt);
    }
    for i in 0..pairs.len() {
        for j in (i + 1)..pairs.len() {
            if pairs[i].0.p == pairs[j].0.p {
                return Err(ModPkError::NotCoprime(pairs[i].0.p, pairs[j].0.p));
            }
        }
    }
    let mut acc_r = pairs[0].1 % pairs[0].0.m;
    let mut acc_m = pairs[0].0.m;
    for &(ring, rem) in &pairs[1..] {
        let r_i = rem % ring.m;
        let diff = sub_mod_u128(r_i, acc_r % ring.m, ring.m);
        let inv = mod_inv_u128(acc_m % ring.m, ring.m)
            .ok_or(ModPkError::NotCoprime(ring.p, ring.p))?;
        let k = mul_mod_u128(diff, inv, ring.m);
        let new_m = acc_m.checked_mul(ring.m).ok_or(ModPkError::ModulusOverflow)?;
        acc_r = (acc_r + mul_mod_u128(acc_m, k, new_m)) % new_m;
        acc_m = new_m;
    }
    Ok((acc_r, acc_m))
}

pub fn run_mod_pk_demo() -> Result<String, ModPkError> {
    let r11 = ModPkRing::new(11, 2)?;
    let neg5 = r11.bal(r11.canon(-5))?;
    let r2 = ModPkRing::new(2, 2)?;
    let bnd = r2.bal(r2.canon(2))?;
    let r7 = ModPkRing::new(7, 1)?;
    let (r49, lifted) = r7.hensel_step(3, 3 * 3 - 2, 2 * 3)?;
    let (crt_r, crt_m) = crt_recon(&[(ModPkRing::new(3, 1)?, 2), (ModPkRing::new(5, 1)?, 3)])?;
    let _ = (
        r11.mod_add(1, 2),
        r11.mod_sub(1, 2),
        r11.mod_neg(1),
        r11.mod_pow(2, 5, 10)?,
        r11.vp_k(11),
        r11.can_transfer_int(-5),
        r11.can_transfer_scaled(3, 2, 4),
        r11.can_invert_beta(2),
    );
    Ok(format!(
        "OK mod_pk_demo: bal(-5)={neg5} m4_bal(2)={bnd} hensel(7->{})={} crt={crt_r}/{crt_m}",
        r49.m, lifted
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_ops_inverse_and_pow_fuel() {
        let r = ModPkRing::new(7, 2).unwrap(); // mod 49
        assert_eq!(r.mod_add(40, 20), 11);
        assert_eq!(r.mod_sub(5, 10), 44);
        assert_eq!(r.mod_neg(0), 0);
        assert_eq!(r.mod_neg(5), 44);
        let inv = r.mod_inv(6).unwrap();
        assert_eq!(r.mod_mul(6, inv), 1);
        assert_eq!(r.mod_inv(14), Err(ModPkError::NonInvertible(7)));
        let (pw, rem) = r.mod_pow(3, 4, 10).unwrap();
        assert_eq!(pw, 32); // 81 mod 49
        assert_eq!(rem, 7);
        assert_eq!(r.mod_pow(3, 4, 2), Err(ModPkError::ExhaustedFuel));
        assert_eq!(ModPkRing::new(9, 1), Err(ModPkError::NotPrime(9)));
        assert_eq!(ModPkRing::new(5, 0), Err(ModPkError::ZeroExponent));
    }

    #[test]
    fn bal_lift_matches_lean_boundary() {
        let r = ModPkRing::new(2, 2).unwrap(); // M = 4
        assert_eq!(r.bal(r.canon(1)).unwrap(), 1);
        assert_eq!(r.bal(r.canon(-1)).unwrap(), -1);
        assert_eq!(r.bal(r.canon(2)).unwrap(), -2); // fails strict 2|n| < M
        assert!(r.can_transfer_int(1));
        assert!(!r.can_transfer_int(2));
        assert!(ModPkRing::new(11, 2).unwrap().can_transfer_scaled(3, 2, 4)); // 2*3*16=96 < 121
        assert!(!ModPkRing::new(11, 2).unwrap().can_transfer_scaled(4, 2, 4)); // 128 >= 121
        assert!(!ModPkRing::new(2, 3).unwrap().can_invert_beta(2));
        assert!(ModPkRing::new(7, 2).unwrap().can_invert_beta(2));
    }

    #[test]
    fn vp_k_ultrametric_and_mul() {
        let r = ModPkRing::new(3, 3).unwrap(); // mod 27
        assert_eq!(r.vp_k(0), 3);
        assert_eq!(r.vp_k(9), 2);
        assert_eq!(r.vp_k(6), 1);
        assert_eq!(r.vp_k(r.mod_add(9, 6)), 1); // min(2, 1) == 1
        assert_eq!(r.vp_k(r.mod_mul(3, 3)), 2); // 1 + 1 == 2
        assert_eq!(r.vp_k(r.mod_mul(9, 9)), 3); // capped at k=3
    }

    #[test]
    fn hensel_lifts_sqrt2_mod_7_to_49_to_343() {
        let r7 = ModPkRing::new(7, 1).unwrap();
        let (r49, l1) = r7.hensel_step(3, 3 * 3 - 2, 2 * 3).unwrap();
        assert_eq!((r49.m, l1), (49, 10));
        assert_eq!(r49.canon((l1 as i128) * (l1 as i128) - 2), 0);
        let (r343, l2) = r49
            .hensel_step(l1, (l1 as i128) * (l1 as i128) - 2, 2 * (l1 as i128))
            .unwrap();
        assert_eq!((r343.m, l2), (343, 108));
        assert_eq!(r343.canon((l2 as i128) * (l2 as i128) - 2), 0);
        assert_eq!(r7.hensel_step(0, 0, 0), Err(ModPkError::SingularLift(7)));
        assert_eq!(r7.hensel_step(1, -1, 2), Err(ModPkError::NotARoot));
    }

    #[test]
    fn crt_reconstructs_and_rejects_same_prime() {
        let (r, m) = crt_recon(&[
            (ModPkRing::new(3, 1).unwrap(), 2),
            (ModPkRing::new(5, 1).unwrap(), 3),
        ])
        .unwrap();
        assert_eq!((r, m), (8, 15));
        assert_eq!(
            crt_recon(&[
                (ModPkRing::new(3, 1).unwrap(), 1),
                (ModPkRing::new(3, 2).unwrap(), 4),
            ]),
            Err(ModPkError::NotCoprime(3, 3))
        );
    }
}
