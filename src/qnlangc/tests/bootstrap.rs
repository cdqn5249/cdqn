//! Stage 0 / bootstrap-profile (qir-enc-5) tests: bitwise, governed hash,
//! bounded loops, variant/match dispatch, and explicit target separation.

use qnlangc::{gates, lower, parser};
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

#[test]
fn boot_ops_lowers_to_qir_enc5() {
    let src = fx("boot_ops");
    let p = parser::parse_source(&src).unwrap();
    assert!(gates::check(&p, &src).is_empty());
    let r = lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(r.ok, "diagnostics: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    // gateway 20 + 5 bitwise*4 + Q_HASH 290 + emit/halt/const charges.
    assert_eq!(r.b_hat, Some(358));
    assert_eq!(r.cbor.as_ref().unwrap().len(), 860);
    let bytes = r.cbor.unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("qir-enc-5"));
    assert!(text.contains("qir-prof-ext-bootstrap-1"));
}

#[test]
fn boot_loop_lowers_variant_match_and_trip() {
    let src = fx("boot_loop");
    let p = parser::parse_source(&src).unwrap();
    assert!(gates::check(&p, &src).is_empty());
    let r = lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(r.ok, "diagnostics: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    assert_eq!(r.b_hat, Some(222));
    assert!(r.opcodes > 40);
    let bytes = r.cbor.unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("qir-enc-5"));
}

#[test]
fn bootstrap_ops_are_rejected_under_qir_enc4() {
    let src = fx("boot_ops");
    let p = parser::parse_source(&src).unwrap();
    let r = lower::lower_with_target(&p, &src, "qir-enc-4");
    assert!(!r.ok);
    assert!(r.cbor.is_none());
    assert!(r.diagnostics.iter().any(|d| d.code == "E_TARGET_MISMATCH"));
    let bytes = r.cbor;
    assert!(bytes.is_none());
}

#[test]
fn qir_enc4_existing_program_stays_byte_stable() {
    let src = fx("minimal");
    let p = parser::parse_source(&src).unwrap();
    let old = lower::lower_with_target(&p, &src, "qir-enc-4");
    let default = lower::lower(&p, &src);
    assert!(old.ok && default.ok);
    assert_eq!(old.cbor, default.cbor);
    assert_eq!(old.sha256, default.sha256);
    let fresh = lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(fresh.ok);
    assert_eq!(fresh.b_hat, old.b_hat);
}

#[test]
fn bootstrap_gate_rejections_are_exact() {
    let head = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(1) -> a : u64;\n";
    let bad_shift = format!("{}Q(bshl)(a, Q(64)) -> s : u64;\n", head);
    let p = parser::parse_source(&bad_shift).unwrap();
    let ds = gates::check(&p, &bad_shift);
    assert!(ds.iter().any(|d| d.code == "E_SMAX_OR_BUDGET"));

    let bad_bnd = format!("{}Q(hash)(a, Q(65537)) -> h : Q(tuple)<u64,u64,u64,u64>;\n", head);
    let p = parser::parse_source(&bad_bnd).unwrap();
    let ds = gates::check(&p, &bad_bnd);
    assert!(ds.iter().any(|d| d.code == "E_BOUND_OVERFLOW"));
}

#[test]
fn multi_loop_scc_admission_widens_global_product() {
    // Twelve independent trip(1) loops: the global Cartesian product is
    // 2^12 = 4096 per block (above S_max once block/loop witnesses are
    // counted), while the SCC-additive sum is 12*2 = 24.
    const K: usize = 12;
    let mut src = String::from(
        "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\n",
    );
    for i in 0..K {
        src.push_str(&format!(
            "Q(loop) @[trip(1)] {{ Q(1) -> x{} : u64; -> x{} }} -> y{} : u64;\n",
            i, i, i
        ));
    }
    src.push_str("emit receipt;\n");
    let p = parser::parse_source(&src).unwrap();
    assert!(gates::check(&p, &src).is_empty());
    let r = lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(r.ok, "diagnostics: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    let global_product = 2u128.pow(K as u32);
    let scc_sum = K as u128 * 2;
    assert!(global_product >= 4096);
    assert!(scc_sum <= 4096);
    assert!(r.b_hat.unwrap() < 4096 * 4);
}

#[test]
fn qloop_qmatch_rust_python_execution_parity() {
    // Q(loop) @[trip(3)] straight-line unrolled + Q(match) tagged-TUPLE
    // dispatch; both arms reached via Q(2:cons) tag Q(0) (Hit) / Q(1) (Miss).
    // Assert SUCCESS + r.b_hat + key_lines + distinct P1 under qir-enc-4/5.
    let targets = ["qir-enc-4", "qir-enc-5"];
    let ground = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(variant) Step { Hit(o : T), Miss(o : T) }\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
    for target in targets {
        let mut p1s = Vec::new();
        for (tag, label) in [("Q(0)", "tag0_hit"), ("Q(1)", "tag1_miss")] {
            let src = format!(
                "{}Q(loop) @[trip(3)] {{\n  Q(2:cons)({}, Q(1)) -> v : Q(tuple)<u64,u64>;\n  Q(match)(v) {{ Hit -> Q(1); Miss -> Q(2); }} -> r : u64;\n  -> r\n}} -> out : u64;\nemit receipt;\n",
                ground, tag
            );
            let (_r, p1) = eval_parity(&src, target, label);
            p1s.push(p1);
        }
        let before = p1s.len();
        p1s.sort();
        p1s.dedup();
        assert_eq!(p1s.len(), before, "Q(match) Hit/Miss must have distinct P1 ({target})");
    }
}
