//! T234: Gate-5 `proof` substring exemption removed. The parser's closed
//! contract-item set contains no `proof` item, so the exemption (any
//! contract string containing "proof") could fire only incidentally, e.g.
//! `Qs(proof, x)`. Container indexed access now rejects `E_UNPROVED_INDEX`
//! unconditionally (fail-closed) until a sanctioned AST proof item exists.

use qnlangc::{gates, parser};

fn codes(src: &str) -> Vec<String> {
    let p = parser::parse_source(src).expect("parse");
    gates::check(&p, src).iter().map(|d| d.code.clone()).collect()
}

fn has(src: &str, code: &str) -> bool {
    codes(src).iter().any(|c| c == code)
}

fn ground() -> String {
    "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n".to_string()
}

fn container_index(tag: &str) -> String {
    format!(
        "Q(pattern) probe(a : Q(array)<u64, cap(2)>) -> u64 {tag} {{\n  a.0 -> r : u64;\n  -> r\n}}\n"
    )
}

#[test]
fn t234_container_index_without_proof_rejects() {
    let src = format!("{}{}", ground(), container_index("![may_emit(receipt)]"));
    assert!(has(&src, "E_UNPROVED_INDEX"), "G5 must fire for a container index: {:?}", codes(&src));
}

#[test]
fn t234_incidental_proof_substring_no_longer_exempts() {
    let src = format!("{}{}", ground(), container_index("![may_emit(receipt), Qs(proof, x)]"));
    assert!(
        has(&src, "E_UNPROVED_INDEX"),
        "an incidental proof substring in another contract item must not exempt G5: {:?}",
        codes(&src)
    );
}

#[test]
fn t234_scalar_postfix_not_gated() {
    let src = format!(
        "{}Q(pattern) probe(k : u64) -> u64 ![may_emit(receipt)] {{\n  k.0 -> r : u64;\n  -> r\n}}\n",
        ground()
    );
    assert!(
        !has(&src, "E_UNPROVED_INDEX"),
        "scalar postfix access is not a container index: {:?}",
        codes(&src)
    );
}
