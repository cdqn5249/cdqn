//! T177: `max_b arity(b) <= f_max` enforced across ALL callee blocks
//! (Rust == Python). A callee with `argc = 1` jumping to a non-entry block
//! `B1` declaring `arity(B1) > f_max` was previously admitted (the T176
//! bypass: the static metric covered only `max(peak, block0 argc)` and
//! `bind_edge_args` had no `f_max` cap); it is now statically rejected with
//! `REJECTION_BY_GATEWAY` in both artifacts, and the runtime backstop in
//! block-entry binding enforces the same ceiling. The boundary case
//! `arity == f_max` still succeeds identically. Text `.cbor.b64` fixtures
//! only; frozen corpus untouched.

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
    let bytes = b64_decode(&std::fs::read_to_string(fixtures().join(format!("{name}.cbor.b64"))).unwrap());
    let p = std::env::temp_dir().join(format!("qnir_t177_{name}"));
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
fn assert_parity_outcome(n: &str, expected: &str) {
    let rust = run_rust(n);
    let py = run_py(n);
    for (who, out) in [("rust", &rust), ("python", &py)] {
        assert!(!out.contains("panicked"), "{who} {n} panic: {out}");
        assert!(!out.contains("Traceback"), "{who} {n} traceback: {out}");
        assert!(!out.contains("EVAL_FAIL"), "{who} {n} eval fail: {out}");
        assert!(out.contains(expected), "{who} {n} outcome {expected}: {out}");
    }
    assert_eq!(key_lines(&rust), key_lines(&py), "{n} Rust/Python parity\nrust={rust}\npy={py}");
}

// 1. The T176 bypass, now closed: argc = 1 -> B1 with arity 65 > f_max = 64
// is statically rejected with REJECTION_BY_GATEWAY in both artifacts.
#[test]
fn non_entry_arity65_rejected_both() {
    assert_parity_outcome("t177_b1_arity65_reject", "outcome: REJECTION_BY_GATEWAY");
}

// 2. Boundary: arity(B1) == f_max == 64 still succeeds identically.
#[test]
fn non_entry_arity64_ok_both() {
    assert_parity_outcome("t177_b1_arity64_ok", "outcome: SUCCESS");
    let rust = run_rust("t177_b1_arity64_ok");
    assert!(rust.contains("B_hat = 44"), "arity64 B_hat: {rust}");
    assert!(rust.contains("Work(E) = 44 U"), "arity64 Work: {rust}");
}

// 3. Tight profile: arity(B1) = 33 > f_max = 32 (qir-prof-strict-1) rejects.
#[test]
fn strict_non_entry_arity33_rejected_both() {
    assert_parity_outcome("t177_strict_b1_arity33_reject", "outcome: REJECTION_BY_GATEWAY");
}
