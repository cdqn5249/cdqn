//! T55: `Q(fold)` body `Bind` lowering, array-typed pattern parameters, and
//! Tier-1 `I_Sec` relative import paths.

use qnlangc::{gates, lower, modules, parser, sha256};
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const HEAD: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) TT : u64;\nQ(anchor) zz : Q(0) : TT;\n";

const ARRAY: &str = "Q(arr_new)<u8, cap(4)> -> a : Q(array)<u8, cap(4)>;\nQ(store)(a, Q(65)) -> a0 : Q(array)<u8, cap(4)>;\nQ(store)(a0, Q(66)) -> a1 : Q(array)<u8, cap(4)>;\nQ(store)(a1, Q(67)) -> a2 : Q(array)<u8, cap(4)>;\n";

const SCALAR_BODY: &str = "Q(fold) a2 over [Q(0)..<Q(3)] init(Q(0)) as (acc, i) {\n  Q(arr_get)(a2, i) -> v : u8;\n  acc + v -> summed : u64;\n  -> summed\n} -> total : u64;\nQ(drop)(a2);\nemit receipt;\n";

const AFFINE_BODY: &str = "Q(fold) a2 over [Q(0)..<Q(3)] init(Q(arr_new)<u64, cap(3)>) as (acc, i) {\n  Q(arr_get)(a2, i) -> v : u8;\n  Q(arr_set)(acc, i, v) -> next : Q(array)<u64, cap(3)>;\n  Q(drop)(next);\n  -> next\n} -> toks : Q(array)<u64, cap(3)>;\nQ(arr_get)(toks, Q(2)) -> last : u64;\nQ(drop)(a2);\nQ(drop)(toks);\nemit receipt;\n";

const PARAM_FOLD: &str = "Q(pattern) sum3(arr : Q(array)<u8, cap(4)>) -> u64 ![may_emit(receipt)] {\n  Q(fold) arr over [Q(0)..<Q(3)] init(Q(0)) as (acc, i) {\n    Q(arr_get)(arr, i) -> v : u8;\n    acc + v -> s : u64;\n    -> s\n  } -> total : u64;\n  -> total\n}\n";

const PURE_LIB: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(pattern) one() -> u64 ![may_emit(receipt)] {\n  Q(1) -> v : u64;\n  -> v\n}\n";

fn qnir_cmd() -> PathBuf {
    let rel = repo_path("src/qnir/target/release/qnir.exe");
    if rel.exists() { return rel; }
    let dbg = repo_path("src/qnir/target/debug/qnir.exe");
    if dbg.exists() { return dbg; }
    repo_path("src/qnir/target/release/qnir")
}

fn repo_path(rel: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../..").join(rel)
}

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

fn temp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("qnlangc-t55-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn check_success_pair(label: &str, src: &str, expect_b_hat: u64, expect_p1: &str) {
    let p = parser::parse_source(src).unwrap();
    assert!(gates::check(&p, src).is_empty(), "{label} gates");
    let r = lower::lower_with_target(&p, src, "qir-enc-4");
    assert!(r.ok, "{label} lowering: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    assert_eq!(r.b_hat, Some(expect_b_hat), "{label} B_hat");

    let path = std::env::temp_dir().join(format!("qnlangc-t55-{label}-{}.cbor", std::process::id()));
    std::fs::write(&path, r.cbor.as_ref().unwrap()).unwrap();
    let qnir = qnir_cmd();
    let rust_out = if qnir.exists() {
        let o = Command::new(&qnir).arg("--eval-cbor").arg(&path).arg("--budget").arg("8192").output().expect("run qnir");
        let out = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(out.contains("outcome: SUCCESS"), "{label} rust: {out}");
        assert!(out.contains(&format!("final P1 = {expect_p1}")), "{label} rust: {out}");
        Some(out)
    } else {
        eprintln!("SKIP rust parity: {} not built", qnir.display());
        None
    };
    let script = repo_path("src/qnir-py/qnir_ref.py");
    if let (Some(rust), Some(mut cmd), true) = (rust_out.as_ref(), python_cmd(), script.exists()) {
        let o = cmd.arg(&script).arg("--eval-cbor").arg(&path).arg("--budget").arg("8192").output().expect("run qnir_ref.py");
        let py = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(py.contains("outcome: SUCCESS"), "{label} python: {py}");
        assert_eq!(key_lines(rust), key_lines(&py), "{label} Rust/Python parity");
    } else if rust_out.is_some() {
        eprintln!("SKIP python parity: interpreter or qnir_ref.py unavailable");
    }
    let _ = std::fs::remove_file(&path);
}

#[test]
fn fold_scalar_body_binds_execute() {
    let src = format!("{}{}{}", HEAD, ARRAY, SCALAR_BODY);
    check_success_pair(
        "scalar_binds",
        &src,
        170,
        "08036c4bf161a9c5c831ca058f357192ec3b1651e371b027963f6af164e4f612",
    );
}

#[test]
fn fold_affine_array_accumulator_body_binds_execute() {
    let src = format!("{}{}{}", HEAD, ARRAY, AFFINE_BODY);
    check_success_pair(
        "affine_binds",
        &src,
        200,
        "e71cd9c0799a7987e95e6db93ab15c63509b6522bd9a39da2c1eb464f8e7a0dc",
    );
}

#[test]
fn unsupported_fold_body_statement_is_rejected() {
    let body = "Q(fold) a2 over [Q(0)..<Q(3)] init(Q(0)) as (acc, i) {\n  emit receipt;\n  -> acc\n} -> total : u64;\nQ(drop)(a2);\nemit receipt;\n";
    let src = format!("{}{}{}", HEAD, ARRAY, body);
    let p = parser::parse_source(&src).unwrap();
    let r = qnlangc::lower::lower_with_target(&p, &src, "qir-enc-4");
    assert!(!r.ok);
    assert!(r.diagnostics.iter().any(|d| d.code == "E_LOWERING_AMBIGUOUS"));
}

// T150: the scalar-element array parameter is now admitted by affine move
// (§8.2.1 rtag = 2, implemented T149); the caller's post-move drop of the
// same container is a double-consume, and without it gates are clean.
#[test]
fn array_typed_pattern_parameter_moves_by_value() {
    let src = format!("{}{}{}sum3(a2) -> out : u64;\nQ(drop)(a2);\nemit receipt;\n", HEAD, PARAM_FOLD, ARRAY);
    let p = parser::parse_source(&src).unwrap();
    let ds = gates::check(&p, &src);
    assert!(
        !ds.iter().any(|d| d.code == "E_UNSUPPORTED_CALL_CONTAINER"),
        "scalar-element array parameter must be admitted: {:?}",
        ds.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
    assert!(
        ds.iter().any(|d| d.code == "E_AFFINE_DOUBLE_CONSUME"),
        "post-move drop must be a double-consume: {:?}",
        ds.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
    let src2 = format!("{}{}{}sum3(a2) -> out : u64;\nemit receipt;\n", HEAD, PARAM_FOLD, ARRAY);
    let p2 = parser::parse_source(&src2).unwrap();
    let ds2 = gates::check(&p2, &src2);
    // The callee only borrows `arr` in its fold, so the owned parameter is
    // never consumed inside the callee: exactly the missing-drop verdict
    // (the caller's side needs no drop — the move already consumed a2).
    assert!(
        ds2.iter().all(|d| d.code == "E_AFFINE_MISSING_DROP"),
        "callee-owned parameter must be consumed: {:?}",
        ds2.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
}

#[test]
fn relative_subpath_imports_are_admitted_and_unsafe_paths_rejected() {
    let dir = temp_dir("paths");
    let sub = dir.join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    let lib = sub.join("lib.qnl");
    std::fs::write(&lib, PURE_LIB).unwrap();
    let digest = sha256::hex(&sha256::sha256(&std::fs::read(&lib).unwrap()));
    std::fs::write(dir.join("escape.qnl"), PURE_LIB).unwrap();

    let good = format!(
        "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(use) lib : \"sub/lib.qnl\" @ sha-256:{digest};\n"
    );
    let root = dir.join("main.qnl");
    std::fs::write(&root, &good).unwrap();
    let prog = modules::load_program(&root).unwrap();
    assert!(gates::check(&prog, &good).is_empty());

    for bad in ["../escape.qnl", "/abs.qnl", "sub//lib.qnl", "sub\\lib.qnl", "C:/lib.qnl"] {
        let src = format!(
            "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(use) lib : \"{bad}\" @ sha-256:{digest};\n"
        );
        let p = parser::parse_source(&src).unwrap();
        assert!(
            gates::check(&p, &src).iter().any(|d| d.code == "E_UNSAFE_IMPORT_PATH"),
            "must reject {bad}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
