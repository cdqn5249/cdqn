use crate::Bool3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvalHalt {
    TrapDivByZero,
    TrapOverflow,
    Exhausted(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fuel {
    pub steps: u64,
    pub work: u64,
    pub span: u64,
    pub recovery: u64,
    pub b_max: u32,
    pub z_max: i32,
}

impl Fuel {
    pub fn debit_step(mut self, w: u64, t: u64) -> Result<Self, EvalHalt> {
        if self.steps == 0 {
            return Err(EvalHalt::Exhausted("steps"));
        }
        if self.work < w {
            return Err(EvalHalt::Exhausted("W"));
        }
        if self.span < t {
            return Err(EvalHalt::Exhausted("T"));
        }
        self.steps -= 1;
        self.work -= w;
        self.span -= t;
        Ok(self)
    }
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rat {
    pub num: i128,
    pub den: i128, // strictly > 0, gcd(|num|, den) == 1
}

impl Rat {
    pub fn new(num: i128, den: i128) -> Result<Self, EvalHalt> {
        if den == 0 {
            return Err(EvalHalt::TrapDivByZero);
        }
        let (n, d) = if den < 0 {
            (
                num.checked_neg().ok_or(EvalHalt::TrapOverflow)?,
                den.checked_neg().ok_or(EvalHalt::TrapOverflow)?,
            )
        } else {
            (num, den)
        };
        if n == 0 {
            return Ok(Self { num: 0, den: 1 });
        }
        let g = gcd_u128(n.unsigned_abs(), d.unsigned_abs()) as i128;
        Ok(Self {
            num: n / g,
            den: d / g,
        })
    }

    pub fn is_exact_int(self) -> bool {
        self.den == 1
    }

    pub fn add(self, other: Self) -> Result<Self, EvalHalt> {
        let a = self.num.checked_mul(other.den).ok_or(EvalHalt::TrapOverflow)?;
        let b = other.num.checked_mul(self.den).ok_or(EvalHalt::TrapOverflow)?;
        let n = a.checked_add(b).ok_or(EvalHalt::TrapOverflow)?;
        let d = self.den.checked_mul(other.den).ok_or(EvalHalt::TrapOverflow)?;
        Self::new(n, d)
    }

    pub fn to_dyadic_bracket(self, z: i32) -> Result<(i128, i128), EvalHalt> {
        if z < 0 {
            return Err(EvalHalt::TrapOverflow);
        }
        let scale = 1i128.checked_shl(z as u32).ok_or(EvalHalt::TrapOverflow)?;
        let scaled_num = self.num.checked_mul(scale).ok_or(EvalHalt::TrapOverflow)?;
        let k_lo = scaled_num.div_euclid(self.den);
        let k_hi = scaled_num
            .checked_add(self.den - 1)
            .ok_or(EvalHalt::TrapOverflow)?
            .div_euclid(self.den);
        Ok((k_lo, k_hi))
    }
}

/// Exact binary fixed-point value k * 2^(-z), with explicit ceilings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scaled2 {
    pub k: i128,
    pub z: i32,
}

impl Scaled2 {
    pub fn new(k: i128, z: i32, z_max: i32, b_max: u32) -> Result<Self, EvalHalt> {
        if z.abs() > z_max {
            return Err(EvalHalt::Exhausted("z_max"));
        }
        let bits = 128u32 - k.unsigned_abs().leading_zeros();
        if bits > b_max {
            return Err(EvalHalt::Exhausted("b_max"));
        }
        Ok(Self { k, z })
    }

    pub fn add_chk(self, other: Self, z_max: i32, b_max: u32) -> Result<Self, EvalHalt> {
        let target_z = self.z.max(other.z);
        if target_z.abs() > z_max {
            return Err(EvalHalt::Exhausted("z_max"));
        }
        let sa = self
            .k
            .checked_mul(1i128.checked_shl((target_z - self.z) as u32).ok_or(EvalHalt::TrapOverflow)?)
            .ok_or(EvalHalt::TrapOverflow)?;
        let sb = other
            .k
            .checked_mul(1i128.checked_shl((target_z - other.z) as u32).ok_or(EvalHalt::TrapOverflow)?)
            .ok_or(EvalHalt::TrapOverflow)?;
        let sum = sa.checked_add(sb).ok_or(EvalHalt::TrapOverflow)?;
        Self::new(sum, target_z, z_max, b_max)
    }

    pub fn mul_chk(self, other: Self, z_max: i32, b_max: u32) -> Result<Self, EvalHalt> {
        let z = self.z.checked_add(other.z).ok_or(EvalHalt::TrapOverflow)?;
        let k = self.k.checked_mul(other.k).ok_or(EvalHalt::TrapOverflow)?;
        Self::new(k, z, z_max, b_max)
    }
}

/// Constructive e enclosure (Spec 12 v1): S_n = sum_{k=0}^n 1/k!,
/// tail 0 < e - S_n < 1 / (n * n!) for n >= 1.
pub fn e_enclosure(n: u32) -> Result<(Rat, Rat), EvalHalt> {
    if n == 0 {
        return Err(EvalHalt::TrapOverflow);
    }
    let mut fact: i128 = 1;
    let mut terms_fact: Vec<i128> = Vec::with_capacity(n as usize + 1);
    terms_fact.push(1);
    for k in 1..=n {
        fact = fact.checked_mul(k as i128).ok_or(EvalHalt::TrapOverflow)?;
        terms_fact.push(fact);
    }
    let mut s_num: i128 = 0;
    for f in terms_fact {
        s_num = s_num
            .checked_add(fact / f)
            .ok_or(EvalHalt::TrapOverflow)?;
    }
    let lo = Rat::new(s_num, fact)?;
    let tail_den = fact.checked_mul(n as i128).ok_or(EvalHalt::TrapOverflow)?;
    let hi = lo.add(Rat::new(1, tail_den)?)?;
    Ok((lo, hi))
}

/// Compare ExactReal(e) vs 2718/1000 at dyadic zoom z (Spec 12 v1 / Example 02).
pub fn eval_check_e_gt_2718(z: i32, fuel: Fuel) -> Result<(Bool3, Fuel), EvalHalt> {
    if z > fuel.z_max {
        return Err(EvalHalt::Exhausted("z_max"));
    }
    let f1 = fuel.debit_step(2, 2)?;
    let (e_lo_r, e_hi_r) = e_enclosure(8)?;
    let (e_lo, _) = e_lo_r.to_dyadic_bracket(z)?;
    let (_, e_hi) = e_hi_r.to_dyadic_bracket(z)?;
    let (rhs_lo, rhs_hi) = Rat::new(2718, 1000)?.to_dyadic_bracket(z)?;
    let diff_lo = e_lo - rhs_hi;
    let diff_hi = e_hi - rhs_lo;
    let cmp = if diff_lo > 0 {
        Bool3::True
    } else if diff_hi < 0 {
        Bool3::False
    } else {
        Bool3::Indeterminate(diff_lo, diff_hi)
    };
    Ok((cmp, f1))
}

/// Loop-carried fuel accumulation (mirrors Example 03).
pub fn eval_accum_scaled(vec: &[Scaled2], mut fuel: Fuel) -> Result<(Scaled2, Fuel), EvalHalt> {
    let mut acc = Scaled2::new(0, 4, fuel.z_max, fuel.b_max)?;
    for &x in vec {
        fuel = fuel.debit_step(1, 1)?;
        // Explicit Qbypass mul_one_scaled: x * 1 == x (pure, trap-free).
        acc = acc.add_chk(x, fuel.z_max, fuel.b_max)?;
    }
    Ok((acc, fuel))
}

pub fn run_examples_report() -> Result<String, EvalHalt> {
    let f = Fuel {
        steps: 24,
        work: 32,
        span: 24,
        recovery: 0,
        b_max: 64,
        z_max: 24,
    };
    let ex1_ok = Rat::new(6, 2)?.is_exact_int();
    let ex1_no = Rat::new(7, 2)?.is_exact_int();
    let ex1_div0 = Rat::new(7, 0).err();

    let (ex2_z4, f_z4) = eval_check_e_gt_2718(4, f)?;
    let (ex2_z12, f_z12) = eval_check_e_gt_2718(12, f_z4)?;

    let one = Scaled2::new(1, 0, 8, 64)?;
    let vec = [
        Scaled2::new(4, 4, 8, 64)?.mul_chk(one, 8, 64)?,
        Scaled2::new(8, 4, 8, 64)?,
        Scaled2::new(16, 4, 8, 64)?,
        Scaled2::new(4, 4, 8, 64)?,
    ];
    let (ex3_acc, f_ex3) = eval_accum_scaled(&vec, f)?;

    Ok(format!(
        "ex1: 6/2_int={ex1_ok} 7/2_int={ex1_no} 7/0={ex1_div0:?}\n\
         ex2: e_gt_2.718@z4={ex2_z4:?} e_gt_2.718@z12={ex2_z12:?} steps_left={}\n\
         ex3: sum_k={} z={} steps_left={}",
        f_z12.steps, ex3_acc.k, ex3_acc.z, f_ex3.steps
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rat_exact_int_and_div0() {
        assert!(Rat::new(6, 2).unwrap().is_exact_int());
        assert!(!Rat::new(7, 2).unwrap().is_exact_int());
        assert_eq!(Rat::new(7, 0), Err(EvalHalt::TrapDivByZero));
    }

    #[test]
    fn e_vs_2718_indeterminate_at_z4_true_at_z12() {
        let f = Fuel {
            steps: 10,
            work: 10,
            span: 10,
            recovery: 0,
            b_max: 64,
            z_max: 24,
        };
        let (c4, f1) = eval_check_e_gt_2718(4, f).unwrap();
        assert!(matches!(c4, Bool3::Indeterminate(_, _)));
        let (c12, f2) = eval_check_e_gt_2718(12, f1).unwrap();
        assert_eq!(c12, Bool3::True);
        assert_eq!(f2.steps, 8);
    }

    #[test]
    fn scaled_overflow_halts_no_tier3_fallback() {
        let a = Scaled2::new(3, 5, 8, 64).unwrap();
        assert_eq!(a.mul_chk(a, 8, 64), Err(EvalHalt::Exhausted("z_max")));
    }

    #[test]
    fn loop_fuel_exhaustion_halts() {
        let f = Fuel {
            steps: 2,
            work: 10,
            span: 10,
            recovery: 0,
            b_max: 64,
            z_max: 8,
        };
        let vec = [
            Scaled2::new(1, 4, 8, 64).unwrap(),
            Scaled2::new(1, 4, 8, 64).unwrap(),
            Scaled2::new(1, 4, 8, 64).unwrap(),
        ];
        assert_eq!(
            eval_accum_scaled(&vec, f),
            Err(EvalHalt::Exhausted("steps"))
        );
    }
}
