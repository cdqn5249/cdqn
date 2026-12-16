//! T236: every diagnostic carries agent-guidance fields. Channel A/B are
//! the feedback an agent (or the Q(rsi) generative loop) acts on, so every
//! emitted diagnostic must state a non-empty expected, actual, and remedy,
//! and import-site diagnostics must carry the real `Q(use)` header span —
//! never the location-free `0:0` default.

use qnlangc::diag::Diag;
use qnlangc::{gates, modules, parser};
use std::path::PathBuf;

fn assert_guidance(diags: &[Diag], label: &str, require_span: bool) {
    assert!(!diags.is_empty(), "{label}: expected at least one diagnostic");
    for d in diags {
        for (field, value) in [
            ("code", &d.code),
            ("short", &d.short),
            ("expected", &d.expected),
            ("actual", &d.actual),
            ("remedy", &d.remedy),
            ("term_id", &d.term_id),
            ("receipt_ref", &d.receipt_ref),
        ] {
            assert!(!value.trim().is_empty(), "{label}: diag {} has empty {field}", d.code);
        }
        let b = d.channel_b("probe.qnl");
        assert!(b.contains("remedy"), "{label}: channel B lacks remedy text: {b}");
        if require_span {
            assert!(
                d.span.line > 0,
                "{label}: diag {} must carry a real span, got {}:{}",
                d.code, d.span.line, d.span.col
            );
        }
    }
}

fn ground(dcc: &str) -> String {
    format!("Q(dcc) {dcc};\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n")
}

#[test]
fn t236_parser_errors_are_guided() {
    for src in ["Q(dcc) ;\n", "Q(bogus) x;\n", "Q(pattern) f( -> ;\n"] {
        let err = parser::parse_source(src).expect_err("must not parse");
        assert_guidance(std::slice::from_ref(&err), "parser", false);
    }
}

#[test]
fn t236_gate_diagnostics_are_guided() {
    let g5 = format!(
        "{}Q(pattern) probe(a : Q(array)<u64, cap(2)>) -> u64 ![may_emit(receipt)] {{\n  a.0 -> r : u64;\n  -> r\n}}\n",
        ground("d")
    );
    let p = parser::parse_source(&g5).expect("parse");
    assert_guidance(&gates::check(&p, &g5), "gates-g5", false);

    let g4 = format!(
        "{}sqrt(Q(4)) -> r : u64;\n",
        ground("d")
    );
    let p = parser::parse_source(&g4).expect("parse");
    assert_guidance(&gates::check(&p, &g4), "gates-g4", false);

    let g13 = format!("{}Q(halt_with)(receipt);\n", ground("d"));
    let p = parser::parse_source(&g13).expect("parse");
    assert_guidance(&gates::check(&p, &g13), "gates-g13", false);
}

fn root_with_use(dcc: &str, use_line: &str) -> String {
    // Q(use) is a header_decl: it must precede the top decls (Q(type) etc.).
    format!("Q(dcc) {dcc};\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\n{use_line}Q(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n")
}

fn write_file(dir: &std::path::Path, name: &str, content: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, content).unwrap();
    path
}

fn sha(data: &str) -> String {
    qnlangc::sha256::hex(&qnlangc::sha256::sha256(data.as_bytes()))
}

fn tempdir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("qnlangc-t236-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn t236_module_import_errors_carry_header_span() {
    // (a) missing imported file: cannot-read diag at the Q(use) header span.
    let dir = tempdir("missing");
    let root = write_file(&dir, "root.qnl", &root_with_use("d", &format!(
        "Q(use) lib : \"nope.qnl\" @ sha-256:{};\n", "0".repeat(64)
    )));
    let err = modules::load_program(&root).expect_err("missing import must fail");
    assert_eq!(err.code, "E_DIGEST_MISMATCH");
    assert_guidance(std::slice::from_ref(&err), "modules-missing", true);

    // (b) digest mismatch at the Q(use) header span.
    let dir = tempdir("digest");
    write_file(&dir, "lib.qnl", &ground("d"));
    let root = write_file(&dir, "root.qnl", &root_with_use("d", &format!(
        "Q(use) lib : \"lib.qnl\" @ sha-256:{};\n", "0".repeat(64)
    )));
    let err = modules::load_program(&root).expect_err("digest mismatch must fail");
    assert_eq!(err.code, "E_DIGEST_MISMATCH");
    assert_guidance(std::slice::from_ref(&err), "modules-digest", true);

    // (c) unsafe import path at the Q(use) header span.
    let dir = tempdir("unsafe");
    let root = write_file(&dir, "root.qnl", &root_with_use("d", &format!(
        "Q(use) lib : \"../x.qnl\" @ sha-256:{};\n", "0".repeat(64)
    )));
    let err = modules::load_program(&root).expect_err("unsafe path must fail");
    assert_eq!(err.code, "E_UNSAFE_IMPORT_PATH");
    assert_guidance(std::slice::from_ref(&err), "modules-unsafe", true);

    // (d) self-import cycle detected at the Q(use) header span.
    let dir = tempdir("cycle");
    let body = root_with_use("d", &format!(
        "Q(use) lib : \"root.qnl\" @ sha-256:{};\n", "0".repeat(64)
    ));
    let root = write_file(&dir, "root.qnl", &body);
    let err = modules::load_program(&root).expect_err("cyclic import must fail");
    assert_eq!(err.code, "E_CYCLIC_IMPORT");
    assert_guidance(std::slice::from_ref(&err), "modules-cycle", true);
}

#[test]
fn t236_unclosed_meet_carries_dcc_header_span() {
    // dcc_loop_1 root importing a pure-1 library: attenuation yields the
    // unregistered (enc=5, emit=true, tight) shape -> E_GROUNDING_VIOLATION
    // at the root's Q(dcc) header span (never 0:0).
    let dir = tempdir("unclosed");
    let lib_src = ground("dcc_pure_1");
    write_file(&dir, "lib.qnl", &lib_src);
    let root = write_file(&dir, "root.qnl", &root_with_use("dcc_loop_1", &format!(
        "Q(use) lib : \"lib.qnl\" @ sha-256:{};\n", sha(&lib_src)
    )));
    let err = modules::load_program(&root).expect_err("unclosed meet must fail closed");
    assert_eq!(err.code, "E_GROUNDING_VIOLATION");
    assert_guidance(std::slice::from_ref(&err), "modules-unclosed", true);
    assert_eq!(err.span.line, 1, "span must be the Q(dcc) header line");
}
