//! T257 (Phase 2b.1): minimal 1-callee key-9 envelope parity probe.
//!
//! Zero seed edits. Constructs a minimal valid 1-callee CBOR envelope via
//! the existing qnlangc compiler (pattern `id(x)->x`, call `id(42)`), runs
//! both QnIR artifacts, and records byte breakdown for Phase 2b.2.

use qnlangc::{lower, parser};

mod common;
#[allow(unused_imports)]
use common::*;

const HEAD: &str = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) TT : u64;\nQ(anchor) zz : Q(0) : TT;\n";

const ONE_CALLEE: &str = "Q(pattern) id(x : u64) -> u64 ![may_emit(receipt)] {\n  -> x\n}\nid(Q(42)) -> out : u64;\nemit receipt;\n";

fn src() -> String {
    format!("{}{}", HEAD, ONE_CALLEE)
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
enum CborV {
    UInt(u64),
    Bytes(Vec<u8>),
    Text(String),
    Array(Vec<CborV>),
    Map(Vec<(CborV, CborV)>),
}

fn read_head(b: &[u8], i: &mut usize) -> (u8, u64) {
    let first = b[*i];
    *i += 1;
    let major = first >> 5;
    let ai = (first & 0x1f) as u64;
    let n = match ai {
        v @ 0..=23 => v,
        24 => {
            let v = b[*i] as u64;
            *i += 1;
            v
        }
        25 => {
            let v = u16::from_be_bytes([b[*i], b[*i + 1]]) as u64;
            *i += 2;
            v
        }
        26 => {
            let mut a = [0u8; 4];
            a.copy_from_slice(&b[*i..*i + 4]);
            *i += 4;
            u32::from_be_bytes(a) as u64
        }
        27 => {
            let mut a = [0u8; 8];
            a.copy_from_slice(&b[*i..*i + 8]);
            *i += 8;
            u64::from_be_bytes(a)
        }
        _ => panic!("unsupported CBOR ai {}", ai),
    };
    (major, n)
}

fn decode_cbor(b: &[u8], i: &mut usize) -> CborV {
    let (major, n) = read_head(b, i);
    match major {
        0 => CborV::UInt(n),
        2 => {
            let n = n as usize;
            let v = b[*i..*i + n].to_vec();
            *i += n;
            CborV::Bytes(v)
        }
        3 => {
            let n = n as usize;
            let s = String::from_utf8(b[*i..*i + n].to_vec()).unwrap();
            *i += n;
            CborV::Text(s)
        }
        4 => {
            let mut items = Vec::with_capacity(n as usize);
            for _ in 0..n {
                items.push(decode_cbor(b, i));
            }
            CborV::Array(items)
        }
        5 => {
            let mut items = Vec::with_capacity(n as usize);
            for _ in 0..n {
                let k = decode_cbor(b, i);
                let v = decode_cbor(b, i);
                items.push((k, v));
            }
            CborV::Map(items)
        }
        _ => panic!("unsupported CBOR major {}", major),
    }
}

fn map_get<'a>(m: &'a [(CborV, CborV)], key: u64) -> &'a CborV {
    for (k, v) in m {
        if let CborV::UInt(n) = k {
            if *n == key {
                return v;
            }
        }
    }
    panic!("missing key {}", key);
}

fn cbor_head_len(major: u8, n: u64) -> usize {
    let _ = major;
    if n < 24 {
        1
    } else if n <= 0xff {
        2
    } else if n <= 0xffff {
        3
    } else if n <= 0xffff_ffff {
        5
    } else {
        9
    }
}

fn bytes_item_total_len(payload_len: usize) -> usize {
    cbor_head_len(2, payload_len as u64) + payload_len
}

#[test]
fn minimal_one_callee_envelope_rust_python_parity_and_framing() {
    let s = src();
    let p = parser::parse_source(&s).expect("parse");
    let r = lower::lower(&p, &s);
    assert!(r.ok, "diagnostics: {:?}", r.diagnostics.iter().map(|d| (&d.code, &d.short, d.span.line)).collect::<Vec<_>>());
    let cbor = r.cbor.as_ref().expect("cbor").clone();
    assert_eq!(r.callees, 1, "expected exactly 1 callee");
    assert!(r.bytes <= 640, "envelope must fit dynemit cap(80) frame (640B), got {}", r.bytes);
    assert_eq!(cbor.len(), r.bytes);

    // Decode and inspect key structure.
    let mut i = 0usize;
    let root = decode_cbor(&cbor, &mut i);
    assert_eq!(i, cbor.len(), "decoder must consume full envelope");
    let map = match &root {
        CborV::Map(m) => m,
        _ => panic!("root not map"),
    };
    let k6 = match map_get(map, 6) {
        CborV::Bytes(b) => b.clone(),
        _ => panic!("key 6 not bytes"),
    };
    let k9 = match map_get(map, 9) {
        CborV::Array(a) => a.clone(),
        _ => panic!("key 9 not array"),
    };
    assert_eq!(k9.len(), 1, "key 9 must contain exactly 1 callee");
    let rec = match &k9[0] {
        CborV::Array(a) => a.clone(),
        _ => panic!("callee record not array"),
    };
    assert_eq!(rec.len(), 4, "callee record must have 4 fields");
    let callee_id = match &rec[0] { CborV::UInt(n) => *n, _ => panic!("callee_id not uint") };
    let arg_bnds = match &rec[1] { CborV::Bytes(b) => b.clone(), _ => panic!("arg_bnds not bytes") };
    let ret_bnds = match &rec[2] { CborV::Bytes(b) => b.clone(), _ => panic!("ret_bnds not bytes") };
    let callee_blocks = match &rec[3] { CborV::Bytes(b) => b.clone(), _ => panic!("blocks not bytes") };
    assert_eq!(callee_id, 0);
    assert!(!arg_bnds.is_empty(), "arg_bnds must be non-empty (1 scalar arg)");
    assert!(!ret_bnds.is_empty(), "ret_bnds must be non-empty (1 scalar ret)");
    assert!(!callee_blocks.is_empty(), "callee block bytes must be non-empty");

    // Byte breakdown for Phase 2b.2.
    let k6_item_len = bytes_item_total_len(k6.len());
    let k9_item_len = cbor.len(); // full envelope; compute key-9 payload by delta below
    // key 9 encoded as: 09 <array(1) header> <record...>
    // compute exact key-9 value bytes by re-encoding the key-9 value via structure we know.
    let key9_value = qnlangc::cbor::Cbor::Array(vec![qnlangc::cbor::Cbor::Array(vec![
        qnlangc::cbor::Cbor::UInt(callee_id),
        qnlangc::cbor::Cbor::Bytes(arg_bnds.clone()),
        qnlangc::cbor::Cbor::Bytes(ret_bnds.clone()),
        qnlangc::cbor::Cbor::Bytes(callee_blocks.clone()),
    ])]).encode();
    let key9_entry_len = 1 + key9_value.len(); // key byte 0x09 + value
    let key8_entry_len = 2; // 08 80
    let tail_len = key8_entry_len + key9_entry_len;
    let prefix_len = cbor.len() - k6_item_len - 1 /*key 6 tag 0x06*/ - tail_len - 0;
    // More directly: locate key6 bytes payload position by searching is brittle; report structural sizes.
    println!("T257 byte breakdown: total={} key6_block_bytes_payload={} key6_item_total={} arg_bnds={} ret_bnds={} callee_blocks={} key9_value_encoded={} key8+key9_tail={} (<=640 dynemit cap80)", 
        cbor.len(), k6.len(), k6_item_len, arg_bnds.len(), ret_bnds.len(), callee_blocks.len(), key9_value.len(), tail_len);
    println!("T257 callee record: id={} arg_bnds_len={} ret_bnds_len={} blocks_len={}", callee_id, arg_bnds.len(), ret_bnds.len(), callee_blocks.len());
    let _ = (k9_item_len, prefix_len); // structural markers

    // Write envelope to temp and run both artifacts.
    let mut tmp = std::env::temp_dir();
    tmp.push(format!("qnl_t257_key9_probe_{}.cbor", std::process::id()));
    std::fs::write(&tmp, &cbor).expect("write cbor");

    let rust_out = qnir_out(&tmp, 200);
    let rust_trace = trace_lines(&rust_out);
    let rust_scalar = last_scalar_i128(&rust_out);

    let py_out = python_out(&tmp, 200).expect("python+qnir_ref.py required for parity probe");
    let py_trace = trace_lines(&py_out);
    let py_scalar = last_scalar_i128(&py_out);

    // (1) identical terminal status SUCCESS and identical output scalar 42.
    assert!(rust_out.contains("SUCCESS"), "rust must be SUCCESS:\n{}", rust_out);
    assert!(py_out.contains("SUCCESS"), "python must be SUCCESS:\n{}", py_out);
    assert_eq!(rust_scalar, Some(42), "rust output scalar must be 42:\n{}", rust_out);
    assert_eq!(py_scalar, Some(42), "python output scalar must be 42:\n{}", py_out);

    // (2) exact trace-line agreement / key-lines parity.
    assert!(!rust_trace.is_empty(), "rust trace must be non-empty");
    assert_eq!(rust_trace, py_trace, "rust/python trace parity mismatch\nRUST:\n{}\nPY:\n{}", rust_out, py_out);

    // (3) envelope <= 640B (dynemit cap(80) frame buffer) already asserted; restate explicitly.
    assert!(cbor.len() <= 640);

    let _ = std::fs::remove_file(&tmp);
    println!("T257 PASS: total_bytes={} scalar=42 traces={} rust==python=exact", cbor.len(), rust_trace.len());
}
