//! T210: `--verbose` deterministic telemetry + observation-only phase
//! walls. Default output (no `--verbose`) is byte-identical to the
//! pre-T210 CLI. Under `--verbose`, `--check` JSON gains additive
//! `"telemetry"` (exact integers, lowering fields `null` on the
//! gate-dirty short-circuit) and `"observation"` (integer-ms phase walls,
//! strictly separated) objects, plus `TELEMETRY`/`TELEMETRY_WALL` lines;
//! `--emit-qir`/`--expose` print the same lines without altering the
//! readback digest/body or emitted CBOR.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn ground(dcc: &str) -> String {
    format!(
        "Q(dcc) {};\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n",
        dcc
    )
}

const MINIMAL_BODY: &str = "Q(1) -> x : T;\nQ(2) -> y : T;\nx + y -> w : T;\n";

fn run_cli(label: &str, src: &str, args: &[&str]) -> (bool, String, String) {
    let dir = std::env::temp_dir().join(format!("qnlangc-t210-{}-{}", label, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("p.qnl");
    fs::write(&file, src).unwrap();
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_qnlangc"));
    let mut cmd = Command::new(&exe);
    for a in args {
        if *a == "{file}" {
            cmd.arg(&file);
        } else {
            cmd.arg(a);
        }
    }
    let out = cmd.output().expect("qnlangc");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let text = format!("{}{}", stdout, String::from_utf8_lossy(&out.stderr));
    let _ = fs::remove_dir_all(&dir);
    (out.status.success(), stdout, text)
}

fn telemetry_object(stdout: &str) -> String {
    let first = stdout.lines().next().expect("json line");
    let a = first.find("\"telemetry\":").expect("telemetry key");
    let b = first.find(",\"observation\":").expect("observation key");
    first[a + "\"telemetry\":".len()..b].to_string()
}

#[test]
fn t210_default_output_has_no_telemetry() {
    let src = format!("{}{MINIMAL_BODY}", ground("d"));
    let (ok, _stdout, text) = run_cli("plain_check", &src, &["--check", "{file}"]);
    assert!(ok);
    assert!(!text.contains("\"telemetry\""), "default --check must not emit telemetry:\n{text}");
    assert!(!text.contains("\"observation\""), "default --check must not emit observation:\n{text}");
    assert!(!text.contains("TELEMETRY"), "default --check must not emit TELEMETRY lines:\n{text}");
    let (ok2, _s2, text2) = run_cli("plain_emit", &src, &["--emit-qir", "{file}"]);
    assert!(ok2);
    assert!(!text2.contains("TELEMETRY"), "default --emit-qir must not emit TELEMETRY lines:\n{text2}");
}

#[test]
fn t210_check_verbose_exact_telemetry() {
    let src = format!("{}{MINIMAL_BODY}", ground("d"));
    let (ok, stdout, text) = run_cli("verbose_check", &src, &["--check", "{file}", "--verbose"]);
    assert!(ok, "{text}");
    let tel = telemetry_object(&stdout);
    // Known program: b_hat == 40 (tests/lower.rs), so u_op_crit == 40 - 20.
    for want in [
        "\"profile\":\"d\"",
        "\"s_count\":1",
        "\"s_cap\":4096",
        "\"c_depth\":0",
        "\"c_cap\":8",
        "\"argc_max\":0",
        "\"f_max_cap\":64",
        "\"b_hat\":40",
        "\"u_op_crit\":20",
        "\"budgets\":[]",
        "\"f_max_metrics\":[]",
    ] {
        assert!(tel.contains(want), "telemetry missing {want}: {tel}");
    }
    // Observation walls are separate, integer-ms, and present.
    let first = stdout.lines().next().unwrap();
    for key in ["\"load_ms\":", "\"gates_ms\":", "\"analyze_ms\":", "\"total_ms\":"] {
        assert!(first.contains(key), "observation missing {key}: {first}");
    }
    assert!(text.contains("TELEMETRY b_hat=40 u_op_crit=20"), "{text}");
    assert!(text.contains("TELEMETRY_WALL load_ms="), "{text}");
    assert!(text.contains("s_count=1 s_cap=4096"), "{text}");
}

#[test]
fn t210_check_verbose_telemetry_deterministic_across_runs() {
    let src = format!("{}{MINIMAL_BODY}", ground("d"));
    let (_ok1, out1, _) = run_cli("det1", &src, &["--check", "{file}", "--verbose"]);
    let (_ok2, out2, _) = run_cli("det2", &src, &["--check", "{file}", "--verbose"]);
    assert_eq!(telemetry_object(&out1), telemetry_object(&out2));
}

#[test]
fn t210_check_verbose_gate_dirty_null_lowering() {
    let src = format!("{}Q(1) -> x : T;\n", ground("nope1"));
    let (ok, stdout, text) = run_cli("dirty", &src, &["--check", "{file}", "--verbose"]);
    assert!(!ok);
    assert!(text.contains("E_GROUNDING_VIOLATION"), "{text}");
    let tel = telemetry_object(&stdout);
    for want in ["\"b_hat\":null", "\"u_op_crit\":null", "\"budgets\":null", "\"f_max_metrics\":null"] {
        assert!(tel.contains(want), "gate-dirty telemetry missing {want}: {tel}");
    }
    assert!(tel.contains("\"s_cap\":4096"), "gate metrics retained: {tel}");
}

#[test]
fn t210_emit_qir_verbose_and_callee_fmax() {
    let plain = format!("{}{MINIMAL_BODY}", ground("d"));
    let (ok, _s, text) = run_cli("emit_verbose", &plain, &["--emit-qir", "{file}", "--verbose"]);
    assert!(ok, "{text}");
    assert!(text.contains("TELEMETRY b_hat=40 u_op_crit=20"), "{text}");
    assert!(text.contains("TELEMETRY_WALL load_ms="), "{text}");
    assert!(text.contains("LOWER "), "{text}");

    let callee = format!(
        "{}Q(pattern) add2(a : u64, b : u64) -> u64 ![may_emit(receipt)] {{\n  a + b -> r : u64;\n  -> r\n}}\nQ(1) -> x : u64;\nQ(2) -> y : u64;\nadd2(x, y) -> w : u64;\n",
        ground("d")
    );
    let (ok2, stdout2, text2) = run_cli("callee_fmax", &callee, &["--check", "{file}", "--verbose"]);
    assert!(ok2, "{text2}");
    let tel = telemetry_object(&stdout2);
    for want in ["\"callee\":0", "\"arity\":2", "\"cap\":64", "\"argc_max\":2", "\"c_depth\":1"] {
        assert!(tel.contains(want), "callee telemetry missing {want}: {tel}");
    }
    assert!(text2.contains("f_max_metrics="), "{text2}");
}

#[test]
fn t210_expose_verbose_preserves_readback() {
    let src = format!("{}{MINIMAL_BODY}", ground("d"));
    let (ok1, out1, _) = run_cli("expose_plain", &src, &["--expose", "{file}"]);
    let (ok2, out2, text2) = run_cli("expose_verbose", &src, &["--expose", "{file}", "--verbose"]);
    assert!(ok1 && ok2);
    let sha = |o: &str| {
        o.lines()
            .find(|l| l.starts_with("readback_sha256:"))
            .expect("sha line")
            .to_string()
    };
    assert_eq!(sha(&out1), sha(&out2), "verbose must not alter the readback digest");
    let body = |o: &str| o.split("readback_lines:").next().unwrap().to_string();
    assert_eq!(body(&out1), body(&out2), "verbose must not alter the readback body");
    assert!(text2.contains("TELEMETRY b_hat=40"), "{text2}");
    assert!(text2.contains("TELEMETRY_WALL"), "{text2}");
}
