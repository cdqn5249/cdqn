//! T198: `Q(break)` bounded-loop early exit (BR-lowered loops only)
//! and lifted `Q(use)` guard: linked libraries containing `Q(2:if)`,
//! `Q(match)` block/scalar arms, and loop+break patterns execute
//! end-to-end. Every executable case asserts exact scalars where
//! applicable, lower `B_hat` == QnIR `B_hat`, and Rust/Python parity.

use qnlangc::{gates, lower, modules, parser};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
fn repo(rel: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../..").join(rel)
}
const D_GROUND: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
const LOOP_GROUND: &str = "Q(dcc) dcc_loop_1;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";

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
fn run_cbor(r: &lower::LowerResult, label: &str) -> String {
    let dir = std::env::temp_dir().join(format!("qnlangc-t198-{}-{}", label, std::process::id()));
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
    assert!(rust.contains("outcome: SUCCESS"), "rust {label}:\n{rust}");
    assert_eq!(r.b_hat, Some(parse_bhat(&rust)), "lower b_hat != qnir B_hat ({label})");
    if let Some(mut cmd) = python_cmd() {
        let po = cmd
            .arg("--eval-cbor")
            .arg(&cbor)
            .arg("--budget")
            .arg("200000")
            .output()
            .expect("py");
        let py = String::from_utf8_lossy(&po.stdout).to_string();
        assert!(py.contains("outcome: SUCCESS"), "python {label}:\n{py}");
        assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python parity ({label})");
        assert_eq!(last_scalar(&rust), last_scalar(&py), "scalar parity ({label})");
    }
    let _ = fs::remove_dir_all(&dir);
    rust
}
fn exec_ok(src: &str, target: &str, label: &str) -> String {
    let r = lower_ok(src, target);
    run_cbor(&r, label)
}
fn exec_scalar(src: &str, target: &str, label: &str) -> i128 {
    let rust = exec_ok(src, target, label);
    last_scalar(&rust).unwrap_or_else(|| panic!("no scalar {label}:\n{rust}"))
}
fn gate_codes(src: &str) -> Vec<String> {
    let p = parser::parse_source(src).expect("parse");
    gates::check_with_target(&p, src, "qir-enc-5").iter().map(|d| d.code.clone()).collect()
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
fn sha256_hex(data: &[u8]) -> String {
    qnlangc::sha256::hex(&qnlangc::sha256::sha256(data))
}

#[test]
fn break_value_via_if_arm() {
    let src = format!(
        "{}Q(0) -> acc : u64;\nQ(loop) @[trip(3)] {{\n  acc + Q(1) -> acc : u64;\n  Q(2:if)(acc) {{ T -> {{ Q(break)(acc); }}; F -> {{ -> Q(0) }}; }};\n  -> acc\n}} -> out : u64;\nout + Q(100) -> fin : u64;\nemit receipt;\n",
        LOOP_GROUND
    );
    assert_eq!(exec_scalar(&src, "qir-enc-5", "break_if_val"), 101);
    // Control without the break: acc reaches 3.
    let ctrl = format!(
        "{}Q(0) -> acc : u64;\nQ(loop) @[trip(3)] {{\n  acc + Q(1) -> acc : u64;\n  -> acc\n}} -> out : u64;\nout + Q(100) -> fin : u64;\nemit receipt;\n",
        LOOP_GROUND
    );
    assert_eq!(exec_scalar(&ctrl, "qir-enc-5", "break_if_ctrl"), 103);
}

#[test]
fn break_bare_tail_less_loop() {
    let src = format!(
        "{}Q(0) -> acc : u64;\nQ(loop) @[trip(3)] {{\n  acc + Q(1) -> acc : u64;\n  Q(2:if)(acc) {{ T -> {{ Q(break); }}; F -> {{ Q(0) -> z : u64; }}; }};\n}};\nacc + Q(100) -> fin : u64;\nemit receipt;\n",
        LOOP_GROUND
    );
    assert_eq!(exec_scalar(&src, "qir-enc-5", "break_bare"), 101);
}

#[test]
fn break_direct_unconditional_suppresses_latch() {
    let src = format!(
        "{}Q(loop) @[trip(3)] {{\n  Q(break)(Q(42));\n  -> Q(7)\n}} -> out : u64;\nout + Q(100) -> fin : u64;\nemit receipt;\n",
        LOOP_GROUND
    );
    assert_eq!(exec_scalar(&src, "qir-enc-5", "break_direct"), 142);
    let ctrl = format!(
        "{}Q(loop) @[trip(3)] {{\n  -> Q(7)\n}} -> out : u64;\nout + Q(100) -> fin : u64;\nemit receipt;\n",
        LOOP_GROUND
    );
    assert_eq!(exec_scalar(&ctrl, "qir-enc-5", "break_direct_ctrl"), 107);
}

#[test]
fn break_nested_loop_targets_inner_only() {
    let src = format!(
        "{}Q(loop) @[trip(2)] {{\n  Q(loop) @[trip(2)] {{\n    Q(2:if)(Q(1)) {{ T -> {{ Q(break)(Q(5)); }}; F -> {{ -> Q(0) }}; }};\n    -> Q(9)\n  }} -> w : u64;\n  -> w + Q(1)\n}} -> out : u64;\nout + Q(100) -> fin : u64;\nemit receipt;\n",
        LOOP_GROUND
    );
    assert_eq!(exec_scalar(&src, "qir-enc-5", "break_nested"), 106);
}

#[test]
fn break_container_borrow_and_drop_in_callee() {
    // Container declared outside the loop (R2-admitted), borrowed by
    // ARR_GET inside the body, dropped after the loop; the break value
    // is the borrowed element itself (10).
    let src = format!(
        "{}Q(pattern) worker(k : u64) -> u64 ![may_emit(receipt)] {{\n  Q(arr_new)<u64, cap(4)> -> acc : Q(array)<u64, cap(4)>;\n  Q(store)(acc, k) -> acc1 : Q(array)<u64, cap(4)>;\n  Q(loop) @[trip(3)] {{\n    Q(arr_get)(acc1, Q(0)) -> v : u64;\n    Q(2:if)(v) {{ T -> {{ Q(break)(v); }}; F -> {{ -> Q(0) }}; }};\n    -> v\n  }} -> out : u64;\n  Q(drop)(acc1);\n  out + Q(100) -> fin : u64;\n  -> fin\n}}\nworker(Q(10)) -> r : u64;\nemit receipt;\n",
        LOOP_GROUND
    );
    assert_eq!(exec_scalar(&src, "qir-enc-5", "break_container"), 110);
}

#[test]
fn break_after_load_dp_parity() {
    let src = format!(
        "{}Q(tbl_new)<u64, u64, cap(4)> -> tbl : Q(table)<u64, u64, cap(4)>;\nQ(store)(tbl, (Q(1), Q(7))) -> tbl1 : Q(table)<u64, u64, cap(4)>;\nQ(loop) @[trip(3)] {{\n  Q(load)(tbl1, Q(1)) @[trip(1)] -> hit or_else {{ -> Q(99) }};\n  Q(2:if)(hit) {{ T -> {{ Q(break)(Q(33)); }}; F -> {{ -> Q(0) }}; }};\n  -> Q(9)\n}} -> out : u64;\nout + Q(100) -> fin : u64;\nQ(drop)(tbl1);\nemit receipt;\n",
        LOOP_GROUND
    );
    assert_eq!(exec_scalar(&src, "qir-enc-5", "break_after_load"), 133);
}

#[test]
fn break_rejections_gates() {
    let outside = format!("{}Q(break);\nemit receipt;\n", LOOP_GROUND);
    assert!(gate_codes(&outside).iter().any(|c| c == "E_LOWERING_AMBIGUOUS"), "outside loop: {:?}", gate_codes(&outside));

    let in_fold = format!(
        "{}Q(arr_new)<u64, cap(4)> -> arr : Q(array)<u64, cap(4)>;\nQ(store)(arr, Q(10)) -> a1 : Q(array)<u64, cap(4)>;\nQ(fold) a1 over [Q(0)..<Q(2)] init(Q(0)) as (acc, i) {{\n  Q(break);\n  -> acc\n}} -> out : u64;\nQ(drop)(a1);\nemit receipt;\n",
        LOOP_GROUND
    );
    assert!(gate_codes(&in_fold).iter().any(|c| c == "E_LOWERING_AMBIGUOUS"), "in fold: {:?}", gate_codes(&in_fold));

    let in_split = format!(
        "{}Q(2:split)(Q(1)) {{ T -> {{ Q(break)(Q(1)); -> Q(1) }}; F -> {{ -> Q(2) }}; }} -> out : u64;\nemit receipt;\n",
        D_GROUND
    );
    assert!(gate_codes(&in_split).iter().any(|c| c == "E_LOWERING_AMBIGUOUS"), "in split: {:?}", gate_codes(&in_split));

    let trip1 = format!(
        "{}Q(loop) @[trip(3)] {{\n  Q(2:if)(Q(1)) {{ T -> {{ Q(break)(Q(1)); }}; F -> {{ -> Q(0) }}; }};\n  -> Q(7)\n}} -> out : u64;\nemit receipt;\n",
        D_GROUND
    );
    assert!(gate_codes(&trip1).iter().any(|c| c == "E_LOWERING_AMBIGUOUS"), "trip-1 profile: {:?}", gate_codes(&trip1));
}

#[test]
fn break_rejections_lowering() {
    let bare_in_tail = format!(
        "{}Q(loop) @[trip(3)] {{\n  Q(2:if)(Q(1)) {{ T -> {{ Q(break); }}; F -> {{ -> Q(0) }}; }};\n  -> Q(7)\n}} -> out : u64;\nemit receipt;\n",
        LOOP_GROUND
    );
    assert_lower_rejected("bare_in_tail_loop", &bare_in_tail);
    let valued_in_tail_less = format!(
        "{}Q(loop) @[trip(3)] {{\n  Q(2:if)(Q(1)) {{ T -> {{ Q(break)(Q(1)); }}; F -> {{ Q(0) -> z : u64; }}; }};\n}};\nemit receipt;\n",
        LOOP_GROUND
    );
    assert_lower_rejected("valued_in_tail_less", &valued_in_tail_less);
}

#[test]
fn break_body_local_container_per_exit_admitted() {
    // T211: supersedes the T198 v1 blanket ban — the container is dropped
    // before the branch on every path (break path included), so per-exit
    // reconciliation admits it and it executes cleanly.
    let src = format!(
        "{}Q(loop) @[trip(3)] {{\n  Q(arr_new)<u64, cap(4)> -> la : Q(array)<u64, cap(4)>;\n  Q(arr_set)(la, Q(0), Q(7)) -> la2 : Q(array)<u64, cap(4)>;\n  Q(drop)(la2);\n  Q(2:if)(Q(1)) {{ T -> {{ Q(break)(Q(1)); }}; F -> {{ -> Q(0) }}; }};\n  -> Q(1)\n}} -> out : u64;\nemit receipt;\n",
        LOOP_GROUND
    );
    let codes = gate_codes(&src);
    assert!(codes.is_empty(), "per-exit-consumed body-local container must admit: {codes:?}");
    let trace = exec_ok(&src, "qir-enc-5", "body_local_per_exit");
    assert!(trace.contains("outcome: SUCCESS"), "{trace}");
}

#[test]
fn linked_module_if_match_and_break_execute() {
    let dir = std::env::temp_dir().join(format!("qn_t198_linked_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let lib_src = "Q(dcc) dcc_loop_1;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) LT : u64;\nQ(anchor) lz : Q(0) : LT;\nQ(variant) St { Hit(o : LT), Miss(o : LT) }\nQ(pattern) pick(c : u64) -> u64 ![may_emit(receipt)] {\n  Q(2:if)(c) { T -> { -> Q(7) }; F -> { -> Q(9) }; } -> o : u64;\n  -> o\n}\nQ(pattern) msel(tag : u64, p : u64) -> u64 ![may_emit(receipt)] {\n  Q(2:cons)(tag, p) -> v : Q(tuple)<u64,u64>;\n  Q(match)(v) { Hit -> { v.1 -> x : u64; -> x }; Miss -> { -> Q(3) }; } -> a : u64;\n  -> a\n}\nQ(pattern) scal(x : u64) -> u64 ![may_emit(receipt)] {\n  Q(match)(x) { Q(7) -> Q(70); else -> Q(80); } -> a : u64;\n  -> a\n}\nQ(pattern) brk(k : u64) -> u64 ![may_emit(receipt)] {\n  Q(loop) @[trip(3)] {\n    Q(2:if)(Q(1)) { T -> { Q(break)(k); }; F -> { -> Q(0) }; };\n    -> Q(9)\n  } -> w : u64;\n  -> w\n}\n";
    fs::write(dir.join("lib.qnl"), lib_src).unwrap();
    let pin = sha256_hex(&fs::read(dir.join("lib.qnl")).unwrap());
    let main_src = format!(
        "Q(dcc) dcc_loop_1;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(use) lib : \"lib.qnl\" @ sha-256:{};\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\nlib::pick(Q(0)) -> a : u64;\nlib::msel(Q(0), Q(7)) -> b : u64;\nlib::scal(Q(8)) -> c : u64;\nlib::brk(Q(10)) -> d : u64;\na + b -> s1 : u64;\ns1 + c -> s2 : u64;\ns2 + d -> fin : u64;\nemit receipt;\n",
        pin
    );
    let main_path = dir.join("main.qnl");
    fs::write(&main_path, &main_src).unwrap();
    let prog = modules::load_program(&main_path).unwrap();
    let ds = gates::check_with_target(&prog, &main_src, "qir-enc-5");
    assert!(ds.is_empty(), "linked gates: {:?}", ds.iter().map(|d| (&d.code, &d.actual)).collect::<Vec<_>>());
    let r = lower::lower_with_target(&prog, &main_src, "qir-enc-5");
    assert!(r.ok, "linked lower: {:?}", r.diagnostics.iter().map(|d| (&d.code, &d.actual)).collect::<Vec<_>>());
    let rust = run_cbor(&r, "linked_all");
    assert_eq!(last_scalar(&rust), Some(106), "linked scalar sum 9+7+80+10:\n{rust}");
    let _ = fs::remove_dir_all(&dir);
}
