//! T220: QnLang spec-wave pins (qnlang draft.33) — local
//! container-in-tuple construction rejects at gates (Q1c), branch
//! tail-yield consumption rules as implemented (Q1a), halt_with arm
//! participation in join unanimity (Q1b), and the single-binary-op
//! grammar with head-dispatch precedence (Q2).

use qnlangc::{gates, parser};

const GROUND: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
const ARR_SETUP: &str = "Q(arr_new)<u64, cap(4)> -> arr : Q(array)<u64, cap(4)>;\nQ(store)(arr, Q(10)) -> arr1 : Q(array)<u64, cap(4)>;\n";

fn gate_codes(src: &str) -> Vec<String> {
    let p = parser::parse_source(src).expect("parse");
    gates::check(&p, src).iter().map(|d| d.code.clone()).collect()
}
fn has(codes: &[String], code: &str) -> bool {
    codes.iter().any(|c| c == code)
}

#[test]
fn cons_with_container_operand_rejected() {
    let src = format!(
        "{}Q(arr_new)<u64, cap(4)> -> arr : Q(array)<u64, cap(4)>;\n\
         Q(2:cons)(arr, Q(1)) -> t : Q(tuple)<Q(array)<u64, cap(4)>, u64>;\n\
         Q(drop)(arr);\nemit receipt;\n",
        GROUND
    );
    let codes = gate_codes(&src);
    assert!(has(&codes, "E_UNSUPPORTED_TUPLE_CONTAINER"), "codes: {codes:?}");
}

#[test]
fn tuple_literal_with_container_element_rejected() {
    let src = format!(
        "{}Q(arr_new)<u64, cap(4)> -> arr : Q(array)<u64, cap(4)>;\n\
         (arr, Q(1)) -> t : Q(tuple)<Q(array)<u64, cap(4)>, u64>;\n\
         Q(drop)(arr);\nemit receipt;\n",
        GROUND
    );
    let codes = gate_codes(&src);
    assert!(has(&codes, "E_UNSUPPORTED_TUPLE_CONTAINER"), "codes: {codes:?}");
}

#[test]
fn cons_with_container_producing_operand_rejected() {
    let src = format!(
        "{}Q(arr_new)<u64, cap(4)> -> arr : Q(array)<u64, cap(4)>;\n\
         Q(2:cons)(Q(arr_set)(arr, Q(0), Q(1)), Q(1)) -> t : Q(tuple)<Q(array)<u64, cap(4)>, u64>;\n\
         emit receipt;\n",
        GROUND
    );
    let codes = gate_codes(&src);
    assert!(has(&codes, "E_UNSUPPORTED_TUPLE_CONTAINER"), "codes: {codes:?}");
}

#[test]
fn cons_with_scalar_operands_admitted() {
    let src = format!(
        "{}Q(2:cons)(Q(1), Q(2)) -> t : Q(tuple)<u64, u64>;\nt.0 -> v : u64;\nv + Q(0) -> out : u64;\nemit receipt;\n",
        GROUND
    );
    let codes = gate_codes(&src);
    assert!(!has(&codes, "E_UNSUPPORTED_TUPLE_CONTAINER"), "codes: {codes:?}");
    assert!(codes.is_empty(), "codes: {codes:?}");
}

#[test]
fn branch_tail_yield_of_arm_local_version_needs_consumption() {
    // Binding a fresh version inside an arm and yielding it as the arm
    // tail does not by itself consume the arm-local name (Q1a).
    let src = format!(
        "{}{}Q(1) -> c : u64;\n\
         Q(2:if)(c) {{ T -> {{ Q(store)(arr1, Q(30)) -> a1 : Q(array)<u64, cap(4)>; -> a1 }}; \
         F -> {{ Q(store)(arr1, Q(40)) -> a2 : Q(array)<u64, cap(4)>; -> a2 }}; }} -> out : Q(array)<u64, cap(4)>;\n\
         Q(arr_get)(out, Q(0)) -> v : u64;\nQ(drop)(out);\nemit receipt;\n",
        GROUND, ARR_SETUP
    );
    let codes = gate_codes(&src);
    assert!(has(&codes, "E_AFFINE_MISSING_DROP"), "codes: {codes:?}");
}

#[test]
fn halt_with_arm_participates_in_join_unanimity() {
    // A Q(halt_with) arm is not excluded from branch unanimity like a
    // Q(break) arm (Q1b): the outer container must be consumed on the
    // halting path as on every other arm.
    let mk = |drop_in_t: bool| {
        let t_drop = if drop_in_t { "Q(drop)(arr); " } else { "" };
        format!(
            "{}Q(pattern) w(c : u64) -> u64 ![may_emit(receipt)] {{\n\
             Q(arr_new)<u64, cap(4)> -> arr : Q(array)<u64, cap(4)>;\n\
             Q(2:if)(c) {{ T -> {{ {t_drop}Q(halt_with)(receipt); }}; \
             F -> {{ Q(drop)(arr); -> Q(0) }}; }} -> out : u64;\n  -> out\n}}\n\
             w(Q(1)) -> r : u64;\nemit receipt;\n",
            GROUND
        )
    };
    let codes = gate_codes(&mk(false));
    assert!(has(&codes, "E_AFFINE_MISSING_DROP"), "codes: {codes:?}");
    let codes = gate_codes(&mk(true));
    assert!(!has(&codes, "E_AFFINE_MISSING_DROP"), "codes: {codes:?}");
}

#[test]
fn binary_expression_admits_single_operator_only() {
    let ok = format!("{}Q(1) -> a : u64;\nQ(2) -> b : u64;\nQ(3) -> c : u64;\n(a + b) * c -> out : u64;\nemit receipt;\n", GROUND);
    assert!(parser::parse_source(&ok).is_ok(), "parenthesized nested binary parses");
    let flat = format!("{}Q(1) -> a : u64;\nQ(2) -> b : u64;\nQ(3) -> c : u64;\na + b * c -> out : u64;\nemit receipt;\n", GROUND);
    assert!(parser::parse_source(&flat).is_err(), "unparenthesized second operator rejects at parse");
    let chain = format!("{}Q(1) -> a : u64;\nQ(2) -> b : u64;\nQ(3) -> c : u64;\na + b + c -> out : u64;\nemit receipt;\n", GROUND);
    assert!(parser::parse_source(&chain).is_err(), "chained same-level operators reject at parse");
}
