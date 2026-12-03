//! T71: Stage-1 `emit.qnl` envelope bytes, end-to-end lexer/parser/emit
//! parity, and executable CBOR round-trip in Rust and Python.

use qnlangc::{gates, lower, modules};
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const PIN_TYPES: &str = "be1e5d8919845ffdd5d3ab80576edb6a33df05855a1b8c5218ec7c6253865b0e";
const PIN_LEXER: &str = "172b2f86e8bd846ec3814a0d8978c5a505fd6975ff3d8d057426f51ca5aadcc7";
const PIN_PARSER: &str = "022b8434cf2ba12d67e38c789cdec5587c322bc15125c41810a6220110748032";
const PIN_EMIT: &str = "89106f59cc6178710824297a7123030174e0d0adfbcc8fe32899bba8190c8ff4";
const PIN_CBOR: &str = "52d7756d89764b1e2f4c32139f3370e9dd56ae8a7c99b945b3c7c835e4448efa";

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

/// Ask the real `qnlangc --emit-qir` for the canonical envelope bytes.
fn reference_cbor(dir: &PathBuf, digit: char, expected_len: usize) -> Vec<u8> {
    let src = format!(
        "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ({})->x:T; emit receipt;\n",
        digit
    );
    let src_path = dir.join(format!("ref_{}.qnl", digit));
    let cbor_path = dir.join(format!("ref_{}.cbor", digit));
    std::fs::write(&src_path, &src).unwrap();
    let exe = PathBuf::from(ROOT).join("target/debug/qnlangc.exe");
    let exe = if exe.exists() {
        exe
    } else {
        PathBuf::from(ROOT).join("target/debug/qnlangc")
    };
    let o = Command::new(&exe)
        .arg("--emit-qir")
        .arg(&src_path)
        .arg("--target")
        .arg("qir-enc-5")
        .arg("-o")
        .arg(&cbor_path)
        .output()
        .expect("run qnlangc --emit-qir");
    assert!(o.status.success(), "qnlangc: {}", String::from_utf8_lossy(&o.stdout));
    let bytes = std::fs::read(&cbor_path).unwrap();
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
    ] {
        let text = std::fs::read_to_string(fixture(name)).unwrap();
        for pin in [PIN_LEXER, PIN_PARSER, PIN_EMIT] {
            assert!(text.contains(&format!("sha-256:{pin}")), "{name} pin {pin}");
        }
    }
}

struct Variant {
    fixture: &'static str,
    digit: char,
    len: usize,
}

const VARIANTS: [Variant; 4] = [
    Variant { fixture: "stage1_emit_zero.qnl", digit: '0', len: 283 },
    Variant { fixture: "stage1_emit_one.qnl", digit: '1', len: 291 },
    Variant { fixture: "stage1_emit_seven.qnl", digit: '7', len: 291 },
    Variant { fixture: "stage1_emit.qnl", digit: '9', len: 291 },
];

#[test]
fn lexer_parser_emit_round_trip_in_rust_and_python() {
    assert!(qnir_cmd().exists(), "qnir binary required");
    let base = std::env::temp_dir().join(format!(
        "qnlangc-stage1-emit-{}-roundtrip",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    for (vi, v) in VARIANTS.iter().enumerate() {
        let d = base.join(format!("v{}", vi));
        std::fs::create_dir_all(&d).unwrap();
        for f in ["types.qnl", "cbor.qnl", "lexer.qnl", "parser.qnl", "emit.qnl"] {
            std::fs::copy(stage1(f), d.join(f)).unwrap();
        }
        let text = std::fs::read_to_string(fixture(v.fixture)).unwrap();
        let driver = d.join("driver.qnl");
        std::fs::write(&driver, &text).unwrap();

        let p = modules::load_program(&driver).unwrap();
        assert!(gates::check(&p, &text).is_empty(), "driver gates");
        let ok5 = lower::lower_with_target(&p, &text, "qir-enc-5");
        assert!(ok5.ok, "qir-enc-5: {:?}", ok5.diagnostics.iter().map(|x| &x.code).collect::<Vec<_>>());
        assert!(ok5.b_hat.unwrap() <= 25000, "B_hat budget");
        let bad4 = lower::lower_with_target(&p, &text, "qir-enc-4");
        assert!(!bad4.ok, "bitwise rows require qir-enc-5");
        assert!(bad4.diagnostics.iter().any(|x| x.code == "E_TARGET_MISMATCH"));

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

        // Reference envelope bytes from the real compiler.
        let reference = reference_cbor(&d, v.digit, v.len);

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
    }

    let _ = std::fs::remove_dir_all(&base);
}
