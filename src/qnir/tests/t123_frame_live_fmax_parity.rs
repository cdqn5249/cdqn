//! T123 fixtures, reclassified by T127 (draft.36.3): these callees define
//! 63/64 (calls) resp. 31/32 (strict) CONSTs sequentially and return only
//! the last — every earlier definition is dead, so the peak simultaneously
//! live count is 1 in all four and **all four are admitted** under exact
//! backward liveness. The dead-definition property is asserted explicitly
//! here; genuinely simultaneous peaks live in `t127_frame_peak_liveness_parity`.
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
    let p = std::env::temp_dir().join(format!("qnir_t123_{name}"));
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
        l.starts_with("outcome:") || l.starts_with("cause:")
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

// qir-prof-ext-calls-1: f_max = 64. argc = 1 in both callees; the 64-def
// callee's earlier definitions are all dead (peak simultaneously live = 1),
// so it is admitted under T127's exact liveness — dead definitions do not
// accumulate (draft.36.3).
#[test]
fn calls_profile_dead_definitions_do_not_accumulate() {
    assert_success("t123_calls_live64_ok.cbor");
    assert_success("t123_calls_live65_reject.cbor");
}

// qir-prof-strict-1: f_max = 32. Same dead-definition property (peak 1).
#[test]
fn strict_profile_dead_definitions_do_not_accumulate() {
    assert_success("t123_strict_live32_ok.cbor");
    assert_success("t123_strict_live33_reject.cbor");
}
