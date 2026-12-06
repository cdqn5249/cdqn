//! T90: Python `qnir_ref.py` matches Rust `interp.rs` for i128 ADD/SUB/MUL
//! overflow and DIV/MOD `_int_at` + exact evaluation order / zero divisor /
//! negative truncation / `(x % y).abs()`. Text `.cbor.b64` fixtures only.
//! No `src/qnir/src/` change; no golden change.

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
    let p = std::env::temp_dir().join(format!("qnir_t90_{name}"));
    std::fs::write(&p, &bytes).unwrap();
    p
}
fn run_rust(f: &str) -> String {
    let o = Command::new(qnir_bin()).arg("--eval-cbor").arg(fixture_path(f))
        .arg("--budget").arg("200000").output().expect("qnir");
    String::from_utf8_lossy(&o.stdout).to_string()
}
fn run_py(f: &str) -> String {
    let o = Command::new("python").arg(py_script()).arg("--eval-cbor").arg(fixture_path(f))
        .arg("--budget").arg("200000").output().expect("qnir_ref.py");
    String::from_utf8_lossy(&o.stdout).to_string()
}
fn key_lines(out: &str) -> Vec<String> {
    out.lines().filter(|l| {
        l.starts_with("B_hat") || l.starts_with("outcome:") || l.starts_with("cause:")
            || l.starts_with("Work(E)") || l.starts_with("n = ")
            || l.starts_with("final P1") || l.starts_with("qir-trace-root-1")
    }).map(|l| l.trim().to_string()).collect()
}
fn assert_parity(f: &str, outcome: &str, cause: &str) {
    let rust = run_rust(f);
    let py = run_py(f);
    for (name, out) in [("rust", &rust), ("python", &py)] {
        assert!(out.contains(&format!("outcome: {outcome}")), "{name} {f}: {out}");
        assert!(out.contains(&format!("cause: {cause}")), "{name} {f}: {out}");
        assert!(!out.contains("EVAL_FAIL"), "{name} {f} crash: {out}");
        assert!(!out.contains("TypeError"), "{name} {f} TypeError: {out}");
    }
    assert_eq!(key_lines(&rust), key_lines(&py), "{f} Rust/Python parity\nrust={rust}\npy={py}");
}

// 1. ADD/SUB/MUL i128 overflow -> EXPRESSION_TOO_COMPLEX in BOTH.
#[test]
fn add_sub_mul_i128_overflow_parity() {
    assert_parity("add_overflow.cbor", "EXPRESSION_TOO_COMPLEX", "EXPRESSION_TOO_COMPLEX");
    assert_parity("sub_underflow.cbor", "EXPRESSION_TOO_COMPLEX", "EXPRESSION_TOO_COMPLEX");
    assert_parity("mul_overflow.cbor", "EXPRESSION_TOO_COMPLEX", "EXPRESSION_TOO_COMPLEX");
}

// 2. DIV/MOD tuple operand -> EXPRESSION_TOO_COMPLEX in BOTH (no TypeError).
#[test]
fn div_mod_tuple_operand_parity() {
    assert_parity("div_tuple.cbor", "EXPRESSION_TOO_COMPLEX", "EXPRESSION_TOO_COMPLEX");
    assert_parity("mod_tuple.cbor", "EXPRESSION_TOO_COMPLEX", "EXPRESSION_TOO_COMPLEX");
}

// 3. DIV/MOD by zero -> DOMAIN_ERROR with exact cause in BOTH.
#[test]
fn div_mod_by_zero_parity() {
    assert_parity("div_zero.cbor", "DOMAIN_ERROR", "DIV by zero");
    assert_parity("mod_zero.cbor", "DOMAIN_ERROR", "MOD by zero");
}

// 4. negative DIV/MOD: -7 / 3 == -2, -7 % 3 == 1; SUCCESS + identical P1.
#[test]
fn div_mod_negative_operands_parity() {
    assert_parity("div_neg.cbor", "SUCCESS", "NONE");
    assert_parity("mod_neg.cbor", "SUCCESS", "NONE");
    let rust = run_rust("div_neg.cbor");
    assert!(rust.contains("op=DIV(8)"), "div_neg must emit DIV: {rust}");
    assert!(rust.contains("out=-2"), "div_neg must be -2: {rust}");
    let rust = run_rust("mod_neg.cbor");
    assert!(rust.contains("op=MOD(9)"), "mod_neg must emit MOD: {rust}");
    assert!(rust.contains("out=1"), "mod_neg must be 1: {rust}");
}
