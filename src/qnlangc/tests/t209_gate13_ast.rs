//! T209: Gate-8/11/13 authorization and genesis checks are AST-accurate.
//! A textual `may_emit(` or `Q(0)` inside a string literal (e.g. a
//! `Q(use)` path) no longer satisfies G8/G13 or triggers G11; expression
//! `may_emit(...)` authorizes terminal exits under a permitting profile
//! and is rejected under a `may_emit = false` profile; plain-form
//! `halt_with(x)` cannot evade G13 (effective callee name).

use qnlangc::{gates, parser};

fn codes(src: &str) -> Vec<String> {
    let p = parser::parse_source(src).expect("parse");
    gates::check(&p, src).iter().map(|d| d.code.clone()).collect()
}

fn has(src: &str, code: &str) -> bool {
    codes(src).iter().any(|c| c == code)
}

fn ground(dcc: &str, domain: &str) -> String {
    format!(
        "Q(dcc) {dcc};\nQ(kappa) dyadic;\nQ(domain) {domain};\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n"
    )
}

#[test]
fn t209_string_may_emit_does_not_authorize() {
    let hex = "0".repeat(64);
    let src = format!(
        "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qs;\nQ(mode) L0;\nQ(use) lib : \"may_emit(x.qnl\" @ sha-256:{hex};\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\nQ(halt_with)(receipt);\n"
    );
    assert!(has(&src, "E_GROUNDING_VIOLATION"), "G8 must not be satisfied by a string: {:?}", codes(&src));
    assert!(
        has(&src, "E_UNDECLARED_TERMINAL_STATUS"),
        "G13 must not be satisfied by a string: {:?}",
        codes(&src)
    );
}

#[test]
fn t209_expression_may_emit_authorizes() {
    let src = format!(
        "{}may_emit(Q(1), receipt) -> ok : bool;\nQ(halt_with)(receipt);\nemit receipt;\n",
        ground("d", "Qs")
    );
    assert!(codes(&src).is_empty(), "expression may_emit must authorize cleanly: {:?}", codes(&src));
}

#[test]
fn t209_expression_may_emit_rejected_under_pure() {
    let src = format!(
        "{}may_emit(Q(1), receipt) -> ok : bool;\n",
        ground("dcc_pure_1", "Qm")
    );
    assert!(
        has(&src, "E_UNDECLARED_TERMINAL_STATUS"),
        "expression may_emit under may_emit=false must reject: {:?}",
        codes(&src)
    );
}

#[test]
fn t209_plain_halt_with_rejected_without_authorization() {
    let permitting = format!("{}halt_with(receipt);\n", ground("d", "Qm"));
    assert!(
        has(&permitting, "E_UNDECLARED_TERMINAL_STATUS"),
        "plain halt_with without may_emit must reject at G13: {:?}",
        codes(&permitting)
    );
    let pure = format!("{}halt_with(receipt);\n", ground("dcc_pure_1", "Qm"));
    assert!(
        has(&pure, "E_UNDECLARED_TERMINAL_STATUS"),
        "plain halt_with under pure must reject: {:?}",
        codes(&pure)
    );
}

#[test]
fn t209_genesis_ast_scan() {
    let no_anchor = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(metric) m : eta(1,1,1);\n";
    let real = format!("{no_anchor}Q(0) -> x : T;\n");
    assert!(
        has(&real, "E_LOCAL_GENESIS_HARDCODE"),
        "real Q(0) without anchor must trigger G11: {:?}",
        codes(&real)
    );
    let hex = "0".repeat(64);
    let textual = format!(
        "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(use) lib : \"Q(0).qnl\" @ sha-256:{hex};\nQ(type) T : u64;\nQ(metric) m : eta(1,1,1);\nQ(1) -> x : T;\n"
    );
    assert!(
        !has(&textual, "E_LOCAL_GENESIS_HARDCODE"),
        "textual Q(0) in a path string must not trigger G11: {:?}",
        codes(&textual)
    );
}
