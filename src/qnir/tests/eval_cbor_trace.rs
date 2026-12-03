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

fn fixture(name: &str) -> PathBuf {
    let b64 = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join(format!("{name}.b64"));
    let bytes = b64_decode(&std::fs::read_to_string(&b64).unwrap());
    let p = std::env::temp_dir().join(format!("qnir_ect_{name}"));
    std::fs::write(&p, &bytes).unwrap();
    p
}

#[test]
fn default_eval_cbor_emits_trace_and_cause_on_success() {
    let bin = env!("CARGO_BIN_EXE_qnir");
    let out = Command::new(bin)
        .arg("--eval-cbor")
        .arg(fixture("nested_frame_two.cbor"))
        .arg("--budget")
        .arg("1000")
        .output()
        .expect("run qnir");
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("cause: NONE"), "missing cause: {s}");
    assert!(s.contains("trace[1]:"), "missing trace: {s}");
    assert!(s.contains("receipts: "), "missing receipts: {s}");
    assert!(s.contains("outcome: SUCCESS"), "missing success: {s}");
}

#[test]
fn default_eval_cbor_emits_trace_and_cause_on_failure() {
    let bin = env!("CARGO_BIN_EXE_qnir");
    let out = Command::new(bin)
        .arg("--eval-cbor")
        .arg(fixture("nested_frame_two.cbor"))
        .arg("--budget")
        .arg("0")
        .output()
        .expect("run qnir");
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("cause: admission refused: B_hat > W_budget"), "missing cause: {s}");
    assert!(s.contains("trace[1]:"), "missing trace: {s}");
    assert!(s.contains("outcome: EXPRESSION_TOO_COMPLEX"), "missing rejection: {s}");
}
