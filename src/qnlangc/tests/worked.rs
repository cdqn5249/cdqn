//! Real tests against the reconciled §4 EBNF: one strict parser, full gates.

use qnlangc::{diag::Diag, gates, lower, parser};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn fx(name: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{}.qnl", env!("CARGO_MANIFEST_DIR"), name)).unwrap()
}

fn repo(rel: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../..").join(rel)
}

fn qnir_cmd() -> PathBuf {
    let rel = repo("src/qnir/target/release/qnir.exe");
    if rel.exists() {
        return rel;
    }
    let dbg = repo("src/qnir/target/debug/qnir.exe");
    if dbg.exists() {
        return dbg;
    }
    repo("src/qnir/target/release/qnir")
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
            return rest.trim().to_string();
        }
    }
    panic!("no final P1 in {out}");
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
    let script = repo("src/qnir-py/qnir_ref.py");
    let mut cmd = python_cmd()?;
    if !script.exists() {
        return None;
    }
    let o = cmd
        .arg(&script)
        .arg("--eval-cbor")
        .arg(cbor)
        .arg("--budget")
        .arg("200000")
        .output()
        .expect("py");
    Some(String::from_utf8_lossy(&o.stdout).to_string())
}

fn lower_src(src: &str, target: &str) -> qnlangc::lower::LowerResult {
    let p = parser::parse_source(src).expect("parse");
    let diags = gates::check(&p, src);
    assert!(
        diags.is_empty(),
        "gates: {:?}",
        diags.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>()
    );
    let r = lower::lower_with_target(&p, src, target);
    assert!(
        r.ok,
        "lower: {:?}",
        r.diagnostics
            .iter()
            .map(|d| (&d.code, &d.actual))
            .collect::<Vec<_>>()
    );
    r
}

fn eval_parity(src: &str, target: &str, tag: &str) -> (qnlangc::lower::LowerResult, String) {
    let r = lower_src(src, target);
    let dir = std::env::temp_dir().join(format!("qn_t84_{tag}_{}_{}", target.replace('-', "_"), std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let rust = run_qnir(&cbor);
    assert!(rust.contains("outcome: SUCCESS"), "rust {target} {tag}:\n{rust}");
    let qnir_bhat = parse_bhat(&rust);
    assert_eq!(r.b_hat, Some(qnir_bhat), "qnlangc b_hat {:?} != qnir B_hat {qnir_bhat} ({target} {tag})", r.b_hat);
    let py = run_py(&cbor).expect("python/qnir-py required for strict parity");
    assert!(py.contains("outcome: SUCCESS"), "python {target} {tag}:\n{py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python parity {target} {tag}");
    let p1 = parse_p1(&rust);
    let _ = fs::remove_dir_all(&dir);
    (r, p1)
}

/// Runs the exact CLI pipeline: strict parse -> full G1..G14 + standing
/// invariant + linearity + type checks. Prints both diagnostic channels.
fn check_strict(label: &str, src: &str) -> Vec<Diag> {
    println!("===== {} =====", label);
    let p = match parser::parse_source(src) {
        Ok(p) => p,
        Err(e) => {
            println!("CHANNEL_A {}", e.channel_a());
            println!("CHANNEL_B {}", e.channel_b(&format!("fixtures/{}.qnl", label)));
            return vec![e];
        }
    };
    let ds = gates::check(&p, src);
    if ds.is_empty() {
        println!("PASS: fixtures/{}.qnl — admissible under G1–G14 and E_NAMESPACE_COLLISION", label);
    }
    for d in &ds {
        println!("CHANNEL_A {}", d.channel_a());
        println!("CHANNEL_B {}", d.channel_b(&format!("fixtures/{}.qnl", label)));
    }
    ds
}

#[test]
fn worked_qm() {
    let ds = check_strict("qm", &fx("qm"));
    assert!(ds.is_empty(), "Qm diagnostics: {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());
}

#[test]
fn worked_qphy() {
    let ds = check_strict("qphy", &fx("qphy"));
    assert!(ds.is_empty(), "Qphy diagnostics: {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());
}

#[test]
fn worked_qchem() {
    let ds = check_strict("qchem", &fx("qchem"));
    assert!(ds.is_empty(), "Qchem diagnostics: {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());
}

#[test]
fn worked_qbio() {
    let ds = check_strict("qbio", &fx("qbio"));
    assert!(ds.is_empty(), "Qbio diagnostics: {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());
}

#[test]
fn worked_qs_qlog() {
    let ds = check_strict("qs_qlog", &fx("qs_qlog"));
    assert!(ds.is_empty(), "Qs+Qlog diagnostics: {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());
}

#[test]
fn q_falsify_is_now_a_top_decl() {
    let src = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qlog;\nQ(mode) L3;\nQ(falsify) bad(k : u64) ![Qlog, may_emit(receipt)] { Q(halt_with)(receipt); }\n";
    let ds = check_strict("falsify", src);
    assert!(ds.is_empty(), "Q(falsify) diagnostics: {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());
}

#[test]
fn gate_list_is_exact() {
    let list = gates::gate_list();
    assert_eq!(list.len(), 14);
    println!("--- G1..G14 ---");
    for (n, g) in list {
        println!("G{} {}", n, g);
    }
}

// ---- negative tests, all through the same strict parser ----

const HEAD: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : Qm[-255..255];\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";

#[test]
fn neg_namespace_collision() {
    let src = format!("{}Q(1) -> x : T;\nQ(2) -> x : T;\n", HEAD);
    let ds = check_strict("namespace_collision", &src);
    assert!(ds.iter().any(|d| d.code == "E_NAMESPACE_COLLISION"));
}

#[test]
fn neg_naked_numeric() {
    let src = format!("{}Q(1) -> x : T;\n42 -> y : T;\n", HEAD);
    let ds = check_strict("naked_numeric", &src);
    assert!(ds.iter().any(|d| d.code == "E_NO_NAKED_NUM"));
}

#[test]
fn neg_equals_outside_binary() {
    let src = format!("{}Q(type) T = Qm[-255..255];\n", HEAD);
    let ds = check_strict("equals_outside_binary", &src);
    assert!(ds.iter().any(|d| d.code == "E_OP_HYGIENE"));
}

#[test]
fn neg_qs_identifier_in_qchem() {
    let src = "Q(dcc) d;\nQ(kappa) fact;\nQ(domain) (Qchem, Qm);\nQ(mode) L1;\nQ(type) T : Qm[-255..255];\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\nQs -> agent : T;\n";
    let ds = check_strict("qs_in_qchem", src);
    assert!(ds.iter().any(|d| d.code == "E_MODAL_OR_DOMAIN_LEAK"));
}

#[test]
fn neg_affine_double_consume() {
    let src = format!(
        "{}Q(0) -> v : T;\nQ(arr_new)<T, cap(2)> -> arr : Q(array)<T, cap(2)>;\nQ(store)(arr, v) -> a1 : Q(array)<T, cap(2)>;\nQ(store)(arr, v) -> a2 : Q(array)<T, cap(2)>;\nQ(drop)(a1);\nQ(drop)(a2);\n",
        HEAD
    );
    let ds = check_strict("affine_double_consume", &src);
    assert!(ds.iter().any(|d| d.code == "E_AFFINE_DOUBLE_CONSUME"));
}

#[test]
fn neg_affine_missing_drop() {
    let src = format!("{}Q(arr_new)<T, cap(2)> -> arr : Q(array)<T, cap(2)>;\n", HEAD);
    let ds = check_strict("affine_missing_drop", &src);
    assert!(ds.iter().any(|d| d.code == "E_AFFINE_MISSING_DROP"));
}

#[test]
fn neg_bound_overflow() {
    let src = format!("{}Q(300) -> x : Qm[-255..255];\n", HEAD);
    let ds = check_strict("bound_overflow", &src);
    assert!(ds.iter().any(|d| d.code == "E_BOUND_OVERFLOW"));
}

#[test]
fn neg_undeclared_bound() {
    let src = format!("{}Q(1) -> x : Nope;\n", HEAD);
    let ds = check_strict("undeclared_bound", &src);
    assert!(ds.iter().any(|d| d.code == "E_BOUND_OVERFLOW"));
}

#[test]
fn qmetric_dot_rust_python_execution_parity() {
    // Q(metric_dot)(pa,pb)=zero lowers to OP_MUL(pa,pb) + enclosing OP_CMP
    // against Q(0); QnIR OP_MUL is integer-only, so pa/pb are scalar Qm.
    // orthogonal (dot == 0 -> balanced true) vs non-orthogonal (dot != 0 ->
    // balanced false); assert SUCCESS + r.b_hat + key_lines + distinct P1.
    let targets = ["qir-enc-4", "qir-enc-5"];
    let ground = "Q(dcc) dcc2;\nQ(kappa) fact;\nQ(domain) (Qchem, Qm);\nQ(mode) L1;\nQ(type) Stoich : Qm[-255..255];\nQ(anchor) zero : Q(0) : Stoich;\nQ(metric) ch : eta(1,1,1);\n";
    let orthogonal = format!(
        "{}Q(0) -> pa : Stoich;\nQ(1) -> pb : Stoich;\nQ(metric_dot)(pa, pb) = zero -> balanced : bool;\nemit receipt;\n",
        ground
    );
    let nonorthogonal = format!(
        "{}Q(1) -> pa : Stoich;\nQ(1) -> pb : Stoich;\nQ(metric_dot)(pa, pb) = zero -> balanced : bool;\nemit receipt;\n",
        ground
    );
    for target in targets {
        let (_r_t, p1_true) = eval_parity(&orthogonal, target, "metric_dot_true");
        let (_r_f, p1_false) = eval_parity(&nonorthogonal, target, "metric_dot_false");
        assert_ne!(p1_true, p1_false, "Q(metric_dot)=zero true/false P1 must differ ({target})");
    }
}
