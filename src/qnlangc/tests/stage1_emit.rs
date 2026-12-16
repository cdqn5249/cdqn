//! T71: Stage-1 `emit.qnl` envelope bytes, end-to-end lexer/parser/emit
//! parity, and executable CBOR round-trip in Rust and Python.

use qnlangc::{ast::Program, gates, lower, modules, parser};
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const PIN_TYPES: &str = "be1e5d8919845ffdd5d3ab80576edb6a33df05855a1b8c5218ec7c6253865b0e";
const PIN_LEXER: &str = "b768079d5be004d8f77269d37b5d51eeee76b43597b037c3fd2ff3a454fe9cc3";
const PIN_PARSER: &str = "4fc0fcc616885d29f4f39dc6165caac75151c46c1e532e5b4be85faedc3fa990";
const PIN_EMIT: &str = "c988dd149dd86c320493c1a6591b542022b6aa8ac49534b227a2bf16fb457007";
const PIN_CBOR: &str = "67e02e4228d062926c353bbfb44af4798b42f27417cb46cfa72669770a34e766";

fn stage1(name: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../qnlangc-stage1").join(name)
}

fn sha256_file(path: &PathBuf) -> String {
    qnlangc::sha256::hex(&qnlangc::sha256::sha256(&std::fs::read(path).unwrap()))
}

fn repo_path(rel: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../..").join(rel)
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(ROOT).join("tests/fixtures").join(name)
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

fn trace_lines(out: &str) -> Vec<String> {
    out.lines()
        .filter(|l| l.starts_with("trace["))
        .map(|l| l.trim().to_string())
        .collect()
}

fn python_cmd() -> Option<Command> {
    for exe in ["python", "python3"] {
        let mut c = Command::new(exe);
        c.arg("--version");
        if c.output().map(|o| o.status.success()).unwrap_or(false) {
            return Some(Command::new(exe));
        }
    }
    None
}

fn qnir_cmd() -> PathBuf {
    let rel = repo_path("src/qnir/target/release/qnir.exe");
    if rel.exists() { return rel; }
    let dbg = repo_path("src/qnir/target/debug/qnir.exe");
    if dbg.exists() { return dbg; }
    repo_path("src/qnir/target/release/qnir")
}

fn qnir_out(cbor: &PathBuf, budget: u32) -> String {
    let o = Command::new(qnir_cmd())
        .arg("--eval-cbor")
        .arg(cbor)
        .arg("--budget")
        .arg(budget.to_string())
        .output()
        .expect("run qnir");
    String::from_utf8_lossy(&o.stdout).to_string()
}

fn python_out(cbor: &PathBuf, budget: u32) -> Option<String> {
    let script = repo_path("src/qnir-py/qnir_ref.py");
    let (Some(mut cmd), true) = (python_cmd(), script.exists()) else {
        return None;
    };
    let o = cmd
        .arg(&script)
        .arg("--eval-cbor")
        .arg(cbor)
        .arg("--budget")
        .arg(budget.to_string())
        .output()
        .expect("run qnir_ref.py");
    Some(String::from_utf8_lossy(&o.stdout).to_string())
}

/// Extract the big-endian u64 CBOR chunks stored by the driver's final
/// 37-slot cap(40) array. The driver writes 37 init slots then overwrites
/// 13 tail slots (24..36), so total 50 cap(40) ARR_SET records.
/// Final array = init[0..24] + tail[0..13].
/// For each ARR_SET, the stored value is the preceding scalar; if that scalar
/// equals the expected index constant (Q(k)), use the scalar before it.
fn extract_chunks(out: &str) -> Vec<u64> {
    let mut scalars: Vec<u64> = Vec::new();
    let mut sets: Vec<(usize, u64)> = Vec::new(); // (scalar_idx_at_set, placeholder)
    let mut sets56: Vec<usize> = Vec::new(); // T155: scalar_idx per cap(56) ARR_SET
    let mut last_scalar: Option<u64> = None;
    let mut last_scalar_idx: usize = 0;
    for line in out.lines() {
        if !line.starts_with("trace[") {
            continue;
        }
        if let Some(pos) = line.find(" out=") {
            let val = &line[pos + 5..];
            let val = val.split_whitespace().next().unwrap_or("");
            if let Ok(n) = val.parse::<u64>() {
                last_scalar = Some(n);
                last_scalar_idx = scalars.len();
                scalars.push(n);
            }
        }
        if line.contains("op=ARR_SET") && line.contains("cap=40") {
            let _ = last_scalar.expect("scalar before ARR_SET");
            sets.push((last_scalar_idx, 0));
        }
        if line.contains("op=ARR_SET") && line.contains("cap=56") {
            let _ = last_scalar.expect("scalar before ARR_SET");
            sets56.push(last_scalar_idx);
        }
    }
    // T155: ADD drivers write 54 sequential cap(56) slots (0..54).
    if sets56.len() == 54 {
        return sets56
            .iter()
            .enumerate()
            .map(|(i, &si)| {
                let exp = i as u64;
                let mut v = scalars[si];
                if v == exp && si > 0 {
                    v = scalars[si - 1];
                }
                v
            })
            .collect();
    }
    // expected index sequence: 0..37 then 24..37
    let mut expected: Vec<u64> = (0u64..37).collect();
    for k in 24u64..37 { expected.push(k); }
    let mut chunks: Vec<u64> = Vec::new();
    for (i, (si, _)) in sets.iter().enumerate() {
        let exp = *expected.get(i).unwrap_or(&u64::MAX);
        let mut v = scalars[*si];
        if v == exp && *si > 0 {
            v = scalars[*si - 1];
        }
        chunks.push(v);
    }
    if chunks.len() == 50 {
        let mut outv = chunks[0..24].to_vec();
        outv.extend_from_slice(&chunks[37..50]);
        outv
    } else if chunks.len() > 37 {
        chunks.split_off(chunks.len() - 37)
    } else {
        chunks
    }
}

fn chunks_to_bytes(chunks: &[u64], len: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    for &c in chunks {
        bytes.extend_from_slice(&c.to_be_bytes());
    }
    bytes.truncate(len);
    bytes
}

/// The last integer scalar rendered as `out=` in the trace lines.
fn last_trace_scalar(out: &str) -> Option<u64> {
    let mut last = None;
    for line in out.lines() {
        if !line.starts_with("trace[") {
            continue;
        }
        if let Some(pos) = line.find(" out=") {
            let val = line[pos + 5..].split_whitespace().next().unwrap_or("");
            if let Ok(n) = val.parse::<u64>() {
                last = Some(n);
            }
        }
    }
    last
}

/// T106: compile a one-expression driver against the real Stage-1 `cbor.qnl`
/// and return the final scalar it binds. The driver runs through `qnlangc`
/// (modules + gates + lowering) and the Rust QnIR interpreter, so the value is
/// the executed Stage-1 result, not a Rust re-implementation.
fn run_cbor_probe(dir: &PathBuf, expr: &str, ty: &str) -> u64 {
    let driver_src = format!(
        "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(use) cbor : \"cbor.qnl\" @ sha-256:{};\n{} -> t106_probe_value : {};\nemit receipt;\n",
        PIN_CBOR, expr, ty
    );
    let driver = dir.join("cbor_probe.qnl");
    std::fs::write(&driver, &driver_src).unwrap();
    let p = modules::load_program(&driver).unwrap();
    assert!(gates::check(&p, &driver_src).is_empty(), "probe gates: {expr}");
    let ok = lower::lower_with_target(&p, &driver_src, "qir-enc-5");
    assert!(
        ok.ok,
        "probe lowering {expr}: {:?}",
        ok.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
    let cbor = dir.join("cbor_probe.cbor");
    std::fs::write(&cbor, ok.cbor.as_ref().unwrap()).unwrap();
    let out = qnir_out(&cbor, 200000);
    assert!(out.contains("outcome: SUCCESS"), "probe run {expr}: {out}");
    last_trace_scalar(&out).unwrap_or_else(|| panic!("no scalar for {expr}: {out}"))
}

#[test]
fn cbor_additional_info_mask_preserves_8_to_15() {
    assert!(qnir_cmd().exists(), "qnir binary required");
    let base = std::env::temp_dir().join(format!(
        "qnlangc-stage1-cbor-mask-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    for f in ["types.qnl", "cbor.qnl"] {
        std::fs::copy(stage1(f), base.join(f)).unwrap();
    }
    // T106: the old mask was Q(23) = 0b10111, which cleared bit 3 and mapped
    // additional-info 8..15 onto 0..7 (and 4<<5|8 onto 128, not 136).
    assert_eq!(run_cbor_probe(&base, "cbor::cbor_uint_head(Q(8))", "u64"), 8);
    assert_eq!(run_cbor_probe(&base, "cbor::cbor_uint_head(Q(15))", "u64"), 15);
    assert_eq!(run_cbor_probe(&base, "cbor::cbor_array_header(Q(8))", "u64"), 136);
    let _ = std::fs::remove_dir_all(&base);
}

/// T133: canonical reference envelope bytes via in-process library lowering
/// (no external debug `qnlangc` subprocess; identical bytes by construction
/// of `lower_with_target`, the same entry point the CLI dispatches to).
fn reference_cbor(digit: &str, expected_len: usize) -> Vec<u8> {
    let src = format!(
        "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\n{}->x:T; emit receipt;\n",
        digit
    );
    let p = parser::parse_source(&src).unwrap();
    let ok = lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(
        ok.ok,
        "reference lowering: {:?}",
        ok.diagnostics.iter().map(|x| &x.code).collect::<Vec<_>>()
    );
    let bytes = ok.cbor.as_ref().unwrap().clone();
    assert_eq!(bytes.len(), expected_len, "reference envelope length");
    bytes
}

#[test]
fn emit_is_a_pure_library_with_exact_digest_pin() {
    let src = std::fs::read_to_string(stage1("emit.qnl")).unwrap();
    let p = modules::load_program(&stage1("emit.qnl")).unwrap();
    assert!(gates::check(&p, &src).is_empty(), "emit library gates");
    assert!(!src.contains("emit receipt"), "pure Library: zero top-level emit");
    assert_eq!(sha256_file(&stage1("types.qnl")), PIN_TYPES);
    assert_eq!(sha256_file(&stage1("cbor.qnl")), PIN_CBOR);
    assert_eq!(sha256_file(&stage1("lexer.qnl")), PIN_LEXER);
    assert_eq!(sha256_file(&stage1("parser.qnl")), PIN_PARSER);
    assert_eq!(sha256_file(&stage1("emit.qnl")), PIN_EMIT);
    for name in [
        "stage1_emit.qnl",
        "stage1_emit_zero.qnl",
        "stage1_emit_one.qnl",
        "stage1_emit_seven.qnl",
        "stage1_emit_42.qnl",
        "stage1_emit_neg0.qnl",
        "stage1_emit_neg1.qnl",
        "stage1_emit_neg42.qnl",
        "stage1_emit_add00.qnl",
        "stage1_emit_add04.qnl",
        "stage1_emit_add34.qnl",
        "stage1_emit_add99.qnl",
    ] {
        let text = std::fs::read_to_string(fixture(name)).unwrap();
        for pin in [PIN_LEXER, PIN_PARSER, PIN_EMIT] {
            assert!(text.contains(&format!("sha-256:{pin}")), "{name} pin {pin}");
        }
    }
}

struct Variant {
    fixture: &'static str,
    /// Full literal form (`Q(42)`, `-Q(1)`), substituted into the reference
    /// template's expression position (T134).
    digit: &'static str,
    len: usize,
}

const VARIANTS: [Variant; 8] = [
    Variant { fixture: "stage1_emit_zero.qnl", digit: "Q(0)", len: 283 },
    Variant { fixture: "stage1_emit_one.qnl", digit: "Q(1)", len: 291 },
    Variant { fixture: "stage1_emit_seven.qnl", digit: "Q(7)", len: 291 },
    Variant { fixture: "stage1_emit.qnl", digit: "Q(9)", len: 291 },
    Variant { fixture: "stage1_emit_42.qnl", digit: "Q(42)", len: 291 },
    Variant { fixture: "stage1_emit_neg0.qnl", digit: "-Q(0)", len: 283 },
    Variant { fixture: "stage1_emit_neg1.qnl", digit: "-Q(1)", len: 291 },
    Variant { fixture: "stage1_emit_neg42.qnl", digit: "-Q(42)", len: 291 },
];

/// T133: stage one driver in its own uniquely-named temp directory (safe
/// under parallel test execution; no cross-test collisions).
fn setup_driver(tag: &str, fixture_name: &str) -> (PathBuf, Program, String) {
    let d = std::env::temp_dir().join(format!("qnlangc-stage1-emit-{}-{}", std::process::id(), tag));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    for f in ["types.qnl", "cbor.qnl", "lexer.qnl", "parser.qnl", "emit.qnl"] {
        std::fs::copy(stage1(f), d.join(f)).unwrap();
    }
    let text = std::fs::read_to_string(fixture(fixture_name)).unwrap();
    let driver = d.join("driver.qnl");
    std::fs::write(&driver, &text).unwrap();
    let p = modules::load_program(&driver).unwrap();
    (d, p, text)
}

fn run_variant(v: &Variant) {
    assert!(qnir_cmd().exists(), "qnir binary required");
    let tag = format!("rt-{}", v.fixture.trim_end_matches(".qnl"));
    let (d, p, text) = setup_driver(&tag, v.fixture);

    assert!(gates::check(&p, &text).is_empty(), "driver gates");
    let ok5 = lower::lower_with_target(&p, &text, "qir-enc-5");
    assert!(ok5.ok, "qir-enc-5: {:?}", ok5.diagnostics.iter().map(|x| &x.code).collect::<Vec<_>>());
    // T155 recalibration: genuine-ADD drivers measure B_hat = 30792
    // (54-slot template + rank-swap selection); literal drivers measure
    // <= 26372. Cap raised 27000 -> 31000 to the smallest honest bound
    // above the measured maximum (T145 had raised 25000 -> 27000).
    // T169: parser generic-op generalization (ismul/isop) adds ~800 to ADD
    // drivers (measured 32076); cap raised 32000 -> 33000.
    // T245: parser SUB support (subp lane + bit-11 encoding, ~20 statements)
    // raises ADD drivers to measured 34228; cap raised 33000 -> 35000.
    assert!(ok5.b_hat.unwrap() <= 35000, "B_hat budget: {}", ok5.b_hat.unwrap());

    let cbor = d.join("driver.cbor");
    std::fs::write(&cbor, ok5.cbor.as_ref().unwrap()).unwrap();

    let rust = qnir_out(&cbor, 200000);
    assert!(rust.contains("outcome: SUCCESS"), "rust: {rust}");
    assert_eq!(key_lines(&rust).len(), 5, "rust summary lines");

    if let Some(py) = python_out(&cbor, 200000) {
        assert!(py.contains("outcome: SUCCESS"), "python: {py}");
        assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python summary parity");
        assert_eq!(trace_lines(&rust), trace_lines(&py), "Rust/Python trace parity");
    }

    // Reference envelope bytes from in-process library lowering (T133).
    let reference = reference_cbor(v.digit, v.len);

    // Extract the Stage-1-emitted chunks from the cap(40) ARR_SET records,
    // slice to the envelope length, and assert byte-for-byte identity against
    // the real compiler's reference CBOR.
    let chunks = extract_chunks(&rust);
    assert_eq!(chunks.len(), 37, "stage-1 chunk count");
    let emitted = chunks_to_bytes(&chunks, v.len);
    assert_eq!(emitted, reference, "Stage-1 bytes equal qnlangc reference");

    // Execute those exact emitted bytes in both artifacts.
    let emitted_cbor = d.join("emitted.cbor");
    std::fs::write(&emitted_cbor, &emitted).unwrap();
    let rr = qnir_out(&emitted_cbor, 100000);
    assert!(rr.contains("outcome: SUCCESS"), "rust emitted: {rr}");
    assert!(rr.contains("Work(E) = 36 U"), "rust emitted work: {rr}");
    assert!(rr.contains("n = 4"), "rust emitted n: {rr}");
    if let Some(pr) = python_out(&emitted_cbor, 100000) {
        assert!(pr.contains("outcome: SUCCESS"), "python emitted: {pr}");
        assert!(pr.contains("Work(E) = 36 U"), "python emitted work: {pr}");
        assert!(pr.contains("n = 4"), "python emitted n: {pr}");
        assert_eq!(key_lines(&rr), key_lines(&pr), "emitted envelope parity");
    }

    let _ = std::fs::remove_dir_all(&d);
}

/// T155: bounded unsigned single-digit `Q(a)+Q(b)` with genuine `OP_ADD`
/// byte-exact emission. The parser emits two binds (a at `+`, b+is_add at
/// `;`), the driver selects emitted operand order by the qnlangc arena
/// digest order over digits, and `emit_add_*` helpers compute the exact
/// 54-chunk template: emitted bytes are **byte-for-byte equal** to the
/// reference `Q(a)+Q(b)` envelope (412/420/428 B by zero-nonzero imm
/// encodings). The 8 literal variants keep their 283/291 B checks.
fn run_add_variant(fixture: &str, add_expr: &str, add_len: usize, expect: u64) {
    assert!(qnir_cmd().exists(), "qnir binary required");
    let tag = format!("rt-{}", fixture.trim_end_matches(".qnl"));
    let (d, p, text) = setup_driver(&tag, fixture);

    assert!(gates::check(&p, &text).is_empty(), "driver gates");
    let ok5 = lower::lower_with_target(&p, &text, "qir-enc-5");
    assert!(ok5.ok, "qir-enc-5: {:?}", ok5.diagnostics.iter().map(|x| &x.code).collect::<Vec<_>>());
    // T155 recalibration: genuine-ADD drivers measure B_hat = 30792
    // (54-slot template + rank-swap selection); literal drivers measure
    // <= 26372. Cap raised 27000 -> 31000 to the smallest honest bound
    // above the measured maximum (T145 had raised 25000 -> 27000).
    // T169: parser generic-op generalization (ismul/isop) adds ~800 to ADD
    // drivers (measured 32076); cap raised 32000 -> 33000.
    // T245: parser SUB support (subp lane + bit-11 encoding, ~20 statements)
    // raises ADD drivers to measured 34228; cap raised 33000 -> 35000.
    assert!(ok5.b_hat.unwrap() <= 35000, "B_hat budget: {}", ok5.b_hat.unwrap());

    let cbor = d.join("driver.cbor");
    std::fs::write(&cbor, ok5.cbor.as_ref().unwrap()).unwrap();

    let rust = qnir_out(&cbor, 200000);
    assert!(rust.contains("outcome: SUCCESS"), "rust: {rust}");
    assert_eq!(key_lines(&rust).len(), 5, "rust summary lines");
    if let Some(py) = python_out(&cbor, 200000) {
        assert!(py.contains("outcome: SUCCESS"), "python: {py}");
        assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python summary parity");
        assert_eq!(trace_lines(&rust), trace_lines(&py), "Rust/Python trace parity");
    }

    // Byte-exact against the genuine OP_ADD reference envelope.
    let reference = reference_cbor(add_expr, add_len);
    let chunks = extract_chunks(&rust);
    assert_eq!(chunks.len(), 54, "stage-1 ADD chunk count");
    let emitted = chunks_to_bytes(&chunks, add_len);
    assert_eq!(emitted, reference, "Stage-1 ADD bytes equal qnlangc reference");

    let emitted_cbor = d.join("emitted.cbor");
    std::fs::write(&emitted_cbor, &emitted).unwrap();
    let rr = qnir_out(&emitted_cbor, 100000);
    assert!(rr.contains("outcome: SUCCESS"), "rust emitted: {rr}");
    assert!(rr.contains("Work(E) = 44 U"), "rust emitted work: {rr}");
    assert!(rr.contains("n = 6"), "rust emitted n: {rr}");
    assert_eq!(last_trace_scalar(&rr), Some(expect), "emitted ADD value");
    if let Some(pr) = python_out(&emitted_cbor, 100000) {
        assert!(pr.contains("outcome: SUCCESS"), "python emitted: {pr}");
        assert!(pr.contains("Work(E) = 44 U"), "python emitted work: {pr}");
        assert_eq!(last_trace_scalar(&pr), Some(expect), "python emitted ADD value");
        assert_eq!(key_lines(&rr), key_lines(&pr), "emitted envelope parity");
    }

    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn round_trip_add00() {
    run_add_variant("stage1_emit_add00.qnl", "Q(0)+Q(0)", 412, 0);
}

#[test]
fn round_trip_add04() {
    run_add_variant("stage1_emit_add04.qnl", "Q(0)+Q(4)", 420, 4);
}

#[test]
fn round_trip_add34() {
    run_add_variant("stage1_emit_add34.qnl", "Q(3)+Q(4)", 428, 7);
}

#[test]
fn round_trip_add99() {
    run_add_variant("stage1_emit_add99.qnl", "Q(9)+Q(9)", 428, 18);
}

#[test]
fn round_trip_zero() {
    run_variant(&VARIANTS[0]);
}

#[test]
fn round_trip_one() {
    run_variant(&VARIANTS[1]);
}

#[test]
fn round_trip_seven() {
    run_variant(&VARIANTS[2]);
}

#[test]
fn round_trip_nine() {
    run_variant(&VARIANTS[3]);
}

#[test]
fn round_trip_forty_two() {
    run_variant(&VARIANTS[4]);
}

#[test]
fn round_trip_neg_zero() {
    run_variant(&VARIANTS[5]);
}

#[test]
fn round_trip_neg_one() {
    run_variant(&VARIANTS[6]);
}

#[test]
fn round_trip_neg_forty_two() {
    run_variant(&VARIANTS[7]);
}

/// T133: the enc-4 target-mismatch check is variant-independent (bitwise
/// rows require qir-enc-5); run it once instead of per variant.
#[test]
fn enc4_target_mismatch_rejected_once() {
    let (d, p, text) = setup_driver("enc4", VARIANTS[0].fixture);
    let bad4 = lower::lower_with_target(&p, &text, "qir-enc-4");
    assert!(!bad4.ok, "bitwise rows require qir-enc-5");
    assert!(bad4.diagnostics.iter().any(|x| x.code == "E_TARGET_MISMATCH"));
    let _ = std::fs::remove_dir_all(&d);
}
