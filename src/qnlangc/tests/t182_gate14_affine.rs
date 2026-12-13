//! T182: Gate-14 `S_max` alignment under `trip_ceiling > 1` and
//! path-sensitive affine container soundness in `gates.rs`:
//! every emitted back-edge (loops and literal/dynamic folds) prices at
//! the uniform `(trip_ceiling + 1)` factor; branch arms evaluate on
//! isolated snapshots reconciled at joins (unanimous consumption for
//! outer containers, `Q(2:split)` arms sequential per the guarded-sum
//! lowering); outer containers cannot be consumed inside loop/fold
//! bodies (loop-capture ban, loop-local and carried-version shapes
//! admitted); bare container expressions are rejected.

use qnlangc::{gates, lower, parser};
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
        l.starts_with("B_hat") || l.starts_with("outcome:") || l.starts_with("cause:")
            || l.starts_with("Work(E)") || l.starts_with("n = ") || l.starts_with("final P1")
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
    if !o.stderr.is_empty() { s.push_str("\nSTDERR:\n"); s.push_str(&String::from_utf8_lossy(&o.stderr)); }
    s
}
fn run_py(cbor: &PathBuf) -> Option<String> {
    let script = repo("src/qnir-py/qnir_ref.py");
    let mut cmd = python_cmd()?;
    if !script.exists() { return None; }
    let o = cmd.arg(&script).arg("--eval-cbor").arg(cbor).arg("--budget").arg("200000").output().expect("py");
    Some(String::from_utf8_lossy(&o.stdout).to_string())
}
fn gate_diags(src: &str) -> Vec<(String, String)> {
    let p = parser::parse_source(src).expect("parse");
    gates::check_with_target(&p, src, "qir-enc-5").iter().map(|d| (d.code.clone(), d.short.clone())).collect()
}
fn assert_rejected(name: &str, src: &str, code: &str) {
    let diags = gate_diags(src);
    assert!(diags.iter().any(|(c, _)| c == code), "{name}: expected {code}, got {diags:?}");
    // End-to-end: the CLI Checker rejects before emission — no envelope file.
    let dir = std::env::temp_dir().join(format!("qn_t182_rej_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir); fs::create_dir_all(&dir).unwrap();
    let file = dir.join("p.qnl");
    fs::write(&file, src).unwrap();
    let out_cbor = dir.join("p.cbor");
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_qnlangc"));
    let o = Command::new(&exe).arg("--emit-qir").arg(&file)
        .arg("--target").arg("qir-enc-5").arg("-o").arg(&out_cbor)
        .output().expect("qnlangc --emit-qir");
    assert!(!o.status.success(), "{name}: --emit-qir must fail on gate rejection");
    assert!(!out_cbor.exists(), "{name}: rejected program must not materialize an envelope");
    let _ = fs::remove_dir_all(&dir);
}
fn assert_parity(name: &str, src: &str, expect_bhat: u64) {
    let p = parser::parse_source(src).expect("parse");
    let diags = gates::check_with_target(&p, src, "qir-enc-5");
    assert!(diags.is_empty(), "{name} gates: {:?}", diags.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>());
    let r = lower::lower_with_target(&p, src, "qir-enc-5");
    assert!(r.ok, "{name} lower: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    assert_eq!(r.b_hat, Some(expect_bhat), "{name}: lower b_hat");
    let dir = std::env::temp_dir().join(format!("qn_t182_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir); fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let rust = run_qnir(&cbor);
    assert!(rust.contains("outcome: SUCCESS"), "{name} rust: {rust}");
    assert_eq!(r.b_hat, Some(parse_bhat(&rust)), "{name}: lower != qnir");
    let py = run_py(&cbor).expect("python/qnir-py required for strict parity");
    assert!(py.contains("outcome: SUCCESS"), "{name} python parity: {py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "{name} Rust/Python parity\nrust={rust}\npy={py}");
    let _ = fs::remove_dir_all(&dir);
}

const LOOP_GROUND: &str = "Q(dcc) dcc_loop_1;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
const D_GROUND: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
const ARR_SETUP: &str = "Q(arr_new)<u64, cap(4)> -> arr : Q(array)<u64, cap(4)>;\nQ(store)(arr, Q(10)) -> arr1 : Q(array)<u64, cap(4)>;\nQ(store)(arr1, Q(20)) -> arr2 : Q(array)<u64, cap(4)>;\n";
const EAT: &str = "Q(pattern) eat(a : Q(array)<u64,cap(4)>) -> u64 ![may_emit(receipt)] {\n  Q(drop)(a);\n  -> Q(1)\n}\n";
const TBL_SETUP: &str = "Q(tbl_new)<u64, u64, cap(4)> -> tbl : Q(table)<u64, u64, cap(4)>;\nQ(store)(tbl, (Q(1), Q(7))) -> tbl1 : Q(table)<u64, u64, cap(4)>;\n";

// --- Gate 14 ---
#[test]
fn gate14_nested4_trip2_rejected() {
    let src = format!("{}Q(loop) @[trip(2)] {{ Q(loop) @[trip(2)] {{ Q(loop) @[trip(2)] {{ Q(loop) @[trip(2)] {{ Q(1) -> v : u64; -> v }} -> w1 : u64; -> w1 }} -> w2 : u64; -> w2 }} -> w3 : u64; -> w3 }} -> out : u64;\nemit receipt;\n", LOOP_GROUND);
    assert_rejected("nested4_trip2", &src, "E_SMAX_OR_BUDGET");
}

#[test]
fn gate14_nested4_dynfold_rejected() {
    let src = format!("{0}Q(2) -> n : u64;\nQ(arr_new)<u64, cap(4)> -> arr : Q(array)<u64, cap(4)>;\nQ(store)(arr, Q(10)) -> arr1 : Q(array)<u64, cap(4)>;\nQ(fold) arr1 over [Q(0)..<n] init(Q(0)) as (a1, i1) {{\n  -> Q(fold) arr1 over [Q(0)..<n] init(a1) as (a2, i2) {{\n    -> Q(fold) arr1 over [Q(0)..<n] init(a2) as (a3, i3) {{\n      -> Q(fold) arr1 over [Q(0)..<n] init(a3) as (a4, i4) {{\n        -> a4 + Q(1)\n      }}\n    }}\n  }}\n}} -> out : u64;\nQ(drop)(arr1);\nemit receipt;\n", LOOP_GROUND);
    assert_rejected("nested4_dynfold", &src, "E_SMAX_OR_BUDGET");
}

#[test]
fn gate14_dynfold_k3_admitted() {
    let src = format!("{0}Q(2) -> n : u64;\nQ(arr_new)<u64, cap(4)> -> arr : Q(array)<u64, cap(4)>;\nQ(store)(arr, Q(10)) -> arr1 : Q(array)<u64, cap(4)>;\nQ(fold) arr1 over [Q(0)..<n] init(Q(0)) as (a1, i1) {{\n  -> Q(fold) arr1 over [Q(0)..<n] init(a1) as (a2, i2) {{\n    -> Q(fold) arr1 over [Q(0)..<n] init(a2) as (a3, i3) {{\n      -> a3 + Q(1)\n    }}\n  }}\n}} -> out : u64;\nQ(drop)(arr1);\nemit receipt;\n", LOOP_GROUND);
    assert_parity("dynfold_k3", &src, 1414);
}

// --- Affine branches ---
#[test]
fn affine_match_both_consume_clean() {
    let src = format!("{}Q(variant) Step {{ Hit(o : T), Miss(o : T) }}\n{}{}Q(2:cons)(Q(0), Q(1)) -> v : Q(tuple)<u64,u64>;\nQ(match)(v) {{ Hit -> eat(arr2); Miss -> eat(arr2); }} -> out : u64;\nemit receipt;\n", D_GROUND, EAT, ARR_SETUP);
    assert_parity("match_both_consume", &src, 124);
}

#[test]
fn affine_match_one_consume_rejected() {
    let src = format!("{}Q(variant) Step {{ Hit(o : T), Miss(o : T) }}\n{}{}Q(2:cons)(Q(1), Q(0)) -> v : Q(tuple)<u64,u64>;\nQ(match)(v) {{ Hit -> eat(arr2); Miss -> Q(2); }} -> out : u64;\nemit receipt;\n", D_GROUND, EAT, ARR_SETUP);
    assert_rejected("match_one_consume", &src, "E_AFFINE_MISSING_DROP");
}

#[test]
fn affine_split_both_consume_rejected() {
    // Q(2:split) arms both execute under the guarded-sum lowering, so
    // consuming the same container in both arms is a true double consume.
    let src = format!("{}{}{}Q(2:split)(Q(1)){{T->{{->eat(arr2)}};F->{{->eat(arr2)}};}}->out:u64;\nemit receipt;\n", D_GROUND, EAT, ARR_SETUP);
    assert_rejected("split_both_consume", &src, "E_AFFINE_DOUBLE_CONSUME");
}

#[test]
fn affine_split_one_consume_clean() {
    let src = format!("{}{}{}Q(2:split)(Q(1)){{T->{{->eat(arr2)}};F->{{->Q(2)}};}}->out:u64;\nemit receipt;\n", D_GROUND, EAT, ARR_SETUP);
    assert_parity("split_one_consume", &src, 124);
}

#[test]
fn affine_load_orelse_consume_rejected() {
    let src = format!("{}{}{}{}Q(load)(tbl1, Q(9)) @[trip(1)] -> hit or_else {{ -> eat(arr2) }} -> out : u64;\nQ(drop)(tbl1);\nemit receipt;\n", D_GROUND, EAT, ARR_SETUP, TBL_SETUP);
    assert_rejected("load_orelse_consume", &src, "E_AFFINE_MISSING_DROP");
}

#[test]
fn affine_load_consistent_clean() {
    let src = format!("{}{}{}{}Q(load)(tbl1, Q(9)) @[trip(1)] -> hit or_else {{ -> Q(1) }} -> out : u64;\nQ(drop)(tbl1);\nQ(drop)(arr2);\nemit receipt;\n", D_GROUND, EAT, ARR_SETUP, TBL_SETUP);
    assert_parity("load_consistent", &src, 134);
}

// --- Loop capture ---
#[test]
fn affine_loop_capture_rejected() {
    let src = format!("{}{}{}Q(loop) @[trip(3)] {{ eat(arr2) -> v : u64; -> v }} -> out : u64;\nemit receipt;\n", LOOP_GROUND, EAT, ARR_SETUP);
    let diags = gate_diags(&src);
    assert!(diags.iter().any(|(c, s)| c == "E_AFFINE_DOUBLE_CONSUME" && s.contains("loop body")), "loop capture diag: {diags:?}");
    assert_rejected("loop_capture", &src, "E_AFFINE_DOUBLE_CONSUME");
}

#[test]
fn affine_fold_capture_rejected() {
    let src = format!("{}{}Q(fold) arr2 over [Q(0)..<Q(2)] init(Q(0)) as (acc, i) {{\n  -> acc + eat(arr2)\n}} -> out : u64;\nemit receipt;\n", LOOP_GROUND, format!("{}{}", EAT, ARR_SETUP));
    assert_rejected("fold_capture", &src, "E_AFFINE_DOUBLE_CONSUME");
}

#[test]
fn affine_loop_local_create_drop_clean() {
    let src = format!("{}Q(loop) @[trip(3)] {{\n  Q(arr_new)<u64, cap(4)> -> la : Q(array)<u64, cap(4)>;\n  Q(arr_set)(la, Q(0), Q(7)) -> la2 : Q(array)<u64, cap(4)>;\n  Q(drop)(la2);\n  -> Q(1)\n}} -> out : u64;\nemit receipt;\n", LOOP_GROUND);
    assert_parity("loop_local", &src, 394);
}

// worker carried-version chain (existing legitimate shape) stays admitted
#[test]
fn affine_loop_carried_version_chain_clean() {
    let src = format!("{}Q(pattern) worker(k : u64) -> u64 ![may_emit(receipt)] {{\n  Q(arr_new)<u64, cap(4)> -> acc : Q(array)<u64, cap(4)>;\n  Q(loop) @[trip(3)] {{\n    Q(arr_set)(acc, Q(0), k) -> next : Q(array)<u64, cap(4)>;\n    Q(drop)(next);\n    -> next\n  }} -> done : Q(array)<u64, cap(4)>;\n  Q(drop)(done);\n  -> k\n}}\nworker(Q(10)) -> r : u64;\nemit receipt;\n", LOOP_GROUND);
    let diags = gate_diags(&src);
    assert!(diags.is_empty(), "carried version chain must stay admitted: {diags:?}");
}

// --- Bare expr ---
#[test]
fn affine_bare_pass_rejected() {
    let src = format!("{}Q(pattern) pass(a : Q(array)<u64,cap(4)>) -> Q(array)<u64,cap(4)> ![may_emit(receipt)] {{\n  -> a\n}}\n{}pass(arr2);\nemit receipt;\n", D_GROUND, ARR_SETUP);
    assert_rejected("bare_pass", &src, "E_AFFINE_MISSING_DROP");
}

#[test]
fn affine_bare_arr_new_rejected() {
    let src = format!("{}Q(arr_new)<u64, cap(4)>;\nemit receipt;\n", D_GROUND);
    assert_rejected("bare_arr_new", &src, "E_AFFINE_MISSING_DROP");
}
