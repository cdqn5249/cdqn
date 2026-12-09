//! T124: irreducible / multi-entry cyclic SCC gating (Rust == Python).
//! Pre-fix, the first two envelopes were admitted with a finite `B_hat` in
//! Rust (and crashed Python's SCC DP); post-fix both are the typed admission
//! refusal in both artifacts, while the reducible multi-edge-header loop is
//! admitted bit-for-bit. Text `.cbor.b64` fixtures only; frozen corpus untouched.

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
    let p = std::env::temp_dir().join(format!("qnir_t124_{name}"));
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
fn assert_admission_refused(n: &str) {
    let rust = run_rust(n);
    let py = run_py(n);
    for (who, out) in [("rust", &rust), ("python", &py)] {
        assert!(out.contains("B_hat = null"), "{who} {n} not a refusal: {out}");
        assert!(out.contains("outcome: EXPRESSION_TOO_COMPLEX"), "{who} {n}: {out}");
        assert!(out.contains("cause: admission refused: B_hat > W_budget"), "{who} {n}: {out}");
        assert!(!out.contains("panicked"), "{who} {n} panic: {out}");
        assert!(!out.contains("Traceback"), "{who} {n} traceback: {out}");
        assert!(!out.contains("EVAL_FAIL"), "{who} {n} eval fail: {out}");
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

// 1. Multi-entry irreducible {1,2}: entries 1 and 2 from block 0.
#[test]
fn multi_entry_irreducible_scc_refused_in_both() {
    assert_admission_refused("t124_multi_entry_irreducible.cbor");
}

// 2. Single entry into {1,2,3} (entry header 1), but inner cycle 2<->3 has
// no dominator back-edge: a cycle remains after back-edge removal.
#[test]
fn single_entry_inner_irreducible_cycle_refused_in_both() {
    assert_admission_refused("t124_single_entry_inner_irreducible.cbor");
}

// 3. Reducible: two external edges into the same single header (self-loop)
// remain admitted with the unchanged bound.
#[test]
fn reducible_multi_edge_single_header_admitted_in_both() {
    assert_success("t124_reducible_multi_edge_header.cbor");
    let rust = run_rust("t124_reducible_multi_edge_header.cbor");
    assert!(rust.contains("B_hat = 40"), "reducible header B_hat: {rust}");
    assert!(rust.contains("Work(E) = 36 U"), "reducible header Work(E): {rust}");
    assert!(rust.contains("n = 4"), "reducible header n: {rust}");
}
