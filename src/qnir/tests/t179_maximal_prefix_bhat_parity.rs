//! T179: maximal-prefix `B_hat` DP (Rust == Python, §3.4 draft.8.3.3).
//! A pruned back-edge latch terminates the priced prefix before the latch
//! charge (all preceding transitions priced), so an always-repeating loop
//! body's second partial entry is inside the bound: the scalar analog's
//! `B_hat` is 68 U (was 64 U exit-only) and its `imm=0` variant charges
//! exactly 68 U of completed work before the trip-ceiling rejection at the
//! latch — the fuel backstop never fires on completed transitions of an
//! admitted Intent, and the typed cause is `trip ceiling exceeded`.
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
    let bytes = b64_decode(&std::fs::read_to_string(fixtures().join(format!("{name}.cbor.b64"))).unwrap());
    let p = std::env::temp_dir().join(format!("qnir_t179_{name}"));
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
fn assert_case(n: &str, expected: &[&str]) {
    let rust = run_rust(n);
    let py = run_py(n);
    for (who, out) in [("rust", &rust), ("python", &py)] {
        assert!(!out.contains("panicked"), "{who} {n} panic: {out}");
        assert!(!out.contains("Traceback"), "{who} {n} traceback: {out}");
        assert!(!out.contains("EVAL_FAIL"), "{who} {n} eval fail: {out}");
        for e in expected {
            assert!(out.contains(e), "{who} {n} missing {e}: {out}");
        }
    }
    assert_eq!(key_lines(&rust), key_lines(&py), "{n} Rust/Python parity\nrust={rust}\npy={py}");
}

// 1a. Scalar control: B_hat is the maximal-prefix 68 U; the exit execution
// charges 64 U and succeeds within it.
#[test]
fn scalar_control_bhat68_ok() {
    assert_case("t179_scalar_imm1_ok", &["B_hat = 68", "Work(E) = 64 U", "outcome: SUCCESS"]);
}

// 1b. Scalar variant: the second body entry completes (Work(E) = B_hat),
// then the latch rejects with the typed trip-ceiling cause — no fuel
// exhaustion on completed transitions.
#[test]
fn scalar_variant_trip_at_bound() {
    assert_case("t179_scalar_imm0_trip68", &[
        "B_hat = 68", "Work(E) = 68 U",
        "outcome: EXPRESSION_TOO_COMPLEX", "cause: trip ceiling exceeded",
    ]);
}

// 2a. Reducible multi-branch loop, control: exit path 72 U inside the
// maximal-prefix bound 84 U.
#[test]
fn multibranch_control_bhat84_ok() {
    assert_case("t179_multibranch_imm1_ok", &["B_hat = 84", "Work(E) = 72 U", "outcome: SUCCESS"]);
}

// 2b. Multi-branch variant: the long body is entered twice (second entry
// priced up to the latch), completing exactly 84 U before trip rejection.
#[test]
fn multibranch_variant_trip_at_bound() {
    assert_case("t179_multibranch_imm0_trip84", &[
        "B_hat = 84", "Work(E) = 84 U",
        "outcome: EXPRESSION_TOO_COMPLEX", "cause: trip ceiling exceeded",
    ]);
}
