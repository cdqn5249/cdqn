//! T208: `may_emit` lowers to a bool `CONST 1` (4 U) after evaluating its
//! operand, and `Q(drop)` is rejected in value position at gates (its
//! result is `!`) while statement-position drops admit cleanly in both
//! the `Q(drop)(c)` built-in form and the plain `drop(c)` generic form
//! (the affine consume switch now matches the effective callee name).
//! Executable `may_emit` cases assert SUCCESS with the T branch of a
//! `Q(2:if)` taken, lower `B_hat` == QnIR `B_hat`, and Rust/Python parity.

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
fn run_qnir(cbor: &PathBuf) -> String {
    let o = Command::new(qnir_cmd())
        .arg("--eval-cbor")
        .arg(cbor)
        .arg("--budget")
        .arg("200000")
        .output()
        .expect("qnir");
    let mut s = String::from_utf8_lossy(&o.stdout).to_string();
    if !o.stderr.is_empty() {
        s.push_str("\nSTDERR:\n");
        s.push_str(&String::from_utf8_lossy(&o.stderr));
    }
    s
}
fn run_py(cbor: &PathBuf) -> Option<String> {
    let mut cmd = python_cmd()?;
    let o = cmd
        .arg("--eval-cbor")
        .arg(cbor)
        .arg("--budget")
        .arg("200000")
        .output()
        .expect("py");
    Some(String::from_utf8_lossy(&o.stdout).to_string())
}

const GROUND: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
const ARR: &str = "Q(arr_new)<u64, cap(4)> -> a : Q(array)<u64,cap(4)>;\nQ(store)(a, Q(1)) -> a1 : Q(array)<u64,cap(4)>;\n";

fn gate_codes(src: &str) -> Vec<String> {
    let p = parser::parse_source(src).expect("parse");
    gates::check(&p, src).iter().map(|d| d.code.clone()).collect()
}

fn lower_clean(src: &str) -> lower::LowerResult {
    let p = parser::parse_source(src).expect("parse");
    let diags = gates::check(&p, src);
    assert!(
        diags.is_empty(),
        "gates: {:?}",
        diags.iter().map(|d| (&d.code, &d.short, &d.actual)).collect::<Vec<_>>()
    );
    let r = lower::lower_with_target(&p, src, "qir-enc-5");
    assert!(
        r.ok,
        "lower: {:?}",
        r.diagnostics.iter().map(|d| (&d.code, &d.actual)).collect::<Vec<_>>()
    );
    r
}

/// Executes `src` on both QnIR artifacts; returns the Rust trace.
fn eval_parity(src: &str, tag: &str) -> String {
    let r = lower_clean(src);
    let dir = std::env::temp_dir().join(format!("qn_t208_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let rust = run_qnir(&cbor);
    assert!(rust.contains("outcome: SUCCESS"), "rust {tag}:\n{rust}");
    assert_eq!(
        r.b_hat,
        Some(parse_bhat(&rust)),
        "qnlangc b_hat {:?} != qnir B_hat ({tag})",
        r.b_hat
    );
    let py = run_py(&cbor).expect("python/qnir-py required for strict parity");
    assert!(py.contains("outcome: SUCCESS"), "python {tag}:\n{py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python parity {tag}");
    let _ = fs::remove_dir_all(&dir);
    rust
}

#[test]
fn t208_may_emit_lowers_bool_const_executing() {
    // Pre-T208 `ok` aliased the operand: Q(0) took the F branch, Q(42)
    // only accidentally matched. Both now authorize (bool 1) and take T (7).
    for (lit, tag) in [("Q(0)", "zero"), ("Q(42)", "fortytwo")] {
        let src = format!(
            "{GROUND}may_emit({lit}, receipt) -> ok : bool;\nQ(2:if)(ok) {{ T -> {{ -> Q(7) }}; F -> {{ -> Q(9) }}; }} -> out : u64;\nemit receipt;\n"
        );
        let trace = eval_parity(&src, tag);
        assert!(
            trace.lines().any(|l| l.contains("out=7") && !l.contains("out=77")),
            "{lit} must take the T branch (out=7):\n{trace}"
        );
        assert!(!trace.contains(" out=9 "), "{lit} must not take the F branch:\n{trace}");
        assert!(!trace.contains(" out=9\n"), "{lit} must not take the F branch:\n{trace}");
    }
}

#[test]
fn t208_may_emit_bhat_is_bare_operand_plus_four() {
    let bare = lower_clean(&format!("{GROUND}Q(0) -> ok : bool;\nemit receipt;\n"));
    let wrapped = lower_clean(&format!("{GROUND}may_emit(Q(0), receipt) -> ok : bool;\nemit receipt;\n"));
    assert_eq!(
        wrapped.b_hat.unwrap() - bare.b_hat.unwrap(),
        4,
        "may_emit adds exactly the bool CONST charge (bare {:?}, wrapped {:?})",
        bare.b_hat,
        wrapped.b_hat
    );
    assert_ne!(wrapped.cbor, bare.cbor, "may_emit envelope must differ from the operand's");
}

#[test]
fn t208_drop_value_position_rejected() {
    let cases: Vec<String> = vec![
        format!("{GROUND}{ARR}Q(drop)(a1) -> x : u64;\nemit receipt;\n"),
        format!("{GROUND}{ARR}Q(drop)(a1) + Q(1) -> y : u64;\nemit receipt;\n"),
        format!("{GROUND}{ARR}Q(2:cons)(Q(drop)(a1), Q(1)) -> p : Q(tuple)<u64, u64>;\nemit receipt;\n"),
        format!("{GROUND}Q(pattern) f(a : Q(array)<u64,cap(4)>) -> u64 ![may_emit(receipt)] {{\n  -> Q(drop)(a)\n}}\n"),
        format!("{GROUND}{ARR}drop(a1) -> x : u64;\nemit receipt;\n"),
    ];
    for (i, src) in cases.iter().enumerate() {
        let codes = gate_codes(src);
        assert!(
            codes.iter().any(|c| c == "E_LOWERING_AMBIGUOUS"),
            "case {i} must reject Q(drop) in value position: {codes:?}\n{src}"
        );
    }
}

#[test]
fn t208_drop_statement_position_admitted() {
    // Top-level built-in form.
    let top = format!("{GROUND}{ARR}Q(drop)(a1);\nemit receipt;\n");
    assert!(gate_codes(&top).is_empty(), "top stmt gates: {:?}", gate_codes(&top));
    lower_clean(&top);
    // Block-body built-in form inside a pattern.
    let block = format!(
        "{GROUND}Q(pattern) f(a : Q(array)<u64,cap(4)>) -> u64 ![may_emit(receipt)] {{\n  Q(drop)(a);\n  -> Q(1)\n}}\n"
    );
    assert!(gate_codes(&block).is_empty(), "block stmt gates: {:?}", gate_codes(&block));
    lower_clean(&block);
    // Plain generic form consumes its container (effective-name fix).
    let plain = format!("{GROUND}{ARR}drop(a1);\nemit receipt;\n");
    assert!(gate_codes(&plain).is_empty(), "plain drop gates: {:?}", gate_codes(&plain));
    lower_clean(&plain);
}

#[test]
fn t208_plain_drop_double_consume_rejected() {
    let src = format!("{GROUND}{ARR}drop(a1);\ndrop(a1);\nemit receipt;\n");
    let codes = gate_codes(&src);
    assert!(
        codes.iter().any(|c| c == "E_AFFINE_DOUBLE_CONSUME"),
        "second plain drop must double-consume: {codes:?}"
    );
}
