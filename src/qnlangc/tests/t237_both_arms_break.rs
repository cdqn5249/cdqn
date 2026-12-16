//! T237: both-arms-break loop tails have no fallthrough exit. A loop body
//! whose tail branch (`Q(2:if)` arms) break-exits on every arm requires
//! consumption only on the break snapshots — the latch/fallthrough
//! requirement is waived exactly as for an unconditional direct break
//! (T211), while a break targeting a nested inner loop does not count.

use qnlangc::{gates, lower, parser};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
fn repo(rel: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../..").join(rel)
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
        if c.arg("--version").output().map(|o| o.status.success()).unwrap_or(false) {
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

const LOOP_GROUND: &str = "Q(dcc) dcc_loop_1;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
const ARR: &str = "Q(arr_new)<u64, cap(4)> -> la : Q(array)<u64,cap(4)>;\n";

fn gate_codes(src: &str) -> Vec<String> {
    let p = parser::parse_source(src).expect("parse");
    gates::check_with_target(&p, src, "qir-enc-5")
        .iter()
        .map(|d| d.code.clone())
        .collect()
}

fn eval_parity(src: &str, tag: &str) {
    let p = parser::parse_source(src).expect("parse");
    let diags = gates::check_with_target(&p, src, "qir-enc-5");
    assert!(
        diags.is_empty(),
        "{tag} gates: {:?}",
        diags.iter().map(|d| (&d.code, &d.short, &d.actual)).collect::<Vec<_>>()
    );
    let r = lower::lower_with_target(&p, src, "qir-enc-5");
    assert!(
        r.ok,
        "{tag} lower: {:?}",
        r.diagnostics.iter().map(|d| (&d.code, &d.actual)).collect::<Vec<_>>()
    );
    let dir = std::env::temp_dir().join(format!("qn_t237_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let run = |cmd: &mut Command| {
        let o = cmd.arg("--eval-cbor").arg(&cbor).arg("--budget").arg("200000").output().expect("eval");
        String::from_utf8_lossy(&o.stdout).to_string()
    };
    let rust = run(&mut Command::new(qnir_cmd()));
    assert!(rust.contains("outcome: SUCCESS"), "{tag} rust:\n{rust}");
    let py = python_cmd().map(|mut c| run(&mut c)).expect("python/qnir-py required");
    assert!(py.contains("outcome: SUCCESS"), "{tag} python:\n{py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "{tag} Rust/Python parity");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn t237_both_arms_break_drop_admitted() {
    let src = format!(
        "{LOOP_GROUND}Q(loop) @[trip(3)] {{\n  {ARR}  Q(2:if)(Q(1)) {{ T -> {{ Q(drop)(la); Q(break)(Q(1)); }}; F -> {{ Q(drop)(la); Q(break)(Q(2)); }}; }};\n  -> Q(1)\n}} -> out : u64;\nemit receipt;\n"
    );
    eval_parity(&src, "both_break");
}

#[test]
fn t237_both_arms_break_missing_drop_on_one_exit() {
    let src = format!(
        "{LOOP_GROUND}Q(loop) @[trip(3)] {{\n  {ARR}  Q(2:if)(Q(1)) {{ T -> {{ Q(drop)(la); Q(break)(Q(1)); }}; F -> {{ Q(break)(Q(2)); }}; }};\n}};\nemit receipt;\n"
    );
    let codes = gate_codes(&src);
    assert!(
        codes.iter().any(|c| c == "E_AFFINE_MISSING_DROP"),
        "the non-dropping break exit must miss: {codes:?}"
    );
}

#[test]
fn t237_inner_loop_break_does_not_count_as_outer_exit() {
    let src = format!(
        "{LOOP_GROUND}Q(loop) @[trip(2)] {{\n  {ARR}  Q(2:if)(Q(1)) {{ T -> {{ Q(loop) @[trip(2)] {{ Q(arr_new)<u64, cap(4)> -> ic : Q(array)<u64,cap(4)>; Q(drop)(ic); Q(break); }} -> iw : u64; -> Q(0) }}; F -> {{ Q(drop)(la); Q(break)(Q(2)); }}; }};\n  -> Q(1)\n}} -> out : u64;\nemit receipt;\n"
    );
    let codes = gate_codes(&src);
    assert!(
        codes.iter().any(|c| c == "E_AFFINE_MISSING_DROP"),
        "inner-loop break must not waive the outer fallthrough: {codes:?}"
    );
}
