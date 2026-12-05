//! T85: Python `_int_at` + non-zoom `do_CMP` match Rust `ref_int` /
//! `Exec::Cmp` on non-integer values. Rust `qnir --eval-cbor` == Python
//! `qnir_ref.py --eval-cbor` (`outcome: EXPRESSION_TOO_COMPLEX`, identical
//! `cause:`, `Work(E)`, `n`, `final P1`, `qir-trace-root-1`). No silent
//! non-int->0; no raw `<` / `TypeError`. No `src/qnir/src/` change.
//! Text `.cbor.b64` fixtures (MCP-pushable), same pattern as T77.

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
    let p = std::env::temp_dir().join(format!("qnir_t85_{name}"));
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

// T85 keys identical across artifacts (outcome, cause, B_hat, Work(E), n,
// final P1, trace-root). `B_hat`/`reserved/charged/refunded` excluded since
// parity target is outcome+cause+P1; we assert key subset + equality.
fn key_lines(out: &str) -> Vec<String> {
    out.lines()
        .filter(|l| {
            l.starts_with("B_hat")
                || l.starts_with("outcome:")
                || l.starts_with("cause:")
                || l.starts_with("Work(E)")
                || l.starts_with("n = ")
                || l.starts_with("final P1")
                || l.starts_with("qir-trace-root-1")
        })
        .map(|l| l.trim().to_string())
        .collect()
}

// OP_MUL (tag 7) receiving a Value::Tuple operand must be EXPRESSION_TOO_COMPLEX
// in BOTH artifacts (not silent non-int->0), identical cause + P1.
#[test]
fn mul_on_tuple_non_int_rejection_parity() {
    let rust = run_rust("t85_mul_tuple.cbor", "100");
    let py = run_py("t85_mul_tuple.cbor", "100");
    for (name, out) in [("rust", &rust), ("python", &py)] {
        assert!(out.contains("outcome: EXPRESSION_TOO_COMPLEX"), "{name}: {out}");
        assert!(out.contains("op=MUL(7)"), "{name} must fail at OP_MUL: {out}");
        assert!(!out.contains("EVAL_FAIL"), "{name} must not crash: {out}");
        assert!(!out.contains("TypeError"), "{name} must not TypeError: {out}");
    }
    assert!(rust.contains("cause: EXPRESSION_TOO_COMPLEX"), "rust: {rust}");
    assert!(py.contains("cause: EXPRESSION_TOO_COMPLEX"), "py: {py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python OP_MUL-tuple parity\nrust={rust}\npy={py}");
}

// Non-zoom OP_CMP (tag 10) receiving a Value::Tuple operand must be
// EXPRESSION_TOO_COMPLEX in BOTH artifacts (not raw `<`/TypeError/silent-0),
// identical cause + P1. Zoom branch untouched.
#[test]
fn cmp_on_tuple_non_int_rejection_parity() {
    let rust = run_rust("t85_cmp_tuple.cbor", "100");
    let py = run_py("t85_cmp_tuple.cbor", "100");
    for (name, out) in [("rust", &rust), ("python", &py)] {
        assert!(out.contains("outcome: EXPRESSION_TOO_COMPLEX"), "{name}: {out}");
        assert!(out.contains("op=CMP(10)"), "{name} must fail at OP_CMP: {out}");
        assert!(!out.contains("EVAL_FAIL"), "{name} must not crash: {out}");
        assert!(!out.contains("TypeError"), "{name} must not TypeError: {out}");
    }
    assert!(rust.contains("cause: EXPRESSION_TOO_COMPLEX"), "rust: {rust}");
    assert!(py.contains("cause: EXPRESSION_TOO_COMPLEX"), "py: {py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python OP_CMP-tuple parity\nrust={rust}\npy={py}");
}
