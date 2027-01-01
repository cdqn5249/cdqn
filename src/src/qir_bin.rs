//! `QNL\0QIR` binary payload codec (Spec 16 v2) + Spec 17 v2 static opcode,
//! capability, mode, DAG-order, and linear-token validator.
//! Pure Rust std, zero external crates, zero unsafe code.

use std::collections::HashSet;

use crate::{encode_qir_header, parse_and_check_qir, LoadError, DEFAULT_ALG_ALLOWLIST};
use crate::mod_pk::is_prime_u64;

pub const ALG_SHA3_256: u8 = 0x02;
const MAX_REGION_DEPTH: u32 = 32;

// Type tags (Spec 16 v2 §1)
pub const TY_BIT: u8 = 0x01;
pub const TY_UINT: u8 = 0x02;
pub const TY_INT: u8 = 0x03;
pub const TY_SCALED: u8 = 0x04;
pub const TY_RAT: u8 = 0x05;
pub const TY_EXACT_REAL: u8 = 0x06;
pub const TY_BOOL: u8 = 0x07;
pub const TY_BOOL3: u8 = 0x08;
pub const TY_FUEL: u8 = 0x09;
pub const TY_MOD_PK: u8 = 0x0A;
pub const TY_TENSOR: u8 = 0x0B;
pub const TY_VARIANT: u8 = 0x0C;
pub const TY_TUPLE: u8 = 0x0D;
pub const TY_BYTES: u8 = 0x0E;
pub const TY_DEV_TOK: u8 = 0x0F;
pub const TY_IO_TOK: u8 = 0x10;

// Capability bitmasks
pub const CAP_NONE: u32 = 0;
pub const CAP_SHARE: u32 = 1 << 0;
pub const CAP_MMIO: u32 = 1 << 1;
pub const CAP_DMA: u32 = 1 << 2;
pub const CAP_ATOMIC: u32 = 1 << 3;
pub const CAP_PRIV: u32 = 1 << 4;
pub const CAP_FS_RO: u32 = 1 << 5;
pub const CAP_FS_RW: u32 = 1 << 6;
pub const CAP_STDIO: u32 = 1 << 7;

// Mode bytes (Spec 17 v2 §1)
pub const MODE_NONE: u8 = 0x00;
pub const MODE_WRAP: u8 = 0x01;
pub const MODE_SAT: u8 = 0x02;
pub const MODE_CHECKED: u8 = 0x03;
pub const MODE_CMP_EQ: u8 = 0x04;
pub const MODE_CMP_LT: u8 = 0x05;
pub const MODE_CMP_GT: u8 = 0x06;
pub const MODE_MMIO_RO: u8 = 0x10;
pub const MODE_MMIO_WO: u8 = 0x11;
pub const MODE_MMIO_RW: u8 = 0x12;
pub const MODE_MMIO_W1C: u8 = 0x13;

// Core / Mod[p,k] / host / target opcodes (Spec 11 v3 & Spec 16 v2)
pub const OP_CONST: u8 = 0x01;
pub const OP_TO_RAT: u8 = 0x02;
pub const OP_TO_REAL: u8 = 0x03;
pub const OP_REFINE: u8 = 0x04;
pub const OP_UNIT_I: u8 = 0x05;
pub const OP_ADD: u8 = 0x06;
pub const OP_SUB: u8 = 0x07;
pub const OP_MUL: u8 = 0x08;
pub const OP_DIV_QR: u8 = 0x09;
pub const OP_CMP: u8 = 0x0A;
pub const OP_VARIANT: u8 = 0x0B;
pub const OP_MATCH: u8 = 0x0C;
pub const OP_FN: u8 = 0x0D;
pub const OP_CALL: u8 = 0x0E;
pub const OP_LOOP: u8 = 0x0F;
pub const OP_RET: u8 = 0x10;
pub const OP_TENSOR_MK: u8 = 0x11;
pub const OP_TENSOR_IDX: u8 = 0x12;
pub const OP_TENSOR_CONTRACT: u8 = 0x13;
pub const OP_SHARE: u8 = 0x14;
pub const OP_PROJ: u8 = 0x15;
pub const OP_REWRITE: u8 = 0x20;
pub const OP_APPLY_LEMMA: u8 = 0x21;
pub const OP_MOD_ADD: u8 = 0x22;
pub const OP_MOD_SUB: u8 = 0x23;
pub const OP_MOD_MUL: u8 = 0x24;
pub const OP_MOD_NEG: u8 = 0x25;
pub const OP_MOD_INV: u8 = 0x26;
pub const OP_MOD_POW: u8 = 0x27;
pub const OP_BAL: u8 = 0x28;
pub const OP_VP_K: u8 = 0x29;
pub const OP_HENSEL_STEP: u8 = 0x2A;
pub const OP_CRT_PAIR: u8 = 0x2B;
pub const OP_BYTES_SLICE: u8 = 0x30;
pub const OP_IO_READ: u8 = 0x31;
pub const OP_IO_WRITE: u8 = 0x32;
pub const OP_IO_PRINT: u8 = 0x33;
pub const OP_MMIO_READ: u8 = 0xF0;
pub const OP_MMIO_WRITE: u8 = 0xF1;
pub const OP_MMIO_RMW: u8 = 0xF2;
pub const OP_DMA_XFER: u8 = 0xF3;
pub const OP_ATOMIC_FENCE: u8 = 0xF4;
pub const OP_RAW_ASM: u8 = 0xF5;

#[derive(Debug, PartialEq, Eq)]
pub enum QirBinError {
    Load(LoadError),
    Eof,
    InvalidTag(&'static str),
    LinearTokenReused(u32),
    McuHostIoForbidden(u8),
    InvalidModeForOpcode(u8, u8),
    CapDenied(u32),
    ArgOutOfBounds(u32),
    UnknownOpcode(u8),
}

#[derive(Debug, PartialEq, Eq)]
pub struct ConstEntry {
    pub kind: u8,
    pub data: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct TypeEntry {
    pub tag: u8,
    pub arg0: u32,
    pub arg1: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ArgRef {
    pub is_node: u8, // 1 = node output idx, 0 = const_pool idx
    pub idx: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct NodeRec {
    pub out_ty_ids: Vec<u32>,
    pub opcode: u8,
    pub mode: u8,
    pub args: Vec<ArgRef>,
    pub site_const: u32,
    pub cap_mask: u32,
    pub fuel: [u64; 6],
    pub sub_region: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct FnRec {
    pub name_const: u32,
    pub export_flag: u8,
    pub param_ty_ids: Vec<u32>,
    pub ret_ty_id: u32,
    pub site_const: u32,
    pub cap_mask: u32,
    pub fuel: [u64; 6],
    pub up_dep_alg: u8,
    pub up_dep_bytes: Vec<u8>,
    pub nodes: Vec<NodeRec>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct QirModule {
    pub const_pool: Vec<ConstEntry>,
    pub type_pool: Vec<TypeEntry>,
    pub fn_pool: Vec<FnRec>,
}

fn put_u16(b: &mut Vec<u8>, v: u16) {
    b.extend_from_slice(&v.to_le_bytes());
}
fn put_u32(b: &mut Vec<u8>, v: u32) {
    b.extend_from_slice(&v.to_le_bytes());
}
fn put_u64(b: &mut Vec<u8>, v: u64) {
    b.extend_from_slice(&v.to_le_bytes());
}

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    fn remaining(&self) -> usize {
        self.buf.len().saturating_sub(self.pos)
    }
    fn checked_count(&self, count: usize, min_entry_bytes: usize) -> Result<usize, QirBinError> {
        let needed = count.checked_mul(min_entry_bytes).ok_or(QirBinError::Eof)?;
        if needed > self.remaining() {
            return Err(QirBinError::Eof);
        }
        Ok(count)
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], QirBinError> {
        let end = self.pos.checked_add(n).ok_or(QirBinError::Eof)?;
        if end > self.buf.len() {
            return Err(QirBinError::Eof);
        }
        let s = &self.buf[self.pos..end];
        self.pos = end;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, QirBinError> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, QirBinError> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, QirBinError> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64, QirBinError> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
}

pub fn encode_module_qir(m: &QirModule) -> Vec<u8> {
    let mut p = Vec::new();
    put_u32(&mut p, m.const_pool.len() as u32);
    for c in &m.const_pool {
        p.push(c.kind);
        put_u32(&mut p, c.data.len() as u32);
        p.extend_from_slice(&c.data);
    }
    put_u32(&mut p, m.type_pool.len() as u32);
    for t in &m.type_pool {
        p.push(t.tag);
        put_u32(&mut p, t.arg0);
        put_u32(&mut p, t.arg1);
    }
    put_u32(&mut p, m.fn_pool.len() as u32);
    for f in &m.fn_pool {
        put_u32(&mut p, f.name_const);
        p.push(f.export_flag);
        put_u16(&mut p, f.param_ty_ids.len() as u16);
        for &tid in &f.param_ty_ids {
            put_u32(&mut p, tid);
        }
        put_u32(&mut p, f.ret_ty_id);
        put_u32(&mut p, f.site_const);
        put_u32(&mut p, f.cap_mask);
        for &fv in &f.fuel {
            put_u64(&mut p, fv);
        }
        p.push(f.up_dep_alg);
        put_u16(&mut p, f.up_dep_bytes.len() as u16);
        p.extend_from_slice(&f.up_dep_bytes);
        put_u32(&mut p, f.nodes.len() as u32);
        for n in &f.nodes {
            encode_node(&mut p, n);
        }
    }
    encode_qir_header(ALG_SHA3_256, &[], &p)
}

pub fn decode_module_qir(bytes: &[u8], revoked_opcodes: &[u8]) -> Result<QirModule, QirBinError> {
    let hdr = parse_and_check_qir(bytes, DEFAULT_ALG_ALLOWLIST, &[])
        .map_err(QirBinError::Load)?;
    let mut r = Reader::new(hdr.payload);

    let c_raw = r.u32()? as usize;
    let c_cnt = r.checked_count(c_raw, 5)?;
    let mut const_pool = Vec::with_capacity(c_cnt);
    for _ in 0..c_cnt {
        let kind = r.u8()?;
        let len = r.u32()? as usize;
        let data = r.take(len)?.to_vec();
        const_pool.push(ConstEntry { kind, data });
    }

    let t_raw = r.u32()? as usize;
    let t_cnt = r.checked_count(t_raw, 9)?;
    let mut type_pool = Vec::with_capacity(t_cnt);
    for _ in 0..t_cnt {
        let tag = r.u8()?;
        let arg0 = r.u32()?;
        let arg1 = r.u32()?;
        type_pool.push(TypeEntry { tag, arg0, arg1 });
    }

    let f_raw = r.u32()? as usize;
    let f_cnt = r.checked_count(f_raw, 74)?;
    let mut fn_pool = Vec::with_capacity(f_cnt);
    for _ in 0..f_cnt {
        let name_const = r.u32()?;
        let export_flag = r.u8()?;
        let p_raw = r.u16()? as usize;
        let p_cnt = r.checked_count(p_raw, 4)?;
        let mut param_ty_ids = Vec::with_capacity(p_cnt);
        for _ in 0..p_cnt {
            param_ty_ids.push(r.u32()?);
        }
        let ret_ty_id = r.u32()?;
        let site_const = r.u32()?;
        let cap_mask = r.u32()?;
        let mut fuel = [0u64; 6];
        for slot in &mut fuel {
            *slot = r.u64()?;
        }
        let up_dep_alg = r.u8()?;
        let up_len = r.u16()? as usize;
        let up_dep_bytes = r.take(up_len)?.to_vec();

        let n_raw = r.u32()? as usize;
        let n_cnt = r.checked_count(n_raw, 65)?;
        let mut nodes = Vec::with_capacity(n_cnt);
        for _ in 0..n_cnt {
            nodes.push(decode_node(&mut r, revoked_opcodes)?);
        }
        fn_pool.push(FnRec {
            name_const,
            export_flag,
            param_ty_ids,
            ret_ty_id,
            site_const,
            cap_mask,
            fuel,
            up_dep_alg,
            up_dep_bytes,
            nodes,
        });
    }

    if r.pos != hdr.payload.len() {
        return Err(QirBinError::InvalidTag("trailing payload bytes"));
    }
    Ok(QirModule {
        const_pool,
        type_pool,
        fn_pool,
    })
}

fn is_valid_opcode(op: u8) -> bool {
    (0x01..=0x15).contains(&op)
        || (0x20..=0x2B).contains(&op)
        || (0x30..=0x33).contains(&op)
        || (0xF0..=0xF5).contains(&op)
}

fn encode_node(p: &mut Vec<u8>, n: &NodeRec) {
    p.push(n.out_ty_ids.len() as u8);
    for &oid in &n.out_ty_ids {
        put_u32(p, oid);
    }
    p.push(n.opcode);
    p.push(n.mode);
    put_u16(p, n.args.len() as u16);
    for a in &n.args {
        p.push(a.is_node);
        put_u32(p, a.idx);
    }
    put_u32(p, n.site_const);
    put_u32(p, n.cap_mask);
    for &fv in &n.fuel {
        put_u64(p, fv);
    }
    put_u32(p, n.sub_region.len() as u32);
    p.extend_from_slice(&n.sub_region);
}

fn decode_node(r: &mut Reader<'_>, revoked_opcodes: &[u8]) -> Result<NodeRec, QirBinError> {
    decode_node_depth(r, revoked_opcodes, 0)
}

fn decode_node_depth(
    r: &mut Reader<'_>,
    revoked_opcodes: &[u8],
    depth: u32,
) -> Result<NodeRec, QirBinError> {
    if depth > MAX_REGION_DEPTH {
        return Err(QirBinError::InvalidTag("loop nesting too deep"));
    }
    let out_raw = r.u8()? as usize;
    let out_cnt = r.checked_count(out_raw, 4)?;
    let mut out_ty_ids = Vec::with_capacity(out_cnt);
    for _ in 0..out_cnt {
        out_ty_ids.push(r.u32()?);
    }
    let opcode = r.u8()?;
    if revoked_opcodes.contains(&opcode) {
        return Err(QirBinError::Load(LoadError::RevokedOpcode(opcode)));
    }
    let mode = r.u8()?;
    let a_raw = r.u16()? as usize;
    let a_cnt = r.checked_count(a_raw, 5)?;
    let mut args = Vec::with_capacity(a_cnt);
    for _ in 0..a_cnt {
        let is_node = r.u8()?;
        let idx = r.u32()?;
        args.push(ArgRef { is_node, idx });
    }
    let site_const = r.u32()?;
    let cap_mask = r.u32()?;
    let mut fuel = [0u64; 6];
    for slot in &mut fuel {
        *slot = r.u64()?;
    }
    let sr_len = r.u32()? as usize;
    let sub_region = r.take(sr_len)?.to_vec();
    if !revoked_opcodes.is_empty() && !sub_region.is_empty() {
        if opcode == OP_LOOP {
            let _ = decode_loop_subregion_depth(&sub_region, revoked_opcodes, depth + 1)?;
        } else if opcode == OP_MATCH {
            let _ = decode_match_subregion_depth(&sub_region, revoked_opcodes, depth + 1)?;
        }
    }
    Ok(NodeRec {
        out_ty_ids,
        opcode,
        mode,
        args,
        site_const,
        cap_mask,
        fuel,
        sub_region,
    })
}

pub(crate) fn encode_loop_subregion(iters: u64, body: &[NodeRec]) -> Vec<u8> {
    let mut sr = Vec::new();
    put_u64(&mut sr, iters);
    put_u32(&mut sr, body.len() as u32);
    for bn in body {
        encode_node(&mut sr, bn);
    }
    sr
}

pub(crate) fn decode_loop_subregion(bytes: &[u8]) -> Result<(u64, Vec<NodeRec>), QirBinError> {
    decode_loop_subregion_depth(bytes, &[], 0)
}

fn decode_loop_subregion_depth(
    bytes: &[u8],
    revoked_opcodes: &[u8],
    depth: u32,
) -> Result<(u64, Vec<NodeRec>), QirBinError> {
    let mut sr = Reader::new(bytes);
    let iters = sr.u64()?;
    let raw_cnt = sr.u32()? as usize;
    let body_cnt = sr.checked_count(raw_cnt, 65)?;
    let mut body = Vec::with_capacity(body_cnt);
    for _ in 0..body_cnt {
        body.push(decode_node_depth(&mut sr, revoked_opcodes, depth)?);
    }
    if sr.pos != bytes.len() {
        return Err(QirBinError::InvalidTag("trailing loop sub_region bytes"));
    }
    Ok((iters, body))
}

pub(crate) fn encode_match_subregion(arms: &[(u16, Vec<NodeRec>)]) -> Vec<u8> {
    let mut sr = Vec::new();
    put_u16(&mut sr, arms.len() as u16);
    for (tag, body) in arms {
        put_u16(&mut sr, *tag);
        put_u32(&mut sr, body.len() as u32);
        for bn in body {
            encode_node(&mut sr, bn);
        }
    }
    sr
}

pub(crate) fn decode_match_subregion(
    bytes: &[u8],
) -> Result<Vec<(u16, Vec<NodeRec>)>, QirBinError> {
    decode_match_subregion_depth(bytes, &[], 0)
}

fn decode_match_subregion_depth(
    bytes: &[u8],
    revoked_opcodes: &[u8],
    depth: u32,
) -> Result<Vec<(u16, Vec<NodeRec>)>, QirBinError> {
    let mut sr = Reader::new(bytes);
    let raw_arms = sr.u16()? as usize;
    let arm_cnt = sr.checked_count(raw_arms, 6)?;
    let mut arms = Vec::with_capacity(arm_cnt);
    for _ in 0..arm_cnt {
        let tag = sr.u16()?;
        let raw_body = sr.u32()? as usize;
        let body_cnt = sr.checked_count(raw_body, 65)?;
        let mut body = Vec::with_capacity(body_cnt);
        for _ in 0..body_cnt {
            body.push(decode_node_depth(&mut sr, revoked_opcodes, depth)?);
        }
        arms.push((tag, body));
    }
    if sr.pos != bytes.len() {
        return Err(QirBinError::InvalidTag("trailing match sub_region bytes"));
    }
    Ok(arms)
}

fn validate_nodes(
    m: &QirModule,
    nodes: &[NodeRec],
    fn_cap_mask: u32,
    is_mcu: bool,
    depth: u32,
) -> Result<usize, QirBinError> {
    if depth > MAX_REGION_DEPTH {
        return Err(QirBinError::InvalidTag("loop nesting too deep"));
    }
    let t_len = m.type_pool.len();
    let c_len = m.const_pool.len();
    let mut total = 0usize;
    let mut linear_nodes: HashSet<u32> = HashSet::new();
    let mut consumed_linear: HashSet<u32> = HashSet::new();
    let mut consumed_linear_slots: HashSet<(u32, u32)> = HashSet::new();

    for (n_idx, n) in nodes.iter().enumerate() {
        let n_u32 = n_idx as u32;
        if !is_valid_opcode(n.opcode) {
            return Err(QirBinError::UnknownOpcode(n.opcode));
        }
        if is_mcu && matches!(n.opcode, OP_IO_READ | OP_IO_WRITE | OP_IO_PRINT) {
            return Err(QirBinError::McuHostIoForbidden(n.opcode));
        }
        if (n.site_const as usize) >= c_len {
            return Err(QirBinError::InvalidTag("node site_const out of bounds"));
        }
        let req = required_caps(n.opcode);
        if (req & !n.cap_mask) != 0 || (n.cap_mask & !fn_cap_mask) != 0 {
            return Err(QirBinError::CapDenied(n.cap_mask));
        }
        check_mode(n.opcode, n.mode)?;
        if matches!(n.opcode, OP_LOOP | OP_MATCH) && n.sub_region.is_empty() {
            return Err(QirBinError::InvalidTag("missing sub_region"));
        }
        if n.opcode == OP_LOOP {
            let (_iters, body) = decode_loop_subregion(&n.sub_region)?;
            total += validate_nodes(m, &body, n.cap_mask, is_mcu, depth + 1)?;
        }
        if n.opcode == OP_MATCH {
            let arms = decode_match_subregion(&n.sub_region)?;
            for (_tag, body) in &arms {
                total += validate_nodes(m, body, n.cap_mask, is_mcu, depth + 1)?;
            }
        }
        if n.opcode == OP_CALL {
            let name_arg = n
                .args
                .first()
                .ok_or(QirBinError::InvalidTag("call missing target fn"))?;
            if name_arg.is_node != 0 {
                return Err(QirBinError::InvalidTag("call target must be const"));
            }
            let name_ce = m
                .const_pool
                .get(name_arg.idx as usize)
                .ok_or(QirBinError::ArgOutOfBounds(name_arg.idx))?;
            if name_ce.kind != 0x05 {
                return Err(QirBinError::InvalidTag("call target must be utf8"));
            }
            let Some(callee) = m.fn_pool.iter().find(|cf| {
                m.const_pool
                    .get(cf.name_const as usize)
                    .map(|c| c.kind == 0x05 && c.data == name_ce.data)
                    .unwrap_or(false)
            }) else {
                return Err(QirBinError::InvalidTag("unknown call target fn"));
            };
            if n.args.len() - 1 != callee.param_ty_ids.len() {
                return Err(QirBinError::InvalidTag("call arity mismatch"));
            }
            if (callee.cap_mask & !n.cap_mask) != 0 || (callee.cap_mask & !fn_cap_mask) != 0 {
                return Err(QirBinError::CapDenied(callee.cap_mask));
            }
        }

        let mut produces_linear = false;
        for &oid in &n.out_ty_ids {
            if (oid as usize) >= t_len {
                return Err(QirBinError::InvalidTag("out ty_id out of bounds"));
            }
            if is_linear_ty(m.type_pool[oid as usize].tag) {
                produces_linear = true;
            }
        }
        if produces_linear {
            linear_nodes.insert(n_u32);
        }

        for (a_i, a) in n.args.iter().enumerate() {
            if a.is_node == 1 {
                if a.idx >= n_u32 {
                    return Err(QirBinError::ArgOutOfBounds(a.idx));
                }
                if n.opcode == OP_LOOP
                    && a_i >= n.out_ty_ids.len()
                    && linear_nodes.contains(&a.idx)
                {
                    return Err(QirBinError::LinearTokenReused(a.idx));
                }
                if n.opcode == OP_PROJ && a_i == 0 {
                    if n.args.len() != 2 || n.args[1].is_node != 0 {
                        return Err(QirBinError::InvalidTag("bad proj args"));
                    }
                    let ce = m
                        .const_pool
                        .get(n.args[1].idx as usize)
                        .ok_or(QirBinError::ArgOutOfBounds(n.args[1].idx))?;
                    if ce.kind != 0x01 || ce.data.len() != 8 {
                        return Err(QirBinError::InvalidTag("bad proj slot const"));
                    }
                    let slot = u32::try_from(i64::from_le_bytes(ce.data.as_slice().try_into().unwrap()))
                        .map_err(|_| QirBinError::InvalidTag("bad proj slot value"))?;
                    let src_node = &nodes[a.idx as usize];
                    let out_tid = *src_node
                        .out_ty_ids
                        .get(slot as usize)
                        .ok_or(QirBinError::InvalidTag("proj slot out of bounds"))?;
                    if is_linear_ty(m.type_pool[out_tid as usize].tag)
                        && (consumed_linear.contains(&a.idx)
                            || !consumed_linear_slots.insert((a.idx, slot)))
                    {
                        return Err(QirBinError::LinearTokenReused(a.idx));
                    }
                } else if linear_nodes.contains(&a.idx)
                    && (consumed_linear_slots.iter().any(|(nid, _)| *nid == a.idx)
                        || !consumed_linear.insert(a.idx))
                {
                    return Err(QirBinError::LinearTokenReused(a.idx));
                }
            } else if a.is_node == 0 {
                if (a.idx as usize) >= c_len {
                    return Err(QirBinError::ArgOutOfBounds(a.idx));
                }
            } else {
                return Err(QirBinError::InvalidTag("bad arg is_node flag"));
            }
        }
        total += 1;
    }
    Ok(total)
}

fn is_linear_ty(tag: u8) -> bool {
    matches!(tag, TY_FUEL | TY_DEV_TOK | TY_IO_TOK)
}

fn required_caps(op: u8) -> u32 {
    match op {
        OP_SHARE => CAP_SHARE,
        OP_IO_READ => CAP_FS_RO,
        OP_IO_WRITE => CAP_FS_RW,
        OP_IO_PRINT => CAP_STDIO,
        OP_MMIO_READ | OP_MMIO_WRITE | OP_MMIO_RMW => CAP_MMIO,
        OP_DMA_XFER => CAP_DMA,
        OP_ATOMIC_FENCE => CAP_ATOMIC,
        OP_RAW_ASM => CAP_PRIV,
        _ => CAP_NONE,
    }
}

fn check_mode(op: u8, mode: u8) -> Result<(), QirBinError> {
    let ok = match op {
        OP_ADD | OP_SUB | OP_MUL => matches!(mode, MODE_WRAP | MODE_SAT | MODE_CHECKED),
        OP_CMP => matches!(mode, MODE_CMP_EQ | MODE_CMP_LT | MODE_CMP_GT),
        OP_MMIO_READ => matches!(mode, MODE_MMIO_RO | MODE_MMIO_RW | MODE_MMIO_W1C),
        OP_MMIO_WRITE => matches!(mode, MODE_MMIO_WO | MODE_MMIO_RW | MODE_MMIO_W1C),
        OP_MMIO_RMW => mode == MODE_MMIO_RW, // W1C banned (Spec 07 v2)
        _ => mode == MODE_NONE,
    };
    if ok {
        Ok(())
    } else {
        Err(QirBinError::InvalidModeForOpcode(op, mode))
    }
}

pub fn validate_module(m: &QirModule, is_mcu: bool) -> Result<usize, QirBinError> {
    let mut total_nodes = 0usize;
    let t_len = m.type_pool.len();
    let c_len = m.const_pool.len();

    for t in &m.type_pool {
        if t.tag == TY_MOD_PK {
            let entry = m
                .const_pool
                .get(t.arg0 as usize)
                .ok_or(QirBinError::InvalidTag("invalid Mod<p,k> prime const index"))?;
            if entry.kind != 0x01 || entry.data.len() != 8 || t.arg1 == 0 {
                return Err(QirBinError::InvalidTag("invalid Mod<p,k> type entry"));
            }
            let p_i = i64::from_le_bytes(entry.data.as_slice().try_into().unwrap());
            if p_i < 2 || !is_prime_u64(p_i as u64) {
                return Err(QirBinError::InvalidTag("Mod<p,k> p must be prime"));
            }
        }
    }

    let mut fn_names: HashSet<&[u8]> = HashSet::new();
    for f in &m.fn_pool {
        let ce = m
            .const_pool
            .get(f.name_const as usize)
            .ok_or(QirBinError::InvalidTag("fn pool index out of bounds"))?;
        if ce.kind != 0x05 {
            return Err(QirBinError::InvalidTag("fn name must be utf8"));
        }
        if !fn_names.insert(ce.data.as_slice()) {
            return Err(QirBinError::InvalidTag("duplicate fn name"));
        }
    }

    for f in &m.fn_pool {
        if (f.name_const as usize) >= c_len
            || (f.site_const as usize) >= c_len
            || (f.ret_ty_id as usize) >= t_len
        {
            return Err(QirBinError::InvalidTag("fn pool index out of bounds"));
        }
        for &pid in &f.param_ty_ids {
            if (pid as usize) >= t_len {
                return Err(QirBinError::InvalidTag("param ty_id out of bounds"));
            }
        }
        total_nodes += validate_nodes(m, &f.nodes, f.cap_mask, is_mcu, 0)?;
    }
    Ok(total_nodes)
}

pub fn build_example01_qir() -> QirModule {
    QirModule {
        const_pool: vec![
            ConstEntry { kind: 0x05, data: b"$is_exact_int".to_vec() },
            ConstEntry { kind: 0x06, data: b"s0".to_vec() },
            ConstEntry { kind: 0x01, data: 0i64.to_le_bytes().to_vec() },
            ConstEntry { kind: 0x01, data: 4i64.to_le_bytes().to_vec() },
            ConstEntry { kind: 0x01, data: 6i64.to_le_bytes().to_vec() },
            ConstEntry { kind: 0x01, data: 2i64.to_le_bytes().to_vec() },
        ],
        type_pool: vec![
            TypeEntry { tag: TY_INT, arg0: 64, arg1: 0 },  // 0: Int<64>
            TypeEntry { tag: TY_BOOL, arg0: 1, arg1: 0 },  // 1: Bool
            TypeEntry { tag: TY_FUEL, arg0: 0, arg1: 0 },  // 2: Fuel (linear)
            TypeEntry { tag: TY_TUPLE, arg0: 1, arg1: 2 }, // 3: (Bool, Fuel)
        ],
        fn_pool: vec![FnRec {
            name_const: 0,
            export_flag: 1,
            param_ty_ids: vec![0, 0, 2],
            ret_ty_id: 3,
            site_const: 1,
            cap_mask: CAP_NONE,
            fuel: [6, 6, 6, 0, 128, 0],
            up_dep_alg: ALG_SHA3_256,
            up_dep_bytes: vec![0u8; 32],
            nodes: vec![
                // 0: %z = lit(0)
                NodeRec {
                    out_ty_ids: vec![0],
                    opcode: OP_CONST,
                    mode: MODE_NONE,
                    args: vec![ArgRef { is_node: 0, idx: 2 }],
                    site_const: 1,
                    cap_mask: CAP_NONE,
                    fuel: [1, 1, 1, 0, 64, 0],
                    sub_region: vec![],
                },
                // 1: %num = lit(6), %den = lit(2) -> %q,%r = div_qr(const 4, const 5)
                NodeRec {
                    out_ty_ids: vec![0, 0],
                    opcode: OP_DIV_QR,
                    mode: MODE_NONE,
                    args: vec![
                        ArgRef { is_node: 0, idx: 4 },
                        ArgRef { is_node: 0, idx: 5 },
                    ],
                    site_const: 1,
                    cap_mask: CAP_NONE,
                    fuel: [1, 1, 1, 0, 64, 0],
                    sub_region: vec![],
                },
                // 2: %ok = cmp_eq(%r, %z)
                NodeRec {
                    out_ty_ids: vec![1],
                    opcode: OP_CMP,
                    mode: MODE_CMP_EQ,
                    args: vec![
                        ArgRef { is_node: 1, idx: 1 },
                        ArgRef { is_node: 1, idx: 0 },
                    ],
                    site_const: 1,
                    cap_mask: CAP_NONE,
                    fuel: [1, 1, 1, 0, 64, 0],
                    sub_region: vec![],
                },
                // 3: %f1 = sub_chk(const 3, const 3) -> Fuel
                NodeRec {
                    out_ty_ids: vec![2],
                    opcode: OP_SUB,
                    mode: MODE_CHECKED,
                    args: vec![ArgRef { is_node: 0, idx: 3 }],
                    site_const: 1,
                    cap_mask: CAP_NONE,
                    fuel: [1, 1, 1, 0, 64, 0],
                    sub_region: vec![],
                },
                // 4: ret(%ok, %f1)
                NodeRec {
                    out_ty_ids: vec![3],
                    opcode: OP_RET,
                    mode: MODE_NONE,
                    args: vec![
                        ArgRef { is_node: 1, idx: 2 },
                        ArgRef { is_node: 1, idx: 3 },
                    ],
                    site_const: 1,
                    cap_mask: CAP_NONE,
                    fuel: [1, 1, 1, 0, 64, 0],
                    sub_region: vec![],
                },
            ],
        }],
    }
}

pub fn run_qir_bin_demo() -> Result<String, QirBinError> {
    let m = build_example01_qir();
    let encoded = encode_module_qir(&m);
    let decoded = decode_module_qir(&encoded, &[])?;
    let roundtrip_ok = m == decoded;
    let nodes = validate_module(&decoded, false)?;
    let _ = (
        TY_BIT, TY_UINT, TY_SCALED, TY_RAT, TY_EXACT_REAL, TY_BOOL3, TY_MOD_PK, TY_TENSOR,
        TY_VARIANT, TY_BYTES, OP_TO_RAT, OP_TO_REAL, OP_REFINE, OP_UNIT_I, OP_VARIANT, OP_FN,
        OP_CALL, OP_TENSOR_MK, OP_TENSOR_IDX, OP_TENSOR_CONTRACT, OP_PROJ, OP_REWRITE,
        OP_APPLY_LEMMA, OP_MOD_ADD, OP_MOD_SUB, OP_MOD_MUL, OP_MOD_NEG, OP_MOD_INV, OP_MOD_POW,
        OP_BAL, OP_VP_K, OP_HENSEL_STEP, OP_CRT_PAIR, OP_BYTES_SLICE,
    );
    Ok(format!(
        "OK qir_demo: bytes={} roundtrip={} validated_nodes={}",
        encoded.len(),
        roundtrip_ok,
        nodes
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_validate_example01_qir() {
        let m = build_example01_qir();
        let bytes = encode_module_qir(&m);
        let decoded = decode_module_qir(&bytes, &[]).unwrap();
        assert_eq!(m, decoded);
        assert_eq!(validate_module(&decoded, true), Ok(5));
        assert_eq!(
            decode_module_qir(&bytes, &[OP_DIV_QR]),
            Err(QirBinError::Load(LoadError::RevokedOpcode(OP_DIV_QR)))
        );
    }

    #[test]
    fn rejects_linear_token_reuse() {
        let mut m = build_example01_qir();
        // Node 4 consumes node 3 (Fuel) twice.
        m.fn_pool[0].nodes[4].args.push(ArgRef { is_node: 1, idx: 3 });
        assert_eq!(
            validate_module(&m, false),
            Err(QirBinError::LinearTokenReused(3))
        );
    }

    #[test]
    fn rejects_mcu_host_io_and_w1c_rmw_and_cap_escalation() {
        let mut m_mcu = build_example01_qir();
        m_mcu.fn_pool[0].cap_mask = CAP_FS_RO;
        m_mcu.fn_pool[0].nodes[0].opcode = OP_IO_READ;
        m_mcu.fn_pool[0].nodes[0].cap_mask = CAP_FS_RO;
        assert_eq!(
            validate_module(&m_mcu, true),
            Err(QirBinError::McuHostIoForbidden(OP_IO_READ))
        );

        let mut m_w1c = build_example01_qir();
        m_w1c.fn_pool[0].cap_mask = CAP_MMIO;
        m_w1c.fn_pool[0].nodes[0].opcode = OP_MMIO_RMW;
        m_w1c.fn_pool[0].nodes[0].mode = MODE_MMIO_W1C;
        m_w1c.fn_pool[0].nodes[0].cap_mask = CAP_MMIO;
        assert_eq!(
            validate_module(&m_w1c, true),
            Err(QirBinError::InvalidModeForOpcode(OP_MMIO_RMW, MODE_MMIO_W1C))
        );

        let mut m_cap = build_example01_qir();
        m_cap.fn_pool[0].nodes[0].opcode = OP_SHARE;
        assert_eq!(
            validate_module(&m_cap, false),
            Err(QirBinError::CapDenied(CAP_NONE))
        );
    }

    #[test]
    fn spec11_v3_opcodes_mod_type_and_loop_subregion() {
        let mut m = build_example01_qir();
        let p_idx = m.const_pool.len() as u32;
        m.const_pool.push(ConstEntry { kind: 0x01, data: 7i64.to_le_bytes().to_vec() });
        m.type_pool.push(TypeEntry { tag: TY_MOD_PK, arg0: p_idx, arg1: 2 });
        assert!(validate_module(&m, true).is_ok());

        let mut bad_p = build_example01_qir();
        let c_idx = bad_p.const_pool.len() as u32;
        bad_p.const_pool.push(ConstEntry { kind: 0x01, data: 9i64.to_le_bytes().to_vec() });
        bad_p.type_pool.push(TypeEntry { tag: TY_MOD_PK, arg0: c_idx, arg1: 2 });
        assert_eq!(
            validate_module(&bad_p, true),
            Err(QirBinError::InvalidTag("Mod<p,k> p must be prime"))
        );

        let mut bad_op = build_example01_qir();
        bad_op.fn_pool[0].nodes[0].opcode = 0x99;
        assert_eq!(validate_module(&bad_op, false), Err(QirBinError::UnknownOpcode(0x99)));

        let mut sr = Vec::new();
        put_u64(&mut sr, 2);
        put_u32(&mut sr, 1);
        encode_node(
            &mut sr,
            &NodeRec {
                out_ty_ids: vec![2],
                opcode: OP_IO_READ,
                mode: MODE_NONE,
                args: vec![],
                site_const: 1,
                cap_mask: CAP_FS_RO,
                fuel: [1, 1, 1, 0, 64, 0],
                sub_region: vec![],
            },
        );
        let mut m_loop = build_example01_qir();
        m_loop.fn_pool[0].cap_mask = CAP_FS_RO;
        m_loop.fn_pool[0].nodes[0].opcode = OP_LOOP;
        m_loop.fn_pool[0].nodes[0].cap_mask = CAP_FS_RO;
        m_loop.fn_pool[0].nodes[0].sub_region = sr;
        assert_eq!(
            validate_module(&m_loop, true),
            Err(QirBinError::McuHostIoForbidden(OP_IO_READ))
        );
    }

    #[test]
    fn rejects_oom_count_bomb_and_excessive_loop_nesting() {
        // Tiny payload claiming c_cnt = 0xFFFFFFFF must return Eof without OOM.
        let bomb = encode_qir_header(ALG_SHA3_256, &[], &0xFFFF_FFFFu32.to_le_bytes());
        assert_eq!(decode_module_qir(&bomb, &[]), Err(QirBinError::Eof));

        // Build nested OP_LOOP exceeding MAX_REGION_DEPTH (depth 33).
        let mut inner_sr = Vec::new();
        put_u64(&mut inner_sr, 1);
        put_u32(&mut inner_sr, 1);
        encode_node(
            &mut inner_sr,
            &NodeRec {
                out_ty_ids: vec![0],
                opcode: OP_CONST,
                mode: MODE_NONE,
                args: vec![ArgRef { is_node: 0, idx: 2 }],
                site_const: 1,
                cap_mask: CAP_NONE,
                fuel: [1, 1, 1, 0, 64, 0],
                sub_region: vec![],
            },
        );
        for _ in 0..=MAX_REGION_DEPTH {
            let mut next_sr = Vec::new();
            put_u64(&mut next_sr, 1);
            put_u32(&mut next_sr, 1);
            encode_node(
                &mut next_sr,
                &NodeRec {
                    out_ty_ids: vec![0],
                    opcode: OP_LOOP,
                    mode: MODE_NONE,
                    args: vec![],
                    site_const: 1,
                    cap_mask: CAP_NONE,
                    fuel: [1, 1, 1, 0, 64, 0],
                    sub_region: inner_sr,
                },
            );
            inner_sr = next_sr;
        }
        let mut deep = build_example01_qir();
        deep.fn_pool[0].nodes[0].opcode = OP_LOOP;
        deep.fn_pool[0].nodes[0].args.clear();
        deep.fn_pool[0].nodes[0].sub_region = inner_sr;
        assert_eq!(
            validate_module(&deep, false),
            Err(QirBinError::InvalidTag("loop nesting too deep"))
        );
    }

    #[test]
    fn m33_subregion_revocation_loop_capture_proj_alias_and_fn_name() {
        // 1. Revoked opcode inside OP_LOOP sub_region rejected at decode time.
        let inner = NodeRec {
            out_ty_ids: vec![0],
            opcode: OP_SHARE,
            mode: MODE_NONE,
            args: vec![],
            site_const: 1,
            cap_mask: CAP_SHARE,
            fuel: [1, 1, 1, 0, 64, 0],
            sub_region: vec![],
        };
        let mut m_rev = build_example01_qir();
        m_rev.fn_pool[0].cap_mask = CAP_SHARE;
        m_rev.fn_pool[0].nodes[0].opcode = OP_LOOP;
        m_rev.fn_pool[0].nodes[0].args.clear();
        m_rev.fn_pool[0].nodes[0].cap_mask = CAP_SHARE;
        m_rev.fn_pool[0].nodes[0].sub_region = encode_loop_subregion(1, &[inner]);
        let bin_rev = encode_module_qir(&m_rev);
        assert_eq!(
            decode_module_qir(&bin_rev, &[OP_SHARE]),
            Err(QirBinError::Load(LoadError::RevokedOpcode(OP_SHARE)))
        );

        // 2. Linear token captured in OP_LOOP (arg index >= out_ty_ids.len()) rejected.
        let mut m_cap = build_example01_qir();
        m_cap.fn_pool[0].nodes = vec![
            NodeRec {
                out_ty_ids: vec![2], // Fuel (linear)
                opcode: OP_CONST,
                mode: MODE_NONE,
                args: vec![ArgRef { is_node: 0, idx: 3 }],
                site_const: 1,
                cap_mask: CAP_NONE,
                fuel: [1, 1, 1, 0, 64, 0],
                sub_region: vec![],
            },
            NodeRec {
                out_ty_ids: vec![0], // 1 state slot; arg index 1 is a captured arg!
                opcode: OP_LOOP,
                mode: MODE_NONE,
                args: vec![
                    ArgRef { is_node: 0, idx: 2 },
                    ArgRef { is_node: 1, idx: 0 }, // captured linear Fuel
                ],
                site_const: 1,
                cap_mask: CAP_NONE,
                fuel: [1, 1, 1, 0, 64, 0],
                sub_region: encode_loop_subregion(2, &[]),
            },
        ];
        assert_eq!(
            validate_module(&m_cap, false),
            Err(QirBinError::LinearTokenReused(0))
        );

        // 3. OP_PROJ linear slot followed by whole-tuple use rejected (aliasing).
        let mut m_alias = build_example01_qir();
        m_alias.fn_pool[0].nodes = vec![
            NodeRec {
                out_ty_ids: vec![0, 2], // (Int, Fuel)
                opcode: OP_CONST,
                mode: MODE_NONE,
                args: vec![ArgRef { is_node: 0, idx: 2 }],
                site_const: 1,
                cap_mask: CAP_NONE,
                fuel: [1, 1, 1, 0, 64, 0],
                sub_region: vec![],
            },
            NodeRec {
                out_ty_ids: vec![2],
                opcode: OP_PROJ,
                mode: MODE_NONE,
                args: vec![
                    ArgRef { is_node: 1, idx: 0 },
                    ArgRef { is_node: 0, idx: 2 }, // slot 1? Use const idx 5 -> 2 is 0! Wait: const 2 is 0, slot 1 is out_ty_ids[1]=Fuel
                ],
                site_const: 1,
                cap_mask: CAP_NONE,
                fuel: [1, 1, 1, 0, 64, 0],
                sub_region: vec![],
            },
            NodeRec {
                out_ty_ids: vec![0],
                opcode: OP_RET,
                mode: MODE_NONE,
                args: vec![ArgRef { is_node: 1, idx: 0 }], // whole tuple after slot projected!
                site_const: 1,
                cap_mask: CAP_NONE,
                fuel: [1, 1, 1, 0, 64, 0],
                sub_region: vec![],
            },
        ];
        m_alias.const_pool.push(ConstEntry { kind: 0x01, data: 1i64.to_le_bytes().to_vec() });
        let slot1_cid = (m_alias.const_pool.len() - 1) as u32;
        m_alias.fn_pool[0].nodes[1].args[1].idx = slot1_cid;
        assert_eq!(
            validate_module(&m_alias, false),
            Err(QirBinError::LinearTokenReused(0))
        );

        // 4. Non-utf8 fn name rejected.
        let mut m_bad_fn = build_example01_qir();
        m_bad_fn.fn_pool[0].name_const = 2; // CONST_INT, not 0x05 UTF-8
        assert_eq!(
            validate_module(&m_bad_fn, false),
            Err(QirBinError::InvalidTag("fn name must be utf8"))
        );
    }
}
