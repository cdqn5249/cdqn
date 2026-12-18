//! T261: Stage-2 v2 Slice 1 — clean v2 lexer seed over scalar
//! `Q(array)<u64, cap(8)>` under `dcc_loop_1` + `--target qir-enc-5`.
//!
//! The seed `src/qnlangc-stage2/lexer.qnl` exposes `lex_scan(buf)` (fold over
//! the 8-byte padded input buffer, token arrays accumulated with `Q(arr_set)`)
//! and `lex_entry(buf)` (OP_CALL pass-through). Each driver below builds an
//! 8-byte input, calls `lex_entry` across OP_CALL/OP_RET, hashes the returned
//! token array (header + `Q(array)<u64>`) and reads the result back so the
//! scalar is observable in `--eval-cbor`. Valid token arrays must match the
//! exact expected token stream; invalid/overflow/empty/whitespace inputs must
//! fail closed with a zero-token header (last scalar 0).
//!
//! Every case asserts: `dcc_loop_1` profile, `s_max = 4096` (s_count <= s_cap),
//! `c_max = 8`, `f_max = 64`, lowering ok, lower B_hat == QnIR B_hat, and
//! Rust qnir == Python qnir_ref key lines + last scalar.

use std::path::PathBuf;
use std::process::Command;

use qnlangc::{gates, lower, parser};

mod common;
#[allow(unused_imports)]
use common::*;

const SEED_REL: &str = "src/qnlangc-stage2/lexer.qnl";
const TARGET: &str = "qir-enc-5";

/// Token word encoding: `(kind << 32) + value`.
const fn tok(kind: u64, value: u64) -> u64 {
    (kind << 32) + value
}

// kind: 1 Ident, 2 Int, 3 Arrow, 4 Semi, 5 Colon, 6 LParen, 7 RParen,
// 8 LBrace, 9 RBrace, 10 Comma, 11 Lt, 12 Gt, 13 Eq, 14 Plus, 15 Minus,
// 16 Star.
const VALID_CASES: &[(&str, [u64; 8], &[u64])] = &[
    (
        "arrow42",
        [97, 32, 45, 62, 32, 52, 50, 59],
        &[tok(1, 97), tok(3, 0), tok(2, 42), tok(4, 0)],
    ),
    (
        "eq123",
        [120, 61, 49, 50, 51, 0, 0, 0],
        &[tok(1, 120), tok(13, 0), tok(2, 123)],
    ),
    (
        "delims",
        [40, 41, 123, 125, 60, 0, 0, 0],
        &[
            tok(6, 0),
            tok(7, 0),
            tok(8, 0),
            tok(9, 0),
            tok(11, 0),
        ],
    ),
    (
        "ops2",
        [62, 58, 44, 59, 61, 43, 0, 0],
        &[
            tok(12, 0),
            tok(5, 0),
            tok(10, 0),
            tok(4, 0),
            tok(13, 0),
            tok(14, 0),
        ],
    ),
    (
        "minusstar",
        [45, 42, 0, 0, 0, 0, 0, 0],
        &[tok(15, 0), tok(16, 0)],
    ),
    (
        "splitminus",
        [45, 32, 62, 0, 0, 0, 0, 0],
        &[tok(15, 0), tok(12, 0)],
    ),
    (
        "numws",
        [49, 50, 32, 51, 0, 0, 0, 0],
        &[tok(2, 12), tok(2, 3)],
    ),
];

const FAIL_CASES: &[(&str, [u64; 8])] = &[
    ("capacity", [97, 98, 99, 100, 101, 102, 103, 104]),
    ("invalid", [97, 35, 98, 0, 0, 0, 0, 0]),
    ("empty", [0, 0, 0, 0, 0, 0, 0, 0]),
    ("whitespace", [32, 32, 32, 32, 32, 32, 32, 32]),
];

fn seed_src() -> String {
    std::fs::read_to_string(repo(SEED_REL)).expect("read src/qnlangc-stage2/lexer.qnl")
}

fn sha256_hex(data: &[u8]) -> String {
    qnlangc::sha256::hex(&qnlangc::sha256::sha256(data))
}

fn key_lines(out: &str) -> Vec<String> {
    out.lines()
        .filter(|l| {
            l.starts_with("B_hat")
                || l.starts_with("outcome:")
                || l.starts_with("cause:")
                || l.starts_with("Work(E)")
                || l.starts_with("n = ")
                || l.starts_with("final P1")
        })
        .map(|l| l.trim().to_string())
        .collect()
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

fn last_scalar(out: &str) -> Option<i128> {
    let mut last = None;
    for line in out.lines() {
        if !line.starts_with("trace[") {
            continue;
        }
        if let Some(pos) = line.find(" out=") {
            let tok = line[pos + 5..].split_whitespace().next().unwrap_or("");
            if let Ok(v) = tok.parse::<i128>() {
                last = Some(v);
            }
        }
    }
    last
}

/// Top-level driver appended to the seed. Builds the fixed 8-byte padded
/// input buffer, calls `lex_entry` (OP_CALL pass array / OP_RET return array),
/// and for `k > 0` hashes `(alen, n, kind_j, value_j)` with a 32-bit masked
/// rolling hash, stores it in slot 0 and reads it back so the last scalar is
/// the hash. For `k == 0` the last scalar is the header `n` (0 = fail closed).
fn driver(bytes: [u64; 8], k: usize) -> String {
    let mut lines = vec!["Q(arr_new)<u64, cap(8)> -> b0 : Q(array)<u64, cap(8)>;".to_string()];
    let mut prev = "b0".to_string();
    for (i, b) in bytes.iter().enumerate() {
        let next = format!("b{}", i + 1);
        lines.push(format!(
            "Q(store)({}, Q({})) -> {} : Q(array)<u64, cap(8)>;",
            prev, b, next
        ));
        prev = next;
    }
    lines.push(format!(
        "lex_entry({}) -> toks : Q(array)<u64, cap(8)>;",
        prev
    ));
    lines.push("Q(arr_get)(toks, Q(0)) -> n : u64;".to_string());
    if k == 0 {
        lines.push("Q(drop)(toks);".to_string());
        lines.push("n + Q(0) -> chk : u64;".to_string());
    } else {
        lines.push("Q(arr_len)(toks) -> alen : u64;".to_string());
        for j in 1..=k {
            lines.push(format!("Q(arr_get)(toks, Q({})) -> s{} : u64;", j, j));
        }
        lines.push("Q(0) -> h0 : u64;".to_string());
        lines.push("h0 * Q(131) -> h1 : u64;".to_string());
        lines.push("h1 + alen -> h2 : u64;".to_string());
        lines.push("Q(band)(h2, Q(4294967295)) -> h3 : u64;".to_string());
        lines.push("h3 * Q(131) -> h4 : u64;".to_string());
        lines.push("h4 + n -> h5 : u64;".to_string());
        lines.push("Q(band)(h5, Q(4294967295)) -> h6 : u64;".to_string());
        let mut prev_h = "h6".to_string();
        for j in 1..=k {
            lines.push(format!("Q(bshr)(s{}, Q(32)) -> kj{} : u64;", j, j));
            lines.push(format!(
                "Q(band)(s{}, Q(4294967295)) -> vj{} : u64;",
                j, j
            ));
            lines.push(format!("{} * Q(131) -> hk{} : u64;", prev_h, j));
            lines.push(format!("hk{} + kj{} -> hka{} : u64;", j, j, j));
            lines.push(format!(
                "Q(band)(hka{}, Q(4294967295)) -> hkb{} : u64;",
                j, j
            ));
            lines.push(format!("hkb{} * Q(131) -> hv{} : u64;", j, j));
            lines.push(format!("hv{} + vj{} -> hva{} : u64;", j, j, j));
            lines.push(format!(
                "Q(band)(hva{}, Q(4294967295)) -> hb{} : u64;",
                j, j
            ));
            prev_h = format!("hb{}", j);
        }
        lines.push(format!(
            "Q(arr_set)(toks, Q(0), {}) -> toks2 : Q(array)<u64, cap(8)>;",
            prev_h
        ));
        lines.push("Q(arr_get)(toks2, Q(0)) -> chk : u64;".to_string());
        lines.push("Q(drop)(toks2);".to_string());
    }
    lines.push("emit receipt;".to_string());
    lines.join("\n") + "\n"
}

fn expected_hash(alen: u64, n: u64, toks: &[u64]) -> u64 {
    let mut h: u64 = 0;
    h = (h * 131 + alen) & 0xFFFF_FFFF;
    h = (h * 131 + n) & 0xFFFF_FFFF;
    for t in toks {
        h = (h * 131 + (t >> 32)) & 0xFFFF_FFFF;
        h = (h * 131 + (t & 0xFFFF_FFFF)) & 0xFFFF_FFFF;
    }
    h
}

fn check_and_lower(src: &str) -> (gates::GateMetrics, lower::LowerResult) {
    let p = parser::parse_source(src).expect("parse");
    let (ds, gm) = gates::check_with_target_and_metrics(&p, src, TARGET);
    assert!(
        ds.is_empty(),
        "gates: {:?}",
        ds.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>()
    );
    assert_eq!(gm.profile_ident, "dcc_loop_1");
    assert_eq!(gm.s_cap, 4096, "T260 s_max");
    assert_eq!(gm.c_cap, 8, "T260 c_max");
    assert_eq!(gm.f_max_cap, 64, "T260 f_max");
    assert!(gm.s_count > 0);
    assert!(
        gm.s_count <= gm.s_cap as u128,
        "s_count {} > s_cap {}",
        gm.s_count,
        gm.s_cap
    );
    assert!(
        gm.c_depth <= gm.c_cap,
        "c_depth {} > c_cap {}",
        gm.c_depth,
        gm.c_cap
    );
    assert!(
        gm.max_argc <= gm.f_max_cap,
        "argc_max {} > f_max {}",
        gm.max_argc,
        gm.f_max_cap
    );
    let r = lower::lower_with_target(&p, src, TARGET);
    assert!(
        r.ok,
        "lower: {:?}",
        r.diagnostics
            .iter()
            .map(|d| (&d.code, &d.actual))
            .collect::<Vec<_>>()
    );
    assert!(r.b_hat.is_some(), "b_hat must be recorded");
    (gm, r)
}

fn run_parity(r: &lower::LowerResult, label: &str, expect_last: i128) -> String {
    let dir = std::env::temp_dir().join(format!(
        "qnlangc-t261-{}-{}",
        label,
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    std::fs::write(&cbor, r.cbor.as_ref().expect("cbor")).unwrap();
    let o = Command::new(qnir_cmd())
        .arg("--eval-cbor")
        .arg(&cbor)
        .arg("--budget")
        .arg("200000")
        .output()
        .expect("qnir");
    let rust = String::from_utf8_lossy(&o.stdout).to_string();
    assert!(rust.contains("outcome: SUCCESS"), "rust {label}:\n{rust}");
    assert_eq!(
        r.b_hat,
        Some(parse_bhat(&rust)),
        "lower B_hat != qnir B_hat ({label})"
    );
    assert_eq!(
        last_scalar(&rust),
        Some(expect_last),
        "scalar mismatch ({label})\n{rust}"
    );
    let mut cmd = python_ref().expect("python/qnir-py required for strict parity");
    let po = cmd
        .arg("--eval-cbor")
        .arg(&cbor)
        .arg("--budget")
        .arg("200000")
        .output()
        .expect("python qnir_ref");
    let py = String::from_utf8_lossy(&po.stdout).to_string();
    assert!(py.contains("outcome: SUCCESS"), "python {label}:\n{py}");
    assert_eq!(
        key_lines(&rust),
        key_lines(&py),
        "Rust/Python key-line parity ({label})"
    );
    assert_eq!(
        last_scalar(&rust),
        last_scalar(&py),
        "Rust/Python scalar parity ({label})"
    );
    let _ = std::fs::remove_dir_all(&dir);
    rust
}

#[test]
fn seed_is_admissible_and_within_dcc_bounds() {
    let src = seed_src();
    let p = parser::parse_source(&src).expect("v2 lexer seed parse");
    let (ds, gm) = gates::check_with_target_and_metrics(&p, &src, TARGET);
    assert!(
        ds.is_empty(),
        "seed gates: {:?}",
        ds.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>()
    );
    assert_eq!(gm.profile_ident, "dcc_loop_1");
    assert_eq!(gm.s_cap, 4096);
    assert_eq!(gm.c_cap, 8);
    assert_eq!(gm.f_max_cap, 64);
    assert!(gm.s_count > 0 && gm.s_count <= gm.s_cap as u128);
    assert!(gm.c_depth <= gm.c_cap);
    assert!(gm.max_argc <= gm.f_max_cap);
    let r = lower::lower_with_target(&p, &src, TARGET);
    assert!(
        r.ok,
        "seed lower: {:?}",
        r.diagnostics
            .iter()
            .map(|d| (&d.code, &d.actual))
            .collect::<Vec<_>>()
    );
    assert_eq!(r.callees, 2, "lex_entry -> lex_scan OP_CALL chain");
    assert!(r.b_hat.is_some());
}

#[test]
fn valid_fragments_tokenize_with_rust_python_parity() {
    let seed = seed_src();
    let mut parity = 0;
    for &(name, bytes, toks) in VALID_CASES {
        let k = toks.len();
        let src = format!("{}{}", seed, driver(bytes, k));
        let (_gm, r) = check_and_lower(&src);
        assert_eq!(r.callees, 2, "{name}: scalar-array OP_CALL pass/return");
        let expect = expected_hash(k as u64 + 1, k as u64, toks);
        let rust = run_parity(&r, name, expect as i128);
        assert_eq!(
            rust.matches("op=OP_CALL").count(),
            2,
            "{name}: OP_CALL pass scalar array to callee"
        );
        assert_eq!(
            rust.matches("op=OP_RET").count(),
            2,
            "{name}: OP_RET return scalar array from callee"
        );
        parity += 1;
    }
    assert_eq!(parity, 7, "valid parity cases");
}

#[test]
fn fail_closed_cases_zero_tokens_with_rust_python_parity() {
    let seed = seed_src();
    let mut parity = 0;
    for &(name, bytes) in FAIL_CASES {
        let src = format!("{}{}", seed, driver(bytes, 0));
        let (_gm, r) = check_and_lower(&src);
        assert_eq!(r.callees, 2, "{name}: scalar-array OP_CALL pass/return");
        let _ = run_parity(&r, name, 0);
        parity += 1;
    }
    assert_eq!(parity, 4, "fail-closed parity cases");
}

#[test]
fn cli_emit_qir_matches_library_envelope() {
    let seed = seed_src();
    let (name, bytes, toks) = VALID_CASES[0];
    let src = format!("{}{}", seed, driver(bytes, toks.len()));
    let (_gm, r) = check_and_lower(&src);
    let _ = name;
    let dir = std::env::temp_dir().join(format!("qnlangc-t261-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("p.qnl");
    std::fs::write(&file, &src).unwrap();
    let out = dir.join("p.cbor");
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_qnlangc"));
    let o = Command::new(&exe)
        .arg("--emit-qir")
        .arg(&file)
        .arg("--target")
        .arg(TARGET)
        .arg("-o")
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "CLI failed: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(out.exists(), "CLI must write the envelope");
    let cli_bytes = std::fs::read(&out).unwrap();
    let lib_bytes = r.cbor.as_ref().unwrap();
    assert_eq!(cli_bytes, *lib_bytes, "CLI envelope != library envelope");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn stage1_seed_pins_untouched() {
    let raw_pins = [
        (
            "types.qnl",
            "be1e5d8919845ffdd5d3ab80576edb6a33df05855a1b8c5218ec7c6253865b0e",
        ),
        (
            "cbor.qnl",
            "67e02e4228d062926c353bbfb44af4798b42f27417cb46cfa72669770a34e766",
        ),
        (
            "lexer.qnl",
            "b768079d5be004d8f77269d37b5d51eeee76b43597b037c3fd2ff3a454fe9cc3",
        ),
        (
            "parser.qnl",
            "4fc0fcc616885d29f4f39dc6165caac75151c46c1e532e5b4be85faedc3fa990",
        ),
        (
            "emit.qnl",
            "c988dd149dd86c320493c1a6591b542022b6aa8ac49534b227a2bf16fb457007",
        ),
    ];
    for (name, pin) in raw_pins {
        let bytes =
            std::fs::read(repo(&format!("src/qnlangc-stage1/{name}"))).expect("stage1 seed");
        assert_eq!(
            sha256_hex(&bytes),
            pin,
            "stage1 raw-byte pin changed: {name}"
        );
    }
    let lf_pins = [
        (
            "driver_test.qnl",
            "8183801810f8fd413ec446b1b19c108072412addd80dcb038159d2c75171f0d1",
        ),
        (
            "pipeline.qnl",
            "15df1108a153023e3b6f7d3c6efdca258c39bad02a0f8cecd859bcd49bb6e3b3",
        ),
        (
            "dynemit.qnl",
            "4b1ac7c9164c145871cef625d242a7ee2aa7180b69339d97201c97f6b30a735b",
        ),
    ];
    for (name, pin) in lf_pins {
        let bytes =
            std::fs::read(repo(&format!("src/qnlangc-stage1/{name}"))).expect("stage1 seed");
        assert_eq!(
            sha256_hex(&normalized(&bytes)),
            pin,
            "stage1 LF-normalized pin changed: {name}"
        );
    }
}
