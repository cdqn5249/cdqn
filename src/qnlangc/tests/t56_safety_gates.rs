//! T56: Tier-1 safety gates — unsupported container shapes must not cross
//! OP_CALL/OP_RET (scalar-element linear containers move since T150),
//! containers must not be returned by Q(2:split) arms, and every governed
//! container must be consumed exactly once.

use qnlangc::{gates, lower, parser};
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const HEAD: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) TT : u64;\nQ(anchor) zz : Q(0) : TT;\n";

const ARRAY_PARAM: &str = "Q(pattern) p(arr : Q(array)<u8, cap(2)>) -> u64 ![may_emit(receipt)] {\n  Q(arr_len)(arr) -> n : u64;\n  -> n\n}\n";
const ARRAY_RET: &str = "Q(pattern) p(n : u64) -> Q(array)<u64, cap(2)> ![may_emit(receipt)] {\n  Q(arr_new)<u64, cap(2)> -> a : Q(array)<u64, cap(2)>;\n  Q(drop)(a);\n  -> a\n}\n";
const TABLE_PARAM: &str = "Q(pattern) p(t : Q(table)<u64,u64,cap(2)>) -> u64 ![may_emit(receipt)] {\n  Q(1) -> v : u64;\n  -> v\n}\n";

const CALLEE_FOLD: &str = "Q(pattern) fold1(b0 : u64) -> u64 ![may_emit(receipt)] {\n  Q(arr_new)<u8, cap(2)> -> arr : Q(array)<u8, cap(2)>;\n  Q(store)(arr, b0) -> a0 : Q(array)<u8, cap(2)>;\n  Q(store)(a0, Q(0)) -> a1 : Q(array)<u8, cap(2)>;\n  Q(fold) a1 over [Q(1)..<Q(2)] init(Q(arr_new)<u64, cap(1)>) as (zzacc, jj) {\n    -> Q(arr_set)(zzacc, jj - Q(1), Q(arr_get)(a1, jj - Q(1)))\n  } -> toks : Q(array)<u64, cap(1)>;\n  Q(arr_get)(toks, Q(0)) -> vv : u64;\n  Q(drop)(a1);\n  Q(drop)(toks);\n  -> vv\n}\nfold1(Q(65)) -> out : u64;\nemit receipt;\n";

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

fn codes(body: &str) -> Vec<String> {
    let src = format!("{}{}", HEAD, body);
    let p = parser::parse_source(&src).unwrap();
    gates::check(&p, &src).into_iter().map(|d| d.code).collect()
}

const ARRAY_NESTED_PARAM: &str = "Q(pattern) p(arr : Q(array)<Q(array)<u8,cap(2)>,cap(2)>) -> u64 ![may_emit(receipt)] {\n  Q(1) -> v : u64;\n  -> v\n}\n";
const ARRAY_TUPLE_ELEM_PARAM: &str = "Q(pattern) p(arr : Q(array)<Q(tuple)<u64,u64>,cap(2)>) -> u64 ![may_emit(receipt)] {\n  Q(1) -> v : u64;\n  -> v\n}\n";

// T150: scalar-element linear containers are admitted across OP_CALL/OP_RET
// (§8.2.1 rtag = 2 move convention); the owned parameter/return must still
// be consumed exactly once. Unsupported shapes (nested containers,
// non-scalar elements) stay fail-closed with E_UNSUPPORTED_CALL_CONTAINER.
#[test]
fn scalar_element_containers_cross_calls_unsupported_shapes_stay_closed() {
    for body in [ARRAY_PARAM, TABLE_PARAM, ARRAY_RET] {
        assert!(
            !codes(body).contains(&"E_UNSUPPORTED_CALL_CONTAINER".to_string()),
            "scalar-element container must be admitted: {body} -> {:?}",
            codes(body)
        );
    }
    // Owned array parameter only borrowed (arr_len) -> missing drop.
    assert!(codes(ARRAY_PARAM).contains(&"E_AFFINE_MISSING_DROP".to_string()));
    // Unused table parameter -> missing drop.
    assert!(codes(TABLE_PARAM).contains(&"E_AFFINE_MISSING_DROP".to_string()));
    // Nested / tuple-element containers stay rejected.
    assert!(codes(ARRAY_NESTED_PARAM).contains(&"E_UNSUPPORTED_CALL_CONTAINER".to_string()));
    assert!(codes(ARRAY_TUPLE_ELEM_PARAM).contains(&"E_UNSUPPORTED_CALL_CONTAINER".to_string()));
}

#[test]
fn split_container_arms_are_rejected() {
    let body = "Q(arr_new)<u64, cap(1)> -> ca : Q(array)<u64, cap(1)>;\nQ(1) -> one : u64;\nQ(2:split)(one){T->{->ca};F->{->ca};} -> s : Q(array)<u64, cap(1)>;\nQ(drop)(ca);\nemit receipt;\n";
    let ds = codes(body);
    assert!(
        ds.contains(&"E_UNSUPPORTED_SPLIT_CONTAINER".to_string()),
        "split arms: {ds:?}"
    );
}

#[test]
fn unconsumed_container_bindings_are_rejected() {
    let arr = "Q(arr_new)<u64, cap(1)> -> a : Q(array)<u64, cap(1)>;\nemit receipt;\n";
    let tbl = "Q(tbl_new)<u64, u64, cap(2)> -> t : Q(table)<u64,u64,cap(2)>;\nemit receipt;\n";
    assert!(codes(arr).contains(&"E_AFFINE_MISSING_DROP".to_string()));
    assert!(codes(tbl).contains(&"E_AFFINE_MISSING_DROP".to_string()));
}

#[test]
fn callee_local_array_fold_still_succeeds_in_rust_and_python() {
    let src = format!("{}{}", HEAD, CALLEE_FOLD);
    let p = parser::parse_source(&src).unwrap();
    assert!(gates::check(&p, &src).is_empty(), "callee-local fold gates");
    let r = lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(r.ok, "callee-local fold lowering");
    assert_eq!(r.b_hat, Some(150));

    let path = std::env::temp_dir().join(format!(
        "qnlangc-t56-{}-{}.cbor",
        std::process::id(),
        "callee"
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
        assert!(out.contains("outcome: SUCCESS"), "rust: {out}");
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
        assert!(py.contains("outcome: SUCCESS"), "python: {py}");
        assert_eq!(key_lines(rust), key_lines(&py), "Rust/Python parity");
    } else if rust_out.is_some() {
        eprintln!("SKIP python parity: interpreter or qnir_ref.py unavailable");
    }
    let _ = std::fs::remove_file(&path);
}
