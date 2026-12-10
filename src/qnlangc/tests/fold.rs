//! T52: `Q(fold)` emits `ARR_GET` with `elem_bnd(T)`, not the fold range
//! ceiling, so a fold over byte values larger than the range index bound
//! succeeds. §6.4's tuple-element `Pair` fold retains the fallback.

use qnlangc::{gates, lower, parser, sha256};
use std::path::PathBuf;
use std::process::Command;

const GROUND: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";

/// cap(8), values 65 / 97 / 255, fold range `[0..<3]`. With the old `bnd(hi)`
/// the first `ARR_GET` read 65 with bound 3 and trapped; with `elem_bnd(u8)=255`
/// all three reads succeed.
const FOLD_BYTES: &str = "Q(arr_new)<u8, cap(8)> -> a : Q(array)<u8, cap(8)>;\nQ(store)(a, Q(65)) -> a1 : Q(array)<u8, cap(8)>;\nQ(store)(a1, Q(97)) -> a2 : Q(array)<u8, cap(8)>;\nQ(store)(a2, Q(255)) -> a3 : Q(array)<u8, cap(8)>;\nQ(fold) a3 over [Q(0)..<Q(3)] init(Q(0)) as (acc, i) { -> acc + Q(1) } -> sum : u64;\nQ(drop)(a3);\nemit receipt;\n";

fn src(body: &str) -> String {
    format!("{}{}", GROUND, body)
}

fn qnir_cmd() -> PathBuf {
    let rel = repo_path("src/qnir/target/release/qnir.exe");
    if rel.exists() { return rel; }
    let dbg = repo_path("src/qnir/target/debug/qnir.exe");
    if dbg.exists() { return dbg; }
    repo_path("src/qnir/target/release/qnir")
}

fn repo_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn tmp_file(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("qnlangc-fold-{}-{}.cbor", std::process::id(), tag))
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

/// The last integer scalar rendered as `out=` in the trace lines.
fn last_scalar(out: &str) -> Option<i128> {
    let mut last = None;
    for line in out.lines() {
        if !line.starts_with("trace[") {
            continue;
        }
        if let Some(pos) = line.find(" out=") {
            let tok = line[pos + 5..].split_whitespace().next().unwrap_or("");
            if let Ok(v) = tok.parse::<i128>() {
                last = Some(v);
            }
        }
    }
    last
}

/// T108: `Q(metric_dot)` on `Q(tuple)<T,T>` operands contracts element-wise
/// (FIELD/MUL/ADD) and executes in QnIR, instead of feeding a tuple to OP_MUL
/// (typed fatal under T85). The final scalar is the exact dot product.
#[test]
fn qmetric_dot_tuple_contracts_elementwise_and_executes() {
    let ground = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : Qm[-255..255];\nQ(type) Pair : Q(tuple)<T, T>;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
    let qnir = qnir_cmd();
    for (tag, pa, pb, want) in [
        ("dot23", "(Q(2), Q(3))", "(Q(4), Q(5))", 23i128),
        ("dot0", "(Q(0), Q(1))", "(Q(1), Q(0))", 0i128),
    ] {
        let s = format!(
            "{}Q(2:cons){} -> pa : Pair;\nQ(2:cons){} -> pb : Pair;\nQ(metric_dot)(pa, pb) -> v : T;\nemit receipt;\n",
            ground, pa, pb
        );
        let p = parser::parse_source(&s).unwrap();
        assert!(gates::check(&p, &s).is_empty(), "gates {tag}");
        let r = lower::lower_with_target(&p, &s, "qir-enc-4");
        assert!(r.ok, "lowering {tag}: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
        let path = tmp_file(tag);
        std::fs::write(&path, r.cbor.as_ref().unwrap()).unwrap();
        if qnir.exists() {
            let o = Command::new(&qnir).arg("--eval-cbor").arg(&path).output().expect("run qnir");
            let rust = String::from_utf8_lossy(&o.stdout).to_string();
            assert!(rust.contains("outcome: SUCCESS"), "{tag} rust: {rust}");
            assert_eq!(last_scalar(&rust), Some(want), "{tag} exact metric_dot value: {rust}");
            let script = repo_path("src/qnir-py/qnir_ref.py");
            if let (Some(mut cmd), true) = (python_cmd(), script.exists()) {
                let o = cmd.arg(&script).arg("--eval-cbor").arg(&path).output().expect("run qnir_ref.py");
                let py = String::from_utf8_lossy(&o.stdout).to_string();
                assert!(py.contains("outcome: SUCCESS"), "{tag} python: {py}");
                assert_eq!(last_scalar(&py), Some(want), "{tag} python exact metric_dot value: {py}");
                assert_eq!(key_lines(&rust), key_lines(&py), "{tag} Rust/Python parity");
            }
        }
        let _ = std::fs::remove_file(&path);
    }
}

#[test]
fn fold_byte_array_uses_elem_bnd_and_rust_python_agree() {
    let s = src(FOLD_BYTES);
    let p = parser::parse_source(&s).unwrap();
    assert!(gates::check(&p, &s).is_empty(), "gate diagnostics");
    let r = lower::lower_with_target(&p, &s, "qir-enc-4");
    assert!(r.ok, "lowering: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    // Byte count / opcode count are unchanged from the buggy bnd(hi) form.
    assert_eq!(r.b_hat, Some(158));
    assert_eq!(r.words, 208);
    assert_eq!(r.opcodes, 27);

    let path = tmp_file("bytes");
    std::fs::write(&path, r.cbor.as_ref().unwrap()).unwrap();

    let qnir = qnir_cmd();
    let rust_out = if qnir.exists() {
        let o = Command::new(&qnir).arg("--eval-cbor").arg(&path).output().expect("run qnir");
        let out = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(out.contains("outcome: SUCCESS"), "rust: {out}");
        assert!(out.contains("B_hat = 158"), "rust: {out}");
        Some(out)
    } else {
        eprintln!("SKIP rust parity: {} not built", qnir.display());
        None
    };

    let script = repo_path("src/qnir-py/qnir_ref.py");
    if let (Some(rust), Some(mut cmd), true) = (rust_out.as_ref(), python_cmd(), script.exists()) {
        let o = cmd.arg(&script).arg("--eval-cbor").arg(&path).output().expect("run qnir_ref.py");
        let py = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(py.contains("outcome: SUCCESS"), "python: {py}");
        assert_eq!(key_lines(rust), key_lines(&py), "Rust/Python parity");
    } else if rust_out.is_some() {
        eprintln!("SKIP python parity: interpreter or qnir_ref.py unavailable");
    }

    let _ = std::fs::remove_file(&path);
}

#[test]
fn qchem_pair_fold_fallback_stays_byte_stable() {
    let s = std::fs::read_to_string(format!(
        "{}/tests/fixtures/qchem.qnl",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let p = parser::parse_source(&s).unwrap();
    assert!(gates::check(&p, &s).is_empty(), "§6.4 qchem gates");
    let r = lower::lower_with_target(&p, &s, "qir-enc-4");
    assert!(r.ok, "§6.4 qchem lowering");
    // `Pair = Q(tuple)<Stoich,Stoich>` has no elem_bnd, so ARR_GET keeps
    // bnd(hi=2) exactly as before the fix.
    assert_eq!(r.sha256, sha256::hex16(&sha256::sha256(r.cbor.as_ref().unwrap())));
    // T108: tuple `Q(metric_dot)` now contracts element-wise (FIELD/MUL/ADD),
    // so the Qchem envelope grows from 1975 B / d8b59865b7481f81 / b_hat 156.
    assert_eq!(r.sha256, "a8edfcfce33945af");
    assert_eq!(r.bytes, 2231);
    assert_eq!(r.b_hat, Some(180));
}

#[test]
fn fold_accumulator_admits_scalar_tuple_and_array_inits() {
    let scalar = src(FOLD_BYTES);
    let tuple = format!(
        "{}Q(arr_new)<u8, cap(8)> -> a : Q(array)<u8, cap(8)>;\nQ(store)(a, Q(65)) -> a1 : Q(array)<u8, cap(8)>;\nQ(fold) a1 over [Q(0)..<Q(1)] init(Q(2:cons)(Q(0),Q(0))) as (acc, i) {{ -> acc + Q(1) }} -> sum : Q(tuple)<u64,u64>;\nQ(drop)(a1);\nemit receipt;\n",
        GROUND
    );
    let array = format!(
        "{}Q(arr_new)<u8, cap(8)> -> a : Q(array)<u8, cap(8)>;\nQ(store)(a, Q(65)) -> a1 : Q(array)<u8, cap(8)>;\nQ(fold) a1 over [Q(0)..<Q(1)] init(Q(arr_new)<u8, cap(4)>) as (acc, i) {{ -> acc }} -> sum : Q(array)<u8, cap(4)>;\nQ(drop)(a1);\nQ(drop)(sum);\nemit receipt;\n",
        GROUND
    );
    for s in [&scalar, &tuple, &array] {
        let p = parser::parse_source(s).unwrap();
        assert!(gates::check(&p, s).is_empty(), "gates: {s}");
        let r = lower::lower_with_target(&p, s, "qir-enc-4");
        assert!(r.ok, "lowering: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    }
}
