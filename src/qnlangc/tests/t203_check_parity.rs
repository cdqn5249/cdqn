//! T203: `qnlangc --check` lowering parity. Gate-clean programs now
//! also run the non-committing lowering analysis in `--check` mode
//! (mirroring `--expose`), so exact `F_max` peak-liveness and
//! declared-budget exceedances reject `--check` identically to the
//! emission path; gate-dirty programs short-circuit with unchanged
//! diagnostics. CLI subprocess tests (temp-file pattern).

use qnlangc::{gates, parser};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn ground(dcc: &str) -> String {
    format!(
        "Q(dcc) {};\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n",
        dcc
    )
}

fn run_check(label: &str, src: &str, extra: &[&str]) -> (bool, String) {
    let dir = std::env::temp_dir().join(format!("qnlangc-t203-{}-{}", label, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("p.qnl");
    fs::write(&file, src).unwrap();
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_qnlangc"));
    let mut cmd = Command::new(&exe);
    cmd.arg("--check").arg(&file);
    for a in extra {
        cmd.arg(a);
    }
    let out = cmd.output().expect("qnlangc --check");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = fs::remove_dir_all(&dir);
    (out.status.success(), text)
}

fn assert_gates_clean(src: &str) {
    let p = parser::parse_source(src).expect("parse");
    let ds = gates::check_with_target(&p, src, "qir-enc-4");
    assert!(ds.is_empty(), "premise: gates must be clean, got {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());
}

#[test]
fn check_rejects_fmax_peak_exceedance() {
    // 65 simultaneously-live binds in one callee: Gate 14 argc (1)
    // passes, exact peak-liveness (65 > f_max=64) must reject.
    let mut body = String::new();
    for i in 0..65 {
        body.push_str(&format!("Q(1) -> v{} : u64;\n", i));
    }
    body.push_str("v0 + v1 -> s0 : u64;\n");
    for i in 1..64 {
        body.push_str(&format!("s{} + v{} -> s{} : u64;\n", i - 1, i + 1, i));
    }
    let src = format!(
        "{}Q(pattern) wide(k : u64) -> u64 ![may_emit(receipt)] {{\n{}-> s63\n}}\nwide(Q(1)) -> out : u64;\nemit receipt;\n",
        ground("d"), body
    );
    assert_gates_clean(&src);
    let (ok, text) = run_check("fmax", &src, &[]);
    assert!(!ok, "--check must reject peak 65 > f_max=64:\n{text}");
    assert!(text.contains("E_SMAX_OR_BUDGET"), "expected E_SMAX_OR_BUDGET:\n{text}");
}

#[test]
fn check_rejects_over_budget_declaration() {
    // Declared budget(4 U) below the pattern's true interior bound:
    // gates pass (no profile work_budget), lowering B_hat catches it.
    let src = format!(
        "{}Q(pattern) p(k : u64) -> u64 ![may_emit(receipt), budget(4 U)] {{\n  k + Q(1) -> r : u64;\n  -> r\n}}\np(Q(1)) -> out : u64;\nemit receipt;\n",
        ground("d")
    );
    assert_gates_clean(&src);
    let (ok, text) = run_check("budget", &src, &[]);
    assert!(!ok, "--check must reject over-budget declaration:\n{text}");
    assert!(text.contains("E_SMAX_OR_BUDGET"), "expected E_SMAX_OR_BUDGET:\n{text}");
}

#[test]
fn check_clean_program_passes() {
    let src = format!("{}Q(1) -> a : u64;\na + Q(1) -> b : u64;\nemit receipt;\n", ground("d"));
    let (ok, text) = run_check("clean", &src, &[]);
    assert!(ok, "--check must accept a clean program:\n{text}");
    assert!(text.contains("PASS"), "expected PASS summary:\n{text}");
}

#[test]
fn check_gates_dirty_short_circuits() {
    // Unregistered DCC id: gates reject (G10); lowering must not run
    // (no lowering-only codes leak into the output).
    let src = format!("{}Q(1) -> a : T;\nemit receipt;\n", ground("bogus"));
    let (ok, text) = run_check("gatesdirty", &src, &[]);
    assert!(!ok, "--check must reject unregistered dcc:\n{text}");
    assert!(text.contains("E_GROUNDING_VIOLATION"), "expected E_GROUNDING_VIOLATION:\n{text}");
    assert!(!text.contains("E_LOWERING_AMBIGUOUS"), "lowering must short-circuit on gate diags:\n{text}");
}

#[test]
fn check_target_flag_selects_enc5() {
    // Bootstrap bitwise op: enc-4 default rejects, enc-5 passes.
    let src = format!(
        "{}Q(8) -> a : u64;\nQ(3) -> b : u64;\nQ(band)(a, b) -> c : u64;\nemit receipt;\n",
        ground("d")
    );
    let (ok4, text4) = run_check("band_enc4", &src, &[]);
    assert!(!ok4, "default enc-4 --check must reject bootstrap op:\n{text4}");
    assert!(text4.contains("E_TARGET_MISMATCH"), "expected E_TARGET_MISMATCH:\n{text4}");
    let (ok5, text5) = run_check("band_enc5", &src, &["--target", "qir-enc-5"]);
    assert!(ok5, "--target qir-enc-5 --check must accept:\n{text5}");
}
