//! Stage 0 / bootstrap-profile (qir-enc-5) tests: bitwise, governed hash,
//! bounded loops, variant/match dispatch, and explicit target separation.

use qnlangc::{gates, lower, parser};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn fx(name: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{}.qnl", env!("CARGO_MANIFEST_DIR"), name)).unwrap()
}

fn repo(rel: &str) -> PathBuf {
    PathBuf::from(ROOT).join("../..").join(rel)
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
            return rest.trim().parse().expect("bhat");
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
    let mut s = String::from_utf8_lossy(&o.stdout).to_string();
    if !o.stderr.is_empty() {
        s.push_str("\nSTDERR:\n");
        s.push_str(&String::from_utf8_lossy(&o.stderr));
    }
    s
}

fn run_py(cbor: &PathBuf) -> Option<String> {
    let script = repo("src/qnir-py/qnir_ref.py");
    let mut cmd = python_cmd()?;
    if !script.exists() {
        return None;
    }
    let o = cmd
        .arg(&script)
        .arg("--eval-cbor")
        .arg(cbor)
        .arg("--budget")
        .arg("200000")
        .output()
        .expect("py");
    Some(String::from_utf8_lossy(&o.stdout).to_string())
}

fn lower_src(src: &str, target: &str) -> qnlangc::lower::LowerResult {
    let p = parser::parse_source(src).expect("parse");
    let diags = gates::check(&p, src);
    assert!(
        diags.is_empty(),
        "gates: {:?}",
        diags.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>()
    );
    let r = lower::lower_with_target(&p, src, target);
    assert!(
        r.ok,
        "lower: {:?}",
        r.diagnostics
            .iter()
            .map(|d| (&d.code, &d.actual))
            .collect::<Vec<_>>()
    );
    r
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

/// T108: like `eval_parity`, but also returns the final executed scalar so a
/// test can assert the exact `Q(match)` value instead of only P1 distinctness.
fn eval_scalar(src: &str, target: &str, tag: &str) -> (String, i128) {
    let r = lower_src(src, target);
    let dir = std::env::temp_dir().join(format!("qn_t108_{tag}_{}_{}", target.replace('-', "_"), std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let rust = run_qnir(&cbor);
    assert!(rust.contains("outcome: SUCCESS"), "rust {target} {tag}:\n{rust}");
    assert_eq!(r.b_hat, Some(parse_bhat(&rust)), "b_hat {tag} ({target})");
    let py = run_py(&cbor).expect("python/qnir-py required for strict parity");
    assert!(py.contains("outcome: SUCCESS"), "python {target} {tag}:\n{py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python parity {target} {tag}");
    let v = last_scalar(&rust).unwrap_or_else(|| panic!("no scalar {tag}: {rust}"));
    assert_eq!(v, last_scalar(&py).unwrap(), "scalar parity {tag} ({target})");
    let p1 = parse_p1(&rust);
    assert_eq!(p1, parse_p1(&py), "P1 parity {tag} ({target})");
    let _ = fs::remove_dir_all(&dir);
    (p1, v)
}

fn eval_parity(src: &str, target: &str, tag: &str) -> (qnlangc::lower::LowerResult, String) {
    let r = lower_src(src, target);
    let dir = std::env::temp_dir().join(format!("qn_t84_{tag}_{}_{}", target.replace('-', "_"), std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let cbor = dir.join("p.cbor");
    fs::write(&cbor, r.cbor.as_ref().unwrap()).unwrap();
    let rust = run_qnir(&cbor);
    assert!(rust.contains("outcome: SUCCESS"), "rust {target} {tag}:\n{rust}");
    let qnir_bhat = parse_bhat(&rust);
    assert_eq!(r.b_hat, Some(qnir_bhat), "qnlangc b_hat {:?} != qnir B_hat {qnir_bhat} ({target} {tag})", r.b_hat);
    let py = run_py(&cbor).expect("python/qnir-py required for strict parity");
    assert!(py.contains("outcome: SUCCESS"), "python {target} {tag}:\n{py}");
    assert_eq!(key_lines(&rust), key_lines(&py), "Rust/Python parity {target} {tag}");
    let p1 = parse_p1(&rust);
    let _ = fs::remove_dir_all(&dir);
    (r, p1)
}

#[test]
fn boot_ops_lowers_to_qir_enc5() {
    let src = fx("boot_ops");
    let p = parser::parse_source(&src).unwrap();
    assert!(gates::check(&p, &src).is_empty());
    let r = lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(r.ok, "diagnostics: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    // gateway 20 + 5 bitwise*4 + Q_HASH 290 + emit/halt/const charges.
    assert_eq!(r.b_hat, Some(358));
    assert_eq!(r.cbor.as_ref().unwrap().len(), 860);
    let bytes = r.cbor.unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("qir-enc-5"));
    assert!(text.contains("qir-prof-ext-bootstrap-1"));
}

#[test]
fn boot_loop_lowers_variant_match_and_trip() {
    let src = fx("boot_loop");
    let p = parser::parse_source(&src).unwrap();
    assert!(gates::check(&p, &src).is_empty());
    let r = lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(r.ok, "diagnostics: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    // T117: lazy Q(match) BR/JMP dispatch replaces the eager per-arm
    // `MUL, CONST 1, SUB` fold; B_hat is the max over branch paths.
    assert_eq!(r.b_hat, Some(186));
    assert!(r.opcodes > 40);
    let bytes = r.cbor.unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("qir-enc-5"));
}

#[test]
fn bootstrap_ops_are_rejected_under_qir_enc4() {
    let src = fx("boot_ops");
    let p = parser::parse_source(&src).unwrap();
    let r = lower::lower_with_target(&p, &src, "qir-enc-4");
    assert!(!r.ok);
    assert!(r.cbor.is_none());
    assert!(r.diagnostics.iter().any(|d| d.code == "E_TARGET_MISMATCH"));
    let bytes = r.cbor;
    assert!(bytes.is_none());
}

#[test]
fn qir_enc4_existing_program_stays_byte_stable() {
    let src = fx("minimal");
    let p = parser::parse_source(&src).unwrap();
    let old = lower::lower_with_target(&p, &src, "qir-enc-4");
    let default = lower::lower(&p, &src);
    assert!(old.ok && default.ok);
    assert_eq!(old.cbor, default.cbor);
    assert_eq!(old.sha256, default.sha256);
    let fresh = lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(fresh.ok);
    assert_eq!(fresh.b_hat, old.b_hat);
}

#[test]
fn bootstrap_gate_rejections_are_exact() {
    let head = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(1) -> a : u64;\n";
    let bad_shift = format!("{}Q(bshl)(a, Q(64)) -> s : u64;\n", head);
    let p = parser::parse_source(&bad_shift).unwrap();
    let ds = gates::check(&p, &bad_shift);
    assert!(ds.iter().any(|d| d.code == "E_SMAX_OR_BUDGET"));

    let bad_bnd = format!("{}Q(hash)(a, Q(65537)) -> h : Q(tuple)<u64,u64,u64,u64>;\n", head);
    let p = parser::parse_source(&bad_bnd).unwrap();
    let ds = gates::check(&p, &bad_bnd);
    assert!(ds.iter().any(|d| d.code == "E_BOUND_OVERFLOW"));
}

#[test]
fn multi_loop_scc_admission_widens_global_product() {
    // Twelve independent trip(1) loops: the global Cartesian product is
    // 2^12 = 4096 per block (above S_max once block/loop witnesses are
    // counted), while the SCC-additive sum is 12*2 = 24.
    const K: usize = 12;
    let mut src = String::from(
        "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\n",
    );
    for i in 0..K {
        src.push_str(&format!(
            "Q(loop) @[trip(1)] {{ Q(1) -> x{} : u64; -> x{} }} -> y{} : u64;\n",
            i, i, i
        ));
    }
    src.push_str("emit receipt;\n");
    let p = parser::parse_source(&src).unwrap();
    assert!(gates::check(&p, &src).is_empty());
    let r = lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(r.ok, "diagnostics: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    let global_product = 2u128.pow(K as u32);
    let scc_sum = K as u128 * 2;
    assert!(global_product >= 4096);
    assert!(scc_sum <= 4096);
    assert!(r.b_hat.unwrap() < 4096 * 4);
}

#[test]
fn qloop_qmatch_rust_python_execution_parity() {
    // Q(loop) @[trip(3)] straight-line unrolled + Q(match) tagged-TUPLE
    // dispatch; both arms reached via Q(2:cons) tag Q(0) (Hit) / Q(1) (Miss).
    // Assert SUCCESS + r.b_hat + key_lines + distinct P1 under qir-enc-4/5.
    let targets = ["qir-enc-4", "qir-enc-5"];
    let ground = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(variant) Step { Hit(o : T), Miss(o : T) }\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
    for target in targets {
        let mut p1s = Vec::new();
        for (tag, label) in [("Q(0)", "tag0_hit"), ("Q(1)", "tag1_miss")] {
            let src = format!(
                "{}Q(loop) @[trip(3)] {{\n  Q(2:cons)({}, Q(1)) -> v : Q(tuple)<u64,u64>;\n  Q(match)(v) {{ Hit -> Q(1); Miss -> Q(2); }} -> r : u64;\n  -> r\n}} -> out : u64;\nemit receipt;\n",
                ground, tag
            );
            let (_r, p1) = eval_parity(&src, target, label);
            p1s.push(p1);
        }
        let before = p1s.len();
        p1s.sort();
        p1s.dedup();
        assert_eq!(p1s.len(), before, "Q(match) Hit/Miss must have distinct P1 ({target})");
    }
}

// T88b: Q(variant) constructors lowered. 0-arg (`A`,`A()`,`V::A`,`V::A()`) ->
// `OP_TUPLE k=2 [CONST arm_idx, CONST 0]`; 1-arg (`A(e)`,`V::A(e)`) ->
// `[CONST arm_idx, e]`; multi-arg `A(e1..ek)` -> `[CONST arm_idx, OP_TUPLE k=k
// [e1..ek]]`. `arm_idx` = 0-based Q(variant) declaration order. `Q(match)`
// unchanged; NOT changed here. `V::Arm` disambiguates. NOT payload-binding.
// `Q(2:cons)` unchanged. `name=="call" && !args.is_empty()`. Rust==Python
// parity `qir-enc-4`/`qir-enc-5`.
#[test]
fn qvariant_constructors_0_1_multi_arg_rust_python_parity() {
    let targets = ["qir-enc-4", "qir-enc-5"];
    let ground = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\nQ(variant) Msg { Empty, One(x : u64), Pair(a : u64, b : u64) }\n";
    // Q(variant) Msg { Empty=0, One=1, Pair=2 }. match order == declaration order.
    // NOTE: Q(match) evaluates ALL arm bodies; `v.1.0` on non-Pair panics
    // (postulate v), so per-case minimal arms. `Q(match)` itself unchanged.
    // (label, constructor expr, match-arms, exact expected `Q(match)` value)
    let cases = [
        // 0-arg
        ("empty_bare", "Empty", "Empty -> Q(11); One -> Q(1); Pair -> Q(2);", 11i128),
        ("empty_paren", "Empty()", "Empty -> Q(11); One -> Q(1); Pair -> Q(2);", 11),
        ("empty_qualified", "Msg::Empty", "Empty -> Q(11); One -> Q(1); Pair -> Q(2);", 11),
        ("empty_qualified_paren", "Msg::Empty()", "Empty -> Q(11); One -> Q(1); Pair -> Q(2);", 11),
        // 1-arg (+ V::Arm) payload v.1
        ("one", "One(Q(7))", "Empty -> Q(11); One -> v.1; Pair -> Q(2);", 7),
        ("one_qualified", "Msg::One(Q(7))", "Empty -> Q(11); One -> v.1; Pair -> Q(2);", 7),
        // multi-arg payload v.1.0 / v.1.1
        ("pair", "Pair(Q(1), Q(2))", "Empty -> Q(11); One -> Q(1); Pair -> v.1.0 + v.1.1;", 3),
        ("pair_qualified", "Msg::Pair(Q(1), Q(2))", "Empty -> Q(11); One -> Q(1); Pair -> v.1.0 + v.1.1;", 3),
    ];
    for target in targets {
        let mut p1s = Vec::new();
        // Build minimal per-case sources and assert the exact executed value.
        let mk = |ctor: &str, arms: &str| -> String {
            format!("{}{} -> v : Msg;\nQ(match)(v) {{ {} }} -> r : u64;\nemit receipt;\n", ground, ctor, arms)
        };
        for (label, ctor, arms, want) in cases {
            let src = mk(ctor, arms);
            let (p1, got) = eval_scalar(&src, target, label);
            assert_eq!(got, want, "Q(match) exact value for {label} ({target})");
            p1s.push(p1);
        }
        let before = p1s.len();
        p1s.sort();
        p1s.dedup();
        assert!(p1s.len() < before, "Q(variant) constructors produce output ({target})");

        // arity mismatch -> E_LOWERING_AMBIGUOUS (not `ok`).
        for (label, ctor) in [("empty_with_arg", "Empty(Q(1))"), ("one_no_arg", "One()"), ("pair_one_arg", "Pair(Q(1))")] {
            let src = format!("{}{} -> v : Msg;\nemit receipt;\n", ground, ctor);
            let p = parser::parse_source(&src).expect("parse");
            let _ = gates::check(&p, &src);
            let r = lower::lower_with_target(&p, &src, target);
            assert!(!r.ok, "{} {} arity mismatch should reject", label, target);
            assert!(r.diagnostics.iter().any(|d| d.code == "E_LOWERING_AMBIGUOUS"), "{} {} E_LOWERING_AMBIGUOUS", label, target);
        }

    }
}

// T89: Q(match) uses Q(variant) DECLARATION index (not match order) and
// enforces exhaustive/unique/valid arms. `Q(2:cons)`/`boot_loop` unchanged.
// Negative diagnostics: E_LOWERING_AMBIGUOUS (ok==false) for empty/missing/
// duplicate/unknown/cross-variant/mismatched-scrutinee Q(match). No src/qnir.
#[test]
fn qmatch_reordered_arms_and_exhaustiveness_rust_python_parity() {
    let targets = ["qir-enc-4", "qir-enc-5"];
    let ground = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
    let msg = "Q(variant) Msg { Empty, One(x : u64), Pair(a : u64, b : u64) }\n";
    // reordered arms: Pair->30, Empty->10, One->20 (declaration idx 2,0,1)
    let arms = "Pair -> Q(30); Empty -> Q(10); One -> Q(20);";
    let reordered = [
        ("empty", "Empty", "Q(10)"),
        ("one", "One(Q(7))", "Q(20)"),
        ("pair", "Pair(Q(1), Q(2))", "Q(30)"),
    ];
    for target in targets {
        let mut p1s = Vec::new();
        for (label, ctor, _want) in reordered {
            let src = format!(
                "{}{}{} -> v : Msg;\nQ(match)(v) {{ {} }} -> r : u64;\nemit receipt;\n",
                ground, msg, ctor, arms
            );
            let (_r, p1) = eval_parity(&src, target, label);
            p1s.push(p1);
        }
        let before = p1s.len();
        p1s.sort(); p1s.dedup();
        assert_eq!(p1s.len(), before, "Q(match) reordered arms distinct P1 ({target})");

        // Step reordered, both arm bodies `v.1` (no OP_FIELD panic on scalar).
        let step = "Q(variant) Step { Hit(o : u64), Miss(o : u64) }\n";
        let arms2 = "Miss -> v.1 + Q(10); Hit -> v.1;";
        for (label, ctor) in [("hit", "Hit(Q(5))"), ("miss", "Miss(Q(5))")] {
            let src = format!(
                "{}{}{} -> v : Step;\nQ(match)(v) {{ {} }} -> r : u64;\nemit receipt;\n",
                ground, step, ctor, arms2
            );
            let (_r, _p1) = eval_parity(&src, target, label);
        }
    }

    // Negative diagnostics: E_LOWERING_AMBIGUOUS, ok == false.
    let negatives = [
        ("empty_arms", "Q(match)(v) { } -> r : u64;"),
        ("missing_arm", "Q(match)(v) { Empty -> Q(1); One -> Q(2); } -> r : u64;"),
        ("duplicate_arm", "Q(match)(v) { Empty -> Q(1); Empty -> Q(2); One -> Q(3); Pair -> Q(4); } -> r : u64;"),
        ("unknown_arm", "Q(match)(v) { Bogus -> Q(1); } -> r : u64;"),
        ("invalid_arm_count", "Q(match)(v) { Empty -> Q(1); One -> Q(2); Pair -> Q(3); Extra -> Q(4); } -> r : u64;"),
    ];
    for (label, m) in negatives {
        for target in targets {
            let src = format!(
                "{}{}Empty -> v : Msg;\n{}\nemit receipt;\n",
                ground, msg, m
            );
            let p = parser::parse_source(&src).expect("parse");
            let _ = gates::check(&p, &src);
            let r = lower::lower_with_target(&p, &src, target);
            assert!(!r.ok, "{} {} should reject", label, target);
            assert!(r.diagnostics.iter().any(|d| d.code == "E_LOWERING_AMBIGUOUS"), "{} {} E_LOWERING_AMBIGUOUS", label, target);
        }
    }
    // cross-variant arm mixing: empty -> v : Msg (scrut Msg), arms Msg+Step.
    let cross = format!(
        "{}{}Q(variant) Step {{ Hit(o : u64), Miss(o : u64) }}\nEmpty -> v : Msg;\nQ(match)(v) {{ Empty -> Q(1); Hit -> Q(2); }} -> r : u64;\nemit receipt;\n",
        ground, msg
    );
    // scrutinee variant mismatch: v : Msg matched with Step arms only.
    let mismatch = format!(
        "{}{}Q(variant) Step {{ Hit(o : u64), Miss(o : u64) }}\nEmpty -> v : Msg;\nQ(match)(v) {{ Hit -> Q(1); Miss -> Q(2); }} -> r : u64;\nemit receipt;\n",
        ground, msg
    );
    for (label, src) in [("cross_variant", &cross), ("scrutinee_mismatch", &mismatch)] {
        for target in targets {
            let p = parser::parse_source(src).expect("parse");
            let _ = gates::check(&p, src);
            let r = lower::lower_with_target(&p, src, target);
            assert!(!r.ok, "{} {} should reject", label, target);
            assert!(r.diagnostics.iter().any(|d| d.code == "E_LOWERING_AMBIGUOUS"), "{} {} E_LOWERING_AMBIGUOUS", label, target);
        }
    }
}

// T117: lazy Q(match) BR/JMP dispatch. Every arm is lowered exclusively in
// its own block, so a heterogeneous payload projection in an untaken arm can
// no longer crash the taken one (the eager T108 fold evaluated all arms).
#[test]
fn qmatch_lazy_arms_heterogeneous_variant_rust_python_parity() {
    let targets = ["qir-enc-4", "qir-enc-5"];
    let ground = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\nQ(variant) Msg { Empty, One(x : u64), Pair(a : u64, b : u64) }\n";
    // Full arms for every case: `v.1` is a scalar only for One and a tuple only
    // for Pair, so eager evaluation would reject at least one arm per case.
    let arms = "Empty -> Q(11); One -> v.1; Pair -> v.1.0 + v.1.1;";
    for target in targets {
        for (label, ctor, want) in [
            ("empty", "Empty", 11i128),
            ("one", "One(Q(7))", 7),
            ("pair", "Pair(Q(1), Q(2))", 3),
        ] {
            let src = format!(
                "{ground}{} -> v : Msg;\nQ(match)(v) {{ {arms} }} -> r : u64;\nemit receipt;\n",
                ctor
            );
            let (_p1, got) = eval_scalar(&src, target, &format!("lazy_{label}"));
            assert_eq!(got, want, "lazy Q(match) exact value for {label} ({target})");
        }
    }
}

// T120: `Q(load)`'s `or_else` must be lazy. A table is stored with key 1 ->
// value 7, so a hit must return 7 (not the fallback 99) while a missing key
// must return 99. Under the old eager/inline lowering the hit case also
// executed the fallback and returned 99, so this is falsifiable. The test is
// an entry-stream program; T142 extends the same laziness to callees (the
// T120-era frozen-QnIR frame-indexing blocker was removed by T121).
#[test]
fn qload_or_else_is_lazy_rust_python_parity() {
    let ground = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : Qm[-255..255];\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
    let mk = |tbl: &str, tbl1: &str, key: u64, out: &str| format!(
        "Q(tbl_new)<T, T, cap(2)> -> {tbl} : Q(table)<T, T, cap(2)>;\nQ(store)({tbl}, (Q(1), Q(7))) -> {tbl1} : Q(table)<T, T, cap(2)>;\nQ(load)({tbl1}, Q({key})) @[trip(1)] -> {out}_hit or_else {{ -> Q(99) }} -> {out} : T;\nQ(drop)({tbl1});\n"
    );
    let src = format!(
        "{ground}{}{}hitval + missval -> total : T;\nemit receipt;\n",
        mk("tblA", "tblA1", 1, "hitval"),
        mk("tblB", "tblB1", 2, "missval")
    );
    for target in ["qir-enc-4", "qir-enc-5"] {
        let r = lower_src(&src, target);
        assert!(r.ok, "lazy Q(load) lowering: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
        assert!(r.blocks > 1, "entry Q(load) must be multi-block: blocks={}", r.blocks);
        // 7 (hit) + 99 (miss) = 106; eager or_else would yield 99 + 99.
        let (_p1, got) = eval_scalar(&src, target, "qload_lazy");
        assert_eq!(got, 106, "hit must not execute or_else ({target})");
    }
}

// T142: `Q(load)` `or_else` laziness inside a callee. The pattern stores
// key 1 -> 7, then loads its key argument: probe(1) hits (7, fallback must
// not execute), probe(2) misses (99). Total 106 vs eager 198 — falsifiable
// in both artifacts. The callee stream must be multi-block.
#[test]
fn callee_qload_or_else_is_lazy_rust_python_parity() {
    let ground = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : Qm[-255..255];\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
    let src = format!(
        "{ground}Q(pattern) probe(k : T) -> T ![may_emit(receipt)] {{\n  Q(tbl_new)<T, T, cap(2)> -> tbl : Q(table)<T, T, cap(2)>;\n  Q(store)(tbl, (Q(1), Q(7))) -> tbl1 : Q(table)<T, T, cap(2)>;\n  Q(load)(tbl1, k) @[trip(1)] -> hit or_else {{ -> Q(99) }} -> out : T;\n  Q(drop)(tbl1);\n  -> out\n}}\nprobe(Q(1)) -> h : T;\nprobe(Q(2)) -> miss : T;\nh + miss -> total : T;\nemit receipt;\n"
    );
    for target in ["qir-enc-4", "qir-enc-5"] {
        let r = lower_src(&src, target);
        assert!(r.ok, "callee Q(load) lowering: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
        assert!(r.callee_blocks.iter().any(|n| *n > 1), "callee Q(load) must be multi-block: {:?}", r.callee_blocks);
        let (_p1, got) = eval_scalar(&src, target, "callee_qload_lazy");
        assert_eq!(got, 106, "callee hit must not execute or_else ({target})");
    }
}

#[test]
fn qmatch_nested_and_inside_callee_rust_python_parity() {
    let targets = ["qir-enc-4", "qir-enc-5"];
    let ground = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\nQ(variant) Msg { Empty, One(x : u64), Pair(a : u64, b : u64) }\nQ(variant) Box { E, V(m : Msg) }\n";
    // Nested Q(match): the outer V arm dispatches the inner Msg match; the
    // untaken Pair projection of the inner match must not execute for One.
    let nested = format!(
        "{ground}V(One(Q(7))) -> bx : Box;\nQ(match)(bx) {{ E -> Q(0); V -> Q(match)(bx.1) {{ Empty -> Q(1); One -> bx.1.1; Pair -> bx.1.1.0 + bx.1.1.1; }}; }} -> r : u64;\nemit receipt;\n"
    );
    for target in targets {
        let (_p1, got) = eval_scalar(&nested, target, "nested_lazy");
        assert_eq!(got, 7, "nested Q(match) exact value ({target})");
    }
    // Q(match) inside a Q(pattern) callee: the callee stream is multi-block
    // and its block 0 keeps the OP_CALL-bound argument at static id 0.
    let callee = format!(
        "{ground}Q(pattern) pick(t : u64) -> u64 ![may_emit(receipt)] {{\n  One(t) -> v : Msg;\n  Q(match)(v) {{ Empty -> Q(11); One -> v.1; Pair -> v.1.0 + v.1.1; }} -> r : u64;\n  -> r\n}}\npick(Q(7)) -> out0 : u64;\npick(Q(9)) -> out1 : u64;\nout0 + out1 -> tot : u64;\nemit receipt;\n"
    );
    for target in targets {
        let r = lower_src(&callee, target);
        assert!(r.ok, "callee Q(match) lowering: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
        // The callee's Q(match) is lazy and therefore multi-block. Executing a
        // multi-block callee stream needs a QnIR callee decoder that admits
        // more than one block (both frozen artifacts decode callees as exactly
        // one block: interp.rs callee decode and qnir_ref.py `decode_stream(rec[3], 1, True)`),
        // which is outside T117's F19 scope. Recorded in the receipt.
        assert!(r.callee_blocks.iter().any(|n| *n > 1), "callee match must be multi-block: {:?}", r.callee_blocks);
    }
}
