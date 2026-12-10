//! T94/T107: the closed DCC profile registry and module-import attenuation.
//!
//! Two operations are deliberately kept distinct (candidate spec
//! `docs/dcc_profile.md` §3-§4):
//! - the **symmetric lattice meet** `⊓` over the closed five-state registry
//!   `{baseline, loop-1 (T138), pure-1, strict-1, pure-strict-1}`
//!   (`pure ⊓ strict = pure-strict`), whose `may_emit` combines as `∧`;
//!   this is the closure `canonical_ident` describes; and
//! - the **asymmetric import attenuation** `P_eff = P_root ◁ P_lib`
//!   implemented by [`attenuate`], where `may_emit` is inherited from the
//!   importing root (an import never disables the root's emission) while
//!   every ceiling and `enc_max` take the minimum. `◁` is not `⊓`: it is
//!   non-commutative (`strict ◁ pure = strict` but `pure ◁ strict =
//!   pure-strict`), and a meet outside the closed registry fails closed
//!   rather than escalating to `d`.
//!
//! The registry is a *reading* of the candidate spec, not a promotion: the
//! frozen QnIR corpus profile parameters are unchanged and every existing
//! `Q(dcc)` identifier keeps its current behavior.

use crate::ast::{HeaderKind, Program};

/// The baseline structural ceiling (`S_max`) of the frozen corpus profile.
pub const BASE_S_MAX: u64 = 4096;
pub const BASE_TRIP_CEILING: u32 = 1;
pub const BASE_C_MAX: u64 = 8;
pub const BASE_F_MAX: u64 = 64;
/// T138: the draft.4 additive loop profile's trip ceiling
/// (`docs/dcc_profile.md` §3, `qir-prof-loop-1`).
pub const LOOP_TRIP_CEILING: u32 = 8;

/// One resolved DCC profile record (the subset of `docs/dcc_profile.md` §2
/// relevant to QnLang lowering).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DccProfile {
    /// Canonical `Q(dcc)` identifier (`d`, `dcc_pure_1`, `dcc_strict_1`, ...).
    pub ident: String,
    /// Maximum encoding rank (1 = `qir-enc-1` … 5 = `qir-enc-5`).
    pub enc_max: u32,
    /// Emission capability.
    pub may_emit: bool,
    /// Pre-DP structural state-cardinality ceiling.
    pub s_max: u64,
    /// Declared per-back-edge trip ceiling (carried; QnLang `trip(K)` is an
    /// unroll count and is not gated by this field).
    pub trip_ceiling: u32,
    /// Declared call-graph depth ceiling.
    pub c_max: u64,
    /// Declared frame live-argument ceiling.
    pub f_max: u64,
    /// Optional declared work budget in `U`.
    pub work_budget: Option<u64>,
}

impl Default for DccProfile {
    fn default() -> Self {
        Self::baseline()
    }
}

impl DccProfile {
    /// The baseline profile of the existing identifier set. `enc_max = 5`
    /// admits every encoding; the emitted `V.prof` string is selected from the
    /// target by the caller (calls on `qir-enc-4`, bootstrap on `qir-enc-5`).
    pub fn baseline() -> Self {
        DccProfile {
            ident: "d".to_string(),
            enc_max: 5,
            may_emit: true,
            s_max: BASE_S_MAX,
            trip_ceiling: BASE_TRIP_CEILING,
            c_max: BASE_C_MAX,
            f_max: BASE_F_MAX,
            work_budget: None,
        }
    }

    /// `qir-prof-pure-1`: no emission, tight structural ceilings.
    pub fn pure() -> Self {
        DccProfile {
            ident: "dcc_pure_1".to_string(),
            enc_max: 5,
            may_emit: false,
            s_max: 1024,
            trip_ceiling: BASE_TRIP_CEILING,
            c_max: 4,
            f_max: 32,
            work_budget: None,
        }
    }

    /// `qir-prof-strict-1`: `qir-enc-4` ceiling, tight structural ceilings.
    pub fn strict() -> Self {
        DccProfile {
            ident: "dcc_strict_1".to_string(),
            enc_max: 4,
            may_emit: true,
            s_max: 1024,
            trip_ceiling: BASE_TRIP_CEILING,
            c_max: 4,
            f_max: 32,
            work_budget: None,
        }
    }

    /// T138: `qir-prof-loop-1` (draft.4): the baseline tuple with
    /// `trip_ceiling = 8`, enabling bounded multi-iteration loops.
    pub fn loop_1() -> Self {
        DccProfile {
            ident: "dcc_loop_1".to_string(),
            enc_max: 5,
            may_emit: true,
            s_max: BASE_S_MAX,
            trip_ceiling: LOOP_TRIP_CEILING,
            c_max: BASE_C_MAX,
            f_max: BASE_F_MAX,
            work_budget: None,
        }
    }

    /// `qir-prof-pure-strict-1`: the meet of `pure-1` and `strict-1`.
    pub fn pure_strict() -> Self {
        DccProfile {
            ident: "dcc_pure_strict_1".to_string(),
            enc_max: 4,
            may_emit: false,
            s_max: 1024,
            trip_ceiling: BASE_TRIP_CEILING,
            c_max: 4,
            f_max: 32,
            work_budget: None,
        }
    }
}

/// Encoding-version rank for `enc_max` comparisons; `None` if unknown.
pub fn enc_rank(enc: &str) -> Option<u32> {
    match enc {
        "qir-enc-1" => Some(1),
        "qir-enc-2" => Some(2),
        "qir-enc-3" => Some(3),
        "qir-enc-4" => Some(4),
        "qir-enc-5" => Some(5),
        _ => None,
    }
}

/// Closed `Q(dcc)` identifier registry (`docs/dcc_profile.md` §3.1). The
/// existing identifier set is preserved verbatim; `dcc_pure_1` and
/// `dcc_strict_1` are additive.
pub fn for_ident(id: &str) -> Option<DccProfile> {
    match id.trim() {
        "d" | "dc" | "dcc0" | "dcc1" | "dcc2" | "dcc3" | "dcc4" => Some(DccProfile::baseline()),
        "dcc_pure_1" => Some(DccProfile::pure()),
        "dcc_strict_1" => Some(DccProfile::strict()),
        "dcc_pure_strict_1" => Some(DccProfile::pure_strict()),
        "dcc_loop_1" => Some(DccProfile::loop_1()),
        _ => None,
    }
}

/// The first declared `Q(dcc)` identifier of a program, if any.
pub fn dcc_ident(p: &Program) -> Option<&str> {
    p.headers.iter().find_map(|h| match &h.kind {
        HeaderKind::Dcc(v) => Some(v.as_str()),
        _ => None,
    })
}

/// The resolved profile of a program; `None` when the header is absent or
/// unregistered.
pub fn profile_of(p: &Program) -> Option<DccProfile> {
    dcc_ident(p).and_then(for_ident)
}

/// Rewrite the first `Q(dcc)` header to `ident` (in-memory only). Returns
/// `false` when the program has no `Q(dcc)` header (G10 owns that case).
pub fn set_profile(p: &mut Program, ident: &str) -> bool {
    for h in p.headers.iter_mut() {
        if let HeaderKind::Dcc(v) = &mut h.kind {
            *v = ident.to_string();
            return true;
        }
    }
    false
}

/// T138: the symmetric same-scope meet `⊓` (§4 fieldwise rules):
/// `may_emit` combines as `∧` (unlike [`attenuate`]), every ceiling and
/// `enc_max` take the minimum, `gateway` is not part of the QnLang-side
/// record (both operands carry the declared 20 U). The five-state set
/// `{baseline, loop-1, pure-1, strict-1, pure-strict-1}` is closed under it
/// (`loop-1 ⊓ baseline = baseline` via `trip_ceiling = min(8, 1) = 1`).
pub fn meet(a: &DccProfile, b: &DccProfile) -> DccProfile {
    DccProfile {
        ident: a.ident.clone(),
        enc_max: a.enc_max.min(b.enc_max),
        may_emit: a.may_emit && b.may_emit,
        s_max: a.s_max.min(b.s_max),
        trip_ceiling: a.trip_ceiling.min(b.trip_ceiling),
        c_max: a.c_max.min(b.c_max),
        f_max: a.f_max.min(b.f_max),
        work_budget: match (a.work_budget, b.work_budget) {
            (Some(x), Some(y)) => Some(x.min(y)),
            (Some(x), None) => Some(x),
            (None, Some(y)) => Some(y),
            (None, None) => None,
        },
    }
}

/// Asymmetric module-import attenuation `P_eff = P_root ◁ P_lib` (T107).
///
/// This is **not** the symmetric lattice meet `⊓`: `may_emit` is inherited
/// from the importing root (`inner`), so a pure library import never disables
/// the root's emission, while every ceiling is the minimum and `enc_max` the
/// minimum encoding rank. The operator is non-commutative by design
/// (`strict ◁ pure` keeps `may_emit = true`; `pure ◁ strict` does not). The
/// resulting profile is resolved back to a registry member by
/// [`canonical_ident`], which fails closed on combinations outside the closed
/// four-state set.
pub fn attenuate(inner: &DccProfile, ctx: &DccProfile) -> DccProfile {
    DccProfile {
        ident: inner.ident.clone(),
        enc_max: inner.enc_max.min(ctx.enc_max),
        may_emit: inner.may_emit,
        s_max: inner.s_max.min(ctx.s_max),
        trip_ceiling: inner.trip_ceiling.min(ctx.trip_ceiling),
        c_max: inner.c_max.min(ctx.c_max),
        f_max: inner.f_max.min(ctx.f_max),
        work_budget: match (inner.work_budget, ctx.work_budget) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        },
    }
}

/// The canonical `Q(dcc)` identifier of an effective profile, over the
/// closed lattice states (T96; T138 adds `loop-1`). `None` means the meet
/// produced a combination outside the closed set: the caller MUST fail
/// closed (Gate 10 `E_GROUNDING_VIOLATION`), never escalate to the
/// baseline `d`. T138: `trip_ceiling` discriminates ahead of the baseline
/// branch — a `trip_ceiling = 8` baseline tuple resolves to `dcc_loop_1`,
/// never `d`, and tight/baseline branches require `trip_ceiling == 1`.
pub fn canonical_ident(p: &DccProfile) -> Option<&'static str> {
    let tight = p.s_max <= 1024 && p.c_max <= 4 && p.f_max <= 32;
    let trip1 = p.trip_ceiling == BASE_TRIP_CEILING;
    if p.trip_ceiling == LOOP_TRIP_CEILING
        && p.may_emit
        && p.enc_max >= 5
        && p.s_max == BASE_S_MAX
        && p.c_max == BASE_C_MAX
        && p.f_max == BASE_F_MAX
    {
        Some("dcc_loop_1")
    } else if tight && trip1 && !p.may_emit && p.enc_max == 4 {
        Some("dcc_pure_strict_1")
    } else if tight && trip1 && !p.may_emit && p.enc_max >= 5 {
        Some("dcc_pure_1")
    } else if tight && trip1 && p.may_emit && p.enc_max == 4 {
        Some("dcc_strict_1")
    } else if trip1
        && p.may_emit
        && p.enc_max >= 5
        && p.s_max == BASE_S_MAX
        && p.c_max == BASE_C_MAX
        && p.f_max == BASE_F_MAX
    {
        Some("d")
    } else {
        None
    }
}

/// The `V.prof` string emitted into the QnIR envelope for a profile. `None`
/// for an unclosed combination (fail closed; the caller emits Gate 10).
pub fn qnir_name(p: &DccProfile, bootstrap: bool) -> Option<&'static str> {
    match canonical_ident(p)? {
        "dcc_pure_strict_1" => Some("qir-prof-pure-strict-1"),
        "dcc_pure_1" => Some("qir-prof-pure-1"),
        "dcc_strict_1" => Some("qir-prof-strict-1"),
        // T138: the loop profile emits its own name under either target
        // (enc_max=5 admits both; the envelope profile is not target-shaped).
        "dcc_loop_1" => Some("qir-prof-loop-1"),
        _ => Some(if bootstrap {
            "qir-prof-ext-bootstrap-1"
        } else {
            "qir-prof-ext-calls-1"
        }),
    }
}
