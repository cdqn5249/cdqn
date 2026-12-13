//! T188: intra-frame container block-edge transfer (T187 specification:
//! semantics draft.8.5.4 §2.4, containers draft.34.4, calls draft.36.8
//! §8.2.1) Rust==Python parity. The wire C1 loop carries `rtag = 2` block
//! arguments across `B0 -> B1 -> B2 -> B1`; governed<->scalar edge binds
//! and subtype/cap/elem/key signature mismatches reject typed; a callee
//! interior edge and a container self-loop carry the governed instance
//! copy-on-write. Text `.cbor.b64` fixtures only; frozen corpus untouched.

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
    let p = std::env::temp_dir().join(format!("qnir_t188_{name}"));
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
fn assert_typed_reject(n: &str) {
    assert_parity(n);
    let rust = run_rust(n);
    assert!(rust.contains("outcome: EXPRESSION_TOO_COMPLEX"), "{n} outcome: {rust}");
    assert!(rust.contains("cause: EXPRESSION_TOO_COMPLEX"), "{n} cause: {rust}");
}

// 1. Wire C1: entry-stream loop carrying rtag=2 container block arguments
// B0 -> B1 -> B2 -> B1 -> B3; ARR_GET executes on the edge-carried instance.
#[test]
fn c1_wire_loop_succeeds() {
    assert_parity("t188_c1_wire_loop.cbor");
    let rust = run_rust("t188_c1_wire_loop.cbor");
    assert!(rust.contains("outcome: SUCCESS"), "c1 outcome: {rust}");
    assert!(rust.contains("B_hat = 106"), "c1 B_hat: {rust}");
    assert!(rust.contains("Work(E) = 94 U"), "c1 Work: {rust}");
    assert!(rust.contains("n = 16"), "c1 n: {rust}");
}

// 2. Governed container source into a scalar (rtag=1) block argument:
// typed rejection at the binding transition, never a pass as scalar 0.
#[test]
fn container_into_scalar_arg_rejected() {
    assert_typed_reject("t188_cont_into_scalar.cbor");
}

// 3. Scalar source into a container (rtag=2) block argument: typed reject.
#[test]
fn scalar_into_container_arg_rejected() {
    assert_typed_reject("t188_scalar_into_cont.cbor");
}

// 4. Subtype mismatch on the edge: ARRAY instance vs TABLE signature.
#[test]
fn subtype_mismatch_on_edge_rejected() {
    assert_typed_reject("t188_subtype_mismatch.cbor");
}

// 5. Capacity mismatch on the edge: instance cap 16 vs declared cap 8.
#[test]
fn cap_mismatch_on_edge_rejected() {
    assert_typed_reject("t188_cap_mismatch.cbor");
}

// 6. Element-bound mismatch on the edge: instance elem_bnd 255 vs 128.
#[test]
fn elem_mismatch_on_edge_rejected() {
    assert_typed_reject("t188_elem_mismatch.cbor");
}

// 7. Key-bound mismatch on the edge: table key 200 vs declared key_bnd 128.
#[test]
fn key_mismatch_on_edge_rejected() {
    assert_typed_reject("t188_key_mismatch.cbor");
}

// 8. Callee-interior edge (T118 shape + container): the callee's block 0
// jumps to block 1 carrying the moved-in container; ARR_GET executes there.
#[test]
fn callee_interior_edge_carries_container() {
    assert_parity("t188_callee_interior_edge.cbor");
    let rust = run_rust("t188_callee_interior_edge.cbor");
    assert!(rust.contains("outcome: SUCCESS"), "callee-edge outcome: {rust}");
    assert!(rust.contains("B_hat = 74"), "callee-edge B_hat: {rust}");
    assert!(rust.contains("Work(E) = 74 U"), "callee-edge Work: {rust}");
}

// 9. Self-loop carrying the container: the back-edge source is the block's
// own argument; simultaneous transfer (snapshot before mint) preserves it.
#[test]
fn self_loop_carries_container() {
    assert_parity("t188_self_loop_cont.cbor");
    let rust = run_rust("t188_self_loop_cont.cbor");
    assert!(rust.contains("outcome: SUCCESS"), "self-loop outcome: {rust}");
    assert!(rust.contains("B_hat = 106"), "self-loop B_hat: {rust}");
    assert!(rust.contains("Work(E) = 106 U"), "self-loop Work: {rust}");
    assert!(rust.contains("n = 18"), "self-loop n: {rust}");
}
