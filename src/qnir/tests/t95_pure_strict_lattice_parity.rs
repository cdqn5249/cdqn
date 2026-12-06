//! T95: `qir-prof-pure-strict-1` closes the DCC meet-semilattice
//! (`docs/dcc_profile.md`): `enc_max=qir-enc-4`, `may_emit=false`,
//! `s_max=1024`, `trip_ceiling=1`, `c_max=4`, `f_max=32`, `gateway=20`.
//! Rust `qnir --eval-cbor` == Python `qnir_ref.py --eval-cbor` for the
//! emit / enc-5 / depth-5 rejections and a valid pure qir-enc-4 success.
//! Text `.cbor.b64` fixtures only. No `src/qnlangc*` change.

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
    let p = std::env::temp_dir().join(format!("qnir_t95_{name}"));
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

// may_emit=false rejects OP_EMIT in both artifacts.
#[test]
fn pure_strict_rejects_emit() { assert_rejected("t95_pure_strict_emit.cbor"); }

// enc_max=qir-enc-4 rejects a qir-enc-5 envelope in both artifacts.
#[test]
fn pure_strict_rejects_enc5() { assert_rejected("t95_pure_strict_enc5.cbor"); }

// c_max=4 rejects a depth-5 call chain in both artifacts.
#[test]
fn pure_strict_rejects_depth5() { assert_rejected("t95_pure_strict_depth5.cbor"); }

// A valid pure qir-enc-4 program within bounds succeeds identically.
#[test]
fn pure_strict_admits_valid_enc4() {
    let rust = run_rust("t95_pure_strict_ok.cbor");
    let py = run_py("t95_pure_strict_ok.cbor");
    for (who, out) in [("rust", &rust), ("python", &py)] {
        assert!(out.contains("outcome: SUCCESS"), "{who}: {out}");
        assert!(out.contains("cause: NONE"), "{who}: {out}");
    }
    assert!(rust.contains("B_hat = 32"), "B_hat: {rust}");
    assert!(rust.contains("final P1 = 9844dbee2769d78792189660c600cd2af14fecff9380261eda70f0ba16093fe7"), "P1: {rust}");
    assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python parity\nrust={rust}\npy={py}");
}
