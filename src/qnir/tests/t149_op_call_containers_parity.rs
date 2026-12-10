//! T149: `OP_CALL`/`OP_RET` `rtag = 2` linear container convention
//! (§8.2.1, draft.36.4) Rust==Python parity. Array/table move-in/out,
//! anti-aliasing invalidation, duplicate-arg and signature mismatches,
//! block-0 signature agreement, and disallowed-position rejection.
//! Text `.cbor.b64` fixtures only; frozen corpus untouched.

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
    let p = std::env::temp_dir().join(format!("qnir_t149_{name}"));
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
fn assert_parity(n: &str) {
    let rust = run_rust(n);
    let py = run_py(n);
    for (who, out) in [("rust", &rust), ("python", &py)] {
        assert!(!out.contains("panicked"), "{who} {n} panic: {out}");
        assert!(!out.contains("Traceback"), "{who} {n} traceback: {out}");
        assert!(!out.contains("EVAL_FAIL"), "{who} {n} eval fail: {out}");
    }
    assert_eq!(key_lines(&rust), key_lines(&py), "{n} Rust/Python parity\nrust={rust}\npy={py}");
}

// 1. Array passed in, callee appends via ARR_SET, returned array's length
// is read in the caller: SUCCESS with identical B_hat/Work in both.
#[test]
fn array_pass_return_succeeds() {
    assert_parity("t149_arr_pass_return.cbor");
    let rust = run_rust("t149_arr_pass_return.cbor");
    assert!(rust.contains("outcome: SUCCESS"), "arr outcome: {rust}");
    assert!(rust.contains("B_hat = 84"), "arr B_hat: {rust}");
    assert!(rust.contains("Work(E) = 84 U"), "arr Work: {rust}");
}

// 2. Table passed in, callee TBL_SETs a new key, caller TBL_GETs the
// original key from the returned table: SUCCESS parity.
#[test]
fn table_pass_return_succeeds() {
    assert_parity("t149_tbl_pass_return.cbor");
    let rust = run_rust("t149_tbl_pass_return.cbor");
    assert!(rust.contains("outcome: SUCCESS"), "tbl outcome: {rust}");
    assert!(rust.contains("B_hat = 88"), "tbl B_hat: {rust}");
    assert!(rust.contains("Work(E) = 88 U"), "tbl Work: {rust}");
}

// 3. Anti-aliasing: reading the moved caller sid after the call returns
// fails deterministically in both artifacts.
#[test]
fn moved_array_sid_is_invalidated() {
    assert_parity("t149_arr_alias_after_move.cbor");
    let rust = run_rust("t149_arr_alias_after_move.cbor");
    assert!(rust.contains("outcome: EXPRESSION_TOO_COMPLEX"), "alias outcome: {rust}");
    assert!(rust.contains("cause: undefined sid 4"), "alias cause: {rust}");
}

// 4. Passing the same container sid twice in one OP_CALL fails.
#[test]
fn duplicate_container_arg_rejected() {
    assert_parity("t149_arr_duplicate_arg.cbor");
    let rust = run_rust("t149_arr_duplicate_arg.cbor");
    assert!(rust.contains("outcome: EXPRESSION_TOO_COMPLEX"), "dup outcome: {rust}");
}

// 5a. Subtype mismatch: array instance vs table signature.
#[test]
fn subtype_mismatch_rejected() {
    assert_parity("t149_subtype_mismatch.cbor");
    let rust = run_rust("t149_subtype_mismatch.cbor");
    assert!(rust.contains("outcome: EXPRESSION_TOO_COMPLEX"), "subtype outcome: {rust}");
}

// 5b. Capacity mismatch: instance cap 16 vs declared cap 8.
#[test]
fn capacity_mismatch_rejected() {
    assert_parity("t149_cap_mismatch.cbor");
    let rust = run_rust("t149_cap_mismatch.cbor");
    assert!(rust.contains("outcome: EXPRESSION_TOO_COMPLEX"), "cap outcome: {rust}");
}

// 6. Key-9 arg sigs vs callee block-0 arg_bnds disagree (cap 8 vs 16):
// static illegality, identical EVAL_FAIL line in both artifacts.
#[test]
fn block0_signature_mismatch_rejected() {
    let rust = run_rust("t149_block0_sig_mismatch.cbor");
    let py = run_py("t149_block0_sig_mismatch.cbor");
    for (who, out) in [("rust", &rust), ("python", &py)] {
        assert!(!out.contains("panicked"), "{who} panic: {out}");
        assert!(!out.contains("Traceback"), "{who} traceback: {out}");
        assert!(
            out.contains("EVAL_FAIL callee block-0 arg_bnds mismatch (K6a)"),
            "{who} block0 mismatch line: {out}"
        );
    }
    assert_eq!(key_lines(&rust), key_lines(&py), "block0 Rust/Python parity");
}

// 7. rtag = 2 in a disallowed position (CONST bound): identical typed
// wire rejection in both artifacts.
#[test]
fn rtag2_in_const_bound_rejected() {
    assert_parity("t149_rtag2_const_disallowed.cbor");
    let rust = run_rust("t149_rtag2_const_disallowed.cbor");
    assert!(
        rust.contains("cause: E_WIRE_MISMATCH (unknown result type tag)"),
        "rtag2 const cause: {rust}"
    );
}
