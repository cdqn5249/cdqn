//! T181: `OP_CALL` interiors folded inside `lower.rs::max_path_charge`
//! (matching QnIR T180), with T179 maximal-prefix latch pricing.
//! Loop bodies price the callee interior per traversal, mutually exclusive
//! match arms price the max (not the sum), and folding is transitive
//! through loops inside callees — `lower B_hat == QnIR B_hat` exactly,
//! with falsifiable `![budget(...)]` thresholds between the old flat
//! bounds and the true in-DP bounds.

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
fn lower_raw(src: &str) -> lower::LowerResult {
    let p = parser::parse_source(src).expect("parse");
    let diags = gates::check(&p, src);
    assert!(diags.is_empty(), "gates: {:?}", diags.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>());
    lower::lower_with_target(&p, src, "qir-enc-5")
}
fn lower_src(src: &str) -> lower::LowerResult {
    let r = lower_raw(src);
    assert!(r.ok, "lower: {:?}", r.diagnostics.iter().map(|d| (&d.code, &d.actual)).collect::<Vec<_>>());
    r
}
fn assert_parity(name: &str, src: &str, expect_bhat: u64) -> lower::LowerResult {
    let r = lower_src(src);
    assert_eq!(r.b_hat, Some(expect_bhat), "{name}: lower b_hat");
    let dir = std::env::temp_dir().join(format!("qn_t181_{name}_{}", std::process::id()));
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
    r
}

const LOOP_GROUND: &str = "Q(dcc) dcc_loop_1;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
const D_GROUND: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";

// 1a. Loop at the profile ceiling calling a helper: interior priced per
// traversal (456 U; the flat-fold bound was 344 U with fuel exhaustion).
#[test]
fn loop_call_trip8_exact_parity() {
    let src = format!("{}Q(pattern) leaf(x : u64) -> u64 ![may_emit(receipt)] {{\n  x + Q(1) -> r : u64;\n  -> r\n}}\nQ(loop) @[trip(8)] {{ leaf(Q(1)) -> v : u64; v + Q(1) -> w : u64; -> w }} -> out : u64;\nout + Q(1) -> rr : u64;\nemit receipt;\n", LOOP_GROUND);
    assert_parity("loop_call_trip8", &src, 456);
}

// 1b. Big interior (12 adds) inside a trip(3) loop: 1248 U (was 432 flat).
#[test]
fn loop_big_interior_exact_parity() {
    let mut body = String::from("x + Q(1) -> a0 : u64;\n");
    for i in 1..12 {
        body.push_str(&format!("a{} + Q(1) -> a{} : u64;\n", i - 1, i));
    }
    let src = format!("{}Q(pattern) leaf(x : u64) -> u64 ![may_emit(receipt)] {{\n  {}  -> a11\n}}\nQ(loop) @[trip(3)] {{ leaf(Q(1)) -> v : u64; v + Q(1) -> w : u64; -> w }} -> out : u64;\nout + Q(1) -> rr : u64;\nemit receipt;\n", LOOP_GROUND, body);
    assert_parity("loop_big_interior", &src, 1248);
}

// 1c. Budget falsification: the loop-calling pattern `mid` prices at
// 442 U in-DP; a declared budget of 400 U (above the old flat bound)
// now rejects statically with E_SMAX_OR_BUDGET and writes no envelope.
#[test]
fn loop_call_budget_between_rejects() {
    let src = format!("{}Q(pattern) leaf(x : u64) -> u64 ![may_emit(receipt)] {{\n  x + Q(1) -> r : u64;\n  -> r\n}}\nQ(pattern) mid(x : u64) -> u64 ![budget(400 U), may_emit(receipt)] {{\n  Q(loop) @[trip(8)] {{ leaf(Q(1)) -> v : u64; v + Q(1) -> w : u64; -> w }} -> out : u64;\n  -> out\n}}\nmid(z) -> rr : u64;\nemit receipt;\n", LOOP_GROUND);
    let r = lower_raw(&src);
    assert!(!r.ok, "budget 400 must reject the true 442 U bound");
    assert!(r.cbor.is_none(), "rejected budget must not materialize an envelope");
    assert!(r.diagnostics.iter().any(|d| d.code == "E_SMAX_OR_BUDGET"),
        "expected E_SMAX_OR_BUDGET: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    assert_eq!(r.budget_checks, vec![("mid".to_string(), 400u64, 442u64)]);
}

// 2. Lazy match arms with distinct callees: bound prices the max arm
// (pattern interior 106 U, entry 124 U) — a budget of 120 U between the
// max and the old flat sum admits cleanly with exact parity.
#[test]
fn match_arms_max_budget_between_admits() {
    let src = format!("{}Q(variant) Step {{ Hit(o : T), Miss(o : T) }}\nQ(pattern) big(x : u64) -> u64 ![may_emit(receipt)] {{\n  x + Q(1) -> a : u64;\n  a + Q(1) -> b : u64;\n  b + Q(1) -> c : u64;\n  c + Q(1) -> d : u64;\n  -> d\n}}\nQ(pattern) small(x : u64) -> u64 ![may_emit(receipt)] {{\n  x + Q(1) -> a : u64;\n  -> a\n}}\nQ(pattern) pick(x : u64) -> u64 ![budget(120 U), may_emit(receipt)] {{\n  Q(2:cons)(Q(0), Q(1)) -> v : Q(tuple)<u64,u64>;\n  Q(match)(v) {{ Hit -> big(Q(1)); Miss -> small(Q(1)); }} -> out : u64;\n  -> out\n}}\npick(z) -> rr : u64;\nemit receipt;\n", D_GROUND);
    assert_parity("match_arms_max", &src, 124);
}

// 3. Transitive: a callee containing a loop calling a second helper
// folds bottom-up through both levels (entry bound 460 U).
#[test]
fn nested_loop_in_callee_transitive() {
    let src = format!("{}Q(pattern) leaf(x : u64) -> u64 ![may_emit(receipt)] {{\n  x + Q(1) -> r : u64;\n  -> r\n}}\nQ(pattern) mid(x : u64) -> u64 ![may_emit(receipt)] {{\n  Q(loop) @[trip(3)] {{ leaf(Q(1)) -> v : u64; v + Q(1) -> w : u64; -> w }} -> out : u64;\n  -> out\n}}\nmid(z) -> rr : u64;\nemit receipt;\n", LOOP_GROUND);
    assert_parity("nested_loop_in_callee", &src, 460);
}
