//! T63: frame isolation regressions for nested OP_CALL. The fixtures are
//! emitted from QnLang programs whose computed result indexes a len-1 array;
//! the old shared-`current` behaviour produced a wrong value and trapped.

use std::path::PathBuf;
use std::process::Command;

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
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(format!("{name}.cbor"));
    assert!(fixture.exists(), "missing fixture {}", fixture.display());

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
        "122",
        "21",
        "6413af47c088a82aece20be0f1126af5a259651739c4eb0a6608268a79e8346f",
    );
}

#[test]
fn three_level_nested_call_preserves_all_suspended_callers() {
    // f0(5)=5+f1(6)=5+(6+f2(7))=5+(6+8)=19; both f0 and f1 reuse locals
    // after their child returns.
    run_fixture(
        "nested_frame_three",
        "146",
        "26",
        "dd1cecb4cfc36d57554734f68ee7de98d769b2c59eebe6bd66ef98166f178333",
    );
}
