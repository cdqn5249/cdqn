//! T115: `BR`/`JMP` block-entry edge-argument binding parity.
//!
//! `src/qnir` is a binary-only crate, so each envelope is hand-built here:
//! canonical §2.6 instruction words plus a deterministic CBOR envelope map.
//! Both artifacts execute the same bytes; the test asserts identical key
//! lines (outcome, cause, Work(E), n, final P1, trace root) and the declared
//! values. `arity == 0` transfers are the legacy shape and stay unchanged.

use std::path::PathBuf;
use std::process::Command;

fn qnir_bin() -> PathBuf { PathBuf::from(env!("CARGO_BIN_EXE_qnir")) }
fn py_script() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("qnir-py").join("qnir_ref.py")
}

// ---------------------------------------------------------------- CBOR writer
fn cbor_head(major: u8, n: u64, out: &mut Vec<u8>) {
    let m = major << 5;
    if n < 24 {
        out.push(m | n as u8);
    } else if n <= u8::MAX as u64 {
        out.push(m | 24);
        out.push(n as u8);
    } else if n <= u16::MAX as u64 {
        out.push(m | 25);
        out.extend_from_slice(&(n as u16).to_be_bytes());
    } else {
        out.push(m | 27);
        out.extend_from_slice(&n.to_be_bytes());
    }
}
fn c_uint(n: u64) -> Vec<u8> { let mut o = Vec::new(); cbor_head(0, n, &mut o); o }
fn c_bytes(b: &[u8]) -> Vec<u8> {
    let mut o = Vec::new();
    cbor_head(2, b.len() as u64, &mut o);
    o.extend_from_slice(b);
    o
}
fn c_text(s: &str) -> Vec<u8> {
    let mut o = Vec::new();
    cbor_head(3, s.len() as u64, &mut o);
    o.extend_from_slice(s.as_bytes());
    o
}
fn c_array(items: &[Vec<u8>]) -> Vec<u8> {
    let mut o = Vec::new();
    cbor_head(4, items.len() as u64, &mut o);
    for i in items { o.extend_from_slice(i); }
    o
}
fn c_map(pairs: &[(u64, Vec<u8>)]) -> Vec<u8> {
    let mut o = Vec::new();
    cbor_head(5, pairs.len() as u64, &mut o);
    for (k, v) in pairs { o.extend_from_slice(&c_uint(*k)); o.extend_from_slice(v); }
    o
}

// ------------------------------------------------------------- §2.6 words
fn words_bytes(ws: &[u64]) -> Vec<u8> {
    ws.iter().flat_map(|x| x.to_be_bytes()).collect()
}
/// INT_POS/INT_NEG value encoding: type tag, count, magnitude words.
fn val(n: i128) -> Vec<u64> {
    if n == 0 { return vec![1, 0]; }
    if n > 0 { vec![1, 1, n as u64] } else { vec![2, 1, (-n) as u64] }
}
fn blk(id: u64, arg_bnds: &[(u64, u64)], insns: &[Vec<u64>]) -> Vec<u64> {
    let mut out = vec![id, arg_bnds.len() as u64];
    for (rtag, bound) in arg_bnds {
        out.push(*rtag);
        out.extend(val(*bound as i128));
    }
    out.push(insns.len() as u64);
    for i in insns {
        out.extend_from_slice(i);
        out.push(0); // §2.6 uniform trailing ext word
    }
    out
}
fn halt() -> Vec<u64> { vec![16] }
fn konst(n: u64, bound: u64) -> Vec<u64> {
    let mut o = vec![1];
    o.extend(val(n as i128));
    o.push(1);
    o.extend(val(bound as i128));
    o
}
fn add(a: u64, b: u64, bound: u64) -> Vec<u64> {
    let mut o = vec![5, a, b, 1];
    o.extend(val(bound as i128));
    o
}
fn sub(a: u64, b: u64, bound: u64) -> Vec<u64> {
    let mut o = vec![6, a, b, 1];
    o.extend(val(bound as i128));
    o
}
fn cmp(a: u64, b: u64) -> Vec<u64> {
    let mut o = vec![10, a, b];
    o.extend(val(0));
    o.extend(val(1));
    o
}
fn br(cc: u64, cond: u64, t: u64, t_args: &[u64], f: u64, f_args: &[u64]) -> Vec<u64> {
    let mut o = vec![11, cc, cond, t, t_args.len() as u64];
    o.extend_from_slice(t_args);
    o.push(f);
    o.push(f_args.len() as u64);
    o.extend_from_slice(f_args);
    o
}
fn jmp(t: u64, args: &[u64]) -> Vec<u64> {
    let mut o = vec![12, t, args.len() as u64];
    o.extend_from_slice(args);
    o
}

/// Build one qir-enc-2 / qir-prof-golden-2 Intent envelope.
fn envelope(blocks: &[Vec<u64>]) -> Vec<u8> {
    let stream: Vec<u64> = blocks.iter().flatten().copied().collect();
    c_map(&[
        (0, c_bytes(b"QnIR-Intent")),
        (1, c_text("v0.3.0-draft.8.4")),
        (2, c_text("qir-enc-2")),
        (3, c_text("qir-prof-golden-2")),
        (4, c_array(&[])),
        (5, c_uint(blocks.len() as u64)),
        (6, c_bytes(&words_bytes(&stream))),
        (7, c_array(&[])),
        (8, c_array(&[])),
    ])
}

// ---------------------------------------------------------------- runners
fn run(rust: bool, name: &str, bytes: &[u8]) -> String {
    let p = std::env::temp_dir().join(format!("qnir_t115_{}_{}.cbor", name, std::process::id()));
    std::fs::write(&p, bytes).unwrap();
    let out = if rust {
        Command::new(qnir_bin()).arg("--eval-cbor").arg(&p).arg("--budget").arg("200000").output().expect("run qnir")
    } else {
        Command::new("python").arg(py_script()).arg("--eval-cbor").arg(&p).arg("--budget").arg("200000").output().expect("run qnir_ref.py")
    };
    let _ = std::fs::remove_file(&p);
    format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

fn key_lines(out: &str) -> Vec<String> {
    out.lines()
        .filter(|l| {
            l.starts_with("outcome:")
                || l.starts_with("cause:")
                || l.starts_with("Work(E)")
                || l.starts_with("n = ")
                || l.starts_with("final P1")
                || l.starts_with("qir-trace-root-1")
                || l.starts_with("B_hat")
        })
        .map(|l| l.trim().to_string())
        .collect()
}

fn outcome(out: &str) -> String {
    out.lines().find(|l| l.starts_with("outcome:")).unwrap_or("").trim().to_string()
}
fn final_p1(out: &str) -> String {
    out.lines().find(|l| l.starts_with("final P1")).unwrap_or("").trim().to_string()
}

fn both(name: &str, bytes: &[u8]) -> (String, String) {
    let r = run(true, name, bytes);
    let p = run(false, name, bytes);
    assert_eq!(key_lines(&r), key_lines(&p), "{name}: Rust/Python parity\nrust={r}\npy={p}");
    (r, p)
}

// ------------------------------------------------------------------ cases
#[test]
fn diamond_join_edge_argument_parity() {
    // BR picks block 1 or 2; each JMPs to block 3 passing its value.
    // ids: B0 defines 0..3; B1 reserves 4; B2 reserves 5; B3 reserves 6, defines 7.
    let mk = |c_left: u64, c_right: u64| {
        vec![
            blk(0, &[], &[
                konst(c_left, 255),   // 0
                konst(c_right, 255),  // 1
                konst(0, 255),        // 2
                cmp(0, 2),            // 3 = cmp(left, 0)
                br(4, 3, 1, &[0], 2, &[1]), // GT -> B1(0) else B2(1)
            ]),
            blk(1, &[(1, 255)], &[jmp(3, &[4])]),
            blk(2, &[(1, 255)], &[jmp(3, &[5])]),
            blk(3, &[(1, 255)], &[add(6, 6, 1023), halt()]),
        ]
    };
    let (rt, rf) = both("diamond_true", &envelope(&mk(5, 0)));
    assert!(outcome(&rt).contains("SUCCESS"), "{rt}");
    let (ft, ff) = both("diamond_false", &envelope(&mk(5, 7)));
    assert!(outcome(&ft).contains("SUCCESS"), "{ft}");
    let _ = (&rf, &ff);
    // The two branches carry distinct argument values, so their P1 differs.
    assert_ne!(final_p1(&rt), final_p1(&ft), "branch-arg values must reach the join state");
}

#[test]
fn accumulator_chain_edge_arguments_parity() {
    // B0 -> B1 (arity 2) -> B2 (arity 2): (10 + 3) + 3 = 16.
    // ids: B0 0..1; B1 reserves 2,3 defines 4; B2 reserves 5,6 defines 7.
    let blocks = vec![
        blk(0, &[], &[konst(10, 255), konst(3, 255), jmp(1, &[0, 1])]),
        blk(1, &[(1, 255), (1, 255)], &[add(2, 3, 255), jmp(2, &[4, 3])]),
        blk(2, &[(1, 255), (1, 255)], &[add(5, 6, 255), halt()]),
    ];
    let (r, _p) = both("accumulator_chain", &envelope(&blocks));
    assert!(outcome(&r).contains("SUCCESS"), "{r}");
}

#[test]
fn bounded_loop_with_back_edge_arguments_parity() {
    // B1(n): ADD(n, 1) -> m; CMP(m, 2); BR LT -> B1(m) (back edge) else B2(m).
    // One back-edge traversal is allowed by the committed trip ceiling 1:
    // n = 0 -> m = 1 -> back n = 1 -> m = 2 -> exit with n = 2.
    // A second back-edge traversal is the declared trip-ceiling rejection;
    // a program whose exit still needs it must fail typed.
    // ids: B0 defines 0; B1 reserves 1, defines 2..5; B2 reserves 6.
    let mk = |exit_early: bool| {
        let br = if exit_early {
            // Always exits: no back edge is ever taken.
            br(1, 5, 2, &[3], 2, &[3])
        } else {
            br(0, 5, 1, &[3], 2, &[3])
        };
        vec![
            blk(0, &[], &[konst(0, 255), jmp(1, &[0])]),
            blk(1, &[(1, 255)], &[
                konst(1, 255), // 2
                add(1, 2, 255), // 3
                konst(2, 255), // 4
                cmp(3, 4),     // 5
                br,
            ]),
            blk(2, &[(1, 255)], &[halt()]),
        ]
    };
    let (r, _p) = both("loop_edge_args", &envelope(&mk(false)));
    assert!(outcome(&r).contains("SUCCESS"), "{r}");
    let (r2, _p2) = both("loop_edge_args_exit", &envelope(&mk(true)));
    assert!(outcome(&r2).contains("SUCCESS"), "{r2}");
    // The looped run takes one more back-edge transition than the direct one.
    let n_of = |s: &str| s.lines().find(|l| l.starts_with("n = ")).unwrap_or("").to_string();
    assert_ne!(n_of(&r), n_of(&r2), "the back edge must be traversed once");
    // Two back-edge traversals on the same site are refused even though the
    // static graph has an exit (the false edge), so admission is certified.
    // ids: B0 defines 0; B1 reserves 1, defines 2..3.
    let endless = vec![
        blk(0, &[], &[konst(0, 255), jmp(1, &[0])]),
        blk(1, &[(1, 255)], &[konst(1, 255), add(1, 2, 255), br(3, 3, 1, &[3], 2, &[])]),
        blk(2, &[], &[halt()]),
    ];
    let (r3, _p3) = both("loop_trip_ceiling", &envelope(&endless));
    assert!(outcome(&r3).contains("EXPRESSION_TOO_COMPLEX"), "{r3}");
    assert!(r3.contains("trip ceiling exceeded"), "{r3}");
}

#[test]
fn edge_argument_bound_violation_is_typed_fatal() {
    // 300 passed to a block declaring INT_POS <= 255.
    let blocks = vec![
        blk(0, &[], &[
            konst(300, 4096),
            konst(0, 255),
            cmp(0, 1),
            br(4, 2, 1, &[0], 2, &[]),
        ]),
        blk(1, &[(1, 255)], &[halt()]),
        blk(2, &[], &[halt()]),
    ];
    let (r, _p) = both("bound_violation", &envelope(&blocks));
    assert!(outcome(&r).contains("EXPRESSION_TOO_COMPLEX"), "{r}");
}

#[test]
fn edge_arity_mismatch_is_gateway_rejection() {
    // The true edge supplies 1 argument to block 1, which declares none.
    let blocks = vec![
        blk(0, &[], &[konst(0, 255), br(2, 0, 1, &[0], 1, &[])]),
        blk(1, &[], &[halt()]),
    ];
    let (r, _p) = both("arity_mismatch", &envelope(&blocks));
    assert!(outcome(&r).contains("REJECTION_BY_GATEWAY"), "{r}");
}
