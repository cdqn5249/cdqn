//! T162: Stage-2 dynamic general emitter — `dynemit.qnl` replaces the
//! hardcoded 37/54-chunk emit templates with (1) a dynamic instruction-word
//! builder (`build_words`: framed block header + CONST/ADD/EMIT/HALT words
//! assembled from AST binds into a variable-length word array, padded to
//! len 44 with the true count in slot 43) and (2) a multi-byte CBOR framer
//! (`frame_envelope`: shortest-form heads incl. info 24/25, Text keys,
//! big-endian word packing for the key-6 stream, empty Array(0) keys).
//! Existing Stage-1 seed files are imported byte-identical (pins unchanged).

use qnlangc::{gates, lower, modules, parser};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const PIN_TYPES_CRLF: &str = "be1e5d8919845ffdd5d3ab80576edb6a33df05855a1b8c5218ec7c6253865b0e";
const PIN_LEXER_LF: &str = "b768079d5be004d8f77269d37b5d51eeee76b43597b037c3fd2ff3a454fe9cc3";
const PIN_PARSER_LF: &str = "98c4b622f1b02f4ef4ede7e42fba0028ae76296d459a8b9a428b1c3e2f2ee12f";
const PIN_EMIT_LF: &str = "c988dd149dd86c320493c1a6591b542022b6aa8ac49534b227a2bf16fb457007";
const PIN_PIPELINE_LF: &str = "0b937a852cda523b59cdb6f8190dd66b2fcb99502c883db041f0bd0e6f803939";
const PIN_CBOR: &str = "67e02e4228d062926c353bbfb44af4798b42f27417cb46cfa72669770a34e766";

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn stage1(name: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../qnlangc-stage1").join(name)
}

fn repo_path(rel: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../..").join(rel)
}

fn normalized(bytes: &[u8]) -> Vec<u8> {
    let mut buf = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' && i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
            i += 1;
        }
        buf.push(bytes[i]);
        i += 1;
    }
    buf
}

fn lf_hex(bytes: &[u8]) -> String {
    qnlangc::sha256::hex(&qnlangc::sha256::sha256(&normalized(bytes)))
}

fn raw_hex(bytes: &[u8]) -> String {
    qnlangc::sha256::hex(&qnlangc::sha256::sha256(bytes))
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
        // T203: exact parity, no normalization — T197/T199 made Rust
        // and Python trace rendering identical (tuple/zoom results
        // render `none` in both; sid-0 defining insns render their
        // integer in both), so the T193 out=X rewrite is gone.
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
    if rel.exists() {
        return rel;
    }
    let dbg = repo_path("src/qnir/target/debug/qnir.exe");
    if dbg.exists() {
        return dbg;
    }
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

/// Extract the framed envelope bytes from the driver's sequential
/// `ARR_GET(bytes, Q(i))` reads (entry program, `prog=0`), in order.
fn extract_prog0_gets(out: &str) -> Vec<u64> {
    let mut vals = Vec::new();
    for line in out.lines() {
        if line.starts_with("trace[") && line.contains("prog=0") && line.contains("op=ARR_GET") {
            if let Some(pos) = line.find(" out=") {
                let v = line[pos + 5..].split_whitespace().next().unwrap_or("");
                if let Ok(n) = v.parse::<u64>() {
                    vals.push(n);
                }
            }
        }
    }
    vals
}

fn last_scalar_i128(out: &str) -> Option<i128> {
    let mut last = None;
    for line in out.lines() {
        if !line.starts_with("trace[") {
            continue;
        }
        if let Some(pos) = line.find(" out=") {
            let val = line[pos + 5..].split_whitespace().next().unwrap_or("");
            if let Ok(n) = val.parse::<i128>() {
                last = Some(n);
            }
        }
    }
    last
}

fn reference_cbor(expr: &str, expected_len: usize) -> Vec<u8> {
    let body = if expr.contains("->") {
        format!("{} emit receipt;\n", expr)
    } else {
        format!("{}->x:T; emit receipt;\n", expr)
    };
    let src = format!(
        "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\n{}",
        body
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

fn stage1_pin(name: &str) -> String {
    lf_hex(&std::fs::read(stage1(name)).unwrap())
}

/// Copy the Stage-1 seed into a unique temp dir. The module loader hashes
/// raw file bytes: `types.qnl` stays CRLF (pinned over CRLF bytes), the
/// rest are LF-normalized (pinned over LF digests; runbook §5).
fn setup(tag: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let d = std::env::temp_dir().join(format!(
        "qnlangc-stage2-dynemit-{}-{}-{}",
        std::process::id(),
        tag,
        n
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    for f in ["types.qnl", "cbor.qnl"] {
        std::fs::copy(stage1(f), d.join(f)).unwrap();
    }
    for f in ["lexer.qnl", "parser.qnl", "emit.qnl", "pipeline.qnl", "dynemit.qnl"] {
        let data = normalized(&std::fs::read(stage1(f)).unwrap());
        std::fs::write(d.join(f), data).unwrap();
    }
    d
}

/// Synthetic parser-format binds (`nodes[1]`, `nodes[2]`), exactly as
/// `pipeline::parse_all` emits them (measured from Stage-1 driver traces,
/// T158): the dynemit stages' input contract is the bind array, and the
/// lex/parse stages themselves are covered by `stage2_pipeline_seed`.
/// Feeding binds directly keeps executed-step counts (and therefore the
/// quadratic per-step store-hash cost in both QnIR artifacts) within the
/// calibrated test caps.
fn driver_src(binds: &[u64], word_len: usize) -> String {
    let mut s = String::new();
    s.push_str("Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\n");
    s.push_str(&format!(
        "Q(use) dynemit : \"dynemit.qnl\" @ sha-256:{};\n",
        stage1_pin("dynemit.qnl")
    ));
    s.push_str("Q(type) TT : u64;\nQ(anchor) zz : Q(0) : TT;\n");
    s.push_str("Q(arr_new)<u64, cap(16)> -> arr : Q(array)<u64, cap(16)>;\n");
    let mut prev = "arr".to_string();
    let mut nodes: Vec<u64> = vec![0];
    nodes.extend_from_slice(binds);
    for (i, c) in nodes.iter().enumerate() {
        s.push_str(&format!(
            "Q(store)({prev}, Q({c})) -> b{i} : Q(array)<u64, cap(16)>;\n"
        ));
        prev = format!("b{i}");
    }
    s.push_str(&format!(
        "dynemit::build_words({prev}) -> words : Q(array)<u64, cap(64)>;\n"
    ));
    s.push_str("dynemit::frame_envelope(words) -> outb : Q(array)<u64, cap(80)>;\n");
    for i in 0..word_len {
        s.push_str(&format!("Q(arr_get)(outb, Q({i})) -> g{i} : u64;\n"));
        s.push_str(&format!("g{i} + Q(0) -> t{i} : u64;\n"));
    }
    s.push_str("Q(drop)(outb);\n");
    s.push_str("emit receipt;\n");
    s
}

fn run_case(
    tag: &str,
    binds: &[u64],
    expr: &str,
    len: usize,
    word_len: usize,
    work: u64,
    n_insn: u64,
    expect: i128,
) {
    assert!(qnir_cmd().exists(), "qnir binary required");
    let d = setup(tag);
    let text = driver_src(binds, word_len);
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
    // Measured B_hat = 16052..16608 across cases (straight-line loop
    // builder executes all 3 bind blocks, masked appends), DP == executed;
    // 20000 is the smallest round bound above the measured maximum.
    assert!(ok5.b_hat.unwrap() <= 20000, "B_hat budget ({tag})");

    let cbor = d.join("driver.cbor");
    std::fs::write(&cbor, ok5.cbor.as_ref().unwrap()).unwrap();

    let rust = qnir_out(&cbor, 4000000);
    assert!(rust.contains("outcome: SUCCESS"), "rust ({tag}): {rust}");
    assert_eq!(key_lines(&rust).len(), 5, "rust summary lines ({tag})");

    if let Some(py) = python_out(&cbor, 4000000) {
        assert!(py.contains("outcome: SUCCESS"), "python ({tag}): {py}");
        assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python summary parity ({tag})");
        assert_eq!(trace_lines(&rust), trace_lines(&py), "Rust/Python trace parity ({tag})");
    }

    let reference = reference_cbor(expr, len);
    let vals = extract_prog0_gets(&rust);
    assert_eq!(vals.len(), word_len, "extracted word count ({tag})");
    let mut emitted: Vec<u8> = Vec::new();
    for &v in &vals {
        emitted.extend_from_slice(&v.to_be_bytes());
    }
    emitted.truncate(len);
    assert_eq!(emitted, reference, "dynemit bytes equal qnlangc reference ({tag})");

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
fn dynemit_is_pure_library_and_existing_pins_untouched() {
    let d = setup("lib");
    let lib_path = d.join("dynemit.qnl");
    let src = std::fs::read_to_string(&lib_path).unwrap();
    let p = modules::load_program(&lib_path).unwrap();
    assert!(gates::check(&p, &src).is_empty(), "dynemit library gates");
    assert!(!src.contains("emit receipt"), "pure Library: zero top-level emit");
    assert_eq!(lf_hex(&std::fs::read(stage1("lexer.qnl")).unwrap()), PIN_LEXER_LF);
    assert_eq!(lf_hex(&std::fs::read(stage1("parser.qnl")).unwrap()), PIN_PARSER_LF);
    assert_eq!(lf_hex(&std::fs::read(stage1("emit.qnl")).unwrap()), PIN_EMIT_LF);
    assert_eq!(lf_hex(&std::fs::read(stage1("pipeline.qnl")).unwrap()), PIN_PIPELINE_LF);
    assert_eq!(raw_hex(&std::fs::read(stage1("cbor.qnl")).unwrap()), PIN_CBOR);
    let types_raw = std::fs::read(stage1("types.qnl")).unwrap();
    assert!(
        raw_hex(&types_raw) == PIN_TYPES_CRLF || lf_hex(&types_raw) == PIN_TYPES_CRLF,
        "types.qnl content changed"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn dynemit_lit_zero_byte_exact() {
    // nodes[1] = (48<<16)|120 (bind for `0` at `;`, tg='x'); the loop
    // builder consumes binds[1..len], so no trailing second-statement bind.
    run_case("lit0", &[3145848], "Q(0)", 283, 36, 36, 4, 0);
}

#[test]
fn dynemit_add34_byte_exact() {
    // nodes[1]/[2] measured from the stage1_emit_add34 driver trace (T158).
    run_case("add34", &[3342336, 3407992], "Q(3)+Q(4)", 428, 54, 44, 6, 7);
}

// T165: negated literal (INT_NEG imm tag 2) — bind packs lv=90 (48+42),
// sign bit 8, tg='x' (120): (90<<16)|(1<<8)|120.
#[test]
fn dynemit_neg42_byte_exact() {
    run_case("neg42", &[5898616], "-Q(42)", 291, 37, 36, 4, -42);
}

// T213: three-digit positive literal — lv=248 (48+200), tg='x' (120):
// (248<<16)|120. word_len=37 (37 outb words carry the 291 B envelope).
#[test]
fn dynemit_lit200_byte_exact() {
    run_case("lit200", &[16253048], "Q(200)", 291, 37, 36, 4, 200);
}

// T213: lv=47 (48+255 mod 256), tg='x' (120): (47<<16)|120.
#[test]
fn dynemit_lit255_byte_exact() {
    run_case("lit255", &[3080312], "Q(255)", 291, 37, 36, 4, 255);
}

// T212: lv=47 (48+255 mod 256), sign bit 8, tg='x': (47<<16)|(1<<8)|120.
#[test]
fn dynemit_neg255_byte_exact() {
    run_case("neg255", &[3080568], "-Q(255)", 291, 37, 36, 4, -255);
}

// T165: both operands zero — bind_a emitted at `+` (lv=48, tg=0), bind_b
// at `;` (lv=48, tg='x').
#[test]
fn dynemit_add00_byte_exact() {
    run_case("add00", &[3145728, 3145848], "Q(0)+Q(0)", 412, 52, 44, 6, 0);
}

// T165: asymmetric zero — first operand zero imm, second nonzero.
#[test]
fn dynemit_add04_byte_exact() {
    run_case("add04", &[3145728, 3407992], "Q(0)+Q(4)", 420, 53, 44, 6, 4);
}

// T168: two literal statements — binds (51<<16)|97 ('3', tg='a') and
// (52<<16)|98 ('4', tg='b'); reference 364 B / 5 insns (probe-verified).
#[test]
fn dynemit_multi2_byte_exact() {
    run_case(
        "multi2",
        &[3342433, 3407970],
        "Q(3)->a:T; Q(4)->b:T;",
        364,
        46,
        40,
        5,
        4,
    );
}

// T168: three literal statements (44 framed words, within pad-64).
#[test]
fn dynemit_multi3_byte_exact() {
    run_case(
        "multi3",
        &[3342433, 3407970, 3474467],
        "Q(3)->a:T; Q(4)->b:T; Q(5)->c:T;",
        436,
        55,
        44,
        6,
        5,
    );
}

// T168: mixed literal + ADD statements — bind3 (tg='a'), ADD pair
// (tg=0 pending lv=48, tg='b' lv=52); reference 492 B / 7 insns.
#[test]
fn dynemit_mixed_byte_exact() {
    run_case(
        "mixed",
        &[3342433, 3145728, 3407970],
        "Q(3)->a:T; Q(0)+Q(4)->b:T;",
        492,
        62,
        48,
        7,
        4,
    );
}

// T169: OP_MUL pair — bind_a carries is_mul at bit 10 (1024) with tg=0;
// reference encodes opcode 7 where ADD uses 5, otherwise identical shape.
#[test]
fn dynemit_mul34_byte_exact() {
    run_case("mul34", &[3343360, 3407992], "Q(3)*Q(4)", 428, 54, 44, 6, 12);
}

#[test]
#[ignore = "T241/T242/T243/T244: dynemit seed op-select has no SUB (tag 6) arm for any operand values (sub94 + sub00 scope probes); T244 surgical mirror reverted (lane overlap breaks e2e) — un-ignore when the seed is regenerated per t242 spec"]
fn dynemit_sub00_byte_exact() {
    // Scope probe: zero operands. lhs word = add00 lhs 3145728 + 512 (tag 6 vs 5).
    run_case("sub00", &[3146240, 3145848], "Q(0)-Q(0)", 412, 52, 44, 6, 0);
}

#[test]
#[ignore = "T242/T244: e2e SUB probe — pipeline parser op-lane encoding for '-' plus dynemit tag-6 select both missing (see t241/t242/t244 receipts); un-ignore when both seeds are regenerated"]
fn dynemit_pipeline_e2e_sub94_byte_exact() {
    run_case_e2e("e2esub", "9-4->x;;;;", "Q(9)-Q(4)", 428, 54, 60000, 44, 6, 5);
}

#[test]
#[ignore = "T241/T244: dynemit seed op-select has no SUB (tag 6) arm — emitted ADD (5) vs reference SUB (6) byte diff recorded in t241 receipt; T244 surgical mirror reverted (see t244 receipt); un-ignore when the seed select is regenerated with tag 6"]
fn dynemit_sub94_byte_exact() {
    // T241 probe: SUB (tag 6) between ADD (5) and MUL (7) op lanes:
    // first bind = add34 lhs3 word 3342336 + 1*512 (tag) + 6*65536 (digit 3->9).
    run_case("sub94", &[3736064, 3407992], "Q(9)-Q(4)", 428, 54, 44, 6, 5);
}

#[test]
fn dynemit_mul00_byte_exact() {
    run_case("mul00", &[3146752, 3145848], "Q(0)*Q(0)", 412, 52, 44, 6, 0);
}

// T169: mixed literal + MUL statements (3 binds, pad-64 frame).
#[test]
fn dynemit_mixed_mul_byte_exact() {
    run_case(
        "mixedmul",
        &[3474465, 3343360, 3407970],
        "Q(5)->a:T; Q(3)*Q(4)->b:T;",
        500,
        63,
        48,
        7,
        12,
    );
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

/// T165 end-to-end wiring driver: byte array -> `pipeline::lex_all` ->
/// `pipeline::parse_all` -> `dynemit::build_words` -> `frame_envelope`.
fn driver_src_e2e(stream: &str, word_len: usize) -> String {
    // T240: same loud stream-cap discipline as the pipeline harness —
    // assert the 14-byte budget (16 codes incl. terminators), never truncate.
    assert!(
        stream.len() <= 14,
        "seed driver stream cap: {stream:?} exceeds the 14-byte stream budget (16 codes incl. terminators)"
    );
    let mut codes: Vec<u64> = vec![0];
    codes.extend(stream.bytes().map(|b| b as u64));
    codes.push(0);
    while codes.len() < 16 {
        codes.push(0);
    }
    let mut s = String::new();
    s.push_str("Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\n");
    s.push_str(&format!(
        "Q(use) pipeline : \"pipeline.qnl\" @ sha-256:{};\n",
        stage1_pin("pipeline.qnl")
    ));
    s.push_str(&format!(
        "Q(use) dynemit : \"dynemit.qnl\" @ sha-256:{};\n",
        stage1_pin("dynemit.qnl")
    ));
    s.push_str("Q(type) TT : u64;\nQ(anchor) zz : Q(0) : TT;\n");
    s.push_str("Q(arr_new)<u64, cap(16)> -> arr : Q(array)<u64, cap(16)>;\n");
    let mut prev = "arr".to_string();
    for (i, c) in codes.iter().enumerate() {
        s.push_str(&format!(
            "Q(store)({prev}, Q({c})) -> b{i} : Q(array)<u64, cap(16)>;\n"
        ));
        prev = format!("b{i}");
    }
    s.push_str(&format!(
        "pipeline::lex_all({prev}) -> toks : Q(array)<u64, cap(16)>;\n"
    ));
    s.push_str("pipeline::parse_all(toks) -> nodes : Q(array)<u64, cap(16)>;\n");
    s.push_str("dynemit::build_words(nodes) -> words : Q(array)<u64, cap(64)>;\n");
    s.push_str("dynemit::frame_envelope(words) -> outb : Q(array)<u64, cap(80)>;\n");
    for i in 0..word_len {
        s.push_str(&format!("Q(arr_get)(outb, Q({i})) -> g{i} : u64;\n"));
        s.push_str(&format!("g{i} + Q(0) -> t{i} : u64;\n"));
    }
    s.push_str("Q(drop)(outb);\n");
    s.push_str("emit receipt;\n");
    s
}

// T165/T168 end-to-end pipeline -> dynemit wiring.
// Parity split (documented): full Python *driver* parity for
// lex_all/parse_all is covered by `stage2_pipeline_seed`, and for the
// dynemit stages by the synthetic cases above (both artifacts); these
// cases assert lower DP B_hat == QnIR B_hat, Rust driver byte-exactness,
// and re-execution of the emitted envelope in both artifacts — keeping
// this binary and the full suite inside their calibrated caps.
// Note: lex_all pads tokens only from length >= 8 (df<=4 decomposition),
// so the lit0 stream pads with extra `;` tokens (which emit no binds)
// instead of a trailing second statement (which would add a bind).
fn run_case_e2e(
    tag: &str,
    stream: &str,
    expr: &str,
    len: usize,
    word_len: usize,
    dp_cap: u64,
    work: u64,
    n_insn: u64,
    expect: i128,
) {
    assert!(qnir_cmd().exists(), "qnir binary required");
    let d = setup(tag);
    let text = driver_src_e2e(stream, word_len);
    let driver = d.join("driver.qnl");
    std::fs::write(&driver, &text).unwrap();
    let p = modules::load_program(&driver).unwrap();

    assert!(gates::check(&p, &text).is_empty(), "e2e driver gates ({tag})");
    let ok5 = lower::lower_with_target(&p, &text, "qir-enc-5");
    assert!(
        ok5.ok,
        "e2e qir-enc-5 ({tag}): {:?}",
        ok5.diagnostics.iter().map(|x| &x.code).collect::<Vec<_>>()
    );
    let dp_bhat = ok5.b_hat.unwrap();
    assert!(dp_bhat <= dp_cap, "e2e B_hat budget ({tag}, DP={dp_bhat})");

    let cbor = d.join("driver.cbor");
    std::fs::write(&cbor, ok5.cbor.as_ref().unwrap()).unwrap();
    let rust = qnir_out(&cbor, 4000000);
    assert!(rust.contains("outcome: SUCCESS"), "e2e rust ({tag}): {rust}");
    assert_eq!(parse_bhat(&rust), dp_bhat, "e2e lower DP B_hat != QnIR B_hat ({tag})");

    let reference = reference_cbor(expr, len);
    let vals = extract_prog0_gets(&rust);
    assert_eq!(vals.len(), word_len, "e2e extracted word count ({tag})");
    let mut emitted: Vec<u8> = Vec::new();
    for &v in &vals {
        emitted.extend_from_slice(&v.to_be_bytes());
    }
    emitted.truncate(len);
    assert_eq!(emitted, reference, "e2e dynemit bytes equal qnlangc reference ({tag})");

    let emitted_cbor = d.join("emitted.cbor");
    std::fs::write(&emitted_cbor, &emitted).unwrap();
    let rr = qnir_out(&emitted_cbor, 100000);
    assert!(rr.contains("outcome: SUCCESS"), "e2e rust emitted ({tag}): {rr}");
    assert!(rr.contains(&format!("Work(E) = {work} U")), "e2e rust emitted work ({tag}): {rr}");
    assert!(rr.contains(&format!("n = {n_insn}")), "e2e rust emitted n ({tag}): {rr}");
    assert_eq!(last_scalar_i128(&rr), Some(expect), "e2e emitted value ({tag})");
    if let Some(pr) = python_out(&emitted_cbor, 100000) {
        assert!(pr.contains("outcome: SUCCESS"), "e2e python emitted ({tag}): {pr}");
        assert!(pr.contains(&format!("Work(E) = {work} U")), "e2e python emitted work ({tag}): {pr}");
        assert_eq!(last_scalar_i128(&pr), Some(expect), "e2e python emitted value ({tag})");
        assert_eq!(key_lines(&rr), key_lines(&pr), "e2e emitted envelope parity ({tag})");
    }

    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn dynemit_pipeline_e2e_lit_zero_byte_exact() {
    // Bound 60000 unchanged; T206 re-measured the builder (unpaired-bind
    // guard added to dynemit) at DP == QnIR == 48192 on this host.
    run_case_e2e("e2e", "0->x;;;;", "Q(0)", 283, 36, 60000, 36, 4, 0);
}

#[test]
fn dynemit_pipeline_e2e_multi2_byte_exact() {
    // Bound 60000 unchanged; T206 re-measured the builder at
    // DP == QnIR == 48392 on this host.
    run_case_e2e(
        "e2emulti",
        "3->a; 4->b;",
        "Q(3)->a:T; Q(4)->b:T;",
        364,
        46,
        60000,
        40,
        5,
        4,
    );
}

// T193: fail-closed error paths. build_words must mark slot 63 with
// u64::MAX (sentinel bind / >3 binds) and frame_envelope must return an
// empty array; the probe driver encodes ismax*10 + frame_len as its
// scalar result (expect 10). Error paths skip emitted-envelope
// re-execution (there is no envelope).
fn error_driver_src(binds: &[u64]) -> String {
    let mut s = String::new();
    s.push_str("Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\n");
    s.push_str(&format!(
        "Q(use) dynemit : \"dynemit.qnl\" @ sha-256:{};\n",
        stage1_pin("dynemit.qnl")
    ));
    s.push_str("Q(type) TT : u64;\nQ(anchor) zz : Q(0) : TT;\n");
    s.push_str("Q(arr_new)<u64, cap(16)> -> arr : Q(array)<u64, cap(16)>;\n");
    let mut prev = "arr".to_string();
    let mut nodes: Vec<u64> = vec![0];
    nodes.extend_from_slice(binds);
    for (i, c) in nodes.iter().enumerate() {
        s.push_str(&format!(
            "Q(store)({prev}, Q({c})) -> b{i} : Q(array)<u64, cap(16)>;\n"
        ));
        prev = format!("b{i}");
    }
    s.push_str(&format!(
        "dynemit::build_words({prev}) -> words : Q(array)<u64, cap(64)>;\n"
    ));
    s.push_str("Q(arr_get)(words, Q(63)) -> slot63 : u64;\n");
    s.push_str("dynemit::frame_envelope(words) -> outb : Q(array)<u64, cap(80)>;\n");
    s.push_str("Q(arr_len)(outb) -> flen : u64;\n");
    s.push_str("(slot63 != Q(18446744073709551615)) -> notmax : u64;\n");
    s.push_str("Q(1) - notmax -> ismax : u64;\n");
    s.push_str("ismax * Q(10) -> code10 : u64;\n");
    s.push_str("code10 + flen -> code : u64;\n");
    s.push_str("Q(drop)(outb);\n");
    s.push_str("emit receipt;\n");
    s
}

fn run_error_case(tag: &str, binds: &[u64]) {
    assert!(qnir_cmd().exists(), "qnir binary required");
    let d = setup(tag);
    let text = error_driver_src(binds);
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
    assert!(ok5.b_hat.unwrap() <= 20000, "B_hat budget ({tag})");
    let cbor = d.join("driver.cbor");
    std::fs::write(&cbor, ok5.cbor.as_ref().unwrap()).unwrap();
    let rust = qnir_out(&cbor, 4000000);
    assert!(rust.contains("outcome: SUCCESS"), "rust ({tag}): {rust}");
    assert_eq!(last_scalar_i128(&rust), Some(10), "fail-closed code ({tag})");
    if let Some(py) = python_out(&cbor, 4000000) {
        assert!(py.contains("outcome: SUCCESS"), "python ({tag}): {py}");
        assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python summary parity ({tag})");
        assert_eq!(last_scalar_i128(&py), Some(10), "python fail-closed code ({tag})");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn dynemit_sentinel_bind_fails_closed_empty_frame() {
    // Parser sentinel bind (1 << 24) in slot 1: slot 63 = u64::MAX and
    // the framed output is empty.
    run_error_case("err_sentinel", &[4294967295]);
}

#[test]
fn dynemit_four_binds_fail_closed_empty_frame() {
    // Four literal binds (over the 3-bind builder scope): slot 63 =
    // u64::MAX and the framed output is empty.
    run_error_case("err_binds4", &[3342433, 3407970, 3474467, 3539044]);
}

#[test]
fn dynemit_incomplete_bind_fails_closed_empty_frame() {
    // T206: the three unpaired-bind shapes. `[0]` is the node array of a
    // stream whose only statement never completes a bind (`7;`);
    // `[0, op]` is a bare operator (`3+4;`); `[0, bind, op]` is a bind
    // followed by an unfinished statement. All three must land on the
    // same fail-closed marker (slot 63 = u64::MAX, frame len 0, probe
    // scalar 10) instead of building a frame from a partial bind.
    let cases: [(&str, &[u64]); 3] = [
        ("err_empty", &[]),
        ("err_bare_op", &[3342848]),
        ("err_bind_op", &[3407992, 3342848]),
    ];
    for (tag, binds) in cases {
        run_error_case(tag, binds);
    }
}

#[test]
#[should_panic(expected = "seed driver stream cap")]
fn dynemit_overlong_stream_rejected_loudly() {
    // T240: same loud stream-cap discipline as the pipeline harness.
    let _ = driver_src_e2e("0123456789abcdef", 36);
}
