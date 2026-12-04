//! T45: Q(2:split) lowering + tuple .0/.1 projection (existing QnIR substrate).
//! T78: Rust==Python execution parity closure for Q(2:split) T/F, .0/.1, and
//! chained .0.1/.1.0 projections under qir-enc-4 and qir-enc-5.

use qnlangc::{gates, lower, parser};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn prog(body: &str) -> qnlangc::ast::Program {
    qnlangc::parser::parse_source(&format!(
        "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n{}\n",
        body
    )).unwrap()
}

const GROUND: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";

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

fn eval_parity(src: &str, target: &str, tag: &str) -> (qnlangc::lower::LowerResult, String) {
    let r = lower_src(src, target);
    let dir = std::env::temp_dir().join(format!("qn_t78_{tag}_{}_{}", target.replace('-', "_"), std::process::id()));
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
fn q2split_lowers_and_is_checker_clean() {
    let src = format!("{}Q(1) -> one : u64;\nQ(0) -> zro : u64;\nQ(2:split)(one){{T->{{->one}};F->{{->zro}};}}->s:u64;\nemit receipt;\n", GROUND);
    let p = qnlangc::parser::parse_source(&src).unwrap();
    assert!(qnlangc::gates::check(&p, &src).is_empty(), "checker diagnostics");
    let r = qnlangc::lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(r.ok, "lowering: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
}

#[test]
fn postfix_01_projects_tuple_fields() {
    let src = format!("{}Q(2:cons)(Q(5),Q(6))->p:Q(tuple)<u64,u64>;\np.0->a:u64;\np.1->b:u64;\na+b->out:u64;\nemit receipt;\n", GROUND);
    let p = qnlangc::parser::parse_source(&src).unwrap();
    assert!(qnlangc::gates::check(&p, &src).is_empty());
    let r = qnlangc::lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(r.ok, "lowering: {:?}", r.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
}

#[test]
fn q2split_and_projection_emit_qnir_and_run() {
    // synthesize a minimal QnIR-emitting program; structure check only (QnIR
    // execution parity is exercised via `qnlangc --emit-qir` + qnir downstream).
    let src = format!("{}Q(1)->one:u64;\nQ(0)->zro:u64;\nQ(2:split)(one){{T->{{->one}};F->{{->zro}};}}->s:u64;\nQ(2:cons)(Q(5),Q(6))->p:Q(tuple)<u64,u64>;\np.0->a:u64;\np.1->b:u64;\ns+a->tmp:u64;\ntmp+b->out:u64;\nemit receipt;\n", GROUND);
    let p = qnlangc::parser::parse_source(&src).unwrap();
    let r = qnlangc::lower::lower_with_target(&p, &src, "qir-enc-5");
    assert!(r.ok);
    assert!(r.cbor.as_ref().map(|v|!v.is_empty()).unwrap_or(false));
}

#[test]
fn reject_non_bool_scrutiny_and_nonpair_projection_inputs_parse_ok() {
    // .0/.1 on a non-pair value parses; QnIR FIELD would reject at runtime,
    // but structural parsing must not implicitly invent a rule.
    let _ = prog("Q(1)->x:u64;\nx.0->y:u64;\nemit receipt;");
}

#[test]
fn q2split_t_and_f_paths_rust_python_parity() {
    let targets = ["qir-enc-4", "qir-enc-5"];
    for target in targets {
        let src_t = format!(
            "{}Q(1)->scrut:u64;\nQ(7)->tv:u64;\nQ(9)->fv:u64;\nQ(2:split)(scrut){{T->{{->tv}};F->{{->fv}};}}->out:u64;\nemit receipt;\n",
            GROUND
        );
        let src_f = format!(
            "{}Q(0)->scrut:u64;\nQ(7)->tv:u64;\nQ(9)->fv:u64;\nQ(2:split)(scrut){{T->{{->tv}};F->{{->fv}};}}->out:u64;\nemit receipt;\n",
            GROUND
        );
        let (_rt, p1_t) = eval_parity(&src_t, target, "split_t");
        let (_rf, p1_f) = eval_parity(&src_f, target, "split_f");
        assert_ne!(p1_t, p1_f, "T/F P1 must differ ({target})");
    }
}

#[test]
fn tuple_projection_0_1_chained_rust_python_parity() {
    let targets = ["qir-enc-4", "qir-enc-5"];
    for target in targets {
        let src_0 = format!(
            "{}Q(2:cons)(Q(5),Q(6))->p:Q(tuple)<u64,u64>;\np.0->out:u64;\nemit receipt;\n",
            GROUND
        );
        let src_1 = format!(
            "{}Q(2:cons)(Q(5),Q(6))->p:Q(tuple)<u64,u64>;\np.1->out:u64;\nemit receipt;\n",
            GROUND
        );
        let src_01 = format!(
            "{}Q(2:cons)(Q(2),Q(3))->inner:Q(tuple)<u64,u64>;\nQ(2:cons)(inner,Q(4))->outer:Q(tuple)<Q(tuple)<u64,u64>,u64>;\nouter.0.1->out:u64;\nemit receipt;\n",
            GROUND
        );
        let src_10 = format!(
            "{}Q(2:cons)(Q(2),Q(3))->inner:Q(tuple)<u64,u64>;\nQ(2:cons)(Q(4),inner)->outer:Q(tuple)<u64,Q(tuple)<u64,u64>>;\nouter.1.0->out:u64;\nemit receipt;\n",
            GROUND
        );
        let (_r0, p1_0) = eval_parity(&src_0, target, "proj_0");
        let (_r1, p1_1) = eval_parity(&src_1, target, "proj_1");
        let (_r01, p1_01) = eval_parity(&src_01, target, "proj_0_1");
        let (_r10, p1_10) = eval_parity(&src_10, target, "proj_1_0");
        let mut p1s = vec![p1_0, p1_1, p1_01, p1_10];
        let before = p1s.len();
        p1s.sort();
        p1s.dedup();
        assert_eq!(p1s.len(), before, "distinct projected leaves must have distinct P1 ({target})");
    }
}

#[test]
fn tuple_projection_4tuple_rust_python_parity() {
    let targets = ["qir-enc-4", "qir-enc-5"];
    for target in targets {
        let mut p1s = Vec::new();
        for idx in 0..4 {
            let src = format!(
                "{}(Q(1),Q(2),Q(3),Q(4))->t:Q(tuple)<u64,u64,u64,u64>;\nt.{idx}->out:u64;\nemit receipt;\n",
                GROUND
            );
            let (_r, p1) = eval_parity(&src, target, &format!("proj4_{idx}"));
            p1s.push(p1);
        }
        let before = p1s.len();
        p1s.sort();
        p1s.dedup();
        assert_eq!(p1s.len(), before, "4-tuple fields .0..3 must have distinct P1 ({target})");
    }
}

#[test]
fn qhash_4tuple_projection_rust_python_parity() {
    let mut p1s = Vec::new();
    for idx in 0..4 {
        let src = format!(
            "{}Q(7)->x:u64;\nQ(hash)(x, Q(64))->h:Q(tuple)<u64,u64,u64,u64>;\nh.{idx}->out:u64;\nemit receipt;\n",
            GROUND
        );
        let (_r, p1) = eval_parity(&src, "qir-enc-5", &format!("qhash_proj_{idx}"));
        p1s.push(p1);
    }
    let before = p1s.len();
    p1s.sort();
    p1s.dedup();
    assert_eq!(p1s.len(), before, "four digest words must have distinct P1");

    let bad_src = format!(
        "{}Q(7)->x:u64;\nQ(hash)(x, Q(64))->h:Q(tuple)<u64,u64,u64,u64>;\nh.2->out:u64;\nemit receipt;\n",
        GROUND
    );
    let p = parser::parse_source(&bad_src).unwrap();
    assert!(gates::check(&p, &bad_src).is_empty());
    let bad = lower::lower_with_target(&p, &bad_src, "qir-enc-4");
    assert!(!bad.ok, "Q(hash) projection must be rejected under qir-enc-4");
    assert!(bad.diagnostics.iter().any(|d| d.code == "E_TARGET_MISMATCH"));
}

#[test]
fn gate_rejects_static_tuple_arity_and_non_tuple_projections() {
    const PAIR: &str = "Q(type) Pair : Q(tuple)<u64,u64>;\nQ(2:cons)(Q(1),Q(2))->p:Pair;\n";
    const HASH: &str = "Q(7)->x:u64;\nQ(hash)(x, Q(64))->h:Q(tuple)<u64,u64,u64,u64>;\n";
    const OUTER: &str = "Q(2:cons)(Q(2),Q(3))->inner:Q(tuple)<u64,u64>;\nQ(2:cons)(inner,Q(4))->outer:Q(tuple)<Q(tuple)<u64,u64>,u64>;\n";
    let cases: Vec<(&str, String, bool)> = vec![
        ("pair_oob", format!("{}p.2->out:u64;\nemit receipt;\n", PAIR), true),
        ("alias_pair_ok", format!("{}p.1->out:u64;\nemit receipt;\n", PAIR), false),
        ("alias_pair_oob", format!("{}p.2->out:u64;\nemit receipt;\n", PAIR), true),
        ("hash_oob", format!("{}h.4->out:u64;\nemit receipt;\n", HASH), true),
        ("inline_tuple_oob", "(Q(1),Q(2)).2->out:u64;\nemit receipt;\n".to_string(), true),
        ("cons_oob", "Q(2:cons)(Q(1),Q(2)).2->out:u64;\nemit receipt;\n".to_string(), true),
        ("scalar_u64", "Q(1)->x:u64;\nx.0->out:u64;\nemit receipt;\n".to_string(), true),
        ("scalar_qm_alias", "Q(type) M : Qm[-255..255];\nQ(1)->x:M;\nx.0->out:u64;\nemit receipt;\n".to_string(), true),
        ("scalar_alias", "Q(type) S : u64;\nQ(1)->x:S;\nx.0->out:u64;\nemit receipt;\n".to_string(), true),
        ("chained_oob", format!("{}outer.0.2->out:u64;\nemit receipt;\n", OUTER), true),
        ("chained_ok", format!("{}outer.0.1->out:u64;\nemit receipt;\n", OUTER), false),
    ];
    for (tag, body, should_reject) in cases {
        let src = format!("{}{}", GROUND, body);
        let p = parser::parse_source(&src).unwrap();
        let ds = gates::check(&p, &src);
        let has = ds.iter().any(|d| d.code == "E_BOUND_OVERFLOW");
        assert_eq!(
            has, should_reject,
            "{tag}: E_BOUND_OVERFLOW={has}, diagnostics={:?}",
            ds.iter().map(|d| &d.code).collect::<Vec<_>>()
        );
    }

    // G5 still owns Q(array)/Q(table) indexed access: no Gate-2 false positive.
    let src = format!(
        "{}Q(arr_new)<u64, cap(2)> -> a : Q(array)<u64, cap(2)>;\nQ(arr_get)(a, Q(0)) -> v : u64;\na.0 -> out : u64;\nQ(drop)(a);\nemit receipt;\n",
        GROUND
    );
    let p = parser::parse_source(&src).unwrap();
    let ds = gates::check(&p, &src);
    assert!(
        !ds.iter().any(|d| d.code == "E_BOUND_OVERFLOW"),
        "array projection must not be rejected by Gate 2: {:?}",
        ds.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
    assert!(
        ds.iter().any(|d| d.code == "E_UNPROVED_INDEX"),
        "array projection must still be rejected by Gate 5: {:?}",
        ds.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
}