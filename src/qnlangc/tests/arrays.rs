//! T50: standalone `Q(arr_len)` / `Q(arr_get)` / `Q(arr_set)` lowering.
//!
//! §7.1 rows: `ARR_LEN=18` (4 U), `ARR_GET=19` (8 U), `ARR_SET=20` (10 U).
//! `Q(arr_len)`/`Q(arr_get)` are immutable borrows; `Q(arr_set)` consumes its
//! source array and returns a fresh version.

use qnlangc::{gates, lower, parser};
use std::path::PathBuf;
use std::process::Command;

const GROUND: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";

/// Two `Q(store)` appends (len 2), a borrow read, an overwrite, an append at
/// `idx == len < cap`, and a final borrow before the terminal drop.
const ARRAY_FULL: &str = "Q(arr_new)<u8, cap(4)> -> a : Q(array)<u8, cap(4)>;\nQ(store)(a, Q(7)) -> a1 : Q(array)<u8, cap(4)>;\nQ(store)(a1, Q(8)) -> a2 : Q(array)<u8, cap(4)>;\nQ(arr_len)(a2) -> n : u64;\nQ(arr_get)(a2, Q(0)) -> v : u8;\nQ(arr_set)(a2, Q(1), Q(9)) -> a3 : Q(array)<u8, cap(4)>;\nQ(arr_set)(a3, Q(2), Q(10)) -> a4 : Q(array)<u8, cap(4)>;\nQ(arr_len)(a4) -> n2 : u64;\nQ(drop)(a4);\nemit receipt;\n";

const ARRAY_OOB: &str = "Q(arr_new)<u8, cap(4)> -> a : Q(array)<u8, cap(4)>;\nQ(store)(a, Q(7)) -> a1 : Q(array)<u8, cap(4)>;\nQ(5) -> i : u64;\nQ(arr_get)(a1, i) -> v : u8;\nQ(drop)(a1);\nemit receipt;\n";

fn src(body: &str) -> String {
    format!("{}{}", GROUND, body)
}

fn check_clean(body: &str) -> qnlangc::ast::Program {
    let s = src(body);
    let p = parser::parse_source(&s).unwrap();
    let ds = gates::check(&p, &s);
    assert!(
        ds.is_empty(),
        "unexpected diagnostics: {:?}",
        ds.iter().map(|d| (&d.code, d.channel_a())).collect::<Vec<_>>()
    );
    p
}

fn codes(body: &str) -> Vec<String> {
    let s = src(body);
    let p = match parser::parse_source(&s) {
        Ok(p) => p,
        Err(e) => return vec![e.code],
    };
    gates::check(&p, &s).into_iter().map(|d| d.code).collect()
}

fn repo_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn tmp_file(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "qnlangc-arrays-{}-{}.cbor",
        std::process::id(),
        tag
    ))
}

/// Key execution lines only; the envelope path is deliberately excluded.
fn key_lines(out: &str) -> Vec<String> {
    out.lines()
        .filter(|l| {
            l.starts_with("B_hat")
                || l.starts_with("outcome:")
                || l.starts_with("Work(E)")
                || l.starts_with("n = ")
                || l.starts_with("final P1")
        })
        .map(|l| l.trim().to_string())
        .collect()
}

fn python_cmd() -> Option<Command> {
    for exe in ["python", "python3"] {
        let mut c = Command::new(exe);
        c.arg("--version");
        if c.output().map(|o| o.status.success()).unwrap_or(false) {
            return Some(Command::new(exe));
        }
    }
    None
}

#[test]
fn arr_len_get_set_lower_under_both_targets() {
    let s = src(ARRAY_FULL);
    let p = parser::parse_source(&s).unwrap();
    assert!(gates::check(&p, &s).is_empty());

    let enc4 = lower::lower_with_target(&p, &s, "qir-enc-4");
    assert!(enc4.ok, "enc-4: {:?}", enc4.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    assert_eq!(enc4.b_hat, Some(128));
    assert_eq!(enc4.words, 145);
    assert_eq!(enc4.opcodes, 20);

    let enc5 = lower::lower_with_target(&p, &s, "qir-enc-5");
    assert!(enc5.ok, "enc-5: {:?}", enc5.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    assert_eq!(enc5.b_hat, enc4.b_hat);
    assert_eq!(enc5.words, enc4.words);
    assert_eq!(enc5.opcodes, enc4.opcodes);
}

#[test]
fn arr_len_is_a_four_unit_instruction() {
    let body = "Q(arr_new)<u8, cap(4)> -> a : Q(array)<u8, cap(4)>;\nQ(arr_len)(a) -> n : u64;\nQ(drop)(a);\nemit receipt;\n";
    let s = src(body);
    let p = parser::parse_source(&s).unwrap();
    assert!(gates::check(&p, &s).is_empty());
    let r = lower::lower_with_target(&p, &s, "qir-enc-4");
    assert!(r.ok);
    // ARR_NEW 4 + ARR_LEN 4 + CONST(0) 4 + EMIT 4 + HALT 4, etc.
    assert_eq!(r.b_hat, Some(40));
    assert_eq!(r.opcodes, 5);
    assert_eq!(r.words, 31);
}

#[test]
fn immutable_borrows_do_not_consume() {
    // arr_len and arr_get both read `a`; the single terminal drop still sees
    // the same binding as unconsumed.
    let body = "Q(arr_new)<u8, cap(4)> -> a : Q(array)<u8, cap(4)>;\nQ(store)(a, Q(3)) -> a1 : Q(array)<u8, cap(4)>;\nQ(arr_len)(a1) -> n : u64;\nQ(arr_get)(a1, Q(0)) -> v : u8;\nQ(arr_len)(a1) -> n2 : u64;\nQ(drop)(a1);\nemit receipt;\n";
    let _ = check_clean(body);
}

#[test]
fn arr_set_consumes_and_use_after_consume_is_rejected() {
    let body = "Q(arr_new)<u8, cap(4)> -> a : Q(array)<u8, cap(4)>;\nQ(arr_set)(a, Q(0), Q(1)) -> a1 : Q(array)<u8, cap(4)>;\nQ(arr_get)(a, Q(0)) -> v : u8;\nQ(drop)(a1);\nemit receipt;\n";
    assert_eq!(codes(body), vec!["E_AFFINE_USE_AFTER_CONSUME".to_string()]);

    let body2 = "Q(arr_new)<u8, cap(4)> -> a : Q(array)<u8, cap(4)>;\nQ(arr_set)(a, Q(0), Q(1)) -> a1 : Q(array)<u8, cap(4)>;\nQ(arr_set)(a, Q(1), Q(2)) -> a2 : Q(array)<u8, cap(4)>;\nQ(drop)(a1);\nQ(drop)(a2);\nemit receipt;\n";
    assert_eq!(codes(body2), vec!["E_AFFINE_DOUBLE_CONSUME".to_string()]);
}

#[test]
fn static_index_and_value_violations_are_rejected() {
    // Static idx == cap(N).
    let oob = "Q(arr_new)<u8, cap(4)> -> a : Q(array)<u8, cap(4)>;\nQ(arr_get)(a, Q(4)) -> v : u8;\nQ(drop)(a);\nemit receipt;\n";
    assert_eq!(codes(oob), vec!["E_BOUND_OVERFLOW".to_string()]);

    // Static negative idx (the source form is `-Q(1)`).
    let neg = "Q(arr_new)<u8, cap(4)> -> a : Q(array)<u8, cap(4)>;\nQ(arr_get)(a, -Q(1)) -> v : u8;\nQ(drop)(a);\nemit receipt;\n";
    assert_eq!(codes(neg), vec!["E_BOUND_OVERFLOW".to_string()]);

    // Static value above elem_bnd(u8) == 255.
    let big = "Q(arr_new)<u8, cap(4)> -> a : Q(array)<u8, cap(4)>;\nQ(arr_set)(a, Q(0), Q(300)) -> a1 : Q(array)<u8, cap(4)>;\nQ(drop)(a1);\nemit receipt;\n";
    assert_eq!(codes(big), vec!["E_BOUND_OVERFLOW".to_string()]);

    // Static negative value (elem_bnd is unsigned).
    let negval = "Q(arr_new)<u8, cap(4)> -> a : Q(array)<u8, cap(4)>;\nQ(arr_set)(a, Q(0), -Q(1)) -> a1 : Q(array)<u8, cap(4)>;\nQ(drop)(a1);\nemit receipt;\n";
    assert_eq!(codes(negval), vec!["E_BOUND_OVERFLOW".to_string()]);

    // Non-array receiver.
    let scalar = "Q(5) -> x : u64;\nQ(arr_len)(x) -> n : u64;\nemit receipt;\n";
    assert_eq!(codes(scalar), vec!["E_BOUND_OVERFLOW".to_string()]);

    // Non-array container receiver.
    let table = "Q(tbl_new)<u64, u64, cap(4)> -> t : Q(table)<u64,u64,cap(4)>;\nQ(arr_len)(t) -> n : u64;\nQ(drop)(t);\nemit receipt;\n";
    assert_eq!(codes(table), vec!["E_BOUND_OVERFLOW".to_string()]);
}

#[test]
fn non_u64_index_is_rejected() {
    let body = "Q(arr_new)<u8, cap(4)> -> a : Q(array)<u8, cap(4)>;\nQ(0) -> i : u8;\nQ(arr_get)(a, i) -> v : u8;\nQ(drop)(a);\nemit receipt;\n";
    assert_eq!(codes(body), vec!["E_BOUND_OVERFLOW".to_string()]);
}

#[test]
fn success_program_matches_rust_and_python_eval_cbor() {
    let s = src(ARRAY_FULL);
    let p = parser::parse_source(&s).unwrap();
    let r = lower::lower_with_target(&p, &s, "qir-enc-4");
    assert!(r.ok);
    let cbor = r.cbor.as_ref().unwrap();
    let path = tmp_file("full");
    std::fs::write(&path, cbor).unwrap();

    let qnir = repo_path("src/qnir/target/debug/qnir.exe");
    let rust_out = if qnir.exists() {
        let o = Command::new(&qnir)
            .arg("--eval-cbor")
            .arg(&path)
            .output()
            .expect("run qnir");
        let out = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(out.contains("outcome: SUCCESS"), "rust: {out}");
        assert!(out.contains("B_hat = 128"), "rust: {out}");
        Some(out)
    } else {
        eprintln!("SKIP rust parity: {} not built", qnir.display());
        None
    };

    let script = repo_path("src/qnir-py/qnir_ref.py");
    if let (Some(rust), Some(mut cmd), true) = (rust_out.as_ref(), python_cmd(), script.exists()) {
        let o = cmd
            .arg(&script)
            .arg("--eval-cbor")
            .arg(&path)
            .output()
            .expect("run qnir_ref.py");
        let py = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(py.contains("outcome: SUCCESS"), "python: {py}");
        assert_eq!(key_lines(rust), key_lines(&py), "Rust/Python parity");
    } else if rust_out.is_some() {
        eprintln!("SKIP python parity: interpreter or qnir_ref.py unavailable");
    }

    let _ = std::fs::remove_file(&path);
}

#[test]
fn dynamic_oob_is_expression_too_complex_in_rust_and_python() {
    let s = src(ARRAY_OOB);
    let p = parser::parse_source(&s).unwrap();
    assert!(gates::check(&p, &s).is_empty(), "dynamic OOB must be admitted");
    let r = lower::lower_with_target(&p, &s, "qir-enc-4");
    assert!(r.ok);
    assert_eq!(r.b_hat, Some(66));
    assert_eq!(r.opcodes, 9);
    let path = tmp_file("oob");
    std::fs::write(&path, r.cbor.as_ref().unwrap()).unwrap();

    let qnir = repo_path("src/qnir/target/debug/qnir.exe");
    let rust_out = if qnir.exists() {
        let o = Command::new(&qnir)
            .arg("--eval-cbor")
            .arg(&path)
            .output()
            .expect("run qnir");
        let out = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(
            out.contains("outcome: EXPRESSION_TOO_COMPLEX"),
            "rust: {out}"
        );
        Some(out)
    } else {
        eprintln!("SKIP rust parity: {} not built", qnir.display());
        None
    };

    let script = repo_path("src/qnir-py/qnir_ref.py");
    if let (Some(rust), Some(mut cmd), true) = (rust_out.as_ref(), python_cmd(), script.exists()) {
        let o = cmd
            .arg(&script)
            .arg("--eval-cbor")
            .arg(&path)
            .output()
            .expect("run qnir_ref.py");
        let py = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(
            py.contains("outcome: EXPRESSION_TOO_COMPLEX"),
            "python: {py}"
        );
        assert_eq!(key_lines(rust), key_lines(&py), "Rust/Python parity");
    } else if rust_out.is_some() {
        eprintln!("SKIP python parity: interpreter or qnir_ref.py unavailable");
    }

    let _ = std::fs::remove_file(&path);
}
