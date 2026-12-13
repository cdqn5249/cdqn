//! T180: `OP_CALL` callee interiors folded INSIDE the `B_hat`/`bhat_scc`
//! DP (Rust == Python). The interior extra (`folded[cid] - gateway`) is
//! priced at every traversal of an `OP_CALL` site — inside loop bodies and
//! callee CFGs alike (computed bottom-up, descending cid) — instead of the
//! former flat post-DP sum over emitted sites. The T180-preflight
//! false-admission shapes now execute cleanly within the bound, mutually
//! exclusive branches price the max arm rather than the sum, and transitive
//! folding through a loop inside a callee prices the nested interior per
//! traversal. Text `.cbor.b64` fixtures only; frozen corpus untouched.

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
    let p = std::env::temp_dir().join(format!("qnir_t180_{name}"));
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

// 1a. Loop at the profile ceiling calling a callee: interior priced per
// traversal (456 U bound; was 344 U flat-folded with fuel exhaustion).
#[test]
fn loop_call_trip8_in_dp_folding() {
    assert_case("t180_loop_call_trip8", &[
        "B_hat = 456", "Work(E) = 412 U", "outcome: SUCCESS",
    ]);
}

// 1b. Huge interior (12 adds) inside a trip(3) loop: bound 1248 U
// (was 432 U flat-folded, fuel exhausted).
#[test]
fn loop_big_interior_in_dp_folding() {
    assert_case("t180_loop_biginterior_trip3", &[
        "B_hat = 1248", "Work(E) = 456 U", "outcome: SUCCESS",
    ]);
}

// 2. Mutually exclusive match arms calling distinct callees: bound prices
// the max arm (112 U, the executed big arm), not the flat sum (was 130 U).
#[test]
fn match_arms_price_max_not_sum() {
    assert_case("t180_match_arms_max", &[
        "B_hat = 112", "Work(E) = 112 U", "outcome: SUCCESS",
    ]);
}

// 3. Nested OP_CALL inside a loop inside a callee: transitive bottom-up
// folding prices the leaf interior at both loop traversals of callee 0
// (bound 126 U); execution completes 122 U before the trip-ceiling latch.
#[test]
fn nested_loop_in_callee_transitive_folding() {
    assert_case("t180_nested_loop_in_callee", &[
        "B_hat = 126", "Work(E) = 122 U",
        "outcome: EXPRESSION_TOO_COMPLEX", "cause: trip ceiling exceeded",
    ]);
}
