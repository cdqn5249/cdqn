//! T91: execution-path panics/crashes become typed `EXPRESSION_TOO_COMPLEX`.
//! Rust `qnir --eval-cbor` == Python `qnir_ref.py --eval-cbor` with identical
//! outcome, cause, B_hat, Work(E), n, final P1, trace-root. Text .cbor.b64
//! fixtures only. No src/qnlangc, no golden change.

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
        if bits >= 8 { bits -= 8; out.push(((buf >> bits) & 0xff) as u8); }
    }
    out
}
fn qnir_bin() -> PathBuf { PathBuf::from(env!("CARGO_BIN_EXE_qnir")) }
fn fixtures() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures") }
fn py_script() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("qnir-py").join("qnir_ref.py") }
fn fixture_path(name: &str) -> PathBuf {
    let bytes = b64_decode(&std::fs::read_to_string(fixtures().join(format!("{name}.b64"))).unwrap());
    let p = std::env::temp_dir().join(format!("qnir_t91_{name}"));
    std::fs::write(&p, &bytes).unwrap();
    p
}
fn run_rust(n: &str) -> String {
    let o = Command::new(qnir_bin()).arg("--eval-cbor").arg(fixture_path(n))
        .arg("--budget").arg("200000").output().expect("qnir");
    String::from_utf8_lossy(&o.stdout).to_string()
}
fn run_py(n: &str) -> String {
    let o = Command::new("python").arg(py_script()).arg("--eval-cbor").arg(fixture_path(n))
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
fn assert_typed(n: &str) {
    let rust = run_rust(n);
    let py = run_py(n);
    for (who, out) in [("rust", &rust), ("python", &py)] {
        assert!(out.contains("outcome: EXPRESSION_TOO_COMPLEX"), "{who} {n}: {out}");
        assert!(out.contains("cause: EXPRESSION_TOO_COMPLEX"), "{who} {n}: {out}");
        assert!(!out.contains("panicked"), "{who} {n} panic: {out}");
        assert!(!out.contains("Traceback"), "{who} {n} traceback: {out}");
        assert!(!out.contains("TypeError"), "{who} {n} TypeError: {out}");
        assert!(!out.contains("IndexError"), "{who} {n} IndexError: {out}");
        assert!(!out.contains("EVAL_FAIL"), "{who} {n} crash: {out}");
    }
    assert_eq!(key_lines(&rust), key_lines(&py), "{n} Rust/Python parity\nrust={rust}\npy={py}");
}

#[test]
fn const_i128_min_is_typed_fatal() { assert_typed("const_min.cbor"); }

#[test]
fn div_mod_min_over_minus_one_is_typed_fatal() {
    assert_typed("div_min.cbor");
    assert_typed("mod_min.cbor");
}

#[test]
fn field_oob_and_nontuple_are_typed_fatal() {
    assert_typed("field_oob.cbor");
    assert_typed("field_nontuple.cbor");
}

#[test]
fn cmp_zoom_with_tuple_is_typed_fatal() { assert_typed("cmp_zoom_tuple.cbor"); }
