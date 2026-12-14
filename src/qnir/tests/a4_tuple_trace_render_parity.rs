//! T197 (A4): OP_TUPLE / non-int trace-render parity. Rust `out=`
//! rendering matched to Python `_out_summary`: a defining instruction
//! whose result is a tuple/zoom (non-int) or undefined renders
//! `out=none` in BOTH artifacts, never a silent `out=0`. The assertion
//! is byte-identical `trace[` lines with NO normalization (the T193
//! stage2 workaround in src/qnlangc tests is not applied here), plus
//! identical key lines and trace root. Text `.cbor.b64` fixtures;
//! frozen 84/84 corpus untouched (`out=` never enters a canonical
//! record, so the trace root 369ada2b...5866 is unaffected).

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
    let p = std::env::temp_dir().join(format!("qnir_a4_{name}"));
    std::fs::write(&p, &bytes).unwrap();
    p
}
fn run_rust(n: &str) -> String {
    let o = Command::new(qnir_bin()).arg("--eval-cbor").arg(fixture_path(n))
        .arg("--budget").arg("1000").output().expect("qnir");
    String::from_utf8_lossy(&o.stdout).to_string()
}
fn run_py(n: &str) -> String {
    let o = Command::new("python").arg(py_script()).arg("--eval-cbor").arg(fixture_path(n))
        .arg("--budget").arg("1000").output().expect("qnir_ref.py");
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
    assert!(out.contains("outcome: SUCCESS"), "{who} {n} outcome: {out}");
}

// CONST zoom (sid0), CONST 7, CONST 9, TUPLE (sid3), FIELD idx1 -> 9,
// EMIT, HALT. The genuine non-int branch is exercised at sid3 (sid != 0);
// the sid0 zoom line renders none in both artifacts as well.
#[test]
fn tuple_trace_render_parity() {
    let n = "a4_tuple_field.cbor";
    let rust = run_rust(n);
    let py = run_py(n);
    assert_clean("rust", n, &rust);
    assert_clean("python", n, &py);
    for (who, out) in [("rust", &rust), ("python", &py)] {
        assert!(
            out.lines().any(|l| l.contains("op=TUPLE(3)") && l.contains("out=none")),
            "{who} {n} TUPLE out=none missing:\n{out}"
        );
        assert!(
            out.lines().any(|l| l.contains("op=FIELD(4)") && l.contains("out=9")),
            "{who} {n} FIELD out=9 missing:\n{out}"
        );
    }
    assert_eq!(trace_lines(&rust), trace_lines(&py), "{n} Rust/Python trace parity (no normalization)\nrust={rust}\npy={py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "{n} Rust/Python key parity\nrust={rust}\npy={py}");
}

// Two zoom CONSTs (sid0 + sid1) then HALT: every defining line is a
// non-int result and must render out=none in both artifacts.
#[test]
fn zoom_const_trace_render_parity() {
    let n = "a4_zoom_const.cbor";
    let rust = run_rust(n);
    let py = run_py(n);
    assert_clean("rust", n, &rust);
    assert_clean("python", n, &py);
    for (who, out) in [("rust", &rust), ("python", &py)] {
        let const_lines: Vec<&str> = out.lines().filter(|l| l.contains("op=CONST(1)")).collect();
        assert_eq!(const_lines.len(), 2, "{who} {n} CONST line count:\n{out}");
        assert!(
            const_lines.iter().all(|l| l.contains("out=none")),
            "{who} {n} zoom CONST out=none missing:\n{out}"
        );
    }
    assert_eq!(trace_lines(&rust), trace_lines(&py), "{n} Rust/Python trace parity (no normalization)\nrust={rust}\npy={py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "{n} Rust/Python key parity\nrust={rust}\npy={py}");
}
