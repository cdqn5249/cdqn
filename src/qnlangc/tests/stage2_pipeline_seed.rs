//! T158: additive Stage-2 seed — `pipeline.qnl` modularizes the Stage-1
//! lexer/parser/emit driver folds into explicit `Q(pattern)` stages passing
//! `Q(array)<u64, cap(..)>` containers across `OP_CALL`/`OP_RET` (`rtag = 2`,
//! T150): `lex_all` (bytes -> tokens), `parse_all` (tokens -> AST binds),
//! `emit_program` (binds -> 54-slot CBOR word array, unified literal/ADD
//! template selected in-driver). The existing Stage-1 seed files
//! (`lexer`/`parser`/`emit.qnl`) are imported byte-identical (pins
//! unchanged); this harness drives the pipeline end-to-end and asserts the
//! emitted words are byte-for-byte equal to the `qnlangc` reference
//! envelopes, in both QnIR artifacts.

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
use qnlangc::{gates, lower, modules, parser};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

mod common;
#[allow(unused_imports)]
use common::*;

const PIN_TYPES_CRLF: &str = "be1e5d8919845ffdd5d3ab80576edb6a33df05855a1b8c5218ec7c6253865b0e";
const PIN_LEXER_LF: &str = "b768079d5be004d8f77269d37b5d51eeee76b43597b037c3fd2ff3a454fe9cc3";
const PIN_PARSER_LF: &str = "4fc0fcc616885d29f4f39dc6165caac75151c46c1e532e5b4be85faedc3fa990";
const PIN_EMIT_LF: &str = "c988dd149dd86c320493c1a6591b542022b6aa8ac49534b227a2bf16fb457007";
const PIN_CBOR: &str = "67e02e4228d062926c353bbfb44af4798b42f27417cb46cfa72669770a34e766";

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn stage1(name: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../qnlangc-stage1").join(name)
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






/// Extract the 54 big-endian u64 chunks stored by `emit_program`'s sequential
/// cap(56) `ARR_SET` chain. Mirrors the `stage1_emit` sets56 heuristic: the
/// scalar immediately before an `ARR_SET` is the index constant when it
/// equals the slot index; in that case the stored value is the scalar before
/// it.
fn extract_chunks56(out: &str) -> Vec<u64> {
    let mut scalars: Vec<u64> = Vec::new();
    let mut sets56: Vec<usize> = Vec::new();
    let mut last_scalar_idx: usize = 0;
    for line in out.lines() {
        if !line.starts_with("trace[") {
            continue;
        }
        if let Some(pos) = line.find(" out=") {
            let val = line[pos + 5..].split_whitespace().next().unwrap_or("");
            if let Ok(n) = val.parse::<u64>() {
                last_scalar_idx = scalars.len();
                scalars.push(n);
            }
        }
        if line.contains("op=ARR_SET") && line.contains("cap=56") {
            sets56.push(last_scalar_idx);
        }
    }
    assert_eq!(sets56.len(), 54, "emit_program must store 54 slots");
    sets56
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
        .collect()
}

fn chunks_to_bytes(chunks: &[u64], len: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    for &c in chunks {
        bytes.extend_from_slice(&c.to_be_bytes());
    }
    bytes.truncate(len);
    bytes
}

fn parse_bhat(out: &str) -> u64 {
    for l in out.lines() {
        if let Some(rest) = l.trim().strip_prefix("B_hat = ") {
            if let Ok(v) = rest.trim().parse() {
                return v;
            }
        }
    }
    panic!("no B_hat in {out}");
}


fn reference_cbor(expr: &str, expected_len: usize) -> Vec<u8> {
    let src = format!(
        "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\n{}->x:T; emit receipt;\n",
        expr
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

fn pipeline_pin() -> String {
    lf_hex(&std::fs::read(stage1("pipeline.qnl")).unwrap())
}

/// Copy the Stage-1 seed into a unique temp dir for this case. The module
/// loader hashes raw file bytes, so copies must match the pins exactly:
/// `types.qnl` stays in its CRLF checkout form (pinned over CRLF bytes),
/// `lexer`/`parser`/`emit`/`pipeline` are LF-normalized (pinned over LF
/// digests; runbook §5 disk-only discipline), `cbor.qnl` is already LF.
fn setup(tag: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let d = std::env::temp_dir().join(format!(
        "qnlangc-stage2-pipeline-{}-{}-{}",
        std::process::id(),
        tag,
        n
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    for f in ["types.qnl", "cbor.qnl"] {
        std::fs::copy(stage1(f), d.join(f)).unwrap();
    }
    for f in ["lexer.qnl", "parser.qnl", "emit.qnl", "pipeline.qnl"] {
        let data = normalized(&std::fs::read(stage1(f)).unwrap());
        std::fs::write(d.join(f), data).unwrap();
    }
    d
}

fn driver_src(stream: &str) -> String {
    // T253: the 24-code driver budget (incl. both terminators) is asserted,
    // never silently truncated — an overlong stream is a harness authoring
    // error and must fail loudly with the cap named (seed-cap raises are a
    // seed wave with re-pins, not a truncation).
    assert!(
        stream.len() <= 22,
        "seed driver stream cap: {stream:?} exceeds the 22-byte stream budget (24 codes incl. terminators)"
    );
    let mut codes: Vec<u64> = vec![0];
    codes.extend(stream.bytes().map(|b| b as u64));
    codes.push(0);
    while codes.len() < 24 {
        codes.push(0);
    }
    let mut s = String::new();
    s.push_str("Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\n");
    s.push_str(&format!(
        "Q(use) pipeline : \"pipeline.qnl\" @ sha-256:{};\n",
        pipeline_pin()
    ));
    s.push_str("Q(type) TT : u64;\nQ(anchor) zz : Q(0) : TT;\n");
    s.push_str("Q(arr_new)<u64, cap(24)> -> arr : Q(array)<u64, cap(24)>;\n");
    let mut prev = "arr".to_string();
    for (i, c) in codes.iter().enumerate() {
        s.push_str(&format!(
            "Q(store)({prev}, Q({c})) -> b{i} : Q(array)<u64, cap(24)>;\n"
        ));
        prev = format!("b{i}");
    }
    s.push_str(&format!(
        "pipeline::lex_all({prev}) -> toks : Q(array)<u64, cap(24)>;\n"
    ));
    s.push_str("pipeline::parse_all(toks) -> nodes : Q(array)<u64, cap(16)>;\n");
    s.push_str("pipeline::emit_program(nodes) -> words : Q(array)<u64, cap(56)>;\n");
    s.push_str("Q(arr_get)(words, Q(53)) -> fw53 : u64;\n");
    s.push_str("Q(drop)(words);\n");
    s.push_str("emit receipt;\n");
    s
}

fn run_case(tag: &str, stream: &str, expr: &str, len: usize, work: u64, n_insn: u64, expect: i128) {
    assert!(qnir_cmd().exists(), "qnir binary required");
    let d = setup(tag);
    let text = driver_src(stream);
    let driver = d.join("driver.qnl");
    std::fs::write(&driver, &text).unwrap();
    let p = modules::load_program(&driver).unwrap();

    assert!(gates::check(&p, &text).is_empty(), "driver gates ({tag})");
    let ok5 = lower::lower_with_target(&p, &text, "qir-enc-5");
    assert!(
        ok5.ok,
        "qir-enc-5 ({tag}): {:?}",
        ok5.diagnostics.iter().map(|x| &x.code).collect::<Vec<_>>()
    );
    // T253: measured pipeline B_hat = 64218 for every case (same stage
    // shapes; cap(24) lex/parse folds plus the 23-block parse pad chain,
    // +23238 over the sealed T245 40980); cap raised 42000 -> 65000.
    // 65000 is the smallest honest round bound above it.
    assert!(ok5.b_hat.unwrap() <= 65000, "B_hat budget ({tag}): {}", ok5.b_hat.unwrap());

    let cbor = d.join("driver.cbor");
    std::fs::write(&cbor, ok5.cbor.as_ref().unwrap()).unwrap();

    let rust = qnir_out(&cbor, 2000000);
    assert!(rust.contains("outcome: SUCCESS"), "rust ({tag}): {rust}");
    assert_eq!(key_lines(&rust).len(), 5, "rust summary lines ({tag})");

    if let Some(py) = python_out(&cbor, 2000000) {
        assert!(py.contains("outcome: SUCCESS"), "python ({tag}): {py}");
        assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python summary parity ({tag})");
        assert_eq!(trace_lines(&rust), trace_lines(&py), "Rust/Python trace parity ({tag})");
    }

    let reference = reference_cbor(expr, len);
    let chunks = extract_chunks56(&rust);
    assert_eq!(chunks.len(), 54, "pipeline chunk count ({tag})");
    let emitted = chunks_to_bytes(&chunks, len);
    assert_eq!(emitted, reference, "pipeline bytes equal qnlangc reference ({tag})");

    let emitted_cbor = d.join("emitted.cbor");
    std::fs::write(&emitted_cbor, &emitted).unwrap();
    let rr = qnir_out(&emitted_cbor, 100000);
    assert!(rr.contains("outcome: SUCCESS"), "rust emitted ({tag}): {rr}");
    assert!(rr.contains(&format!("Work(E) = {work} U")), "rust emitted work ({tag}): {rr}");
    assert!(rr.contains(&format!("n = {n_insn}")), "rust emitted n ({tag}): {rr}");
    assert_eq!(last_scalar_i128(&rr), Some(expect), "emitted value ({tag})");
    if let Some(pr) = python_out(&emitted_cbor, 100000) {
        assert!(pr.contains("outcome: SUCCESS"), "python emitted ({tag}): {pr}");
        assert!(pr.contains(&format!("Work(E) = {work} U")), "python emitted work ({tag}): {pr}");
        assert_eq!(last_scalar_i128(&pr), Some(expect), "python emitted value ({tag})");
        assert_eq!(key_lines(&rr), key_lines(&pr), "emitted envelope parity ({tag})");
    }

    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pipeline_is_pure_library_and_existing_pins_untouched() {
    // Load from a normalized temp copy (runbook §5): in-place loading would
    // hash the CRLF checkout bytes of lexer/parser/emit against LF pins.
    let d = setup("lib");
    let lib_path = d.join("pipeline.qnl");
    let src = std::fs::read_to_string(&lib_path).unwrap();
    let p = modules::load_program(&lib_path).unwrap();
    assert!(gates::check(&p, &src).is_empty(), "pipeline library gates");
    assert!(!src.contains("emit receipt"), "pure Library: zero top-level emit");
    // The pre-existing Stage-1 seed is imported, never modified (T158 scope):
    // lexer/parser/emit pins are LF digests, types is pinned over CRLF bytes.
    assert_eq!(lf_hex(&std::fs::read(stage1("lexer.qnl")).unwrap()), PIN_LEXER_LF);
    assert_eq!(lf_hex(&std::fs::read(stage1("parser.qnl")).unwrap()), PIN_PARSER_LF);
    assert_eq!(lf_hex(&std::fs::read(stage1("emit.qnl")).unwrap()), PIN_EMIT_LF);
    assert_eq!(raw_hex(&std::fs::read(stage1("cbor.qnl")).unwrap()), PIN_CBOR);
    let types_raw = std::fs::read(stage1("types.qnl")).unwrap();
    assert!(
        raw_hex(&types_raw) == PIN_TYPES_CRLF || lf_hex(&types_raw) == PIN_TYPES_CRLF,
        "types.qnl content changed"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pipeline_lit_zero_byte_exact() {
    run_case("lit0", "0->x; a->b;;", "Q(0)", 283, 36, 4, 0);
}

#[test]
fn pipeline_neg42_byte_exact() {
    run_case("neg42", "-42->x; a->b;;", "-Q(42)", 291, 36, 4, -42);
}

#[test]
fn pipeline_add34_byte_exact() {
    run_case("add34", "3+4->x; a->b;;", "Q(3)+Q(4)", 428, 44, 6, 7);
}

// T253: valid 15-byte stream (above the old 14-byte harness budget) exercises
// the widened cap(24) lex/parse traversal end-to-end with byte-exact
// reference agreement and Rust == Python parity.
#[test]
fn pipeline_long_add34_stream_byte_exact() {
    run_case("longadd", "3+4->x;200->y;;", "Q(3)+Q(4)", 428, 44, 6, 7);
}

#[test]
fn pipeline_add00_byte_exact() {
    run_case("add00", "0+0->x; a->b;;", "Q(0)+Q(0)", 412, 44, 6, 0);
}

// T212: three-digit literal lane (0..255) end-to-end byte-exact.
#[test]
fn pipeline_lit200_byte_exact() {
    run_case("lit200", "200->x; a->b;;", "Q(200)", 291, 36, 4, 200);
}

// T204 (A5): pipeline.qnl `emit_program` sentinel guard end-to-end.
// A lex->parse->emit stream cannot reach the guard: every invalid
// transition tried (`3++4`, `-3+4`, `3+*4`, `3+4+5`, `++3` — CLI sweep
// at T204) fatals inside `parse_all` (poisoned-state slot arithmetic
// indexes out of bounds) before `emit_program` ever runs, even though
// `parse_step` itself emits sentinel binds cleanly (stage1_parser
// T193 tests). The guard's designed input boundary is the nodes
// array, so this driver builds it directly: slot 1 carries the
// sentinel bind word 4294967295 exactly as parser.qnl emits it, and
// emit_program's seb/iserr tail-select must return the empty array.
#[test]
fn pipeline_invalid_syntax_sentinel_empty_parity() {
    assert!(qnir_cmd().exists(), "qnir binary required");
    let d = setup("sentinel");
    // Same store-chain driver shape as driver_src, minus lex/parse:
    // nodes[0] = 0 (state slot), nodes[1] = sentinel bind, rest 0.
    let mut codes: Vec<u64> = vec![0; 16];
    codes[1] = 4294967295;
    let mut text = String::new();
    text.push_str("Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\n");
    text.push_str(&format!(
        "Q(use) pipeline : \"pipeline.qnl\" @ sha-256:{};\n",
        pipeline_pin()
    ));
    text.push_str("Q(type) TT : u64;\nQ(anchor) zz : Q(0) : TT;\n");
    text.push_str("Q(arr_new)<u64, cap(16)> -> arr : Q(array)<u64, cap(16)>;\n");
    let mut prev = "arr".to_string();
    for (i, c) in codes.iter().enumerate() {
        text.push_str(&format!(
            "Q(store)({prev}, Q({c})) -> b{i} : Q(array)<u64, cap(16)>;\n"
        ));
        prev = format!("b{i}");
    }
    text.push_str(&format!(
        "pipeline::emit_program({prev}) -> words : Q(array)<u64, cap(56)>;\n"
    ));
    text.push_str("Q(arr_len)(words) -> ln : u64;\n");
    text.push_str("Q(drop)(words);\n");
    text.push_str("emit receipt;\n");

    let driver = d.join("driver.qnl");
    std::fs::write(&driver, &text).unwrap();
    let p = modules::load_program(&driver).unwrap();
    assert!(gates::check(&p, &text).is_empty(), "driver gates (sentinel)");
    let ok5 = lower::lower_with_target(&p, &text, "qir-enc-5");
    assert!(
        ok5.ok,
        "qir-enc-5 (sentinel): {:?}",
        ok5.diagnostics.iter().map(|x| &x.code).collect::<Vec<_>>()
    );
    // Same honest bound as run_case (T253 measured pipeline B_hat = 64218).
    assert!(ok5.b_hat.unwrap() <= 65000, "B_hat budget (sentinel)");

    let cbor = d.join("driver.cbor");
    std::fs::write(&cbor, ok5.cbor.as_ref().unwrap()).unwrap();
    let rust = qnir_out(&cbor, 2000000);
    assert!(rust.contains("outcome: SUCCESS"), "rust (sentinel): {rust}");
    assert_eq!(key_lines(&rust).len(), 5, "rust summary lines (sentinel)");
    assert_eq!(ok5.b_hat, Some(parse_bhat(&rust)), "lower != qnir B_hat (sentinel)");
    assert_eq!(last_scalar_i128(&rust), Some(0), "sentinel must yield empty words (rust): {rust}");

    if let Some(py) = python_out(&cbor, 2000000) {
        assert!(py.contains("outcome: SUCCESS"), "python (sentinel): {py}");
        assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python summary parity (sentinel)");
        assert_eq!(trace_lines(&rust), trace_lines(&py), "Rust/Python trace parity (sentinel)");
        assert_eq!(last_scalar_i128(&py), Some(0), "sentinel must yield empty words (python): {py}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

// T205: via-stream sentinel E2E. The `3++4` stream previously fataled
// inside parse_all at `arr_get(toksx, j)` (j == arr_len(toksx)) because
// short token arrays (tlen <= 7) were never padded to 12; parse_all now
// pad-folds toks to len 12 before the terminator append, so the invalid
// transition's sentinel bind reaches emit_program, whose tail-select
// returns the empty array (arr_len(words) == 0) in both artifacts.
#[test]
fn pipeline_short_invalid_stream_sentinel_empty_parity() {
    assert!(qnir_cmd().exists(), "qnir binary required");
    let d = setup("shortsentinel");
    let stream = "3++4";
    let mut codes: Vec<u64> = vec![0];
    codes.extend(stream.bytes().map(|b| b as u64));
    codes.push(0);
    while codes.len() < 24 {
        codes.push(0);
    }
    codes.truncate(24);
    let mut text = String::new();
    text.push_str("Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\n");
    text.push_str(&format!(
        "Q(use) pipeline : \"pipeline.qnl\" @ sha-256:{};\n",
        pipeline_pin()
    ));
    text.push_str("Q(type) TT : u64;\nQ(anchor) zz : Q(0) : TT;\n");
    text.push_str("Q(arr_new)<u64, cap(24)> -> arr : Q(array)<u64, cap(24)>;\n");
    let mut prev = "arr".to_string();
    for (i, c) in codes.iter().enumerate() {
        text.push_str(&format!(
            "Q(store)({prev}, Q({c})) -> b{i} : Q(array)<u64, cap(24)>;\n"
        ));
        prev = format!("b{i}");
    }
    text.push_str(&format!(
        "pipeline::lex_all({prev}) -> toks : Q(array)<u64, cap(24)>;\n"
    ));
    text.push_str("pipeline::parse_all(toks) -> nodes : Q(array)<u64, cap(16)>;\n");
    text.push_str("pipeline::emit_program(nodes) -> words : Q(array)<u64, cap(56)>;\n");
    text.push_str("Q(arr_len)(words) -> ln : u64;\n");
    text.push_str("Q(drop)(words);\n");
    text.push_str("emit receipt;\n");

    let driver = d.join("driver.qnl");
    std::fs::write(&driver, &text).unwrap();
    let p = modules::load_program(&driver).unwrap();
    assert!(gates::check(&p, &text).is_empty(), "driver gates (short sentinel)");
    let ok5 = lower::lower_with_target(&p, &text, "qir-enc-5");
    assert!(
        ok5.ok,
        "qir-enc-5 (short sentinel): {:?}",
        ok5.diagnostics.iter().map(|x| &x.code).collect::<Vec<_>>()
    );
    assert!(ok5.b_hat.unwrap() <= 65000, "B_hat budget (short sentinel)");

    let cbor = d.join("driver.cbor");
    std::fs::write(&cbor, ok5.cbor.as_ref().unwrap()).unwrap();
    let rust = qnir_out(&cbor, 2000000);
    assert!(rust.contains("outcome: SUCCESS"), "rust (short sentinel): {rust}");
    assert_eq!(key_lines(&rust).len(), 5, "rust summary lines (short sentinel)");
    assert_eq!(ok5.b_hat, Some(parse_bhat(&rust)), "lower != qnir B_hat (short sentinel)");
    assert_eq!(last_scalar_i128(&rust), Some(0), "short invalid stream must yield empty words (rust): {rust}");

    if let Some(py) = python_out(&cbor, 2000000) {
        assert!(py.contains("outcome: SUCCESS"), "python (short sentinel): {py}");
        assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python summary parity (short sentinel)");
        assert_eq!(trace_lines(&rust), trace_lines(&py), "Rust/Python trace parity (short sentinel)");
        assert_eq!(last_scalar_i128(&py), Some(0), "short invalid stream must yield empty words (python): {py}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

// T205: short *valid* stream parse parity. `3+4` has tlen == 4
// (previously the same parse_all OOB), now padded; parse_all completes
// all 12 fold steps and returns nodes of len 2 (state slot + the single
// bind emitted at `+`). Scope stops at the parse boundary; the
// downstream shape is covered separately by
// `pipeline_incomplete_bind_streams_fail_closed`, which drives the same
// nodes through emit_program and now gets the empty array back (T206
// closed the T205-recorded template-build fatal).
#[test]
fn pipeline_short_valid_parse_parity() {
    assert!(qnir_cmd().exists(), "qnir binary required");
    let d = setup("shortvalid");
    let stream = "3+4";
    let mut codes: Vec<u64> = vec![0];
    codes.extend(stream.bytes().map(|b| b as u64));
    codes.push(0);
    while codes.len() < 24 {
        codes.push(0);
    }
    codes.truncate(24);
    let mut text = String::new();
    text.push_str("Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\n");
    text.push_str(&format!(
        "Q(use) pipeline : \"pipeline.qnl\" @ sha-256:{};\n",
        pipeline_pin()
    ));
    text.push_str("Q(type) TT : u64;\nQ(anchor) zz : Q(0) : TT;\n");
    text.push_str("Q(arr_new)<u64, cap(24)> -> arr : Q(array)<u64, cap(24)>;\n");
    let mut prev = "arr".to_string();
    for (i, c) in codes.iter().enumerate() {
        text.push_str(&format!(
            "Q(store)({prev}, Q({c})) -> b{i} : Q(array)<u64, cap(24)>;\n"
        ));
        prev = format!("b{i}");
    }
    text.push_str(&format!(
        "pipeline::lex_all({prev}) -> toks : Q(array)<u64, cap(24)>;\n"
    ));
    text.push_str("pipeline::parse_all(toks) -> nodes : Q(array)<u64, cap(16)>;\n");
    text.push_str("Q(arr_len)(nodes) -> ln : u64;\n");
    text.push_str("Q(drop)(nodes);\n");
    text.push_str("emit receipt;\n");

    let driver = d.join("driver.qnl");
    std::fs::write(&driver, &text).unwrap();
    let p = modules::load_program(&driver).unwrap();
    assert!(gates::check(&p, &text).is_empty(), "driver gates (short valid)");
    let ok5 = lower::lower_with_target(&p, &text, "qir-enc-5");
    assert!(
        ok5.ok,
        "qir-enc-5 (short valid): {:?}",
        ok5.diagnostics.iter().map(|x| &x.code).collect::<Vec<_>>()
    );
    assert!(ok5.b_hat.unwrap() <= 65000, "B_hat budget (short valid)");

    let cbor = d.join("driver.cbor");
    std::fs::write(&cbor, ok5.cbor.as_ref().unwrap()).unwrap();
    let rust = qnir_out(&cbor, 2000000);
    assert!(rust.contains("outcome: SUCCESS"), "rust (short valid): {rust}");
    assert_eq!(key_lines(&rust).len(), 5, "rust summary lines (short valid)");
    assert_eq!(ok5.b_hat, Some(parse_bhat(&rust)), "lower != qnir B_hat (short valid)");
    assert_eq!(last_scalar_i128(&rust), Some(2), "short valid nodes len (rust): {rust}");

    if let Some(py) = python_out(&cbor, 2000000) {
        assert!(py.contains("outcome: SUCCESS"), "python (short valid): {py}");
        assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python summary parity (short valid)");
        assert_eq!(trace_lines(&rust), trace_lines(&py), "Rust/Python trace parity (short valid)");
        assert_eq!(last_scalar_i128(&py), Some(2), "short valid nodes len (python): {py}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

// T206: incomplete-bind fail-closed. `emit_program`'s template build
// decodes AST bytes as `48` (absent) or `49..57` (digit). A shape with
// no completed bind carries a zero AST word, and `emit_w24(0)` decodes
// byte 16 as digit `0 - 48`, storing a negative word that qnir's
// `ARR_SET` value bound (`containers.rs` `check_val`) rejects: the run
// fataled instead of returning the empty program. The guard now ORs an
// unpaired-bind term into `iserr`, and the build consumes a safe word
// (`astx`/`astbx`) whenever `iserr` is set, so the modal result is the
// empty array. Valid programs keep `iserr == 0`, hence `astx == asta`,
// so their 54 words are bit-identical (T206 equivalence probe).
//
// The driver returns only `arr_len(words)`, so the empty result is
// observable without an `arr_get` on slot 53 of a zero-length array.
fn fail_closed_driver_src(codes: &[u64], via_stream: bool) -> String {
    let cap = if via_stream { 24 } else { 16 };
    let mut s = String::new();
    s.push_str("Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\n");
    s.push_str(&format!(
        "Q(use) pipeline : \"pipeline.qnl\" @ sha-256:{};\n",
        pipeline_pin()
    ));
    s.push_str("Q(type) TT : u64;\nQ(anchor) zz : Q(0) : TT;\n");
    s.push_str(&format!(
        "Q(arr_new)<u64, cap({cap})> -> arr : Q(array)<u64, cap({cap})>;\n"
    ));
    let mut prev = "arr".to_string();
    for (i, c) in codes.iter().enumerate() {
        s.push_str(&format!(
            "Q(store)({prev}, Q({c})) -> b{i} : Q(array)<u64, cap({cap})>;\n"
        ));
        prev = format!("b{i}");
    }
    if via_stream {
        s.push_str(&format!(
            "pipeline::lex_all({prev}) -> toks : Q(array)<u64, cap(24)>;\n"
        ));
        s.push_str("pipeline::parse_all(toks) -> nodes : Q(array)<u64, cap(16)>;\n");
        s.push_str("pipeline::emit_program(nodes) -> words : Q(array)<u64, cap(56)>;\n");
    } else {
        s.push_str(&format!(
            "pipeline::emit_program({prev}) -> words : Q(array)<u64, cap(56)>;\n"
        ));
    }
    s.push_str("Q(arr_len)(words) -> ln : u64;\n");
    s.push_str("Q(drop)(words);\n");
    s.push_str("emit receipt;\n");
    s
}

fn assert_fail_closed(tag: &str, codes: &[u64], via_stream: bool) {
    assert!(qnir_cmd().exists(), "qnir binary required");
    let d = setup(tag);
    let text = fail_closed_driver_src(codes, via_stream);
    let driver = d.join("driver.qnl");
    std::fs::write(&driver, &text).unwrap();
    let p = modules::load_program(&driver).unwrap();
    assert!(gates::check(&p, &text).is_empty(), "driver gates ({tag})");
    let ok5 = lower::lower_with_target(&p, &text, "qir-enc-5");
    assert!(
        ok5.ok,
        "qir-enc-5 ({tag}): {:?}",
        ok5.diagnostics.iter().map(|x| &x.code).collect::<Vec<_>>()
    );
    // Same honest bound as run_case (measured pipeline B_hat).
    assert!(ok5.b_hat.unwrap() <= 65000, "B_hat budget ({tag}): {}", ok5.b_hat.unwrap());

    let cbor = d.join("driver.cbor");
    std::fs::write(&cbor, ok5.cbor.as_ref().unwrap()).unwrap();
    let rust = qnir_out(&cbor, 2000000);
    assert!(rust.contains("outcome: SUCCESS"), "rust ({tag}): {rust}");
    assert_eq!(key_lines(&rust).len(), 5, "rust summary lines ({tag})");
    assert_eq!(ok5.b_hat, Some(parse_bhat(&rust)), "lower != qnir B_hat ({tag})");
    assert_eq!(last_scalar_i128(&rust), Some(0), "fail-closed empty words (rust, {tag}): {rust}");

    if let Some(py) = python_out(&cbor, 2000000) {
        assert!(py.contains("outcome: SUCCESS"), "python ({tag}): {py}");
        assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python summary parity ({tag})");
        assert_eq!(trace_lines(&rust), trace_lines(&py), "Rust/Python trace parity ({tag})");
        assert_eq!(last_scalar_i128(&py), Some(0), "fail-closed empty words (python, {tag}): {py}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

fn stream_codes(stream: &str) -> Vec<u64> {
    let mut codes: Vec<u64> = vec![0];
    codes.extend(stream.bytes().map(|b| b as u64));
    codes.push(0);
    while codes.len() < 24 {
        codes.push(0);
    }
    codes.truncate(24);
    codes
}

#[test]
fn pipeline_incomplete_bind_streams_fail_closed() {
    // `7;` parses to nodes [0] (state slot only: the bare literal never
    // binds), `3+4;` to [0, op] (the ADD node has no `->x` target).
    // Both previously fataled inside the template build.
    for (tag, stream) in [("stream7", "7;"), ("stream34", "3+4;")] {
        assert_fail_closed(tag, &stream_codes(stream), true);
    }
}

#[test]
fn pipeline_bind_then_op_nodes_fail_closed() {
    // Mixed shape exercised synthetically at the nodes boundary: the bind
    // word for `x` followed by an unpaired ADD node word. `iserr` is set
    // by the unpaired-op term, so the build is dropped.
    assert_fail_closed(
        "bindop",
        &[0, 3407992, 3342848, 0, 0, 0, 0, 0],
        false,
    );
}

// T212: >255 literal overflow latches poison in parse_step; the sentinel
// bind then makes emit_program select empty (no mod-256 wraparound).
#[test]
fn pipeline_overflow_256_fails_closed_empty() {
    assert_fail_closed("ovf256", &stream_codes("256->x; a->b;;"), true);
}

#[test]
#[should_panic(expected = "seed driver stream cap")]
fn pipeline_overlong_stream_rejected_loudly() {
    // T253: streams over the 22-byte budget (24 codes incl. terminators)
    // fail at harness construction with the cap named — never truncated.
    let _ = driver_src("0123456789abcdef0123456");
}

#[test]
fn pipeline_sub_emit_program_fails_closed() {
    // T248: emit_program has no SUB selector (its template selects ADD only),
    // so a bit-11 SUB bind must fail closed (empty program) instead of
    // silently emitting OP_ADD. Valid ADD parity is preserved by the
    // byte-exact cases above (lit0/add34/add00).
    assert_fail_closed("sub94ep", &stream_codes("9-4->x; a->b;;"), true);
}
