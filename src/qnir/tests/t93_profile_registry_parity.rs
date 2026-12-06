//! T93: closed `V.prof` profile registry in `--eval-cbor` (Rust + Python).
//! Unknown profile, `enc > enc_max`, `!may_emit` with `OP_EMIT`, and declared
//! call ceilings are the typed `REJECTION_BY_GATEWAY`; registered profiles
//! resolve to the committed numeric parameters. Text `.cbor.b64` fixtures
//! only. No `src/qnlangc*` change; frozen corpus untouched.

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
    let p = std::env::temp_dir().join(format!("qnir_t93_{name}"));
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
            || l.starts_with("final P1") || l.starts_with("qir-trace-root-1")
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

// 1. Unknown V.prof -> REJECTION_BY_GATEWAY in both.
#[test]
fn unknown_profile_is_rejected_in_both() { assert_rejected("t93_unknown_prof.cbor"); }

// 2. qir-prof-pure-1: may_emit=false rejects OP_EMIT; without it SUCCESS
// (identical B_hat & P1 across artifacts).
#[test]
fn pure_profile_emit_capability() {
    assert_rejected("t93_pure_emit.cbor");
    assert_success("t93_pure_no_emit.cbor");
    let rust = run_rust("t93_pure_no_emit.cbor");
    assert!(rust.contains("B_hat = 32"), "pure no-emit B_hat: {rust}");
    assert!(rust.contains("final P1 = cda7f5c17abce82e760aa7f1dbaa01a1bab84a1f0501120f1e74c420ceb2e77e"), "pure no-emit P1: {rust}");
}

// 3. qir-prof-strict-1 (enc_max=qir-enc-4, c_max=4) rejects a qir-enc-5
// envelope and a 5-callee chain, but admits a valid qir-enc-4 program.
#[test]
fn strict_profile_encoding_and_call_ceilings() {
    assert_rejected("t93_strict_enc5.cbor");
    assert_rejected("t93_strict_depth5.cbor");
    assert_success("t93_strict_ok.cbor");
    let rust = run_rust("t93_strict_ok.cbor");
    assert!(rust.contains("B_hat = 44"), "strict ok B_hat: {rust}");
    assert!(rust.contains("final P1 = cc66eac04dfcac1816cfa8b8b0004a41234bd58a215503c9084efad162d0e300"), "strict ok P1: {rust}");
}
