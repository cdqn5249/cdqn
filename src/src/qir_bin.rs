//! `QNL\0QIR` binary payload codec (Spec 16 v1) + Spec 17 static opcode,
//! capability, mode, DAG-order, and linear-token validator.
//! Pure Rust std, zero external crates, zero unsafe code.

use std::collections::HashSet;

use crate::{encode_qir_header, parse_and_check_qir, LoadError, DEFAULT_ALG_ALLOWLIST};

pub const ALG_SHA3_256: u8 = 0x02;

// Type tags (Spec 16 v1 §1)
pub const TY_INT: u8 = 0x03;
pub const TY_BOOL: u8 = 0x07;
pub const TY_FUEL: u8 = 0x09;
pub const TY_TUPLE: u8 = 0x0D;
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

// Mode bytes (Spec 17 v1 §1)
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

// Core / host / target opcodes (Spec 11 v2 & Spec 16 v1)
pub const OP_CONST: u8 = 0x01;
pub const OP_ADD: u8 = 0x06;
pub const OP_SUB: u8 = 0x07;
pub const OP_MUL: u8 = 0x08;
pub const OP_DIV_QR: u8 = 0x09;
pub const OP_CMP: u8 = 0x0A;
pub const OP_MATCH: u8 = 0x0C;
pub const OP_LOOP: u8 = 0x0F;
pub const OP_RET: u8 = 0x10;
pub const OP_SHARE: u8 = 0x14;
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
            p.push(n.out_ty_ids.len() as u8);
            for &oid in &n.out_ty_ids {
                put_u32(&mut p, oid);
            }
            p.push(n.opcode);
            p.push(n.mode);
            put_u16(&mut p, n.args.len() as u16);
            for a in &n.args {
                p.push(a.is_node);
                put_u32(&mut p, a.idx);
            }
            put_u32(&mut p, n.site_const);
            put_u32(&mut p, n.cap_mask);
            for &fv in &n.fuel {
                put_u64(&mut p, fv);
            }
            put_u32(&mut p, n.sub_region.len() as u32);
            p.extend_from_slice(&n.sub_region);
        }
    }
    encode_qir_header(ALG_SHA3_256, &[], &p)
}

pub fn decode_module_qir(bytes: &[u8], revoked_opcodes: &[u8]) -> Result<QirModule, QirBinError> {
    let hdr = parse_and_check_qir(bytes, DEFAULT_ALG_ALLOWLIST, &[])
        .map_err(QirBinError::Load)?;
    let mut r = Reader::new(hdr.payload);

    let c_cnt = r.u32()? as usize;
    let mut const_pool = Vec::with_capacity(c_cnt);
    for _ in 0..c_cnt {
        let kind = r.u8()?;
        let len = r.u32()? as usize;
        let data = r.take(len)?.to_vec();
        const_pool.push(ConstEntry { kind, data });
    }

    let t_cnt = r.u32()? as usize;
    let mut type_pool = Vec::with_capacity(t_cnt);
    for _ in 0..t_cnt {
        let tag = r.u8()?;
        let arg0 = r.u32()?;
        let arg1 = r.u32()?;
        type_pool.push(TypeEntry { tag, arg0, arg1 });
    }

    let f_cnt = r.u32()? as usize;
    let mut fn_pool = Vec::with_capacity(f_cnt);
    for _ in 0..f_cnt {
        let name_const = r.u32()?;
        let export_flag = r.u8()?;
        let p_cnt = r.u16()? as usize;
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

        let n_cnt = r.u32()? as usize;
        let mut nodes = Vec::with_capacity(n_cnt);
        for _ in 0..n_cnt {
            let out_cnt = r.u8()? as usize;
            let mut out_ty_ids = Vec::with_capacity(out_cnt);
            for _ in 0..out_cnt {
                out_ty_ids.push(r.u32()?);
            }
            let opcode = r.u8()?;
            if revoked_opcodes.contains(&opcode) {
                return Err(QirBinError::Load(LoadError::RevokedOpcode(opcode)));
            }
            let mode = r.u8()?;
            let a_cnt = r.u16()? as usize;
            let mut args = Vec::with_capacity(a_cnt);
            for _ in 0..a_cnt {
                let is_node = r.u8()?;
                let idx = r.u32()?;
                args.push(ArgRef { is_node, idx });
            }
            let n_site = r.u32()?;
            let n_cap = r.u32()?;
            let mut n_fuel = [0u64; 6];
            for slot in &mut n_fuel {
                *slot = r.u64()?;
            }
            let sr_len = r.u32()? as usize;
            let sub_region = r.take(sr_len)?.to_vec();
            nodes.push(NodeRec {
                out_ty_ids,
                opcode,
                mode,
                args,
                site_const: n_site,
                cap_mask: n_cap,
                fuel: n_fuel,
                sub_region,
            });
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

/// Validates Spec 17 v1 static caps, MCU host-I/O ban, mode matrix, DAG order,
/// and move-by-value linear token single-consumption.
pub fn validate_module(m: &QirModule, is_mcu: bool) -> Result<usize, QirBinError> {
    let mut total_nodes = 0usize;
    let t_len = m.type_pool.len();
    let c_len = m.const_pool.len();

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

        let mut linear_nodes: HashSet<u32> = HashSet::new();
        let mut consumed_linear: HashSet<u32> = HashSet::new();

        for (n_idx, n) in f.nodes.iter().enumerate() {
            let n_u32 = n_idx as u32;
            if is_mcu && matches!(n.opcode, OP_IO_READ | OP_IO_WRITE | OP_IO_PRINT) {
                return Err(QirBinError::McuHostIoForbidden(n.opcode));
            }
            if (n.site_const as usize) >= c_len {
                return Err(QirBinError::InvalidTag("node site_const out of bounds"));
            }
            let req = required_caps(n.opcode);
            if (req & !n.cap_mask) != 0 || (n.cap_mask & !f.cap_mask) != 0 {
                return Err(QirBinError::CapDenied(n.cap_mask));
            }
            check_mode(n.opcode, n.mode)?;
            if matches!(n.opcode, OP_LOOP | OP_MATCH) && n.sub_region.is_empty() {
                return Err(QirBinError::InvalidTag("missing sub_region"));
            }

            let mut produces_linear = false;
            for &oid in &n.out_ty_ids {
                let ty = m
                    .type_pool
                    .get(oid as usize)
                    .ok_or(QirBinError::InvalidTag("out ty_id out of bounds"))?;
                if is_linear_ty(ty.tag) {
                    produces_linear = true;
                }
            }
            if produces_linear {
                linear_nodes.insert(n_u32);
            }

            for a in &n.args {
                if a.is_node == 1 {
                    if a.idx >= n_u32 {
                        return Err(QirBinError::ArgOutOfBounds(a.idx));
                    }
                    if linear_nodes.contains(&a.idx) && !consumed_linear.insert(a.idx) {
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
            total_nodes += 1;
        }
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
}
