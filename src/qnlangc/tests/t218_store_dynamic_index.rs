//! T218: `Q(store)` on arrays appends at a dynamic `ARR_LEN` index
//! (§7.1 as amended at draft.32), replacing the former static
//! source-order `CONST` ordinal that miscompiled under branch arms,
//! loop iterations, and interleaved containers. Every case asserts
//! exact scalars, lower `B_hat` == QnIR `B_hat` (charge parity:
//! `ARR_LEN` replaces `CONST` at the same 4 U), and Rust/Python
//! key-line parity. Pre-fix, the branch F-arm, the loop iterations
//! 2..3, and the interleaved second array all rejected or
//! overwrote slot 0.

use qnlangc::{gates, lower, parser};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
fn repo(rel: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../..").join(rel)
}
const D_GROUND: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
const LOOP_GROUND: &str = "Q(dcc) dcc_loop_1;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
const ARR4: &str = "Q(array)<u64, cap(4)>";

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
fn exec_scalar(src: &str, label: &str) -> i128 {
    exec_scalar_target(src, "qir-enc-4", label)
}
fn exec_scalar_target(src: &str, target: &str, label: &str) -> i128 {
    let p = parser::parse_source(src).expect("parse");
    let ds = gates::check_with_target(&p, src, target);
    assert!(
        ds.is_empty(),
        "gates {label}: {:?}",
        ds.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>()
    );
    let r = lower::lower_with_target(&p, src, target);
    assert!(
        r.ok,
        "lower {label}: {:?}",
        r.diagnostics.iter().map(|d| (&d.code, &d.actual)).collect::<Vec<_>>()
    );
    let dir = std::env::temp_dir().join(format!("qnlangc-t218-{}-{}", label, std::process::id()));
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
    }
    let v = last_scalar(&rust).unwrap_or_else(|| panic!("no scalar {label}:\n{rust}"));
    let _ = fs::remove_dir_all(&dir);
    v
}

fn branch_prog(cond: u64) -> String {
    format!(
        "{}Q(arr_new)<u64, cap(4)> -> arr : {};\nQ({}) -> c : u64;\n\
         Q(2:if)(c) {{ T -> {{ -> Q(store)(arr, Q(10)) }}; \
         F -> {{ -> Q(store)(arr, Q(20)) }}; }} -> out : {};\n\
         Q(arr_get)(out, Q(0)) -> v : u64;\nv + Q(0) -> fin : u64;\nQ(drop)(out);\nemit receipt;\n",
        D_GROUND, ARR4, cond, ARR4
    )
}

#[test]
fn store_in_exclusive_branch_arms_appends_at_len() {
    assert_eq!(exec_scalar(&branch_prog(1), "branch_t"), 10);
    assert_eq!(exec_scalar(&branch_prog(0), "branch_f"), 20);
}

#[test]
fn store_in_fold_appends_each_iteration() {
    // The fold binder threads the produced version (`next` -> `acc`)
    // each iteration, so a dynamic append index grows the array;
    // the former static ordinal overwrote slot 0 on iterations 2..3.
    // (A `Q(loop)` latch instead re-feeds the pre-loop container —
    // the Q1b tail-threading question, unchanged by T218.)
    let src = format!(
        "{}Q(arr_new)<u64, cap(4)> -> seed : {};\n\
         Q(fold) seed over [Q(0)..<Q(3)] init(Q(arr_new)<u64, cap(4)>) as (acc, i) {{\n\
           Q(store)(acc, Q(7)) -> next : {};\n  Q(drop)(next);\n  -> next\n}} -> done : {};\n\
         Q(arr_len)(done) -> n : u64;\nQ(arr_get)(done, Q(2)) -> v : u64;\n\
         n * Q(10) -> nn : u64;\nnn + v -> fin : u64;\nQ(drop)(done);\nQ(drop)(seed);\nemit receipt;\n",
        LOOP_GROUND, ARR4, ARR4, ARR4
    );
    // len 3 (nn = 30) and slot 2 == 7: three appends, no overwrite.
    assert_eq!(exec_scalar_target(&src, "qir-enc-5", "fold_append"), 37);
}

#[test]
fn store_interleaved_arrays_each_append_at_own_len() {
    let src = format!(
        "{}Q(arr_new)<u64, cap(4)> -> a : {};\nQ(arr_new)<u64, cap(4)> -> b : {};\n\
         Q(store)(a, Q(11)) -> a1 : {};\nQ(store)(b, Q(22)) -> b1 : {};\n\
         Q(arr_get)(a1, Q(0)) -> w : u64;\nQ(arr_get)(b1, Q(0)) -> v : u64;\n\
         v + w -> fin : u64;\nQ(drop)(a1);\nQ(drop)(b1);\nemit receipt;\n",
        D_GROUND, ARR4, ARR4, ARR4, ARR4
    );
    assert_eq!(exec_scalar(&src, "interleaved"), 33);
}

#[test]
fn store_straight_line_chain_regression() {
    let src = format!(
        "{}Q(arr_new)<u64, cap(8)> -> a : Q(array)<u64, cap(8)>;\n\
         Q(store)(a, Q(10)) -> a1 : Q(array)<u64, cap(8)>;\n\
         Q(store)(a1, Q(20)) -> a2 : Q(array)<u64, cap(8)>;\n\
         Q(store)(a2, Q(30)) -> a3 : Q(array)<u64, cap(8)>;\n\
         Q(store)(a3, Q(40)) -> a4 : Q(array)<u64, cap(8)>;\n\
         Q(store)(a4, Q(50)) -> a5 : Q(array)<u64, cap(8)>;\n\
         Q(arr_len)(a5) -> n : u64;\nQ(arr_get)(a5, Q(4)) -> v : u64;\n\
         n * Q(100) -> nn : u64;\nnn + v -> fin : u64;\nQ(drop)(a5);\nemit receipt;\n",
        D_GROUND
    );
    // len 5 (nn = 500), slot 4 == 50.
    assert_eq!(exec_scalar(&src, "straight_chain"), 550);
}
