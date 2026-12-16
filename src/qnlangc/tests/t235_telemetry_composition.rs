//! T235: DCC telemetry composition (§4 of `docs/dcc_profile.md`).
//! Bounds compose by `max`, clock/lane floors by `min`, `calibrated`
//! conjoins, and any field unset on either side remains unset — under both
//! the symmetric meet and asymmetric attenuation. Registry profiles carry
//! all-unset telemetry (no committed calibration vector), so both claim
//! bars are closed today.

use qnlangc::dcc::{attenuate, meet, Bound, DccProfile, TelemetrySchema};

fn full(calibrated: bool) -> TelemetrySchema {
    TelemetrySchema {
        calibrated,
        alpha_compute: Some(Bound::new(1, 2)),
        beta_bus: Some(Bound::new(1, 4)),
        tau_u: [Some(Bound::new(3, 1)); 7],
        tau_t: [Some(Bound::new(10, 1)); 7],
        eps_u: Some(Bound::new(0, 1)),
        eps_t: Some(Bound::new(0, 1)),
        kappa_dcc: Some(2),
        kappa_t: Some(4),
        tau_compute: Some(Bound::new(2, 1)),
        f_clk_ref: Some(Bound::new(3_000_000, 1)),
        l_exec: Some(Bound::new(1, 1)),
    }
}

fn with(t: TelemetrySchema) -> DccProfile {
    let mut p = DccProfile::baseline();
    p.telemetry = t;
    p
}

#[test]
fn t235_registry_profiles_claim_nothing() {
    for p in [
        DccProfile::baseline(),
        DccProfile::pure(),
        DccProfile::strict(),
        DccProfile::loop_1(),
        DccProfile::pure_strict(),
    ] {
        assert!(!p.reuse_claim_allowed(), "registry profile must not claim reuse: {}", p.ident);
        assert!(!p.t_phys_claim_allowed(), "registry profile must not claim T_phys: {}", p.ident);
        assert!(!p.telemetry.all_declared());
    }
}

#[test]
fn t235_meet_composes_max_min_and_calibrated() {
    let mut a = full(true);
    a.alpha_compute = Some(Bound::new(1, 2));
    a.f_clk_ref = Some(Bound::new(100, 1));
    a.tau_u[0] = Some(Bound::new(3, 1));
    let mut b = full(true);
    b.alpha_compute = Some(Bound::new(3, 4));
    b.f_clk_ref = Some(Bound::new(80, 1));
    b.tau_u[0] = Some(Bound::new(2, 1));
    b.calibrated = false;
    let m = meet(&with(a), &with(b));
    assert_eq!(m.telemetry.alpha_compute, Some(Bound::new(3, 4)), "alpha takes max");
    assert_eq!(m.telemetry.f_clk_ref, Some(Bound::new(80, 1)), "f_clk_ref takes min");
    assert_eq!(m.telemetry.tau_u[0], Some(Bound::new(3, 1)), "tau_u takes max");
    assert!(!m.telemetry.calibrated, "calibrated conjoins");
    assert!(!m.t_phys_claim_allowed());
}

#[test]
fn t235_unset_propagates_never_defaults() {
    let mut a = full(true);
    a.alpha_compute = None;
    let b = full(true);
    let m = meet(&with(a), &with(b));
    assert_eq!(m.telemetry.alpha_compute, None, "unset on either side stays unset");
    assert!(m.telemetry.calibrated);
    assert!(!m.t_phys_claim_allowed(), "any unset field forbids the T_phys claim");
    assert!(m.reuse_claim_allowed(), "calibrated alone still admits the reuse bar");
}

#[test]
fn t235_attenuate_shares_telemetry_rules() {
    let mut a = full(true);
    a.beta_bus = Some(Bound::new(5, 1));
    let mut b = full(false);
    b.beta_bus = Some(Bound::new(4, 1));
    b.l_exec = Some(Bound::new(2, 1));
    a.l_exec = Some(Bound::new(1, 1));
    let att = attenuate(&with(a.clone()), &with(b.clone()));
    let meet = meet(&with(a), &with(b));
    assert_eq!(att.telemetry, meet.telemetry, "telemetry composition is operator-independent");
    assert_eq!(att.telemetry.beta_bus, Some(Bound::new(5, 1)));
    assert_eq!(att.telemetry.l_exec, Some(Bound::new(1, 1)));
}

#[test]
fn t235_full_declared_and_calibrated_claims() {
    let p = with(full(true));
    assert!(p.telemetry.all_declared());
    assert!(p.reuse_claim_allowed());
    assert!(p.t_phys_claim_allowed());
    let mut partial = full(true);
    partial.tau_t[3] = None;
    let q = with(partial);
    assert!(!q.t_phys_claim_allowed(), "one unset tier forbids the T_phys claim");
    assert!(q.reuse_claim_allowed());
}
