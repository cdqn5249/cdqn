//! T58: Stage-1 `parser.qnl` pure library and end-to-end lexer→parser
//! array-driver parity (Rust == Python).

use qnlangc::{gates, lower, modules};
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const PIN_TYPES: &str = "be1e5d8919845ffdd5d3ab80576edb6a33df05855a1b8c5218ec7c6253865b0e";
const PIN_LEXER: &str = "9dc8d381575769986d54eada3f0f548cebedc9e0193c71a740bbeca6aa5f6ec2";
const PIN_PARSER: &str = "62e7e0407a4f1ab5852c8289fc667e63a98613cc21cc4a2ac0689c9e5c4a8386";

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
fn parser_is_a_pure_library_with_exact_digest_pin() {
    let src = std::fs::read_to_string(stage1("parser.qnl")).unwrap();
    let p = modules::load_program(&stage1("parser.qnl")).unwrap();
    assert!(gates::check(&p, &src).is_empty(), "parser library gates");
    assert!(!src.contains("emit receipt"), "pure Library: zero top-level emit");
    assert_eq!(sha256_file(&stage1("lexer.qnl")), PIN_LEXER);
    assert_eq!(sha256_file(&stage1("types.qnl")), PIN_TYPES);
    assert_eq!(sha256_file(&stage1("parser.qnl")), PIN_PARSER);
    assert!(src.contains("Q(pattern) parse_step"));
    assert!(src.contains(&format!("sha-256:{}", PIN_TYPES)));

    let fixture = std::fs::read_to_string(
        PathBuf::from(ROOT).join("tests/fixtures/stage1_parser.qnl"),
    )
    .unwrap();
    assert!(fixture.contains(&format!("sha-256:{PIN_LEXER}")));
    assert!(fixture.contains(&format!("sha-256:{PIN_PARSER}")));
}

const MALFORMED: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(use) parser : \"parser.qnl\" @ sha-256:{PIN};\nQ(type) TT : u64;\nQ(anchor) zz : Q(0) : TT;\nQ(arr_new)<u64, cap(5)> -> ts : Q(array)<u64, cap(5)>;\nQ(store)(ts, Q(0)) -> t0 : Q(array)<u64, cap(5)>;\nQ(store)(t0, Q(4294967353)) -> t1 : Q(array)<u64, cap(5)>;\nQ(store)(t1, Q(12884901888)) -> t2 : Q(array)<u64, cap(5)>;\nQ(store)(t2, Q(17179869184)) -> t3 : Q(array)<u64, cap(5)>;\nQ(store)(t3, Q(0)) -> t4 : Q(array)<u64, cap(5)>;\n\nQ(fold) t4 over [Q(1)..<Q(5)] init(Q(arr_set)(Q(arr_new)<u64, cap(16)>, Q(0), Q(0))) as (pacc, j) {\n  Q(arr_get)(pacc, Q(0)) -> pst : u64;\n  Q(arr_get)(pacc, Q(arr_len)(pacc) - Q(1)) -> plast : u64;\n  Q(arr_get)(t4, j) -> ptok : u64;\n  parser::parse_step(pst, ptok) -> pret : u64;\n  Q(bshl)(Q(bshr)(pret, Q(32)), Q(32)) -> nst : u64;\n  Q(band)(pret, Q(4294967295)) -> pout : u64;\n  (pout != Q(0)) -> pzero : u64;\n  pzero * pzero -> pnz : u64;\n  Q(1) - pnz -> pskip : u64;\n  Q(arr_len)(pacc) -> plen : u64;\n  plen * pnz -> pap : u64;\n  (plen - Q(1)) * pskip -> prp : u64;\n  pap + prp -> pidx : u64;\n  pout * pnz -> pkept : u64;\n  plast * pskip -> pheld : u64;\n  pkept + pheld -> pval : u64;\n  Q(arr_set)(pacc, pidx, pval) -> pnext1 : Q(array)<u64, cap(16)>;\n  Q(arr_set)(pnext1, Q(0), nst) -> pnext : Q(array)<u64, cap(16)>;\n  Q(drop)(pnext);\n  -> pnext\n} -> nodes : Q(array)<u64, cap(16)>;\nQ(arr_len)(nodes) -> cnt : u64;\n(Q(1) != cnt) -> diff : u64;\nQ(arr_get)(t4, diff) -> rv : u64;\nQ(drop)(t4);\nQ(drop)(nodes);\nemit receipt;\n";

#[test]
fn malformed_token_sequence_emits_no_bind() {
    let d = std::env::temp_dir().join(format!("qnlangc-stage1-parser-{}-malformed", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::copy(stage1("parser.qnl"), d.join("parser.qnl")).unwrap();
    std::fs::copy(stage1("types.qnl"), d.join("types.qnl")).unwrap();
    let src = MALFORMED.replace("{PIN}", PIN_PARSER);
    let root = d.join("driver.qnl");
    std::fs::write(&root, &src).unwrap();
    let prog = modules::load_program(&root).unwrap();
    let ds = gates::check(&prog, &src);
    assert!(ds.is_empty(), "malformed gates: {:?}", ds.iter().map(|d| d.channel_a()).collect::<Vec<_>>());
    let r = lower::lower_with_target(&prog, &src, "qir-enc-5");
    assert!(r.ok, "malformed lowering: {:?}", r.diagnostics.iter().map(|x| &x.code).collect::<Vec<_>>());
    let cbor = d.join("driver.cbor");
    std::fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let qnir = qnir_cmd();
    let o = Command::new(&qnir).arg("--eval-cbor").arg(&cbor).arg("--budget").arg("100000").output().expect("run qnir");
    let rust = String::from_utf8_lossy(&o.stdout).to_string();
    assert!(rust.contains("outcome: SUCCESS"), "malformed rust: {rust}");
    let script = repo_path("src/qnir-py/qnir_ref.py");
    let po = Command::new("python").arg(&script).arg("--eval-cbor").arg(&cbor).arg("--budget").arg("100000").output().expect("run qnir_ref.py");
    let py = String::from_utf8_lossy(&po.stdout).to_string();
    assert!(py.contains("outcome: SUCCESS"), "malformed python: {py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "malformed parity");
    let _ = std::fs::remove_dir_all(&d);
}

/// T145 guard driver: feed packed tokens through `parse_step`; the
/// `(Q(1) != cnt)` diff traps (index past the len-1 array) iff a bind was
/// emitted, so SUCCESS proves no miscompiled bind.
fn plus_guard_driver(tokens: &[u64]) -> String {
    let mut stores = String::from("Q(arr_new)<u64, cap(16)> -> ts : Q(array)<u64, cap(16)>;\nQ(store)(ts, Q(0)) -> t0 : Q(array)<u64, cap(16)>;\n");
    let mut prev = "t0".to_string();
    for (i, tok) in tokens.iter().enumerate() {
        let next = format!("t{}", i + 1);
        stores.push_str(&format!("Q(store)({}, Q({})) -> {} : Q(array)<u64, cap(16)>;\n", prev, tok, next));
        prev = next;
    }
    let last = format!("t{}", tokens.len() + 1);
    stores.push_str(&format!("Q(store)({}, Q(0)) -> {} : Q(array)<u64, cap(16)>;\n", prev, last));
    let hi = tokens.len() + 2;
    format!(
        "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(use) parser : \"parser.qnl\" @ sha-256:{PIN_PARSER};\nQ(type) TT : u64;\nQ(anchor) zz : Q(0) : TT;\n{stores}\nQ(fold) {last} over [Q(1)..<Q({hi})] init(Q(arr_set)(Q(arr_new)<u64, cap(16)>, Q(0), Q(0))) as (pacc, j) {{\n  Q(arr_get)(pacc, Q(0)) -> pst : u64;\n  Q(arr_get)(pacc, Q(arr_len)(pacc) - Q(1)) -> plast : u64;\n  Q(arr_get)({last}, j) -> ptok : u64;\n  parser::parse_step(pst, ptok) -> pret : u64;\n  Q(bshl)(Q(bshr)(pret, Q(32)), Q(32)) -> nst : u64;\n  Q(band)(pret, Q(4294967295)) -> pout : u64;\n  (pout != Q(0)) -> pzero : u64;\n  pzero * pzero -> pnz : u64;\n  Q(1) - pnz -> pskip : u64;\n  Q(arr_len)(pacc) -> plen : u64;\n  plen * pnz -> pap : u64;\n  (plen - Q(1)) * pskip -> prp : u64;\n  pap + prp -> pidx : u64;\n  pout * pnz -> pkept : u64;\n  plast * pskip -> pheld : u64;\n  pkept + pheld -> pval : u64;\n  Q(arr_set)(pacc, pidx, pval) -> pnext1 : Q(array)<u64, cap(16)>;\n  Q(arr_set)(pnext1, Q(0), nst) -> pnext : Q(array)<u64, cap(16)>;\n  Q(drop)(pnext);\n  -> pnext\n}} -> nodes : Q(array)<u64, cap(16)>;\nQ(arr_len)(nodes) -> cnt : u64;\n(Q(1) != cnt) -> diff : u64;\nQ(arr_get)({last}, diff) -> rv : u64;\nQ(drop)({last});\nQ(drop)(nodes);\nemit receipt;\n"
    )
}

// T145: `-Q(3)+Q(4)->x:T;` (plus after signed first operand) and
// `Q(3)+Q(4)+Q(5)->x:T;` (double plus) must emit no bind: the parser
// invalid-transition clear drops ph/ssign/plus bits.
#[test]
fn plus_guards_emit_no_bind_on_signed_or_double_plus() {
    let d = std::env::temp_dir().join(format!("qnlangc-stage1-parser-{}-plusguard", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::copy(stage1("parser.qnl"), d.join("parser.qnl")).unwrap();
    std::fs::copy(stage1("types.qnl"), d.join("types.qnl")).unwrap();
    let qnir = qnir_cmd();
    assert!(qnir.exists(), "qnir binary required for guard assertions");

    let minus: u64 = 2 << 32;
    let plus: u64 = 14 << 32;
    let arrow: u64 = 3 << 32;
    let semi: u64 = 4 << 32;
    let ident_x: u64 = 120;
    let dig = |c: u64| (1u64 << 32) | c;
    let cases: [(&str, Vec<u64>); 2] = [
        ("signed_first", vec![minus, dig(51), plus, dig(52), arrow, ident_x, semi]),
        ("double_plus", vec![dig(51), plus, dig(52), plus, dig(53), arrow, ident_x, semi]),
    ];
    for (label, toks) in cases {
        let src = plus_guard_driver(&toks);
        let root = d.join(format!("{label}.qnl"));
        std::fs::write(&root, &src).unwrap();
        let prog = modules::load_program(&root).unwrap();
        let ds = gates::check(&prog, &src);
        assert!(ds.is_empty(), "{label} gates: {:?}", ds.iter().map(|x| x.channel_a()).collect::<Vec<_>>());
        let r = lower::lower_with_target(&prog, &src, "qir-enc-5");
        assert!(r.ok, "{label} lowering: {:?}", r.diagnostics.iter().map(|x| &x.code).collect::<Vec<_>>());
        let cbor = d.join(format!("{label}.cbor"));
        std::fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
        let o = Command::new(&qnir).arg("--eval-cbor").arg(&cbor).arg("--budget").arg("100000").output().expect("run qnir");
        let rust = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(rust.contains("outcome: SUCCESS"), "{label} must emit no bind: {rust}");
        let script = repo_path("src/qnir-py/qnir_ref.py");
        if let Some(mut cmd) = python_cmd() {
            let po = cmd.arg(&script).arg("--eval-cbor").arg(&cbor).arg("--budget").arg("100000").output().expect("run qnir_ref.py");
            let py = String::from_utf8_lossy(&po.stdout).to_string();
            assert!(py.contains("outcome: SUCCESS"), "{label} python: {py}");
            assert_eq!(key_lines(&rust), key_lines(&py), "{label} parity");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn array_lexer_parser_driver_succeeds_in_rust_and_python() {
    let d = std::env::temp_dir().join(format!(
        "qnlangc-stage1-parser-{}-{}",
        std::process::id(),
        "driver"
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    for f in ["types.qnl", "lexer.qnl", "parser.qnl"] {
        std::fs::copy(stage1(f), d.join(f)).unwrap();
    }
    let fixture = std::fs::read_to_string(
        PathBuf::from(ROOT).join("tests/fixtures/stage1_parser.qnl"),
    )
    .unwrap();
    std::fs::write(d.join("driver.qnl"), &fixture).unwrap();

    let p = modules::load_program(&d.join("driver.qnl")).unwrap();
    assert!(gates::check(&p, &fixture).is_empty(), "driver gates");
    let ok5 = lower::lower_with_target(&p, &fixture, "qir-enc-5");
    assert!(ok5.ok, "qir-enc-5: {:?}", ok5.diagnostics.iter().map(|x| &x.code).collect::<Vec<_>>());
    assert_eq!(ok5.b_hat, Some(20164));
    let bad4 = lower::lower_with_target(&p, &fixture, "qir-enc-4");
    assert!(!bad4.ok, "bitwise rows require qir-enc-5");
    assert!(bad4.diagnostics.iter().any(|x| x.code == "E_TARGET_MISMATCH"));

    let cbor_path = d.join("driver.cbor");
    std::fs::write(&cbor_path, ok5.cbor.as_ref().unwrap()).unwrap();
    let qnir = qnir_cmd();
    let rust_out = if qnir.exists() {
        let o = Command::new(&qnir)
            .arg("--eval-cbor")
            .arg(&cbor_path)
            .arg("--budget")
            .arg("100000")
            .output()
            .expect("run qnir");
        let out = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(out.contains("outcome: SUCCESS"), "rust: {out}");
        assert!(out.contains("B_hat = 20164"), "rust: {out}");
        assert!(out.contains("final P1 = e759c412f731821d8e95c667aa2e8ec70489d50e0dab077ad9a0e896afe1ecb9"), "rust: {out}");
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
            .arg("100000")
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
