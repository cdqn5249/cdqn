//! T200: qnlangc frame-boundary `rtag = 3` tuple signatures
//! (draft.36.10 / T199 substrate). Tuple parameters bind at `OP_CALL`
//! and sole tuple returns bind at `OP_RET` end-to-end from QnLang
//! source, on both targets, with lower `B_hat` == QnIR `B_hat` and
//! Rust/Python key-line + scalar parity. Container-inside-tuple
//! parameters/returns stay gate-rejected (unchanged T150 rule).

use qnlangc::{gates, lower, parser};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
fn repo(rel: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../..").join(rel)
}
const D_GROUND: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";

fn qnir_cmd() -> PathBuf {
    let rel = repo("src/qnir/target/release/qnir.exe");
    if rel.exists() {
        return rel;
    }
    repo("src/qnir/target/debug/qnir.exe")
}
fn python_cmd() -> Option<Command> {
    for exe in ["python", "python3"] {
        let mut c = Command::new(exe);
        c.arg("--version");
        if c.output().map(|o| o.status.success()).unwrap_or(false) {
            let mut c = Command::new(exe);
            c.arg(repo("src/qnir-py/qnir_ref.py"));
            return Some(c);
        }
    }
    None
}
fn key_lines(out: &str) -> Vec<String> {
    out.lines()
        .filter(|l| {
            l.starts_with("B_hat")
                || l.starts_with("outcome:")
                || l.starts_with("cause:")
                || l.starts_with("Work(E)")
                || l.starts_with("n = ")
                || l.starts_with("final P1")
        })
        .map(|l| l.trim().to_string())
        .collect()
}
fn parse_bhat(out: &str) -> u64 {
    for l in out.lines() {
        if let Some(rest) = l.trim().strip_prefix("B_hat = ") {
            if let Ok(v) = rest.trim().parse() {
                return v;
            }
        }
    }
    panic!("no B_hat in {out}");
}
fn last_scalar(out: &str) -> Option<i128> {
    let mut last = None;
    for line in out.lines() {
        if !line.starts_with("trace[") {
            continue;
        }
        if let Some(pos) = line.find(" out=") {
            let tok = line[pos + 5..].split_whitespace().next().unwrap_or("");
            if let Ok(v) = tok.parse::<i128>() {
                last = Some(v);
            }
        }
    }
    last
}
fn lower_ok(src: &str, target: &str) -> lower::LowerResult {
    let p = parser::parse_source(src).expect("parse");
    let ds = gates::check_with_target(&p, src, target);
    assert!(
        ds.is_empty(),
        "gates: {:?}",
        ds.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>()
    );
    let r = lower::lower_with_target(&p, src, target);
    assert!(
        r.ok,
        "lower: {:?}",
        r.diagnostics.iter().map(|d| (&d.code, &d.actual)).collect::<Vec<_>>()
    );
    r
}
fn exec_scalar(src: &str, target: &str, label: &str) -> i128 {
    let r = lower_ok(src, target);
    let dir = std::env::temp_dir().join(format!("qnlangc-t200-{}-{}", label, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let o = Command::new(qnir_cmd())
        .arg("--eval-cbor")
        .arg(&cbor)
        .arg("--budget")
        .arg("200000")
        .output()
        .expect("qnir");
    let rust = String::from_utf8_lossy(&o.stdout).to_string();
    assert!(rust.contains("outcome: SUCCESS"), "rust {label} {target}:\n{rust}");
    assert_eq!(r.b_hat, Some(parse_bhat(&rust)), "lower b_hat != qnir B_hat ({label} {target})");
    if let Some(mut cmd) = python_cmd() {
        let po = cmd
            .arg("--eval-cbor")
            .arg(&cbor)
            .arg("--budget")
            .arg("200000")
            .output()
            .expect("py");
        let py = String::from_utf8_lossy(&po.stdout).to_string();
        assert!(py.contains("outcome: SUCCESS"), "python {label} {target}:\n{py}");
        assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python parity ({label} {target})");
        assert_eq!(last_scalar(&rust), last_scalar(&py), "scalar parity ({label} {target})");
    }
    let v = last_scalar(&rust).unwrap_or_else(|| panic!("no scalar {label}:\n{rust}"));
    let _ = fs::remove_dir_all(&dir);
    v
}
fn gate_codes(src: &str) -> Vec<String> {
    let p = parser::parse_source(src).expect("parse");
    gates::check_with_target(&p, src, "qir-enc-5").iter().map(|d| d.code.clone()).collect()
}

#[test]
fn tuple_param_pattern_both_targets() {
    let src = format!(
        "{}Q(pattern) pick(p : Q(tuple)<u64,u64>) -> u64 ![may_emit(receipt)] {{\n  p.0 -> a : u64;\n  p.1 -> b : u64;\n  a + b -> s : u64;\n  -> s\n}}\nQ(2:cons)(Q(30), Q(12)) -> t : Q(tuple)<u64,u64>;\npick(t) -> out : u64;\nout + Q(100) -> fin : u64;\nemit receipt;\n",
        D_GROUND
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        assert_eq!(exec_scalar(&src, target, "tuple_param"), 142, "{target}");
    }
}

#[test]
fn sole_tuple_return_pattern_both_targets() {
    let src = format!(
        "{}Q(pattern) pair(k : u64) -> Q(tuple)<u64,u64> ![may_emit(receipt)] {{\n  k + Q(1) -> a : u64;\n  Q(2:cons)(a, k) -> t : Q(tuple)<u64,u64>;\n  -> t\n}}\npair(Q(41)) -> r : Q(tuple)<u64,u64>;\nr.0 -> x : u64;\nr.1 -> y : u64;\nx + y -> s : u64;\ns + Q(100) -> fin : u64;\nemit receipt;\n",
        D_GROUND
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        assert_eq!(exec_scalar(&src, target, "tuple_ret"), 183, "{target}");
    }
}

#[test]
fn nested_tuple_param() {
    let src = format!(
        "{}Q(pattern) pick2(p : Q(tuple)<u64, Q(tuple)<u64,u64>>) -> u64 ![may_emit(receipt)] {{\n  p.1 -> inner : Q(tuple)<u64,u64>;\n  inner.1 -> b : u64;\n  p.0 -> a : u64;\n  a + b -> s : u64;\n  -> s\n}}\nQ(2:cons)(Q(5), Q(2:cons)(Q(1), Q(37))) -> t : Q(tuple)<u64, Q(tuple)<u64,u64>>;\npick2(t) -> out : u64;\nout + Q(100) -> fin : u64;\nemit receipt;\n",
        D_GROUND
    );
    assert_eq!(exec_scalar(&src, "qir-enc-5", "nested_tuple_param"), 142);
}

#[test]
fn route_like_tuple_chain() {
    let src = format!(
        "{}Q(pattern) step(k : u64) -> Q(tuple)<u64,u64> ![may_emit(receipt)] {{\n  k + Q(1) -> a : u64;\n  Q(2:cons)(a, k) -> t : Q(tuple)<u64,u64>;\n  -> t\n}}\nQ(workflow) route(k : u64) -> Q(tuple)<u64,u64> ![may_emit(receipt)] {{\n  step(k) -> res : Q(tuple)<u64,u64>;\n  -> res\n}}\nroute(Q(41)) -> r : Q(tuple)<u64,u64>;\nr.0 -> x : u64;\nr.1 -> y : u64;\nx + y -> s : u64;\ns + Q(100) -> fin : u64;\nemit receipt;\n",
        D_GROUND
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        assert_eq!(exec_scalar(&src, target, "route_chain"), 183, "{target}");
    }
}

#[test]
fn container_in_tuple_param_and_ret_rejected() {
    let param_src = format!(
        "{}Q(pattern) f(p : Q(tuple)<u64, Q(array)<u64, cap(2)>>) -> u64 ![may_emit(receipt)] {{\n  -> Q(1)\n}}\nQ(1) -> k : u64;\nemit receipt;\n",
        D_GROUND
    );
    let codes = gate_codes(&param_src);
    assert!(codes.iter().any(|c| c == "E_UNSUPPORTED_CALL_CONTAINER"), "tuple param with container must reject: {codes:?}");

    let ret_src = format!(
        "{}Q(pattern) g(k : u64) -> Q(tuple)<u64, Q(array)<u64, cap(2)>> ![may_emit(receipt)] {{\n  Q(arr_new)<u64, cap(2)> -> a : Q(array)<u64, cap(2)>;\n  Q(2:cons)(k, a) -> t : Q(tuple)<u64, Q(array)<u64, cap(2)>>;\n  -> t\n}}\nemit receipt;\n",
        D_GROUND
    );
    let codes = gate_codes(&ret_src);
    assert!(codes.iter().any(|c| c == "E_UNSUPPORTED_CALL_CONTAINER"), "tuple ret with container must reject: {codes:?}");
}
