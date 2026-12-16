//! T238: additive/multiplicative bypass elision in lower Binary emission.
//! `A + Q(0)`, `Q(0) + A`, `A * Q(1)`, `Q(1) * A` with a statically known
//! identity operand emit no binary op (the operand ref is the result);
//! non-identity controls still emit the op. Results execute with
//! Rust/Python parity and elided B_hat is strictly below the control's.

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
fn ground() -> String {
    "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n".to_string()
}
fn prog(expr: &str) -> String {
    format!("{}Q(7) -> a : u64;\n{expr} -> r : u64;\nemit receipt;\n", ground())
}
fn parse_bhat(out: &str) -> u64 {
    for l in out.lines() {
        if let Some(rest) = l.trim().strip_prefix("B_hat = ") {
            return rest.trim().parse().expect("bhat");
        }
    }
    panic!("no B_hat in {out}");
}
fn parse_p1(out: &str) -> String {
    for l in out.lines() {
        if let Some(rest) = l.trim().strip_prefix("final P1 = ") {
            let v: String = rest.trim().chars().take_while(|c| !c.is_whitespace()).collect();
            if !v.is_empty() {
                return v;
            }
        }
    }
    panic!("no final P1 in {out}");
}

/// Lower + execute on both artifacts; returns (b_hat of lower, P1 of qnir runs).
fn run_case(src: &str, tag: &str) -> (u64, String) {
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
    let dir = std::env::temp_dir().join(format!("qn_t238_{tag}_{}", std::process::id()));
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
    let (rb, pb) = (parse_bhat(&rust), parse_p1(&rust));
    assert_eq!(rb, r.b_hat.unwrap(), "{tag} B_hat parity");
    assert_eq!(pb, parse_p1(&py), "{tag} P1 parity");
    let _ = fs::remove_dir_all(&dir);
    (rb, pb)
}

#[test]
fn t238_add_zero_and_mul_one_elide() {
    // Control computes the same value (7) without an identity shape:
    // `a - Q(0)` always emits SUB + CONST. Every elided form reduces to
    // exactly the operand emission, so all four commit identical P1 (the
    // final-state commitment of the same emitted sequence) at strictly
    // less B_hat than the control.
    let (control_bhat, _control_p1) = run_case(&prog("a - Q(0)"), "control_sub0");
    let mut elided_p1: Option<String> = None;
    for (expr, tag) in [
        ("a + Q(0)", "add_zero_r"),
        ("Q(0) + a", "add_zero_l"),
        ("a * Q(1)", "mul_one_r"),
        ("Q(1) * a", "mul_one_l"),
    ] {
        let (bhat, p1) = run_case(&prog(expr), tag);
        match &elided_p1 {
            None => elided_p1 = Some(p1.clone()),
            Some(first) => assert_eq!(&p1, first, "{tag} must commit the elided operand emission"),
        }
        assert!(
            bhat < control_bhat,
            "{tag} must elide the identity op: elided B_hat {bhat} !< control {control_bhat}"
        );
    }
}

#[test]
fn t238_non_identity_ops_still_emit() {
    let (bhat, p1) = run_case(&prog("a + Q(1)"), "add_one");
    // a + Q(1) is not an identity: the ADD must be emitted, so its B_hat
    // matches the a + Q(2) shape (same instruction count) and commits a
    // different P1 than a + Q(2).
    let (control_bhat, control_p1) = run_case(&prog("a + Q(2)"), "control_add2b");
    assert_eq!(bhat, control_bhat, "non-identity ADD must still emit (same shape as control)");
    assert_ne!(p1, control_p1, "different operands must commit different P1");
}
