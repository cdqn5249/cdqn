//! T60: exact boolean lowering for all comparison operators. Each case
//! asserts the *computed value* (0 or 1) by using it as an array index:
//! 0 indexes the single live slot (SUCCESS), 1 goes out of bounds
//! (EXPRESSION_TOO_COMPLEX).

use qnlangc::{gates, lower, parser};
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const HEAD: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) TT : Qm[-255..255];\nQ(anchor) zz : Q(0) : TT;\nQ(type) UU : u64;\n";

const OPS: [&str; 7] = ["=", "!=", "~=", "<", "<=", ">", ">="];

/// (label, lhs declaration, rhs declaration, a<b, a==b, a>b)
const PAIRS: [(&str, &str, &str, bool, bool, bool); 8] = [
    ("small_lt", "Q(2) -> lhs : u64;\n", "Q(5) -> rhs : u64;\n", true, false, false),
    ("small_eq", "Q(5) -> lhs : u64;\n", "Q(5) -> rhs : u64;\n", false, true, false),
    ("small_gt", "Q(5) -> lhs : u64;\n", "Q(2) -> rhs : u64;\n", false, false, true),
    ("zero_eq", "Q(0) -> lhs : u64;\n", "Q(0) -> rhs : u64;\n", false, true, false),
    (
        "u64_max_gt",
        "Q(18446744073709551615) -> lhs : u64;\n",
        "Q(1) -> rhs : u64;\n",
        false,
        false,
        true,
    ),
    ("neg_lt", "-Q(5) -> lhs : TT;\n", "-Q(3) -> rhs : TT;\n", true, false, false),
    ("neg_gt", "-Q(3) -> lhs : TT;\n", "-Q(5) -> rhs : TT;\n", false, false, true),
    ("neg_vs_pos", "-Q(5) -> lhs : TT;\n", "Q(2) -> rhs : TT;\n", true, false, false),
];

fn repo_path(rel: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../..").join(rel)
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

fn outcome_of(out: &str) -> &'static str {
    if out.contains("outcome: SUCCESS") {
        "SUCCESS"
    } else if out.contains("outcome: EXPRESSION_TOO_COMPLEX") {
        "EXPRESSION_TOO_COMPLEX"
    } else {
        "OTHER"
    }
}

fn expected(op: &str, pair: &(&str, &str, &str, bool, bool, bool)) -> bool {
    let (lt, eq, gt) = (pair.3, pair.4, pair.5);
    match op {
        "=" | "~=" => eq,
        "!=" => !eq,
        "<" => lt,
        "<=" => lt || eq,
        ">" => gt,
        ">=" => gt || eq,
        _ => unreachable!(),
    }
}

#[test]
fn every_comparison_operator_returns_exact_boolean_value() {
    let qnir = repo_path("src/qnir/target/debug/qnir.exe");
    assert!(qnir.exists(), "qnir binary required for value assertions");
    let script = repo_path("src/qnir-py/qnir_ref.py");
    let py = python_cmd();
    let dir = std::env::temp_dir().join(format!("qnlangc-t60-{}-cases", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let mut checked = 0usize;
    for pair in &PAIRS {
        for op in OPS {
            let body = format!(
                "{}Q(arr_new)<u64, cap(1)> -> a : Q(array)<u64, cap(1)>;\nQ(store)(a, Q(7)) -> a1 : Q(array)<u64, cap(1)>;\n{}{}(lhs {} rhs) -> opv : u64;\nQ(arr_get)(a1, opv) -> x : u64;\nQ(drop)(a1);\nemit receipt;\n",
                HEAD, pair.1, pair.2, op
            );
            let p = parser::parse_source(&body).unwrap();
            let ds = gates::check(&p, &body);
            assert!(ds.is_empty(), "{} {} gates: {:?}", pair.0, op, ds.iter().map(|d| &d.code).collect::<Vec<_>>());
            let r = lower::lower_with_target(&p, &body, "qir-enc-4");
            assert!(r.ok, "{} {} lowering: {:?}", pair.0, op, r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());

            let cbor = dir.join(format!("{}_{}.cbor", pair.0, op.trim_matches(|c: char| !c.is_ascii_alphanumeric())));
            std::fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
            let out = Command::new(&qnir).arg("--eval-cbor").arg(&cbor).output().expect("run qnir");
            let rust = String::from_utf8_lossy(&out.stdout).to_string();
            let want = if expected(op, pair) { "EXPRESSION_TOO_COMPLEX" } else { "SUCCESS" };
            assert_eq!(
                outcome_of(&rust),
                want,
                "{} {} expected opv={} ({}), rust: {rust}",
                pair.0,
                op,
                expected(op, pair) as u8,
                want
            );

            if let Some(mut cmd) = py.as_ref().map(|_| Command::new("python")) {
                let o = cmd
                    .arg(&script)
                    .arg("--eval-cbor")
                    .arg(&cbor)
                    .output()
                    .expect("run qnir_ref.py");
                let pyout = String::from_utf8_lossy(&o.stdout).to_string();
                assert_eq!(outcome_of(&pyout), want, "{} {} python: {pyout}", pair.0, op);
                let key = |s: &str| -> Vec<String> {
                    s.lines()
                        .filter(|l| l.starts_with("B_hat") || l.starts_with("Work(E)") || l.starts_with("outcome:") || l.starts_with("n = "))
                        .map(|l| l.trim().to_string())
                        .collect()
                };
                assert_eq!(key(&rust), key(&pyout), "{} {} parity", pair.0, op);
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 56);
    let _ = std::fs::remove_dir_all(&dir);
}

// T86: Q(3:cmp)(a, b) lowers to raw trivalent OP_CMP (tag 10) `-1/0/1`,
// rng=[-1..1], bnd=1; NOT boolean-folded like `=`-family. Rust==Python
// parity under BOTH qir-enc-4 and qir-enc-5; distinct P1 per <,=,>; tuple
// operand rejects EXPRESSION_TOO_COMPLEX in both artifacts (T85 parity).
#[test]
fn q3_cmp_returns_exact_trivalent_rust_python_parity() {
    let qnir = repo_path("src/qnir/target/debug/qnir.exe");
    assert!(qnir.exists(), "qnir binary required for value assertions");
    let script = repo_path("src/qnir-py/qnir_ref.py");
    let py = python_cmd();
    let dir = std::env::temp_dir().join(format!("qnlangc-t86-{}-cases", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let ground = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(anchor) z : Q(0) : Qm[-255..255];\nQ(metric) m : eta(1,1,1);\n";
    // (label, a decl, b decl, expected raw OP_CMP out, op tag substring)
    let cases = [
        ("lt", "-Q(3) -> a : Qm[-255..255];\n", "Q(2) -> b : Qm[-255..255];\n", "-1"),
        ("eq", "Q(5) -> a : Qm[-255..255];\n", "Q(5) -> b : Qm[-255..255];\n", "0"),
        ("gt", "Q(7) -> a : Qm[-255..255];\n", "-Q(2) -> b : Qm[-255..255];\n", "1"),
    ];
    let key = |s: &str| -> Vec<String> {
        s.lines()
            .filter(|l| l.starts_with("B_hat") || l.starts_with("Work(E)") || l.starts_with("outcome:") || l.starts_with("n = ") || l.starts_with("final P1"))
            .map(|l| l.trim().to_string())
            .collect()
    };
    let p1 = |s: &str| -> String {
        s.lines().find(|l| l.starts_with("final P1")).map(|l| l.trim().to_string()).unwrap_or_default()
    };
    let parse_bhat = |s: &str| -> u64 {
        s.lines().find(|l| l.trim().starts_with("B_hat = ")).and_then(|l| l.trim().strip_prefix("B_hat = ")).and_then(|x| x.trim().parse().ok()).expect("bhat")
    };

    for target in ["qir-enc-4", "qir-enc-5"] {
        let mut p1s = Vec::new();
        for (label, adecl, bdecl, want) in cases {
            let body = format!(
                "{}{}{}Q(3:cmp)(a, b) -> out : Qm[-1..1];\nemit receipt;\n",
                ground, adecl, bdecl
            );
            let p = parser::parse_source(&body).unwrap();
            let ds = gates::check(&p, &body);
            assert!(ds.is_empty(), "{} {} gates: {:?}", label, target, ds.iter().map(|d| &d.code).collect::<Vec<_>>());
            let r = lower::lower_with_target(&p, &body, target);
            assert!(r.ok, "{} {} lowering: {:?}", label, target, r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());

            let cbor = dir.join(format!("t86_{}_{}.cbor", label, target));
            std::fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
            let out = Command::new(&qnir).arg("--eval-cbor").arg(&cbor).output().expect("run qnir");
            let rust = String::from_utf8_lossy(&out.stdout).to_string();
            assert_eq!(outcome_of(&rust), "SUCCESS", "{} {} rust: {rust}", label, target);
            assert_eq!(r.b_hat, Some(parse_bhat(&rust)), "{} {} qnlangc b_hat != qnir B_hat", label, target);
            // exact raw trivalent OP_CMP out=-1/out=0/out=1 on a CMP(10) line
            assert!(rust.contains("op=CMP(10)"), "{} {} no CMP(10): {rust}", label, target);
            assert!(
                rust.lines().any(|l| l.contains("op=CMP(10)") && l.contains(&format!("out={want}"))),
                "{} {} expected OP_CMP out={want}: {rust}", label, target
            );

            if let Some(mut cmd) = py.as_ref().map(|_| Command::new("python")) {
                let o = cmd.arg(&script).arg("--eval-cbor").arg(&cbor).output().expect("run qnir_ref.py");
                let pyout = String::from_utf8_lossy(&o.stdout).to_string();
                assert_eq!(outcome_of(&pyout), "SUCCESS", "{} {} python: {pyout}", label, target);
                assert_eq!(key(&rust), key(&pyout), "{} {} Rust/Python parity", label, target);
                assert!(pyout.lines().any(|l| l.contains("op=CMP(10)") && l.contains(&format!("out={want}"))), "{} {} python OP_CMP out={want}: {pyout}", label, target);
                assert_eq!(p1(&rust), p1(&pyout), "{} {} P1 parity", label, target);
            }
            p1s.push(p1(&rust));
        }
        let before = p1s.len();
        p1s.sort();
        p1s.dedup();
        assert_eq!(p1s.len(), before, "Q(3:cmp) <,=,> distinct P1 ({target})");

        // non-integer tuple operand: EXPRESSION_TOO_COMPLEX in BOTH artifacts.
        let tup = format!(
            "{}Q(type) P : Q(tuple)<Qm[-255..255],Qm[-255..255]>;\nQ(2:cons)(Q(1), Q(2)) -> pa : P;\nQ(3:cmp)(pa, pa) -> out : Qm[-1..1];\nemit receipt;\n",
            ground
        );
        let p = parser::parse_source(&tup).unwrap();
        let ds = gates::check(&p, &tup);
        assert!(ds.is_empty(), "tuple {} gates: {:?}", target, ds.iter().map(|d| &d.code).collect::<Vec<_>>());
        let r = lower::lower_with_target(&p, &tup, target);
        assert!(r.ok, "tuple {} lowering: {:?}", target, r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
        let cbor = dir.join(format!("t86_tuple_{}.cbor", target));
        std::fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
        let out = Command::new(&qnir).arg("--eval-cbor").arg(&cbor).output().expect("run qnir");
        let rust = String::from_utf8_lossy(&out.stdout).to_string();
        assert_eq!(outcome_of(&rust), "EXPRESSION_TOO_COMPLEX", "tuple {} rust: {rust}", target);
        assert!(!rust.contains("TypeError"), "tuple {} rust no TypeError: {rust}", target);
        if let Some(mut cmd) = py.as_ref().map(|_| Command::new("python")) {
            let o = cmd.arg(&script).arg("--eval-cbor").arg(&cbor).output().expect("run qnir_ref.py");
            let pyout = String::from_utf8_lossy(&o.stdout).to_string();
            assert_eq!(outcome_of(&pyout), "EXPRESSION_TOO_COMPLEX", "tuple {} python: {pyout}", target);
            assert!(!pyout.contains("TypeError"), "tuple {} python no TypeError: {pyout}", target);
            assert!(!pyout.contains("EVAL_FAIL"), "tuple {} python no crash: {pyout}", target);
            assert_eq!(key(&rust), key(&pyout), "tuple {} Rust/Python parity", target);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}