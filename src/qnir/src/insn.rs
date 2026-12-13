//! The §2.6 instruction grammar, block stream, and Intent envelope — the
//! decoder (validator side) and the assembler (source form → canonical
//! encoding, §4.2).
//!
//! Closed tag assignments: opcodes 1–16, condition codes LT 0 … GE 5, token
//! types 1–4 (§2.5's closed vocabulary). Envelope keys are the closed 0–8.

use crate::cbor::{self, Cbor};
pub use crate::value::w;
use crate::value::{
    dec_value, enc_value, skip_value, Value, WordReader,
};

pub const OP_CONST: u64 = 1;
pub const OP_CLOAD: u64 = 2;
pub const OP_TUPLE: u64 = 3;
pub const OP_FIELD: u64 = 4;
pub const OP_ADD: u64 = 5;
pub const OP_SUB: u64 = 6;
pub const OP_MUL: u64 = 7;
pub const OP_DIV: u64 = 8;
pub const OP_MOD: u64 = 9;
pub const OP_CMP: u64 = 10;
pub const OP_BR: u64 = 11;
pub const OP_JMP: u64 = 12;
pub const OP_OBS: u64 = 13;
pub const OP_PROMOTE: u64 = 14;
pub const OP_EMIT: u64 = 15;
pub const OP_HALT: u64 = 16;
// qir-enc-3 / qir-enc-4 extension tags (qnir_containers.md §7.3.1).
pub const OP_ARR_NEW: u64 = 17;
pub const OP_ARR_LEN: u64 = 18;
pub const OP_ARR_GET: u64 = 19;
pub const OP_ARR_SET: u64 = 20;
pub const OP_ARR_BATCH: u64 = 21;
pub const OP_ARR_ROOT: u64 = 22;
pub const OP_TBL_NEW: u64 = 23;
pub const OP_TBL_LEN: u64 = 24;
pub const OP_TBL_GET: u64 = 25;
pub const OP_TBL_AT: u64 = 26;
pub const OP_TBL_SET: u64 = 27;
pub const OP_TBL_BATCH: u64 = 28;
pub const OP_TBL_ROOT: u64 = 29;
pub const OP_CALL: u64 = 30;
pub const OP_RET: u64 = 31;
// qir-enc-5 / qir-prof-ext-bootstrap-1 (§9.2–§9.3).
pub const OP_BAND: u64 = 32;
pub const OP_BOR: u64 = 33;
pub const OP_BXOR: u64 = 34;
pub const OP_BSHL: u64 = 35;
pub const OP_BSHR: u64 = 36;
pub const OP_HASH: u64 = 37;

pub fn op_name(tag: u64) -> Option<&'static str> {
    Some(match tag {
        OP_CONST => "CONST",
        OP_CLOAD => "CLOAD",
        OP_TUPLE => "TUPLE",
        OP_FIELD => "FIELD",
        OP_ADD => "ADD",
        OP_SUB => "SUB",
        OP_MUL => "MUL",
        OP_DIV => "DIV",
        OP_MOD => "MOD",
        OP_CMP => "CMP",
        OP_BR => "BR",
        OP_JMP => "JMP",
        OP_OBS => "OBS",
        OP_PROMOTE => "PROMOTE",
        OP_EMIT => "EMIT",
        OP_HALT => "HALT",
        OP_ARR_NEW => "ARR_NEW",
        OP_ARR_LEN => "ARR_LEN",
        OP_ARR_GET => "ARR_GET",
        OP_ARR_SET => "ARR_SET",
        OP_ARR_BATCH => "ARR_BATCH",
        OP_ARR_ROOT => "ARR_ROOT",
        OP_TBL_NEW => "TBL_NEW",
        OP_TBL_LEN => "TBL_LEN",
        OP_TBL_GET => "TBL_GET",
        OP_TBL_AT => "TBL_AT",
        OP_TBL_SET => "TBL_SET",
        OP_TBL_BATCH => "TBL_BATCH",
        OP_TBL_ROOT => "TBL_ROOT",
        OP_CALL => "OP_CALL",
        OP_RET => "OP_RET",
        OP_BAND => "BAND",
        OP_BOR => "BOR",
        OP_BXOR => "BXOR",
        OP_BSHL => "BSHL",
        OP_BSHR => "BSHR",
        OP_HASH => "Q_HASH",
        _ => return None,
    })
}

pub const CC_LT: u64 = 0;
pub const CC_LE: u64 = 1;
pub const CC_EQ: u64 = 2;
pub const CC_NE: u64 = 3;
pub const CC_GT: u64 = 4;
pub const CC_GE: u64 = 5;

pub fn cc_name(tag: u64) -> Option<&'static str> {
    Some(match tag {
        CC_LT => "LT",
        CC_LE => "LE",
        CC_EQ => "EQ",
        CC_NE => "NE",
        CC_GT => "GT",
        CC_GE => "GE",
        _ => return None,
    })
}

pub fn token_type_name(tag: u64) -> Option<&'static str> {
    Some(match tag {
        1 => "STATUS_LOOKUP_MISS",
        2 => "STATUS_NEG_EVEN_ROOT",
        3 => "EXPRESSION_TOO_COMPLEX",
        4 => "STATUS_DOMAIN_ERROR",
        _ => return None,
    })
}

/// The instruction decode and the assembler cover the closed inventory of
/// sixteen opcodes (§2.3); expansion increment 3 (v0.3.0-draft.16) adds the
/// `TUPLE`/`FIELD`/`EMIT` rows' operand layouts and the `ZOOM` result-type
/// tag to the surface the seed corpus exercised.

#[derive(Clone, Debug)]
pub struct Insn {
    pub tag: u64,
    pub ext: u64,
    /// Operand summary for the static checks (refs, targets, addr index).
    pub refs: Vec<u64>,
    pub targets: Vec<u64>,
    pub addr: Option<u64>,
    /// T180: callee id for `OP_CALL` (tag 30), decoded for in-DP interior
    /// folding in `bhat.rs`; `None` for every other tag.
    pub callee: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct Block {
    pub id: u64,
    pub insns: Vec<Insn>,
}

#[derive(Clone, Debug)]
pub struct Intent {
    pub sem: String,
    pub enc: String,
    pub prof: String,
    pub deps: Vec<Vec<u8>>,
    pub blocks: Vec<Block>,
    /// Declared initial status pool (token type tags, declared order).
    pub pool: Vec<u64>,
    pub n_blocks: u64,
    /// qir-enc-4 key 9: ordered callee records (§8.2). Empty under qir-enc-2/3.
    pub callees: Vec<Cbor>,
}

fn err(verdict: &str) -> String {
    verdict.to_string()
}

/// `bnd` = a result type-tag word followed by one INT_POS bound value.
/// T149: `rtag = 2` is the §8.2.1 container signature
/// (`2, subtype, cap_bnd, elem_bnd` / `key_bnd, val_bnd`); skipping is
/// subtype-determined. Position strictness is enforced by the exec
/// decoder (interp.rs `dec_bound_sig`).
fn skip_bnd(r: &mut WordReader) -> Result<(), String> {
    let rtag = r.next("instruction")?;
    if rtag == 2 {
        let subtype = r.next("instruction")?;
        let n = match subtype {
            1 => 2,
            2 => 3,
            _ => return Err(err("unknown container subtype")),
        };
        for _ in 0..n {
            dec_value(r)?;
        }
        return Ok(());
    }
    if rtag != 1 && rtag != 3 && rtag != 4 && rtag != 5 {
        return Err(err("unknown result type tag"));
    }
    dec_value(r)?;
    Ok(())
}

/// A declared `INT_POS` bound word as `u64` (§9.2 width / §9.3 byte bound).
fn dec_bnd_u64(r: &mut WordReader) -> Result<u64, String> {
    let rtag = r.next("instruction")?;
    if rtag != 1 {
        return Err(err("unknown result type tag"));
    }
    match dec_value(r)? {
        Value::Int { neg: false, mag } => {
            let mut m: u128 = 0;
            for w in mag {
                if m > (u64::MAX as u128) >> 64 {
                    return Err(err("bound out of range"));
                }
                m = (m << 64) | w as u128;
            }
            if m > u64::MAX as u128 {
                Err(err("bound out of range"))
            } else {
                Ok(m as u64)
            }
        }
        _ => Err(err("bound must be a non-negative integer")),
    }
}

/// Strict core-only instruction decode (the standalone M-surface verdicts).
pub fn dec_insn(r: &mut WordReader) -> Result<Insn, String> {
    dec_insn_gated(r, false)
}

/// Gated decode: extension tags 17–31 are admitted only inside a
/// qir-enc-4 Intent envelope (V.encoding gating, qnir_calls.md §8.2).
pub fn dec_insn_gated(r: &mut WordReader, allow_ext: bool) -> Result<Insn, String> {
    let tag = r.next("instruction")?;
    let _name = op_name(tag)
        .ok_or_else(|| err("unknown opcode tag"))?;
    let mut refs = Vec::new();
    let mut targets = Vec::new();
    let mut addr = None;
    let mut callee = None;
    match tag {
        OP_CONST => {
            dec_value(r)?; // imm
            let rtag = r.next("instruction")?;
            // the declared result type over the closed value forms: INT_POS,
            // TUPLE, and — expansion increment 3 — ZOOM
            if rtag != 1 && rtag != 3 && rtag != 4 {
                return Err(err("unknown result type tag"));
            }
            dec_value(r)?; // bound
        }
        OP_CLOAD => {
            let a = r.next("instruction")?;
            let fb = r.next("instruction")?;
            addr = Some(a);
            targets.push(fb);
            let rtag = r.next("instruction")?;
            if rtag != 1 && rtag != 3 {
                return Err(err("unknown result type tag"));
            }
            dec_value(r)?;
        }
        OP_ADD | OP_SUB | OP_MUL | OP_DIV | OP_MOD => {
            refs.push(r.next("instruction")?);
            refs.push(r.next("instruction")?);
            let rtag = r.next("instruction")?;
            if rtag != 1 && rtag != 3 {
                return Err(err("unknown result type tag"));
            }
            dec_value(r)?;
        }
        OP_CMP => {
            refs.push(r.next("instruction")?);
            refs.push(r.next("instruction")?);
            dec_value(r)?; // range lo
            dec_value(r)?; // range hi
        }
        OP_TUPLE => {
            // cnt (k), then k field declarations (rtag word + bound value)
            // in field order, then k component references in field order
            let k = r.take_count("tuple field count")?;
            for _ in 0..k {
                let rtag = r.next("instruction")?;
                if rtag != 1 && rtag != 3 && rtag != 4 {
                    return Err(err("unknown result type tag"));
                }
                dec_value(r)?;
            }
            for _ in 0..k {
                refs.push(r.next("instruction")?);
            }
        }
        OP_FIELD => {
            // ref, idx
            refs.push(r.next("instruction")?);
            r.next("instruction")?; // the declared field index
        }
        OP_EMIT => {
            // cnt (the declared kind immediate), cnt (k), then k refs
            r.next("instruction")?; // the declared kind
            let k = r.take_count("emit reference count")?;
            for _ in 0..k {
                refs.push(r.next("instruction")?);
            }
        }
        OP_BR => {
            let c = r.next("instruction")?;
            if cc_name(c).is_none() {
                return Err(err("unknown condition code"));
            }
            refs.push(r.next("instruction")?);
            let (t, _tr) = dec_edge(r)?;
            targets.push(t);
            let (f, _fr) = dec_edge(r)?;
            targets.push(f);
        }
        OP_JMP => {
            let (t, _tr) = dec_edge(r)?;
            targets.push(t);
        }
        OP_OBS => {
            let t = r.next("instruction")?;
            if token_type_name(t).is_none() {
                return Err(err("unknown token type tag"));
            }
            dec_value(r)?;
            dec_value(r)?;
        }
        OP_PROMOTE | OP_HALT => {}
        OP_ARR_NEW | OP_TBL_NEW if allow_ext => {
            skip_bnd(r)?; // cap_bnd
            skip_bnd(r)?; // elem_bnd
        }
        OP_ARR_LEN | OP_TBL_LEN if allow_ext => {
            refs.push(r.next("instruction")?);
            skip_bnd(r)?;
        }
        OP_ARR_ROOT | OP_TBL_ROOT if allow_ext => {
            refs.push(r.next("instruction")?);
        }
        OP_ARR_GET | OP_TBL_AT if allow_ext => {
            refs.push(r.next("instruction")?);
            refs.push(r.next("instruction")?);
            skip_bnd(r)?;
            if tag == OP_TBL_AT { skip_bnd(r)?; }
        }
        OP_TBL_GET if allow_ext => {
            refs.push(r.next("instruction")?); // tbl
            refs.push(r.next("instruction")?); // key
            let fb = r.next("instruction")?; // fallback_blk
            targets.push(fb);
            skip_bnd(r)?; // val bound
        }
        OP_ARR_SET | OP_TBL_SET if allow_ext => {
            refs.push(r.next("instruction")?);
            refs.push(r.next("instruction")?);
            refs.push(r.next("instruction")?);
        }
        OP_ARR_BATCH | OP_TBL_BATCH if allow_ext => {
            refs.push(r.next("instruction")?); // arr/tbl
            refs.push(r.next("instruction")?); // batch tuple ref
            r.take_count("batch count")?;
        }
        OP_CALL if allow_ext => {
            // qir-enc-4: 30, cnt(callee_id), cnt(argc), argc×ref,
            // cnt(retc), retc×bnd, ext  (§8.3).
            callee = Some(r.next("instruction")?); // callee_id (T180)
            let argc = r.take_count("call argument count")?;
            for _ in 0..argc { refs.push(r.next("instruction")?); }
            let retc = r.take_count("call return count")?;
            for _ in 0..retc {
                skip_bnd(r)?;
            }
        }
        OP_RET if allow_ext => {
            let retc = r.take_count("return reference count")?;
            for _ in 0..retc { refs.push(r.next("instruction")?); }
        }
        OP_BAND | OP_BOR | OP_BXOR | OP_BSHL | OP_BSHR if allow_ext => {
            // §9.2: ref, ref, bnd(w), ext.
            refs.push(r.next("instruction")?);
            refs.push(r.next("instruction")?);
            addr = Some(dec_bnd_u64(r)?);
        }
        OP_HASH if allow_ext => {
            // §9.3: ref, cnt(b_bnd), ext.
            refs.push(r.next("instruction")?);
            addr = Some(r.next("instruction")?);
        }
        _ => return Err(err("unknown opcode tag")),
    }
    let ext = r.next("instruction")?;
    Ok(Insn {
        tag,
        ext,
        refs,
        targets,
        addr,
        callee,
    })
}

/// edge = blk word, arity cnt word, then exactly arity ref words (§2.6).
fn dec_edge(r: &mut WordReader) -> Result<(u64, Vec<u64>), String> {
    let blk = r.next("instruction")?;
    let arity = r.take_count("edge")?;
    let mut refs = Vec::with_capacity(arity);
    for _ in 0..arity {
        refs.push(r.next("instruction")?);
    }
    Ok((blk, refs))
}

/// Decodes the instruction stream: per block its id, argument signature,
/// instruction count, and instructions in declared operand order (§2.6).
pub fn decode_stream(stream: &[u8], n_blocks: u64) -> Result<Vec<Block>, String> {
    decode_stream_gated(stream, n_blocks, false)
}

pub fn decode_stream_gated(stream: &[u8], n_blocks: u64, allow_ext: bool) -> Result<Vec<Block>, String> {
    let words = crate::value::words_of(stream)?;
    let mut r = WordReader::new(&words);
    let mut blocks = Vec::new();
    for _ in 0..n_blocks {
        let first = blocks.is_empty();
        blocks.push(dec_one_block(&mut r, allow_ext, first)?);
    }
    if r.i != words.len() {
        return Err(err("trailing partial instruction"));
    }
    Ok(blocks)
}

/// T118: decode every block of a self-delimiting stream. A key-9 callee
/// stream declares no block count in the envelope, so it is decoded until
/// its words are exhausted (the same rule the execution decoder applies).
pub fn decode_stream_to_end(stream: &[u8], allow_ext: bool) -> Result<Vec<Block>, String> {
    let words = crate::value::words_of(stream)?;
    let mut r = WordReader::new(&words);
    let mut blocks = Vec::new();
    while r.i < words.len() {
        let first = blocks.is_empty();
        blocks.push(dec_one_block(&mut r, allow_ext, first)?);
    }
    Ok(blocks)
}

fn dec_one_block(r: &mut WordReader, allow_ext: bool, _first_block: bool) -> Result<Block, String> {
    let id = r.next("instruction")?;
    let arity = r.take_count("block argument signature")?;
    for _ in 0..arity {
        let t = r.next("instruction")?;
        if t == 2 && allow_ext {
            // T149/T188 (§8.2.1): container signature at a callee block 0,
            // and on intra-frame block arguments (blocks >= 0, entry and
            // callee streams); skip subtype-determined INT_POS bound
            // values. Position strictness beyond this walk is enforced by
            // the exec decoder.
            let subtype = r.next("instruction")?;
            let n = match subtype {
                1 => 2,
                2 => 3,
                _ => return Err(err("unknown container subtype")),
            };
            for _ in 0..n {
                skip_value(r)?;
            }
        } else if t != 1 && t != 3 {
            return Err(err("unknown result type tag"));
        } else {
            skip_value(r)?;
        }
    }
    let cnt = r.take_count("instruction count")?;
    let mut insns = Vec::with_capacity(cnt);
    for _ in 0..cnt {
        insns.push(dec_insn_gated(r, allow_ext)?);
    }
    Ok(Block {
        id,
        insns,
    })
}

/// T115: static edge well-formedness over one encoded block stream.
///
/// The stream is walked once: each block's declared argument arity is
/// recorded, then every `BR`/`JMP` edge is read from its instruction span
/// (the real decoder consumes the instruction; the span is re-read for the
/// edge's `(blk, arity, refs)` operands). Every edge target must be a declared
/// block, and an edge's inline arity must equal the target block's argument
/// arity whenever the target is a non-entry block (`target > 0`) or the edge
/// supplies arguments (`arity > 0`). An argument-free edge into block 0 is
/// the legacy `OP_CALL`-bound callee-entry shape and stays admitted
/// (`docs/qnir_calls.md` §8.2), preserving the committed fixtures.
pub fn validate_stream_edges(stream: &[u8], n_blocks: u64, allow_ext: bool) -> Result<(), String> {
    let words = crate::value::words_of(stream)?;
    let mut r = WordReader::new(&words);
    let mut block_arity: Vec<u64> = Vec::new();
    let mut edges: Vec<(usize, u64, Vec<u64>)> = Vec::new();
    for _ in 0..n_blocks {
        r.next("instruction")?; // block id
        let arity = r.take_count("block argument signature")?;
        for _ in 0..arity {
            let t = r.next("instruction")?;
            if t == 2 && allow_ext {
                // T188: intra-frame container signature; skip subtype and
                // its subtype-determined INT_POS bound values.
                let subtype = r.next("instruction")?;
                let n = match subtype {
                    1 => 2,
                    2 => 3,
                    _ => return Err(err("unknown container subtype")),
                };
                for _ in 0..n {
                    skip_value(&mut r)?;
                }
            } else if t != 1 && t != 3 {
                return Err(err("unknown result type tag"));
            } else {
                skip_value(&mut r)?;
            }
        }
        block_arity.push(arity as u64);
        let cnt = r.take_count("instruction count")?;
        for _ in 0..cnt {
            let start = r.i;
            let tag = words[r.i];
            dec_insn_gated(&mut r, allow_ext)?;
            let end = r.i; // trailing ext word included
            let mut e = start + 1;
            match tag {
                OP_BR => {
                    e += 2; // cc, cond
                    for _ in 0..2 {
                        let blk = words[e];
                        let a = words[e + 1];
                        let args = words[e + 2..e + 2 + a as usize].to_vec();
                        edges.push((block_arity.len() - 1, blk, args));
                        e += 2 + a as usize;
                    }
                }
                OP_JMP => {
                    let blk = words[e];
                    let a = words[e + 1];
                    let args = words[e + 2..e + 2 + a as usize].to_vec();
                    edges.push((block_arity.len() - 1, blk, args));
                }
                _ => {}
            }
            debug_assert!(e <= end);
        }
    }
    for (src, tgt, args) in edges {
        let t = tgt as usize;
        if t >= block_arity.len() {
            return Err(format!(
                "REJECTION_BY_GATEWAY edge target {} of block {} is outside the {} decoded block(s)",
                tgt, src, block_arity.len()
            ));
        }
        let want = block_arity[t] as usize;
        if (t > 0 || !args.is_empty()) && args.len() != want {
            return Err(format!(
                "REJECTION_BY_GATEWAY edge arity {} does not match target block {}'s argument arity {} (block {})",
                args.len(), tgt, want, src
            ));
        }
    }
    Ok(())
}

// ------------------------------------------------------------- the assembler

/// A parsed source instruction (the goldens' textual grammar).
#[derive(Clone, Debug)]
pub enum SrcInsn {
    Const {
        imm: Value,
        bound: i128,
        /// the declared result type tag: 1 (int), 3 (tuple), 4 (zoom)
        rtag: u64,
    },
    Tuple {
        /// (rtag, bound) per field, in field order
        fields: Vec<(u64, i128)>,
        refs: Vec<u64>,
    },
    Field {
        a: u64,
        idx: u64,
    },
    Emit {
        kind: u64,
        refs: Vec<u64>,
    },
    Cload {
        addr: u64,
        fallback: u64,
        bound: i128,
    },
    Arith {
        tag: u64,
        a: u64,
        b: u64,
        bound: i128,
    },
    Cmp {
        a: u64,
        b: u64,
        lo: i128,
        hi: i128,
    },
    Br {
        cc: u64,
        cond: u64,
        true_blk: u64,
        /// T115: edge argument refs (empty is the legacy arity-0 form).
        true_args: Vec<u64>,
        false_blk: u64,
        false_args: Vec<u64>,
    },
    Jmp {
        target: u64,
        /// T115: edge argument refs (empty is the legacy arity-0 form).
        args: Vec<u64>,
    },
    Obs {
        ttype: u64,
        lo: i128,
        hi: i128,
    },
    Promote,
    Halt,
}

fn enc_bound(rtag: u64, bound: i128) -> Vec<u8> {
    // result declaration: the type-tag word followed by one bound value
    // encoding, an INT_POS upper bound (§2.6)
    let mut v = w(rtag);
    v.extend_from_slice(&enc_value(&Value::int(bound)));
    v
}

/// Encodes one source instruction: opcode tag word, declared operand fields
/// in declared order, one uniform trailing ext word (§2.6).
pub fn enc_insn(s: &SrcInsn) -> Vec<u8> {
    let (tag, mut body) = match s {
        SrcInsn::Const {
            imm,
            bound,
            rtag,
        } => {
            let mut b = enc_value(imm);
            b.extend_from_slice(&enc_bound(*rtag, *bound));
            (OP_CONST, b)
        }
        SrcInsn::Tuple { fields, refs } => {
            let mut b = w(refs.len() as u64);
            for (rtag, bound) in fields {
                b.extend_from_slice(&enc_bound(*rtag, *bound));
            }
            for r in refs {
                b.extend_from_slice(&w(*r));
            }
            (OP_TUPLE, b)
        }
        SrcInsn::Field { a, idx } => {
            let mut b = w(*a);
            b.extend_from_slice(&w(*idx));
            (OP_FIELD, b)
        }
        SrcInsn::Emit { kind, refs } => {
            let mut b = w(*kind);
            b.extend_from_slice(&w(refs.len() as u64));
            for r in refs {
                b.extend_from_slice(&w(*r));
            }
            (OP_EMIT, b)
        }
        SrcInsn::Cload {
            addr,
            fallback,
            bound,
        } => {
            let mut b = w(*addr);
            b.extend_from_slice(&w(*fallback));
            b.extend_from_slice(&enc_bound(1, *bound));
            (OP_CLOAD, b)
        }
        SrcInsn::Arith { tag, a, b, bound } => {
            let mut bb = w(*a);
            bb.extend_from_slice(&w(*b));
            bb.extend_from_slice(&enc_bound(1, *bound));
            (*tag, bb)
        }
        SrcInsn::Cmp { a, b, lo, hi } => {
            let mut bb = w(*a);
            bb.extend_from_slice(&w(*b));
            bb.extend_from_slice(&enc_value(&Value::int(*lo)));
            bb.extend_from_slice(&enc_value(&Value::int(*hi)));
            (OP_CMP, bb)
        }
        SrcInsn::Br {
            cc,
            cond,
            true_blk,
            true_args,
            false_blk,
            false_args,
        } => {
            let mut bb = w(*cc);
            bb.extend_from_slice(&w(*cond));
            bb.extend_from_slice(&w(*true_blk));
            bb.extend_from_slice(&w(true_args.len() as u64));
            for a in true_args {
                bb.extend_from_slice(&w(*a));
            }
            bb.extend_from_slice(&w(*false_blk));
            bb.extend_from_slice(&w(false_args.len() as u64));
            for a in false_args {
                bb.extend_from_slice(&w(*a));
            }
            (OP_BR, bb)
        }
        SrcInsn::Jmp { target, args } => {
            let mut bb = w(*target);
            bb.extend_from_slice(&w(args.len() as u64));
            for a in args {
                bb.extend_from_slice(&w(*a));
            }
            (OP_JMP, bb)
        }
        SrcInsn::Obs { ttype, lo, hi } => {
            let mut bb = w(*ttype);
            bb.extend_from_slice(&enc_value(&Value::int(*lo)));
            bb.extend_from_slice(&enc_value(&Value::int(*hi)));
            (OP_OBS, bb)
        }
        SrcInsn::Promote => (OP_PROMOTE, Vec::new()),
        SrcInsn::Halt => (OP_HALT, Vec::new()),
    };
    let mut out = w(tag);
    out.append(&mut body);
    out.extend_from_slice(&w(0)); // trailing ext word: no extension
    out
}

/// The Intent envelope: deterministic CBOR map, closed keys 0–8 (§2.6).
/// `deps` carries the declared content addresses (§2.1's D declarations);
/// `pool` carries the declared initial status pool's token type tags.
pub fn enc_envelope(
    sem: &str,
    enc_v: &str,
    prof: &str,
    deps: &[Vec<u8>],
    n_blocks: u64,
    stream: &[u8],
    pool: &[u64],
) -> Vec<u8> {
    let entries = vec![
        (Cbor::UInt(0), Cbor::Bytes(b"QnIR-Intent".to_vec())),
        (Cbor::UInt(1), Cbor::Text(sem.to_string())),
        (Cbor::UInt(2), Cbor::Text(enc_v.to_string())),
        (Cbor::UInt(3), Cbor::Text(prof.to_string())),
        (
            Cbor::UInt(4),
            Cbor::Array(deps.iter().map(|d| Cbor::Bytes(d.clone())).collect()),
        ),
        (Cbor::UInt(5), Cbor::UInt(n_blocks)),
        (Cbor::UInt(6), Cbor::Bytes(stream.to_vec())),
        (Cbor::UInt(7), Cbor::Array(Vec::new())), // EXT side table (empty)
        (
            Cbor::UInt(8),
            Cbor::Array(pool.iter().map(|t| Cbor::UInt(*t)).collect()),
        ),
    ];
    cbor::encode(&Cbor::Map(entries))
}

// ---------------------------------------------------- envelope decode + checks

/// P14 (expansion increment 5): the declared `EXT` side-table payload
/// reading — the empty payload reads as no content, any other payload as
/// exactly one complete §2.6 value encoding with no trailing bytes.
pub fn check_ext_payload(payload: &[u8]) -> Result<(), String> {
    if payload.is_empty() {
        return Ok(());
    }
    let words = crate::value::words_of(payload)?;
    let mut r = WordReader::new(&words);
    dec_value(&mut r)?;
    if r.i != words.len() {
        return Err(
            "trailing bytes after the record's value payload".to_string()
        );
    }
    Ok(())
}

/// P14: the record structure (a two-element [index, payload] array), the
/// committed duplicate-key rule over the record index words (the bitmask's
/// selection target), and the payload reading of every record.
pub fn check_ext_table(items: &[Cbor]) -> Result<(), String> {
    let mut seen: std::collections::HashSet<u64> = std::collections::HashSet::new();
    for it in items {
        let pair = match it {
            Cbor::Array(p) if p.len() == 2 => p,
            _ => {
                return Err(
                    err("the EXT record structure is not [index, payload]")
                );
            }
        };
        let idx = match &pair[0] {
            Cbor::UInt(n) => *n,
            _ => return Err(err("the EXT record index must be a word")),
        };
        let payload = match &pair[1] {
            Cbor::Bytes(b) => b,
            _ => return Err(err("the EXT record payload must be a byte string")),
        };
        if !seen.insert(idx) {
            return Err(err("duplicate side-table record index"));
        }
        check_ext_payload(payload)?;
    }
    Ok(())
}

/// The Family M / EXT surface: the bytes carry either one record (a
/// two-element array whose first element is the index word) or a side
/// table (an array of records).
pub fn check_ext_record_or_table(bytes: &[u8]) -> Result<(), String> {
    let decoded = cbor::decode(bytes).map_err(|e| e.0)?;
    let items = match decoded {
        Cbor::Array(items) => items,
        _ => {
            return Err(
                err("the EXT record structure is not [index, payload]")
            );
        }
    };
    if matches!(items.first(), Some(Cbor::UInt(_))) {
        check_ext_table(&[Cbor::Array(items)])
    } else {
        check_ext_table(&items)
    }
}

/// Decodes an Intent envelope with every declared static surface typed:
/// unknown envelope key (M8), duplicate envelope key (M11, in cbor::decode),
/// missing profile reference (§2.1), unknown token type tag (M12), unknown
/// opcode tag (M1), unknown condition code (M7), trailing partial
/// instruction (M10), structural bounds (M5), and the dangling side-table
/// reference (M9, statically illegal per §2.1).
pub fn decode_envelope(bytes: &[u8]) -> Result<Intent, String> {
    let decoded = cbor::decode(bytes).map_err(|e| e.0)?;
    let entries = match decoded {
        Cbor::Map(entries) => entries,
        _ => return Err(err("the Intent envelope is not a map")),
    };
    let mut fields: [Option<Cbor>; 10] = Default::default();
    for (k, v) in entries {
        let ki = match k {
            Cbor::UInt(n) if n <= 9 => n as usize,
            _ => return Err(err("unknown envelope key")),
        };
        if fields[ki].is_some() {
            return Err(err("duplicate envelope key"));
        }
        fields[ki] = Some(v);
    }
    // An envelope carrying only key 9 (no closed core fields) is the M8
    // malformed surface: unknown envelope key, regardless of version text.
    if fields[9].is_some() && fields[2].is_none() {
        return Err(err("unknown envelope key"));
    }
    let domain = match fields[0].take() {
        Some(Cbor::Bytes(b)) if b == b"QnIR-Intent" => b,
        _ => return Err(err("unknown domain tag")),
    };
    let _ = domain;
    let sem = take_text(&mut fields[1], "semantics version")?;
    let enc_v = take_text(&mut fields[2], "encoding version")?;
    // qir-enc-4's key 9 and extension tags are gated by V.encoding: under
    // qir-enc-2/3 they remain unknown (the committed M8/M1 verdicts).
    if enc_v != "qir-enc-4" && enc_v != "qir-enc-5" {
        if fields[9].is_some() {
            return Err(err("unknown envelope key"));
        }
    }
    // a profile reference present is a static legality rule (§2.1)
    let prof = match fields[3].take() {
        Some(Cbor::Text(s)) => s,
        _ => return Err(err("missing profile reference")),
    };
    let deps = match fields[4].take() {
        Some(Cbor::Array(items)) => {
            let mut out = Vec::new();
            for it in items {
                match it {
                    Cbor::Bytes(b) => out.push(b),
                    _ => return Err(err("dependency entries must be byte strings")),
                }
            }
            out
        }
        _ => return Err(err("the dependency list must be an array")),
    };
    let n_blocks = match fields[5].take() {
        Some(Cbor::UInt(n)) => n,
        _ => return Err(err("the block count must be a word")),
    };
    let stream = match fields[6].take() {
        Some(Cbor::Bytes(b)) => b,
        _ => return Err(err("the instruction stream must be a byte string")),
    };
    let ext_table = match fields[7].take() {
        Some(Cbor::Array(items)) => {
            // P14 (expansion increment 5): the declared record structure,
            // unique record index words, and the payload reading of every
            // record
            check_ext_table(&items)?;
            items
        }
        _ => return Err(err("the EXT side table must be an array")),
    };
    let pool = match fields[8].take() {
        Some(Cbor::Array(items)) => {
            let mut out = Vec::new();
            for it in items {
                match it {
                    Cbor::UInt(t) => {
                        // token type tags are the closed vocabulary of §2.5
                        if token_type_name(t).is_none() {
                            return Err(err("unknown token type tag"));
                        }
                        out.push(t);
                    }
                    _ => return Err(err("pool entries must be token type tag words")),
                }
            }
            out
        }
        _ => return Err(err("the declared initial status pool must be an array")),
    };
    // qir-enc-4 key 9: ordered, four-element callee records (§8.2).
    let callees = match fields[9].take() {
        Some(Cbor::Array(items)) => {
            for it in &items {
                match it {
                    Cbor::Array(f)
                        if f.len() == 4
                            && matches!(f[0], Cbor::UInt(_))
                            && matches!(f[1], Cbor::Bytes(_))
                            && matches!(f[2], Cbor::Bytes(_))
                            && matches!(f[3], Cbor::Bytes(_)) => {}
                    _ => return Err(err("malformed callee record")),
                }
            }
            items
        }
        None => Vec::new(),
        _ => return Err(err("the callee table must be an array")),
    };
    let allow_ext = enc_v != "qir-enc-2";
    let max_tag = match enc_v.as_str() {
        "qir-enc-5" => 37,
        "qir-enc-4" => 31,
        "qir-enc-3" => 29,
        _ => 16,
    };
    let blocks = decode_stream_gated(&stream, n_blocks, allow_ext)?;
    for b in &blocks {
        for i in &b.insns {
            if i.tag > max_tag {
                return Err(err("unknown opcode tag"));
            }
        }
    }

    // every flag combination known and every EXT side-table reference
    // resolving (§2.1): an ext bit set beyond the side table is a dangling
    // reference — statically illegal (M9)
    for b in &blocks {
        for i in &b.insns {
            for bit in 0..64 {
                if i.ext & (1u64 << bit) != 0 && bit as usize >= ext_table.len() {
                    return Err(err("dangling side-table reference"));
                }
            }
        }
    }
    Ok(Intent {
        sem,
        enc: enc_v,
        prof,
        deps,
        blocks,
        pool,
        n_blocks,
        callees,
    })
}

fn take_text(f: &mut Option<Cbor>, what: &str) -> Result<String, String> {
    match f.take() {
        Some(Cbor::Text(s)) => Ok(s),
        _ => Err(err(&format!("the {} must be text", what))),
    }
}

/// The validator's static operand checks (§2.1–§2.3 static legality, §3.2
/// dispatch-time bounds): reference ids dense over the Intent's
/// value-defining instructions (P10), cited addresses present in the
/// declared dependency list, and control targets inside the block graph.
pub fn static_checks(intent: &Intent) -> Result<usize, String> {
    // static value ids are dense words over the Intent's value-defining
    // instructions in block-then-index scan order (§2.6, parameter P10)
    let defining: [u64; 11] = [
        OP_CONST, OP_CLOAD, OP_TUPLE, OP_FIELD, OP_ADD, OP_SUB, OP_MUL, OP_DIV, OP_MOD,
        OP_CMP, OP_OBS,
    ];
    let mut defining_count: usize = 0;
    for b in &intent.blocks {
        for i in &b.insns {
            if defining.contains(&i.tag) {
                defining_count += 1;
            }
        }
    }
    for b in &intent.blocks {
        for i in &b.insns {
            for ref_id in &i.refs {
                if *ref_id as usize >= defining_count {
                    return Err(format!(
                        "reference {} exceeds the declared static value ids",
                        ref_id
                    ));
                }
            }
            for t in &i.targets {
                if *t >= intent.n_blocks {
                    return Err(format!("target block {} is not declared", t));
                }
            }
            if let Some(a) = i.addr {
                if a as usize >= intent.deps.len() {
                    return Err(format!(
                        "address {} is not in the declared dependency list",
                        a
                    ));
                }
            }
        }
    }
    Ok(defining_count)
}
