//! T127: exact simultaneous-liveness `F_max` (Rust == Python, draft.36.3).
//! Genuinely simultaneous peaks: `peak == f_max` succeeds and
//! `peak == f_max + 1` is the typed `REJECTION_BY_GATEWAY` in both artifacts
//! at `f_max=64` (calls) and `f_max=32` (strict), plus multi-block callees
//! (peak carried across a `BR`, and total-definitions > 64 with peak <= 64
//! admitted). Text `.cbor.b64` fixtures only; frozen corpus untouched.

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
    let p = std::env::temp_dir().join(format!("qnir_t127_{name}"));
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
fn assert_rejected(n: &str) {
    let rust = run_rust(n);
    let py = run_py(n);
    for (who, out) in [("rust", &rust), ("python", &py)] {
        assert!(out.contains("outcome: REJECTION_BY_GATEWAY"), "{who} {n}: {out}");
        assert!(out.contains("cause: REJECTION_BY_GATEWAY"), "{who} {n}: {out}");
        assert!(!out.contains("panicked"), "{who} {n} panic: {out}");
        assert!(!out.contains("Traceback"), "{who} {n} traceback: {out}");
    }
    assert_eq!(key_lines(&rust), key_lines(&py), "{n} Rust/Python parity\nrust={rust}\npy={py}");
}
fn assert_success(n: &str) {
    let rust = run_rust(n);
    let py = run_py(n);
    for (who, out) in [("rust", &rust), ("python", &py)] {
        assert!(out.contains("outcome: SUCCESS"), "{who} {n}: {out}");
        assert!(out.contains("cause: NONE"), "{who} {n}: {out}");
    }
    assert_eq!(key_lines(&rust), key_lines(&py), "{n} Rust/Python parity\nrust={rust}\npy={py}");
}

// qir-prof-ext-calls-1: f_max = 64. argc = 1; arg + N CONSTs all live until
// the left-fold ADD chain consumes them (peak = N + 1 before the first ADD).
#[test]
fn calls_profile_simultaneous_peak_boundary() {
    assert_success("t127_peak64_ok.cbor");
    assert_rejected("t127_peak65_reject.cbor");
    let rust = run_rust("t127_peak64_ok.cbor");
    assert!(rust.contains("B_hat = 544"), "peak64 B_hat: {rust}");
}

// qir-prof-strict-1: f_max = 32 — the ceiling is profile-declared.
#[test]
fn strict_profile_simultaneous_peak_boundary() {
    assert_success("t127_peak32_ok.cbor");
    assert_rejected("t127_peak33_reject.cbor");
    let rust = run_rust("t127_peak32_ok.cbor");
    assert!(rust.contains("B_hat = 288"), "peak32 B_hat: {rust}");
}

// Multi-block: 65 values (cond + 64 operands) live across the BR into the
// summing block => peak 65 rejected; and a two-block callee with 159 total
// definitions but peak 41 admitted (total count is not the F_max quantity).
#[test]
fn multiblock_peak_liveness() {
    assert_rejected("t127_multiblock_peak65_reject.cbor");
    assert_success("t127_multiblock_total_over64_ok.cbor");
    let rust = run_rust("t127_multiblock_total_over64_ok.cbor");
    assert!(rust.contains("B_hat = 680"), "multiblock ok B_hat: {rust}");
}
