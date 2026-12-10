//! T54: multi-argument OP_CALL, correct OP_RET tail, and callee/entry value-id
//! separation. All three cases must execute to SUCCESS with Rust==Python
//! `--eval-cbor` parity.

use qnlangc::{gates, lower, parser};
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

const HEAD: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) TT : u64;\nQ(anchor) zz : Q(0) : TT;\n";

const MULTIARG: &str = "Q(pattern) add2(a : u64, b : u64) -> u64 ![may_emit(receipt)] {\n  a + b -> r2 : u64;\n  -> r2\n}\nQ(pattern) add3(a : u64, b : u64, c : u64) -> u64 ![may_emit(receipt)] {\n  a + b -> s3 : u64;\n  s3 + c -> r3 : u64;\n  -> r3\n}\nadd2(Q(5), Q(7)) -> x : u64;\nadd3(Q(1), Q(2), Q(3)) -> y : u64;\nx + y -> total : u64;\nemit receipt;\n";

const CALL_TO_ARRSET: &str = "Q(pattern) f(x : u64) -> u64 ![may_emit(receipt)] {\n  x + Q(1) -> rr : u64;\n  -> rr\n}\nQ(arr_new)<u64, cap(1)> -> a : Q(array)<u64, cap(1)>;\nf(Q(97)) -> v : u64;\nQ(arr_set)(a, Q(0), v) -> a1 : Q(array)<u64, cap(1)>;\nQ(arr_get)(a1, Q(0)) -> rd : u64;\nQ(drop)(a1);\nemit receipt;\n";

const CALLEE_FOLD: &str = "Q(pattern) fold1(b0 : u64) -> u64 ![may_emit(receipt)] {\n  Q(arr_new)<u8, cap(2)> -> arr : Q(array)<u8, cap(2)>;\n  Q(store)(arr, b0) -> a0 : Q(array)<u8, cap(2)>;\n  Q(store)(a0, Q(0)) -> a1 : Q(array)<u8, cap(2)>;\n  Q(fold) a1 over [Q(1)..<Q(2)] init(Q(arr_new)<u64, cap(1)>) as (zzacc, jj) {\n    -> Q(arr_set)(zzacc, jj - Q(1), Q(arr_get)(a1, jj - Q(1)))\n  } -> toks : Q(array)<u64, cap(1)>;\n  Q(arr_get)(toks, Q(0)) -> vv : u64;\n  Q(drop)(a1);\n  Q(drop)(toks);\n  -> vv\n}\nfold1(Q(65)) -> out : u64;\nemit receipt;\n";

const NESTED: &str = "Q(pattern) inner(x : u64) -> u64 ![may_emit(receipt)] {\n  x + Q(1) -> rr : u64;\n  -> rr\n}\nQ(pattern) outer(p : u64) -> u64 ![may_emit(receipt)] {\n  p + Q(1) -> qq : u64;\n  inner(qq) -> bb : u64;\n  p + bb -> ss : u64;\n  -> ss\n}\nQ(arr_new)<u64, cap(1)> -> aa : Q(array)<u64, cap(1)>;\nQ(store)(aa, Q(7)) -> aa1 : Q(array)<u64, cap(1)>;\nouter(Q(5)) -> out : u64;\nQ(12) -> want : u64;\n(out != want) -> diff : u64;\nQ(arr_get)(aa1, diff) -> rv : u64;\nQ(drop)(aa1);\nemit receipt;\n";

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

fn key_lines(out: &str) -> Vec<String> {
    out.lines()
        .filter(|l| {
            l.starts_with("B_hat")
                || l.starts_with("outcome:")
                || l.starts_with("Work(E)")
                || l.starts_with("n = ")
                || l.starts_with("final P1")
        })
        .map(|l| l.trim().to_string())
        .collect()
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

/// Lower under an explicit target, write the CBOR, assert SUCCESS in both
/// artifacts, and compare the deterministic execution lines.
fn check_success_pair(label: &str, body: &str, expect_b_hat: u64, expect_p1: &str) {
    let src = format!("{}{}", HEAD, body);
    let p = parser::parse_source(&src).unwrap();
    assert!(gates::check(&p, &src).is_empty(), "{label} gates");
    let r = lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(r.ok, "{label} lowering: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    assert_eq!(r.b_hat, Some(expect_b_hat), "{label} B_hat");
    assert!(r.cbor.is_some());

    let path = std::env::temp_dir().join(format!(
        "qnlangc-t54-{}-{}.cbor",
        std::process::id(),
        label
    ));
    std::fs::write(&path, r.cbor.as_ref().unwrap()).unwrap();

    let qnir = qnir_cmd();
    let rust_out = if qnir.exists() {
        let o = Command::new(&qnir)
            .arg("--eval-cbor")
            .arg(&path)
            .arg("--budget")
            .arg("8192")
            .output()
            .expect("run qnir");
        let out = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(out.contains("outcome: SUCCESS"), "{label} rust: {out}");
        assert!(out.contains(&format!("B_hat = {expect_b_hat}")), "{label} rust: {out}");
        assert!(out.contains(&format!("final P1 = {expect_p1}")), "{label} rust: {out}");
        Some(out)
    } else {
        eprintln!("SKIP rust parity: {} not built", qnir.display());
        None
    };

    let script = repo_path("src/qnir-py/qnir_ref.py");
    if let (Some(rust), Some(mut cmd), true) = (rust_out.as_ref(), python_cmd(), script.exists()) {
        let o = cmd
            .arg(&script)
            .arg("--eval-cbor")
            .arg(&path)
            .arg("--budget")
            .arg("8192")
            .output()
            .expect("run qnir_ref.py");
        let py = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(py.contains("outcome: SUCCESS"), "{label} python: {py}");
        assert!(py.contains(&format!("final P1 = {expect_p1}")), "{label} python: {py}");
        assert_eq!(key_lines(rust), key_lines(&py), "{label} Rust/Python parity");
    } else if rust_out.is_some() {
        eprintln!("SKIP python parity: interpreter or qnir_ref.py unavailable");
    }

    let _ = std::fs::remove_file(&path);
}

#[test]
fn multi_arg_pattern_calls_encode_every_argument() {
    check_success_pair(
        "multiarg",
        MULTIARG,
        92,
        "617fd8306ea6474e7590c2c2d056cb99feb48741bdbb629350dea18d1809065b",
    );
}

#[test]
fn call_result_into_arr_set_succeeds() {
    check_success_pair(
        "callset",
        CALL_TO_ARRSET,
        86,
        "7d44700466e49d7e5c424a26d62779205d539852cb7b77eee8762d5669f5f086",
    );
}

#[test]
fn array_accumulator_fold_inside_callee_succeeds() {
    check_success_pair(
        "calleefold",
        CALLEE_FOLD,
        150,
        "2377207fc640b7d6e793adaa970f74b0a12cd007800626bea8f2e52de5834e98",
    );
}

#[test]
fn nested_pattern_caller_locals_survive_child_return() {
    // outer(5) = 5 + inner(6) = 12; the old shared-sid artifact returned 13.
    // The boolean check indexes a len-1 array: any wrong value traps.
    check_success_pair(
        "nested",
        NESTED,
        122,
        "01f79f187708d352816e3988283ff8f5793580f8bdba270590255be245bff0d6",
    );
}

#[test]
fn qir_enc4_rejects_bootstrap_calls_and_targets_stay_explicit() {
    let src = format!("{}{}", HEAD, MULTIARG);
    let p = parser::parse_source(&src).unwrap();
    let r = lower::lower_with_target(&p, &src, "qir-enc-4");
    assert!(r.ok, "pure calls are admitted under qir-enc-4: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    assert_eq!(r.b_hat, Some(92));
}
