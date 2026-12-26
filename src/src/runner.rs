//! End-to-end Qexpr -> QNL\0QIR binary lowering, validation, and exact VM execution.
//! Pure Rust std, zero external crates, zero unsafe code.

use std::collections::HashMap;

use crate::eval::{e_enclosure, EvalHalt, Rat, Scaled2};
use crate::qexpr::{check_qexpr, DEFAULT_MAX_SOURCE_BYTES};
use crate::qir_bin::{
    decode_module_qir, encode_module_qir, validate_module, ArgRef, ConstEntry, FnRec, NodeRec,
    QirBinError, QirModule, TypeEntry, ALG_SHA3_256, CAP_NONE, MODE_CHECKED, MODE_CMP_EQ,
    MODE_CMP_GT, MODE_CMP_LT, MODE_NONE, MODE_SAT, MODE_WRAP, OP_ADD, OP_CMP, OP_CONST, OP_DIV_QR,
    OP_MUL, OP_RET, OP_SUB, TY_BOOL, TY_FUEL, TY_INT, TY_TUPLE,
};

const OP_PROJ: u8 = 0x15;
const OP_TO_RAT: u8 = 0x02;
const OP_TO_REAL: u8 = 0x03;
const OP_REFINE: u8 = 0x04;
const TY_SCALED: u8 = 0x04;
const TY_RAT: u8 = 0x05;
const TY_EXACT_REAL: u8 = 0x06;
const TY_BOOL3: u8 = 0x08;

const CONST_INT: u8 = 0x01;
const CONST_RAT: u8 = 0x02;
const CONST_SCALED: u8 = 0x03;
const CONST_SYMEXPR: u8 = 0x04;
const CONST_UTF8: u8 = 0x05;
const CONST_SITE: u8 = 0x06;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeVal {
    Int(i64),
    Bool(bool),
    Fuel(u64),
    Rat(Rat),
    Scaled(Scaled2),
    ExactReal { z: i32, lo: i128, hi: i128, is_e: bool },
    Bool3(i128, i128, i128),
    Tuple(Vec<RuntimeVal>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum RunError {
    Parse(String),
    Bin(QirBinError),
    Halt(EvalHalt),
    Unsupported(&'static str),
    ArityMismatch { expected: usize, got: usize },
}

fn type_tag_from_str(s: &str) -> u8 {
    let t = s.trim();
    if t.starts_with("Int<") {
        TY_INT
    } else if t == "Bool" {
        TY_BOOL
    } else if t == "Bool3" {
        TY_BOOL3
    } else if t == "Fuel" {
        TY_FUEL
    } else if t == "Rat" {
        TY_RAT
    } else if t.starts_with("Scaled<") {
        TY_SCALED
    } else if t == "ExactReal" {
        TY_EXACT_REAL
    } else {
        TY_TUPLE
    }
}

fn split_top_level(s: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut d_par = 0usize;
    let mut d_ang = 0usize;
    for ch in s.chars() {
        match ch {
            '(' => {
                d_par += 1;
                cur.push(ch);
            }
            ')' => {
                d_par = d_par.saturating_sub(1);
                cur.push(ch);
            }
            '<' => {
                d_ang += 1;
                cur.push(ch);
            }
            '>' => {
                d_ang = d_ang.saturating_sub(1);
                cur.push(ch);
            }
            c if c == sep && d_par == 0 && d_ang == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

struct PoolBuilder {
    consts: Vec<ConstEntry>,
    types: Vec<TypeEntry>,
}

impl PoolBuilder {
    fn new() -> Self {
        Self {
            consts: Vec::new(),
            types: Vec::new(),
        }
    }

    fn add_const(&mut self, kind: u8, data: Vec<u8>) -> u32 {
        if let Some(pos) = self
            .consts
            .iter()
            .position(|c| c.kind == kind && c.data == data)
        {
            return pos as u32;
        }
        let idx = self.consts.len() as u32;
        self.consts.push(ConstEntry { kind, data });
        idx
    }

    fn add_type(&mut self, tag: u8) -> u32 {
        if let Some(pos) = self.types.iter().position(|t| t.tag == tag) {
            return pos as u32;
        }
        let idx = self.types.len() as u32;
        self.types.push(TypeEntry {
            tag,
            arg0: 0,
            arg1: 0,
        });
        idx
    }
}

fn strip_comment_and_card(line: &str) -> &str {
    let no_comment = line.split('#').next().unwrap_or(line).trim();
    if let Some(idx) = no_comment.rfind('[') {
        no_comment[..idx].trim()
    } else {
        no_comment
    }
}

fn parse_lit_const(pb: &mut PoolBuilder, args_str: &str) -> Result<u32, RunError> {
    let parts = split_top_level(args_str, ',');
    let first = parts
        .first()
        .ok_or(RunError::Unsupported("empty lit()"))?
        .trim();
    let mut z: i32 = 4;
    for p in parts.iter().skip(1) {
        if let Some(zv) = p.trim().strip_prefix("z=") {
            z = zv
                .parse::<i32>()
                .map_err(|_| RunError::Unsupported("bad z= in lit"))?;
        }
    }
    if first == "e" {
        let mut d = vec![1u8];
        d.extend_from_slice(&z.to_le_bytes());
        return Ok(pb.add_const(CONST_SYMEXPR, d));
    }
    if let Some((num_s, den_s)) = first.split_once('/') {
        let n = num_s
            .trim()
            .parse::<i64>()
            .map_err(|_| RunError::Unsupported("bad rat num"))?;
        let d = den_s
            .trim()
            .parse::<i64>()
            .map_err(|_| RunError::Unsupported("bad rat den"))?;
        let mut buf = Vec::with_capacity(16);
        buf.extend_from_slice(&n.to_le_bytes());
        buf.extend_from_slice(&d.to_le_bytes());
        return Ok(pb.add_const(CONST_RAT, buf));
    }
    let val = first
        .parse::<i64>()
        .map_err(|_| RunError::Unsupported("bad int lit"))?;
    if parts.iter().any(|p| p.trim().starts_with("z=")) {
        let mut buf = Vec::with_capacity(12);
        buf.extend_from_slice(&val.to_le_bytes());
        buf.extend_from_slice(&z.to_le_bytes());
        return Ok(pb.add_const(CONST_SCALED, buf));
    }
    Ok(pb.add_const(CONST_INT, val.to_le_bytes().to_vec()))
}

/// Lowers a straight-line 02-v4 Qexpr function into a Spec 16 QirModule.
pub fn lower_qexpr_to_qir(src: &str) -> Result<QirModule, RunError> {
    check_qexpr(src, DEFAULT_MAX_SOURCE_BYTES)
        .map_err(|e| RunError::Parse(format!("{}:{}: {}", e.line, e.col, e.message)))?;

    let mut pb = PoolBuilder::new();
    let site_c = pb.add_const(CONST_SITE, b"s0".to_vec());
    let lines: Vec<&str> = src.lines().collect();

    let mut fn_idx = None;
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim();
        if t.starts_with("export fn $") || t.starts_with("fn $") {
            fn_idx = Some(i);
            break;
        }
    }
    let start = fn_idx.ok_or(RunError::Unsupported("no fn found"))?;
    let mut header = String::new();
    let mut body_start = start;
    for (j, l) in lines.iter().enumerate().skip(start) {
        header.push(' ');
        header.push_str(l.trim());
        if l.contains('{') {
            body_start = j + 1;
            break;
        }
    }

    let after_fn = header
        .trim()
        .strip_prefix("export fn $")
        .or_else(|| header.trim().strip_prefix("fn $"))
        .ok_or(RunError::Unsupported("bad fn header"))?;
    let p_open = after_fn.find('(').ok_or(RunError::Unsupported("missing ("))?;
    let fn_name = after_fn[..p_open].trim();
    let name_c = pb.add_const(CONST_UTF8, format!("${fn_name}").into_bytes());
    let p_close = after_fn.find(')').ok_or(RunError::Unsupported("missing )"))?;
    let params_str = &after_fn[p_open + 1..p_close];

    let mut param_ty_ids = Vec::new();
    let mut nodes: Vec<NodeRec> = Vec::new();
    let mut env: HashMap<String, u32> = HashMap::new();

    for p in split_top_level(params_str, ',') {
        let (pname, pty) = p
            .split_once(':')
            .ok_or(RunError::Unsupported("bad param syntax"))?;
        let tid = pb.add_type(type_tag_from_str(pty));
        param_ty_ids.push(tid);
        let pc = pb.add_const(CONST_UTF8, pname.trim().as_bytes().to_vec());
        let n_id = nodes.len() as u32;
        nodes.push(NodeRec {
            out_ty_ids: vec![tid],
            opcode: OP_CONST,
            mode: MODE_NONE,
            args: vec![ArgRef {
                is_node: 0,
                idx: pc,
            }],
            site_const: site_c,
            cap_mask: CAP_NONE,
            fuel: [1, 1, 1, 0, 64, 0],
            sub_region: vec![],
        });
        env.insert(pname.trim().to_string(), n_id);
    }

    let ret_tid = pb.add_type(TY_TUPLE);

    for raw in &lines[body_start..] {
        let code = strip_comment_and_card(raw);
        if code.is_empty() {
            continue;
        }
        if code == "}" {
            break;
        }
        if let Some(after_ret) = code.strip_prefix("ret(") {
            let inner = after_ret
                .strip_suffix(')')
                .ok_or(RunError::Unsupported("bad ret()"))?;
            let mut r_args = Vec::new();
            for a in split_top_level(inner, ',') {
                let nid = *env
                    .get(a.trim())
                    .ok_or(RunError::Unsupported("unknown ret arg"))?;
                r_args.push(ArgRef {
                    is_node: 1,
                    idx: nid,
                });
            }
            nodes.push(NodeRec {
                out_ty_ids: vec![ret_tid],
                opcode: OP_RET,
                mode: MODE_NONE,
                args: r_args,
                site_const: site_c,
                cap_mask: CAP_NONE,
                fuel: [1, 1, 1, 0, 64, 0],
                sub_region: vec![],
            });
            continue;
        }

        let (lhs, after_colon) = code
            .split_once(':')
            .ok_or(RunError::Unsupported("expected : in binding"))?;
        let (ty_part, rhs) = after_colon
            .split_once('=')
            .ok_or(RunError::Unsupported("expected = in binding"))?;
        let rhs_t = rhs.trim();
        let op_open = rhs_t
            .find('(')
            .ok_or(RunError::Unsupported("expected op(...)"))?;
        let op_close = rhs_t
            .rfind(')')
            .ok_or(RunError::Unsupported("missing ) in op"))?;
        let op_name = rhs_t[..op_open].trim();
        let args_str = &rhs_t[op_open + 1..op_close];

        let out_tids: Vec<u32> = split_top_level(ty_part, ',')
            .into_iter()
            .map(|t| pb.add_type(type_tag_from_str(&t)))
            .collect();
        let lhs_vars = split_top_level(lhs, ',');

        let (opcode, mode, mut op_args) = match op_name {
            "lit" => {
                let cid = parse_lit_const(&mut pb, args_str)?;
                (
                    OP_CONST,
                    MODE_NONE,
                    vec![ArgRef {
                        is_node: 0,
                        idx: cid,
                    }],
                )
            }
            "div_qr" => (OP_DIV_QR, MODE_NONE, Vec::new()),
            "add_chk" => (OP_ADD, MODE_CHECKED, Vec::new()),
            "add_wrap" => (OP_ADD, MODE_WRAP, Vec::new()),
            "add_sat" => (OP_ADD, MODE_SAT, Vec::new()),
            "sub_chk" => (OP_SUB, MODE_CHECKED, Vec::new()),
            "sub_wrap" => (OP_SUB, MODE_WRAP, Vec::new()),
            "sub_sat" => (OP_SUB, MODE_SAT, Vec::new()),
            "mul_chk" => (OP_MUL, MODE_CHECKED, Vec::new()),
            "mul_wrap" => (OP_MUL, MODE_WRAP, Vec::new()),
            "mul_sat" => (OP_MUL, MODE_SAT, Vec::new()),
            "cmp_eq" => (OP_CMP, MODE_CMP_EQ, Vec::new()),
            "cmp_lt" => (OP_CMP, MODE_CMP_LT, Vec::new()),
            "cmp_gt" => (OP_CMP, MODE_CMP_GT, Vec::new()),
            "to_rat" => (OP_TO_RAT, MODE_NONE, Vec::new()),
            "to_real" => (OP_TO_REAL, MODE_NONE, Vec::new()),
            "refine" => (OP_REFINE, MODE_NONE, Vec::new()),
            _ => return Err(RunError::Unsupported("unsupported op for straight-line runner")),
        };

        if op_name != "lit" {
            for a in split_top_level(args_str, ',') {
                let at = a.trim();
                if at.starts_with('%') {
                    let nid = *env
                        .get(at)
                        .ok_or(RunError::Unsupported("unknown %arg"))?;
                    op_args.push(ArgRef {
                        is_node: 1,
                        idx: nid,
                    });
                } else if let Some(zv) = at.strip_prefix("z=") {
                    let z = zv
                        .parse::<i64>()
                        .map_err(|_| RunError::Unsupported("bad z="))?;
                    let cid = pb.add_const(CONST_INT, z.to_le_bytes().to_vec());
                    op_args.push(ArgRef {
                        is_node: 0,
                        idx: cid,
                    });
                } else {
                    let v = at
                        .parse::<i64>()
                        .map_err(|_| RunError::Unsupported("bad literal arg"))?;
                    let cid = pb.add_const(CONST_INT, v.to_le_bytes().to_vec());
                    op_args.push(ArgRef {
                        is_node: 0,
                        idx: cid,
                    });
                }
            }
        }

        let op_nid = nodes.len() as u32;
        nodes.push(NodeRec {
            out_ty_ids: out_tids.clone(),
            opcode,
            mode,
            args: op_args,
            site_const: site_c,
            cap_mask: CAP_NONE,
            fuel: [1, 1, 1, 0, 64, 0],
            sub_region: vec![],
        });

        if lhs_vars.len() == 1 {
            env.insert(lhs_vars[0].clone(), op_nid);
        } else {
            // Multi-output projection via explicit OP_PROJ(tuple_node, slot_const).
            for (slot, var) in lhs_vars.iter().enumerate() {
                let slot_c = pb.add_const(CONST_INT, (slot as i64).to_le_bytes().to_vec());
                let proj_nid = nodes.len() as u32;
                nodes.push(NodeRec {
                    out_ty_ids: vec![out_tids[slot]],
                    opcode: OP_PROJ,
                    mode: MODE_NONE,
                    args: vec![
                        ArgRef {
                            is_node: 1,
                            idx: op_nid,
                        },
                        ArgRef {
                            is_node: 0,
                            idx: slot_c,
                        },
                    ],
                    site_const: site_c,
                    cap_mask: CAP_NONE,
                    fuel: [1, 1, 1, 0, 64, 0],
                    sub_region: vec![],
                });
                env.insert(var.clone(), proj_nid);
            }
        }
    }

    Ok(QirModule {
        const_pool: pb.consts,
        type_pool: pb.types,
        fn_pool: vec![FnRec {
            name_const: name_c,
            export_flag: 1,
            param_ty_ids,
            ret_ty_id: ret_tid,
            site_const: site_c,
            cap_mask: CAP_NONE,
            fuel: [6, 6, 6, 0, 128, 0],
            up_dep_alg: ALG_SHA3_256,
            up_dep_bytes: vec![0u8; 32],
            nodes,
        }],
    })
}

fn eval_const(c: &ConstEntry) -> Result<RuntimeVal, RunError> {
    match c.kind {
        CONST_INT => {
            let v = i64::from_le_bytes(c.data[..8].try_into().unwrap());
            Ok(RuntimeVal::Int(v))
        }
        CONST_RAT => {
            let n = i64::from_le_bytes(c.data[0..8].try_into().unwrap());
            let d = i64::from_le_bytes(c.data[8..16].try_into().unwrap());
            Ok(RuntimeVal::Rat(
                Rat::new(n as i128, d as i128).map_err(RunError::Halt)?,
            ))
        }
        CONST_SCALED => {
            let k = i64::from_le_bytes(c.data[0..8].try_into().unwrap());
            let z = i32::from_le_bytes(c.data[8..12].try_into().unwrap());
            Ok(RuntimeVal::Scaled(
                Scaled2::new(k as i128, z, 24, 64).map_err(RunError::Halt)?,
            ))
        }
        CONST_SYMEXPR => {
            let z = i32::from_le_bytes(c.data[1..5].try_into().unwrap());
            let (e_lo, e_hi) = e_enclosure(8).map_err(RunError::Halt)?;
            let (lo, _) = e_lo.to_dyadic_bracket(z).map_err(RunError::Halt)?;
            let (_, hi) = e_hi.to_dyadic_bracket(z).map_err(RunError::Halt)?;
            Ok(RuntimeVal::ExactReal {
                z,
                lo,
                hi,
                is_e: true,
            })
        }
        _ => Err(RunError::Unsupported("unexpected const kind")),
    }
}

/// Executes a decoded + validated Spec 16 QirModule's first function.
pub fn exec_qir_module(m: &QirModule, inputs: &[RuntimeVal]) -> Result<Vec<RuntimeVal>, RunError> {
    let f = m.fn_pool.first().ok_or(RunError::Unsupported("empty fn_pool"))?;
    if inputs.len() != f.param_ty_ids.len() {
        return Err(RunError::ArityMismatch {
            expected: f.param_ty_ids.len(),
            got: inputs.len(),
        });
    }

    let mut vals: Vec<RuntimeVal> = Vec::with_capacity(f.nodes.len());
    let mut param_cursor = 0usize;

    let read_arg = |a: &ArgRef, vals: &[RuntimeVal]| -> Result<RuntimeVal, RunError> {
        if a.is_node == 1 {
            Ok(vals[a.idx as usize].clone())
        } else {
            eval_const(&m.const_pool[a.idx as usize])
        }
    };

    for n in &f.nodes {
        let out = match n.opcode {
            OP_CONST => {
                if param_cursor < f.param_ty_ids.len() {
                    let pv = inputs[param_cursor].clone();
                    param_cursor += 1;
                    pv
                } else {
                    eval_const(&m.const_pool[n.args[0].idx as usize])?
                }
            }
            OP_DIV_QR => {
                let a = match read_arg(&n.args[0], &vals)? {
                    RuntimeVal::Int(x) => x,
                    _ => return Err(RunError::Unsupported("div_qr expects Int")),
                };
                let b = match read_arg(&n.args[1], &vals)? {
                    RuntimeVal::Int(x) => x,
                    _ => return Err(RunError::Unsupported("div_qr expects Int")),
                };
                let (q, r) = crate::div_qr(a, b)
                    .map_err(|_| RunError::Halt(EvalHalt::TrapDivByZero))?;
                RuntimeVal::Tuple(vec![RuntimeVal::Int(q), RuntimeVal::Int(r)])
            }
            OP_PROJ => {
                let tup = read_arg(&n.args[0], &vals)?;
                let slot = match read_arg(&n.args[1], &vals)? {
                    RuntimeVal::Int(s) => s as usize,
                    _ => return Err(RunError::Unsupported("bad proj slot")),
                };
                match tup {
                    RuntimeVal::Tuple(elems) => elems[slot].clone(),
                    _ => return Err(RunError::Unsupported("proj on non-tuple")),
                }
            }
            OP_ADD | OP_SUB | OP_MUL => {
                let lhs = read_arg(&n.args[0], &vals)?;
                let rhs = read_arg(&n.args[1], &vals)?;
                match (lhs, rhs, n.opcode, n.mode) {
                    (RuntimeVal::Fuel(f_rem), RuntimeVal::Int(cost), OP_SUB, MODE_CHECKED) => {
                        let c = u64::try_from(cost).map_err(|_| RunError::Halt(EvalHalt::TrapOverflow))?;
                        if f_rem < c {
                            return Err(RunError::Halt(EvalHalt::Exhausted("steps")));
                        }
                        RuntimeVal::Fuel(f_rem - c)
                    }
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), OP_ADD, MODE_CHECKED) => {
                        RuntimeVal::Int(a.checked_add(b).ok_or(RunError::Halt(EvalHalt::TrapOverflow))?)
                    }
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), OP_ADD, MODE_WRAP) => {
                        RuntimeVal::Int(a.wrapping_add(b))
                    }
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), OP_ADD, MODE_SAT) => {
                        RuntimeVal::Int(a.saturating_add(b))
                    }
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), OP_SUB, MODE_CHECKED) => {
                        RuntimeVal::Int(a.checked_sub(b).ok_or(RunError::Halt(EvalHalt::TrapOverflow))?)
                    }
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), OP_MUL, MODE_CHECKED) => {
                        RuntimeVal::Int(a.checked_mul(b).ok_or(RunError::Halt(EvalHalt::TrapOverflow))?)
                    }
                    (RuntimeVal::Scaled(a), RuntimeVal::Scaled(b), OP_ADD, MODE_CHECKED) => {
                        RuntimeVal::Scaled(a.add_chk(b, 24, 64).map_err(RunError::Halt)?)
                    }
                    (RuntimeVal::Scaled(a), RuntimeVal::Scaled(b), OP_MUL, MODE_CHECKED) => {
                        RuntimeVal::Scaled(a.mul_chk(b, 24, 64).map_err(RunError::Halt)?)
                    }
                    _ => return Err(RunError::Unsupported("unsupported arithmetic operands")),
                }
            }
            OP_CMP => {
                let lhs = read_arg(&n.args[0], &vals)?;
                let rhs = read_arg(&n.args[1], &vals)?;
                match (lhs, rhs, n.mode) {
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), MODE_CMP_EQ) => {
                        RuntimeVal::Bool(a == b)
                    }
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), MODE_CMP_LT) => {
                        RuntimeVal::Bool(a < b)
                    }
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), MODE_CMP_GT) => {
                        RuntimeVal::Bool(a > b)
                    }
                    (
                        RuntimeVal::ExactReal {
                            lo: alo, hi: ahi, ..
                        },
                        RuntimeVal::ExactReal {
                            lo: blo, hi: bhi, ..
                        },
                        MODE_CMP_GT,
                    ) => {
                        let dlo = alo - bhi;
                        let dhi = ahi - blo;
                        if dlo > 0 {
                            RuntimeVal::Bool3(1, dlo, dhi)
                        } else if dhi < 0 {
                            RuntimeVal::Bool3(0, dlo, dhi)
                        } else {
                            RuntimeVal::Bool3(2, dlo, dhi)
                        }
                    }
                    _ => return Err(RunError::Unsupported("unsupported cmp operands")),
                }
            }
            OP_TO_RAT => match read_arg(&n.args[0], &vals)? {
                RuntimeVal::Int(a) => {
                    RuntimeVal::Rat(Rat::new(a as i128, 1).map_err(RunError::Halt)?)
                }
                RuntimeVal::Rat(r) => RuntimeVal::Rat(r),
                _ => return Err(RunError::Unsupported("to_rat expects Int/Rat")),
            },
            OP_TO_REAL => {
                let r = match read_arg(&n.args[0], &vals)? {
                    RuntimeVal::Rat(r) => r,
                    _ => return Err(RunError::Unsupported("to_real expects Rat")),
                };
                let z = match read_arg(&n.args[1], &vals)? {
                    RuntimeVal::Int(z) => z as i32,
                    _ => return Err(RunError::Unsupported("to_real expects z")),
                };
                let (lo, hi) = r.to_dyadic_bracket(z).map_err(RunError::Halt)?;
                RuntimeVal::ExactReal {
                    z,
                    lo,
                    hi,
                    is_e: false,
                }
            }
            OP_REFINE => {
                let er = read_arg(&n.args[0], &vals)?;
                let target_z = match read_arg(&n.args[1], &vals)? {
                    RuntimeVal::Int(z) => z as i32,
                    _ => return Err(RunError::Unsupported("refine expects target_z")),
                };
                let f_rem = match read_arg(&n.args[2], &vals)? {
                    RuntimeVal::Fuel(x) => x,
                    _ => return Err(RunError::Unsupported("refine expects Fuel")),
                };
                if f_rem == 0 {
                    return Err(RunError::Halt(EvalHalt::Exhausted("steps")));
                }
                match er {
                    RuntimeVal::ExactReal { is_e: true, .. } => {
                        let (e_lo, e_hi) = e_enclosure(8).map_err(RunError::Halt)?;
                        let (lo, _) = e_lo.to_dyadic_bracket(target_z).map_err(RunError::Halt)?;
                        let (_, hi) = e_hi.to_dyadic_bracket(target_z).map_err(RunError::Halt)?;
                        RuntimeVal::Tuple(vec![
                            RuntimeVal::ExactReal {
                                z: target_z,
                                lo,
                                hi,
                                is_e: true,
                            },
                            RuntimeVal::Fuel(f_rem - 1),
                        ])
                    }
                    _ => return Err(RunError::Unsupported("refine only supports e in Stage-0")),
                }
            }
            OP_RET => {
                let mut ret_vals = Vec::with_capacity(n.args.len());
                for a in &n.args {
                    ret_vals.push(read_arg(a, &vals)?);
                }
                return Ok(ret_vals);
            }
            _ => return Err(RunError::Unsupported("unsupported runtime opcode")),
        };
        vals.push(out);
    }

    Err(RunError::Unsupported("function ended without ret()"))
}

pub fn run_qnl_file(path: &str, raw_args: &[i64]) -> Result<String, RunError> {
    let src = std::fs::read_to_string(path)
        .map_err(|e| RunError::Parse(format!("io {path}: {e}")))?;
    let module = lower_qexpr_to_qir(&src)?;
    let bin = encode_module_qir(&module);
    let decoded = decode_module_qir(&bin, &[]).map_err(RunError::Bin)?;
    let validated_nodes = validate_module(&decoded, false).map_err(RunError::Bin)?;

    let f = &decoded.fn_pool[0];
    if raw_args.len() != f.param_ty_ids.len() {
        return Err(RunError::ArityMismatch {
            expected: f.param_ty_ids.len(),
            got: raw_args.len(),
        });
    }
    let mut inputs = Vec::with_capacity(raw_args.len());
    for (&arg, &tid) in raw_args.iter().zip(f.param_ty_ids.iter()) {
        match decoded.type_pool[tid as usize].tag {
            TY_INT => inputs.push(RuntimeVal::Int(arg)),
            TY_FUEL => inputs.push(RuntimeVal::Fuel(
                u64::try_from(arg).map_err(|_| RunError::Halt(EvalHalt::TrapOverflow))?,
            )),
            _ => return Err(RunError::Unsupported("CLI supports Int/Fuel params only")),
        }
    }
    let out = exec_qir_module(&decoded, &inputs)?;
    Ok(format!(
        "OK run: qir_bytes={} validated_nodes={} out={:?}",
        bin.len(),
        validated_nodes,
        out
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowers_validates_and_runs_example01_directly() {
        let src = std::fs::read_to_string("../examples/01_div_qr_exact_int.qnl").unwrap();
        let m = lower_qexpr_to_qir(&src).unwrap();
        let bin = encode_module_qir(&m);
        let dec = decode_module_qir(&bin, &[]).unwrap();
        assert_eq!(validate_module(&dec, true), Ok(10));

        assert_eq!(
            exec_qir_module(
                &dec,
                &[
                    RuntimeVal::Int(6),
                    RuntimeVal::Int(2),
                    RuntimeVal::Fuel(10),
                ]
            ),
            Ok(vec![RuntimeVal::Bool(true), RuntimeVal::Fuel(6)])
        );
        assert_eq!(
            exec_qir_module(
                &dec,
                &[
                    RuntimeVal::Int(7),
                    RuntimeVal::Int(2),
                    RuntimeVal::Fuel(10),
                ]
            ),
            Ok(vec![RuntimeVal::Bool(false), RuntimeVal::Fuel(6)])
        );
        assert_eq!(
            exec_qir_module(
                &dec,
                &[
                    RuntimeVal::Int(7),
                    RuntimeVal::Int(0),
                    RuntimeVal::Fuel(10),
                ]
            ),
            Err(RunError::Halt(EvalHalt::TrapDivByZero))
        );
        assert_eq!(
            exec_qir_module(
                &dec,
                &[
                    RuntimeVal::Int(6),
                    RuntimeVal::Int(2),
                    RuntimeVal::Fuel(3),
                ]
            ),
            Err(RunError::Halt(EvalHalt::Exhausted("steps")))
        );
    }

    #[test]
    fn lowers_and_runs_exact_real_refine_pipeline() {
        let qnl = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,512,24)]
export fn $e_gt(%f0 : Fuel) -> (Bool3, Fuel) [site=@(s0), cap=none, fuel=(10,10,10,0,512,24)] {
  %e0 : ExactReal = lit(e, z=4) [use=$t]
  %e1,%f1 : ExactReal, Fuel = refine(%e0, 12, %f0) [use=$t]
  %r0 : Rat = lit(2718/1000) [use=$t]
  %rhs : ExactReal = to_real(%r0, z=12) [use=$t]
  %cmp : Bool3 = cmp_gt(%e1, %rhs) [use=$t]
  ret(%cmp, %f1) [use=$t]
}
";
        let m = lower_qexpr_to_qir(qnl).unwrap();
        let bin = encode_module_qir(&m);
        let dec = decode_module_qir(&bin, &[]).unwrap();
        assert_eq!(validate_module(&dec, false), Err(QirBinError::LinearTokenReused(2)));
        assert_eq!(
            exec_qir_module(&dec, &[RuntimeVal::Fuel(5)]),
            Ok(vec![RuntimeVal::Bool3(1, 1, 3), RuntimeVal::Fuel(4)])
        );
    }
}
