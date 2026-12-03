use qnlangc::{gates, lower, modules, parser};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
fn repo(rel: &str) -> PathBuf { PathBuf::from(ROOT).join("../..").join(rel) }
fn qnir_cmd() -> PathBuf {
    let rel = repo("src/qnir/target/release/qnir.exe");
    if rel.exists() { return rel; }
    let dbg = repo("src/qnir/target/debug/qnir.exe");
    if dbg.exists() { return dbg; }
    repo("src/qnir/target/release/qnir")
}
fn python_cmd() -> Option<Command> {
    for exe in ["python", "python3"] {
        let mut c = Command::new(exe);
        c.arg("--version");
        if c.output().map(|o| o.status.success()).unwrap_or(false) { return Some(Command::new(exe)); }
    }
    None
}
fn key_lines(out: &str) -> Vec<String> {
    out.lines().filter(|l| {
        l.starts_with("B_hat") || l.starts_with("outcome:") || l.starts_with("Work(E)") || l.starts_with("n = ") || l.starts_with("final P1")
    }).map(|l| l.trim().to_string()).collect()
}
fn parse_bhat(out: &str) -> u64 {
    for l in out.lines() {
        if let Some(rest) = l.trim().strip_prefix("B_hat = ") {
            return rest.trim().parse().expect("bhat");
        }
    }
    panic!("no B_hat in {out}");
}
fn run_qnir(cbor: &PathBuf) -> String {
    let o = Command::new(qnir_cmd()).arg("--eval-cbor").arg(cbor).arg("--budget").arg("200000").output().expect("qnir");
    let mut s = String::from_utf8_lossy(&o.stdout).to_string();
    if !o.stderr.is_empty() { s.push_str("
STDERR:
"); s.push_str(&String::from_utf8_lossy(&o.stderr)); }
    s
}
fn run_py(cbor: &PathBuf) -> Option<String> {
    let script = repo("src/qnir-py/qnir_ref.py");
    let mut cmd = python_cmd()?;
    if !script.exists() { return None; }
    let o = cmd.arg(&script).arg("--eval-cbor").arg(cbor).arg("--budget").arg("200000").output().expect("py");
    Some(String::from_utf8_lossy(&o.stdout).to_string())
}
fn lower_src(src: &str) -> qnlangc::lower::LowerResult {
    let p = parser::parse_source(src).expect("parse");
    let diags = gates::check(&p, src);
    assert!(diags.is_empty(), "gates: {:?}", diags.iter().map(|d| (&d.code,&d.short)).collect::<Vec<_>>());
    let r = lower::lower_with_target(&p, src, "qir-enc-5");
    assert!(r.ok, "lower: {:?}", r.diagnostics.iter().map(|d| (&d.code,&d.actual)).collect::<Vec<_>>());
    r
}

#[test]
fn two_level_nested_fanout_bhat_matches_qnir() {
    let src = r#"Q(dcc) d;
Q(kappa) dyadic;
Q(domain) Qm;
Q(mode) L0;
Q(type) T : u64;
Q(anchor) z : Q(0) : T;
Q(pattern) leaf(x : u64) -> u64 ![may_emit(receipt)] {
  x + Q(1) -> r : u64;
  r + Q(1) -> r2 : u64;
  r2 + Q(1) -> r3 : u64;
  r3 + Q(1) -> r4 : u64;
  -> r4
}
Q(pattern) mid(x : u64) -> u64 ![may_emit(receipt)] {
  leaf(x) -> a : u64;
  leaf(a) -> b : u64;
  leaf(b) -> c : u64;
  leaf(c) -> d : u64;
  -> d
}
Q(pattern) top(x : u64) -> u64 ![may_emit(receipt)] {
  mid(x) -> a : u64;
  mid(a) -> b : u64;
  -> b
}
top(z) -> out : u64;
emit receipt;
"#;
    let r = lower_src(src);
    let dir = std::env::temp_dir().join(format!("qn_t74_2l_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir); fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let rust = run_qnir(&cbor);
    eprintln!("QNIR_CMD={}", qnir_cmd().display());
    eprintln!("RUST_OUT={rust}");
    assert!(rust.contains("outcome: SUCCESS"), "CMD={}\n{rust}", qnir_cmd().display());
    let qnir_bhat = parse_bhat(&rust);
    assert_eq!(r.b_hat, Some(qnir_bhat), "qnlangc b_hat {:?} != qnir B_hat {qnir_bhat}", r.b_hat);
    let py = run_py(&cbor).expect("python/qnir-py required for strict parity");
    assert!(py.contains("outcome: SUCCESS"), "python parity: {py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python parity");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn three_level_nested_bhat_matches_qnir() {
    let src = r#"Q(dcc) d;
Q(kappa) dyadic;
Q(domain) Qm;
Q(mode) L0;
Q(type) T : u64;
Q(anchor) z : Q(0) : T;
Q(pattern) f2(x : u64) -> u64 ![may_emit(receipt)] {
  x + Q(1) -> r : u64;
  r + Q(1) -> r2 : u64;
  -> r2
}
Q(pattern) f1(x : u64) -> u64 ![may_emit(receipt)] {
  f2(x) -> a : u64;
  f2(a) -> b : u64;
  -> b
}
Q(pattern) f0(x : u64) -> u64 ![may_emit(receipt)] {
  f1(x) -> a : u64;
  f1(a) -> b : u64;
  -> b
}
f0(z) -> out : u64;
emit receipt;
"#;
    let r = lower_src(src);
    let dir = std::env::temp_dir().join(format!("qn_t74_3l_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir); fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let rust = run_qnir(&cbor);
    assert!(rust.contains("outcome: SUCCESS"), "{rust}");
    let qnir_bhat = parse_bhat(&rust);
    assert_eq!(r.b_hat, Some(qnir_bhat), "qnlangc b_hat {:?} != qnir B_hat {qnir_bhat}", r.b_hat);
    let py = run_py(&cbor).expect("python/qnir-py required for strict parity");
    assert!(py.contains("outcome: SUCCESS"), "python parity: {py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python parity");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn diamond_q_use_calls_bhat_matches_qnir() {
    let dir = std::env::temp_dir().join(format!("qn_t74_diamond_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir); fs::create_dir_all(&dir).unwrap();
    let shared = dir.join("shared.qnl");
    fs::write(&shared, r#"Q(dcc) d;
Q(kappa) dyadic;
Q(domain) Qm;
Q(mode) L0;
Q(type) T : u64;
Q(pattern) add1(x : u64) -> u64 ![may_emit(receipt)] {
  x + Q(1) -> r : u64;
  -> r
}
"#).unwrap();
    let shared_digest = qnlangc::sha256::hex(&qnlangc::sha256::sha256(&fs::read(&shared).unwrap()));
    let left = dir.join("left.qnl");
    fs::write(&left, format!(r#"Q(dcc) d;
Q(kappa) dyadic;
Q(domain) Qm;
Q(mode) L0;
Q(use) s : "shared.qnl" @ sha-256:{shared_digest};
Q(pattern) go(x : u64) -> u64 ![may_emit(receipt)] {{
  s::add1(x) -> r : u64;
  -> r
}}
"#)).unwrap();
    let left_digest = qnlangc::sha256::hex(&qnlangc::sha256::sha256(&fs::read(&left).unwrap()));
    let right = dir.join("right.qnl");
    fs::write(&right, format!(r#"Q(dcc) d;
Q(kappa) dyadic;
Q(domain) Qm;
Q(mode) L0;
Q(use) s : "shared.qnl" @ sha-256:{shared_digest};
Q(pattern) go(x : u64) -> u64 ![may_emit(receipt)] {{
  s::add1(x) -> r : u64;
  -> r
}}
"#)).unwrap();
    let right_digest = qnlangc::sha256::hex(&qnlangc::sha256::sha256(&fs::read(&right).unwrap()));
    let mainp = dir.join("main.qnl");
    fs::write(&mainp, format!(r#"Q(dcc) d;
Q(kappa) dyadic;
Q(domain) Qm;
Q(mode) L0;
Q(use) l : "left.qnl" @ sha-256:{left_digest};
Q(use) r : "right.qnl" @ sha-256:{right_digest};
Q(anchor) z : Q(0) : u64;
l::go(z) -> a : u64;
r::go(a) -> b : u64;
emit receipt;
"#)).unwrap();
    let p = modules::load_program(&mainp).expect("load");
    let text = fs::read_to_string(&mainp).unwrap();
    let diags = gates::check(&p, &text);
    assert!(diags.is_empty(), "gates: {:?}", diags.iter().map(|d| (&d.code,&d.short)).collect::<Vec<_>>());
    let r = lower::lower_with_target(&p, &text, "qir-enc-5");
    assert!(r.ok, "lower: {:?}", r.diagnostics.iter().map(|d| (&d.code,&d.actual)).collect::<Vec<_>>());
    let cbor = dir.join("p.cbor");
    fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let rust = run_qnir(&cbor);
    assert!(rust.contains("outcome: SUCCESS"), "{rust}");
    let qnir_bhat = parse_bhat(&rust);
    assert_eq!(r.b_hat, Some(qnir_bhat), "qnlangc b_hat {:?} != qnir B_hat {qnir_bhat}", r.b_hat);
    let py = run_py(&cbor).expect("python/qnir-py required for strict parity");
    assert!(py.contains("outcome: SUCCESS"), "python parity: {py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python parity");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn declared_budget_exact_boundary_on_nested_caller() {
    let base = r#"Q(dcc) d;
Q(kappa) dyadic;
Q(domain) Qm;
Q(mode) L0;
Q(type) T : u64;
Q(anchor) z : Q(0) : T;
Q(pattern) leaf(x : u64) -> u64 ![may_emit(receipt)] {
  x + Q(1) -> r : u64;
  -> r
}
Q(pattern) mid(x : u64) -> u64 ![may_emit(receipt)] {
  leaf(x) -> a : u64;
  leaf(a) -> b : u64;
  -> b
}
"#;
    let mk = |budget: u64| format!("{base}Q(pattern) top(x : u64) -> u64 ![may_emit(receipt), budget({budget} U)] {{\n  mid(x) -> a : u64;\n  mid(a) -> b : u64;\n  -> b\n}}\ntop(z) -> out : u64;\nemit receipt;\n");
    // First get exact b_hat for top by lowering without tight budget
    let src0 = mk(4096);
    let p0 = parser::parse_source(&src0).expect("parse");
    let g0 = gates::check(&p0, &src0);
    assert!(g0.is_empty(), "gates: {:?}", g0.iter().map(|d| (&d.code, &d.short, &d.actual, d.span.line)).collect::<Vec<_>>());
    let r0 = lower::lower_with_target(&p0, &src0, "qir-enc-5");
    assert!(r0.ok, "{:?}", r0.diagnostics.iter().map(|d|&d.code).collect::<Vec<_>>());
    // find top budget check
    let top_bhat = r0.budget_checks.iter().find(|(n,_,_)| n=="top").map(|(_,_,b)| *b).expect("top budget check");
    // boundary pass
    let src_pass = mk(top_bhat);
    let p = parser::parse_source(&src_pass).expect("parse");
    assert!(gates::check(&p, &src_pass).is_empty());
    let rp = lower::lower_with_target(&p, &src_pass, "qir-enc-5");
    assert!(rp.ok, "boundary pass failed: {:?}", rp.diagnostics.iter().map(|d| (&d.code,&d.actual)).collect::<Vec<_>>());
    // boundary fail
    let src_fail = mk(top_bhat - 1);
    let p = parser::parse_source(&src_fail).expect("parse");
    assert!(gates::check(&p, &src_fail).is_empty());
    let rf = lower::lower_with_target(&p, &src_fail, "qir-enc-5");
    assert!(!rf.ok, "boundary fail should reject");
    assert!(rf.diagnostics.iter().any(|d| d.code == "E_SMAX_OR_BUDGET"), "expected E_SMAX_OR_BUDGET, got {:?}", rf.diagnostics.iter().map(|d|&d.code).collect::<Vec<_>>());
}

#[test]
fn nonzero_entry_arg_nested_call_value_and_parity() {
    let src = r#"Q(dcc) d;
Q(kappa) dyadic;
Q(domain) Qm;
Q(mode) L0;
Q(type) T : u64;
Q(anchor) za : Q(0) : T;
Q(pattern) inner(x : u64) -> u64 ![may_emit(receipt)] {
  x + Q(1) -> y : u64;
  -> y
}
Q(pattern) outer(p : u64) -> u64 ![may_emit(receipt)] {
  p + Q(1) -> a : u64;
  inner(a) -> b : u64;
  p + b -> r : u64;
  -> r
}
Q(7) -> z : u64;
outer(z) -> out : u64;
Q(arr_new)<u64, cap(1)> -> arr : Q(array)<u64, cap(1)> ![budget(4 U)];
Q(arr_set)(arr, za, out) -> arr2 : Q(array)<u64, cap(1)>;
Q(arr_get)(arr2, za) -> got : u64;
Q(drop)(arr2);
emit receipt;
"#;
    let r = lower_src(src);
    let dir = std::env::temp_dir().join(format!("qn_t74_nonzero_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir); fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let rust = run_qnir(&cbor);
    assert!(rust.contains("outcome: SUCCESS"), "CMD={}\n{rust}", qnir_cmd().display());
    let qnir_bhat = parse_bhat(&rust);
    assert_eq!(r.b_hat, Some(qnir_bhat), "qnlangc b_hat {:?} != qnir B_hat {qnir_bhat}", r.b_hat);
    // value-asserting ARR_GET: result must be 16 (7 + (7+1+1)), not 0/overwritten
    assert!(rust.lines().any(|l| l.contains("op=ARR_GET(19)") && l.contains("out=16")), "rust ARR_GET value mismatch:\n{rust}");
    let py = run_py(&cbor).expect("python/qnir-py required for strict parity");
    assert!(py.contains("outcome: SUCCESS"), "python parity: {py}");
    assert!(py.lines().any(|l| l.contains("op=ARR_GET(19)") && l.contains("out=16")), "python ARR_GET value mismatch:\n{py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python parity");
    let _ = fs::remove_dir_all(&dir);
}
