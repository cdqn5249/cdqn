//! T239: `P_gap` Tier-2 portability predicate conforms to the BOC-2
//! conformance rows in `docs/boc.md` §7.4: T05 (gap of one), T06 (support
//! outside R ignored), T14 (empty R is malformed, never vacuous zero).
//! Step 6.3b saturation placement itself stays UNRESOLVED (evidence-gated);
//! this suite pins only the metric predicate, which is dormant until a BOC
//! invocation binds R and admissible support evidence.

use qnlangc::gates::p_gap;

fn ids(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn t239_boc2_t05_gap_of_one() {
    let r = ids(&["qir-prof-a", "qir-prof-b", "qir-prof-c", "qir-prof-d", "qir-prof-e"]);
    let s = ids(&["qir-prof-a", "qir-prof-b", "qir-prof-c", "qir-prof-d"]);
    assert_eq!(p_gap(&r, &s), Some(1));
}

#[test]
fn t239_boc2_t06_outside_support_ignored() {
    let r = ids(&["qir-prof-a", "qir-prof-b"]);
    let s = ids(&["qir-prof-a", "qir-prof-b", "qir-prof-x", "qir-prof-y"]);
    assert_eq!(p_gap(&r, &s), Some(0));
}

#[test]
fn t239_boc2_t14_empty_required_is_malformed() {
    assert_eq!(p_gap(&[], &ids(&["qir-prof-a"])), None);
    assert_eq!(p_gap(&[], &[]), None);
}

#[test]
fn t239_sets_deduplicate_and_no_support_counts_full_gap() {
    let r = ids(&["qir-prof-a", "qir-prof-a", "qir-prof-b"]);
    assert_eq!(p_gap(&r, &ids(&["qir-prof-a", "qir-prof-a"])), Some(1));
    assert_eq!(p_gap(&r, &[]), Some(2));
}
