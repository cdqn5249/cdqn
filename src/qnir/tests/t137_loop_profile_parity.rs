//! T137: `qir-prof-loop-1` (`trip_ceiling = 8`, draft.4) Rust==Python parity.
//! A reducible back-edge loop runs to 2 traversals under trip=8 but dies on
//! the 2nd under trip=1 (bootstrap), dies on the 9th under trip=8, and a
//! nested k=4 back-edge SCC refuses pre-DP (`9^4 > s_max`) under loop-1.
//! Text `.cbor.b64` fixtures only; frozen corpus untouched.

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
    let p = std::env::temp_dir().join(format!("qnir_t137_{name}"));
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
fn assert_parity(n: &str) {
    let rust = run_rust(n);
    let py = run_py(n);
    for (who, out) in [("rust", &rust), ("python", &py)] {
        assert!(!out.contains("panicked"), "{who} {n} panic: {out}");
        assert!(!out.contains("Traceback"), "{who} {n} traceback: {out}");
        assert!(!out.contains("EVAL_FAIL"), "{who} {n} eval fail: {out}");
    }
    assert_eq!(key_lines(&rust), key_lines(&py), "{n} Rust/Python parity\nrust={rust}\npy={py}");
}

// 1. Two back-edge traversals (limit 3) under trip_ceiling=8: admitted.
#[test]
fn loop3_under_trip8_succeeds() {
    assert_parity("t137_loop3_loop1_ok.cbor");
    let rust = run_rust("t137_loop3_loop1_ok.cbor");
    assert!(rust.contains("outcome: SUCCESS"), "loop3 outcome: {rust}");
    assert!(rust.contains("B_hat = 148"), "loop3 B_hat: {rust}");
    assert!(rust.contains("Work(E) = 76 U"), "loop3 Work(E): {rust}");
}

// 2. Nine back-edge traversals needed (limit 10) under trip=8: the 9th
// traversal exceeds the ceiling — identical typed fatal in both.
#[test]
fn loop10_under_trip8_dies_on_ninth_traversal() {
    assert_parity("t137_loop10_loop1_trip_exceeded.cbor");
    let rust = run_rust("t137_loop10_loop1_trip_exceeded.cbor");
    assert!(rust.contains("outcome: EXPRESSION_TOO_COMPLEX"), "loop10 outcome: {rust}");
    assert!(rust.contains("cause: trip ceiling exceeded"), "loop10 cause: {rust}");
}

// 3. Same loop under qir-prof-ext-bootstrap-1 (trip_ceiling=1): dies on the
// 2nd traversal.
#[test]
fn loop3_under_trip1_dies_on_second_traversal() {
    assert_parity("t137_loop3_bootstrap_trip1_exceeded.cbor");
    let rust = run_rust("t137_loop3_bootstrap_trip1_exceeded.cbor");
    assert!(rust.contains("outcome: EXPRESSION_TOO_COMPLEX"), "loop3-boot outcome: {rust}");
    assert!(rust.contains("cause: trip ceiling exceeded"), "loop3-boot cause: {rust}");
    assert!(rust.contains("B_hat = 64"), "loop3-boot B_hat: {rust}");
}

// 4. Nested k=4 back-edge SCC under loop-1: (8+1)^4 = 6561 > s_max=4096
// refuses pre-DP — B_hat null admission refusal, identical in both.
#[test]
fn nested4_under_trip8_refused_pre_dp() {
    assert_parity("t137_nested4_loop1_predp_refused.cbor");
    let rust = run_rust("t137_nested4_loop1_predp_refused.cbor");
    assert!(rust.contains("B_hat = null"), "nested4 B_hat: {rust}");
    assert!(rust.contains("outcome: EXPRESSION_TOO_COMPLEX"), "nested4 outcome: {rust}");
    assert!(rust.contains("cause: admission refused: B_hat > W_budget"), "nested4 cause: {rust}");
}
