//! T194: repair the existing `~`, unary `-`, `&&`, `||`, and `div_euc` /
//! `mod_euc` EBNF stubs, and scope `Q(variant)` constructor/match-arm
//! resolution per variant so same-named arms in merged modules no longer
//! collide in the top-level SSA namespace.
//!
//! Every executable case is lowered here and run through both QnIR artifacts
//! (Rust `qnir.exe` and `qnir_ref.py`), asserting exact scalars, `B_hat`
//! parity, and key-line parity.

use qnlangc::{gates, lower, modules, parser};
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

fn exec_scalar(src: &str, target: &str, label: &str) -> i128 {
    let r = lower_ok(src, target);
    let dir = std::env::temp_dir().join(format!("qnlangc-t194-{}-{}", label, std::process::id()));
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
        assert_eq!(
            last_scalar(&rust),
            last_scalar(&py),
            "scalar parity ({label} {target})"
        );
    }
    let v = last_scalar(&rust).unwrap_or_else(|| panic!("no scalar {label}:\n{rust}"));
    let _ = std::fs::remove_dir_all(&dir);
    v
}

fn lit(v: i64) -> String {
    if v < 0 {
        format!("-Q({})", -v)
    } else {
        format!("Q({})", v)
    }
}

#[test]
fn unary_tilde_u8_and_u64_exact_values() {
    let u8src = format!("{}Q(170) -> x : u8;\n~x -> y : u8;\nemit receipt;\n", ground("d"));
    assert_eq!(exec_scalar(&u8src, "qir-enc-5", "tilde_u8"), 85);
    let u64src = format!("{}Q(0) -> x : u64;\n~x -> y : u64;\nemit receipt;\n", ground("d"));
    assert_eq!(
        exec_scalar(&u64src, "qir-enc-5", "tilde_u64"),
        u64::MAX as i128
    );
}

#[test]
fn unary_tilde_target_and_type_rejections() {
    let src = format!("{}Q(170) -> x : u8;\n~x -> y : u8;\nemit receipt;\n", ground("d"));
    let p = parser::parse_source(&src).expect("parse");
    assert!(gates::check_with_target(&p, &src, "qir-enc-4").is_empty());
    let r = lower::lower_with_target(&p, &src, "qir-enc-4");
    assert!(!r.ok, "unary ~ must require qir-enc-5");
    assert!(r.diagnostics.iter().any(|d| d.code == "E_TARGET_MISMATCH"));
    assert!(r.cbor.is_none());

    // Non-fixed-width operand (Qm) rejects statically.
    let bad = format!("{}Q(7) -> x : Qm[0..255];\n~x -> y : u8;\nemit receipt;\n", ground("d"));
    let p = parser::parse_source(&bad).expect("parse");
    let ds = gates::check_with_target(&p, &bad, "qir-enc-5");
    assert!(
        ds.iter().any(|d| d.code == "E_BOUND_OVERFLOW"),
        "gates: {:?}",
        ds.iter().map(|d| &d.code).collect::<Vec<_>>()
    );

    // An undeclared literal operand has no width; it must be bound first so
    // the static gate and the declared-width mask cannot disagree.
    let literal = format!("{}~Q(1) -> y : u8;\nemit receipt;\n", ground("d"));
    let p = parser::parse_source(&literal).expect("parse");
    let ds = gates::check_with_target(&p, &literal, "qir-enc-5");
    assert!(
        ds.iter().any(|d| d.code == "E_BOUND_OVERFLOW"),
        "literal tilde must reject: {:?}",
        ds.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
}

#[test]
fn unary_minus_on_declared_qm_bounds() {
    for (v, want) in [(7i64, -7i128), (255, -255)] {
        let src = format!(
            "{}Q(type) M : Qm[-255..255];\n{} -> x : M;\n-x -> y : M;\nemit receipt;\n",
            ground("d"),
            lit(v)
        );
        assert_eq!(exec_scalar(&src, "qir-enc-5", "unary_minus"), want);
    }
}

#[test]
fn logical_and_or_truth_tables() {
    for (a, b) in [(0i64, 0i64), (0, 1), (1, 0), (1, 1)] {
        let and_src = format!("{}{} && {} -> t : u64;\nemit receipt;\n", ground("d"), lit(a), lit(b));
        assert_eq!(
            exec_scalar(&and_src, "qir-enc-5", "and"),
            if a != 0 && b != 0 { 1 } else { 0 }
        );
        let or_src = format!("{}{} || {} -> t : u64;\nemit receipt;\n", ground("d"), lit(a), lit(b));
        assert_eq!(
            exec_scalar(&or_src, "qir-enc-5", "or"),
            if a != 0 || b != 0 { 1 } else { 0 }
        );
    }
    // Comparison results flow into the logical surface as exact booleans.
    let cmp_src = format!(
        "{}Q(1) -> p : u64;\nQ(2) -> q : u64;\n(p < q) && (q != p) -> t : u64;\nemit receipt;\n",
        ground("d")
    );
    assert_eq!(exec_scalar(&cmp_src, "qir-enc-5", "and_cmp"), 1);
}

#[test]
fn euclidean_div_mod_all_sign_combinations() {
    let head = format!(
        "{}Q(pattern) nz(d : u64) -> u64 ![may_emit(receipt), nonzero(d)] {{ -> d }}\n",
        ground("d")
    );
    // Rust/Python `DIV` truncates toward zero; the lowering adjusts both the
    // quotient and remainder to Euclidean form 0 <= r < |b|.
    let cases = [
        (7i64, 3i64, 2i128, 1i128),
        (-7, 3, -3, 2),
        (7, -3, -2, 1),
        (-7, -3, 3, 2),
        (6, 3, 2, 0),
        (-6, 3, -2, 0),
        (0, 3, 0, 0),
    ];
    for (a, b, dq, dr) in cases {
        let div = format!(
            "{}Q(div_euc)({}, {}) -> q : u64;\nemit receipt;\n",
            head,
            lit(a),
            lit(b)
        );
        assert_eq!(exec_scalar(&div, "qir-enc-5", "div_euc"), dq, "div_euc({a},{b})");
        let md = format!(
            "{}Q(mod_euc)({}, {}) -> r : u64;\nemit receipt;\n",
            head,
            lit(a),
            lit(b)
        );
        assert_eq!(exec_scalar(&md, "qir-enc-5", "mod_euc"), dr, "mod_euc({a},{b})");
        // Invariant a = b*q + r with 0 <= r < |b|.
        assert_eq!(a as i128, b as i128 * dq + dr);
        assert!(dr >= 0 && dr < (b as i128).abs());
    }
}

#[test]
fn euclidean_divisor_zero_rejected_without_proof() {
    let src = format!(
        "{}Q(div_euc)(Q(7), Q(3)) -> q : u64;\nemit receipt;\n",
        ground("d")
    );
    let p = parser::parse_source(&src).expect("parse");
    let ds = gates::check_with_target(&p, &src, "qir-enc-5");
    assert!(
        ds.iter().any(|d| d.code == "E_POSSIBLE_DIV_ZERO"),
        "gates: {:?}",
        ds.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
}

const NS: &str = "Q(variant) FSel { Hit(o : u64), Miss(o : u64) }\nQ(variant) ESsel { Hit(o : u64), Miss(o : u64) }\n";

#[test]
fn same_named_variant_arms_do_not_collide() {
    // Qualified heads dispatch each variant explicitly; the bare arms are no
    // longer merged into the top-level SSA namespace.
    let fsel = format!(
        "{}{}Q(2:cons)(Q(0), Q(7)) -> v : Q(tuple)<u64,u64>;\nQ(match)(v) {{ FSel::Hit -> Q(11); FSel::Miss -> Q(22); }} -> r : u64;\nemit receipt;\n",
        ground("d"),
        NS
    );
    assert_eq!(exec_scalar(&fsel, "qir-enc-5", "ns_fsel"), 11);
    let essel = format!(
        "{}{}Q(2:cons)(Q(1), Q(7)) -> v : Q(tuple)<u64,u64>;\nQ(match)(v) {{ ESsel::Hit -> Q(11); ESsel::Miss -> Q(22); }} -> r : u64;\nemit receipt;\n",
        ground("d"),
        NS
    );
    assert_eq!(exec_scalar(&essel, "qir-enc-5", "ns_essel"), 22);

    // Unqualified arms resolve through the scrutinee's declared variant.
    let typed = format!(
        "{}{}FSel::Hit(Q(5)) -> v : FSel;\nQ(match)(v) {{ Miss -> Q(99); Hit -> v.1; }} -> r : u64;\nemit receipt;\n",
        ground("d"),
        NS
    );
    assert_eq!(exec_scalar(&typed, "qir-enc-5", "ns_typed"), 5);

    // Without a variant-typed scrutinee an unqualified same-named arm is
    // ambiguous and fails closed at lowering.
    let ambiguous = format!(
        "{}{}Q(2:cons)(Q(0), Q(0)) -> v : Q(tuple)<u64,u64>;\nQ(match)(v) {{ Hit -> Q(1); Miss -> Q(2); }} -> r : u64;\nemit receipt;\n",
        ground("d"),
        NS
    );
    let p = parser::parse_source(&ambiguous).expect("parse");
    assert!(gates::check_with_target(&p, &ambiguous, "qir-enc-5").is_empty());
    let r = lower::lower_with_target(&p, &ambiguous, "qir-enc-5");
    assert!(!r.ok, "ambiguous unqualified arms must reject");
    assert!(r.diagnostics.iter().any(|d| d.code == "E_LOWERING_AMBIGUOUS"));
}

fn sha256_hex(data: &[u8]) -> String {
    qnlangc::sha256::hex(&qnlangc::sha256::sha256(data))
}

#[test]
fn imported_modules_with_same_named_arms_link_and_dispatch() {
    let dir = std::env::temp_dir().join(format!("qnlangc-t194-mod-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let head = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\n";
    let a = format!("{}Q(variant) FSel {{ Hit(o : u64), Miss(o : u64) }}\n", head);
    let b = format!("{}Q(variant) ESsel {{ Hit(o : u64), Miss(o : u64) }}\n", head);
    std::fs::write(dir.join("a.qnl"), &a).unwrap();
    std::fs::write(dir.join("b.qnl"), &b).unwrap();
    let pin_a = sha256_hex(&std::fs::read(dir.join("a.qnl")).unwrap());
    let pin_b = sha256_hex(&std::fs::read(dir.join("b.qnl")).unwrap());
    let main = format!(
        "{}Q(use) la : \"a.qnl\" @ sha-256:{};\nQ(use) lb : \"b.qnl\" @ sha-256:{};\nFSel::Hit(Q(5)) -> v : FSel;\nQ(match)(v) {{ FSel::Hit -> v.1; FSel::Miss -> Q(9); }} -> r1 : u64;\nESsel::Miss(Q(6)) -> w : ESsel;\nQ(match)(w) {{ ESsel::Hit -> Q(1); ESsel::Miss -> w.1; }} -> r2 : u64;\nr1 + r2 -> total : u64;\nemit receipt;\n",
        head, pin_a, pin_b
    );
    let root = dir.join("main.qnl");
    std::fs::write(&root, &main).unwrap();
    let prog = modules::load_program(&root).expect("link");
    let ds = gates::check(&prog, &main);
    assert!(
        ds.is_empty(),
        "gates: {:?}",
        ds.iter().map(|d| (&d.code, &d.short)).collect::<Vec<_>>()
    );
    let r = lower::lower_with_target(&prog, &main, "qir-enc-5");
    assert!(
        r.ok,
        "lower: {:?}",
        r.diagnostics.iter().map(|d| (&d.code, &d.actual)).collect::<Vec<_>>()
    );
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
    assert!(rust.contains("outcome: SUCCESS"), "rust:\n{rust}");
    assert_eq!(r.b_hat, Some(parse_bhat(&rust)));
    assert_eq!(last_scalar(&rust), Some(11), "r1 + r2 = 5 + 6");
    let _ = std::fs::remove_dir_all(&dir);
}
