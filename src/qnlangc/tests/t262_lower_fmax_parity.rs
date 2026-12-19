//! T262: qnlangc finalized-words CFG liveness parity. `peak_live` must
//! recompute callee uses/succ/fallback from the finalized emitted words
//! (not stale push-time placeholder targets), so BR/JMP nested-if callees
//! agree with QnIR `frame_live_values` and lowering never panics. Includes
//! fail-closed over-F_max rejection and hard-asserted Python parity.

use std::path::PathBuf;
use std::process::Command;
use qnlangc::{gates, lower, parser};

mod common;
#[allow(unused_imports)]
use common::*;

const GROUND: &str = "Q(dcc) dcc_loop_1;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
const D_GROUND: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";

fn qnir_exe() -> PathBuf {
    let rel = repo("src/qnir/target/release/qnir.exe");
    if rel.exists() { return rel; }
    repo("src/qnir/target/debug/qnir.exe")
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
            if let Ok(v) = rest.trim().parse() { return v; }
        }
    }
    panic!("no B_hat in {out}");
}
fn lower_ok(src: &str, target: &str) -> lower::LowerResult {
    let p = parser::parse_source(src).expect("parse");
    let ds = gates::check_with_target(&p, src, target);
    assert!(ds.is_empty(), "gates: {:?}", ds.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>());
    let r = lower::lower_with_target(&p, src, target);
    assert!(r.ok, "lower: {:?}", r.diagnostics.iter().map(|d| (&d.code, &d.actual)).collect::<Vec<_>>());
    assert_eq!(r.diagnostics.len(), 0, "lower diagnostics must be empty");
    r
}
fn py_eval(cbor: &PathBuf, label: &str) -> String {
    let mut cmd = python_ref().expect("python qnir_ref.py required for strict parity");
    let o = cmd.arg("--eval-cbor").arg(cbor).arg("--budget").arg("200000")
        .output().expect("run python qnir_ref.py");
    let out = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    assert!(!out.contains("Traceback"), "{label} python traceback: {out}");
    assert!(out.contains("outcome: SUCCESS"), "{label} python expected SUCCESS: {out}");
    out
}
fn py_fmax_metrics(cbor: &PathBuf) -> Vec<(u64, u64, u64)> {
    let mut cmd = python_cmd().expect("python required for F_max parity");
    let probe = r#"
import sys
sys.path.insert(0, sys.argv[1])
import qnir_ref as q
raw = open(sys.argv[2], "rb").read()
env = q.decode_envelope(raw)
for rec in env["callees"]:
    argc = len(q.dec_bound_sigs(rec[1]))
    cb = q.decode_stream(rec[3], None, True)
    peak = q.frame_live_values(cb, argc)
    max_arity = max((b.get("arity", 0) for b in cb), default=0)
    print(f"{peak} {max_arity} {max(peak, argc, max_arity)}")
"#;
    let o = cmd.arg("-c").arg(probe).arg(repo("src/qnir-py")).arg(cbor).output().expect("python metric probe");
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    assert!(o.status.success(), "python metric probe failed: {out} {}", String::from_utf8_lossy(&o.stderr));
    out.lines().filter_map(|l| {
        let mut it = l.split_whitespace();
        Some((it.next()?.parse().ok()?, it.next()?.parse().ok()?, it.next()?.parse().ok()?))
    }).collect()
}

fn run_full_parity(src: &str, target: &str, label: &str) -> lower::LowerResult {
    let r = lower_ok(src, target);
    let dir = std::env::temp_dir().join(format!("qnlangc-t262-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    std::fs::write(&cbor, r.cbor.as_ref().expect("materialized cbor")).unwrap();

    let o = Command::new(qnir_exe()).arg("--eval-cbor").arg(&cbor)
        .arg("--budget").arg("200000").output().expect("qnir");
    let rust = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    assert!(!rust.contains("panicked"), "{label} rust panic: {rust}");
    assert!(rust.contains("outcome: SUCCESS"), "{label} rust expected SUCCESS: {rust}");
    assert_eq!(r.b_hat, Some(parse_bhat(&rust)), "{label} lower b_hat != qnir B_hat");

    let py = py_eval(&cbor, label);
    assert_eq!(key_lines(&rust), key_lines(&py), "{label} Rust/Python parity\nrust={rust}\npy={py}");

    let py_metrics = py_fmax_metrics(&cbor);
    assert_eq!(py_metrics.len(), r.f_max_metrics.len(), "{label} callee count");
    for (i, (cid, peak, max_arity, metric, cap)) in r.f_max_metrics.iter().enumerate() {
        let (pp, pa, pm) = py_metrics[i];
        assert_eq!((*cid, *peak, *max_arity, *metric, *cap), (i as u64, pp, pa, pm, 64),
            "{label} callee {i} f_max_metrics mismatch vs Python");
    }
    let _ = std::fs::remove_dir_all(&dir);
    r
}

#[test]
fn if8_and_nested_if_callee_peak_parity() {
    let src = format!(
        "{}Q(pattern) if8(x : u64) -> u64 ![may_emit(receipt)] {{\n  Q(2:if)(x) {{\n    T -> {{\n      Q(1) -> a : u64; Q(2) -> b : u64; Q(3) -> c : u64; Q(4) -> d : u64;\n      Q(5) -> e : u64; Q(6) -> f : u64; Q(7) -> g : u64; Q(8) -> h : u64;\n      a + b -> s1 : u64; c + d -> s2 : u64; e + f -> s3 : u64; g + h -> s4 : u64;\n      s1 + s2 -> s5 : u64; s3 + s4 -> s6 : u64; s5 + s6 -> s7 : u64; -> s7\n    }};\n    F -> {{ -> Q(0) }};\n  }} -> out : u64;\n  -> out\n}}\nQ(pattern) nested(x : u64) -> u64 ![may_emit(receipt)] {{\n  Q(2:if)(x) {{\n    T -> {{\n      Q(2:if)(Q(1)) {{\n        T -> {{ Q(2:if)(Q(0)) {{ T -> {{ -> Q(11) }}; F -> {{ -> Q(12) }}; }} -> inner : u64; -> inner }};\n        F -> {{ -> Q(13) }};\n      }} -> midv : u64;\n      -> midv\n    }};\n    F -> {{ -> Q(14) }};\n  }} -> out : u64;\n  -> out\n}}\nif8(Q(1)) -> r1 : u64;\nnested(Q(1)) -> r2 : u64;\nemit receipt;\n",
        GROUND
    );
    let r = run_full_parity(&src, "qir-enc-5", "if8_nested");
    assert_eq!(r.callees, 2, "expected two callees");
    assert_eq!(r.f_max_metrics.len(), 2);
    assert!(r.f_max_metrics.iter().all(|m| m.3 <= 64), "all callee metrics <= f_max: {:?}", r.f_max_metrics);
}

#[test]
fn over_fmax_callee_rejected() {
    let mut body = String::from("  Q(1) -> a1 : u64;\n");
    for i in 2..=65 {
        body.push_str(&format!("  Q(1) -> a{i} : u64;\n"));
    }
    body.push_str("  a1 + a2 -> s1 : u64;\n");
    for i in 3..=65 {
        body.push_str(&format!("  s{} + a{} -> s{} : u64;\n", i - 2, i, i - 1));
    }
    body.push_str("  -> s64\n");
    let src = format!(
        "{}Q(pattern) wide(k : u64) -> u64 ![may_emit(receipt)] {{\n{}}}\nwide(Q(10)) -> r : u64;\nemit receipt;\n",
        D_GROUND, body
    );
    let p = parser::parse_source(&src).expect("parse");
    let ds = gates::check_with_target(&p, &src, "qir-enc-5");
    assert!(ds.is_empty(), "gates must pass; rejection is lowering F_max: {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());
    let r = lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(!r.ok, "over-F_max callee must reject lowering");
    assert!(r.cbor.is_none(), "rejected lowering must not materialize cbor");
    assert!(r.diagnostics.iter().any(|d| d.code == "E_SMAX_OR_BUDGET"),
        "expected E_SMAX_OR_BUDGET, got {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
}

#[test]
fn nested_if_statement_finalized_targets_clean() {
    let src = format!(
        "{}Q(pattern) branch(x : u64) -> u64 ![may_emit(receipt)] {{\n  Q(2:if)(x) {{ T -> {{ Q(5) -> a : u64; Q(2:if)(a) {{ T -> {{ -> a }}; F -> {{ -> Q(6) }}; }} -> b : u64; -> b }}; F -> {{ -> Q(9) }}; }} -> out : u64;\n  -> out\n}}\nbranch(Q(1)) -> r : u64;\nemit receipt;\n",
        D_GROUND
    );
    let r = run_full_parity(&src, "qir-enc-5", "nested_stmt");
    assert_eq!(r.callees, 1);
    assert!(r.f_max_metrics.iter().all(|m| m.3 <= 64));
    assert!(!r.diagnostics.iter().any(|d| d.code == "E_LOWERING_AMBIGUOUS"),
        "finalized callee targets must all resolve: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
}
