//! T94: closed DCC profile registry, monotonic attenuation and the
//! `enc_max`/`may_emit`/`s_max`/`c_max`/`f_max` gates, plus `V.prof` emission.
//! Candidate spec consumption only (`docs/dcc_profile.md`); no `src/qnir*`
//! change. Existing `Q(dcc)` identifiers keep their byte-stable behavior.

use std::process::Command;
use qnlangc::{dcc, gates, lower, modules, parser, sha256};
use std::path::PathBuf;

mod common;
#[allow(unused_imports)]
use common::*;



fn ground(dcc: &str) -> String {
    format!(
        "Q(dcc) {};\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n",
        dcc
    )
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

fn parse_p1(out: &str) -> String {
    for l in out.lines() {
        if let Some(rest) = l.trim().strip_prefix("final P1 = ") {
            return rest.trim().to_string();
        }
    }
    panic!("no final P1 in {out}");
}

fn run_qnir(cbor: &PathBuf) -> String {
    let o = Command::new(qnir_cmd())
        .arg("--eval-cbor")
        .arg(cbor)
        .arg("--budget")
        .arg("200000")
        .output()
        .expect("qnir");
    String::from_utf8_lossy(&o.stdout).to_string()
}

fn run_py(cbor: &PathBuf) -> String {
    let script = repo("src/qnir-py/qnir_ref.py");
    let mut cmd = python_cmd().expect("python required for strict parity");
    let o = cmd
        .arg(&script)
        .arg("--eval-cbor")
        .arg(cbor)
        .arg("--budget")
        .arg("200000")
        .output()
        .expect("py");
    String::from_utf8_lossy(&o.stdout).to_string()
}

fn lower_ok(src: &str, target: &str) -> lower::LowerResult {
    let p = parser::parse_source(src).expect("parse");
    let ds = gates::check(&p, src);
    assert!(ds.is_empty(), "gates: {:?}", ds.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>());
    let r = lower::lower_with_target(&p, src, target);
    assert!(r.ok, "lower: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    r
}

/// Execute a lowered program in both artifacts and assert full parity.
fn assert_exec_parity(src: &str, target: &str, label: &str) -> String {
    let r = lower_ok(src, target);
    let dir = std::env::temp_dir().join(format!("qnlangc-t94-{}-{}", label, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    std::fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let rust = run_qnir(&cbor);
    assert!(rust.contains("outcome: SUCCESS"), "rust {label} {target}:\n{rust}");
    let qnir_bhat = parse_bhat(&rust);
    assert_eq!(r.b_hat, Some(qnir_bhat), "qnlangc b_hat != qnir B_hat ({label} {target})");
    let py = run_py(&cbor);
    assert!(py.contains("outcome: SUCCESS"), "python {label} {target}:\n{py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python parity ({label} {target})");
    let p1 = parse_p1(&rust);
    assert_eq!(p1, parse_p1(&py), "P1 parity ({label} {target})");
    let _ = std::fs::remove_dir_all(&dir);
    p1
}

fn has_code(src: &str, code: &str) -> bool {
    let p = parser::parse_source(src).expect("parse");
    gates::check(&p, src).iter().any(|d| d.code == code)
}

#[test]
fn unregistered_dcc_is_rejected() {
    let src = format!("{}Q(1) -> a : T;\n", ground("bogus"));
    assert!(has_code(&src, "E_GROUNDING_VIOLATION"), "unregistered Q(dcc) must reject at Gate 10");
}

#[test]
fn pure_profile_compiles_without_emit_and_runs() {
    let src = format!("{}Q(1) -> a : T;\na + Q(1) -> c : T;\n", ground("dcc_pure_1"));
    let r = lower_ok(&src, "qir-enc-4");
    let text = String::from_utf8_lossy(r.cbor.as_ref().unwrap());
    assert!(text.contains("qir-prof-pure-1"), "key 3 must be qir-prof-pure-1");
    let p1 = assert_exec_parity(&src, "qir-enc-4", "pure_no_emit");
    assert!(!p1.is_empty());
}

#[test]
fn pure_profile_rejects_emission() {
    let with_emit = format!("{}Q(1) -> a : T;\nemit receipt;\n", ground("dcc_pure_1"));
    assert!(has_code(&with_emit, "E_UNDECLARED_TERMINAL_STATUS"), "emit under pure must reject");
    let with_halt = format!("{}Q(1) -> a : T;\nQ(halt_with)(receipt);\n", ground("dcc_pure_1"));
    assert!(has_code(&with_halt, "E_UNDECLARED_TERMINAL_STATUS"), "halt_with under pure must reject");
    let with_tag = format!(
        "{}Q(pattern) f(x : u64) -> u64 ![may_emit(receipt)] {{ -> x }}\n",
        ground("dcc_pure_1")
    );
    assert!(has_code(&with_tag, "E_UNDECLARED_TERMINAL_STATUS"), "may_emit tag under pure must reject");
}

#[test]
fn strict_profile_limits() {
    let src = format!("{}Q(1) -> a : T;\na + Q(1) -> c : T;\nemit receipt;\n", ground("dcc_strict_1"));
    let r = lower_ok(&src, "qir-enc-4");
    let text = String::from_utf8_lossy(r.cbor.as_ref().unwrap());
    assert!(text.contains("qir-prof-strict-1"), "key 3 must be qir-prof-strict-1");
    assert_exec_parity(&src, "qir-enc-4", "strict_ok");

    // enc_max = qir-enc-4: the bootstrap target is refused.
    let p = parser::parse_source(&src).unwrap();
    assert!(gates::check(&p, &src).is_empty());
    let bad = lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(!bad.ok);
    assert!(bad.diagnostics.iter().any(|d| d.code == "E_TARGET_MISMATCH"), "strict must reject qir-enc-5");

    // c_max = 4: a depth-5 call chain is refused.
    let chain = format!(
        "{}Q(pattern) p4() -> T ![Qlog] {{ Q(4) -> x : T; -> x }}\nQ(pattern) p3() -> T ![Qlog] {{ p4() -> x : T; -> x }}\nQ(pattern) p2() -> T ![Qlog] {{ p3() -> x : T; -> x }}\nQ(pattern) p1() -> T ![Qlog] {{ p2() -> x : T; -> x }}\nQ(pattern) p0() -> T ![Qlog] {{ p1() -> x : T; -> x }}\np0() -> r : T;\nemit receipt;\n",
        ground("dcc_strict_1")
    );
    assert!(has_code(&chain, "E_SMAX_OR_BUDGET"), "depth-5 chain must exceed c_max=4");

    // s_max = 1024: twelve independent trip(1) loops (2^12 = 4096 states).
    let mut loops = ground("dcc_strict_1");
    for i in 0..12 {
        loops.push_str(&format!("Q(loop) @[trip(1)] {{ Q(1) -> x{} : u64; -> x{} }} -> y{} : u64;\n", i, i, i));
    }
    loops.push_str("emit receipt;\n");
    assert!(has_code(&loops, "E_SMAX_OR_BUDGET"), "2^12 states must exceed s_max=1024");
}

#[test]
fn use_attenuation_meet() {
    let dir = std::env::temp_dir().join(format!("qnlangc-t94-use-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // Minimal library headers: only the four grounding headers, so the
    // merged namespace cannot collide with the root's Q(type)/Q(anchor)/Q(metric).
    let lib_src = "Q(dcc) dcc_strict_1;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(pattern) leaf(x : u64) -> u64 ![Qlog] { x + Q(1) -> y : u64; -> y }\n".to_string();
    let lib_path = dir.join("strict_lib.qnl");
    std::fs::write(&lib_path, &lib_src).unwrap();
    let pin = sha256::hex(&sha256::sha256(lib_src.as_bytes()));
    let head = format!(
        "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(use) lib : \"strict_lib.qnl\" @ sha-256:{};\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n",
        pin
    );
    let root_path = dir.join("root.qnl");

    // A: the strict import attenuates enc_max to qir-enc-4 -> qir-enc-5 refused.
    let simple = format!("{}lib::leaf(Q(1)) -> r : u64;\nemit receipt;\n", head);
    std::fs::write(&root_path, &simple).unwrap();
    let p = modules::load_program(&root_path).expect("modules load");
    let ds = gates::check(&p, &simple);
    assert!(ds.is_empty(), "attenuated simple program must pass gates: {:?}", ds.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>());
    let bad = lower::lower_with_target(&p, &simple, "qir-enc-5");
    assert!(!bad.ok);
    assert!(bad.diagnostics.iter().any(|d| d.code == "E_TARGET_MISMATCH"), "attenuated enc_max must reject qir-enc-5");

    // B: depth 5 through the strict import is refused (c_max = 4).
    let deep = format!(
        "{}Q(pattern) q3() -> u64 ![Qlog] {{ lib::leaf(Q(1)) -> x : u64; -> x }}\nQ(pattern) q2() -> u64 ![Qlog] {{ q3() -> x : u64; -> x }}\nQ(pattern) q1() -> u64 ![Qlog] {{ q2() -> x : u64; -> x }}\nQ(pattern) q0() -> u64 ![Qlog] {{ q1() -> x : u64; -> x }}\nq0() -> r : u64;\nemit receipt;\n",
        head
    );
    std::fs::write(&root_path, &deep).unwrap();
    let p = modules::load_program(&root_path).expect("modules load");
    let ds = gates::check(&p, &deep);
    assert!(ds.iter().any(|d| d.code == "E_SMAX_OR_BUDGET"), "depth-5 through strict import must reject: {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());

    // C: valid qir-enc-4 within the attenuated bounds succeeds with parity.
    std::fs::write(&root_path, &simple).unwrap();
    let p = modules::load_program(&root_path).expect("modules load");
    let r = lower::lower_with_target(&p, &simple, "qir-enc-4");
    assert!(r.ok, "valid attenuated program must lower: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    let text = String::from_utf8_lossy(r.cbor.as_ref().unwrap());
    assert!(text.contains("qir-prof-strict-1"), "attenuated key 3 must be qir-prof-strict-1");
    let dir2 = dir.join("exec");
    std::fs::create_dir_all(&dir2).unwrap();
    let cbor = dir2.join("p.cbor");
    std::fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let rust = run_qnir(&cbor);
    assert!(rust.contains("outcome: SUCCESS"), "attenuated rust:\n{rust}");
    assert_eq!(r.b_hat, Some(parse_bhat(&rust)));
    let py = run_py(&cbor);
    assert!(py.contains("outcome: SUCCESS"), "attenuated python:\n{py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "attenuated Rust/Python parity");
    assert_eq!(parse_p1(&rust), parse_p1(&py));
    let _ = std::fs::remove_dir_all(&dir);
}

fn write_root(dir: &std::path::Path, lib_src: &str, root_headers: &str, root_body: &str) -> (PathBuf, String) {
    std::fs::write(dir.join("lib.qnl"), lib_src).unwrap();
    let pin = sha256::hex(&sha256::sha256(lib_src.as_bytes()));
    let src = format!(
        "{}Q(use) lib : \"lib.qnl\" @ sha-256:{};\n{}",
        root_headers, pin, root_body
    );
    let root = dir.join("root.qnl");
    std::fs::write(&root, &src).unwrap();
    (root, src)
}

fn mini_headers(dcc: &str) -> String {
    format!("Q(dcc) {};\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\n", dcc)
}

// T96: standalone `dcc_pure_strict_1` is a closed lattice member: key 3
// `qir-prof-pure-strict-1`, parity success, and the pure+strict rejections.
#[test]
fn pure_strict_standalone_lattice() {
    let ok_src = format!("{}Q(1) -> a : T;\na + Q(1) -> c : T;\n", ground("dcc_pure_strict_1"));
    let r = lower_ok(&ok_src, "qir-enc-4");
    let text = String::from_utf8_lossy(r.cbor.as_ref().unwrap());
    assert!(text.contains("qir-prof-pure-strict-1"), "key 3 must be qir-prof-pure-strict-1");
    assert_exec_parity(&ok_src, "qir-enc-4", "pure_strict_ok");

    let p = parser::parse_source(&ok_src).unwrap();
    assert!(gates::check(&p, &ok_src).is_empty());
    let bad = lower::lower_with_target(&p, &ok_src, "qir-enc-5");
    assert!(!bad.ok);
    assert!(bad.diagnostics.iter().any(|d| d.code == "E_TARGET_MISMATCH"), "pure-strict must reject qir-enc-5");

    for (label, tail) in [
        ("emit", "emit receipt;\n"),
        ("halt", "Q(halt_with)(receipt);\n"),
    ] {
        let src = format!("{}Q(1) -> a : T;\n{}", ground("dcc_pure_strict_1"), tail);
        assert!(has_code(&src, "E_UNDECLARED_TERMINAL_STATUS"), "{} must reject under pure-strict", label);
    }
    let tag_src = format!(
        "{}Q(pattern) f(x : u64) -> u64 ![may_emit(receipt)] {{ -> x }}\n",
        ground("dcc_pure_strict_1")
    );
    assert!(has_code(&tag_src, "E_UNDECLARED_TERMINAL_STATUS"), "may_emit tag must reject under pure-strict");

    let chain = format!(
        "{}Q(pattern) p4() -> T ![Qlog] {{ Q(4) -> x : T; -> x }}\nQ(pattern) p3() -> T ![Qlog] {{ p4() -> x : T; -> x }}\nQ(pattern) p2() -> T ![Qlog] {{ p3() -> x : T; -> x }}\nQ(pattern) p1() -> T ![Qlog] {{ p2() -> x : T; -> x }}\nQ(pattern) p0() -> T ![Qlog] {{ p1() -> x : T; -> x }}\np0() -> r : T;\n",
        ground("dcc_pure_strict_1")
    );
    assert!(has_code(&chain, "E_SMAX_OR_BUDGET"), "depth-5 must exceed c_max=4");

    let mut loops = ground("dcc_pure_strict_1");
    for i in 0..12 {
        loops.push_str(&format!("Q(loop) @[trip(1)] {{ Q(1) -> x{} : u64; -> x{} }} -> y{} : u64;\n", i, i, i));
    }
    assert!(has_code(&loops, "E_SMAX_OR_BUDGET"), "2^12 states must exceed s_max=1024");
}

// T96: mixed meets stay in the closed lattice and never escalate to `d`.
#[test]
fn mixed_meet_fails_closed() {
    let dir = std::env::temp_dir().join(format!("qnlangc-t96-mixed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    // A: root pure-1 imports strict-1 -> pure-strict-1.
    let lib_strict = "Q(dcc) dcc_strict_1;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(pattern) leaf(x : u64) -> u64 ![Qlog] { x + Q(1) -> y : u64; -> y }\n";
    let (root, src) = write_root(&dir, lib_strict, &mini_headers("dcc_pure_1"), "lib::leaf(Q(1)) -> r : u64;\n");
    let p = modules::load_program(&root).expect("modules load");
    assert!(gates::check(&p, &src).is_empty(), "mixed pure-strict gates: {:?}", gates::check(&p, &src).iter().map(|d| &d.code).collect::<Vec<_>>());
    let r = lower::lower_with_target(&p, &src, "qir-enc-4");
    assert!(r.ok, "mixed pure-strict lower: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    let text = String::from_utf8_lossy(r.cbor.as_ref().unwrap());
    assert!(text.contains("qir-prof-pure-strict-1"), "mixed meet must be qir-prof-pure-strict-1 (NOT d)");
    let d2 = dir.join("exec");
    std::fs::create_dir_all(&d2).unwrap();
    let cbor = d2.join("p.cbor");
    std::fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let rust = run_qnir(&cbor);
    assert!(rust.contains("outcome: SUCCESS"), "mixed rust:\n{rust}");
    assert_eq!(r.b_hat, Some(parse_bhat(&rust)));
    let py = run_py(&cbor);
    assert!(py.contains("outcome: SUCCESS"), "mixed python:\n{py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "mixed Rust/Python parity");
    assert_eq!(parse_p1(&rust), parse_p1(&py));

    // A: root pure-strict rejects emit, enc-5, depth-5 and the 2^12 product.
    let (root, src) = write_root(&dir, lib_strict, &mini_headers("dcc_pure_1"), "lib::leaf(Q(1)) -> r : u64;\nemit receipt;\n");
    let p = modules::load_program(&root).expect("modules load");
    assert!(gates::check(&p, &src).iter().any(|d| d.code == "E_UNDECLARED_TERMINAL_STATUS"), "mixed pure-strict must reject emit");
    let (root, src) = write_root(&dir, lib_strict, &mini_headers("dcc_pure_1"), "lib::leaf(Q(1)) -> r : u64;\n");
    let p = modules::load_program(&root).expect("modules load");
    let bad = lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(!bad.ok && bad.diagnostics.iter().any(|d| d.code == "E_TARGET_MISMATCH"), "mixed pure-strict must reject qir-enc-5");
    let deep = "Q(pattern) q3() -> u64 ![Qlog] { lib::leaf(Q(1)) -> x : u64; -> x }\nQ(pattern) q2() -> u64 ![Qlog] { q3() -> x : u64; -> x }\nQ(pattern) q1() -> u64 ![Qlog] { q2() -> x : u64; -> x }\nQ(pattern) q0() -> u64 ![Qlog] { q1() -> x : u64; -> x }\nq0() -> r : u64;\n";
    let (root, src) = write_root(&dir, lib_strict, &mini_headers("dcc_pure_1"), deep);
    let p = modules::load_program(&root).expect("modules load");
    assert!(gates::check(&p, &src).iter().any(|d| d.code == "E_SMAX_OR_BUDGET"), "mixed pure-strict must reject depth-5");
    let mut loops = String::new();
    for i in 0..12 {
        loops.push_str(&format!("Q(loop) @[trip(1)] {{ Q(1) -> x{} : u64; -> x{} }} -> y{} : u64;\n", i, i, i));
    }
    let (root, src) = write_root(&dir, lib_strict, &mini_headers("dcc_pure_1"), &loops);
    let p = modules::load_program(&root).expect("modules load");
    assert!(gates::check(&p, &src).iter().any(|d| d.code == "E_SMAX_OR_BUDGET"), "mixed pure-strict must reject 2^12 states");

    // B: root strict-1 imports pure-1 -> strict-1; the root keeps may_emit.
    let lib_pure = "Q(dcc) dcc_pure_1;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(pattern) leaf(x : u64) -> u64 ![Qlog] { x + Q(1) -> y : u64; -> y }\n";
    let (root, src) = write_root(&dir, lib_pure, &mini_headers("dcc_strict_1"), "lib::leaf(Q(1)) -> r : u64;\nemit receipt;\n");
    let p = modules::load_program(&root).expect("modules load");
    assert!(gates::check(&p, &src).is_empty(), "mixed strict gates: {:?}", gates::check(&p, &src).iter().map(|d| &d.code).collect::<Vec<_>>());
    let r = lower::lower_with_target(&p, &src, "qir-enc-4");
    assert!(r.ok, "mixed strict lower: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    let text = String::from_utf8_lossy(r.cbor.as_ref().unwrap());
    assert!(text.contains("qir-prof-strict-1"), "mixed meet must be qir-prof-strict-1");
    let cbor = d2.join("p2.cbor");
    std::fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let rust = run_qnir(&cbor);
    assert!(rust.contains("outcome: SUCCESS"), "mixed strict rust:\n{rust}");
    let py = run_py(&cbor);
    assert!(py.contains("outcome: SUCCESS"), "mixed strict python:\n{py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "mixed strict Rust/Python parity");

    // B: a pure library declaring may_emit is rejected by its own gates.
    let lib_bad = "Q(dcc) dcc_pure_1;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(pattern) leaf(x : u64) -> u64 ![may_emit(receipt)] { -> x }\n";
    let (root, _src) = write_root(&dir, lib_bad, &mini_headers("dcc_strict_1"), "lib::leaf(Q(1)) -> r : u64;\n");
    match modules::load_program(&root) {
        Ok(_) => panic!("pure library may_emit must be rejected"),
        Err(e) => assert_eq!(e.code, "E_UNDECLARED_TERMINAL_STATUS", "unexpected diag: {:?}", e.code),
    }

    let _ = std::fs::remove_dir_all(&dir);
}

/// T98: write a strict library plus a root importing it, then run the real
/// module loader (attenuation included). The library declares only the four
/// grounding headers to avoid merged-namespace collisions with the root.
fn use_case(
    dir: &std::path::Path,
    root_dcc: &str,
    lib_dcc: &str,
    lib_pattern: &str,
    root_tail: &str,
) -> Result<qnlangc::ast::Program, qnlangc::diag::Diag> {
    std::fs::create_dir_all(dir).unwrap();
    let lib_src = format!(
        "Q(dcc) {};\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\n{}\n",
        lib_dcc, lib_pattern
    );
    std::fs::write(dir.join("lib.qnl"), &lib_src).unwrap();
    let pin = sha256::hex(&sha256::sha256(lib_src.as_bytes()));
    let src = format!(
        "Q(dcc) {};\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(use) lib : \"lib.qnl\" @ sha-256:{};\n{}",
        root_dcc, pin, root_tail
    );
    let root = dir.join("root.qnl");
    std::fs::write(&root, &src).unwrap();
    modules::load_program(&root)
}

const LEAF: &str = "Q(pattern) leaf(x : u64) -> u64 ![Qlog] { x + Q(1) -> y : u64; -> y }";

// T98: unknown Q(dcc) identifiers fail closed at Gate 10, and an unclosed meet
// (baseline root ⊓ pure library) is a typed grounding violation, never a `d`
// fallback envelope.
#[test]
fn unclosed_meet_and_unknown_dcc_fail_closed() {
    let base = std::env::temp_dir().join(format!("qnlangc-t98-failclosed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let exe = PathBuf::from(env!("CARGO_BIN_EXE_qnlangc"));
    for id in ["bogus", "DCC_PURE_1", "dcc_pure_strict_2", "dcc5"] {
        let src = format!("{}Q(1) -> a : T;\nemit receipt;\n", ground(id));
        let p = parser::parse_source(&src).unwrap();
        assert!(qnlangc::dcc::for_ident(id).is_none(), "{id} must be unregistered");
        let ds = gates::check(&p, &src);
        assert!(
            ds.iter().any(|d| d.code == "E_GROUNDING_VIOLATION"),
            "{id}: Gate 10 E_GROUNDING_VIOLATION, got {:?}",
            ds.iter().map(|d| &d.code).collect::<Vec<_>>()
        );
        let dir = base.join(format!("cli_{}", id.replace('-', "_")));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("p.qnl");
        std::fs::write(&file, &src).unwrap();
        let out = Command::new(&exe).arg("--check").arg(&file).output().unwrap();
        assert!(!out.status.success(), "{id} --check must reject");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(text.contains("E_GROUNDING_VIOLATION"), "{id} --check output: {text}");
        let cbor = dir.join("p.cbor");
        let out = Command::new(&exe)
            .arg("--emit-qir")
            .arg(&file)
            .arg("--target")
            .arg("qir-enc-4")
            .arg("-o")
            .arg(&cbor)
            .output()
            .unwrap();
        assert!(!out.status.success(), "{id} --emit-qir must reject");
        assert!(!cbor.exists(), "{id} must never fall back to a `d` envelope");
    }

    // Unclosed meet: attenuate(baseline, pure) has no canonical lattice member.
    let dir = base.join("unclosed");
    match use_case(&dir, "d", "dcc_pure_1", LEAF, "lib::leaf(Q(1)) -> r : u64;\n") {
        Ok(_) => panic!("baseline ⊓ pure is not a closed meet member"),
        Err(e) => assert_eq!(e.code, "E_GROUNDING_VIOLATION", "unclosed meet must fail closed: {:?}", e),
    }

    let _ = std::fs::remove_dir_all(&base);
}

// T98: mixed-meet Q(use) compositions match docs/dcc_profile.md §3/§4:
// monotonic min ceilings, root may_emit preserved, no escalation.
#[test]
fn use_meet_table_matches_declared_lattice() {
    let base = std::env::temp_dir().join(format!("qnlangc-t98-meet-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    // (root dcc, library dcc, expected effective ident or None, may_emit, enc_max)
    let cases: &[(&str, &str, Option<&str>, bool, u32)] = &[
        ("d", "d", Some("d"), true, 5),
        ("d", "dcc_strict_1", Some("dcc_strict_1"), true, 4),
        ("d", "dcc_pure_1", None, false, 0),
        ("d", "dcc_pure_strict_1", Some("dcc_strict_1"), true, 4),
        ("dcc_pure_1", "dcc_strict_1", Some("dcc_pure_strict_1"), false, 4),
        ("dcc_strict_1", "dcc_pure_1", Some("dcc_strict_1"), true, 4),
        ("dcc_pure_1", "dcc_pure_1", Some("dcc_pure_1"), false, 5),
        ("dcc_pure_strict_1", "dcc_pure_1", Some("dcc_pure_strict_1"), false, 4),
        ("dcc_pure_strict_1", "dcc_strict_1", Some("dcc_pure_strict_1"), false, 4),
        ("dcc_pure_1", "dcc_pure_strict_1", Some("dcc_pure_strict_1"), false, 4),
        ("dcc_strict_1", "dcc_strict_1", Some("dcc_strict_1"), true, 4),
    ];
    for (root_dcc, lib_dcc, want, want_emit, want_enc) in cases {
        let dir = base.join(format!("{}_{}", root_dcc, lib_dcc));
        match use_case(&dir, root_dcc, lib_dcc, LEAF, "lib::leaf(Q(1)) -> r : u64;\n") {
            Ok(p) => {
                let got = qnlangc::dcc::dcc_ident(&p).map(|s| s.to_string());
                assert_eq!(got.as_deref(), *want, "{} ⊓ {}: effective ident {:?}", root_dcc, lib_dcc, got);
                let prof = qnlangc::dcc::profile_of(&p).expect("resolved profile");
                assert_eq!(prof.may_emit, *want_emit, "{} ⊓ {} may_emit", root_dcc, lib_dcc);
                assert_eq!(prof.enc_max, *want_enc, "{} ⊓ {} enc_max", root_dcc, lib_dcc);
                assert!(prof.s_max <= 1024 || *want_enc == 5, "{} ⊓ {} s_max", root_dcc, lib_dcc);
            }
            Err(e) => {
                assert!(want.is_none(), "{} ⊓ {} unexpected error {:?}", root_dcc, lib_dcc, e);
                assert_eq!(e.code, "E_GROUNDING_VIOLATION", "{} ⊓ {} must fail closed", root_dcc, lib_dcc);
            }
        }
    }
    let _ = std::fs::remove_dir_all(&base);
}

// T98: a pure library declaring may_emit is rejected cleanly by its own gates.
#[test]
fn pure_library_with_may_emit_rejects_cleanly() {
    let dir = std::env::temp_dir().join(format!("qnlangc-t98-purity-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let pat = "Q(pattern) leaf(x : u64) -> u64 ![may_emit(receipt)] { -> x }";
    match use_case(&dir, "dcc_strict_1", "dcc_pure_1", pat, "lib::leaf(Q(1)) -> r : u64;\n") {
        Ok(_) => panic!("pure library may_emit must be rejected"),
        Err(e) => assert_eq!(e.code, "E_UNDECLARED_TERMINAL_STATUS", "unexpected: {:?}", e),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// T107: imported library declarations are re-checked under the attenuated
// effective profile `P_eff = P_root ◁ P_lib`, closing the Gate-13 cross-module
// bypass: a library that passes its own pre-link check under `d` /
// `dcc_strict_1` cannot lend emitting authority to a `dcc_pure_1` root.
#[test]
fn imported_declarations_are_checked_against_effective_profile() {
    let base = std::env::temp_dir().join(format!("qnlangc-t107-gate13-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let tag_pat = "Q(pattern) leaf(x : u64) -> u64 ![may_emit(receipt)] { -> x }";
    let halt_pat =
        "Q(pattern) leaf(x : u64) -> u64 ![may_emit(receipt)] { Q(halt_with)(receipt); -> x }";

    // Rejected: the library is legal under its own profile, but not under P_eff.
    for (i, (lib_dcc, pat, label)) in [
        ("d", tag_pat, "may_emit tag"),
        ("dcc_strict_1", tag_pat, "may_emit tag"),
        ("d", halt_pat, "halt_with"),
        ("dcc_strict_1", halt_pat, "halt_with"),
    ]
    .iter()
    .enumerate()
    {
        let dir = base.join(format!("reject{}", i));
        std::fs::create_dir_all(&dir).unwrap();
        match use_case(&dir, "dcc_pure_1", lib_dcc, pat, "lib::leaf(Q(1)) -> r : u64;\n") {
            Ok(_) => panic!("dcc_pure_1 ◁ {} must reject imported {}", lib_dcc, label),
            Err(e) => assert_eq!(
                e.code, "E_UNDECLARED_TERMINAL_STATUS",
                "dcc_pure_1 ◁ {} ({}): {:?}",
                lib_dcc, label, e.code
            ),
        }
    }

    // No QnIR envelope is emitted for the rejected import.
    let dir = base.join("no_envelope");
    std::fs::create_dir_all(&dir).unwrap();
    let lib_src = format!(
        "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\n{}\n",
        tag_pat
    );
    let (root, _src) = write_root(
        &dir,
        &lib_src,
        &mini_headers("dcc_pure_1"),
        "lib::leaf(Q(1)) -> r : u64;\n",
    );
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_qnlangc"));
    let cbor = dir.join("p.cbor");
    let out = Command::new(&exe)
        .arg("--emit-qir")
        .arg(&root)
        .arg("--target")
        .arg("qir-enc-4")
        .arg("-o")
        .arg(&cbor)
        .output()
        .unwrap();
    assert!(!out.status.success(), "CLI must reject the attenuated import");
    assert!(!cbor.exists(), "no QnIR envelope may be emitted for a rejected import");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("E_UNDECLARED_TERMINAL_STATUS"), "CLI output: {text}");

    // Accepted: may_emit authority is preserved for roots that own it.
    for (i, (root_dcc, lib_dcc)) in [
        ("d", "d"),
        ("d", "dcc_strict_1"),
        ("dcc_strict_1", "d"),
        ("dcc_strict_1", "dcc_strict_1"),
    ]
    .iter()
    .enumerate()
    {
        let dir = base.join(format!("accept{}", i));
        std::fs::create_dir_all(&dir).unwrap();
        match use_case(&dir, root_dcc, lib_dcc, tag_pat, "lib::leaf(Q(1)) -> r : u64;\n") {
            Ok(_) => {}
            Err(e) => panic!("{} ◁ {} must accept may_emit, got {:?}", root_dcc, lib_dcc, e.code),
        }
    }

    let _ = std::fs::remove_dir_all(&base);
}

// T112: Gate 14 is target-aware. qir-enc-4 keeps the Cartesian product;
// qir-enc-5 uses the SCC-additive state sum over disjoint loop groups.
#[test]
fn gate14_scc_additive_passes_where_cartesian_refuses() {
    let mut src = ground("dcc_pure_1"); // enc_max = 5, s_max = 1024
    for i in 0..12 {
        src.push_str(&format!(
            "Q(loop) @[trip(1)] {{ Q(1) -> x{i} : u64; -> x{i} }} -> y{i} : u64;\n"
        ));
    }
    let p = parser::parse_source(&src).expect("parse");
    // Cartesian 2^12 = 4096 > 1024.
    for target in ["qir-enc-4", "unspecified"] {
        let ds = gates::check_with_target(&p, &src, target);
        assert!(ds.iter().any(|d| d.code == "E_SMAX_OR_BUDGET"), "{target}: {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());
    }
    assert!(gates::check(&p, &src).iter().any(|d| d.code == "E_SMAX_OR_BUDGET"), "check() must keep Cartesian behavior");
    // SCC-additive sum 12 * (1 + 1) = 24 <= 1024.
    let ds = gates::check_with_target(&p, &src, "qir-enc-5");
    assert!(ds.is_empty(), "qir-enc-5 must admit 24 states: {:?}", ds.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>());
}

#[test]
fn gate14_scc_additive_still_refuses_a_single_oversized_scc() {
    // One SCC: trip(32) nested inside trip(32) -> 33 * 33 = 1089 > 1024.
    let src = format!(
        "{}Q(loop) @[trip(32)] {{\n  Q(loop) @[trip(32)] {{ Q(1) -> inner : u64; -> inner }} -> mid : u64;\n  -> mid\n}} -> out : u64;\n",
        ground("dcc_pure_1")
    );
    let p = parser::parse_source(&src).expect("parse");
    let ds = gates::check_with_target(&p, &src, "qir-enc-5");
    assert!(ds.iter().any(|d| d.code == "E_SMAX_OR_BUDGET"), "one SCC of 1089 states must refuse: {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());
    assert!(gates::check_with_target(&p, &src, "qir-enc-4").iter().any(|d| d.code == "E_SMAX_OR_BUDGET"));
}

#[test]
fn gate14_does_not_compare_declared_work_budget_with_s_max() {
    // 5000 U is a work quantity; profile `d` has s_max = 4096 (a state count)
    // and work_budget = None, so Gate 14 must not reject it. lower.rs still
    // enforces B_hat <= declared budget when lowering is requested.
    let src = format!(
        "{}Q(pattern) p() -> u64 ![budget(5000 U)] {{ Q(1) -> v : u64; -> v }}\n",
        ground("d")
    );
    let p = parser::parse_source(&src).expect("parse");
    for target in ["qir-enc-4", "qir-enc-5"] {
        let ds = gates::check_with_target(&p, &src, target);
        assert!(ds.is_empty(), "{target} budget-vs-s_max must not fire: {:?}", ds.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>());
    }
}

#[test]
fn dcc_work_budget_is_optional_and_attenuates_by_min() {
    let mut a = dcc::DccProfile::baseline();
    a.work_budget = Some(5000);
    let mut c = dcc::DccProfile::baseline();
    c.work_budget = Some(1024);
    let b = dcc::DccProfile::baseline();
    assert_eq!(b.work_budget, None, "no committed profile declares a work budget");
    assert_eq!(dcc::attenuate(&a, &b).work_budget, Some(5000));
    assert_eq!(dcc::attenuate(&b, &a).work_budget, Some(5000));
    assert_eq!(dcc::attenuate(&a, &c).work_budget, Some(1024));
}

// T138: `dcc_loop_1` / `qir-prof-loop-1` (trip_ceiling = 8, draft.4).
#[test]
fn loop_profile_emits_loop1_and_executes_parity() {
    let src = format!("{}Q(1) -> a : T;\na + Q(1) -> c : T;\n", ground("dcc_loop_1"));
    for target in ["qir-enc-5", "qir-enc-4"] {
        let r = lower_ok(&src, target);
        let text = String::from_utf8_lossy(r.cbor.as_ref().unwrap());
        assert!(text.contains("qir-prof-loop-1"), "key 3 must be qir-prof-loop-1 under {target}");
        assert_exec_parity(&src, target, "loop1_ok");
    }
    // The profile record itself: baseline ceilings, trip 8.
    let p = dcc::for_ident("dcc_loop_1").expect("dcc_loop_1 registered");
    assert_eq!(p.trip_ceiling, 8);
    assert_eq!(p.enc_max, 5);
    assert!(p.may_emit);
    assert_eq!(p.s_max, 4096);
    assert_eq!(p.c_max, 8);
    assert_eq!(p.f_max, 64);
}

#[test]
fn canonical_ident_discriminates_trip_ceiling() {
    let mut t8 = dcc::DccProfile::baseline();
    t8.trip_ceiling = 8;
    assert_eq!(dcc::canonical_ident(&t8), Some("dcc_loop_1"), "trip=8 at baseline ceilings is loop-1, never d");
    assert_eq!(dcc::canonical_ident(&dcc::DccProfile::baseline()), Some("d"));
    assert_eq!(dcc::canonical_ident(&dcc::DccProfile::loop_1()), Some("dcc_loop_1"));
    assert_eq!(dcc::qnir_name(&t8, true), Some("qir-prof-loop-1"));
    assert_eq!(dcc::qnir_name(&t8, false), Some("qir-prof-loop-1"));
    // A tight tuple with trip=8 has no registered member: fail closed.
    let mut tight8 = dcc::DccProfile::pure();
    tight8.trip_ceiling = 8;
    assert_eq!(dcc::canonical_ident(&tight8), None);
    assert_eq!(dcc::qnir_name(&tight8, true), None);
}

#[test]
fn loop_meet_closure_table() {
    let (b, l, p, s, ps) = (
        dcc::DccProfile::baseline(),
        dcc::DccProfile::loop_1(),
        dcc::DccProfile::pure(),
        dcc::DccProfile::strict(),
        dcc::DccProfile::pure_strict(),
    );
    let cases: [(&str, &dcc::DccProfile, &dcc::DccProfile, &str, u32); 6] = [
        ("loop+baseline", &l, &b, "d", 1),
        ("baseline+loop", &b, &l, "d", 1),
        ("loop+loop", &l, &l, "dcc_loop_1", 8),
        ("loop+pure", &l, &p, "dcc_pure_1", 1),
        ("loop+strict", &l, &s, "dcc_strict_1", 1),
        ("loop+pure-strict", &l, &ps, "dcc_pure_strict_1", 1),
    ];
    for (label, x, y, want, want_trip) in &cases {
        let m = dcc::meet(x, y);
        assert_eq!(dcc::canonical_ident(&m), Some(*want), "{label} meet ident");
        assert_eq!(m.trip_ceiling, *want_trip, "{label} meet trip");
    }
}

#[test]
fn loop_attenuation_closure_table() {
    let (b, l, p, s, ps) = (
        dcc::DccProfile::baseline(),
        dcc::DccProfile::loop_1(),
        dcc::DccProfile::pure(),
        dcc::DccProfile::strict(),
        dcc::DccProfile::pure_strict(),
    );
    // (root, library, expected canonical ident) — draft.4 §4.
    let cases: [(&str, &dcc::DccProfile, &dcc::DccProfile, Option<&str>); 9] = [
        ("loop+pure-lib", &l, &p, None),
        ("loop+strict-lib", &l, &s, Some("dcc_strict_1")),
        ("loop+ps-lib", &l, &ps, Some("dcc_strict_1")),
        ("loop+base-lib", &l, &b, Some("d")),
        ("loop+loop-lib", &l, &l, Some("dcc_loop_1")),
        ("base+loop-lib", &b, &l, Some("d")),
        ("pure+loop-lib", &p, &l, Some("dcc_pure_1")),
        ("strict+loop-lib", &s, &l, Some("dcc_strict_1")),
        ("ps+loop-lib", &ps, &l, Some("dcc_pure_strict_1")),
    ];
    for (label, root, lib, want) in &cases {
        let eff = dcc::attenuate(root, lib);
        assert_eq!(dcc::canonical_ident(&eff), *want, "{label} attenuation ident");
    }
}

#[test]
fn loop_root_importing_pure_lib_fails_closed_no_envelope() {
    let base = std::env::temp_dir().join(format!("qnlangc-t138-loopfail-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    // Modules-level: loop-1 root importing a pure-1 library is unclosed.
    let dir = base.join("mod");
    match use_case(&dir, "dcc_loop_1", "dcc_pure_1", LEAF, "lib::leaf(Q(1)) -> r : u64;\n") {
        Ok(_) => panic!("dcc_loop_1 ◁ dcc_pure_1 must fail closed"),
        Err(e) => assert_eq!(e.code, "E_GROUNDING_VIOLATION", "unclosed attenuation: {:?}", e),
    }

    // CLI-level: --emit-qir rejects and writes no envelope.
    let dir = base.join("cli");
    std::fs::create_dir_all(&dir).unwrap();
    let lib_src = format!(
        "Q(dcc) dcc_pure_1;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\n{}\n",
        LEAF
    );
    let (root, _src) = write_root(&dir, &lib_src, &mini_headers("dcc_loop_1"), "lib::leaf(Q(1)) -> r : u64;\n");
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_qnlangc"));
    let cbor = dir.join("p.cbor");
    let out = Command::new(&exe)
        .arg("--emit-qir")
        .arg(&root)
        .arg("--target")
        .arg("qir-enc-5")
        .arg("-o")
        .arg(&cbor)
        .output()
        .unwrap();
    assert!(!out.status.success(), "CLI must reject loop-1 ◁ pure-1");
    assert!(!cbor.exists(), "no envelope may be written for an unclosed attenuation");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("E_GROUNDING_VIOLATION"), "CLI output: {text}");

    let _ = std::fs::remove_dir_all(&base);
}


#[test]
fn qnir_name_mapping_closed_five_states() {
    // T259b: explicit mapping invariant (qnlangc flattening documented in dcc_profile.md §3.1).
    let b = dcc::DccProfile::baseline();
    let l = dcc::DccProfile::loop_1();
    let p = dcc::DccProfile::pure();
    let st = dcc::DccProfile::strict();
    let ps = dcc::DccProfile::pure_strict();

    assert_eq!(dcc::canonical_ident(&b), Some("d"));
    assert_eq!(dcc::canonical_ident(&l), Some("dcc_loop_1"));
    assert_eq!(dcc::canonical_ident(&p), Some("dcc_pure_1"));
    assert_eq!(dcc::canonical_ident(&st), Some("dcc_strict_1"));
    assert_eq!(dcc::canonical_ident(&ps), Some("dcc_pure_strict_1"));

    // Baseline flattens d/dc/dcc0..dcc4 to target-selected ext profile name.
    assert_eq!(dcc::qnir_name(&b, false), Some("qir-prof-ext-calls-1"));
    assert_eq!(dcc::qnir_name(&b, true), Some("qir-prof-ext-bootstrap-1"));
    assert_eq!(dcc::qnir_name(&l, false), Some("qir-prof-loop-1"));
    assert_eq!(dcc::qnir_name(&l, true), Some("qir-prof-loop-1"));
    assert_eq!(dcc::qnir_name(&p, false), Some("qir-prof-pure-1"));
    assert_eq!(dcc::qnir_name(&st, false), Some("qir-prof-strict-1"));
    assert_eq!(dcc::qnir_name(&ps, false), Some("qir-prof-pure-strict-1"));

    // qnlangc identifier flattening (all baseline ids resolve to same baseline profile).
    for id in ["d", "dc", "dcc0", "dcc1", "dcc2", "dcc3", "dcc4"] {
        let prof = dcc::for_ident(id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(dcc::canonical_ident(&prof), Some("d"), "{id}");
        assert_eq!(prof.enc_max, b.enc_max);
        assert_eq!(prof.may_emit, b.may_emit);
        assert_eq!(prof.s_max, b.s_max);
        assert_eq!(prof.trip_ceiling, b.trip_ceiling);
        assert_eq!(prof.c_max, b.c_max);
        assert_eq!(prof.f_max, b.f_max);
    }
}

#[test]
fn closed_five_state_meet_is_commutative_and_closed() {
    let states = vec![
        dcc::DccProfile::baseline(),
        dcc::DccProfile::loop_1(),
        dcc::DccProfile::pure(),
        dcc::DccProfile::strict(),
        dcc::DccProfile::pure_strict(),
    ];
    let ids: std::collections::BTreeSet<&str> = ["d", "dcc_loop_1", "dcc_pure_1", "dcc_strict_1", "dcc_pure_strict_1"].into_iter().collect();
    for a in &states {
        for bb in &states {
            let ab = dcc::meet(a, bb);
            let ba = dcc::meet(bb, a);
            let id_ab = dcc::canonical_ident(&ab).expect("meet must be closed");
            let id_ba = dcc::canonical_ident(&ba).expect("meet must be closed");
            assert_eq!(id_ab, id_ba, "meet commutativity failed");
            assert!(ids.contains(id_ab), "meet escaped closed set: {id_ab}");
        }
    }
    // Key closures.
    assert_eq!(dcc::canonical_ident(&dcc::meet(&dcc::DccProfile::pure(), &dcc::DccProfile::strict())), Some("dcc_pure_strict_1"));
    assert_eq!(dcc::canonical_ident(&dcc::meet(&dcc::DccProfile::loop_1(), &dcc::DccProfile::baseline())), Some("d"));
}

#[test]
fn telemetry_composition_meet_and_attenuate_invariants() {
    // All registry profiles are uncalibrated/all-unset by default.
    for p in [dcc::DccProfile::baseline(), dcc::DccProfile::loop_1(), dcc::DccProfile::pure(), dcc::DccProfile::strict(), dcc::DccProfile::pure_strict()] {
        assert!(!p.telemetry.calibrated);
        assert!(!p.reuse_claim_allowed());
        assert!(!p.t_phys_claim_allowed());
    }

    let mut a = dcc::DccProfile::baseline();
    let mut b = dcc::DccProfile::baseline();
    a.telemetry.calibrated = true;
    b.telemetry.calibrated = true;
    a.telemetry.alpha_compute = Some(dcc::Bound::new(2, 1));
    b.telemetry.alpha_compute = Some(dcc::Bound::new(3, 1));
    a.telemetry.beta_bus = Some(dcc::Bound::new(5, 1));
    b.telemetry.beta_bus = None; // unset stays unset
    a.telemetry.tau_compute = Some(dcc::Bound::new(7, 1));
    b.telemetry.tau_compute = Some(dcc::Bound::new(1, 1));
    a.telemetry.f_clk_ref = Some(dcc::Bound::new(100, 1));
    b.telemetry.f_clk_ref = Some(dcc::Bound::new(50, 1)); // floor => min
    a.telemetry.l_exec = Some(dcc::Bound::new(2, 1));
    b.telemetry.l_exec = Some(dcc::Bound::new(1, 1)); // floor => min
    a.telemetry.tau_u[0] = Some(dcc::Bound::new(9, 1));
    b.telemetry.tau_u[0] = Some(dcc::Bound::new(4, 1));
    a.telemetry.kappa_dcc = Some(2);
    b.telemetry.kappa_dcc = Some(4);

    let m = dcc::meet(&a, &b);
    assert!(m.telemetry.calibrated);
    assert_eq!(m.telemetry.alpha_compute, Some(dcc::Bound::new(3, 1))); // max
    assert_eq!(m.telemetry.beta_bus, None); // unset on either side
    assert_eq!(m.telemetry.tau_compute, Some(dcc::Bound::new(7, 1))); // max
    assert_eq!(m.telemetry.f_clk_ref, Some(dcc::Bound::new(50, 1))); // min
    assert_eq!(m.telemetry.l_exec, Some(dcc::Bound::new(1, 1))); // min
    assert_eq!(m.telemetry.tau_u[0], Some(dcc::Bound::new(9, 1))); // max
    assert_eq!(m.telemetry.kappa_dcc, Some(4)); // max

    // attenuate composes telemetry the same way (may_emit differs, telemetry does not).
    let at = dcc::attenuate(&a, &b);
    assert_eq!(at.telemetry.alpha_compute, m.telemetry.alpha_compute);
    assert_eq!(at.telemetry.beta_bus, m.telemetry.beta_bus);
    assert_eq!(at.telemetry.tau_compute, m.telemetry.tau_compute);
    assert_eq!(at.telemetry.f_clk_ref, m.telemetry.f_clk_ref);
    assert_eq!(at.telemetry.l_exec, m.telemetry.l_exec);
    assert_eq!(at.telemetry.tau_u[0], m.telemetry.tau_u[0]);
    assert_eq!(at.telemetry.kappa_dcc, m.telemetry.kappa_dcc);
    // attenuate inherits root may_emit.
    let pure_root = dcc::DccProfile::pure();
    let strict_ctx = dcc::DccProfile::strict();
    let eff = dcc::attenuate(&pure_root, &strict_ctx);
    assert!(!eff.may_emit); // inherited from pure root
    assert!(!eff.telemetry.calibrated); // true && false == false
}
