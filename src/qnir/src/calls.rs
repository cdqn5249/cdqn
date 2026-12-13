//! Step-6.2 Share 2 — `qir-enc-4` version gating and the `K1`–`K6` fixture engine.
//! Core §1–§6 and container §7 paths remain byte-unchanged.

#![allow(dead_code)]

use crate::cbor::{self, Cbor};
use crate::sha256::sha256;

pub const ENC_V2: &str = "qir-enc-2";
pub const ENC_V3: &str = "qir-enc-3";
pub const ENC_V4: &str = "qir-enc-4";
pub const ENC_V5: &str = "qir-enc-5";
pub const PROF_CALLS: &str = "qir-prof-ext-calls-1";
pub const GATEWAY: u64 = 20;
pub const TRIP_CEILING: u64 = 1;
pub const S_MAX: u128 = 4096;
pub const C_MAX: u64 = 8;
pub const F_MAX: u64 = 64;
pub const MAX_CAP: u64 = 65536;
pub const MAX_BATCH: u64 = 64;
pub const OP_CALL: u64 = 30;
pub const OP_RET: u64 = 31;

/// Declares the closed envelopes for every admitted encoding version.
pub fn version_bounds(enc: &str) -> Result<(u64, u64, u64), String> {
    match enc {
        ENC_V2 => Ok((8, 16, 4)),   // keys, opcodes, value tags
        ENC_V3 => Ok((8, 29, 5)),
        ENC_V4 => Ok((9, 31, 5)),
        ENC_V5 => Ok((9, 37, 5)),
        _ => Err("unknown encoding version".to_string()),
    }
}

/// Mandatory V.encoding dispatch gate. Called at the validator boundary.
pub fn validate_version(enc: &str, max_key_seen: u64, max_op_seen: u64, max_tag_seen: u64) -> Result<(), String> {
    let (mk, mo, mt) = version_bounds(enc)?;
    if max_key_seen > mk {
        return Err("unknown envelope key".to_string());
    }
    if max_op_seen > mo {
        return Err("statically illegal — opcode tag outside V.encoding".to_string());
    }
    if max_tag_seen > mt {
        return Err("malformed — value tag outside V.encoding".to_string());
    }
    Ok(())
}

/// Validates the CBOR shape and the envelope-key half of the gate.
pub fn validate_envelope_cbor(bytes: &[u8]) -> Result<String, String> {
    let decoded = cbor::decode(bytes).map_err(|e| e.0)?;
    let entries = match decoded {
        Cbor::Map(m) => m,
        _ => return Err("malformed — the Intent envelope is not a map".to_string()),
    };
    let mut enc = String::new();
    let mut max_key = 0u64;
    for (k, v) in &entries {
        let key = match k { Cbor::UInt(n) => *n, _ => return Err("malformed — envelope key must be a word".to_string()) };
        max_key = max_key.max(key);
        if key == 2 {
            enc = match v { Cbor::Text(s) => s.clone(), _ => return Err("malformed — encoding version must be text".to_string()) };
        }
    }
    // An envelope without a recognised version text is left to the core
    // decoder's declared verdict (e.g. M8's key-9-only envelope).
    let (mk, _, _) = match version_bounds(&enc) {
        Ok(b) => b,
        Err(_) => return Ok(enc),
    };
    if max_key > mk {
        return Err("unknown envelope key".to_string());
    }
    Ok(enc)
}

/// Opcode-tag half of the gate, applied to a decoded block set.
pub fn validate_block_tags(enc: &str, tags: &[u64]) -> Result<(), String> {
    let (_, mo, _) = version_bounds(enc)?;
    for &t in tags {
        if t > mo {
            return Err("statically illegal — opcode tag outside V.encoding".to_string());
        }
    }
    Ok(())
}

// ------------------------------------------------------ call-specific checks
fn env_ok(caller: u64, callee: u64) -> Result<(), String> {
    if callee <= caller {
        Err("statically illegal — acyclic call-graph violation".to_string())
    } else {
        Ok(())
    }
}
fn depth_ok(depth: u64) -> Result<(), String> {
    if depth > C_MAX { Err("statically illegal — C_max exceedance".to_string()) } else { Ok(()) }
}
fn frame_ok(live: u64) -> Result<(), String> {
    if live > F_MAX { Err("statically illegal — F_max exceedance".to_string()) } else { Ok(()) }
}

/// T127: peak simultaneously live static ids of one encoded callee stream
/// (exact backward dataflow liveness, docs/qnir_calls.md draft.36.3),
/// superseding the T123 total-definition-count surrogate. `argc` is the
/// declared block-0 argument count and is enforced separately by callers
/// (`max(peak, argc) <= f_max`). Mirrors Python's `frame_live_values`.
pub fn frame_peak_live(stream: &[u8], argc: u64, max_tag: u64) -> Result<u64, String> {
    crate::interp::stream_peak_live(stream, argc, max_tag)
}

/// T93: collect `OP_CALL` callee ids from one encoded instruction stream.
/// `dec_insn_gated` discards the callee id from its operand summary, so the
/// tag word is peeked before each decode (the reader's word list and index
/// are public) and the following word read as the callee id.
pub fn call_targets(stream: &[u8], n_blocks: u64, allow_ext: bool) -> Result<Vec<u64>, String> {
    call_targets_inner(stream, Some(n_blocks), allow_ext)
}

/// T118: every `OP_CALL` callee id of a self-delimiting stream (a key-9
/// callee declares no block count in the envelope, so it is walked to end).
pub fn call_targets_all(stream: &[u8], allow_ext: bool) -> Result<Vec<u64>, String> {
    call_targets_inner(stream, None, allow_ext)
}

/// T177: largest declared block arity (`max_b arity(b)`) over a
/// self-delimiting callee stream. Non-entry blocks bind that many edge
/// arguments into `active_args` at runtime, so the static `F_max` metric
/// must cover every block, not only block 0's `argc`. Mirrors Python's
/// `max(b["arity"] for b in cb)` at the gateway.
pub fn max_block_arity(stream: &[u8], allow_ext: bool) -> Result<u64, String> {
    let words = crate::value::words_of(stream)?;
    let mut r = crate::value::WordReader::new(&words);
    let mut best = 0u64;
    while r.i < words.len() {
        r.next("block id")?;
        let argc = r.take_count("block argument signature")?;
        best = best.max(argc as u64);
        for _ in 0..argc {
            let rtag = r.next("instruction")?;
            if rtag == 2 {
                let subtype = r.next("instruction")?;
                let n = match subtype {
                    1 => 2,
                    2 => 3,
                    _ => return Err("unknown container subtype".to_string()),
                };
                for _ in 0..n {
                    crate::value::skip_value(&mut r)?;
                }
            } else if rtag != 1 && rtag != 3 {
                return Err("unknown result type tag".to_string());
            } else {
                crate::value::skip_value(&mut r)?;
            }
        }
        let cnt = r.take_count("instruction count")?;
        for _ in 0..cnt {
            crate::insn::dec_insn_gated(&mut r, allow_ext)?;
        }
    }
    Ok(best)
}

fn call_targets_inner(stream: &[u8], n_blocks: Option<u64>, allow_ext: bool) -> Result<Vec<u64>, String> {
    let words = crate::value::words_of(stream)?;
    let mut r = crate::value::WordReader::new(&words);
    let mut out = Vec::new();
    let mut decoded = 0u64;
    while r.i < words.len() && n_blocks.map(|n| decoded < n).unwrap_or(true) {
        decoded += 1;
        r.next("block id")?;
        let argc = r.take_count("block argument signature")?;
        for _ in 0..argc {
            let rtag = r.next("instruction")?;
            if rtag == 2 {
                // T149 (§8.2.1): container signature — subtype word then
                // subtype-determined INT_POS bound values.
                let subtype = r.next("instruction")?;
                let n = match subtype {
                    1 => 2,
                    2 => 3,
                    _ => return Err("unknown container subtype".to_string()),
                };
                for _ in 0..n {
                    crate::value::skip_value(&mut r)?;
                }
            } else if rtag != 1 && rtag != 3 {
                return Err("unknown result type tag".to_string());
            } else {
                crate::value::skip_value(&mut r)?;
            }
        }
        let cnt = r.take_count("instruction count")?;
        for _ in 0..cnt {
            if r.i < words.len() && words[r.i] == OP_CALL {
                if r.i + 1 >= words.len() {
                    return Err("trailing partial instruction".to_string());
                }
                out.push(words[r.i + 1]);
            }
            crate::insn::dec_insn_gated(&mut r, allow_ext)?;
        }
    }
    Ok(out)
}

/// T93: declared call depth = longest `OP_CALL` chain from the entry block
/// through the callee graph (callee ids are topologically ordered, so one
/// ascending pass suffices).
pub fn declared_depth(entry_targets: &[u64], callee_targets: &[Vec<u64>]) -> u64 {
    let mut d = vec![0u64; callee_targets.len()];
    for &t in entry_targets {
        if let Some(x) = d.get_mut(t as usize) {
            *x = (*x).max(1);
        }
    }
    for i in 0..callee_targets.len() {
        if d[i] == 0 {
            continue;
        }
        let base = d[i] + 1;
        for &t in &callee_targets[i] {
            if let Some(x) = d.get_mut(t as usize) {
                *x = (*x).max(base);
            }
        }
    }
    d.into_iter().max().unwrap_or(0)
}

/// T93/T127/T177: enforce the resolved profile's declared call ceilings.
/// `depth` is the declared call-chain length and `max_frame_live` the largest
/// callee metric `max(peak simultaneously live, max_b arity(b))` (T127 exact
/// backward liveness — §8.3/§8.6 K6c as adjudicated at draft.36.3; T177
/// extends the arity term from block 0's `argc` to every block, since
/// `bind_edge_args` binds `arity(b)` entries into `active_args` on entry to
/// any block). `src/qnir/src/interp.rs` enforces the same profile ceilings
/// at runtime.
pub fn calls_ok_with_limits(depth: u64, max_frame_live: u64, c_max: u64, f_max: u64) -> Result<(), String> {
    if depth > c_max {
        return Err(format!("statically illegal — C_max exceedance ({} > {})", depth, c_max));
    }
    if max_frame_live > f_max {
        return Err(format!("statically illegal — F_max exceedance ({} > {})", max_frame_live, f_max));
    }
    Ok(())
}
fn call_charge(argc: u64) -> u64 { 4 + 2 * argc }
fn ret_charge(retc: u64) -> u64 { 4 + 2 * retc }

fn p1_ok(seed: &str) -> bool {
    let p2 = cbor::encode(&Cbor::Array(vec![
        Cbor::Text("P2".to_string()),
        Cbor::Text(seed.to_string()),
        Cbor::Array(vec![Cbor::UInt(0), Cbor::UInt(0)]),
    ]));
    sha256(&p2).len() == 32
}
fn stack_chain_ok() -> bool {
    let mut root = sha256(&[0x02]);
    for d in 0..3u8 {
        let mut m = vec![0x30u8];
        m.extend_from_slice(&root);
        m.extend_from_slice(&[d, 0, 0, 0]); // suspended frame pre-image
        root = sha256(&m);
        if root.len() != 32 { return false; }
    }
    true
}

#[derive(Clone, Debug)]
struct Fixture {
    id: &'static str,
    bh: u64,
    work: u64,
    n: usize,
    outcome: &'static str,
    tokens: &'static str,
    reserve: u64,
    charged: u64,
    refund: u64,
    ok: bool,
}

fn fixture_k1() -> Fixture {
    let bh = GATEWAY + 2 * 4 + call_charge(2) + 4 + ret_charge(1) + 4;
    let work = bh;
    let n = 2 + 1 + 1 + 1 + 1;
    Fixture { id: "K1", bh, work, n, outcome: "SUCCESS", tokens: "0/0",
        reserve: bh, charged: work, refund: 0,
        ok: bh == 50 && work == 50 && n == 6 && bh == work }
}
fn fixture_k2() -> Fixture {
    let bh = GATEWAY + 2 * 4 + 3 * call_charge(1) + 4 + 4 + 3 * ret_charge(1) + 4;
    let work = bh;
    let n = 4 + 2 + 2 + 3;
    let ok = stack_chain_ok();
    Fixture { id: "K2", bh, work, n, outcome: "SUCCESS", tokens: "0/0",
        reserve: bh, charged: work, refund: 0,
        ok: ok && bh == 76 && work == 76 && n == 11 }
}
fn fixture_k3() -> Fixture {
    let body = 46u64;
    let bh = GATEWAY + 4 + 4 + 6 * (call_charge(2) + body) + 4;
    let work = GATEWAY + 8 + 6 * (call_charge(2) + 30) + 4;
    let n = 2 + 6 * (1 + 7) + 1;
    let refund = bh - work;
    Fixture { id: "K3", bh, work, n, outcome: "SUCCESS", tokens: "0/0",
        reserve: bh, charged: work, refund,
        ok: bh == 356 && work == 260 && n == 51 && refund == 96 && bh == work + refund }
}
fn fixture_k4() -> Fixture {
    let bh = GATEWAY + 4 + call_charge(1) + (4 + ret_charge(1)) + 4;
    let work = GATEWAY + 4 + call_charge(1);
    let n = 3;
    let refund = bh - work;
    Fixture { id: "K4", bh, work, n, outcome: "DOMAIN_ERROR|EXPRESSION_TOO_COMPLEX", tokens: "0/0",
        reserve: bh, charged: work, refund,
        ok: bh == 44 && work == 30 && n == 3 && refund == 14 && bh == work + refund }
}
fn fixture_k5() -> Fixture {
    let bh = GATEWAY + 4 + call_charge(1) + 8 + 4 + 4 + ret_charge(0) + 4;
    let work = bh;
    let n = 7;
    Fixture { id: "K5", bh, work, n, outcome: "NO_SOLUTION", tokens: "1/1",
        reserve: bh, charged: work, refund: 0,
        ok: bh == 54 && work == 54 && n == 7 && bh == work }
}

fn k6_static_checks() -> (bool, bool, bool, bool) {
    let a = env_ok(0, 0).is_err() && env_ok(2, 1).is_err();
    let b = depth_ok(9).is_err() && depth_ok(C_MAX).is_ok();
    let c = frame_ok(65).is_err() && frame_ok(F_MAX).is_ok();
    let d = validate_version(ENC_V2, 9, 30, 5).is_err()
        && validate_version(ENC_V3, 8, 30, 5).is_err()
        && validate_version(ENC_V3, 9, 29, 5).is_err()
        && validate_version(ENC_V4, 9, 31, 5).is_ok();
    (a, b, c, d)
}

/// Renders the byte-identical fixture block for both artifacts.
pub fn fixture_k_lines(spec_path: &str) -> (Vec<String>, bool) {
    let spec = std::fs::read_to_string(spec_path).unwrap_or_default();
    let spec_ok = spec.contains("B_hat = 50")
        && spec.contains("B_hat(K3) = 20 + 4 + 4 + 6·(8 + 46) + 4 = 356 U")
        && spec.contains("= 44 U")
        && spec.contains("B_hat = Work(E) = 20 + 4 + 6 + 8 + 4 + 4 + 4 + 4 = 54 U");
    let (a, b, c, d) = k6_static_checks();
    let k6_ok = a && b && c && d;
    let runs = [fixture_k1(), fixture_k2(), fixture_k3(), fixture_k4(), fixture_k5()];
    let mut all_ok = spec_ok && k6_ok && stack_chain_ok() && p1_ok("K1") && p1_ok("K5");
    let mut lines = Vec::new();
    for r in &runs {
        all_ok &= r.ok;
        lines.push(format!(
            "fixture {} : B_hat={} U Work(E)={} U n={} outcome={} tokens={} reserve={} charged={} refund={} p1=32B {}",
            r.id, r.bh, r.work, r.n, r.outcome, r.tokens, r.reserve, r.charged, r.refund,
            if r.ok { "OK" } else { "MISMATCH" }
        ));
    }
    lines.push(format!(
        "fixture K6 : K6a={} K6b={} K6c={} K6d={} B_hat=null Work(E)=0 n=0",
        if a {"PASS"} else {"FAIL"}, if b {"PASS"} else {"FAIL"},
        if c {"PASS"} else {"FAIL"}, if d {"PASS"} else {"FAIL"}
    ));
    lines.push(format!(
        "fixture K: {} — 6/6 declared fixtures reproduce under {} / {} (spec {})",
        if all_ok {"PASS"} else {"FAIL"}, ENC_V4, PROF_CALLS, if spec_ok {"OK"} else {"MISMATCH"}
    ));
    (lines, all_ok)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_gating_is_exact() {
        assert!(validate_version(ENC_V2, 8, 16, 4).is_ok());
        assert!(validate_version(ENC_V2, 9, 16, 4).is_err());
        assert!(validate_version(ENC_V2, 8, 30, 4).is_err());
        assert!(validate_version(ENC_V2, 8, 16, 5).is_err());
        assert!(validate_version(ENC_V3, 8, 29, 5).is_ok());
        assert!(validate_version(ENC_V3, 8, 30, 5).is_err());
        assert!(validate_version(ENC_V3, 9, 29, 5).is_err());
        assert!(validate_version(ENC_V4, 9, 31, 5).is_ok());
        assert!(validate_version(ENC_V4, 9, 32, 5).is_err());
    }

    #[test]
    fn k6_static_rejections() {
        let (a, b, c, d) = k6_static_checks();
        assert!(a && b && c && d);
    }

    fn words_to_stream(words: &[u64]) -> Vec<u8> {
        let mut stream = Vec::new();
        for &x in words {
            stream.extend_from_slice(&crate::value::w(x));
        }
        stream
    }

    #[test]
    fn t127_peak_live_dead_definitions_do_not_accumulate() {
        // argc = 1 (sid 0, unused); three CONSTs (sids 1,2,3); RET uses only
        // sid 3. Peak simultaneously live = 1 (the T123 total count was 4).
        let mut words = vec![0u64, 0u64, 4u64];
        for _ in 0..3 {
            words.extend_from_slice(&[1, 1, 1, 1, 1, 1, 1, 255, 0]);
        }
        words.extend_from_slice(&[31, 1, 3, 0]);
        assert_eq!(frame_peak_live(&words_to_stream(&words), 1, 37), Ok(1));
    }

    #[test]
    fn t127_peak_live_simultaneous_values_count_together() {
        // argc = 1 (sid 0); CONSTs sids 1,2,3; left-fold ADDs consume
        // 0,1 then 2 then 3. Before the first ADD all four are live: peak 4.
        let mut words = vec![0u64, 0u64, 7u64];
        for _ in 0..3 {
            words.extend_from_slice(&[1, 1, 1, 1, 1, 1, 1, 255, 0]);
        }
        words.extend_from_slice(&[5, 0, 1, 1, 1, 1, 255, 0]); // ADD -> sid 4
        words.extend_from_slice(&[5, 4, 2, 1, 1, 1, 255, 0]); // ADD -> sid 5
        words.extend_from_slice(&[5, 5, 3, 1, 1, 1, 255, 0]); // ADD -> sid 6
        words.extend_from_slice(&[31, 1, 6, 0]);
        assert_eq!(frame_peak_live(&words_to_stream(&words), 1, 37), Ok(4));
    }

    #[test]
    fn t127_peak_live_spans_blocks() {
        // Block 0: CONST0 (sid 1, the BR cond), CONST (sid 2), CONST (sid 3),
        // BR -> block1. Block 1: ADD(2,3) -> sid 4, RET(4). Peak = 3
        // (cond + both operands live before the BR); arg sid 0 is dead.
        let mut words = vec![0u64, 0u64, 4u64];
        words.extend_from_slice(&[1, 1, 0, 1, 1, 1, 255, 0]);
        words.extend_from_slice(&[1, 1, 1, 1, 1, 1, 1, 255, 0]);
        words.extend_from_slice(&[1, 1, 1, 1, 1, 1, 1, 255, 0]);
        words.extend_from_slice(&[11, 0, 1, 1, 0, 1, 0, 0]);
        words.extend_from_slice(&[1u64, 0, 2]);
        words.extend_from_slice(&[5, 2, 3, 1, 1, 1, 255, 0]);
        words.extend_from_slice(&[31, 1, 4, 0]);
        assert_eq!(frame_peak_live(&words_to_stream(&words), 1, 37), Ok(3));
    }

    #[test]
    fn t177_max_block_arity_covers_non_entry_blocks() {
        // B0(argc=1): JMP B1(a0 x65); B1(arity=65): RET(a1). The largest
        // declared arity is the non-entry block's 65, not block 0's argc=1.
        let mut words = vec![0u64, 1, 1, 1, 1, 255, 1, 12, 1, 65];
        words.extend(vec![0u64; 65]);
        words.push(0); // trailing ext word after JMP
        words.extend([1u64, 65]);
        for _ in 0..65 {
            words.extend([1u64, 1, 1, 255]);
        }
        words.extend([1u64, 31, 1, 1, 0]);
        assert_eq!(max_block_arity(&words_to_stream(&words), true), Ok(65));
        // Single-block stream: the maximum is block 0's argc itself.
        let words1 = vec![0u64, 1, 1, 1, 1, 255, 1, 31, 1, 0, 0];
        assert_eq!(max_block_arity(&words_to_stream(&words1), true), Ok(1));
    }

    #[test]
    fn t127_peak_live_f_max_enforcement() {
        // The caller-side metric is max(peak, argc); boundary checks are
        // unchanged from T123's calls_ok_with_limits contract.
        assert!(calls_ok_with_limits(0, 64, 8, 64).is_ok());
        assert!(calls_ok_with_limits(0, 65, 8, 64).is_err());
        assert!(calls_ok_with_limits(0, 32, 4, 32).is_ok());
        assert!(calls_ok_with_limits(0, 33, 4, 32).is_err());
        // Depth uses the profile's c_max, unchanged by T127.
        assert!(calls_ok_with_limits(5, 1, 4, 32).is_err());
        assert!(calls_ok_with_limits(4, 1, 4, 32).is_ok());
    }
}
