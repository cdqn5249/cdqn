//! T211: per-exit LoopExit affine reconciliation. A container first
//! declared inside a loop body is admissible iff it is consumed on
//! EVERY reachable exit — each `Q(break)` snapshot and the
//! fallthrough/latch path (unless the body ends in an unconditional
//! direct break) — superseding the T198 v1 blanket ban. Break-
//! terminated branch arms do not flow to their join. Positives execute
//! with Rust/Python parity; negatives assert exact affine codes.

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
fn parse_bhat(out: &str) -> u64 {
    for l in out.lines() {
        if let Some(rest) = l.trim().strip_prefix("B_hat = ") {
            return rest.trim().parse().expect("bhat");
        }
    }
    panic!("no B_hat in {out}");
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
    let dir = std::env::temp_dir().join(format!("qn_t211_{tag}_{}", std::process::id()));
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
    assert_eq!(r.b_hat, Some(parse_bhat(&rust)), "{tag} B_hat parity");
    let py = python_cmd().map(|mut c| run(&mut c)).expect("python/qnir-py required");
    assert!(py.contains("outcome: SUCCESS"), "{tag} python:\n{py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "{tag} Rust/Python parity");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn t211_both_arms_drop_before_exit_admitted() {
    let src = format!(
        "{LOOP_GROUND}Q(loop) @[trip(3)] {{\n  {ARR}  Q(2:if)(Q(1)) {{ T -> {{ Q(drop)(la); Q(break)(Q(1)); }}; F -> {{ Q(drop)(la); -> Q(0) }}; }};\n  -> Q(1)\n}} -> out : u64;\nemit receipt;\n"
    );
    eval_parity(&src, "both_arms");
}

#[test]
fn t211_break_arm_drop_and_latch_drop_admitted() {
    let src = format!(
        "{LOOP_GROUND}Q(loop) @[trip(3)] {{\n  {ARR}  Q(2:if)(Q(1)) {{ T -> {{ Q(drop)(la); Q(break)(Q(1)); }}; F -> {{ -> Q(0) }}; }};\n  Q(drop)(la);\n  -> Q(1)\n}} -> out : u64;\nemit receipt;\n"
    );
    eval_parity(&src, "break_and_latch");
}

#[test]
fn t211_unconditional_direct_break_admitted() {
    let src = format!(
        "{LOOP_GROUND}Q(loop) @[trip(3)] {{\n  {ARR}  Q(drop)(la);\n  Q(break);\n}};\nemit receipt;\n"
    );
    eval_parity(&src, "unconditional");
}

#[test]
fn t211_nested_loop_inner_break_admitted() {
    let src = format!(
        "{LOOP_GROUND}Q(loop) @[trip(2)] {{\n  Q(arr_new)<u64, cap(4)> -> oc : Q(array)<u64,cap(4)>;\n  Q(loop) @[trip(2)] {{\n    Q(arr_new)<u64, cap(4)> -> ic : Q(array)<u64,cap(4)>;\n    Q(drop)(ic);\n    Q(2:if)(Q(1)) {{ T -> {{ Q(break)(Q(1)); }}; F -> {{ -> Q(0) }}; }};\n    -> Q(1)\n  }} -> iw : u64;\n  Q(drop)(oc);\n  -> Q(2)\n}} -> out : u64;\nemit receipt;\n"
    );
    eval_parity(&src, "nested");
}

#[test]
fn t211_break_before_drop_missing_on_break_exit() {
    let src = format!(
        "{LOOP_GROUND}Q(loop) @[trip(3)] {{\n  {ARR}  Q(2:if)(Q(1)) {{ T -> {{ Q(break)(Q(1)); }}; F -> {{ -> Q(0) }}; }};\n  Q(drop)(la);\n  -> Q(1)\n}} -> out : u64;\nemit receipt;\n"
    );
    let codes = gate_codes(&src);
    assert!(
        codes.iter().any(|c| c == "E_AFFINE_MISSING_DROP"),
        "break before drop must miss on the break exit: {codes:?}"
    );
}

#[test]
fn t211_drop_only_on_break_path_missing_on_latch() {
    let src = format!(
        "{LOOP_GROUND}Q(loop) @[trip(3)] {{\n  {ARR}  Q(2:if)(Q(1)) {{ T -> {{ Q(drop)(la); Q(break)(Q(1)); }}; F -> {{ -> Q(0) }}; }};\n  -> Q(1)\n}} -> out : u64;\nemit receipt;\n"
    );
    let codes = gate_codes(&src);
    assert!(
        codes.iter().any(|c| c == "E_AFFINE_MISSING_DROP"),
        "drop only on break path must miss on the latch path: {codes:?}"
    );
}

#[test]
fn t211_double_drop_before_and_in_break_arm() {
    let src = format!(
        "{LOOP_GROUND}Q(loop) @[trip(3)] {{\n  {ARR}  Q(drop)(la);\n  Q(2:if)(Q(1)) {{ T -> {{ Q(drop)(la); Q(break)(Q(1)); }}; F -> {{ -> Q(0) }}; }};\n  -> Q(1)\n}} -> out : u64;\nemit receipt;\n"
    );
    let codes = gate_codes(&src);
    assert!(
        codes.iter().any(|c| c == "E_AFFINE_DOUBLE_CONSUME"),
        "second drop in break arm must double-consume: {codes:?}"
    );
}

#[test]
fn t211_outer_container_inside_loop_still_captured() {
    let src = format!(
        "{LOOP_GROUND}{ARR}Q(loop) @[trip(3)] {{\n  Q(drop)(la);\n  Q(2:if)(Q(1)) {{ T -> {{ Q(break)(Q(1)); }}; F -> {{ -> Q(0) }}; }};\n  -> Q(1)\n}} -> out : u64;\nemit receipt;\n"
    );
    let codes = gate_codes(&src);
    assert!(
        codes.iter().any(|c| c == "E_AFFINE_DOUBLE_CONSUME"),
        "outer container consumed in loop body must stay rejected (T182 capture): {codes:?}"
    );
}
