//! T139: `Q(loop)` multi-block BR/JMP lowering under `trip_ceiling > 1`
//! (`dcc_loop_1`), trip-aware `max_path_from`, and the Gate 14 trip ceiling.
//! Trip-1 profiles keep the legacy unrolled path (asserted bit-identical
//! block counts in the edge-case test).

use qnlangc::{gates, lower, parser};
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

fn qnir_cmd() -> PathBuf {
    let rel = repo("src/qnir/target/release/qnir.exe");
    if rel.exists() {
        return rel;
    }
    let dbg = repo("src/qnir/target/debug/qnir.exe");
    if dbg.exists() {
        return dbg;
    }
    repo("src/qnir/target/release/qnir")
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

/// The last integer scalar rendered as `out=` in the trace lines.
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
    assert!(ds.is_empty(), "gates: {:?}", ds.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>());
    let r = lower::lower_with_target(&p, src, target);
    assert!(r.ok, "lower: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    r
}

fn exec_parity(src: &str, target: &str, label: &str) -> String {
    let r = lower_ok(src, target);
    let dir = std::env::temp_dir().join(format!("qnlangc-t139-{}-{}", label, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    std::fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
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
        let script = repo("src/qnir-py/qnir_ref.py");
        let po = cmd
            .arg(&script)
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
    let _ = std::fs::remove_dir_all(&dir);
    rust
}

fn loop_src(trip: u64) -> String {
    format!(
        "{}Q(loop) @[trip({})] {{ Q(1) -> v : u64; v + Q(1) -> w : u64; -> w }} -> out : u64;\nout + Q(1) -> r : u64;\nemit receipt;\n",
        ground("dcc_loop_1"),
        trip
    )
}

#[test]
fn loop_trip3_and_trip8_multiblock_parity() {
    for trip in [3u64, 8] {
        let src = loop_src(trip);
        for target in ["qir-enc-5", "qir-enc-4"] {
            let r = lower_ok(&src, target);
            assert!(r.blocks > 1, "trip({trip}) under {target} must emit multi-block CFG, blocks={}", r.blocks);
            exec_parity(&src, target, &format!("trip{}", trip));
        }
    }
}

#[test]
fn loop_in_callee_multiblock_parity() {
    let src = format!(
        "{}Q(pattern) worker(k : u64) -> u64 ![may_emit(receipt)] {{\n  Q(arr_new)<u64, cap(4)> -> acc : Q(array)<u64, cap(4)>;\n  Q(loop) @[trip(3)] {{\n    Q(arr_set)(acc, Q(0), k) -> next : Q(array)<u64, cap(4)>;\n    Q(drop)(next);\n    -> next\n  }} -> done : Q(array)<u64, cap(4)>;\n  Q(drop)(done);\n  -> k\n}}\nworker(Q(10)) -> r : u64;\nemit receipt;\n",
        ground("dcc_loop_1")
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        let rust = exec_parity(&src, target, "callee_loop");
        assert!(rust.contains("outcome: SUCCESS"), "callee loop {target}");
    }
}

#[test]
fn loop_trip9_rejected_at_gate14_no_envelope() {
    let src = loop_src(9);
    let p = parser::parse_source(&src).expect("parse");
    let ds = gates::check_with_target(&p, &src, "qir-enc-5");
    assert!(
        ds.iter().any(|d| d.code == "E_SMAX_OR_BUDGET"),
        "trip(9) > trip_ceiling=8 must reject at Gate 14, got: {:?}",
        ds.iter().map(|d| &d.code).collect::<Vec<_>>()
    );

    let dir = std::env::temp_dir().join(format!("qnlangc-t139-trip9-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("p.qnl");
    std::fs::write(&file, &src).unwrap();
    let cbor = dir.join("p.cbor");
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_qnlangc"));
    let out = Command::new(&exe)
        .arg("--emit-qir")
        .arg(&file)
        .arg("--target")
        .arg("qir-enc-5")
        .arg("-o")
        .arg(&cbor)
        .output()
        .unwrap();
    assert!(!out.status.success(), "CLI must reject trip(9) under dcc_loop_1");
    assert!(!cbor.exists(), "no envelope may be written for a Gate-14-rejected loop");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn loop_edge_cases_match_unrolled_semantics() {
    // trip(0): rejected by Gate 14's zero-trip check at every profile
    // (pre-existing semantics, unchanged by T139).
    let src0 = format!(
        "{}Q(loop) @[trip(0)] {{ Q(1) -> v : u64; -> v }} -> out : u64;\nemit receipt;\n",
        ground("dcc_loop_1")
    );
    let p0 = parser::parse_source(&src0).expect("parse");
    assert!(
        gates::check(&p0, &src0).iter().any(|d| d.code == "E_UNBOUNDED_CONTROL"),
        "trip(0) must reject as zero trip ceiling"
    );

    // trip(1): BR path with exactly one execution.
    let src1 = format!(
        "{}Q(loop) @[trip(1)] {{ Q(1) -> v : u64; v + Q(1) -> w : u64; -> w }} -> out : u64;\nout + Q(1) -> r : u64;\nemit receipt;\n",
        ground("dcc_loop_1")
    );
    let r1 = lower_ok(&src1, "qir-enc-5");
    assert!(r1.blocks > 1, "trip(1) under trip_ceiling=8 takes the BR path");
    exec_parity(&src1, "qir-enc-5", "trip1");

    // Scalar accumulation through a loop-carried rebind.
    let acc_src = format!(
        "{}Q(0) -> sum : u64;\nQ(loop) @[trip(3)] {{ sum + Q(1) -> sum : u64; -> sum }} -> out : u64;\nout -> r : u64;\nemit receipt;\n",
        ground("dcc_loop_1")
    );
    exec_parity(&acc_src, "qir-enc-5", "scalar_accum");

    // Container accumulation: identical gates verdict under dcc_loop_1 (BR)
    // and d (unrolled) — the pre-existing single E_AFFINE_MISSING_DROP on
    // the outer acc (loop-carried affine modeling is unchanged by T139).
    for dcc in ["dcc_loop_1", "d"] {
        let src = format!(
            "{}Q(arr_new)<u64, cap(4)> -> acc : Q(array)<u64, cap(4)>;\nQ(loop) @[trip(3)] {{\n  Q(arr_set)(acc, Q(0), Q(1)) -> acc : Q(array)<u64, cap(4)>;\n  -> acc\n}} -> done : Q(array)<u64, cap(4)>;\nQ(drop)(done);\nemit receipt;\n",
            ground(dcc)
        );
        let p = parser::parse_source(&src).expect("parse");
        let ds = gates::check(&p, &src);
        let codes: Vec<&str> = ds.iter().map(|d| d.code.as_str()).collect();
        assert_eq!(codes, vec!["E_AFFINE_MISSING_DROP"], "{dcc} container accumulation gates");
    }
}

// T144: nested Q(loop) inside Q(loop) with an accumulator rebound only
// inside the inner body. Pre-T144 the outer carried scan missed `x`
// (stale pre-loop sid: inner restarted at 1 each outer iteration) and
// the DP misattributed the outer latch edges (b_hat 244 vs true 692).
#[test]
fn nested_loop_matches_unrolled_and_bhat() {
    let body = "Q(0) -> x : u64;\nQ(loop) @[trip(2)] {\n  Q(loop) @[trip(3)] {\n    x + Q(1) -> x : u64;\n    -> x\n  } -> inner : u64;\n  -> inner\n} -> out : u64;\nout + Q(0) -> r : u64;\nemit receipt;\n";
    for target in ["qir-enc-5", "qir-enc-4"] {
        let br_src = format!("{}{}", ground("dcc_loop_1"), body);
        let r = lower_ok(&br_src, target);
        assert!(r.blocks > 1, "nested loop under {target} must be multi-block");
        assert_eq!(r.b_hat, Some(692), "nested B_hat must match QnIR ({target})");
        let rust = exec_parity(&br_src, target, "nested");
        assert_eq!(last_scalar(&rust), Some(6), "2x3 increments under {target}");
    }
    // Unrolled control: identical semantics under trip-1 profile `d`.
    let unrolled = format!("{}{}", ground("d"), body);
    let rust = exec_parity(&unrolled, "qir-enc-5", "nested_unrolled");
    assert_eq!(last_scalar(&rust), Some(6), "unrolled nested result must agree");
}

// T144: with latch edges correctly attributed, a nested loop whose true
// interior B_hat (742) exceeds a tight declared budget (400) is rejected
// statically instead of being admitted under the old 244 undercount.
#[test]
fn nested_loop_over_budget_rejected_no_envelope() {
    let src = format!(
        "{}Q(pattern) worker(k : u64) -> u64 ![budget(400 U), may_emit(receipt)] {{\n  Q(loop) @[trip(2)] {{\n    Q(loop) @[trip(3)] {{\n      Q(1) -> v : u64;\n      v + Q(1) -> w : u64;\n      -> w\n    }} -> inner : u64;\n    -> inner\n  }} -> out : u64;\n  -> out\n}}\nworker(Q(1)) -> r : u64;\nemit receipt;\n",
        ground("dcc_loop_1")
    );
    let p = parser::parse_source(&src).expect("parse");
    assert!(gates::check_with_target(&p, &src, "qir-enc-5").is_empty(), "gates must pass; rejection is the budget check");
    let r = lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(!r.ok, "nested interior 742 > budget 400 must reject");
    assert!(
        r.diagnostics.iter().any(|d| d.code == "E_SMAX_OR_BUDGET"),
        "expected E_SMAX_OR_BUDGET, got: {:?}",
        r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>()
    );

    let dir = std::env::temp_dir().join(format!("qnlangc-t144-budget-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("p.qnl");
    std::fs::write(&file, &src).unwrap();
    let cbor = dir.join("p.cbor");
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_qnlangc"));
    let out = Command::new(&exe)
        .arg("--emit-qir")
        .arg(&file)
        .arg("--target")
        .arg("qir-enc-5")
        .arg("-o")
        .arg(&cbor)
        .output()
        .unwrap();
    assert!(!out.status.success(), "CLI must reject over-budget nested loop");
    assert!(!cbor.exists(), "no envelope may be written for an over-budget nested loop");
    let _ = std::fs::remove_dir_all(&dir);
}

// T191: live carried container across a Q(loop) latch. The pre-loop
// container version is rebound inside the body (carried-version shape,
// flowing to the loop tail) and the joined version is read after the loop;
// block-arg sigs must be rtag=2 (pre-T191 these emitted scalar sigs and
// the governed version bound as opaque 0 / rejected post-T188).
#[test]
fn loop_carried_container_live_carry_parity() {
    let src = format!(
        "{}Q(pattern) worker(k : u64) -> u64 ![may_emit(receipt)] {{\n  Q(arr_new)<u64, cap(4)> -> acc : Q(array)<u64, cap(4)>;\n  Q(loop) @[trip(3)] {{\n    Q(arr_set)(acc, Q(0), k) -> next : Q(array)<u64, cap(4)>;\n    Q(drop)(next);\n    -> next\n  }} -> done : Q(array)<u64, cap(4)>;\n  Q(arr_get)(done, Q(0)) -> v : u64;\n  Q(drop)(done);\n  -> v\n}}\nworker(Q(10)) -> r : u64;\nemit receipt;\n",
        ground("dcc_loop_1")
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        let out = exec_parity(&src, target, "live_carry");
        assert_eq!(last_scalar(&out), Some(10), "joined container element {target}");
    }
}

// T191: multi-block Q(match) returning a container across the join
// block; the joined version is live after the match (arr_get reads it),
// so the join argument must declare an rtag=2 signature.
#[test]
fn match_container_result_join_parity() {
    let src = format!(
        "{}Q(variant) Step {{ Hit(o : T), Miss(o : T) }}\nQ(pattern) upd(a : Q(array)<u64,cap(4)>) -> Q(array)<u64,cap(4)> ![may_emit(receipt)] {{\n  Q(arr_set)(a, Q(0), Q(7)) -> a2 : Q(array)<u64,cap(4)>;\n  -> a2\n}}\nQ(arr_new)<u64, cap(4)> -> a : Q(array)<u64, cap(4)>;\nQ(2:cons)(Q(0), Q(0)) -> v : Q(tuple)<u64,u64>;\nQ(match)(v) {{ Hit -> upd(a); Miss -> upd(a); }} -> joined : Q(array)<u64, cap(4)>;\nQ(arr_get)(joined, Q(0)) -> x : u64;\nQ(drop)(joined);\nemit receipt;\n",
        ground("dcc_loop_1")
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        exec_parity(&src, target, "match_cont");
    }
}
