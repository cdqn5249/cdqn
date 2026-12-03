//! T77: undefined-sid reads must be typed fatal (no silent 0, no KeyError),
//! and container errors must preserve exact cause strings in both artifacts.

use std::path::PathBuf;
use std::process::Command;

fn b64_decode(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;
    for b in s.bytes().filter(|b| !b" \n\r\t".contains(b)) {
        let v = match b {
            b'A'..=b'Z' => (b - b'A') as u32,
            b'a'..=b'z' => (b - b'a' + 26) as u32,
            b'0'..=b'9' => (b - b'0' + 52) as u32,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            _ => continue,
        };
        buf = (buf << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    out
}

fn qnir_bin() -> PathBuf { PathBuf::from(env!("CARGO_BIN_EXE_qnir")) }
fn fixtures() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures") }
fn py_script() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("qnir-py").join("qnir_ref.py") }

fn fixture_path(name: &str) -> PathBuf {
    let b64 = fixtures().join(format!("{name}.b64"));
    let bytes = b64_decode(&std::fs::read_to_string(&b64).unwrap());
    let p = std::env::temp_dir().join(format!("qnir_t77_{name}"));
    std::fs::write(&p, &bytes).unwrap();
    p
}

fn run_rust(fixture: &str, budget: &str) -> String {
    let o = Command::new(qnir_bin())
        .arg("--eval-cbor").arg(fixture_path(fixture))
        .arg("--budget").arg(budget)
        .output().expect("run qnir");
    String::from_utf8_lossy(&o.stdout).to_string()
}
fn run_py(fixture: &str, budget: &str) -> String {
    let o = Command::new("python")
        .arg(py_script())
        .arg("--eval-cbor").arg(fixture_path(fixture))
        .arg("--budget").arg(budget)
        .output().expect("run qnir_ref.py");
    String::from_utf8_lossy(&o.stdout).to_string()
}

#[test]
fn undefined_sid_add_is_typed_fatal_in_both_artifacts() {
    let rust = run_rust("undefined_sid_add.cbor", "100");
    assert!(rust.contains("outcome: EXPRESSION_TOO_COMPLEX"), "rust: {rust}");
    assert!(rust.contains("cause: undefined sid 0"), "rust: {rust}");
    let py = run_py("undefined_sid_add.cbor", "100");
    assert!(py.contains("outcome: EXPRESSION_TOO_COMPLEX"), "py: {py}");
    assert!(py.contains("cause: undefined sid 0"), "py: {py}");
    assert!(!py.contains("EVAL_FAIL"), "py must not crash: {py}");
    assert!(!py.contains("KeyError"), "py must not KeyError: {py}");
}

#[test]
fn arr_set_idx_gt_len_preserves_cause_in_both_artifacts() {
    let rust = run_rust("arr_set_idx_gt_len.cbor", "100");
    assert!(rust.contains("outcome: EXPRESSION_TOO_COMPLEX"), "rust: {rust}");
    assert!(rust.contains("cause: ARR_SET index > len"), "rust: {rust}");
    let py = run_py("arr_set_idx_gt_len.cbor", "100");
    assert!(py.contains("outcome: EXPRESSION_TOO_COMPLEX"), "py: {py}");
    assert!(py.contains("cause: ARR_SET index > len"), "py: {py}");
    assert!(!py.contains("EVAL_FAIL"), "py must not crash: {py}");
}
