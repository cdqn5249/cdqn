//! Stage 0B tests: the closed §7.1 lowering table makes all five §6.4
//! programs emit deterministic qir-enc-4 CBOR; budgets are enforced.

use qnlangc::{gates, lower, parser, sha256};

const MINIMAL: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : Qm[-255..255];\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\nQ(1) -> x : T;\nQ(2) -> y : T;\nx + y -> w : T;\n";

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{}.qnl", env!("CARGO_MANIFEST_DIR"), name)).unwrap()
}

#[test]
fn emits_deterministic_cbor_on_declared_subset() {
    let p = parser::parse_source(MINIMAL).unwrap();
    let r = lower::lower(&p, MINIMAL);
    assert!(r.ok, "diagnostics: {:?}", r.diagnostics.iter().map(|d| (&d.code, &d.short, &d.actual, d.span.line, d.span.col)).collect::<Vec<_>>());
    let bytes = r.cbor.as_ref().unwrap();
    assert_eq!(&bytes[0..1], &[0xaa]); // definite-length map, keys 0..=9
    assert_eq!(bytes.len(), r.bytes);
    assert_eq!(r.sha256, sha256::hex16(&sha256::sha256(bytes)));
    let again = lower::lower(&parser::parse_source(MINIMAL).unwrap(), MINIMAL);
    assert_eq!(again.cbor.as_ref().unwrap(), bytes);
    assert_eq!(r.b_hat, Some(40));
}

#[test]
fn all_five_worked_programs_emit_cbor() {
    for name in ["qm", "qphy", "qchem", "qbio", "qs_qlog"] {
        let src = fixture(name);
        let p = parser::parse_source(&src).unwrap();
        assert!(gates::check(&p, &src).is_empty(), "{} gate diagnostics", name);
        let r = lower::lower(&p, &src);
        assert!(r.ok, "{} lowering diagnostics: {:?}", name, r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
        let bytes = r.cbor.as_ref().unwrap();
        assert_eq!(bytes.len(), r.bytes);
        assert_eq!(r.sha256.len(), 16);
        assert!(r.opcodes > 0 && r.blocks == 1);
        if name == "qs_qlog" {
            // T142: callee Q(load) is lazy multi-block, so step/route
            // interiors grew (68 -> 92, 128 -> 176); budgets re-adjudicated
            // to the measured B_hat values (docs/qnlang.md §6.4 sync is T143).
            assert_eq!(r.budgets, vec![("step".to_string(), 92), ("route".to_string(), 176)]);
        }
        println!(
            "{} PASS bytes={} sha256={} words={} opcodes={} blocks={} callees={} b_hat={:?} budgets={:?}",
            name, r.bytes, r.sha256, r.words, r.opcodes, r.blocks, r.callees, r.b_hat, r.budgets
        );
    }
}

#[test]
fn declared_budget_exceedance_is_loud() {
    let src = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qlog;\nQ(mode) L3;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(pattern) tiny(k : T) -> T ![Qlog, budget(10 U)] {\n  Q(store)(Q(0), (k, Q(1))) -> v : T;\n  -> v\n}\n";
    let p = parser::parse_source(src).unwrap();
    let r = lower::lower(&p, src);
    assert!(r.diagnostics.iter().any(|d| d.code == "E_SMAX_OR_BUDGET"));
    assert!(!r.ok && r.cbor.is_none());
    println!("{}", r.diagnostics.iter().find(|d| d.code == "E_SMAX_OR_BUDGET").unwrap().channel_b("budget.qnl"));
}

// T207: the zero-cost identity surface (§7.1 step 2) must lower to the same
// SSA ref with no opcode. `scale_leaf`/`align` are unary identities; the
// four erasure built-ins carry a declared witness argument.
const T207_HEADER: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : Qm[-255..255];\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";

fn t207_lower(body: &str) -> lower::LowerResult {
    let src = format!("{}{}", T207_HEADER, body);
    let p = parser::parse_source(&src).unwrap();
    lower::lower(&p, &src)
}

#[test]
fn t207_identity_builtins_emit_no_opcode() {
    let plain = t207_lower("Q(1) -> x : T;\nx + Q(2) -> w : T;\n");
    assert!(plain.ok, "diagnostics: {:?}", plain.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    for wrapper in ["scale_leaf", "align"] {
        let wrapped = t207_lower(&format!("Q(1) -> x : T;\n{wrapper}(x) -> xa : T;\nxa + Q(2) -> w : T;\n"));
        assert!(wrapped.ok, "{wrapper} diagnostics: {:?}", wrapped.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
        assert_eq!(wrapped.cbor, plain.cbor, "{wrapper} must not change the envelope");
        assert_eq!(wrapped.b_hat, plain.b_hat, "{wrapper} must not change B_hat");
        assert_eq!(wrapped.words, plain.words, "{wrapper} must not emit words");
    }
}

#[test]
fn t207_identity_builtins_require_declared_arity() {
    for call in ["scale_leaf()", "align()", "leash()", "metabolic_cap()", "modal_as()", "may_emit()"] {
        let r = t207_lower(&format!("Q(1) -> x : T;\n{call} -> y : T;\n"));
        assert!(!r.ok, "{call} must fail closed");
        assert!(r.cbor.is_none(), "{call} must emit no artifact");
        assert!(
            r.diagnostics.iter().any(|d| d.code == "E_LOWERING_AMBIGUOUS"),
            "{call} diagnostics: {:?}",
            r.diagnostics.iter().map(|d| (&d.code, &d.actual)).collect::<Vec<_>>()
        );
    }
}

#[test]
fn t207_bypass_call_form_fails_closed() {
    let r = t207_lower("Q(1) -> x : T;\nQ(bypass)(x) -> y : T;\n");
    assert!(!r.ok, "Q(bypass)(x) must fail closed");
    assert!(r.cbor.is_none());
    assert!(
        r.diagnostics.iter().any(|d| d.code == "E_LOWERING_AMBIGUOUS"),
        "diagnostics: {:?}",
        r.diagnostics.iter().map(|d| (&d.code, &d.actual)).collect::<Vec<_>>()
    );
}

#[test]
fn t207_symbolic_qprim_values_fail_closed() {
    for head in ["Q(bypass)", "Q(6:sym)"] {
        let r = t207_lower(&format!("{head} -> y : T;\n"));
        assert!(!r.ok, "{head} must fail closed");
        assert!(r.cbor.is_none(), "{head} must not emit a constant");
        assert!(
            r.diagnostics.iter().any(|d| d.code == "E_LOWERING_AMBIGUOUS"),
            "{head} diagnostics: {:?}",
            r.diagnostics.iter().map(|d| (&d.code, &d.actual)).collect::<Vec<_>>()
        );
    }
    // A numeric anchor value still lowers, so the check is not vacuous.
    let ok = t207_lower("Q(7) -> y : T;\n");
    assert!(ok.ok, "Q(7) diagnostics: {:?}", ok.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
}
