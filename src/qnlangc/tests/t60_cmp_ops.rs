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
