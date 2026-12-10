//! T150: linear `Q(array)`/`Q(table)` `OP_CALL` arguments and returns
//! (`rtag = 2` §8.2.1 convention, implemented in QnIR at T149) end-to-end
//! in `qnlangc`: gates model moves, lowering emits container signatures,
//! execution is Rust==Python parity under both targets.

use qnlangc::{gates, lower, parser};
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn repo(rel: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../..").join(rel)
}

fn ground() -> String {
    "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n".to_string()
}

fn qnir_cmd() -> PathBuf {
    let rel = repo("src/qnir/target/release/qnir.exe");
    if rel.exists() { return rel; }
    let dbg = repo("src/qnir/target/debug/qnir.exe");
    if dbg.exists() { return dbg; }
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
            if let Ok(v) = rest.trim().parse() {
                return v;
            }
        }
    }
    panic!("no B_hat in {out}");
}

fn last_scalar(out: &str) -> Option<i128> {
    let mut last = None;
    for line in out.lines() {
        if !line.starts_with("trace[") {
            continue;
        }
        if let Some(pos) = line.find(" out=") {
            if let Ok(v) = line[pos + 5..].split_whitespace().next().unwrap_or("").parse::<i128>() {
                last = Some(v);
            }
        }
    }
    last
}

fn lower_ok(src: &str, target: &str) -> lower::LowerResult {
    let p = parser::parse_source(src).expect("parse");
    let ds = gates::check_with_target(&p, src, target);
    assert!(ds.is_empty(), "gates: {:?}", ds.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>());
    let r = lower::lower_with_target(&p, src, target);
    assert!(r.ok, "lower: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    r
}

fn exec_parity(src: &str, target: &str, label: &str) -> String {
    let r = lower_ok(src, target);
    let dir = std::env::temp_dir().join(format!("qnlangc-t150-{}-{}", label, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    std::fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let o = Command::new(qnir_cmd())
        .arg("--eval-cbor")
        .arg(&cbor)
        .arg("--budget")
        .arg("200000")
        .output()
        .expect("qnir");
    let rust = String::from_utf8_lossy(&o.stdout).to_string();
    assert!(rust.contains("outcome: SUCCESS"), "rust {label} {target}:\n{rust}");
    assert_eq!(r.b_hat, Some(parse_bhat(&rust)), "lower b_hat != qnir B_hat ({label} {target})");
    if let Some(mut cmd) = python_cmd() {
        let script = repo("src/qnir-py/qnir_ref.py");
        let po = cmd
            .arg(&script)
            .arg("--eval-cbor")
            .arg(&cbor)
            .arg("--budget")
            .arg("200000")
            .output()
            .expect("py");
        let py = String::from_utf8_lossy(&po.stdout).to_string();
        assert!(py.contains("outcome: SUCCESS"), "python {label} {target}:\n{py}");
        assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python parity ({label} {target})");
    }
    let _ = std::fs::remove_dir_all(&dir);
    rust
}

const ARR_SETUP: &str = "Q(arr_new)<u64, cap(4)> -> arr : Q(array)<u64, cap(4)>;\n\
Q(store)(arr, Q(10)) -> arr1 : Q(array)<u64, cap(4)>;\n\
Q(store)(arr1, Q(20)) -> arr2 : Q(array)<u64, cap(4)>;\n";

#[test]
fn array_pass_mutate_return_parity() {
    let src = format!(
        "{}Q(pattern) grow(a : Q(array)<u64,cap(4)>) -> Q(array)<u64,cap(4)> ![may_emit(receipt)] {{\n  Q(arr_set)(a, Q(2), Q(30)) -> a2 : Q(array)<u64,cap(4)>;\n  -> a2\n}}\n{}grow(arr2) -> out : Q(array)<u64,cap(4)>;\nQ(arr_len)(out) -> n : u64;\nQ(arr_get)(out, Q(2)) -> v : u64;\nQ(drop)(out);\nn + v -> total : u64;\nemit receipt;\n",
        ground(),
        ARR_SETUP
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        let rust = exec_parity(&src, target, "arr_grow");
        assert_eq!(last_scalar(&rust), Some(33), "len 3 + elem 30 under {target}");
    }
}

#[test]
fn table_pass_update_return_parity() {
    let src = format!(
        "{}Q(pattern) upd(t : Q(table)<u64,u64,cap(4)>) -> Q(table)<u64,u64,cap(4)> ![may_emit(receipt)] {{\n  Q(store)(t, (Q(2), Q(42))) -> t2 : Q(table)<u64,u64,cap(4)>;\n  -> t2\n}}\nQ(tbl_new)<u64,u64,cap(4)> -> tbl : Q(table)<u64,u64,cap(4)>;\nQ(store)(tbl, (Q(1), Q(7))) -> tbl1 : Q(table)<u64,u64,cap(4)>;\nupd(tbl1) -> out : Q(table)<u64,u64,cap(4)>;\nQ(load)(out, Q(2)) @[trip(1)] -> hit or_else {{ -> Q(0) }} -> v : u64;\nQ(drop)(out);\nv + Q(0) -> total : u64;\nemit receipt;\n",
        ground()
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        let rust = exec_parity(&src, target, "tbl_upd");
        assert_eq!(last_scalar(&rust), Some(42), "updated table value under {target}");
    }
}

#[test]
fn callee_consumes_arg_returns_scalar() {
    let src = format!(
        "{}Q(pattern) first(a : Q(array)<u64,cap(4)>) -> u64 ![may_emit(receipt)] {{\n  Q(arr_get)(a, Q(0)) -> v : u64;\n  Q(drop)(a);\n  -> v\n}}\n{}first(arr2) -> r : u64;\nr + Q(0) -> total : u64;\nemit receipt;\n",
        ground(),
        ARR_SETUP
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        let rust = exec_parity(&src, target, "consume_arg");
        assert_eq!(last_scalar(&rust), Some(10), "consumed arg value under {target}");
    }
}

fn assert_gate_rejects(label: &str, src: &str, expect: &str) {
    let p = parser::parse_source(src).expect("parse");
    let ds = gates::check_with_target(&p, src, "qir-enc-5");
    assert!(
        ds.iter().any(|d| d.code == expect),
        "{label}: expected {expect}, got: {:?}",
        ds.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
    let dir = std::env::temp_dir().join(format!("qnlangc-t150-rej-{}-{}", label, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("p.qnl");
    std::fs::write(&file, src).unwrap();
    let cbor = dir.join("p.cbor");
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_qnlangc"));
    let out = Command::new(&exe)
        .arg("--emit-qir")
        .arg(&file)
        .arg("--target")
        .arg("qir-enc-5")
        .arg("-o")
        .arg(&cbor)
        .output()
        .unwrap();
    assert!(!out.status.success(), "{label}: CLI must reject");
    assert!(!cbor.exists(), "{label}: no envelope may be written");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn gate_rejections_move_semantics() {
    let grow = "Q(pattern) grow(a : Q(array)<u64,cap(4)>) -> Q(array)<u64,cap(4)> ![may_emit(receipt)] {\n  Q(arr_set)(a, Q(2), Q(30)) -> a2 : Q(array)<u64,cap(4)>;\n  -> a2\n}\n";

    // Post-call use of the moved container.
    let use_after = format!(
        "{}{}{}grow(arr2) -> out : Q(array)<u64,cap(4)>;\nQ(arr_len)(arr2) -> n : u64;\nQ(drop)(out);\nemit receipt;\n",
        ground(),
        grow,
        ARR_SETUP
    );
    assert_gate_rejects("use_after_move", &use_after, "E_AFFINE_USE_AFTER_CONSUME");

    // Duplicate container argument in one call.
    let pair = "Q(pattern) pair(a : Q(array)<u64,cap(4)>, b : Q(array)<u64,cap(4)>) -> u64 ![may_emit(receipt)] {\n  Q(drop)(a);\n  Q(drop)(b);\n  -> Q(0)\n}\n";
    let dup = format!(
        "{}{}{}pair(arr2, arr2) -> r : u64;\nemit receipt;\n",
        ground(),
        pair,
        ARR_SETUP
    );
    assert_gate_rejects("duplicate_arg", &dup, "E_AFFINE_DOUBLE_CONSUME");

    // Callee borrows its container parameter but never consumes it.
    let borrow_only = "Q(pattern) peek(a : Q(array)<u64,cap(4)>) -> u64 ![may_emit(receipt)] {\n  Q(arr_len)(a) -> n : u64;\n  -> n\n}\n";
    let missing_in_callee = format!(
        "{}{}{}peek(arr2) -> r : u64;\nemit receipt;\n",
        ground(),
        borrow_only,
        ARR_SETUP
    );
    assert_gate_rejects("missing_drop_callee", &missing_in_callee, "E_AFFINE_MISSING_DROP");

    // Returned container never dropped by the caller.
    let missing_in_caller = format!(
        "{}{}{}grow(arr2) -> out : Q(array)<u64,cap(4)>;\nQ(arr_len)(out) -> n : u64;\nemit receipt;\n",
        ground(),
        grow,
        ARR_SETUP
    );
    assert_gate_rejects("missing_drop_caller", &missing_in_caller, "E_AFFINE_MISSING_DROP");
}
