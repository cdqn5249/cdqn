//! T233: Gate-4 PROMOTE witness is AST-accurate. The raw-text
//! `source.contains("PROMOTE")` test is replaced by the parsed `promote`
//! contract item (counted from contract items, as Gate 3 counts `nonzero`):
//! a root/sqrt call without the item rejects `E_UNPROMOTED_ROOT`, and a
//! textual `PROMOTE` inside a string literal authorizes nothing.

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

fn probe(tag: &str) -> String {
    format!(
        "Q(pattern) probe(k : u64) -> u64 {tag} {{\n  -> k\n}}\nsqrt(Q(4)) -> r : u64;\nprobe(Q(4)) -> out : u64;\n"
    )
}

#[test]
fn t233_root_without_promote_item_rejects() {
    let src = format!("{}{}", ground(), probe("![may_emit(receipt)]"));
    assert!(has(&src, "E_UNPROMOTED_ROOT"), "G4 must fire without a promote item: {:?}", codes(&src));
}

#[test]
fn t233_textual_promote_token_does_not_authorize() {
    // A bare uppercase PROMOTE binder is the textual token the old
    // `source.contains("PROMOTE")` witness accepted; it is not a contract
    // item and must authorize nothing under the AST witness.
    let src = format!("{}Q(1) -> PROMOTE : u64;\n{}", ground(), probe("![may_emit(receipt)]"));
    assert!(
        has(&src, "E_UNPROMOTED_ROOT"),
        "a textual PROMOTE token must not satisfy G4: {:?}",
        codes(&src)
    );
}

#[test]
fn t233_promote_contract_item_authorizes() {
    let src = format!("{}{}", ground(), probe("![may_emit(receipt), promote]"));
    assert!(
        !has(&src, "E_UNPROMOTED_ROOT"),
        "the parsed promote contract item must satisfy G4: {:?}",
        codes(&src)
    );
}
