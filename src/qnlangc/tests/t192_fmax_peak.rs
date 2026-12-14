//! T192: exact per-callee `F_max` peak-liveness parity in `lower.rs`.
//! The compiler now computes QnIR's gateway metric
//! `max(peak_live, max_b arity(b)) <= f_max` per callee over the emitted
//! blocks and rejects with `E_SMAX_OR_BUDGET` (no envelope) on exceedance
//! — previously Gate 14 checked declared `argc` only, so envelopes could
//! pass compilation and be refused by the QnIR gateway. Entry-stream
//! peak is deliberately not gated (QnIR gateway covers callees only).

use qnlangc::{gates, lower, parser};
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn repo(rel: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../..").join(rel)
}

fn ground(dcc: &str) -> String {
    format!(
        "Q(dcc) {};\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n",
        dcc
    )
}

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

fn lower_ok(src: &str, target: &str) -> lower::LowerResult {
    let p = parser::parse_source(src).expect("parse");
    let ds = gates::check_with_target(&p, src, target);
    assert!(ds.is_empty(), "gates: {:?}", ds.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>());
    let r = lower::lower_with_target(&p, src, target);
    assert!(r.ok, "lower: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    r
}

fn exec_parity(src: &str, target: &str, label: &str) -> String {
    let r = lower_ok(src, target);
    let dir = std::env::temp_dir().join(format!("qnlangc-t192-{}-{}", label, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    std::fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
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
    }
    let _ = std::fs::remove_dir_all(&dir);
    rust
}

/// Callee binding `n` simultaneously live constants, then left-fold
/// summing them: exact peak = n (the parameter stays dead).
fn wide_callee_src(dcc: &str, n: usize) -> String {
    let mut s = format!(
        "{}Q(pattern) wide(k : u64) -> u64 ![may_emit(receipt)] {{\n",
        ground(dcc)
    );
    for i in 1..=n {
        s.push_str(&format!("  Q(1) -> a{} : u64;\n", i));
    }
    s.push_str("  a1 + a2 -> s1 : u64;\n");
    for i in 3..=n {
        s.push_str(&format!("  s{} + a{} -> s{} : u64;\n", i - 2, i, i - 1));
    }
    if n == 1 {
        s.push_str("  -> a1\n");
    } else {
        s.push_str(&format!("  -> s{}\n", n - 1));
    }
    s.push_str("}\nwide(Q(10)) -> r : u64;\nemit receipt;\n");
    s
}

fn assert_fmax_rejected(src: &str, target: &str, label: &str) {
    let p = parser::parse_source(src).expect("parse");
    let ds = gates::check_with_target(&p, src, target);
    assert!(ds.is_empty(), "{label}: gates must pass (rejection is lower's exact check): {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());
    let r = lower::lower_with_target(&p, src, target);
    assert!(!r.ok, "{label}: lowering must reject over-F_max callee");
    assert!(
        r.diagnostics.iter().any(|d| d.code == "E_SMAX_OR_BUDGET"),
        "{label}: expected E_SMAX_OR_BUDGET, got: {:?}",
        r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
    assert!(r.cbor.is_none(), "{label}: no envelope may be produced on rejection");
    // End-to-end: the CLI writes no envelope file for the rejected program.
    let dir = std::env::temp_dir().join(format!("qnlangc-t192-{}-{}", label, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("p.qnl");
    std::fs::write(&file, src).unwrap();
    let cbor = dir.join("p.cbor");
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_qnlangc"));
    let out = Command::new(&exe)
        .arg("--emit-qir")
        .arg(&file)
        .arg("--target")
        .arg(target)
        .arg("-o")
        .arg(&cbor)
        .output()
        .unwrap();
    assert!(!out.status.success(), "{label}: CLI must reject over-F_max callee");
    assert!(!cbor.exists(), "{label}: no envelope may be written for a rejected callee");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn baseline_peak64_accepted_peak65_rejected() {
    for target in ["qir-enc-5", "qir-enc-4"] {
        exec_parity(&wide_callee_src("d", 64), target, "peak64");
    }
    assert_fmax_rejected(&wide_callee_src("d", 65), "qir-enc-5", "peak65");
}

#[test]
fn strict_peak32_accepted_peak33_rejected() {
    exec_parity(&wide_callee_src("dcc_strict_1", 32), "qir-enc-4", "peak32");
    assert_fmax_rejected(&wide_callee_src("dcc_strict_1", 33), "qir-enc-4", "peak33");
}

#[test]
fn non_entry_block_arity_above_fmax_rejected() {
    // Loop header carries 65 scalar binds: arity(B1) = 1 + 65 = 66 > 64.
    let mut body = String::from("Q(loop) @[trip(3)] {\n");
    for i in 1..=65 {
        body.push_str(&format!("    Q(1) -> b{} : u64;\n", i));
    }
    body.push_str("    -> Q(1)\n  } -> out : u64;\n");
    let src = format!(
        "{}Q(pattern) worker(k : u64) -> u64 ![may_emit(receipt)] {{\n  {}  -> k\n}}\nworker(Q(10)) -> r : u64;\nemit receipt;\n",
        ground("dcc_loop_1"),
        body
    );
    assert_fmax_rejected(&src, "qir-enc-5", "arity66");
}

#[test]
fn entry_stream_peak_above_fmax_still_admitted() {
    // Negative control: identical width at entry top level. QnIR's static
    // gateway gates callees only, so the compiler must not reject either.
    let mut src = format!("{}", ground("d"));
    for i in 1..=65 {
        src.push_str(&format!("Q(1) -> a{} : u64;\n", i));
    }
    src.push_str("a1 + a2 -> s1 : u64;\n");
    for i in 3..=65 {
        src.push_str(&format!("s{} + a{} -> s{} : u64;\n", i - 2, i, i - 1));
    }
    src.push_str("s64 -> out : u64;\nemit receipt;\n");
    exec_parity(&src, "qir-enc-5", "entry_peak65");
}
