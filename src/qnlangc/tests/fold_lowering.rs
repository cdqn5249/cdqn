//! T140: `Q(fold)` multi-block BR/JMP lowering under `trip_ceiling > 1`
//! (`dcc_loop_1`), mirroring the T139 `Q(loop)` shape. Trip-1 profiles keep
//! the legacy unrolled fold bit-for-bit (asserted by the control case in
//! the Gate-14 test and by the unchanged existing fold suites).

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
    let dir = std::env::temp_dir().join(format!("qnlangc-t140-{}-{}", label, std::process::id()));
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

/// cap(8) array holding 10, 20, 30, 40, 50 (appended in order).
const ARR8: &str = "Q(arr_new)<u64, cap(8)> -> a : Q(array)<u64, cap(8)>;\n\
Q(store)(a, Q(10)) -> a1 : Q(array)<u64, cap(8)>;\n\
Q(store)(a1, Q(20)) -> a2 : Q(array)<u64, cap(8)>;\n\
Q(store)(a2, Q(30)) -> a3 : Q(array)<u64, cap(8)>;\n\
Q(store)(a3, Q(40)) -> a4 : Q(array)<u64, cap(8)>;\n\
Q(store)(a4, Q(50)) -> a5 : Q(array)<u64, cap(8)>;\n";

fn fold_sum_src(range: &str) -> String {
    format!(
        "{}{}Q(fold) a5 over {} init(Q(0)) as (acc, i) {{\n  Q(arr_get)(a5, i) -> v : u64;\n  acc + v -> s : u64;\n  -> s\n}} -> total : u64;\ntotal + Q(0) -> r : u64;\nQ(drop)(a5);\nemit receipt;\n",
        ground("dcc_loop_1"),
        ARR8,
        range
    )
}

#[test]
fn fold_exclusive_inclusive_and_trip8_multiblock_parity() {
    // Exclusive [0..<4]: i = 0,1,2,3 -> 10+20+30+40 = 100.
    // Inclusive [1..4]: i = 1,2,3,4 -> 20+30+40+50 = 140.
    for (range, expect) in [("[Q(0)..<Q(4)]", 100i128), ("[Q(1)..Q(4)]", 140)] {
        let src = fold_sum_src(range);
        for target in ["qir-enc-5", "qir-enc-4"] {
            let r = lower_ok(&src, target);
            assert!(r.blocks > 1, "fold {range} under {target} must emit multi-block CFG, blocks={}", r.blocks);
            let rust = exec_parity(&src, target, "foldsum");
            assert_eq!(last_scalar(&rust), Some(expect), "fold {range} result under {target}");
        }
    }

    // Ceiling-width exclusive range [0..<8] over a cap(8) array of 1..=8.
    let mut arr = String::from("Q(arr_new)<u64, cap(8)> -> b : Q(array)<u64, cap(8)>;\n");
    let mut prev = "b".to_string();
    for k in 1..=8u64 {
        let next = format!("b{}", k);
        arr.push_str(&format!("Q(store)({}, Q({})) -> {} : Q(array)<u64, cap(8)>;\n", prev, k, next));
        prev = next;
    }
    let src8 = format!(
        "{}{}Q(fold) {} over [Q(0)..<Q(8)] init(Q(0)) as (acc, i) {{\n  Q(arr_get)({}, i) -> v : u64;\n  acc + v -> s : u64;\n  -> s\n}} -> total : u64;\ntotal + Q(0) -> r : u64;\nQ(drop)({});\nemit receipt;\n",
        ground("dcc_loop_1"),
        arr,
        prev,
        prev,
        prev
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        let r = lower_ok(&src8, target);
        assert!(r.blocks > 1, "trip-8 fold under {target} must be multi-block");
        let rust = exec_parity(&src8, target, "fold8");
        assert_eq!(last_scalar(&rust), Some(36), "1+..+8 under {target}");
    }

    // Pure arithmetic accumulator (no ARR_GET in body).
    let arith = format!(
        "{}{}Q(fold) a5 over [Q(0)..<Q(4)] init(Q(0)) as (acc, i) {{ -> acc + Q(1) }} -> total : u64;\ntotal + Q(0) -> r : u64;\nQ(drop)(a5);\nemit receipt;\n",
        ground("dcc_loop_1"),
        ARR8
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        let rust = exec_parity(&arith, target, "arith");
        assert_eq!(last_scalar(&rust), Some(4), "arithmetic accumulator under {target}");
    }

    // Dynamic endpoints: lo/hi evaluated in the preheader.
    let dyn_src = format!(
        "{}Q(1) -> lo : u64;\nQ(4) -> hi : u64;\n{}Q(fold) a5 over [lo..<hi] init(Q(0)) as (acc, i) {{\n  Q(arr_get)(a5, i) -> v : u64;\n  acc + v -> s : u64;\n  -> s\n}} -> total : u64;\ntotal + Q(0) -> r : u64;\nQ(drop)(a5);\nemit receipt;\n",
        ground("dcc_loop_1"),
        ARR8
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        let rust = exec_parity(&dyn_src, target, "dyn");
        assert_eq!(last_scalar(&rust), Some(90), "dynamic [1..<4]=20+30+40 under {target}");
    }
}

#[test]
fn fold_in_callee_multiblock_parity() {
    // Containers cannot cross OP_CALL (T56 gate), so the callee builds
    // its own array, folds over it internally, drops it, and returns a
    // scalar.
    let src = format!(
        "{}Q(pattern) worker(k : u64) -> u64 ![may_emit(receipt)] {{\n  Q(arr_new)<u64, cap(8)> -> a : Q(array)<u64, cap(8)>;\n  Q(store)(a, Q(10)) -> a1 : Q(array)<u64, cap(8)>;\n  Q(store)(a1, Q(20)) -> a2 : Q(array)<u64, cap(8)>;\n  Q(store)(a2, Q(30)) -> a3 : Q(array)<u64, cap(8)>;\n  Q(fold) a3 over [Q(0)..<Q(3)] init(k) as (acc, i) {{\n    Q(arr_get)(a3, i) -> v : u64;\n    acc + v -> s : u64;\n    -> s\n  }} -> total : u64;\n  Q(drop)(a3);\n  -> total\n}}\nworker(Q(1)) -> r : u64;\nr + Q(0) -> out : u64;\nemit receipt;\n",
        ground("dcc_loop_1")
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        let rust = exec_parity(&src, target, "callee_fold");
        assert_eq!(last_scalar(&rust), Some(61), "callee fold init=1 +10+20+30 under {target}");
    }
}

#[test]
fn fold_empty_range_returns_init() {
    for (range, init) in [("[Q(3)..<Q(3)]", 7i128), ("[Q(4)..Q(2)]", 9)] {
        let src = format!(
            "{}{}Q(fold) a5 over {} init(Q({})) as (acc, i) {{\n  Q(arr_get)(a5, i) -> v : u64;\n  acc + v -> s : u64;\n  -> s\n}} -> total : u64;\ntotal + Q(0) -> r : u64;\nQ(drop)(a5);\nemit receipt;\n",
            ground("dcc_loop_1"),
            ARR8,
            range,
            init
        );
        for target in ["qir-enc-5", "qir-enc-4"] {
            let rust = exec_parity(&src, target, "empty");
            assert_eq!(last_scalar(&rust), Some(init), "empty {range} returns init under {target}");
        }
    }
}

#[test]
fn fold_exceeding_trip_ceiling_rejected_no_envelope() {
    for range in ["[Q(0)..<Q(9)]", "[Q(0)..Q(8)]"] {
        let src = fold_sum_src(range);
        let p = parser::parse_source(&src).expect("parse");
        let ds = gates::check_with_target(&p, &src, "qir-enc-5");
        assert!(
            ds.iter().any(|d| d.code == "E_SMAX_OR_BUDGET"),
            "fold {range} (9 iterations) > trip_ceiling=8 must reject at Gate 14, got: {:?}",
            ds.iter().map(|d| &d.code).collect::<Vec<_>>()
        );

        let dir = std::env::temp_dir().join(format!("qnlangc-t140-rej-{}", std::process::id()));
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
        assert!(!out.status.success(), "CLI must reject fold {range} under dcc_loop_1");
        assert!(!cbor.exists(), "no envelope may be written for a Gate-14-rejected fold");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // Control: the same 9-iteration range under trip-1 profile `d` keeps
    // the legacy unrolled path (no count, no ceiling rejection).
    let legacy = fold_sum_src("[Q(0)..<Q(9)]").replace("Q(dcc) dcc_loop_1;", "Q(dcc) d;");
    let p = parser::parse_source(&legacy).expect("parse");
    let ds = gates::check_with_target(&p, &legacy, "qir-enc-5");
    assert!(ds.is_empty(), "trip-1 legacy fold must be admitted unchanged: {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());
}

// T144: nested Q(fold) inside Q(fold) (inner fold as a body Bind value,
// carrying the outer acc as its init) and a nested Q(loop) inside a
// Q(fold) body (loop rebound accumulator). Pre-T144 the fold latch edges
// were attributed to the header block, undercounting nested B_hat.
#[test]
fn nested_fold_and_mixed_loop_fold_parity() {
    // Inner fold sums a5[0..3] into init(acc): outer iter1 0->60,
    // iter2 60->120.
    let nested = format!(
        "{}{}Q(fold) a5 over [Q(0)..<Q(2)] init(Q(0)) as (acc, i) {{\n  Q(fold) a5 over [Q(0)..<Q(3)] init(acc) as (acc2, j) {{\n    Q(arr_get)(a5, j) -> v : u64;\n    acc2 + v -> s : u64;\n    -> s\n  }} -> inner : u64;\n  -> inner\n}} -> total : u64;\ntotal + Q(0) -> r : u64;\nQ(drop)(a5);\nemit receipt;\n",
        ground("dcc_loop_1"),
        ARR8
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        let r = lower_ok(&nested, target);
        assert!(r.blocks > 1, "nested fold under {target} must be multi-block");
        let rust = exec_parity(&nested, target, "nested_fold");
        assert_eq!(last_scalar(&rust), Some(120), "nested fold result under {target}");
    }

    // Loop inside fold body: the loop body rebinds the fold binder acc
    // itself (loop-carried), three increments per fold iteration:
    // 0 -> 3 -> 6.
    let mixed = format!(
        "{}{}Q(fold) a5 over [Q(0)..<Q(2)] init(Q(0)) as (acc, i) {{\n  Q(loop) @[trip(3)] {{\n    acc + Q(1) -> acc : u64;\n    -> acc\n  }} -> inner : u64;\n  -> inner\n}} -> total : u64;\ntotal + Q(0) -> r : u64;\nQ(drop)(a5);\nemit receipt;\n",
        ground("dcc_loop_1"),
        ARR8
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        let rust = exec_parity(&mixed, target, "fold_loop");
        assert_eq!(last_scalar(&rust), Some(6), "loop-in-fold result under {target}");
    }

    // Fold inside loop body: loop-carried x threaded through fold init.
    let fold_in_loop = format!(
        "{}{}Q(0) -> x : u64;\nQ(loop) @[trip(2)] {{\n  Q(fold) a5 over [Q(0)..<Q(3)] init(x) as (acc, i) {{\n    Q(arr_get)(a5, i) -> v : u64;\n    acc + v -> s : u64;\n    -> s\n  }} -> nx : u64;\n  nx -> x : u64;\n  -> x\n}} -> out : u64;\nout + Q(0) -> r : u64;\nQ(drop)(a5);\nemit receipt;\n",
        ground("dcc_loop_1"),
        ARR8
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        let rust = exec_parity(&fold_in_loop, target, "loop_fold");
        assert_eq!(last_scalar(&rust), Some(120), "fold-in-loop result under {target}");
    }
}

// T191: Q(fold) BR path with a container accumulator under dcc_loop_1.
// Header/join block args declare rtag=2 sigs; the folded version is
// live after the loop (arr_get reads element 2 written at i=2).
#[test]
fn fold_container_accumulator_br_parity() {
    let src = format!(
        "{}Q(arr_new)<u64, cap(4)> -> a : Q(array)<u64, cap(4)>;\nQ(fold) a over [Q(0)..<Q(3)] init(Q(arr_new)<u64, cap(4)>) as (acc, i) {{\n  -> Q(arr_set)(acc, i, i)\n}} -> toks : Q(array)<u64, cap(4)>;\nQ(arr_get)(toks, Q(2)) -> x : u64;\nQ(drop)(a);\nQ(drop)(toks);\nemit receipt;\n",
        ground("dcc_loop_1")
    );
    for target in ["qir-enc-5", "qir-enc-4"] {
        let r = lower_ok(&src, target);
        assert!(r.blocks > 1, "BR fold {target} must emit multi-block CFG, blocks={}", r.blocks);
        exec_parity(&src, target, "fold_cont_acc");
    }
}
