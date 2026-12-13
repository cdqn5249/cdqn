//! T190: Python empty-refs edge-check divergence fix (B3). A crafted
//! 0-ref `JMP` into an arity-1 block 0 (admitted statically by the legacy
//! block-0 clause in both validators) must reject typed at bind
//! identically in Rust and Python: Rust's `bind_edge_args` length check
//! always applied; Python previously returned early on empty refs and
//! skipped the arity/`f_max` checks. Text `.cbor.b64` fixture only;
//! frozen corpus untouched.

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
    let bytes = b64_decode(&std::fs::read_to_string(fixtures().join(format!("{name}.b64"))).unwrap());
    let p = std::env::temp_dir().join(format!("qnir_t190_{name}"));
    std::fs::write(&p, &bytes).unwrap();
    p
}
fn run_rust(n: &str) -> String {
    let o = Command::new(qnir_bin()).arg("--eval-cbor").arg(fixture_path(n))
        .arg("--budget").arg("100000").output().expect("qnir");
    String::from_utf8_lossy(&o.stdout).to_string()
}
fn run_py(n: &str) -> String {
    let o = Command::new("python").arg(py_script()).arg("--eval-cbor").arg(fixture_path(n))
        .arg("--budget").arg("100000").output().expect("qnir_ref.py");
    String::from_utf8_lossy(&o.stdout).to_string()
}
fn key_lines(out: &str) -> Vec<String> {
    out.lines().filter(|l| {
        l.starts_with("B_hat") || l.starts_with("outcome:") || l.starts_with("cause:")
            || l.starts_with("Work(E)") || l.starts_with("n = ")
    }).map(|l| l.trim().to_string()).collect()
}

// 0-ref JMP into an arity-1 block 0: identical typed rejection at bind in
// both artifacts (gateway 20 + CONST 4 charged; fatal JMP transition n=2;
// maximal-prefix bound 32 over the self-edge at trip_ceiling 1).
#[test]
fn zero_ref_edge_into_arity_block0_rejected() {
    let n = "t190_zero_ref_block0.cbor";
    let rust = run_rust(n);
    let py = run_py(n);
    for (who, out) in [("rust", &rust), ("python", &py)] {
        assert!(!out.contains("panicked"), "{who} {n} panic: {out}");
        assert!(!out.contains("Traceback"), "{who} {n} traceback: {out}");
        assert!(!out.contains("EVAL_FAIL"), "{who} {n} eval fail: {out}");
    }
    assert_eq!(key_lines(&rust), key_lines(&py), "{n} Rust/Python parity\nrust={rust}\npy={py}");
    assert!(rust.contains("outcome: EXPRESSION_TOO_COMPLEX"), "zero-ref outcome: {rust}");
    assert!(rust.contains("cause: EXPRESSION_TOO_COMPLEX"), "zero-ref cause: {rust}");
    assert!(rust.contains("B_hat = 32"), "zero-ref B_hat: {rust}");
    assert!(rust.contains("Work(E) = 24 U"), "zero-ref Work: {rust}");
    assert!(rust.contains("n = 2"), "zero-ref n: {rust}");
}
