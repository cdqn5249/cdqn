//! T63: frame isolation regressions for nested OP_CALL. The fixtures are
//! emitted from QnLang programs whose computed result indexes a len-1 array;
//! the old shared-`current` behaviour produced a wrong value and trapped.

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

fn key_lines(out: &str) -> Vec<String> {
    out.lines()
        .filter(|l| {
            l.starts_with("B_hat")
                || l.starts_with("outcome:")
                || l.starts_with("Work(E)")
                || l.starts_with("n = ")
                || l.starts_with("final P1")
        })
        .map(|l| l.trim().to_string())
        .collect()
}

fn run_fixture(name: &str, expect_b_hat: &str, expect_n: &str, expect_p1: &str) {
    let b64_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(format!("{name}.cbor.b64"));
    assert!(b64_path.exists(), "missing fixture {}", b64_path.display());
    let bytes = b64_decode(&std::fs::read_to_string(&b64_path).unwrap());
    let fixture = std::env::temp_dir().join(format!("qnir_nf_{name}.cbor"));
    std::fs::write(&fixture, &bytes).unwrap();

    let rust = Command::new(env!("CARGO_BIN_EXE_qnir"))
        .arg("--eval-cbor")
        .arg(&fixture)
        .arg("--budget")
        .arg("8192")
        .output()
        .expect("run qnir");
    let rust_out = String::from_utf8_lossy(&rust.stdout).to_string();
    assert!(rust_out.contains("outcome: SUCCESS"), "{name}: {rust_out}");
    assert!(rust_out.contains(&format!("B_hat = {expect_b_hat}")), "{name}: {rust_out}");
    assert!(rust_out.contains(&format!("n = {expect_n}")), "{name}: {rust_out}");
    assert!(rust_out.contains(&format!("final P1 = {expect_p1}")), "{name}: {rust_out}");

    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("qnir-py")
        .join("qnir_ref.py");
    let py = Command::new("python")
        .arg(&script)
        .arg("--eval-cbor")
        .arg(&fixture)
        .arg("--budget")
        .arg("8192")
        .output()
        .expect("run qnir_ref.py");
    let py_out = String::from_utf8_lossy(&py.stdout).to_string();
    assert!(py_out.contains("outcome: SUCCESS"), "{name}: {py_out}");
    assert_eq!(key_lines(&rust_out), key_lines(&py_out), "{name} Rust==Python");
}

#[test]
fn two_level_nested_call_preserves_caller_sid_zero() {
    // outer(5) = 5 + inner(6) = 5 + 7 = 12; the old shared-current artifact
    // computed 13 because inner's argument overwrote outer's sid 0.
    run_fixture(
        "nested_frame_two",
        "102",
        "16",
        "9f4433956ea4812d0c3faf7ed9bb651e0e04a91128155c60498b4f5d225349f5",
    );
}

#[test]
fn three_level_nested_call_preserves_all_suspended_callers() {
    // f0(5)=5+f1(6)=5+(6+f2(7))=5+(6+8)=19; both f0 and f1 reuse locals
    // after their child returns.
    run_fixture(
        "nested_frame_three",
        "126",
        "21",
        "1fa2f451f94bab362927ab88f72ca5434edb8d1dc6f3c9b99ff0bcb66ffeb456",
    );
}
