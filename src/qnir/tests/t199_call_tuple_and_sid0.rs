//! T199: OP_CALL/OP_RET tuple boundary parity (§8.2/§8.2.1 as amended
//! at draft.36.10) and the Python sid-0 trace guard. Tuple arguments
//! (rtag=3) bind at OP_CALL, sole tuple returns bind, retc>=2 packs
//! validated scalar/tuple members into one TAG_TUPLE; zoom (rtag=4)
//! and mismatched sigs reject EXPRESSION_TOO_COMPLEX identically in
//! Rust and Python. Text `.cbor.b64` fixtures; 84/84 corpus untouched
//! (no committed vector exercises these paths).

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
    let p = std::env::temp_dir().join(format!("qnir_t199_{name}"));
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
fn trace_lines(out: &str) -> Vec<String> {
    out.lines().filter(|l| l.starts_with("trace[")).map(|l| l.trim().to_string()).collect()
}
fn key_lines(out: &str) -> Vec<String> {
    out.lines().filter(|l| {
        l.starts_with("B_hat") || l.starts_with("outcome:") || l.starts_with("cause:")
            || l.starts_with("Work(E)") || l.starts_with("n = ")
            || l.starts_with("final P1") || l.starts_with("qir-trace-root-1")
            || l.starts_with("receipts:")
    }).map(|l| l.trim().to_string()).collect()
}
fn assert_clean(who: &str, n: &str, out: &str) {
    assert!(!out.contains("panicked"), "{who} {n} panic: {out}");
    assert!(!out.contains("Traceback"), "{who} {n} traceback: {out}");
    assert!(!out.contains("EVAL_FAIL"), "{who} {n} eval fail: {out}");
}
fn assert_success_parity(n: &str) -> (String, String) {
    let rust = run_rust(n);
    let py = run_py(n);
    assert_clean("rust", n, &rust);
    assert_clean("python", n, &py);
    assert!(rust.contains("outcome: SUCCESS"), "rust {n}:\n{rust}");
    assert!(py.contains("outcome: SUCCESS"), "python {n}:\n{py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "{n} key parity\nrust={rust}\npy={py}");
    assert_eq!(trace_lines(&rust), trace_lines(&py), "{n} trace parity (exact, no normalization)\nrust={rust}\npy={py}");
    (rust, py)
}
fn assert_rejected_parity(n: &str) {
    let rust = run_rust(n);
    let py = run_py(n);
    assert_clean("rust", n, &rust);
    assert_clean("python", n, &py);
    for (who, out) in [("rust", &rust), ("python", &py)] {
        assert!(out.contains("outcome: EXPRESSION_TOO_COMPLEX"), "{who} {n} outcome:\n{out}");
        assert!(out.contains("cause: EXPRESSION_TOO_COMPLEX"), "{who} {n} cause:\n{out}");
    }
    assert_eq!(key_lines(&rust), key_lines(&py), "{n} rejection key parity\nrust={rust}\npy={py}");
}

#[test]
fn tuple_arg_binds_and_field_reads_in_callee() {
    let (rust, _) = assert_success_parity("t199_tuple_arg.cbor");
    assert!(
        rust.lines().any(|l| l.contains("prog=1") && l.contains("op=FIELD(4)") && l.contains("out=9")),
        "callee FIELD idx1 must render 9:\n{rust}"
    );
}

#[test]
fn sole_tuple_ret_binds_and_unpacks() {
    let (rust, _) = assert_success_parity("t199_tuple_ret.cbor");
    assert!(
        rust.lines().any(|l| l.contains("prog=0") && l.contains("op=FIELD(4)") && l.contains("out=9")),
        "caller FIELD idx1 must render 9:\n{rust}"
    );
}

#[test]
fn multi_ret_scalar_packing() {
    let (rust, _) = assert_success_parity("t199_multi_ret.cbor");
    assert!(rust.contains("op=FIELD(4)") && rust.contains("out=7"), "pack member 0:\n{rust}");
    assert!(rust.contains("op=FIELD(4)") && rust.contains("out=9"), "pack member 1:\n{rust}");
}

#[test]
fn multi_ret_scalar_tuple_packing() {
    let (rust, _) = assert_success_parity("t199_multi_ret_mixed.cbor");
    assert!(
        rust.lines().any(|l| l.contains("op=FIELD(4)") && l.contains("out=2")),
        "nested tuple member must unpack to 2:\n{rust}"
    );
}

#[test]
fn zoom_arg_rejected_both() {
    assert_rejected_parity("t199_zoom_arg.cbor");
}

#[test]
fn zoom_ret_rejected_both() {
    assert_rejected_parity("t199_zoom_ret.cbor");
}

#[test]
fn mismatched_tuple_sigs_rejected_both() {
    assert_rejected_parity("t199_mismatch_arg.cbor");
    assert_rejected_parity("t199_mismatch_ret.cbor");
}

#[test]
fn sid0_scalar_trace_parity() {
    let (rust, py) = assert_success_parity("t199_sid0.cbor");
    for (who, out) in [("rust", &rust), ("python", &py)] {
        assert!(
            out.lines().any(|l| l.contains("op=CONST(1)") && l.contains("out=42")),
            "{who} sid-0 CONST must render out=42 (not none):\n{out}"
        );
    }
}
