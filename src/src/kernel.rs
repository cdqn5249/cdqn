//! Deterministic witness-checking kernel (`QNL\0WTC`), epistemic composition
//! (Spec 01 v2), Qbypass verification (Spec 09/11 v2), and Pareto proof
//! selection (Spec 14 v2). Zero external crates, zero unsafe code.

use std::collections::BTreeSet;

use crate::receipt::{sha3_256, to_hex};
use crate::DEFAULT_ALG_ALLOWLIST;

const WTC_MAGIC: &[u8; 7] = b"QNL\0WTC";
const WTC_VERSION_V1: u8 = 0x01;
const ALG_SHA3_256: u8 = 0x02;

#[derive(Debug, Clone, PartialEq)]
pub enum Ev {
    Proved(String),
    Measured {
        receipt_hash: String,
        n: u64,
        min_val: f64,
        max_val: f64,
    },
    MeasuredPending,
    Grounded {
        witness_hash: String,
        receipt_hash: String,
    },
    TrustedRoot(Vec<String>),
    Unproved,
    Refuted {
        claim_ref: String,
        receipt_hash: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BoundClaim {
    Upper(f64),
    Lower(f64),
    Interval(f64, f64),
    Exact(f64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KernelError {
    EmptySample,
    CannotGroundNonProved,
    RevokedRule(String),
    UnknownRule(String),
    PreconditionFailed(&'static str),
    BadWtcHeader(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QbypassClaim {
    pub rule_id: String,
    pub old_expr: String,
    pub new_expr: String,
    pub is_pure: bool,
    pub is_trap_free: bool,
    pub is_finite: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofMetrics {
    pub id: String,
    pub is_constructive: bool,
    pub w_check: u64,
    pub w_extract: Option<u64>,
    pub steps: u64,
    pub has_why: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prefer {
    MinWExtract,
    MinStepsWithWhy,
}

fn push_lp(buf: &mut Vec<u8>, s: &str) {
    buf.extend_from_slice(&(s.len() as u64).to_le_bytes());
    buf.extend_from_slice(s.as_bytes());
}

fn combine_hashes(a: &str, b: &str) -> String {
    let mut buf = Vec::new();
    let (x, y) = if a <= b { (a, b) } else { (b, a) };
    push_lp(&mut buf, x);
    push_lp(&mut buf, y);
    to_hex(&sha3_256(&buf))
}

/// Total binary epistemic composition (Spec 01 v2 §3).
/// Never promotes Measured/TrustedRoot/Unproved to Proved;
/// Grounded o Grounded drops to Proved until a composite receipt runs.
pub fn compose_ev(a: &Ev, b: &Ev) -> Ev {
    match (a, b) {
        (Ev::Refuted { claim_ref, receipt_hash }, _)
        | (_, Ev::Refuted { claim_ref, receipt_hash }) => Ev::Refuted {
            claim_ref: claim_ref.clone(),
            receipt_hash: receipt_hash.clone(),
        },
        (Ev::Unproved, _) | (_, Ev::Unproved) => Ev::Unproved,
        (Ev::TrustedRoot(s1), Ev::TrustedRoot(s2)) => {
            let mut set: BTreeSet<String> = s1.iter().cloned().collect();
            set.extend(s2.iter().cloned());
            Ev::TrustedRoot(set.into_iter().collect())
        }
        (Ev::TrustedRoot(s), _) | (_, Ev::TrustedRoot(s)) => Ev::TrustedRoot(s.clone()),
        (Ev::Measured { .. }, _)
        | (_, Ev::Measured { .. })
        | (Ev::MeasuredPending, _)
        | (_, Ev::MeasuredPending) => Ev::MeasuredPending,
        (Ev::Grounded { witness_hash: w1, .. }, Ev::Grounded { witness_hash: w2, .. })
        | (Ev::Grounded { witness_hash: w1, .. }, Ev::Proved(w2))
        | (Ev::Proved(w1), Ev::Grounded { witness_hash: w2, .. })
        | (Ev::Proved(w1), Ev::Proved(w2)) => Ev::Proved(combine_hashes(w1, w2)),
    }
}

/// Same-claim reconciliation (Spec 01 v2 §4): Grounded vs Refuted.
pub fn reconcile(
    claim_ref: &str,
    bound: BoundClaim,
    proved_ev: &Ev,
    measured_ev: &Ev,
) -> Result<Ev, KernelError> {
    let witness_hash = match proved_ev {
        Ev::Proved(w) => w.clone(),
        _ => return Err(KernelError::CannotGroundNonProved),
    };
    let (receipt_hash, n, min_val, max_val) = match measured_ev {
        Ev::Measured {
            receipt_hash,
            n,
            min_val,
            max_val,
        } => (receipt_hash.clone(), *n, *min_val, *max_val),
        _ => return Err(KernelError::CannotGroundNonProved),
    };
    if n < 1 || min_val > max_val {
        return Err(KernelError::EmptySample);
    }
    let ok = match bound {
        BoundClaim::Upper(u) => min_val >= 0.0 && max_val <= u,
        BoundClaim::Lower(l) => min_val >= l,
        BoundClaim::Interval(l, u) => min_val >= l && max_val <= u,
        BoundClaim::Exact(v) => min_val == v && max_val == v,
    };
    if ok {
        Ok(Ev::Grounded {
            witness_hash,
            receipt_hash,
        })
    } else {
        Ok(Ev::Refuted {
            claim_ref: claim_ref.to_string(),
            receipt_hash,
        })
    }
}

pub fn encode_wtc_witness(payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(19 + payload.len());
    out.extend_from_slice(WTC_MAGIC);
    out.push(WTC_VERSION_V1);
    out.push(ALG_SHA3_256);
    out.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(payload);
    out
}

pub fn verify_wtc_header(bytes: &[u8]) -> Result<&[u8], KernelError> {
    if bytes.len() < 19 {
        return Err(KernelError::BadWtcHeader("too short"));
    }
    if &bytes[0..7] != WTC_MAGIC {
        return Err(KernelError::BadWtcHeader("bad magic"));
    }
    if bytes[7] != WTC_VERSION_V1 {
        return Err(KernelError::BadWtcHeader("unsupported version"));
    }
    if !DEFAULT_ALG_ALLOWLIST.contains(&bytes[8]) {
        return Err(KernelError::BadWtcHeader("disallowed alg_id"));
    }
    let plen = u64::from_le_bytes(bytes[9..17].try_into().unwrap()) as usize;
    let slen = u16::from_le_bytes(bytes[17..19].try_into().unwrap()) as usize;
    let total = 19usize
        .checked_add(slen)
        .and_then(|x| x.checked_add(plen))
        .ok_or(KernelError::BadWtcHeader("length overflow"))?;
    if bytes.len() != total {
        return Err(KernelError::BadWtcHeader("payload length mismatch"));
    }
    Ok(&bytes[19 + slen..total])
}

/// Checks Qbypass witness preconditions + rule_revoked denylist and emits QNL\0WTC.
pub fn verify_qbypass(
    claim: &QbypassClaim,
    rule_revoked: &[&str],
) -> Result<(Ev, Vec<u8>), KernelError> {
    if rule_revoked.contains(&claim.rule_id.as_str()) {
        return Err(KernelError::RevokedRule(claim.rule_id.clone()));
    }
    if !claim.is_pure {
        return Err(KernelError::PreconditionFailed("rewrite target is not pure"));
    }
    if !claim.is_trap_free {
        return Err(KernelError::PreconditionFailed("rewrite target may trap"));
    }
    match claim.rule_id.as_str() {
        "mul_one_scaled" | "div_one_exact" => {}
        "mul_zero_pure" => {
            if !claim.is_finite {
                return Err(KernelError::PreconditionFailed(
                    "mul_zero_pure requires finite value",
                ));
            }
        }
        _ => return Err(KernelError::UnknownRule(claim.rule_id.clone())),
    }

    let mut payload = Vec::new();
    push_lp(&mut payload, &claim.rule_id);
    push_lp(&mut payload, &claim.old_expr);
    push_lp(&mut payload, &claim.new_expr);
    let w_hash = to_hex(&sha3_256(&payload));
    let wtc = encode_wtc_witness(&payload);
    let _ = verify_wtc_header(&wtc)?;
    Ok((Ev::Proved(w_hash), wtc))
}

/// Explicit Pareto selection across verified proofs (Spec 14 v2 §4).
pub fn select_best_proof<'a>(
    proofs: &'a [ProofMetrics],
    pref: Prefer,
) -> Option<&'a ProofMetrics> {
    match pref {
        Prefer::MinWExtract => proofs
            .iter()
            .filter(|p| p.is_constructive && p.w_extract.is_some())
            .min_by_key(|p| (p.w_extract.unwrap(), p.w_check, p.steps)),
        Prefer::MinStepsWithWhy => proofs
            .iter()
            .min_by_key(|p| (!p.has_why, p.steps, p.w_check)),
    }
}

pub fn run_kernel_demo() -> Result<String, KernelError> {
    let claim = QbypassClaim {
        rule_id: "mul_one_scaled".into(),
        old_expr: "mul_chk(%x, %one)".into(),
        new_expr: "%x".into(),
        is_pure: true,
        is_trap_free: true,
        is_finite: true,
    };
    let (ev_proved, wtc) = verify_qbypass(&claim, &[])?;
    let w_prefix = match &ev_proved {
        Ev::Proved(h) => h[..16].to_string(),
        _ => unreachable!(),
    };
    let bound = BoundClaim::Upper(10.0);
    let measured = Ev::Measured {
        receipt_hash: "0x214eebcc1b770db8".into(),
        n: 5,
        min_val: 0.002,
        max_val: 0.002,
    };
    let grounded = reconcile("eval_examples_exact_T_ms", bound, &ev_proved, &measured)?;
    let breached = reconcile("tight_T_ms", BoundClaim::Upper(0.001), &ev_proved, &measured)?;
    let composed = compose_ev(&ev_proved, &measured);
    let interval_ok = reconcile("iv", BoundClaim::Interval(0.0, 1.0), &ev_proved, &measured)?;
    let exact_ok = reconcile("ex", BoundClaim::Exact(0.002), &ev_proved, &measured)?;
    let low_ok = reconcile("lo", BoundClaim::Lower(0.001), &ev_proved, &measured)?;
    let proofs = [
        ProofMetrics {
            id: "P_fast".into(),
            is_constructive: true,
            w_check: 20,
            w_extract: Some(80),
            steps: 10,
            has_why: false,
        },
        ProofMetrics {
            id: "P_why".into(),
            is_constructive: true,
            w_check: 25,
            w_extract: Some(120),
            steps: 5,
            has_why: true,
        },
    ];
    let best_w = select_best_proof(&proofs, Prefer::MinWExtract).unwrap();
    let best_why = select_best_proof(&proofs, Prefer::MinStepsWithWhy).unwrap();
    Ok(format!(
        "OK kernel_demo: wtc_bytes={} witness=0x{} reconcile_10ms={} breached={} interval={} exact={} low={} comp_pending={} best_w={} best_why={}",
        wtc.len(),
        w_prefix,
        matches!(grounded, Ev::Grounded { .. }),
        matches!(breached, Ev::Refuted { .. }),
        matches!(interval_ok, Ev::Grounded { .. }),
        matches!(exact_ok, Ev::Grounded { .. }),
        matches!(low_ok, Ev::Grounded { .. }),
        matches!(composed, Ev::MeasuredPending),
        best_w.id,
        best_why.id,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epistemic_composition_never_escalates() {
        let p = Ev::Proved("w1".into());
        let g = Ev::Grounded {
            witness_hash: "w2".into(),
            receipt_hash: "r2".into(),
        };
        let m = Ev::Measured {
            receipt_hash: "r3".into(),
            n: 5,
            min_val: 1.0,
            max_val: 2.0,
        };
        let tr = Ev::TrustedRoot(vec!["raw_asm_0".into()]);
        assert_eq!(compose_ev(&tr, &m), tr);
        assert!(matches!(compose_ev(&g, &g), Ev::Proved(_)));
        assert_eq!(compose_ev(&p, &m), Ev::MeasuredPending);
    }

    #[test]
    fn reconcile_requires_non_empty_and_catches_breach() {
        let p = Ev::Proved("w1".into());
        let empty = Ev::Measured {
            receipt_hash: "r0".into(),
            n: 0,
            min_val: 0.0,
            max_val: 0.0,
        };
        assert_eq!(
            reconcile("c", BoundClaim::Upper(5.0), &p, &empty),
            Err(KernelError::EmptySample)
        );
        let low_ok = Ev::Measured {
            receipt_hash: "r1".into(),
            n: 5,
            min_val: 12.0,
            max_val: 15.0,
        };
        assert!(matches!(
            reconcile("A4", BoundClaim::Lower(10.0), &p, &low_ok).unwrap(),
            Ev::Grounded { .. }
        ));
        assert!(matches!(
            reconcile("A4", BoundClaim::Lower(13.0), &p, &low_ok).unwrap(),
            Ev::Refuted { .. }
        ));
    }

    #[test]
    fn reconcile_interval_and_exact() {
        let p = Ev::Proved("w1".into());
        let m = Ev::Measured {
            receipt_hash: "r1".into(),
            n: 5,
            min_val: 1.0,
            max_val: 2.0,
        };
        assert!(matches!(
            reconcile("iv_ok", BoundClaim::Interval(0.0, 2.0), &p, &m).unwrap(),
            Ev::Grounded { .. }
        ));
        assert!(matches!(
            reconcile("iv_bad", BoundClaim::Interval(0.0, 1.5), &p, &m).unwrap(),
            Ev::Refuted { .. }
        ));
        let exact = Ev::Measured {
            receipt_hash: "r2".into(),
            n: 5,
            min_val: 3.0,
            max_val: 3.0,
        };
        assert!(matches!(
            reconcile("ex_ok", BoundClaim::Exact(3.0), &p, &exact).unwrap(),
            Ev::Grounded { .. }
        ));
        assert!(matches!(
            reconcile("ex_bad", BoundClaim::Exact(4.0), &p, &exact).unwrap(),
            Ev::Refuted { .. }
        ));
    }

    #[test]
    fn qbypass_enforces_purity_and_revocation() {
        let bad_pure = QbypassClaim {
            rule_id: "mul_zero_pure".into(),
            old_expr: "mul(mmio_read, 0)".into(),
            new_expr: "0".into(),
            is_pure: false,
            is_trap_free: true,
            is_finite: true,
        };
        assert!(matches!(
            verify_qbypass(&bad_pure, &[]),
            Err(KernelError::PreconditionFailed(_))
        ));
        let ok = QbypassClaim {
            is_pure: true,
            ..bad_pure
        };
        assert!(verify_qbypass(&ok, &[]).is_ok());
        assert_eq!(
            verify_qbypass(&ok, &["mul_zero_pure"]),
            Err(KernelError::RevokedRule("mul_zero_pure".into()))
        );
    }

    #[test]
    fn pareto_selects_min_w_extract_vs_why() {
        let proofs = [
            ProofMetrics {
                id: "P_geom".into(),
                is_constructive: true,
                w_check: 20,
                w_extract: Some(500),
                steps: 6,
                has_why: true,
            },
            ProofMetrics {
                id: "P_fast".into(),
                is_constructive: true,
                w_check: 40,
                w_extract: Some(80),
                steps: 18,
                has_why: false,
            },
            ProofMetrics {
                id: "P_class".into(),
                is_constructive: false,
                w_check: 10,
                w_extract: None,
                steps: 4,
                has_why: true,
            },
        ];
        assert_eq!(
            select_best_proof(&proofs, Prefer::MinWExtract).unwrap().id,
            "P_fast"
        );
        assert_eq!(
            select_best_proof(&proofs, Prefer::MinStepsWithWhy).unwrap().id,
            "P_class"
        );
    }
}
