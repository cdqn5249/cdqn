//! T195: Rung-0 structured control — lazy `Q(2:if)` BR/JMP branches
//! (distinct from eager `Q(2:split)`), `Q(match)` block arms, and
//! scalar `Q(match)` cases with `else`. Every executable case asserts
//! exact scalars (where applicable), lower `B_hat` == QnIR `B_hat`,
//! and Rust/Python key-line parity under both targets unless noted.
//! `Q(break)` is deferred to T198.

use qnlangc::{gates, lower, parser};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
fn repo(rel: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../..").join(rel)
}
fn ground(dcc: &str) -> String {
    format!(
        "Q(dcc) {};\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n",
        dcc
    )
}
const D_GROUND: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
const LOOP_GROUND: &str = "Q(dcc) dcc_loop_1;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
const ARR_SETUP: &str = "Q(arr_new)<u64, cap(4)> -> arr : Q(array)<u64, cap(4)>;\nQ(store)(arr, Q(10)) -> arr1 : Q(array)<u64, cap(4)>;\nQ(store)(arr1, Q(20)) -> arr2 : Q(array)<u64, cap(4)>;\n";
const EAT: &str = "Q(pattern) eat(a : Q(array)<u64,cap(4)>) -> u64 ![may_emit(receipt)] {\n  Q(drop)(a);\n  -> Q(1)\n}\n";
const UPD: &str = "Q(pattern) upd(a : Q(array)<u64,cap(4)>) -> Q(array)<u64,cap(4)> ![may_emit(receipt)] {\n  Q(arr_set)(a, Q(0), Q(7)) -> a2 : Q(array)<u64,cap(4)>;\n  -> a2\n}\n";

fn qnir_cmd() -> PathBuf {
    let rel = repo("src/qnir/target/release/qnir.exe");
    if rel.exists() {
        return rel;
    }
    repo("src/qnir/target/debug/qnir.exe")
}
fn python_cmd() -> Option<Command> {
    for exe in ["python", "python3"] {
        let mut c = Command::new(exe);
        c.arg("--version");
        if c.output().map(|o| o.status.success()).unwrap_or(false) {
            let mut c = Command::new(exe);
            c.arg(repo("src/qnir-py/qnir_ref.py"));
            return Some(c);
        }
    }
    None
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
fn lower_ok(src: &str, target: &str) -> lower::LowerResult {
    let p = parser::parse_source(src).expect("parse");
    let ds = gates::check_with_target(&p, src, target);
    assert!(
        ds.is_empty(),
        "gates: {:?}",
        ds.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>()
    );
    let r = lower::lower_with_target(&p, src, target);
    assert!(
        r.ok,
        "lower: {:?}",
        r.diagnostics.iter().map(|d| (&d.code, &d.actual)).collect::<Vec<_>>()
    );
    r
}
fn exec_ok(src: &str, target: &str, label: &str) -> String {
    let r = lower_ok(src, target);
    let dir = std::env::temp_dir().join(format!("qnlangc-t195-{}-{}", label, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let o = Command::new(qnir_cmd())
        .arg("--eval-cbor")
        .arg(&cbor)
        .arg("--budget")
        .arg("200000")
        .output()
        .expect("qnir");
    let rust = String::from_utf8_lossy(&o.stdout).to_string();
    assert!(rust.contains("outcome: SUCCESS"), "rust {label} {target}:\n{rust}");
    assert_eq!(r.b_hat, Some(parse_bhat(&rust)), "lower b_hat != qnir B_hat ({label} {target})");
    if let Some(mut cmd) = python_cmd() {
        let po = cmd
            .arg("--eval-cbor")
            .arg(&cbor)
            .arg("--budget")
            .arg("200000")
            .output()
            .expect("py");
        let py = String::from_utf8_lossy(&po.stdout).to_string();
        assert!(py.contains("outcome: SUCCESS"), "python {label} {target}:\n{py}");
        assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python parity ({label} {target})");
    }
    let _ = fs::remove_dir_all(&dir);
    rust
}
fn exec_scalar(src: &str, target: &str, label: &str) -> i128 {
    let rust = exec_ok(src, target, label);
    last_scalar(&rust).unwrap_or_else(|| panic!("no scalar {label}:\n{rust}"))
}
fn gate_codes(src: &str) -> Vec<String> {
    let p = parser::parse_source(src).expect("parse");
    gates::check_with_target(&p, src, "qir-enc-5").iter().map(|d| d.code.clone()).collect()
}
fn assert_cli_rejected(name: &str, src: &str) {
    let dir = std::env::temp_dir().join(format!("qn_t195_rej_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("p.qnl");
    fs::write(&file, src).unwrap();
    let out_cbor = dir.join("p.cbor");
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_qnlangc"));
    let o = Command::new(&exe)
        .arg("--emit-qir")
        .arg(&file)
        .arg("--target")
        .arg("qir-enc-5")
        .arg("-o")
        .arg(&out_cbor)
        .output()
        .expect("qnlangc --emit-qir");
    assert!(!o.status.success(), "{name}: --emit-qir must fail");
    assert!(!out_cbor.exists(), "{name}: rejected program must not materialize an envelope");
    let _ = fs::remove_dir_all(&dir);
}
fn assert_lower_rejected(name: &str, src: &str) {
    let p = parser::parse_source(src).expect("parse");
    let ds = gates::check_with_target(&p, src, "qir-enc-5");
    assert!(ds.is_empty(), "{name} gates must be clean: {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());
    let r = lower::lower_with_target(&p, src, "qir-enc-5");
    assert!(!r.ok, "{name}: lower must fail");
    assert!(
        r.diagnostics.iter().any(|d| d.code == "E_LOWERING_AMBIGUOUS"),
        "{name}: expected E_LOWERING_AMBIGUOUS, got {:?}",
        r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
}

#[test]
fn if_value_branches_both_targets() {
    for target in ["qir-enc-5", "qir-enc-4"] {
        let t_src = format!(
            "{}Q(1) -> c : u64;\nQ(2:if)(c) {{ T -> {{ -> Q(7) }}; F -> {{ -> Q(9) }}; }} -> out : u64;\nemit receipt;\n",
            ground("d")
        );
        assert_eq!(exec_scalar(&t_src, target, "if_true"), 7, "{target}");
        let f_src = format!(
            "{}Q(0) -> c : u64;\nQ(2:if)(c) {{ T -> {{ -> Q(7) }}; F -> {{ -> Q(9) }}; }} -> out : u64;\nemit receipt;\n",
            ground("d")
        );
        assert_eq!(exec_scalar(&f_src, target, "if_false"), 9, "{target}");
    }
}

#[test]
fn if_statement_only_tail_less_and_mixed_rejected() {
    let src = format!(
        "{}Q(1) -> c : u64;\nQ(2:if)(c) {{ T -> {{ Q(7) -> side_t : u64; }}; F -> {{ Q(9) -> side_f : u64; }}; }};\nemit receipt;\n",
        ground("d")
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        let rust = exec_ok(&src, target, "if_stmt");
        assert!(rust.contains("op=BR"), "statement If must lower to a BR branch ({target}):\n{rust}");
    }
    let mixed = format!(
        "{}Q(1) -> c : u64;\nQ(2:if)(c) {{ T -> {{ -> Q(7) }}; F -> {{ Q(9) -> side_f : u64; }}; }} -> out : u64;\nemit receipt;\n",
        ground("d")
    );
    assert_lower_rejected("if_mixed_tail", &mixed);
}

#[test]
fn if_lazy_untaken_arm_not_executed() {
    // The F arm's dynamic out-of-bounds ARR_GET would fatal
    // (EXPRESSION_TOO_COMPLEX) if executed; cond=1 takes only T.
    let src = format!(
        "{}Q(arr_new)<u64, cap(4)> -> a : Q(array)<u64, cap(4)>;\nQ(store)(a, Q(10)) -> a1 : Q(array)<u64, cap(4)>;\nQ(9) -> bad : u64;\nQ(1) -> c : u64;\nQ(2:if)(c) {{ T -> {{ -> Q(7) }}; F -> {{ -> Q(arr_get)(a1, bad) }}; }} -> out : u64;\nQ(drop)(a1);\nemit receipt;\n",
        ground("d")
    );
    assert_eq!(exec_scalar(&src, "qir-enc-5", "if_lazy"), 7);
}

#[test]
fn if_affine_both_consume_clean_single_rejected() {
    let clean = format!(
        "{}{}{}Q(1) -> c : u64;\nQ(2:if)(c) {{ T -> {{ -> eat(arr2) }}; F -> {{ -> eat(arr2) }}; }} -> out : u64;\nemit receipt;\n",
        D_GROUND, EAT, ARR_SETUP
    );
    assert_eq!(exec_scalar(&clean, "qir-enc-5", "if_both_consume"), 1);
    let rejected = format!(
        "{}{}{}Q(1) -> c : u64;\nQ(2:if)(c) {{ T -> {{ -> eat(arr2) }}; F -> {{ -> Q(2) }}; }} -> out : u64;\nemit receipt;\n",
        D_GROUND, EAT, ARR_SETUP
    );
    let codes = gate_codes(&rejected);
    assert!(codes.iter().any(|c| c == "E_AFFINE_MISSING_DROP"), "single-arm consume must reject: {codes:?}");
    assert_cli_rejected("if_one_consume", &rejected);
}

#[test]
fn if_container_result_join() {
    let src = format!(
        "{}{}Q(arr_new)<u64, cap(4)> -> a : Q(array)<u64, cap(4)>;\nQ(1) -> c : u64;\nQ(2:if)(c) {{ T -> {{ -> upd(a) }}; F -> {{ -> upd(a) }}; }} -> joined : Q(array)<u64, cap(4)>;\nQ(arr_get)(joined, Q(0)) -> x : u64;\nQ(drop)(joined);\nemit receipt;\n",
        ground("dcc_loop_1"), UPD
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        assert_eq!(exec_scalar(&src, target, "if_container"), 7, "{target}");
    }
}

#[test]
fn if_gate14_nested_loop_counted_and_loop_in_if_runs() {
    // 9^4 = 6561 > S_max=4096 only when the innermost loop (inside the
    // If arm) is counted: descent into If arms is falsifiable here.
    let src = format!(
        "{0}Q(loop) @[trip(2)] {{\n Q(loop) @[trip(2)] {{\n Q(loop) @[trip(2)] {{\n Q(2:if)(Q(1)) {{ T -> {{ Q(loop) @[trip(2)] {{ Q(1) -> v : u64; -> v }} -> w : u64; -> w }}; F -> {{ -> Q(0) }}; }} -> w1 : u64;\n -> w1 }} -> w2 : u64;\n -> w2 }} -> w3 : u64;\n -> w3 }} -> out : u64;\nemit receipt;\n",
        LOOP_GROUND
    );
    let codes = gate_codes(&src);
    assert!(codes.iter().any(|c| c == "E_SMAX_OR_BUDGET"), "nested loops through If must count: {codes:?}");
    assert_cli_rejected("if_gate14", &src);

    let runs = format!(
        "{}Q(1) -> c : u64;\nQ(2:if)(c) {{ T -> {{ Q(loop) @[trip(3)] {{ Q(1) -> v : u64; -> v }} -> w : u64; -> w }}; F -> {{ -> Q(0) }}; }} -> out : u64;\nout + Q(5) -> fin : u64;\nemit receipt;\n",
        ground("dcc_loop_1")
    );
    assert_eq!(exec_scalar(&runs, "qir-enc-5", "loop_in_if"), 6);
}

#[test]
fn match_block_arms_with_local_binds_and_drop() {
    let head = "Q(variant) Msg { Empty, One(x : T) }\n";
    let empty_src = format!(
        "{}{}Q(2:cons)(Q(0), Q(0)) -> v : Q(tuple)<u64,u64>;\nQ(match)(v) {{ Empty -> {{ Q(arr_new)<u64,cap(2)> -> ca : Q(array)<u64,cap(2)>; Q(arr_len)(ca) -> n : u64; Q(drop)(ca); -> n + Q(43) }}; One -> {{ v.1 -> p : u64; -> p }}; }} -> out : u64;\nemit receipt;\n",
        ground("d"), head
    );
    assert_eq!(exec_scalar(&empty_src, "qir-enc-5", "match_block_empty"), 43);
    let one_src = format!(
        "{}{}Q(2:cons)(Q(1), Q(7)) -> v : Q(tuple)<u64,u64>;\nQ(match)(v) {{ Empty -> {{ -> Q(3) }}; One -> {{ v.1 -> p : u64; p + Q(1) -> r : u64; -> r }}; }} -> out : u64;\nemit receipt;\n",
        ground("d"), head
    );
    assert_eq!(exec_scalar(&one_src, "qir-enc-5", "match_block_one"), 8);
}

#[test]
fn match_block_arm_halt_with() {
    // Entry-stream halting arm (`Q(halt_with)` is entry-only per §7.1):
    // the Miss arm block EMITs and HALTs, emits no join jump, and the
    // program terminates SUCCESS there. The Hit control flows the join.
    let head = "Q(variant) Step { Hit(o : T), Miss(o : T) }\nQ(pattern) auth(x : u64) -> u64 ![may_emit(receipt)] {\n  -> x\n}\n";
    let miss_src = format!(
        "{}{}Q(2:cons)(Q(1), Q(0)) -> v : Q(tuple)<u64,u64>;\nQ(match)(v) {{ Hit -> {{ -> Q(11) }}; Miss -> {{ Q(halt_with)(Q(9)); }}; }} -> out : u64;\nemit receipt;\n",
        ground("d"), head
    );
    let rust = exec_ok(&miss_src, "qir-enc-5", "match_halt_arm");
    assert!(rust.contains("outcome: SUCCESS"), "halt arm must terminate SUCCESS:\n{rust}");
    let hit_src = format!(
        "{}{}Q(2:cons)(Q(0), Q(0)) -> v : Q(tuple)<u64,u64>;\nQ(match)(v) {{ Hit -> {{ -> Q(11) }}; Miss -> {{ Q(halt_with)(Q(9)); }}; }} -> out : u64;\nemit receipt;\n",
        ground("d"), head
    );
    assert_eq!(exec_scalar(&hit_src, "qir-enc-5", "match_halt_control"), 11);
}

#[test]
fn match_scalar_else_and_negative_qm() {
    let hit = format!(
        "{}Q(7) -> x : u64;\nQ(match)(x) {{ Q(7) -> Q(70); else -> Q(80); }} -> out : u64;\nemit receipt;\n",
        ground("d")
    );
    assert_eq!(exec_scalar(&hit, "qir-enc-5", "scalar_hit"), 70);
    let miss = format!(
        "{}Q(8) -> x : u64;\nQ(match)(x) {{ Q(7) -> Q(70); else -> Q(80); }} -> out : u64;\nemit receipt;\n",
        ground("d")
    );
    assert_eq!(exec_scalar(&miss, "qir-enc-5", "scalar_else"), 80);
    let neg = format!(
        "{}Q(type) Small : Qm[-5..5];\n-Q(3) -> x : Small;\nQ(match)(x) {{ -Q(3) -> Q(30); else -> Q(40); }} -> out : u64;\nemit receipt;\n",
        ground("d")
    );
    assert_eq!(exec_scalar(&neg, "qir-enc-5", "scalar_qm_neg"), 30);
    let neg_miss = format!(
        "{}Q(type) Small : Qm[-5..5];\n-Q(2) -> x : Small;\nQ(match)(x) {{ -Q(3) -> Q(30); else -> Q(40); }} -> out : u64;\nemit receipt;\n",
        ground("d")
    );
    assert_eq!(exec_scalar(&neg_miss, "qir-enc-5", "scalar_qm_else"), 40);
}

#[test]
fn match_scalar_exhaustive_without_else() {
    let b1 = format!(
        "{}Q(1) -> b : bool;\nQ(match)(b) {{ Q(0) -> Q(10); Q(1) -> Q(20); }} -> out : u64;\nemit receipt;\n",
        ground("d")
    );
    assert_eq!(exec_scalar(&b1, "qir-enc-5", "bool_one"), 20);
    let b0 = format!(
        "{}Q(0) -> b : bool;\nQ(match)(b) {{ Q(0) -> Q(10); Q(1) -> Q(20); }} -> out : u64;\nemit receipt;\n",
        ground("d")
    );
    assert_eq!(exec_scalar(&b0, "qir-enc-5", "bool_zero"), 10);
    let qm = format!(
        "{}Q(2) -> x : Qm[0..2];\nQ(match)(x) {{ Q(0) -> Q(10); Q(1) -> Q(11); Q(2) -> Q(12); }} -> out : u64;\nemit receipt;\n",
        ground("d")
    );
    assert_eq!(exec_scalar(&qm, "qir-enc-5", "qm_exhaustive"), 12);
}

#[test]
fn match_scalar_rejections() {
    let nonexhaustive = format!(
        "{}Q(1) -> x : u64;\nQ(match)(x) {{ Q(1) -> Q(10); Q(2) -> Q(20); }} -> out : u64;\nemit receipt;\n",
        ground("d")
    );
    assert_lower_rejected("scalar_nonexhaustive", &nonexhaustive);
    let out_of_range = format!(
        "{}Q(7) -> x : u8;\nQ(match)(x) {{ Q(300) -> Q(10); else -> Q(20); }} -> out : u64;\nemit receipt;\n",
        ground("d")
    );
    assert_lower_rejected("scalar_out_of_range", &out_of_range);
    let duplicate = format!(
        "{}Q(7) -> x : u64;\nQ(match)(x) {{ Q(7) -> Q(10); Q(7) -> Q(20); else -> Q(30); }} -> out : u64;\nemit receipt;\n",
        ground("d")
    );
    assert_lower_rejected("scalar_duplicate", &duplicate);
    let mixed = format!(
        "{}Q(variant) Step {{ Hit(o : T), Miss(o : T) }}\nQ(7) -> x : u64;\nQ(match)(x) {{ Q(7) -> Q(10); Hit -> Q(20); else -> Q(30); }} -> out : u64;\nemit receipt;\n",
        ground("d")
    );
    assert_lower_rejected("scalar_mixed_heads", &mixed);
}

#[test]
fn if_under_quse_header_admitted() {
    // T198: modules.rs arena-shift and exposer walks now descend If, so
    // the T195 fail-closed Q(use)+If guard is lifted; end-to-end linked
    // execution is covered in t198_break_and_module_if.
    let zeros = "0".repeat(64);
    let src = format!(
        "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(use) lib : \"lib.qnl\" @ sha-256:{};\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\nQ(1) -> c : u64;\nQ(2:if)(c) {{ T -> {{ -> Q(1) }}; F -> {{ -> Q(2) }}; }} -> out : u64;\nemit receipt;\n",
        zeros
    );
    let codes = gate_codes(&src);
    assert!(codes.is_empty(), "Q(use)+If must be admitted at gates: {codes:?}");
}
