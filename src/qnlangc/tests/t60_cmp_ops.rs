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

fn qnir_cmd() -> PathBuf {
    let rel = repo_path("src/qnir/target/release/qnir.exe");
    if rel.exists() { return rel; }
    let dbg = repo_path("src/qnir/target/debug/qnir.exe");
    if dbg.exists() { return dbg; }
    repo_path("src/qnir/target/release/qnir")
}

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
    let qnir = qnir_cmd();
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
    let qnir = qnir_cmd();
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

// T87/T108: Q(4:zoom_cmp)(a, b) lowers to raw trivalent OP_CMP (tag 10)
// `-1/0/1`, rng=[-1..1], bnd=1, same as Q(3:cmp)/emit_signed_cmp; QnIR
// Exec::Cmp Zoom branch + cmp_under_n (minimal-zoom N) handles Value::Zoom /
// Value::Int. T108 fixes the previously dead `frozen_zoom` matcher (the AST is
// `call(zoom, al, z_min)`, not `zoom(al, z_min)`) and lowers `zoom(al, z_min)`
// as N(q, -z_min) within the frozen ZOOM contract: exponent 0 is emitted as a
// plain integer, a positive mantissa with non-zero exponent as ZOOM(m, z), and
// a negative mantissa with non-zero exponent fails closed (src/qnir/src/
// value.rs:181-186 admits only a non-negative ZOOM mantissa).
// Rust==Python parity under BOTH qir-enc-4 and qir-enc-5; distinct P1 per
// <,=,>; tuple rejects EXPRESSION_TOO_COMPLEX in both artifacts (T85). No
// src/qnir* change.
#[test]
fn q4_zoom_cmp_returns_exact_trivalent_rust_python_parity() {
    let qnir = qnir_cmd();
    assert!(qnir.exists(), "qnir binary required for value assertions");
    let script = repo_path("src/qnir-py/qnir_ref.py");
    let py = python_cmd();
    let dir = std::env::temp_dir().join(format!("qnlangc-t87-{}-cases", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let ground = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : Qm[-255..255];\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
    // (label, setup, aexpr, bexpr, expected raw OP_CMP out, trivalent-tag)
    let cases = [
        // 1. two Value::Zoom/Int with equal mantissas -> out=0
        ("zoom_zoom", "Q(1) -> a : T;\nQ(1) -> b : T;\nzoom(a, z_min) -> za : T;\nzoom(b, z_min) -> zb : T;\n", "za", "zb", "0"),
        // 2. mixed zoomed + integer, all three trivalent outcomes
        ("zoom_int_lt", "Q(1) -> a : T;\nzoom(a, z_min) -> za : T;\n", "za", "Q(2)", "-1"),
        ("zoom_int_eq", "Q(1) -> a : T;\nzoom(a, z_min) -> za : T;\n", "za", "Q(1)", "0"),
        ("zoom_int_gt", "Q(1) -> a : T;\nzoom(a, z_min) -> za : T;\n", "za", "Q(0)", "1"),
        // T108: N(q, 0) preserves the mantissa. Under the old m=0 these were +1 / -1.
        ("zoom_mantissa_neg_z0", "", "zoom(-Q(3), Q(0))", "-Q(3)", "0"),
        ("zoom_mantissa_six", "", "zoom(Q(6), z_min)", "Q(6)", "0"),
        // 3. two Value::Int
        ("int_int_lt", "", "-Q(2)", "Q(3)", "-1"),
        ("int_int_gt", "", "Q(4)", "-Q(1)", "1"),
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
        let mut p1_lt = Vec::new();
        let mut p1_eq = Vec::new();
        let mut p1_gt = Vec::new();
        for (label, setup, aexpr, bexpr, want) in cases {
            let body = format!(
                "{}{}Q(4:zoom_cmp)({}, {}) -> out : Qm[-1..1];\nemit receipt;\n",
                ground, setup, aexpr, bexpr
            );
            let p = parser::parse_source(&body).unwrap();
            let ds = gates::check(&p, &body);
            assert!(ds.is_empty(), "{} {} gates: {:?}", label, target, ds.iter().map(|d| &d.code).collect::<Vec<_>>());
            let r = lower::lower_with_target(&p, &body, target);
            assert!(r.ok, "{} {} lowering: {:?}", label, target, r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());

            let cbor = dir.join(format!("t87_{}_{}.cbor", label, target));
            std::fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
            let out = Command::new(&qnir).arg("--eval-cbor").arg(&cbor).output().expect("run qnir");
            let rust = String::from_utf8_lossy(&out.stdout).to_string();
            assert_eq!(outcome_of(&rust), "SUCCESS", "{} {} rust: {rust}", label, target);
            assert_eq!(r.b_hat, Some(parse_bhat(&rust)), "{} {} qnlangc b_hat != qnir B_hat", label, target);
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
            match want {
                "-1" => p1_lt.push(p1(&rust)),
                "0" => p1_eq.push(p1(&rust)),
                _ => p1_gt.push(p1(&rust)),
            }
        }
        // distinct P1 across `<`, `=`, `>`.
        assert!(!p1_lt.is_empty() && !p1_eq.is_empty() && !p1_gt.is_empty(), "Q(4:zoom_cmp) coverage ({target})");
        let lt = p1_lt[0].clone();
        let eq = p1_eq[0].clone();
        let gt = p1_gt[0].clone();
        assert!(lt != eq && eq != gt && lt != gt, "Q(4:zoom_cmp) <,=,> distinct P1 ({target})");

        // T108: a negative mantissa with a non-zero exponent has no ZOOM form
        // under qir-enc-4/5 (value.rs:181-186 demands a non-negative mantissa),
        // so lowering fails closed instead of emitting an undecodable envelope.
        let bad = format!("{}zoom(-Q(3), Q(1)) -> zneg : T;\nemit receipt;\n", ground);
        let p = parser::parse_source(&bad).unwrap();
        let r = lower::lower_with_target(&p, &bad, target);
        assert!(!r.ok, "negative zoom mantissa with z != 0 must fail closed ({target})");
        assert!(
            r.diagnostics.iter().any(|d| d.code == "E_LOWERING_AMBIGUOUS"),
            "E_LOWERING_AMBIGUOUS expected ({target}): {:?}",
            r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>()
        );

        // 4. non-integer tuple operand: EXPRESSION_TOO_COMPLEX in BOTH artifacts.
        let tup = format!(
            "{}Q(type) P : Q(tuple)<T,T>;\nQ(2:cons)(Q(1), Q(2)) -> pa : P;\nQ(4:zoom_cmp)(pa, pa) -> out : Qm[-1..1];\nemit receipt;\n",
            ground
        );
        let p = parser::parse_source(&tup).unwrap();
        let ds = gates::check(&p, &tup);
        assert!(ds.is_empty(), "tuple {} gates: {:?}", target, ds.iter().map(|d| &d.code).collect::<Vec<_>>());
        let r = lower::lower_with_target(&p, &tup, target);
        assert!(r.ok, "tuple {} lowering: {:?}", target, r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
        let cbor = dir.join(format!("t87_tuple_{}.cbor", target));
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

// T160: direct scalar value assertions. The index-outcome test above cannot
// distinguish -1 from 1 (both go out of bounds at ARR_GET), which hid the
// `emit_bool_sub_const` operand order bug (`=`/`<`/`>` true yielded -1).
// Here the comparison result is bound, summed with Q(0), and read back as
// the final trace scalar: true must be exactly 1, false exactly 0, in both
// artifacts with SUCCESS.
#[test]
fn every_comparison_operator_returns_exact_zero_or_one_value() {
    let qnir = qnir_cmd();
    assert!(qnir.exists(), "qnir binary required for value assertions");
    let script = repo_path("src/qnir-py/qnir_ref.py");
    let py = python_cmd();
    let dir = std::env::temp_dir().join(format!("qnlangc-t160-{}-values", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    fn last_scalar(out: &str) -> Option<i128> {
        let mut last = None;
        for line in out.lines() {
            if !line.starts_with("trace[") {
                continue;
            }
            if let Some(pos) = line.find(" out=") {
                let val = line[pos + 5..].split_whitespace().next().unwrap_or("");
                if let Ok(n) = val.parse::<i128>() {
                    last = Some(n);
                }
            }
        }
        last
    }

    let pairs: [(i64, i64); 4] = [(1, 1), (1, 2), (2, 1), (0, 0)];
    let mut checked = 0usize;
    for (a, b) in pairs {
        for op in OPS {
            let body = format!(
                "{}Q({}) -> lhs : u64;\nQ({}) -> rhs : u64;\n(lhs {} rhs) -> outv : u64;\noutv + Q(0) -> total : u64;\nemit receipt;\n",
                HEAD, a, b, op
            );
            let p = parser::parse_source(&body).unwrap();
            let ds = gates::check(&p, &body);
            assert!(ds.is_empty(), "{a} {op} {b} gates: {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());
            let r = lower::lower_with_target(&p, &body, "qir-enc-4");
            assert!(r.ok, "{a} {op} {b} lowering: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());

            let want = match op {
                "=" | "~=" => i128::from(a == b),
                "!=" => i128::from(a != b),
                "<" => i128::from(a < b),
                "<=" => i128::from(a <= b),
                ">" => i128::from(a > b),
                ">=" => i128::from(a >= b),
                _ => unreachable!(),
            };
            let cbor = dir.join(format!("v_{a}_{b}_{}.cbor", op.trim_matches(|c: char| !c.is_ascii_alphanumeric())));
            std::fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
            let out = Command::new(&qnir).arg("--eval-cbor").arg(&cbor).output().expect("run qnir");
            let rust = String::from_utf8_lossy(&out.stdout).to_string();
            assert_eq!(outcome_of(&rust), "SUCCESS", "{a} {op} {b} rust: {rust}");
            assert_eq!(last_scalar(&rust), Some(want), "{a} {op} {b} rust value: {rust}");

            if let Some(mut cmd) = py.as_ref().map(|_| Command::new("python")) {
                let o = cmd
                    .arg(&script)
                    .arg("--eval-cbor")
                    .arg(&cbor)
                    .output()
                    .expect("run qnir_ref.py");
                let pyout = String::from_utf8_lossy(&o.stdout).to_string();
                assert_eq!(outcome_of(&pyout), "SUCCESS", "{a} {op} {b} python: {pyout}");
                assert_eq!(last_scalar(&pyout), Some(want), "{a} {op} {b} python value: {pyout}");
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 28);
    let _ = std::fs::remove_dir_all(&dir);
}
