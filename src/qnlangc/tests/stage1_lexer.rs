//! T57: Stage-1 pure `lexer.qnl` library, scalar classification, and the
//! complete array lexer driver with Rust==Python `--eval-cbor` parity.

use qnlangc::{gates, lower, modules};
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn stage1(name: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../qnlangc-stage1").join(name)
}

fn sha256_file(path: &PathBuf) -> String {
    qnlangc::sha256::hex(&qnlangc::sha256::sha256(&std::fs::read(path).unwrap()))
}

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

fn temp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "qnlangc-stage1-lexer-{}-{tag}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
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

const PINNED_TYPES: &str = "be1e5d8919845ffdd5d3ab80576edb6a33df05855a1b8c5218ec7c6253865b0e";
const PINNED_LEXER: &str = "b768079d5be004d8f77269d37b5d51eeee76b43597b037c3fd2ff3a454fe9cc3";

const SCALAR_DRIVER: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(use) lexer : \"lexer.qnl\" @ sha-256:{PIN};\nQ(97) + (Q(32) * Q(256)) -> q0 : u64;\nQ(45) + (Q(62) * Q(256)) -> q1 : u64;\nQ(33) + (Q(91) * Q(256)) -> q2 : u64;\nQ(57) + (Q(59) * Q(256)) -> q3 : u64;\nlexer::lex2(q0) -> k1 : u64;\nlexer::lex2(q1) -> k2 : u64;\nlexer::lex2(q2) -> k3 : u64;\nlexer::lex2(q3) -> k4 : u64;\nk1 + k2 -> s1 : u64;\ns1 + k3 -> s2 : u64;\ns2 + k4 -> total : u64;\nemit receipt;\n";

#[test]
fn lexer_is_a_pure_library_with_exact_digest_pin() {
    let src = std::fs::read_to_string(stage1("lexer.qnl")).unwrap();
    let p = modules::load_program(&stage1("lexer.qnl")).unwrap();
    assert!(gates::check(&p, &src).is_empty(), "library gate diagnostics");
    assert!(!src.contains("emit receipt"), "pure Library: zero top-level emit");
    assert!(src.contains(&format!("sha-256:{PINNED_TYPES}")));
    let digest = sha256_file(&stage1("lexer.qnl"));
    assert_eq!(digest.len(), 64);
    // The fixture's pin must match the library it imports.
    let fixture = std::fs::read_to_string(
        PathBuf::from(ROOT).join("tests/fixtures/stage1_lexer.qnl"),
    )
    .unwrap();
    assert!(fixture.contains(&format!("sha-256:{digest}")));
}

#[test]
fn scalar_token_classification_succeeds_in_rust_and_python() {
    let d = temp_dir("scalar");
    std::fs::copy(stage1("lexer.qnl"), d.join("lexer.qnl")).unwrap();
    std::fs::copy(stage1("types.qnl"), d.join("types.qnl")).unwrap();
    let digest = sha256_file(&d.join("lexer.qnl"));
    let src = SCALAR_DRIVER.replace("{PIN}", &digest);
    std::fs::write(d.join("driver.qnl"), &src).unwrap();

    let p = modules::load_program(&d.join("driver.qnl")).unwrap();
    let r = lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(r.ok, "lowering: {:?}", r.diagnostics.iter().map(|x| &x.code).collect::<Vec<_>>());
    assert_eq!(r.b_hat, Some(2908));
    let cbor_path = d.join("driver.cbor");
    std::fs::write(&cbor_path, r.cbor.as_ref().unwrap()).unwrap();

    let qnir = qnir_cmd();
    let rust_out = if qnir.exists() {
        let o = Command::new(&qnir)
            .arg("--eval-cbor")
            .arg(&cbor_path)
            .arg("--budget")
            .arg("8192")
            .output()
            .expect("run qnir");
        let out = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(out.contains("outcome: SUCCESS"), "rust: {out}");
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
            .arg(&cbor_path)
            .arg("--budget")
            .arg("8192")
            .output()
            .expect("run qnir_ref.py");
        let py = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(py.contains("outcome: SUCCESS"), "python: {py}");
        assert_eq!(key_lines(rust), key_lines(&py), "Rust/Python parity");
    }

    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn array_lexer_driver_succeeds_in_rust_and_python() {
    let d = temp_dir("array");
    std::fs::copy(stage1("lexer.qnl"), d.join("lexer.qnl")).unwrap();
    std::fs::copy(stage1("types.qnl"), d.join("types.qnl")).unwrap();
    let fixture = std::fs::read_to_string(
        PathBuf::from(ROOT).join("tests/fixtures/stage1_lexer.qnl"),
    )
    .unwrap();
    std::fs::write(d.join("driver.qnl"), &fixture).unwrap();

    let p = modules::load_program(&d.join("driver.qnl")).unwrap();
    assert!(gates::check(&p, &fixture).is_empty(), "caller gate diagnostics");
    let ok5 = lower::lower_with_target(&p, &fixture, "qir-enc-5");
    assert!(ok5.ok, "qir-enc-5: {:?}", ok5.diagnostics.iter().map(|x| &x.code).collect::<Vec<_>>());
    assert_eq!(ok5.b_hat, Some(7776));
    let bad4 = lower::lower_with_target(&p, &fixture, "qir-enc-4");
    assert!(!bad4.ok, "bitwise rows must not be admitted without qir-enc-5");
    assert!(bad4.diagnostics.iter().any(|x| x.code == "E_TARGET_MISMATCH"));

    let cbor_path = d.join("driver.cbor");
    std::fs::write(&cbor_path, ok5.cbor.as_ref().unwrap()).unwrap();
    let qnir = qnir_cmd();
    let rust_out = if qnir.exists() {
        let o = Command::new(&qnir)
            .arg("--eval-cbor")
            .arg(&cbor_path)
            .arg("--budget")
            .arg("8192")
            .output()
            .expect("run qnir");
        let out = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(out.contains("outcome: SUCCESS"), "rust: {out}");
        assert!(out.contains("B_hat = 7776"), "rust: {out}");
        assert!(out.contains("final P1 = 95b033bc8d657bb111d1e14f7f0878e3745c4a944b2a730d40cf9fe11b17294d"), "rust: {out}");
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
            .arg(&cbor_path)
            .arg("--budget")
            .arg("8192")
            .output()
            .expect("run qnir_ref.py");
        let py = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(py.contains("outcome: SUCCESS"), "python: {py}");
        assert_eq!(key_lines(rust), key_lines(&py), "Rust/Python parity");
    } else if rust_out.is_some() {
        eprintln!("SKIP python parity: interpreter or qnir_ref.py unavailable");
    }

    let _ = std::fs::remove_dir_all(&d);
}

const NUM: u64 = 1u64 << 32;

/// Exact `(tag << 32) | payload` value assertions for every Token class.
/// A wrong value makes `diff = actual != expected` equal 1, which indexes
/// past the len-1 array and traps with EXPRESSION_TOO_COMPLEX.
#[test]
fn lex2_returns_exact_packed_tokens_for_all_classes() {
    let cases: [(&str, u64, u64, u64); 27] = [
        ("space", 32, 32, 0),
        ("newline", 10, 32, 0),
        ("tab", 9, 32, 0),
        ("cr", 13, 32, 0),
        ("nul", 0, 32, 0),
        ("zero", 48, 32, NUM | 48),
        ("five", 53, 32, NUM | 53),
        ("nine", 57, 32, NUM | 57),
        ("upper_A", 65, 32, 65),
        ("underscore", 95, 32, 95),
        ("lower_a", 97, 32, 97),
        ("lower_z", 122, 32, 122),
        ("semi", 59, 32, 4 << 32),
        ("colon", 58, 32, 5 << 32),
        ("lparen", 40, 32, 6 << 32),
        ("rparen", 41, 32, 7 << 32),
        ("lbrace", 123, 32, 8 << 32),
        ("rbrace", 125, 32, 9 << 32),
        ("comma", 44, 32, 10 << 32),
        ("at", 64, 32, 11 << 32),
        ("bang", 33, 32, 12 << 32),
        ("bang_bracket", 33, 91, 13 << 32),
        ("arrow", 45, 62, 3 << 32),
        ("dash_alone", 45, 32, 2 << 32),
        ("gt_alone", 62, 32, 0),
        ("plus", 43, 52, 14 << 32),
        ("star", 42, 52, 15 << 32),
    ];

    let d = temp_dir("values");
    std::fs::copy(stage1("lexer.qnl"), d.join("lexer.qnl")).unwrap();
    std::fs::copy(stage1("types.qnl"), d.join("types.qnl")).unwrap();
    let qnir = qnir_cmd();
    assert!(qnir.exists(), "qnir binary required for value assertions");
    let script = repo_path("src/qnir-py/qnir_ref.py");
    let py = python_cmd();

    for (label, p, c, want) in cases {
        let src = format!(
            "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(use) lexer : \"lexer.qnl\" @ sha-256:{PIN};\nQ(type) TT : u64;\nQ(anchor) zz : Q(0) : TT;\nQ(arr_new)<u64, cap(1)> -> a : Q(array)<u64, cap(1)>;\nQ(store)(a, Q(7)) -> a1 : Q(array)<u64, cap(1)>;\nQ({p}) + (Q({c}) * Q(256)) -> q0 : u64;\nlexer::lex2(q0) -> actual : u64;\nQ({want}) -> expected : u64;\n(actual != expected) -> diff : u64;\nQ(arr_get)(a1, diff) -> x : u64;\nQ(drop)(a1);\nemit receipt;\n",
            PIN = PINNED_LEXER
        );
        let path = d.join(format!("{label}.qnl"));
        std::fs::write(&path, &src).unwrap();
        let prog = modules::load_program(&path).unwrap();
        assert!(gates::check(&prog, &src).is_empty(), "{label} gates");
        let r = lower::lower_with_target(&prog, &src, "qir-enc-5");
        assert!(r.ok, "{label} lowering: {:?}", r.diagnostics.iter().map(|x| &x.code).collect::<Vec<_>>());
        let cbor = d.join(format!("{label}.cbor"));
        std::fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();

        let o = Command::new(&qnir).arg("--eval-cbor").arg(&cbor).arg("--budget").arg("8192").output().expect("run qnir");
        let rust = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(rust.contains("outcome: SUCCESS"), "{label} rust value mismatch: {rust}");
        if let Some(mut cmd) = py.as_ref().map(|_| Command::new("python")) {
            let po = cmd.arg(&script).arg("--eval-cbor").arg(&cbor).arg("--budget").arg("8192").output().expect("run qnir_ref.py");
            let pyout = String::from_utf8_lossy(&po.stdout).to_string();
            assert!(pyout.contains("outcome: SUCCESS"), "{label} python value mismatch: {pyout}");
            assert_eq!(key_lines(&rust), key_lines(&pyout), "{label} parity");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}
