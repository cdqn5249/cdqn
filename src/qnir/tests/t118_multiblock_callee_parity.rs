//! T118: a key-9 callee stream with multiple blocks decodes, measures, and
//! executes identically in Rust and Python.
//!
//! The callee is a diamond over three argument-carrying blocks:
//! `B0(a): CMP(a, 0); BR GT -> B1(a) | B2(a)`, `B1(a): ADD(a,a); JMP B3(sum)`,
//! `B2(a): ADD(a,a); JMP B3(sum)`, `B3(r): RET r`.
//! `src/qnir` is a binary-only crate, so the envelope is hand-built here from
//! canonical §2.6 words plus deterministic CBOR.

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
fn words_bytes(ws: &[u64]) -> Vec<u8> {
    ws.iter().flat_map(|x| x.to_be_bytes()).collect()
}

// ------------------------------------------------------------- §2.6 words
fn val(n: i128) -> Vec<u64> {
    if n == 0 { return vec![1, 0]; }
    if n > 0 { vec![1, 1, n as u64] } else { vec![2, 1, (-n) as u64] }
}
fn bnd(n: u64) -> Vec<u64> {
    let mut out = vec![1];
    out.extend(val(n as i128));
    out
}
fn tbl_new(cap: u64, elem: u64) -> Vec<u64> {
    let mut out = vec![23];
    out.extend(bnd(cap));
    out.extend(bnd(elem));
    out
}
fn tbl_set(tbl: u64, key: u64, val: u64) -> Vec<u64> {
    vec![27, tbl, key, val]
}
fn tbl_get(tbl: u64, key: u64, fallback: u64) -> Vec<u64> {
    let mut out = vec![25, tbl, key, fallback];
    out.extend(bnd(255));
    out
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
fn konst(n: u64) -> Vec<u64> {
    let mut o = vec![1];
    o.extend(val(n as i128));
    o.push(1);
    o.extend(val(1023));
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
fn add(a: u64, b: u64) -> Vec<u64> {
    let mut o = vec![5, a, b, 1];
    o.extend(val(1023));
    o
}
fn ret(refs: &[u64]) -> Vec<u64> {
    let mut o = vec![31, refs.len() as u64];
    o.extend_from_slice(refs);
    o
}
fn call(callee: u64, args: &[u64]) -> Vec<u64> {
    let mut o = vec![30, callee, args.len() as u64];
    o.extend_from_slice(args);
    o.push(1); // retc
    o.push(1); // rtag INT_POS
    o.extend(val(1023));
    o
}

fn envelope(entry: &[Vec<u64>], callees: &[Vec<Vec<u64>>]) -> Vec<u8> {
    let entry_stream: Vec<u64> = entry.iter().flatten().copied().collect();
    let callee_cbor: Vec<Vec<u8>> = callees
        .iter()
        .enumerate()
        .map(|(i, cb)| {
            let stream: Vec<u64> = cb.iter().flatten().copied().collect();
            let arg_bnds: Vec<u64> = vec![1, 1, 1, 255]; // one bnd: INT_POS <= 255
            c_array(&[
                c_uint(i as u64),
                c_bytes(&words_bytes(&arg_bnds)),
                c_bytes(&words_bytes(&arg_bnds)),
                c_bytes(&words_bytes(&stream)),
            ])
        })
        .collect();
    c_map(&[
        (0, c_bytes(b"QnIR-Intent")),
        (1, c_text("v0.3.0-draft.8.4")),
        (2, c_text("qir-enc-4")),
        (3, c_text("qir-prof-ext-calls-1")),
        (4, c_array(&[])),
        (5, c_uint(entry.len() as u64)),
        (6, c_bytes(&words_bytes(&entry_stream))),
        (7, c_array(&[])),
        (8, c_array(&[])),
        (9, c_array(&callee_cbor)),
    ])
}

// ---------------------------------------------------------------- runners
fn run(rust: bool, name: &str, bytes: &[u8]) -> String {
    let p = std::env::temp_dir().join(format!("qnir_t118_{}_{}.cbor", name, std::process::id()));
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

fn last_scalar(out: &str) -> Option<i128> {
    let mut last = None;
    for line in out.lines().filter(|l| l.starts_with("trace[")) {
        if let Some(pos) = line.find(" out=") {
            let tok = line[pos + 5..].split_whitespace().next().unwrap_or("");
            if let Ok(v) = tok.parse::<i128>() { last = Some(v); }
        }
    }
    last
}

fn both(name: &str, bytes: &[u8]) -> (String, String) {
    let r = run(true, name, bytes);
    let p = run(false, name, bytes);
    assert_eq!(key_lines(&r), key_lines(&p), "{name}: Rust/Python parity\nrust={r}\npy={p}");
    (r, p)
}

/// The diamond callee plus a caller that doubles the return value.
fn diamond(arg: u64) -> Vec<u8> {
    let callee = vec![
        // B0(a): CONST 0; CMP(a,0); BR GT -> B1(a) | B2(a)
        blk(0, &[(1, 255)], &[konst(0), cmp(0, 1), br(4, 2, 1, &[0], 2, &[0])]),
        // B1(a): ADD(a,a); JMP B3(sum)
        blk(1, &[(1, 255)], &[add(3, 3), jmp(3, &[4])]),
        // B2(a): ADD(a,a); JMP B3(sum)
        blk(2, &[(1, 255)], &[add(5, 5), jmp(3, &[6])]),
        // B3(r): RET r
        blk(3, &[(1, 255)], &[ret(&[7])]),
    ];
    // Caller: CONST arg -> sid1 (n_callees = 1 precedes entry ids);
    // OP_CALL -> sid2; ADD(ret,ret) -> sid3; HALT.
    let entry = vec![blk(0, &[], &[konst(arg), call(0, &[1]), add(2, 2), vec![16]])];
    envelope(&entry, &[callee])
}

#[test]
fn multiblock_callee_executes_with_edge_arguments() {
    // arg 5 takes the true branch (B1), arg 0 the false branch (B2).
    let (r5, _p5) = both("callee_arg5", &diamond(5));
    assert!(r5.contains("outcome: SUCCESS"), "{r5}");
    assert_eq!(last_scalar(&r5), Some(20), "5 -> 10 -> doubled 20");
    let (r0, _p0) = both("callee_arg0", &diamond(0));
    assert!(r0.contains("outcome: SUCCESS"), "{r0}");
    assert_eq!(last_scalar(&r0), Some(0), "0 -> 0 -> doubled 0");
    // Both branches really ran through different callee blocks.
    let p1 = |s: &str| s.lines().find(|l| l.starts_with("final P1")).unwrap_or("").to_string();
    assert_ne!(p1(&r5), p1(&r0));
}

/// A callee whose block count (3) and block-0 length (7) both differ from
/// the entry stream's (1 block), with a TBL_GET miss into fallback block 1.
fn callee_tbl_get(key: u64) -> Vec<u8> {
    let callee = vec![
        blk(
            0,
            &[(1, 255)],
            &[
                tbl_new(2, 255),       // sid 1
                konst(1),              // sid 2 (stored key)
                konst(7),              // sid 3 (stored value)
                tbl_set(1, 2, 3),      // sid 4 (table root)
                konst(key),            // sid 5 (lookup key)
                tbl_get(4, 5, 1),      // sid 6, fallback block 1
                konst(0),              // sid 7
                cmp(7, 2),             // sid 8 = CMP(0, 1) = -1 (LT)
                // hit path -> join with loaded value; false edge -> an
                // unreachable slack block counted by B_hat
                br(0, 8, 2, &[6], 3, &[]),
            ],
        ),
        blk(1, &[], &[
            konst(99),                 // sid 9
            jmp(2, &[9]),              // fallback -> join block 2
        ]),
        blk(2, &[(1, 255)], &[ret(&[10])]), // join block argument sid 10
        blk(3, &[], &[
            konst(55),                 // sid 11 (unreachable slack)
            jmp(2, &[11]),
        ]),
    ];
    let entry = vec![blk(
        0,
        &[],
        &[konst(0), call(0, &[1]), add(2, 2), vec![16]],
    )];
    envelope(&entry, &[callee])
}

#[test]
fn multiblock_callee_tbl_get_miss_consumes_in_active_frame() {
    // The old Rust helper indexed self.blocks[1] (entry has only one block)
    // and could not consume a callee miss token.
    let (r, _p) = both("callee_tbl_miss", &callee_tbl_get(2));
    assert!(r.contains("outcome: SUCCESS"), "{r}");
    assert_eq!(last_scalar(&r), Some(198), "fallback 99 doubled by caller");
    assert!(r.contains("events=[(2,"), "miss token must be consumed at fallback completion: {r}");
}

#[test]
fn multiblock_callee_tbl_get_hit_does_not_emit_consume() {
    let (r, _p) = both("callee_tbl_hit", &callee_tbl_get(1));
    assert!(r.contains("outcome: SUCCESS"), "{r}");
    assert_eq!(last_scalar(&r), Some(14), "hit value 7 doubled by caller");
    assert!(!r.contains("events=[(2,"), "a hit must not consume a miss token: {r}");
}

#[test]
fn callee_edge_bound_violation_is_typed_fatal() {
    // Block 1 declares INT_POS <= 255 but receives 300 from block 0.
    let callee = vec![
        blk(0, &[(1, 255)], &[konst(0), br(2, 0, 1, &[0], 1, &[0])]),
        blk(1, &[(1, 255)], &[ret(&[2])]),
    ];
    // caller: CONST 300 -> sid1; OP_CALL -> sid2; HALT
    let entry = vec![blk(0, &[], &[konst(300), call(0, &[1]), vec![16]])];
    let (r, _p) = both("callee_bound", &envelope(&entry, &[callee]));
    assert!(r.contains("outcome: EXPRESSION_TOO_COMPLEX"), "{r}");
}
