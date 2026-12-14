//! T202: O(1) `key_bnd` enforcement via the sorted tail
//! (qnir_calls draft.36.10 → draft.36.11). Container pairs are
//! strictly ascending by construction at every mutator, so the
//! maximum key is the last pair: keys [5, 200] against `key_bnd=128`
//! rejects from the tail (not the first key), [5, 100] passes, and
//! the empty table passes `key_bnd=0` — identical verdicts in Rust
//! and Python, with the pre-existing `t188_key_mismatch` fixture
//! still rejecting exactly as before. Text `.cbor.b64` fixtures;
//! 84/84 corpus untouched (canonical bytes and charges unchanged).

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
    let p = std::env::temp_dir().join(format!("qnir_t202_{name}"));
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
            || l.starts_with("receipts:")
    }).map(|l| l.trim().to_string()).collect()
}
fn assert_clean(who: &str, n: &str, out: &str) {
    assert!(!out.contains("panicked"), "{who} {n} panic: {out}");
    assert!(!out.contains("Traceback"), "{who} {n} traceback: {out}");
    assert!(!out.contains("EVAL_FAIL"), "{who} {n} eval fail: {out}");
}
fn assert_outcome_parity(n: &str, outcome: &str) {
    let rust = run_rust(n);
    let py = run_py(n);
    assert_clean("rust", n, &rust);
    assert_clean("python", n, &py);
    for (who, out) in [("rust", &rust), ("python", &py)] {
        assert!(out.contains(&format!("outcome: {outcome}")), "{who} {n} outcome:\n{out}");
    }
    assert_eq!(key_lines(&rust), key_lines(&py), "{n} key parity\nrust={rust}\npy={py}");
}

#[test]
fn key_tail_rejects_above_bound() {
    // Keys [5, 200] vs key_bnd=128: the first key passes, the tail
    // (200) rejects — proves the check reads the maximum, not [0].
    assert_outcome_parity("t202_key_tail_reject.cbor", "EXPRESSION_TOO_COMPLEX");
}

#[test]
fn key_tail_passes_at_or_below_bound() {
    assert_outcome_parity("t202_key_tail_pass.cbor", "SUCCESS");
}

#[test]
fn empty_table_passes_zero_key_bound() {
    assert_outcome_parity("t202_key_empty_pass.cbor", "SUCCESS");
}

#[test]
fn t188_key_mismatch_still_rejects() {
    // Pre-existing fixture (key 200 vs sig key_bnd 128 on an edge):
    // verdict and key lines unchanged by the O(1) tail check.
    assert_outcome_parity("t188_key_mismatch.cbor", "EXPRESSION_TOO_COMPLEX");
}
