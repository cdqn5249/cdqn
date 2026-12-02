use std::process::Command;

#[test]
fn default_eval_cbor_emits_trace_and_cause_on_success() {
    let bin = env!("CARGO_BIN_EXE_qnir");
    let out = Command::new(bin)
        .arg("--eval-cbor")
        .arg("tests/fixtures/nested_frame_two.cbor")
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
        .arg("tests/fixtures/nested_frame_two.cbor")
        .arg("--budget")
        .arg("0")
        .output()
        .expect("run qnir");
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("cause: admission refused: B_hat > W_budget"), "missing cause: {s}");
    assert!(s.contains("trace[1]:"), "missing trace: {s}");
    assert!(s.contains("outcome: EXPRESSION_TOO_COMPLEX"), "missing rejection: {s}");
}