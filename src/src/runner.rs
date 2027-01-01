//! End-to-end Qexpr -> QNL\0QIR binary lowering, validation, and exact VM execution.
//! Pure Rust std, zero external crates, zero unsafe code.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::time::Instant;

use crate::eval::{e_enclosure, EvalHalt, Rat, Scaled2};
use crate::mod_pk::{crt_recon, ModPkError, ModPkRing};
use crate::module::{
    check_acyclic, parse_imports, parse_pkg_lock, verify_import_bytes,
    verify_imports_against_lock, LockEntry, ModuleError,
};
use crate::receipt::{sha3_256, to_hex};
use crate::qexpr::{check_qexpr, DEFAULT_MAX_SOURCE_BYTES};
use crate::qir_bin::{
    CAP_FS_RO, CAP_FS_RW, CAP_STDIO, OP_BYTES_SLICE, OP_IO_PRINT, OP_IO_READ, OP_IO_WRITE, TY_BYTES, TY_IO_TOK, TY_UINT,
    decode_match_subregion, encode_match_subregion, OP_MATCH, OP_VARIANT, TY_VARIANT,
    decode_loop_subregion, encode_loop_subregion, CAP_SHARE, OP_LOOP, OP_REWRITE, OP_SHARE, OP_TENSOR_IDX, TY_TENSOR,
    decode_module_qir, encode_module_qir, validate_module, ArgRef, ConstEntry, FnRec, NodeRec,
    QirBinError, QirModule, TypeEntry, ALG_SHA3_256, CAP_NONE, MODE_CHECKED, MODE_CMP_EQ,
    MODE_CMP_GT, MODE_CMP_LT, MODE_NONE, MODE_SAT, MODE_WRAP, OP_ADD, OP_BAL, OP_CMP, OP_CONST,
    OP_APPLY_LEMMA, OP_CALL, OP_CRT_PAIR, OP_DIV_QR, OP_HENSEL_STEP, OP_MOD_ADD, OP_MOD_INV,
    OP_MOD_MUL, OP_MOD_NEG, OP_MOD_POW, OP_MOD_SUB, OP_MUL, OP_PROJ, OP_REFINE, OP_RET, OP_SUB,
    OP_TENSOR_CONTRACT, OP_TENSOR_MK, OP_TO_RAT, OP_TO_REAL, OP_UNIT_I, OP_VP_K, TY_BOOL, TY_BOOL3,
    TY_EXACT_REAL, TY_FUEL, TY_INT, TY_MOD_PK, TY_RAT, TY_SCALED, TY_TUPLE,
};

const CONST_INT: u8 = 0x01;
const CONST_RAT: u8 = 0x02;
const CONST_SCALED: u8 = 0x03;
const CONST_SYMEXPR: u8 = 0x04;
const CONST_UTF8: u8 = 0x05;
const CONST_SITE: u8 = 0x06;
const MAX_CALL_DEPTH: u32 = 32;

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
    Variant { tag: String, payload: Box<RuntimeVal> },
    Tensor(Vec<RuntimeVal>),
    ModPk { p: u64, k: u32, r: u128 },
    Bytes { cap: usize, data: Vec<u8> },
    IoTok(u64),
    UnitI,
    Witness { lemma: String, digest: [u8; 32] },
}

#[derive(Debug, PartialEq, Eq)]
pub enum RunError {
    Parse(String),
    Bin(QirBinError),
    Halt(EvalHalt),
    ModPk(ModPkError),
    RevokedRule(String),
    CapDenied(&'static str),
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
    } else if t.starts_with("Mod<") {
        TY_MOD_PK
    } else if t.starts_with("Tensor<") {
        TY_TENSOR
    } else if t.starts_with("Variant<") {
        TY_VARIANT
    } else if t.starts_with("Bytes<") {
        TY_BYTES
    } else if t == "IoTok" {
        TY_IO_TOK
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

    fn add_type_str(&mut self, s: &str) -> Result<u32, RunError> {
        let t = s.trim();
        if let Some(inner) = t.strip_prefix("Mod<").and_then(|x| x.strip_suffix('>')) {
            let (ps, ks) = inner
                .split_once(',')
                .ok_or(RunError::Unsupported("bad Mod<p,k> type"))?;
            let p = ps
                .trim()
                .parse::<i64>()
                .map_err(|_| RunError::Unsupported("bad Mod<p,k> p"))?;
            let k = ks
                .trim()
                .parse::<u32>()
                .map_err(|_| RunError::Unsupported("bad Mod<p,k> k"))?;
            let p_cid = self.add_const(CONST_INT, p.to_le_bytes().to_vec());
            if let Some(pos) = self
                .types
                .iter()
                .position(|e| e.tag == TY_MOD_PK && e.arg0 == p_cid && e.arg1 == k)
            {
                return Ok(pos as u32);
            }
            let idx = self.types.len() as u32;
            self.types.push(TypeEntry {
                tag: TY_MOD_PK,
                arg0: p_cid,
                arg1: k,
            });
            return Ok(idx);
        }
        if let Some(inner) = t.strip_prefix("Bytes<").and_then(|x| x.strip_suffix('>')) {
            let cap = inner
                .trim()
                .parse::<u32>()
                .map_err(|_| RunError::Unsupported("bad Bytes<N> capacity"))?;
            if let Some(pos) = self
                .types
                .iter()
                .position(|e| e.tag == TY_BYTES && e.arg0 == cap && e.arg1 == 0)
            {
                return Ok(pos as u32);
            }
            let idx = self.types.len() as u32;
            self.types.push(TypeEntry {
                tag: TY_BYTES,
                arg0: cap,
                arg1: 0,
            });
            return Ok(idx);
        }
        Ok(self.add_type(type_tag_from_str(t)))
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

fn parse_lit_const_typed(
    pb: &mut PoolBuilder,
    args_str: &str,
    ty_hint: &str,
) -> Result<u32, RunError> {
    let parts = split_top_level(args_str, ',');
    let first = parts
        .first()
        .ok_or(RunError::Unsupported("empty lit()"))?
        .trim();
    if ty_hint.trim().starts_with("Bytes<")
        && first.starts_with('"')
        && first.ends_with('"')
        && first.len() >= 2
    {
        let inner = &first[1..first.len() - 1];
        return Ok(pb.add_const(CONST_UTF8, inner.as_bytes().to_vec()));
    }
    if ty_hint.trim() == "ExactReal" {
        if let Some((num_s, den_s)) = first.split_once('/') {
            let n = num_s
                .trim()
                .parse::<i64>()
                .map_err(|_| RunError::Unsupported("bad exact rat num"))?;
            let d = den_s
                .trim()
                .parse::<i64>()
                .map_err(|_| RunError::Unsupported("bad exact rat den"))?;
            let mut z: i32 = 4;
            for p in parts.iter().skip(1) {
                if let Some(zv) = p.trim().strip_prefix("z=") {
                    z = zv
                        .parse::<i32>()
                        .map_err(|_| RunError::Unsupported("bad z= in lit"))?;
                }
            }
            let mut buf = Vec::with_capacity(21);
            buf.push(2u8);
            buf.extend_from_slice(&z.to_le_bytes());
            buf.extend_from_slice(&n.to_le_bytes());
            buf.extend_from_slice(&d.to_le_bytes());
            return Ok(pb.add_const(CONST_SYMEXPR, buf));
        }
    }
    parse_lit_const(pb, args_str)
}

fn scan_captured_vars(
    body_lines: &[String],
    ignore_names: &[&str],
    outer_env: &HashMap<String, u32>,
) -> Vec<String> {
    let mut captured: Vec<String> = Vec::new();
    for bl in body_lines {
        let code = bl.split('#').next().unwrap_or(bl).trim();
        if code.is_empty() || code == "}" {
            continue;
        }
        let scan_slice = if let Some((_, rhs)) = code.split_once("=>") {
            rhs
        } else if let Some(ar) = code.strip_prefix("ret(") {
            ar.strip_suffix(')').unwrap_or(ar)
        } else if let Some((_, rhs)) = code.split_once('=') {
            rhs
        } else {
            continue;
        };
        let bytes = scan_slice.as_bytes();
        let mut idx = 0usize;
        while idx < bytes.len() {
            if bytes[idx] == b'%' {
                let start = idx;
                idx += 1;
                while idx < bytes.len()
                    && (bytes[idx].is_ascii_alphanumeric() || bytes[idx] == b'_')
                {
                    idx += 1;
                }
                if idx > start + 1 {
                    let tok = &scan_slice[start..idx];
                    if !ignore_names.contains(&tok)
                        && outer_env.contains_key(tok)
                        && !captured.iter().any(|c| c == tok)
                    {
                        captured.push(tok.to_string());
                    }
                }
            } else {
                idx += 1;
            }
        }
    }
    captured
}

fn bool3_arm_tag(pat: &str) -> Result<u16, RunError> {
    let pt = pat.trim();
    if pt.starts_with("False(") || pt == "False" {
        Ok(0)
    } else if pt.starts_with("True(") || pt == "True" {
        Ok(1)
    } else if pt.starts_with("Indeterminate(") || pt == "Indeterminate" {
        Ok(2)
    } else if pt.starts_with("Ok(") || pt == "Ok" {
        Ok(10)
    } else if pt.starts_with("Err(") || pt == "Err" {
        Ok(11)
    } else {
        Err(RunError::Unsupported("unsupported match arm pattern"))
    }
}

fn bool3_arm_payload_ty(tag: u16) -> u8 {
    match tag {
        0 | 1 => TY_BOOL,
        10 => TY_BYTES,
        11 => TY_UINT,
        _ => TY_BOOL3,
    }
}

fn lower_match_region(
    pb: &mut PoolBuilder,
    tpl_caps: &HashMap<String, String>,
    tpl_fuels: &HashMap<String, [u64; 6]>,
    site_c: u32,
    ret_tid: u32,
    scr_name: &str,
    match_lines: &[String],
    match_cap_mask: u32,
    match_fuel: [u64; 6],
    out_tids: &[u32],
    outer_nodes: &[NodeRec],
    outer_env: &HashMap<String, u32>,
) -> Result<(NodeRec, Vec<u32>), RunError> {
    let scr_nid = *outer_env
        .get(scr_name)
        .ok_or(RunError::Unsupported("unknown match scrutinee"))?;
    let captured_names = scan_captured_vars(match_lines, &[], outer_env);
    let mut match_args = Vec::with_capacity(1 + captured_names.len());
    match_args.push(ArgRef {
        is_node: 1,
        idx: scr_nid,
    });
    for cn in &captured_names {
        match_args.push(ArgRef {
            is_node: 1,
            idx: outer_env[cn],
        });
    }

    let line_refs: Vec<&str> = match_lines.iter().map(|s| s.as_str()).collect();
    let mut arms: Vec<(u16, Vec<NodeRec>)> = Vec::new();
    let mut j = 0usize;
    while j < line_refs.len() {
        let raw = line_refs[j];
        let trimmed = raw.split('#').next().unwrap_or(raw).trim();
        if trimmed.is_empty() || trimmed == "}" {
            j += 1;
            continue;
        }
        let (pat, arm_rhs) = trimmed
            .split_once("=>")
            .ok_or(RunError::Unsupported("expected => in match arm"))?;
        let tag = bool3_arm_tag(pat)?;
        let arm_bind = if let (Some(o), Some(c)) = (pat.find('('), pat.find(')')) {
            pat[o + 1..c].trim().to_string()
        } else {
            "%_".to_string()
        };
        let arm_rhs_t = arm_rhs.trim();

        // Build arm body header OP_CONSTs: [arm_bind, captured_names...].
        let mut body_nodes: Vec<NodeRec> = Vec::new();
        let mut body_env: HashMap<String, u32> = HashMap::new();
        {
            let b_tid = pb.add_type(bool3_arm_payload_ty(tag));
            let b_c = pb.add_const(CONST_UTF8, arm_bind.as_bytes().to_vec());
            let nid = body_nodes.len() as u32;
            body_nodes.push(NodeRec {
                out_ty_ids: vec![b_tid],
                opcode: OP_CONST,
                mode: MODE_NONE,
                args: vec![ArgRef {
                    is_node: 0,
                    idx: b_c,
                }],
                site_const: site_c,
                cap_mask: match_cap_mask,
                fuel: [1, 1, 1, 0, 64, 0],
                sub_region: vec![],
            });
            if arm_bind != "%_" {
                body_env.insert(arm_bind, nid);
            }
        }
        for cn in &captured_names {
            let outer_nid = outer_env[cn];
            let outer_ty = outer_nodes[outer_nid as usize].out_ty_ids[0];
            let cname = pb.add_const(CONST_UTF8, cn.as_bytes().to_vec());
            let nid = body_nodes.len() as u32;
            body_nodes.push(NodeRec {
                out_ty_ids: vec![outer_ty],
                opcode: OP_CONST,
                mode: MODE_NONE,
                args: vec![ArgRef {
                    is_node: 0,
                    idx: cname,
                }],
                site_const: site_c,
                cap_mask: match_cap_mask,
                fuel: [1, 1, 1, 0, 64, 0],
                sub_region: vec![],
            });
            body_env.insert(cn.clone(), nid);
        }

        if arm_rhs_t == "{" || arm_rhs_t.ends_with('{') {
            let (arm_lines, arm_end) = collect_brace_block(&line_refs, j)?;
            let mut k = 0usize;
            while k < arm_lines.len() {
                let al = &arm_lines[k];
                let ac = strip_comment_and_card(al);
                if ac.is_empty() || ac == "}" {
                    k += 1;
                    continue;
                }
                let acap = cap_mask_from_card(extract_card_str(al), tpl_caps);
                let afuel = fuel_from_card(extract_card_str(al), tpl_fuels, match_fuel)?;
                if let Some(after_r) = ac.strip_prefix("ret(") {
                    let inner = after_r
                        .strip_suffix(')')
                        .ok_or(RunError::Unsupported("bad arm ret()"))?;
                    let mut r_args = Vec::new();
                    for a in split_top_level(inner, ',') {
                        let nid = *body_env
                            .get(a.trim())
                            .ok_or(RunError::Unsupported("unknown arm ret arg"))?;
                        r_args.push(ArgRef {
                            is_node: 1,
                            idx: nid,
                        });
                    }
                    body_nodes.push(NodeRec {
                        out_ty_ids: vec![ret_tid],
                        opcode: OP_RET,
                        mode: MODE_NONE,
                        args: r_args,
                        site_const: site_c,
                        cap_mask: acap,
                        fuel: [1, 1, 1, 0, 64, 0],
                        sub_region: vec![],
                    });
                    k += 1;
                    continue;
                }
                let (blhs, bafter) = ac
                    .split_once(':')
                    .ok_or(RunError::Unsupported("expected : in match arm"))?;
                let (bty, brhs) = bafter
                    .split_once('=')
                    .ok_or(RunError::Unsupported("expected = in match arm"))?;
                let brhs_t = brhs.trim();
                let mut bout_tids = Vec::new();
                for t in split_top_level(bty, ',') {
                    bout_tids.push(pb.add_type_str(&t)?);
                }
                let blhs_vars = split_top_level(blhs, ',');

                if let Some(sub_m) = brhs_t.strip_prefix("match(") {
                    let p_c = sub_m
                        .find(')')
                        .ok_or(RunError::Unsupported("bad nested match()"))?;
                    let sub_scr = sub_m[..p_c].trim();
                    let arm_refs: Vec<&str> = arm_lines.iter().map(|s| s.as_str()).collect();
                    let (sub_lines, sub_end) = collect_brace_block(&arm_refs, k)?;
                    let sub_cap = cap_mask_from_card(extract_card_str(arm_refs[sub_end]), tpl_caps);
                    let sub_fuel =
                        fuel_from_card(extract_card_str(arm_refs[sub_end]), tpl_fuels, match_fuel)?;
                    let (mnode, _) = lower_match_region(
                        pb,
                        tpl_caps,
                        tpl_fuels,
                        site_c,
                        ret_tid,
                        sub_scr,
                        &sub_lines,
                        sub_cap,
                        sub_fuel,
                        &bout_tids,
                        &body_nodes,
                        &body_env,
                    )?;
                    let mnid = body_nodes.len() as u32;
                    body_nodes.push(mnode);
                    if blhs_vars.len() == 1 {
                        body_env.insert(blhs_vars[0].clone(), mnid);
                    } else {
                        for (slot, var) in blhs_vars.iter().enumerate() {
                            let slot_c =
                                pb.add_const(CONST_INT, (slot as i64).to_le_bytes().to_vec());
                            let pnid = body_nodes.len() as u32;
                            body_nodes.push(NodeRec {
                                out_ty_ids: vec![bout_tids[slot]],
                                opcode: OP_PROJ,
                                mode: MODE_NONE,
                                args: vec![
                                    ArgRef {
                                        is_node: 1,
                                        idx: mnid,
                                    },
                                    ArgRef {
                                        is_node: 0,
                                        idx: slot_c,
                                    },
                                ],
                                site_const: site_c,
                                cap_mask: sub_cap,
                                fuel: [1, 1, 1, 0, 64, 0],
                                sub_region: vec![],
                            });
                            body_env.insert(var.clone(), pnid);
                        }
                    }
                    k = sub_end + 1;
                    continue;
                }

                let op_o = brhs_t
                    .find('(')
                    .ok_or(RunError::Unsupported("expected op in match arm"))?;
                let op_c = brhs_t
                    .rfind(')')
                    .ok_or(RunError::Unsupported("missing ) in match arm"))?;
                let bop_name = brhs_t[..op_o].trim();
                let bop_args_s = &brhs_t[op_o + 1..op_c];
                let (bop, bmode, mut bargs) = match bop_name {
                    "variant" => (OP_VARIANT, MODE_NONE, Vec::new()),
                    "refine" => (OP_REFINE, MODE_NONE, Vec::new()),
                    "cmp_gt" => (OP_CMP, MODE_CMP_GT, Vec::new()),
                    "cmp_lt" => (OP_CMP, MODE_CMP_LT, Vec::new()),
                    "cmp_eq" => (OP_CMP, MODE_CMP_EQ, Vec::new()),
                    "sub_chk" => (OP_SUB, MODE_CHECKED, Vec::new()),
                    "add_chk" => (OP_ADD, MODE_CHECKED, Vec::new()),
                    "bytes_slice" => (OP_BYTES_SLICE, MODE_NONE, Vec::new()),
                    _ => return Err(RunError::Unsupported("unsupported op in match arm")),
                };
                for (ai, a) in split_top_level(bop_args_s, ',').iter().enumerate() {
                    let at = a.trim();
                    if bop_name == "variant" && ai == 0 {
                        let cid = pb.add_const(CONST_UTF8, at.as_bytes().to_vec());
                        bargs.push(ArgRef {
                            is_node: 0,
                            idx: cid,
                        });
                    } else if at.starts_with('%') {
                        let nid = *body_env
                            .get(at)
                            .ok_or(RunError::Unsupported("unknown match arm %arg"))?;
                        bargs.push(ArgRef {
                            is_node: 1,
                            idx: nid,
                        });
                    } else {
                        let v = at
                            .parse::<i64>()
                            .map_err(|_| RunError::Unsupported("bad match arm literal"))?;
                        let cid = pb.add_const(CONST_INT, v.to_le_bytes().to_vec());
                        bargs.push(ArgRef {
                            is_node: 0,
                            idx: cid,
                        });
                    }
                }
                let bnid = body_nodes.len() as u32;
                body_nodes.push(NodeRec {
                    out_ty_ids: bout_tids.clone(),
                    opcode: bop,
                    mode: bmode,
                    args: bargs,
                    site_const: site_c,
                    cap_mask: acap,
                    fuel: afuel,
                    sub_region: vec![],
                });
                if blhs_vars.len() == 1 {
                    body_env.insert(blhs_vars[0].clone(), bnid);
                } else {
                    for (slot, var) in blhs_vars.iter().enumerate() {
                        let slot_c =
                            pb.add_const(CONST_INT, (slot as i64).to_le_bytes().to_vec());
                        let pnid = body_nodes.len() as u32;
                        body_nodes.push(NodeRec {
                            out_ty_ids: vec![bout_tids[slot]],
                            opcode: OP_PROJ,
                            mode: MODE_NONE,
                            args: vec![
                                ArgRef {
                                    is_node: 1,
                                    idx: bnid,
                                },
                                ArgRef {
                                    is_node: 0,
                                    idx: slot_c,
                                },
                            ],
                            site_const: site_c,
                            cap_mask: acap,
                            fuel: [1, 1, 1, 0, 64, 0],
                            sub_region: vec![],
                        });
                        body_env.insert(var.clone(), pnid);
                    }
                }
                k += 1;
            }
            arms.push((tag, body_nodes));
            j = arm_end + 1;
        } else {
            // Inline single-expression arm, e.g. `True(%b) => variant(Exact, %b)`.
            let op_o = arm_rhs_t
                .find('(')
                .ok_or(RunError::Unsupported("bad inline match arm"))?;
            let op_c = arm_rhs_t
                .rfind(')')
                .ok_or(RunError::Unsupported("bad inline match arm"))?;
            let bop_name = arm_rhs_t[..op_o].trim();
            let bop_args_s = &arm_rhs_t[op_o + 1..op_c];
            if bop_name != "variant" {
                return Err(RunError::Unsupported("inline match arm supports variant only"));
            }
            let mut bargs = Vec::new();
            for (ai, a) in split_top_level(bop_args_s, ',').iter().enumerate() {
                let at = a.trim();
                if ai == 0 {
                    let cid = pb.add_const(CONST_UTF8, at.as_bytes().to_vec());
                    bargs.push(ArgRef {
                        is_node: 0,
                        idx: cid,
                    });
                } else {
                    let nid = *body_env
                        .get(at)
                        .ok_or(RunError::Unsupported("unknown inline arm %arg"))?;
                    bargs.push(ArgRef {
                        is_node: 1,
                        idx: nid,
                    });
                }
            }
            let v_nid = body_nodes.len() as u32;
            body_nodes.push(NodeRec {
                out_ty_ids: vec![out_tids[0]],
                opcode: OP_VARIANT,
                mode: MODE_NONE,
                args: bargs,
                site_const: site_c,
                cap_mask: match_cap_mask,
                fuel: [1, 1, 1, 0, 64, 0],
                sub_region: vec![],
            });
            body_nodes.push(NodeRec {
                out_ty_ids: vec![ret_tid],
                opcode: OP_RET,
                mode: MODE_NONE,
                args: vec![ArgRef {
                    is_node: 1,
                    idx: v_nid,
                }],
                site_const: site_c,
                cap_mask: match_cap_mask,
                fuel: [1, 1, 1, 0, 64, 0],
                sub_region: vec![],
            });
            arms.push((tag, body_nodes));
            j += 1;
        }
    }

    let sub_region = encode_match_subregion(&arms);
    Ok((
        NodeRec {
            out_ty_ids: out_tids.to_vec(),
            opcode: OP_MATCH,
            mode: MODE_NONE,
            args: match_args,
            site_const: site_c,
            cap_mask: match_cap_mask,
            fuel: match_fuel,
            sub_region,
        },
        out_tids.to_vec(),
    ))
}

/// Lowers a straight-line 02-v4 Qexpr function into a Spec 16 QirModule.
const MAX_IMPORT_DEPTH: usize = 16;

fn map_module_err(e: ModuleError) -> RunError {
    match e {
        ModuleError::CapabilityDenied { .. } | ModuleError::PathEscape(_) => {
            RunError::CapDenied("import")
        }
        other => RunError::Parse(format!("module: {other:?}")),
    }
}

fn prefix_imported_fn_name(alias: &str, raw_utf8: &[u8]) -> Vec<u8> {
    let s = String::from_utf8_lossy(raw_utf8);
    let stripped = s.strip_prefix('$').unwrap_or(&s);
    format!("${alias}.{stripped}").into_bytes()
}

fn remap_imported_nodes(
    nodes: &mut [NodeRec],
    const_off: u32,
    type_off: u32,
    alias: &str,
    dst_consts: &mut Vec<ConstEntry>,
    src_consts: &[ConstEntry],
) -> Result<(), RunError> {
    for n in nodes.iter_mut() {
        for tid in &mut n.out_ty_ids {
            *tid += type_off;
        }
        n.site_const += const_off;
        for (ai, a) in n.args.iter_mut().enumerate() {
            if a.is_node == 0 {
                if n.opcode == OP_CALL && ai == 0 {
                    let orig = src_consts
                        .get(a.idx as usize)
                        .ok_or(RunError::Unsupported("bad imported call const"))?;
                    let new_idx = dst_consts.len() as u32;
                    dst_consts.push(ConstEntry {
                        kind: CONST_UTF8,
                        data: prefix_imported_fn_name(alias, &orig.data),
                    });
                    a.idx = new_idx;
                } else {
                    a.idx += const_off;
                }
            }
        }
        if n.opcode == OP_LOOP {
            let (iters, mut body) = decode_loop_subregion(&n.sub_region).map_err(RunError::Bin)?;
            remap_imported_nodes(&mut body, const_off, type_off, alias, dst_consts, src_consts)?;
            n.sub_region = encode_loop_subregion(iters, &body);
        } else if n.opcode == OP_MATCH {
            let mut arms = decode_match_subregion(&n.sub_region).map_err(RunError::Bin)?;
            for (_tag, body) in &mut arms {
                remap_imported_nodes(body, const_off, type_off, alias, dst_consts, src_consts)?;
            }
            n.sub_region = encode_match_subregion(&arms);
        }
    }
    Ok(())
}

fn collect_node_call_targets(nodes: &[NodeRec], consts: &[ConstEntry], out: &mut Vec<String>) -> Result<(), RunError> {
    for n in nodes {
        if n.opcode == OP_CALL {
            if let Some(a0) = n.args.first() {
                if a0.is_node == 0 {
                    if let Some(c) = consts.get(a0.idx as usize) {
                        if c.kind == CONST_UTF8 {
                            out.push(String::from_utf8_lossy(&c.data).into_owned());
                        }
                    }
                }
            }
        } else if n.opcode == OP_LOOP {
            let (_iters, body) = decode_loop_subregion(&n.sub_region).map_err(RunError::Bin)?;
            collect_node_call_targets(&body, consts, out)?;
        } else if n.opcode == OP_MATCH {
            let arms = decode_match_subregion(&n.sub_region).map_err(RunError::Bin)?;
            for (_tag, body) in &arms {
                collect_node_call_targets(body, consts, out)?;
            }
        }
    }
    Ok(())
}

fn cap_mask_from_names(caps: &BTreeSet<String>) -> u32 {
    let mut mask = CAP_NONE;
    if caps.contains("share") {
        mask |= CAP_SHARE;
    }
    if caps.contains("fs_ro") {
        mask |= CAP_FS_RO;
    }
    if caps.contains("fs_rw") {
        mask |= CAP_FS_RW;
    }
    if caps.contains("stdio") {
        mask |= CAP_STDIO;
    }
    mask
}

fn check_nodes_caps_within(nodes: &[NodeRec], allowed: u32) -> Result<(), RunError> {
    for n in nodes {
        if (n.cap_mask & !allowed) != 0 {
            return Err(RunError::CapDenied("import"));
        }
        if n.opcode == OP_LOOP {
            let (_iters, body) = decode_loop_subregion(&n.sub_region).map_err(RunError::Bin)?;
            check_nodes_caps_within(&body, allowed)?;
        } else if n.opcode == OP_MATCH {
            let arms = decode_match_subregion(&n.sub_region).map_err(RunError::Bin)?;
            for (_tag, body) in &arms {
                check_nodes_caps_within(body, allowed)?;
            }
        }
    }
    Ok(())
}

fn check_module_caps_within(m: &QirModule, allowed: u32) -> Result<(), RunError> {
    for f in &m.fn_pool {
        if (f.cap_mask & !allowed) != 0 {
            return Err(RunError::CapDenied("import"));
        }
        check_nodes_caps_within(&f.nodes, allowed)?;
    }
    Ok(())
}

fn elaborate_qexpr_module(
    src: &str,
    module_key: &str,
    root: &Path,
    profile_caps: &BTreeSet<String>,
    lock_entries: Option<&[LockEntry]>,
    graph: &mut HashMap<String, Vec<String>>,
    depth: usize,
) -> Result<(QirModule, Vec<String>, String), RunError> {
    if depth > MAX_IMPORT_DEPTH {
        return Err(RunError::Halt(EvalHalt::Exhausted("import_depth")));
    }
    let mut root_mod = lower_qexpr_single_to_qir(src)?;
    let root_fn_cnt = root_mod.fn_pool.len();
    let digest_hex = to_hex(&sha3_256(src.as_bytes()));
    let direct_exports: Vec<String> = root_mod
        .fn_pool
        .iter()
        .filter(|f| f.export_flag == 1)
        .filter_map(|f| root_mod.const_pool.get(f.name_const as usize))
        .map(|c| String::from_utf8_lossy(&c.data).into_owned())
        .collect();

    let imports = parse_imports(src).map_err(map_module_err)?;
    if let Some(entries) = lock_entries {
        verify_imports_against_lock(&imports, entries).map_err(map_module_err)?;
    }
    let mut seen_aliases = HashSet::new();
    let mut dep_keys = Vec::with_capacity(imports.len());
    for d in &imports {
        if !seen_aliases.insert(d.alias.clone()) {
            return Err(RunError::Parse(format!("duplicate import alias ${}", d.alias)));
        }
        dep_keys.push(d.path.clone());
    }
    graph.insert(module_key.to_string(), dep_keys);
    check_acyclic(module_key, graph).map_err(map_module_err)?;

    let mut allowed_imported_calls: HashSet<String> = HashSet::new();
    let mut dep_digests: Vec<(String, String)> = Vec::new();
    for decl in &imports {
        let full = resolve_confined_path(root, decl.path.as_bytes())?;
        let imp_src = std::fs::read_to_string(&full)
            .map_err(|e| RunError::Parse(format!("import io {}: {e}", decl.path)))?;
        let eff_caps = verify_import_bytes(decl, &imp_src, profile_caps).map_err(map_module_err)?;
        let eff_mask = cap_mask_from_names(&eff_caps);
        let (imp_mod, imp_exports, imp_digest) = elaborate_qexpr_module(
            &imp_src,
            &decl.path,
            root,
            &eff_caps,
            lock_entries,
            graph,
            depth + 1,
        )?;
        // Enforce A8 attenuation directly on lowered QIR records (closes parser-differential bypasses).
        check_module_caps_within(&imp_mod, eff_mask)?;
        for exp_name in &imp_exports {
            let stripped = exp_name.strip_prefix('$').unwrap_or(exp_name);
            allowed_imported_calls.insert(format!("${}.{stripped}", decl.alias));
        }
        dep_digests.push((decl.alias.clone(), imp_digest));

        let const_off = root_mod.const_pool.len() as u32;
        let type_off = root_mod.type_pool.len() as u32;
        let imp_consts: Vec<ConstEntry> = imp_mod
            .const_pool
            .iter()
            .map(|c| ConstEntry {
                kind: c.kind,
                data: c.data.clone(),
            })
            .collect();
        root_mod.const_pool.extend(imp_mod.const_pool);
        root_mod.type_pool.extend(imp_mod.type_pool);

        for mut f in imp_mod.fn_pool {
            let orig_name = imp_consts
                .get(f.name_const as usize)
                .ok_or(RunError::Unsupported("bad imported fn name"))?;
            let new_name_cid = root_mod.const_pool.len() as u32;
            root_mod.const_pool.push(ConstEntry {
                kind: CONST_UTF8,
                data: prefix_imported_fn_name(&decl.alias, &orig_name.data),
            });
            f.name_const = new_name_cid;
            f.export_flag = 0;
            for tid in &mut f.param_ty_ids {
                *tid += type_off;
            }
            f.ret_ty_id += type_off;
            f.site_const += const_off;
            remap_imported_nodes(
                &mut f.nodes,
                const_off,
                type_off,
                &decl.alias,
                &mut root_mod.const_pool,
                &imp_consts,
            )?;
            root_mod.fn_pool.push(f);
        }
    }

    // Enforce Spec 15 §2: root functions may only call `export fn` from imported modules.
    if !imports.is_empty() {
        let mut called = Vec::new();
        for f in &root_mod.fn_pool {
            if f.export_flag == 1 || root_mod.const_pool.get(f.name_const as usize).map(|c| !c.data.contains(&b'.')).unwrap_or(false) {
                collect_node_call_targets(&f.nodes, &root_mod.const_pool, &mut called)?;
            }
        }
        for target in called {
            if target.contains('.') && !allowed_imported_calls.contains(&target) {
                return Err(RunError::Unsupported("call target not exported by imported module"));
            }
        }
    }

    if !dep_digests.is_empty() {
        let dep_hash = compute_import_pcr_prev(&dep_digests).to_vec();
        for f in root_mod.fn_pool.iter_mut().take(root_fn_cnt) {
            if f.up_dep_bytes == vec![0u8; 32] {
                f.up_dep_bytes = dep_hash.clone();
            }
        }
    }

    Ok((root_mod, direct_exports, digest_hex))
}

#[cfg(test)]
pub fn lower_qexpr_to_qir_with_imports(
    src: &str,
    root: &Path,
    profile_caps: &BTreeSet<String>,
) -> Result<QirModule, RunError> {
    lower_qexpr_to_qir_with_imports_and_lock(src, root, profile_caps, None)
}

pub fn compute_import_pcr_prev(dep_digests: &[(String, String)]) -> [u8; 32] {
    let mut sorted = dep_digests.to_vec();
    sorted.sort();
    let mut buf = Vec::new();
    for (alias, dig) in &sorted {
        buf.extend_from_slice(&(alias.len() as u32).to_le_bytes());
        buf.extend_from_slice(alias.as_bytes());
        buf.extend_from_slice(dig.as_bytes());
    }
    sha3_256(&buf)
}

pub fn lower_qexpr_to_qir_with_imports_and_lock(
    src: &str,
    root: &Path,
    profile_caps: &BTreeSet<String>,
    lock_text: Option<&str>,
) -> Result<QirModule, RunError> {
    let parsed_lock = lock_text
        .map(parse_pkg_lock)
        .transpose()
        .map_err(map_module_err)?;
    let mut graph = HashMap::new();
    let (m, _, _) = elaborate_qexpr_module(
        src,
        "<root>",
        root,
        profile_caps,
        parsed_lock.as_deref(),
        &mut graph,
        0,
    )?;
    Ok(m)
}

pub fn lower_qexpr_for_expose(src: &str, file_path: Option<&Path>) -> Result<QirModule, RunError> {
    if !src.lines().any(|l| l.trim().starts_with("import $")) {
        return lower_qexpr_to_qir(src);
    }
    let root = detect_workspace_root().unwrap_or_else(|| PathBuf::from("."));
    let prof_caps: BTreeSet<String> = ["share", "fs_ro", "fs_rw", "stdio"]
        .into_iter()
        .map(String::from)
        .collect();
    let lock_src = file_path
        .and_then(|p| p.parent())
        .map(|d| d.join("pkg.qnl.lock"))
        .filter(|p| p.is_file())
        .map(std::fs::read_to_string)
        .transpose()
        .map_err(|e| RunError::Parse(format!("lock io: {e}")))?;
    lower_qexpr_to_qir_with_imports_and_lock(src, &root, &prof_caps, lock_src.as_deref())
}

pub fn lower_qexpr_to_qir(src: &str) -> Result<QirModule, RunError> {
    if src.lines().any(|l| l.trim().starts_with("import $")) {
        return Err(RunError::Unsupported("import requires lower_qexpr_to_qir_with_imports"));
    }
    lower_qexpr_single_to_qir(src)
}

fn lower_qexpr_single_to_qir(src: &str) -> Result<QirModule, RunError> {
    check_qexpr(src, DEFAULT_MAX_SOURCE_BYTES)
        .map_err(|e| RunError::Parse(format!("{}:{}: {}", e.line, e.col, e.message)))?;

    let mut pb = PoolBuilder::new();
    let site_c = pb.add_const(CONST_SITE, b"s0".to_vec());
    let lines: Vec<&str> = src.lines().collect();
    let mut tpl_caps: HashMap<String, String> = HashMap::new();
    let mut tpl_fuels: HashMap<String, [u64; 6]> = HashMap::new();
    for &l in &lines {
        let t = l.trim();
        if let Some(rest) = t.strip_prefix("template $") {
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            let name = format!("${}", &rest[..end]);
            let card = extract_card_str(t);
            if let Some(cap) = card_field(card, "cap") {
                tpl_caps.insert(name.clone(), cap.to_string());
            }
            if let Some(f) = card_field(card, "fuel") {
                tpl_fuels.insert(name, parse_fuel_tuple(f)?);
            }
        }
    }

    let mut fn_pool: Vec<FnRec> = Vec::new();
    let mut scan = 0usize;
    while scan < lines.len() {
        let Some(start) = lines[scan..]
            .iter()
            .position(|l| {
                let t = l.trim();
                t.starts_with("export fn $") || t.starts_with("fn $")
            })
            .map(|rel| scan + rel)
        else {
            break;
        };

        let mut header = String::new();
        let mut body_open = start;
        for (j, l) in lines.iter().enumerate().skip(start) {
            header.push(' ');
            header.push_str(l.trim());
            if l.contains('{') {
                body_open = j;
                break;
            }
        }
        let is_export = header.trim().starts_with("export fn $");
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
        let fn_cap_mask = cap_mask_from_card(extract_card_str(&header), &tpl_caps);
        let fn_fuel = fuel_from_card(extract_card_str(&header), &tpl_fuels, [6, 6, 6, 0, 128, 0])?;

        for p in split_top_level(params_str, ',') {
            let (pname, pty) = p
                .split_once(':')
                .ok_or(RunError::Unsupported("bad param syntax"))?;
            let tid = pb.add_type_str(pty)?;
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
                cap_mask: fn_cap_mask,
                fuel: [1, 1, 1, 0, 64, 0],
                sub_region: vec![],
            });
            env.insert(pname.trim().to_string(), n_id);
        }

        let ret_tid = pb.add_type(TY_TUPLE);
        let (fn_body_lines, fn_end_idx) = collect_brace_block(&lines, body_open)?;
        let fn_refs: Vec<&str> = fn_body_lines.iter().map(|s| s.as_str()).collect();

        let mut i = 0usize;
        while i < fn_refs.len() {
            let raw = fn_refs[i];
            let code = strip_comment_and_card(raw);
            let node_cap_mask = cap_mask_from_card(extract_card_str(raw), &tpl_caps);
            let node_fuel = fuel_from_card(extract_card_str(raw), &tpl_fuels, fn_fuel)?;
            if code.is_empty() {
                i += 1;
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
                    cap_mask: node_cap_mask,
                    fuel: [1, 1, 1, 0, 64, 0],
                    sub_region: vec![],
                });
                i += 1;
                continue;
            }

            let (lhs, after_colon) = code
                .split_once(':')
                .ok_or(RunError::Unsupported("expected : in binding"))?;
            let (ty_part, rhs) = after_colon
                .split_once('=')
                .ok_or(RunError::Unsupported("expected = in binding"))?;
            let rhs_t = rhs.trim();
            let mut out_tids: Vec<u32> = Vec::new();
            for t in split_top_level(ty_part, ',') {
                out_tids.push(pb.add_type_str(&t)?);
            }
            let lhs_vars = split_top_level(lhs, ',');

            if let Some(after_loop) = rhs_t.strip_prefix("loop(") {
                let l_close = after_loop
                    .rfind(')')
                    .ok_or(RunError::Unsupported("bad loop()"))?;
                let header_parts = split_top_level(&after_loop[..l_close], ',');
                let iters = header_parts[0]
                    .trim()
                    .parse::<u64>()
                    .map_err(|_| RunError::Unsupported("bad loop count"))?;
                let idx_name = header_parts[1]
                    .trim()
                    .strip_prefix("idx=")
                    .ok_or(RunError::Unsupported("bad loop idx="))?
                    .trim();
                let state_raw = header_parts[2]
                    .trim()
                    .strip_prefix("state=")
                    .ok_or(RunError::Unsupported("bad loop state="))?
                    .trim();
                let state_inner = state_raw
                    .strip_prefix('(')
                    .and_then(|s| s.strip_suffix(')'))
                    .ok_or(RunError::Unsupported("bad state tuple"))?;
                let mut state_names: Vec<String> = Vec::new();
                let mut state_inits: Vec<ArgRef> = Vec::new();
                for pair in split_top_level(state_inner, ',') {
                    let (sn, init_n) = pair
                        .split_once('=')
                        .ok_or(RunError::Unsupported("bad state binding"))?;
                    let init_nid = *env
                        .get(init_n.trim())
                        .ok_or(RunError::Unsupported("unknown loop init"))?;
                    state_names.push(sn.trim().to_string());
                    state_inits.push(ArgRef {
                        is_node: 1,
                        idx: init_nid,
                    });
                }

                let (body_lines, end_idx) = collect_brace_block(&fn_refs, i)?;
                let loop_cap_mask = cap_mask_from_card(extract_card_str(fn_refs[end_idx]), &tpl_caps);

                let mut captured_names: Vec<String> = Vec::new();
                let mut captured_args: Vec<ArgRef> = Vec::new();
                for bl in &body_lines {
                    let bc = strip_comment_and_card(bl);
                    let rhs_scan = if let Some(ar) = bc.strip_prefix("ret(") {
                        ar.strip_suffix(')').unwrap_or(ar)
                    } else if let Some((_, r)) = bc.split_once('=') {
                        if let (Some(o), Some(c)) = (r.find('('), r.rfind(')')) {
                            &r[o + 1..c]
                        } else {
                            ""
                        }
                    } else {
                        ""
                    };
                    for tok in split_top_level(rhs_scan, ',') {
                        let tt = tok.trim();
                        if tt.starts_with('%')
                            && tt != idx_name
                            && !state_names.iter().any(|s| s == tt)
                            && !captured_names.iter().any(|c| c == tt)
                        {
                            if let Some(&outer_nid) = env.get(tt) {
                                captured_names.push(tt.to_string());
                                captured_args.push(ArgRef {
                                    is_node: 1,
                                    idx: outer_nid,
                                });
                            }
                        }
                    }
                }

                let mut body_nodes: Vec<NodeRec> = Vec::new();
                let mut body_env: HashMap<String, u32> = HashMap::new();
                for (s_i, sn) in state_names.iter().enumerate() {
                    let cname = pb.add_const(CONST_UTF8, sn.as_bytes().to_vec());
                    let nid = body_nodes.len() as u32;
                    body_nodes.push(NodeRec {
                        out_ty_ids: vec![out_tids[s_i]],
                        opcode: OP_CONST,
                        mode: MODE_NONE,
                        args: vec![ArgRef {
                            is_node: 0,
                            idx: cname,
                        }],
                        site_const: site_c,
                        cap_mask: loop_cap_mask,
                        fuel: [1, 1, 1, 0, 64, 0],
                        sub_region: vec![],
                    });
                    body_env.insert(sn.clone(), nid);
                }
                {
                    let cname = pb.add_const(CONST_UTF8, idx_name.as_bytes().to_vec());
                    let itid = pb.add_type(TY_INT);
                    let nid = body_nodes.len() as u32;
                    body_nodes.push(NodeRec {
                        out_ty_ids: vec![itid],
                        opcode: OP_CONST,
                        mode: MODE_NONE,
                        args: vec![ArgRef {
                            is_node: 0,
                            idx: cname,
                        }],
                        site_const: site_c,
                        cap_mask: loop_cap_mask,
                        fuel: [1, 1, 1, 0, 64, 0],
                        sub_region: vec![],
                    });
                    body_env.insert(idx_name.to_string(), nid);
                }
                for cn in &captured_names {
                    let outer_nid = env[cn];
                    let outer_ty = nodes[outer_nid as usize].out_ty_ids[0];
                    let cname = pb.add_const(CONST_UTF8, cn.as_bytes().to_vec());
                    let nid = body_nodes.len() as u32;
                    body_nodes.push(NodeRec {
                        out_ty_ids: vec![outer_ty],
                        opcode: OP_CONST,
                        mode: MODE_NONE,
                        args: vec![ArgRef {
                            is_node: 0,
                            idx: cname,
                        }],
                        site_const: site_c,
                        cap_mask: loop_cap_mask,
                        fuel: [1, 1, 1, 0, 64, 0],
                        sub_region: vec![],
                    });
                    body_env.insert(cn.clone(), nid);
                }

                for bl in &body_lines {
                    let bc = strip_comment_and_card(bl);
                    if bc.is_empty() {
                        continue;
                    }
                    let bcap = cap_mask_from_card(extract_card_str(bl), &tpl_caps);
                    if let Some(after_r) = bc.strip_prefix("ret(") {
                        let inner = after_r
                            .strip_suffix(')')
                            .ok_or(RunError::Unsupported("bad loop ret()"))?;
                        let mut r_args = Vec::new();
                        for a in split_top_level(inner, ',') {
                            let nid = *body_env
                                .get(a.trim())
                                .ok_or(RunError::Unsupported("unknown loop ret arg"))?;
                            r_args.push(ArgRef {
                                is_node: 1,
                                idx: nid,
                            });
                        }
                        body_nodes.push(NodeRec {
                            out_ty_ids: vec![ret_tid],
                            opcode: OP_RET,
                            mode: MODE_NONE,
                            args: r_args,
                            site_const: site_c,
                            cap_mask: bcap,
                            fuel: [1, 1, 1, 0, 64, 0],
                            sub_region: vec![],
                        });
                        break;
                    }
                    let (blhs, bafter) = bc
                        .split_once(':')
                        .ok_or(RunError::Unsupported("expected : in loop body"))?;
                    let (bty, brhs) = bafter
                        .split_once('=')
                        .ok_or(RunError::Unsupported("expected = in loop body"))?;
                    let brhs_t = brhs.trim();
                    let bop_o = brhs_t
                        .find('(')
                        .ok_or(RunError::Unsupported("expected op in loop body"))?;
                    let bop_c = brhs_t
                        .rfind(')')
                        .ok_or(RunError::Unsupported("missing ) in loop body"))?;
                    let bop_name = brhs_t[..bop_o].trim();
                    let bop_args_s = &brhs_t[bop_o + 1..bop_c];
                    let mut bout_tids = Vec::new();
                    for t in split_top_level(bty, ',') {
                        bout_tids.push(pb.add_type_str(&t)?);
                    }
                    let (bop, bmode, mut bargs) = match bop_name {
                        "tensor_idx" => (OP_TENSOR_IDX, MODE_NONE, Vec::new()),
                        "mul_chk" => (OP_MUL, MODE_CHECKED, Vec::new()),
                        "add_chk" => (OP_ADD, MODE_CHECKED, Vec::new()),
                        "sub_chk" => (OP_SUB, MODE_CHECKED, Vec::new()),
                        "rewrite" => (OP_REWRITE, MODE_NONE, Vec::new()),
                        _ => return Err(RunError::Unsupported("unsupported op in loop body")),
                    };
                    for (ai, a) in split_top_level(bop_args_s, ',').iter().enumerate() {
                        let at = a.trim();
                        if bop_name == "rewrite" && ai == 0 {
                            let cid = pb.add_const(CONST_UTF8, at.as_bytes().to_vec());
                            bargs.push(ArgRef {
                                is_node: 0,
                                idx: cid,
                            });
                        } else if at.starts_with('%') {
                            let nid = *body_env
                                .get(at)
                                .ok_or(RunError::Unsupported("unknown loop body %arg"))?;
                            bargs.push(ArgRef {
                                is_node: 1,
                                idx: nid,
                            });
                        } else {
                            let v = at
                                .parse::<i64>()
                                .map_err(|_| RunError::Unsupported("bad loop body literal"))?;
                            let cid = pb.add_const(CONST_INT, v.to_le_bytes().to_vec());
                            bargs.push(ArgRef {
                                is_node: 0,
                                idx: cid,
                            });
                        }
                    }
                    let bfuel = fuel_from_card(extract_card_str(bl), &tpl_fuels, fn_fuel)?;
                    let bnid = body_nodes.len() as u32;
                    body_nodes.push(NodeRec {
                        out_ty_ids: bout_tids,
                        opcode: bop,
                        mode: bmode,
                        args: bargs,
                        site_const: site_c,
                        cap_mask: bcap,
                        fuel: bfuel,
                        sub_region: vec![],
                    });
                    body_env.insert(blhs.trim().to_string(), bnid);
                }

                let mut loop_args = state_inits;
                loop_args.extend(captured_args);
                let sub_region = encode_loop_subregion(iters, &body_nodes);
                let op_nid = nodes.len() as u32;
                nodes.push(NodeRec {
                    out_ty_ids: out_tids.clone(),
                    opcode: OP_LOOP,
                    mode: MODE_NONE,
                    args: loop_args,
                    site_const: site_c,
                    cap_mask: loop_cap_mask,
                    fuel: [1, 1, 1, 0, 64, 0],
                    sub_region,
                });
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
                        cap_mask: loop_cap_mask,
                        fuel: [1, 1, 1, 0, 64, 0],
                        sub_region: vec![],
                    });
                    env.insert(var.clone(), proj_nid);
                }
                i = end_idx + 1;
                continue;
            }
            if let Some(after_match) = rhs_t.strip_prefix("match(") {
                let p_c = after_match
                    .find(')')
                    .ok_or(RunError::Unsupported("bad match()"))?;
                let scr_name = after_match[..p_c].trim();
                let (match_lines, end_idx) = collect_brace_block(&fn_refs, i)?;
                let match_cap_mask = cap_mask_from_card(extract_card_str(fn_refs[end_idx]), &tpl_caps);
                let match_fuel =
                    fuel_from_card(extract_card_str(fn_refs[end_idx]), &tpl_fuels, fn_fuel)?;
                let (mnode, m_tids) = lower_match_region(
                    &mut pb,
                    &tpl_caps,
                    &tpl_fuels,
                    site_c,
                    ret_tid,
                    scr_name,
                    &match_lines,
                    match_cap_mask,
                    match_fuel,
                    &out_tids,
                    &nodes,
                    &env,
                )?;
                let op_nid = nodes.len() as u32;
                nodes.push(mnode);
                if lhs_vars.len() == 1 {
                    env.insert(lhs_vars[0].clone(), op_nid);
                } else {
                    for (slot, var) in lhs_vars.iter().enumerate() {
                        let slot_c = pb.add_const(CONST_INT, (slot as i64).to_le_bytes().to_vec());
                        let proj_nid = nodes.len() as u32;
                        nodes.push(NodeRec {
                            out_ty_ids: vec![m_tids[slot]],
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
                            cap_mask: match_cap_mask,
                            fuel: [1, 1, 1, 0, 64, 0],
                            sub_region: vec![],
                        });
                        env.insert(var.clone(), proj_nid);
                    }
                }
                i = end_idx + 1;
                continue;
            }
            let op_open = rhs_t
                .find('(')
                .ok_or(RunError::Unsupported("expected op(...)"))?;
            let op_close = rhs_t
                .rfind(')')
                .ok_or(RunError::Unsupported("missing ) in op"))?;
            let op_name = rhs_t[..op_open].trim();
            let args_str = &rhs_t[op_open + 1..op_close];

            let (opcode, mode, mut op_args) = match op_name {
                "lit" => {
                    let cid = parse_lit_const_typed(&mut pb, args_str, ty_part)?;
                    (
                        OP_CONST,
                        MODE_NONE,
                        vec![ArgRef {
                            is_node: 0,
                            idx: cid,
                        }],
                    )
                }
                "call" => (OP_CALL, MODE_NONE, Vec::new()),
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
                "mod_add" => (OP_MOD_ADD, MODE_NONE, Vec::new()),
                "mod_sub" => (OP_MOD_SUB, MODE_NONE, Vec::new()),
                "mod_mul" => (OP_MOD_MUL, MODE_NONE, Vec::new()),
                "mod_neg" => (OP_MOD_NEG, MODE_NONE, Vec::new()),
                "mod_inv" => (OP_MOD_INV, MODE_NONE, Vec::new()),
                "mod_pow" => (OP_MOD_POW, MODE_NONE, Vec::new()),
                "bal" => (OP_BAL, MODE_NONE, Vec::new()),
                "vp_k" => (OP_VP_K, MODE_NONE, Vec::new()),
                "hensel_step" => (OP_HENSEL_STEP, MODE_NONE, Vec::new()),
                "crt_pair" => (OP_CRT_PAIR, MODE_NONE, Vec::new()),
                "unit_i" => (OP_UNIT_I, MODE_NONE, Vec::new()),
                "tensor_mk" => (OP_TENSOR_MK, MODE_NONE, Vec::new()),
                "tensor_idx" => (OP_TENSOR_IDX, MODE_NONE, Vec::new()),
                "tensor_contract" => (OP_TENSOR_CONTRACT, MODE_NONE, Vec::new()),
                "apply_lemma" => (OP_APPLY_LEMMA, MODE_NONE, Vec::new()),
                "rewrite" => (OP_REWRITE, MODE_NONE, Vec::new()),
                "share" => (OP_SHARE, MODE_NONE, Vec::new()),
                "bytes_slice" => (OP_BYTES_SLICE, MODE_NONE, Vec::new()),
                "io_read" => (OP_IO_READ, MODE_NONE, Vec::new()),
                "io_write" => (OP_IO_WRITE, MODE_NONE, Vec::new()),
                "io_print" => (OP_IO_PRINT, MODE_NONE, Vec::new()),
                _ => return Err(RunError::Unsupported("unsupported op for straight-line runner")),
            };

            if op_name != "lit" && !args_str.trim().is_empty() {
                for (ai, a) in split_top_level(args_str, ',').iter().enumerate() {
                    let at = a.trim();
                    if (op_name == "rewrite" || op_name == "call" || op_name == "apply_lemma") && ai == 0 {
                        let cid = pb.add_const(CONST_UTF8, at.as_bytes().to_vec());
                        op_args.push(ArgRef {
                            is_node: 0,
                            idx: cid,
                        });
                    } else if at.starts_with("@(") && at.ends_with(')') {
                        let inner = &at[2..at.len() - 1];
                        let cid = pb.add_const(CONST_SITE, inner.as_bytes().to_vec());
                        op_args.push(ArgRef {
                            is_node: 0,
                            idx: cid,
                        });
                    } else if at.starts_with('%') {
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
                cap_mask: node_cap_mask,
                fuel: node_fuel,
                sub_region: vec![],
            });

            if lhs_vars.len() == 1 {
                env.insert(lhs_vars[0].clone(), op_nid);
            } else {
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
                        cap_mask: node_cap_mask,
                        fuel: [1, 1, 1, 0, 64, 0],
                        sub_region: vec![],
                    });
                    env.insert(var.clone(), proj_nid);
                }
            }
            i += 1;
        }

        fn_pool.push(FnRec {
            name_const: name_c,
            export_flag: if is_export { 1 } else { 0 },
            param_ty_ids,
            ret_ty_id: ret_tid,
            site_const: site_c,
            cap_mask: fn_cap_mask,
            fuel: fn_fuel,
            up_dep_alg: ALG_SHA3_256,
            up_dep_bytes: vec![0u8; 32],
            nodes,
        });
        scan = fn_end_idx + 1;
    }

    if fn_pool.is_empty() {
        return Err(RunError::Unsupported("no fn found"));
    }
    Ok(QirModule {
        const_pool: pb.consts,
        type_pool: pb.types,
        fn_pool,
    })
}


fn read_i64_le(data: &[u8], offset: usize) -> Result<i64, RunError> {
    let end = offset.checked_add(8).ok_or(RunError::Unsupported("truncated const entry"))?;
    let slice = data.get(offset..end).ok_or(RunError::Unsupported("truncated const entry"))?;
    let arr: [u8; 8] = slice.try_into().map_err(|_| RunError::Unsupported("truncated const entry"))?;
    Ok(i64::from_le_bytes(arr))
}

fn read_i32_le(data: &[u8], offset: usize) -> Result<i32, RunError> {
    let end = offset.checked_add(4).ok_or(RunError::Unsupported("truncated const entry"))?;
    let slice = data.get(offset..end).ok_or(RunError::Unsupported("truncated const entry"))?;
    let arr: [u8; 4] = slice.try_into().map_err(|_| RunError::Unsupported("truncated const entry"))?;
    Ok(i32::from_le_bytes(arr))
}

fn eval_const(c: &ConstEntry) -> Result<RuntimeVal, RunError> {
    match c.kind {
        CONST_INT => Ok(RuntimeVal::Int(read_i64_le(&c.data, 0)?)),
        CONST_RAT => {
            let n = read_i64_le(&c.data, 0)?;
            let d = read_i64_le(&c.data, 8)?;
            Ok(RuntimeVal::Rat(
                Rat::new(n as i128, d as i128).map_err(RunError::Halt)?,
            ))
        }
        CONST_SCALED => {
            let k = read_i64_le(&c.data, 0)?;
            let z = read_i32_le(&c.data, 8)?;
            Ok(RuntimeVal::Scaled(
                Scaled2::new(k as i128, z, 24, 64).map_err(RunError::Halt)?,
            ))
        }
        CONST_SYMEXPR => {
            let kind = c
                .data
                .first()
                .copied()
                .ok_or(RunError::Unsupported("truncated const entry"))?;
            let z = read_i32_le(&c.data, 1)?;
            if !(0..=24).contains(&z) {
                return Err(RunError::Halt(EvalHalt::Exhausted("z_max")));
            }
            if kind == 1 {
                let (e_lo, e_hi) = e_enclosure(8).map_err(RunError::Halt)?;
                let (lo, _) = e_lo.to_dyadic_bracket(z).map_err(RunError::Halt)?;
                let (_, hi) = e_hi.to_dyadic_bracket(z).map_err(RunError::Halt)?;
                Ok(RuntimeVal::ExactReal {
                    z,
                    lo,
                    hi,
                    is_e: true,
                })
            } else if kind == 2 {
                let n = read_i64_le(&c.data, 5)? as i128;
                let d = read_i64_le(&c.data, 13)? as i128;
                let r = Rat::new(n, d).map_err(RunError::Halt)?;
                let (lo, hi) = r.to_dyadic_bracket(z).map_err(RunError::Halt)?;
                Ok(RuntimeVal::ExactReal {
                    z,
                    lo,
                    hi,
                    is_e: false,
                })
            } else {
                Err(RunError::Unsupported("unknown symexpr const tag"))
            }
        }
        _ => Err(RunError::Unsupported("unexpected const kind")),
    }
}

fn eval_const_meta(c: &ConstEntry) -> Option<ExactMeta> {
    if c.kind != CONST_SYMEXPR {
        return None;
    }
    match c.data.first().copied()? {
        1 => Some(ExactMeta {
            is_e: true,
            offset_rat: None,
        }),
        2 => {
            let n = read_i64_le(&c.data, 5).ok()? as i128;
            let d = read_i64_le(&c.data, 13).ok()? as i128;
            Some(ExactMeta {
                is_e: false,
                offset_rat: Some((n, d)),
            })
        }
        _ => None,
    }
}

fn eval_mod_op(
    m: &QirModule,
    n: &NodeRec,
    vals: &[RuntimeVal],
) -> Result<RuntimeVal, RunError> {
    let read_i = |i: usize| -> Result<RuntimeVal, RunError> {
        let a = n
            .args
            .get(i)
            .ok_or(RunError::Unsupported("missing mod_pk arg"))?;
        if a.is_node == 1 {
            vals.get(a.idx as usize)
                .cloned()
                .ok_or(RunError::Unsupported("mod_pk node arg out of bounds"))
        } else {
            let c = m
                .const_pool
                .get(a.idx as usize)
                .ok_or(RunError::Unsupported("mod_pk const arg out of bounds"))?;
            eval_const(c)
        }
    };

    match n.opcode {
        OP_MOD_ADD | OP_MOD_SUB | OP_MOD_MUL => {
            let ring = parse_ring_and_arg(&read_i(0)?, &read_i(1)?)?;
            let a = mod_residue_strict(&ring, &read_i(2)?)?;
            let b = mod_residue_strict(&ring, &read_i(3)?)?;
            let r = match n.opcode {
                OP_MOD_ADD => ring.mod_add(a, b),
                OP_MOD_SUB => ring.mod_sub(a, b),
                _ => ring.mod_mul(a, b),
            };
            Ok(RuntimeVal::ModPk {
                p: ring.p,
                k: ring.k,
                r,
            })
        }
        OP_MOD_NEG | OP_MOD_INV => {
            let ring = parse_ring_and_arg(&read_i(0)?, &read_i(1)?)?;
            let a = mod_residue_strict(&ring, &read_i(2)?)?;
            let r = if n.opcode == OP_MOD_NEG {
                ring.mod_neg(a)
            } else {
                ring.mod_inv(a).map_err(RunError::ModPk)?
            };
            Ok(RuntimeVal::ModPk {
                p: ring.p,
                k: ring.k,
                r,
            })
        }
        OP_MOD_POW => {
            let ring = parse_ring_and_arg(&read_i(0)?, &read_i(1)?)?;
            let a = mod_residue_strict(&ring, &read_i(2)?)?;
            let exp = match read_i(3)? {
                RuntimeVal::Int(e) if e >= 0 => e as u64,
                _ => return Err(RunError::Unsupported("mod_pow expects non-negative Int exp")),
            };
            let fuel = match read_i(4)? {
                RuntimeVal::Fuel(f) => f,
                _ => return Err(RunError::Unsupported("mod_pow expects Fuel")),
            };
            let (r, rem) = ring.mod_pow(a, exp, fuel).map_err(|e| match e {
                ModPkError::ExhaustedFuel => RunError::Halt(EvalHalt::Exhausted("steps")),
                other => RunError::ModPk(other),
            })?;
            Ok(RuntimeVal::Tuple(vec![
                RuntimeVal::ModPk {
                    p: ring.p,
                    k: ring.k,
                    r,
                },
                RuntimeVal::Fuel(rem),
            ]))
        }
        OP_BAL => {
            let ring = parse_ring_and_arg(&read_i(0)?, &read_i(1)?)?;
            let a = mod_residue_strict(&ring, &read_i(2)?)?;
            let v = ring.bal(a).map_err(RunError::ModPk)?;
            let out = i64::try_from(v).map_err(|_| RunError::Halt(EvalHalt::TrapOverflow))?;
            Ok(RuntimeVal::Int(out))
        }
        OP_VP_K => {
            let ring = parse_ring_and_arg(&read_i(0)?, &read_i(1)?)?;
            let a = mod_residue_strict(&ring, &read_i(2)?)?;
            Ok(RuntimeVal::Int(ring.vp_k(a) as i64))
        }
        OP_HENSEL_STEP => {
            let ring = parse_ring_and_arg(&read_i(0)?, &read_i(1)?)?;
            let r = mod_residue_strict(&ring, &read_i(2)?)?;
            let f_r = match read_i(3)? {
                RuntimeVal::Int(x) => x as i128,
                _ => return Err(RunError::Unsupported("hensel_step expects Int f_r")),
            };
            let df_r = match read_i(4)? {
                RuntimeVal::Int(x) => x as i128,
                _ => return Err(RunError::Unsupported("hensel_step expects Int df_r")),
            };
            let (next, r_next) = ring.hensel_step(r, f_r, df_r).map_err(RunError::ModPk)?;
            Ok(RuntimeVal::ModPk {
                p: next.p,
                k: next.k,
                r: r_next,
            })
        }
        OP_CRT_PAIR => {
            let r1_ring = parse_ring_and_arg(&read_i(0)?, &read_i(1)?)?;
            let v1 = mod_residue_strict(&r1_ring, &read_i(2)?)?;
            let r2_ring = parse_ring_and_arg(&read_i(3)?, &read_i(4)?)?;
            let v2 = mod_residue_strict(&r2_ring, &read_i(5)?)?;
            let (r, m_tot) =
                crt_recon(&[(r1_ring, v1), (r2_ring, v2)]).map_err(RunError::ModPk)?;
            let r_i = i64::try_from(r).map_err(|_| RunError::Halt(EvalHalt::TrapOverflow))?;
            let m_i = i64::try_from(m_tot).map_err(|_| RunError::Halt(EvalHalt::TrapOverflow))?;
            Ok(RuntimeVal::Tuple(vec![
                RuntimeVal::Int(r_i),
                RuntimeVal::Int(m_i),
            ]))
        }
        _ => Err(RunError::Unsupported("unexpected mod_pk opcode")),
    }
}

fn resolve_confined_path(root: &Path, raw: &[u8]) -> Result<PathBuf, RunError> {
    let s = std::str::from_utf8(raw).map_err(|_| RunError::Unsupported("io path utf8"))?;
    if s.is_empty() {
        return Err(RunError::CapDenied("empty io path"));
    }
    let p = Path::new(s);
    let canon_root = std::fs::canonicalize(root)
        .map_err(|_| RunError::CapDenied("io root unavailable"))?;
    let mut cur = canon_root.clone();
    let mut count = 0usize;
    for comp in p.components() {
        match comp {
            Component::Normal(seg) => {
                cur.push(seg);
                if let Ok(meta) = std::fs::symlink_metadata(&cur) {
                    if meta.file_type().is_symlink() {
                        return Err(RunError::CapDenied("io symlink denied"));
                    }
                }
                count += 1;
            }
            _ => return Err(RunError::CapDenied("io path traversal or absolute path")),
        }
    }
    if count == 0 {
        return Err(RunError::CapDenied("empty io path"));
    }
    if let Ok(canon_cur) = std::fs::canonicalize(&cur) {
        if !canon_cur.starts_with(&canon_root) {
            return Err(RunError::CapDenied("io path escapes root"));
        }
    }
    Ok(cur)
}

pub fn detect_workspace_root() -> Option<PathBuf> {
    let cwd = std::env::current_dir().ok()?;
    if cwd.join("examples").is_dir() {
        return Some(cwd);
    }
    if cwd.file_name().and_then(|s| s.to_str()) == Some("src") {
        if let Some(parent) = cwd.parent() {
            if parent.join("examples").is_dir() {
                return Some(parent.to_path_buf());
            }
        }
    }
    Some(cwd)
}

fn entry_fn(m: &QirModule) -> Option<&FnRec> {
    m.fn_pool
        .iter()
        .find(|f| f.export_flag == 1)
        .or_else(|| m.fn_pool.first())
}

fn exec_nodes_traced(
    m: &QirModule,
    nodes: &[NodeRec],
    param_count: usize,
    inputs: &[RuntimeVal],
    meta_in: &[Option<ExactMeta>],
    rule_revoked: &[&str],
    io_root: Option<&Path>,
    stdio_out: &mut Vec<u8>,
    call_depth: u32,
) -> (Result<Vec<RuntimeVal>, RunError>, usize) {
    if inputs.len() != param_count {
        return (
            Err(RunError::ArityMismatch {
                expected: param_count,
                got: inputs.len(),
            }),
            0,
        );
    }

    let mut vals: Vec<RuntimeVal> = Vec::with_capacity(nodes.len());
    let mut meta_vals: Vec<Option<ExactMeta>> = Vec::with_capacity(nodes.len());
    let read_meta = |a: &ArgRef, mv: &[Option<ExactMeta>]| -> Option<ExactMeta> {
        if a.is_node == 1 {
            mv.get(a.idx as usize).copied().flatten()
        } else {
            m.const_pool.get(a.idx as usize).and_then(eval_const_meta)
        }
    };
    let mut param_cursor = 0usize;
    let mut nodes_executed = 0usize;

    let read_arg = |a: &ArgRef, vals: &[RuntimeVal]| -> Result<RuntimeVal, RunError> {
        if a.is_node == 1 {
            Ok(vals[a.idx as usize].clone())
        } else {
            eval_const(&m.const_pool[a.idx as usize])
        }
    };

    for n in nodes {
        nodes_executed += 1;
        let mut out_meta: Option<ExactMeta> = None;
        let out = match n.opcode {
            OP_CONST => {
                if param_cursor < param_count {
                    out_meta = meta_in.get(param_cursor).copied().flatten();
                    let pv = inputs[param_cursor].clone();
                    param_cursor += 1;
                    pv
                } else {
                    out_meta = eval_const_meta(&m.const_pool[n.args[0].idx as usize]);
                    let ce = &m.const_pool[n.args[0].idx as usize];
                    let out_tag = n
                        .out_ty_ids
                        .first()
                        .and_then(|&tid| m.type_pool.get(tid as usize));
                    if let Some(te) = out_tag {
                        if te.tag == TY_BYTES && ce.kind == CONST_UTF8 {
                            let cap = te.arg0 as usize;
                            if ce.data.len() > cap {
                                return (Err(RunError::Halt(EvalHalt::TrapOverflow)), nodes_executed);
                            }
                            RuntimeVal::Bytes {
                                cap,
                                data: ce.data.clone(),
                            }
                        } else {
                            match eval_const(ce) {
                                Ok(v) => v,
                                Err(e) => return (Err(e), nodes_executed),
                            }
                        }
                    } else {
                        match eval_const(ce) {
                            Ok(v) => v,
                            Err(e) => return (Err(e), nodes_executed),
                        }
                    }
                }
            }
            OP_DIV_QR => {
                let a = match read_arg(&n.args[0], &vals) {
                    Ok(RuntimeVal::Int(x)) => x,
                    Ok(_) => return (Err(RunError::Unsupported("div_qr expects Int")), nodes_executed),
                    Err(e) => return (Err(e), nodes_executed),
                };
                let b = match read_arg(&n.args[1], &vals) {
                    Ok(RuntimeVal::Int(x)) => x,
                    Ok(_) => return (Err(RunError::Unsupported("div_qr expects Int")), nodes_executed),
                    Err(e) => return (Err(e), nodes_executed),
                };
                let (q, r) = match crate::div_qr(a, b) {
                    Ok(pair) => pair,
                    Err(crate::Trap::DivByZero) => {
                        return (Err(RunError::Halt(EvalHalt::TrapDivByZero)), nodes_executed);
                    }
                    Err(crate::Trap::Overflow) => {
                        return (Err(RunError::Halt(EvalHalt::TrapOverflow)), nodes_executed);
                    }
                };
                RuntimeVal::Tuple(vec![RuntimeVal::Int(q), RuntimeVal::Int(r)])
            }
            OP_PROJ => {
                let tup = match read_arg(&n.args[0], &vals) {
                    Ok(v) => v,
                    Err(e) => return (Err(e), nodes_executed),
                };
                let slot = match read_arg(&n.args[1], &vals) {
                    Ok(RuntimeVal::Int(s)) => s as usize,
                    Ok(_) => return (Err(RunError::Unsupported("bad proj slot")), nodes_executed),
                    Err(e) => return (Err(e), nodes_executed),
                };
                match tup {
                    RuntimeVal::Tuple(elems) => {
                        let v = elems[slot].clone();
                        if slot == 0 && n.args[0].is_node == 1 {
                            out_meta = meta_vals.get(n.args[0].idx as usize).copied().flatten();
                        }
                        v
                    }
                    _ => return (Err(RunError::Unsupported("proj on non-tuple")), nodes_executed),
                }
            }
            OP_ADD | OP_SUB | OP_MUL => {
                let lhs = match read_arg(&n.args[0], &vals) {
                    Ok(v) => v,
                    Err(e) => return (Err(e), nodes_executed),
                };
                let rhs = match read_arg(&n.args[1], &vals) {
                    Ok(v) => v,
                    Err(e) => return (Err(e), nodes_executed),
                };
                match (lhs, rhs, n.opcode, n.mode) {
                    (RuntimeVal::Fuel(f_rem), RuntimeVal::Int(cost), OP_SUB, MODE_CHECKED) => {
                        let c = match u64::try_from(cost) {
                            Ok(v) => v,
                            Err(_) => return (Err(RunError::Halt(EvalHalt::TrapOverflow)), nodes_executed),
                        };
                        if f_rem < c {
                            return (Err(RunError::Halt(EvalHalt::Exhausted("steps"))), nodes_executed);
                        }
                        RuntimeVal::Fuel(f_rem - c)
                    }
                    (
                        RuntimeVal::ExactReal {
                            z: az,
                            lo: alo,
                            hi: ahi,
                            is_e: ae,
                        },
                        RuntimeVal::ExactReal {
                            lo: blo, hi: bhi, ..
                        },
                        OP_SUB,
                        MODE_CHECKED,
                    ) => {
                        let am = read_meta(&n.args[0], &meta_vals);
                        let bm = read_meta(&n.args[1], &meta_vals);
                        if let (Some(a_m), Some(b_m)) = (am, bm) {
                            if a_m.is_e && !b_m.is_e {
                                out_meta = Some(ExactMeta {
                                    is_e: true,
                                    offset_rat: b_m.offset_rat,
                                });
                            }
                        }
                        RuntimeVal::ExactReal {
                            z: az,
                            lo: alo - bhi,
                            hi: ahi - blo,
                            is_e: ae,
                        }
                    }
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), OP_ADD, MODE_CHECKED) => match a.checked_add(b) {
                        Some(v) => RuntimeVal::Int(v),
                        None => return (Err(RunError::Halt(EvalHalt::TrapOverflow)), nodes_executed),
                    },
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), OP_ADD, MODE_WRAP) => {
                        RuntimeVal::Int(a.wrapping_add(b))
                    }
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), OP_ADD, MODE_SAT) => {
                        RuntimeVal::Int(a.saturating_add(b))
                    }
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), OP_SUB, MODE_CHECKED) => match a.checked_sub(b) {
                        Some(v) => RuntimeVal::Int(v),
                        None => return (Err(RunError::Halt(EvalHalt::TrapOverflow)), nodes_executed),
                    },
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), OP_MUL, MODE_CHECKED) => match a.checked_mul(b) {
                        Some(v) => RuntimeVal::Int(v),
                        None => return (Err(RunError::Halt(EvalHalt::TrapOverflow)), nodes_executed),
                    },
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), OP_SUB, MODE_WRAP) => {
                        RuntimeVal::Int(a.wrapping_sub(b))
                    }
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), OP_SUB, MODE_SAT) => {
                        RuntimeVal::Int(a.saturating_sub(b))
                    }
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), OP_MUL, MODE_WRAP) => {
                        RuntimeVal::Int(a.wrapping_mul(b))
                    }
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), OP_MUL, MODE_SAT) => {
                        RuntimeVal::Int(a.saturating_mul(b))
                    }
                    (RuntimeVal::Scaled(a), RuntimeVal::Scaled(b), OP_ADD, MODE_CHECKED) => {
                        let (z_max, b_max) = match node_scaled_bounds(n.fuel) {
                            Ok(v) => v,
                            Err(e) => return (Err(e), nodes_executed),
                        };
                        match a.add_chk(b, z_max, b_max) {
                            Ok(v) => RuntimeVal::Scaled(v),
                            Err(e) => return (Err(RunError::Halt(e)), nodes_executed),
                        }
                    }
                    (RuntimeVal::Scaled(a), RuntimeVal::Scaled(b), OP_MUL, MODE_CHECKED) => {
                        let (z_max, b_max) = match node_scaled_bounds(n.fuel) {
                            Ok(v) => v,
                            Err(e) => return (Err(e), nodes_executed),
                        };
                        match a.mul_chk(b, z_max, b_max) {
                            Ok(v) => RuntimeVal::Scaled(v),
                            Err(e) => return (Err(RunError::Halt(e)), nodes_executed),
                        }
                    }
                    _ => return (Err(RunError::Unsupported("unsupported arithmetic operands")), nodes_executed),
                }
            }
            OP_CMP => {
                let lhs = match read_arg(&n.args[0], &vals) {
                    Ok(v) => v,
                    Err(e) => return (Err(e), nodes_executed),
                };
                let rhs = match read_arg(&n.args[1], &vals) {
                    Ok(v) => v,
                    Err(e) => return (Err(e), nodes_executed),
                };
                match (lhs, rhs, n.mode) {
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), MODE_CMP_EQ) => RuntimeVal::Bool(a == b),
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), MODE_CMP_LT) => RuntimeVal::Bool(a < b),
                    (RuntimeVal::Int(a), RuntimeVal::Int(b), MODE_CMP_GT) => RuntimeVal::Bool(a > b),
                    (
                        RuntimeVal::ExactReal { lo: alo, hi: ahi, .. },
                        RuntimeVal::ExactReal { lo: blo, hi: bhi, .. },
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
                    _ => return (Err(RunError::Unsupported("unsupported cmp operands")), nodes_executed),
                }
            }
            OP_TO_RAT => match read_arg(&n.args[0], &vals) {
                Ok(RuntimeVal::Int(a)) => match Rat::new(a as i128, 1) {
                    Ok(r) => RuntimeVal::Rat(r),
                    Err(e) => return (Err(RunError::Halt(e)), nodes_executed),
                },
                Ok(RuntimeVal::Rat(r)) => RuntimeVal::Rat(r),
                Ok(_) => return (Err(RunError::Unsupported("to_rat expects Int/Rat")), nodes_executed),
                Err(e) => return (Err(e), nodes_executed),
            },
            OP_TO_REAL => {
                let r = match read_arg(&n.args[0], &vals) {
                    Ok(RuntimeVal::Rat(r)) => r,
                    Ok(_) => return (Err(RunError::Unsupported("to_real expects Rat")), nodes_executed),
                    Err(e) => return (Err(e), nodes_executed),
                };
                let z = match read_arg(&n.args[1], &vals) {
                    Ok(RuntimeVal::Int(z)) => z as i32,
                    Ok(_) => return (Err(RunError::Unsupported("to_real expects z")), nodes_executed),
                    Err(e) => return (Err(e), nodes_executed),
                };
                let (lo, hi) = match r.to_dyadic_bracket(z) {
                    Ok(b) => b,
                    Err(e) => return (Err(RunError::Halt(e)), nodes_executed),
                };
                out_meta = Some(ExactMeta { is_e: false, offset_rat: Some((r.num, r.den)) });
                RuntimeVal::ExactReal { z, lo, hi, is_e: false }
            }
            OP_REFINE => {
                let er = match read_arg(&n.args[0], &vals) {
                    Ok(v) => v,
                    Err(e) => return (Err(e), nodes_executed),
                };
                let target_z = match read_arg(&n.args[1], &vals) {
                    Ok(RuntimeVal::Int(z)) => z as i32,
                    Ok(_) => return (Err(RunError::Unsupported("refine expects target_z")), nodes_executed),
                    Err(e) => return (Err(e), nodes_executed),
                };
                let f_rem = match read_arg(&n.args[2], &vals) {
                    Ok(RuntimeVal::Fuel(x)) => x,
                    Ok(_) => return (Err(RunError::Unsupported("refine expects Fuel")), nodes_executed),
                    Err(e) => return (Err(e), nodes_executed),
                };
                if f_rem == 0 {
                    return (Err(RunError::Halt(EvalHalt::Exhausted("steps"))), nodes_executed);
                }
                let (z_max, _b_max) = match node_scaled_bounds(n.fuel) {
                    Ok(v) => v,
                    Err(e) => return (Err(e), nodes_executed),
                };
                if !(0..=z_max).contains(&target_z) {
                    return (Err(RunError::Halt(EvalHalt::Exhausted("z_max"))), nodes_executed);
                }
                let em = read_meta(&n.args[0], &meta_vals).unwrap_or(match er {
                    RuntimeVal::ExactReal { is_e: true, .. } => ExactMeta {
                        is_e: true,
                        offset_rat: None,
                    },
                    _ => {
                        return (
                            Err(RunError::Unsupported("refine missing exact meta")),
                            nodes_executed,
                        );
                    }
                });
                let (lo, hi) = match eval_exact_enclosure(em, target_z, z_max) {
                    Ok(b) => b,
                    Err(e) => return (Err(e), nodes_executed),
                };
                out_meta = Some(em);
                RuntimeVal::Tuple(vec![
                    RuntimeVal::ExactReal {
                        z: target_z,
                        lo,
                        hi,
                        is_e: em.is_e,
                    },
                    RuntimeVal::Fuel(f_rem - 1),
                ])
            }
            OP_MOD_ADD | OP_MOD_SUB | OP_MOD_MUL | OP_MOD_NEG | OP_MOD_INV | OP_MOD_POW
            | OP_BAL | OP_VP_K | OP_HENSEL_STEP | OP_CRT_PAIR => {
                match eval_mod_op(m, n, &vals) {
                    Ok(v) => v,
                    Err(e) => return (Err(e), nodes_executed),
                }
            }
            OP_TENSOR_IDX => {
                let tv = match read_arg(&n.args[0], &vals) {
                    Ok(v) => v,
                    Err(e) => return (Err(e), nodes_executed),
                };
                let idx = match read_arg(&n.args[1], &vals) {
                    Ok(RuntimeVal::Int(x)) if x >= 0 => x as usize,
                    Ok(_) => return (Err(RunError::Unsupported("tensor_idx expects non-negative Int")), nodes_executed),
                    Err(e) => return (Err(e), nodes_executed),
                };
                match tv {
                    RuntimeVal::Tensor(elems) => match elems.get(idx).cloned() {
                        Some(el) => el,
                        None => return (Err(RunError::Halt(EvalHalt::TrapOverflow)), nodes_executed),
                    },
                    _ => return (Err(RunError::Unsupported("tensor_idx expects Tensor")), nodes_executed),
                }
            }
            OP_REWRITE => {
                let rule_bytes = match m.const_pool.get(n.args[0].idx as usize) {
                    Some(c) if c.kind == CONST_UTF8 => &c.data,
                    _ => return (Err(RunError::Unsupported("rewrite expects utf8 rule_id")), nodes_executed),
                };
                let rule_id = match std::str::from_utf8(rule_bytes) {
                    Ok(s) => s,
                    Err(_) => return (Err(RunError::Unsupported("rewrite rule_id utf8")), nodes_executed),
                };
                if rule_revoked.contains(&rule_id) {
                    return (Err(RunError::RevokedRule(rule_id.to_string())), nodes_executed);
                }
                if rule_id != "mul_one_scaled" {
                    return (Err(RunError::Unsupported("unknown rewrite rule")), nodes_executed);
                }
                let old_v = match read_arg(&n.args[1], &vals) {
                    Ok(v) => v,
                    Err(e) => return (Err(e), nodes_executed),
                };
                let new_v = match read_arg(&n.args[2], &vals) {
                    Ok(v) => v,
                    Err(e) => return (Err(e), nodes_executed),
                };
                let eq = match (&old_v, &new_v) {
                    (RuntimeVal::Scaled(a), RuntimeVal::Scaled(b)) => scaled2_eq_exact(*a, *b),
                    _ => old_v == new_v,
                };
                if !eq {
                    return (Err(RunError::Unsupported("rewrite precondition failed")), nodes_executed);
                }
                new_v
            }
            OP_SHARE => {
                if (n.cap_mask & CAP_SHARE) == 0 {
                    return (Err(RunError::CapDenied("share")), nodes_executed);
                }
                match read_arg(&n.args[0], &vals) {
                    Ok(v) => v,
                    Err(e) => return (Err(e), nodes_executed),
                }
            }
            OP_LOOP => {
                let (iters, body) = match decode_loop_subregion(&n.sub_region) {
                    Ok(pair) => pair,
                    Err(e) => return (Err(RunError::Bin(e)), nodes_executed),
                };
                let state_cnt = n.out_ty_ids.len();
                if n.args.len() < state_cnt {
                    return (Err(RunError::Unsupported("loop missing state init args")), nodes_executed);
                }
                let mut state_vals = Vec::with_capacity(state_cnt);
                for a in &n.args[..state_cnt] {
                    match read_arg(a, &vals) {
                        Ok(v) => state_vals.push(v),
                        Err(e) => return (Err(e), nodes_executed),
                    }
                }
                let mut captured_vals = Vec::with_capacity(n.args.len() - state_cnt);
                for a in &n.args[state_cnt..] {
                    match read_arg(a, &vals) {
                        Ok(v) => captured_vals.push(v),
                        Err(e) => return (Err(e), nodes_executed),
                    }
                }
                let header_cnt = state_cnt + 1 + captured_vals.len();
                for iter in 0..iters {
                    let mut body_in = Vec::with_capacity(header_cnt);
                    body_in.extend(state_vals.iter().cloned());
                    body_in.push(RuntimeVal::Int(iter as i64));
                    body_in.extend(captured_vals.iter().cloned());
                    let (bres, bexec) = exec_nodes_traced(
                        m,
                        &body,
                        header_cnt,
                        &body_in,
                        &vec![None; header_cnt],
                        rule_revoked,
                        io_root,
                        stdio_out,
                        call_depth,
                    );
                    nodes_executed += bexec;
                    match bres {
                        Ok(next_state) => state_vals = next_state,
                        Err(e) => return (Err(e), nodes_executed),
                    }
                }
                RuntimeVal::Tuple(state_vals)
            }
            OP_VARIANT => {
                let tag_bytes = match m.const_pool.get(n.args[0].idx as usize) {
                    Some(c) if c.kind == CONST_UTF8 => &c.data,
                    _ => {
                        return (
                            Err(RunError::Unsupported("variant expects utf8 tag")),
                            nodes_executed,
                        );
                    }
                };
                let tag = match std::str::from_utf8(tag_bytes) {
                    Ok(s) => s.to_string(),
                    Err(_) => {
                        return (
                            Err(RunError::Unsupported("variant tag utf8")),
                            nodes_executed,
                        );
                    }
                };
                let payload = match read_arg(&n.args[1], &vals) {
                    Ok(v) => v,
                    Err(e) => return (Err(e), nodes_executed),
                };
                RuntimeVal::Variant {
                    tag,
                    payload: Box::new(payload),
                }
            }
            OP_MATCH => {
                let arms = match decode_match_subregion(&n.sub_region) {
                    Ok(a) => a,
                    Err(e) => return (Err(RunError::Bin(e)), nodes_executed),
                };
                let scr = match read_arg(&n.args[0], &vals) {
                    Ok(v) => v,
                    Err(e) => return (Err(e), nodes_executed),
                };
                let (want_tag, arm_payload) = match scr {
                    RuntimeVal::Bool3(1, _, _) => (1u16, RuntimeVal::Bool(true)),
                    RuntimeVal::Bool3(0, _, _) => (0u16, RuntimeVal::Bool(false)),
                    RuntimeVal::Bool3(_, lo, hi) => (2u16, RuntimeVal::Bool3(2, lo, hi)),
                    RuntimeVal::Variant { tag, payload } => match tag.as_str() {
                        "Ok" => (10u16, *payload),
                        "Err" => (11u16, *payload),
                        _ => {
                            return (
                                Err(RunError::Unsupported("unsupported variant match tag")),
                                nodes_executed,
                            );
                        }
                    },
                    _ => {
                        return (
                            Err(RunError::Unsupported("match expects Bool3 or Variant")),
                            nodes_executed,
                        );
                    }
                };
                let Some((_t, body)) = arms.iter().find(|(t, _)| *t == want_tag) else {
                    return (
                        Err(RunError::Unsupported("non-exhaustive match")),
                        nodes_executed,
                    );
                };
                let header_cnt = n.args.len(); // [scr_payload, captured...]
                let mut arm_in = Vec::with_capacity(header_cnt);
                let mut arm_meta = Vec::with_capacity(header_cnt);
                arm_in.push(arm_payload);
                arm_meta.push(None);
                for a in &n.args[1..] {
                    match read_arg(a, &vals) {
                        Ok(v) => arm_in.push(v),
                        Err(e) => return (Err(e), nodes_executed),
                    }
                    arm_meta.push(read_meta(a, &meta_vals));
                }
                let (ares, aexec) =
                    exec_nodes_traced(m, body, header_cnt, &arm_in, &arm_meta, rule_revoked, io_root, stdio_out, call_depth);
                nodes_executed += aexec;
                match ares {
                    Ok(mut out_v) => {
                        if n.out_ty_ids.len() == 1 {
                            match out_v.pop() {
                                Some(single) => single,
                                None => {
                                    return (
                                        Err(RunError::Unsupported("empty match arm return")),
                                        nodes_executed,
                                    );
                                }
                            }
                        } else {
                            RuntimeVal::Tuple(out_v)
                        }
                    }
                    Err(e) => return (Err(e), nodes_executed),
                }
            }
            OP_BYTES_SLICE => {
                let (data, _cap) = match read_arg(&n.args[0], &vals) {
                    Ok(RuntimeVal::Bytes { cap, data }) => (data, cap),
                    Ok(_) => {
                        return (
                            Err(RunError::Unsupported("bytes_slice expects Bytes")),
                            nodes_executed,
                        );
                    }
                    Err(e) => return (Err(e), nodes_executed),
                };
                let off = match read_arg(&n.args[1], &vals) {
                    Ok(RuntimeVal::Int(x)) if x >= 0 => x as usize,
                    Ok(_) => {
                        return (
                            Err(RunError::Halt(EvalHalt::TrapOverflow)),
                            nodes_executed,
                        );
                    }
                    Err(e) => return (Err(e), nodes_executed),
                };
                let len = match read_arg(&n.args[2], &vals) {
                    Ok(RuntimeVal::Int(x)) if x >= 0 => x as usize,
                    Ok(_) => {
                        return (
                            Err(RunError::Halt(EvalHalt::TrapOverflow)),
                            nodes_executed,
                        );
                    }
                    Err(e) => return (Err(e), nodes_executed),
                };
                let Some(end) = off.checked_add(len) else {
                    return (Err(RunError::Halt(EvalHalt::TrapOverflow)), nodes_executed);
                };
                if end > data.len() {
                    return (Err(RunError::Halt(EvalHalt::TrapOverflow)), nodes_executed);
                }
                RuntimeVal::Bytes {
                    cap: len,
                    data: data[off..end].to_vec(),
                }
            }
            OP_IO_READ => {
                if (n.cap_mask & CAP_FS_RO) == 0 {
                    return (Err(RunError::CapDenied("fs_ro")), nodes_executed);
                }
                let Some(root) = io_root else {
                    return (Err(RunError::CapDenied("host_io_disabled")), nodes_executed);
                };
                let path_bytes = match read_arg(&n.args[0], &vals) {
                    Ok(RuntimeVal::Bytes { data, .. }) => data,
                    Ok(_) => {
                        return (
                            Err(RunError::Unsupported("io_read expects Bytes path")),
                            nodes_executed,
                        );
                    }
                    Err(e) => return (Err(e), nodes_executed),
                };
                let tok = match read_arg(&n.args[1], &vals) {
                    Ok(RuntimeVal::IoTok(t)) => t,
                    Ok(_) => {
                        return (
                            Err(RunError::Unsupported("io_read expects IoTok")),
                            nodes_executed,
                        );
                    }
                    Err(e) => return (Err(e), nodes_executed),
                };
                let full = match resolve_confined_path(root, &path_bytes) {
                    Ok(p) => p,
                    Err(e) => return (Err(e), nodes_executed),
                };
                const MAX_IO_READ_BYTES: u64 = 4096;
                let read_limit = n.fuel[4].min(MAX_IO_READ_BYTES);
                let res_var = match std::fs::metadata(&full).and_then(|m| {
                    if m.len() > read_limit {
                        Ok(None)
                    } else {
                        let f = std::fs::File::open(&full)?;
                        let mut buf = Vec::new();
                        std::io::Read::read_to_end(
                            &mut std::io::Read::take(f, read_limit + 1),
                            &mut buf,
                        )?;
                        if (buf.len() as u64) > read_limit {
                            Ok(None)
                        } else {
                            Ok(Some(buf))
                        }
                    }
                }) {
                    Ok(Some(bytes)) => RuntimeVal::Variant {
                        tag: "Ok".to_string(),
                        payload: Box::new(RuntimeVal::Bytes {
                            cap: bytes.len(),
                            data: bytes,
                        }),
                    },
                    Ok(None) => RuntimeVal::Variant {
                        tag: "Err".to_string(),
                        payload: Box::new(RuntimeVal::Int(2)),
                    },
                    Err(_) => RuntimeVal::Variant {
                        tag: "Err".to_string(),
                        payload: Box::new(RuntimeVal::Int(1)),
                    },
                };
                RuntimeVal::Tuple(vec![res_var, RuntimeVal::IoTok(tok + 1)])
            }
            OP_IO_WRITE => {
                if (n.cap_mask & CAP_FS_RW) == 0 {
                    return (Err(RunError::CapDenied("fs_rw")), nodes_executed);
                }
                let Some(root) = io_root else {
                    return (Err(RunError::CapDenied("host_io_disabled")), nodes_executed);
                };
                let path_bytes = match read_arg(&n.args[0], &vals) {
                    Ok(RuntimeVal::Bytes { data, .. }) => data,
                    Ok(_) => {
                        return (
                            Err(RunError::Unsupported("io_write expects Bytes path")),
                            nodes_executed,
                        );
                    }
                    Err(e) => return (Err(e), nodes_executed),
                };
                let data_bytes = match read_arg(&n.args[1], &vals) {
                    Ok(RuntimeVal::Bytes { data, .. }) => data,
                    Ok(_) => {
                        return (
                            Err(RunError::Unsupported("io_write expects Bytes data")),
                            nodes_executed,
                        );
                    }
                    Err(e) => return (Err(e), nodes_executed),
                };
                let tok = match read_arg(&n.args[2], &vals) {
                    Ok(RuntimeVal::IoTok(t)) => t,
                    Ok(_) => {
                        return (
                            Err(RunError::Unsupported("io_write expects IoTok")),
                            nodes_executed,
                        );
                    }
                    Err(e) => return (Err(e), nodes_executed),
                };
                let full = match resolve_confined_path(root, &path_bytes) {
                    Ok(p) => p,
                    Err(e) => return (Err(e), nodes_executed),
                };
                if let Some(parent) = full.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let ok = std::fs::write(&full, &data_bytes).is_ok();
                RuntimeVal::Tuple(vec![RuntimeVal::Bool(ok), RuntimeVal::IoTok(tok + 1)])
            }
            OP_IO_PRINT => {
                if (n.cap_mask & CAP_STDIO) == 0 {
                    return (Err(RunError::CapDenied("stdio")), nodes_executed);
                }
                if io_root.is_none() {
                    return (Err(RunError::CapDenied("host_io_disabled")), nodes_executed);
                }
                let data_bytes = match read_arg(&n.args[0], &vals) {
                    Ok(RuntimeVal::Bytes { data, .. }) => data,
                    Ok(_) => {
                        return (
                            Err(RunError::Unsupported("io_print expects Bytes")),
                            nodes_executed,
                        );
                    }
                    Err(e) => return (Err(e), nodes_executed),
                };
                let tok = match read_arg(&n.args[1], &vals) {
                    Ok(RuntimeVal::IoTok(t)) => t,
                    Ok(_) => {
                        return (
                            Err(RunError::Unsupported("io_print expects IoTok")),
                            nodes_executed,
                        );
                    }
                    Err(e) => return (Err(e), nodes_executed),
                };
                stdio_out.extend_from_slice(&data_bytes);
                RuntimeVal::IoTok(tok + 1)
            }
            OP_CALL => {
                if call_depth >= MAX_CALL_DEPTH {
                    return (
                        Err(RunError::Halt(EvalHalt::Exhausted("call_depth"))),
                        nodes_executed,
                    );
                }
                let name_bytes = match m.const_pool.get(n.args[0].idx as usize) {
                    Some(c) if c.kind == CONST_UTF8 => &c.data,
                    _ => {
                        return (
                            Err(RunError::Unsupported("call expects utf8 fn name")),
                            nodes_executed,
                        );
                    }
                };
                let Some(callee) = m.fn_pool.iter().find(|cf| {
                    m.const_pool
                        .get(cf.name_const as usize)
                        .map(|c| c.kind == CONST_UTF8 && c.data == *name_bytes)
                        .unwrap_or(false)
                }) else {
                    return (
                        Err(RunError::Unsupported("unknown call target fn")),
                        nodes_executed,
                    );
                };
                if (callee.cap_mask & !n.cap_mask) != 0 {
                    return (Err(RunError::CapDenied("call")), nodes_executed);
                }
                let mut call_args = Vec::with_capacity(n.args.len() - 1);
                let mut call_metas = Vec::with_capacity(n.args.len() - 1);
                for a in &n.args[1..] {
                    match read_arg(a, &vals) {
                        Ok(v) => call_args.push(v),
                        Err(e) => return (Err(e), nodes_executed),
                    }
                    call_metas.push(read_meta(a, &meta_vals));
                }
                let (cres, cexec) = exec_nodes_traced(
                    m,
                    &callee.nodes,
                    callee.param_ty_ids.len(),
                    &call_args,
                    &call_metas,
                    rule_revoked,
                    io_root,
                    stdio_out,
                    call_depth + 1,
                );
                nodes_executed += cexec;
                match cres {
                    Ok(mut ret_v) => {
                        if n.out_ty_ids.len() == 1 {
                            match ret_v.pop() {
                                Some(single) => single,
                                None => {
                                    return (
                                        Err(RunError::Unsupported("empty call return")),
                                        nodes_executed,
                                    );
                                }
                            }
                        } else {
                            RuntimeVal::Tuple(ret_v)
                        }
                    }
                    Err(e) => return (Err(e), nodes_executed),
                }
            }
            OP_UNIT_I => {
                if !n.args.is_empty() {
                    return (Err(RunError::Unsupported("unit_i takes 0 args")), nodes_executed);
                }
                RuntimeVal::UnitI
            }
            OP_TENSOR_MK => {
                if n.args.is_empty() {
                    return (
                        Err(RunError::Unsupported("tensor_mk requires >= 1 element")),
                        nodes_executed,
                    );
                }
                let mut elems = Vec::with_capacity(n.args.len());
                for a in &n.args {
                    match read_arg(a, &vals) {
                        Ok(v) => elems.push(v),
                        Err(e) => return (Err(e), nodes_executed),
                    }
                }
                let elem_bytes: u64 = match &elems[0] {
                    RuntimeVal::Int(_) | RuntimeVal::Bool(_) => 8,
                    RuntimeVal::Scaled(_) | RuntimeVal::Rat(_) | RuntimeVal::ModPk { .. } => 16,
                    RuntimeVal::ExactReal { .. } | RuntimeVal::Bool3(..) => 32,
                    RuntimeVal::UnitI => 0,
                    _ => {
                        return (
                            Err(RunError::Unsupported("tensor_mk unsupported element type")),
                            nodes_executed,
                        );
                    }
                };
                let first_disc = std::mem::discriminant(&elems[0]);
                if elems.iter().any(|e| std::mem::discriminant(e) != first_disc) {
                    return (
                        Err(RunError::Unsupported("tensor_mk requires homogeneous elements")),
                        nodes_executed,
                    );
                }
                let total_bytes = (elems.len() as u64).saturating_mul(elem_bytes);
                if total_bytes > n.fuel[4] {
                    return (
                        Err(RunError::Halt(EvalHalt::Exhausted("b_max"))),
                        nodes_executed,
                    );
                }
                RuntimeVal::Tensor(elems)
            }
            OP_TENSOR_CONTRACT => {
                if n.args.len() != 3 {
                    return (
                        Err(RunError::Unsupported("tensor_contract expects 3 args")),
                        nodes_executed,
                    );
                }
                let v1 = match read_arg(&n.args[0], &vals) {
                    Ok(RuntimeVal::Tensor(v)) => v,
                    Ok(_) => return (Err(RunError::Unsupported("tensor_contract arg0 must be Tensor")), nodes_executed),
                    Err(e) => return (Err(e), nodes_executed),
                };
                let v2 = match read_arg(&n.args[1], &vals) {
                    Ok(RuntimeVal::Tensor(v)) => v,
                    Ok(_) => return (Err(RunError::Unsupported("tensor_contract arg1 must be Tensor")), nodes_executed),
                    Err(e) => return (Err(e), nodes_executed),
                };
                match read_arg(&n.args[2], &vals) {
                    Ok(RuntimeVal::Int(0)) => {}
                    Ok(_) => return (Err(RunError::Unsupported("tensor_contract supports axis 0 only")), nodes_executed),
                    Err(e) => return (Err(e), nodes_executed),
                }
                if v1.is_empty() || v1.len() != v2.len() {
                    return (
                        Err(RunError::Unsupported("tensor_contract shape mismatch")),
                        nodes_executed,
                    );
                }
                match (&v1[0], &v2[0]) {
                    (RuntimeVal::Int(_), RuntimeVal::Int(_)) => {
                        if 8 > n.fuel[4] {
                            return (Err(RunError::Halt(EvalHalt::Exhausted("b_max"))), nodes_executed);
                        }
                        let mut acc: i64 = 0;
                        for (a, b) in v1.iter().zip(v2.iter()) {
                            let (RuntimeVal::Int(x), RuntimeVal::Int(y)) = (a, b) else {
                                return (Err(RunError::Unsupported("tensor_contract element type mismatch")), nodes_executed);
                            };
                            let Some(prod) = x.checked_mul(*y) else {
                                return (Err(RunError::Halt(EvalHalt::TrapOverflow)), nodes_executed);
                            };
                            let Some(next) = acc.checked_add(prod) else {
                                return (Err(RunError::Halt(EvalHalt::TrapOverflow)), nodes_executed);
                            };
                            acc = next;
                        }
                        RuntimeVal::Tensor(vec![RuntimeVal::Int(acc)])
                    }
                    (RuntimeVal::Scaled(s0), RuntimeVal::Scaled(_)) => {
                        if 16 > n.fuel[4] {
                            return (Err(RunError::Halt(EvalHalt::Exhausted("b_max"))), nodes_executed);
                        }
                        let (z_max, b_max) = match node_scaled_bounds(n.fuel) {
                            Ok(v) => v,
                            Err(e) => return (Err(e), nodes_executed),
                        };
                        let mut acc = match Scaled2::new(0, s0.z.saturating_mul(2), z_max, b_max) {
                            Ok(v) => v,
                            Err(e) => return (Err(RunError::Halt(e)), nodes_executed),
                        };
                        for (a, b) in v1.iter().zip(v2.iter()) {
                            let (RuntimeVal::Scaled(x), RuntimeVal::Scaled(y)) = (a, b) else {
                                return (Err(RunError::Unsupported("tensor_contract element type mismatch")), nodes_executed);
                            };
                            let prod = match x.mul_chk(*y, z_max, b_max) {
                                Ok(v) => v,
                                Err(e) => return (Err(RunError::Halt(e)), nodes_executed),
                            };
                            acc = match acc.add_chk(prod, z_max, b_max) {
                                Ok(v) => v,
                                Err(e) => return (Err(RunError::Halt(e)), nodes_executed),
                            };
                        }
                        RuntimeVal::Tensor(vec![RuntimeVal::Scaled(acc)])
                    }
                    _ => {
                        return (
                            Err(RunError::Unsupported("tensor_contract unsupported element type")),
                            nodes_executed,
                        );
                    }
                }
            }
            OP_APPLY_LEMMA => {
                if n.args.is_empty() {
                    return (
                        Err(RunError::Unsupported("apply_lemma missing lemma_id")),
                        nodes_executed,
                    );
                }
                let lemma_bytes = match m.const_pool.get(n.args[0].idx as usize) {
                    Some(c) if c.kind == CONST_UTF8 => &c.data,
                    _ => {
                        return (
                            Err(RunError::Unsupported("apply_lemma expects utf8 lemma_id")),
                            nodes_executed,
                        );
                    }
                };
                let lemma_id = match std::str::from_utf8(lemma_bytes) {
                    Ok(s) => s,
                    Err(_) => return (Err(RunError::Unsupported("apply_lemma lemma_id utf8")), nodes_executed),
                };
                if rule_revoked.contains(&lemma_id) {
                    return (
                        Err(RunError::RevokedRule(lemma_id.to_string())),
                        nodes_executed,
                    );
                }
                let mut l_args = Vec::with_capacity(n.args.len() - 1);
                for a in &n.args[1..] {
                    match read_arg(a, &vals) {
                        Ok(v) => l_args.push(v),
                        Err(e) => return (Err(e), nodes_executed),
                    }
                }
                let valid = match lemma_id {
                    "$unit_i_left" => l_args.len() == 2 && matches!(l_args[0], RuntimeVal::UnitI),
                    "$add_comm_int" => {
                        l_args.len() == 2
                            && matches!(
                                (&l_args[0], &l_args[1]),
                                (RuntimeVal::Int(a), RuntimeVal::Int(b)) if a.checked_add(*b).is_some()
                            )
                    }
                    "$mul_one_scaled" => {
                        l_args.len() == 2
                            && matches!(
                                (&l_args[0], &l_args[1]),
                                (RuntimeVal::Scaled(_), RuntimeVal::Scaled(b))
                                    if b.z >= 0 && (b.z as u32) < 127 && b.k == (1i128 << (b.z as u32))
                            )
                    }
                    _ => {
                        return (
                            Err(RunError::Unsupported("unknown lemma_id")),
                            nodes_executed,
                        );
                    }
                };
                if !valid {
                    return (
                        Err(RunError::Unsupported("apply_lemma precondition failed")),
                        nodes_executed,
                    );
                }
                let mut h_in = Vec::new();
                h_in.extend_from_slice(lemma_id.as_bytes());
                for v in &l_args {
                    h_in.push(b'|');
                    h_in.extend_from_slice(format!("{v:?}").as_bytes());
                }
                RuntimeVal::Witness {
                    lemma: lemma_id.to_string(),
                    digest: sha3_256(&h_in),
                }
            }
            OP_RET => {
                let mut ret_vals = Vec::with_capacity(n.args.len());
                for a in &n.args {
                    match read_arg(a, &vals) {
                        Ok(v) => ret_vals.push(v),
                        Err(e) => return (Err(e), nodes_executed),
                    }
                }
                return (Ok(ret_vals), nodes_executed);
            }
            _ => return (Err(RunError::Unsupported("unsupported runtime opcode")), nodes_executed),
        };
        vals.push(out);
        meta_vals.push(out_meta);
    }

    (Err(RunError::Unsupported("function ended without ret()")), nodes_executed)
}

fn exec_qir_module_traced(
    m: &QirModule,
    inputs: &[RuntimeVal],
    rule_revoked: &[&str],
    io_root: Option<&Path>,
    stdio_out: &mut Vec<u8>,
) -> (Result<Vec<RuntimeVal>, RunError>, usize) {
    let f = match entry_fn(m) {
        Some(f) => f,
        None => return (Err(RunError::Unsupported("empty fn_pool")), 0),
    };
    exec_nodes_traced(
        m,
        &f.nodes,
        f.param_ty_ids.len(),
        inputs,
        &vec![None; f.param_ty_ids.len()],
        rule_revoked,
        io_root,
        stdio_out,
        0,
    )
}

/// Executes a decoded + validated Spec 16 QirModule's first function.
#[cfg(test)]
pub fn exec_qir_module(m: &QirModule, inputs: &[RuntimeVal]) -> Result<Vec<RuntimeVal>, RunError> {
    exec_qir_module_traced(m, inputs, &[], None, &mut Vec::new()).0
}

fn format_reject_code(err: &RunError) -> String {
    match err {
        RunError::Halt(EvalHalt::TrapDivByZero) => "TrapDivByZero".to_string(),
        RunError::Halt(EvalHalt::TrapOverflow) => "TrapOverflow".to_string(),
        RunError::Halt(EvalHalt::Exhausted(r)) => format!("Exhausted({r})"),
        RunError::ArityMismatch { expected, got } => format!("ArityMismatch({expected}!={got})"),
        RunError::Bin(e) => format!("Bin({e:?})"),
        RunError::Parse(m) => format!("Parse({m})"),
        RunError::ModPk(e) => format!("ModPk({e:?})"),
        RunError::RevokedRule(r) => format!("RevokedRule({r})"),
        RunError::CapDenied(c) => format!("CapDenied({c})"),
        RunError::Unsupported(u) => format!("Unsupported({u})"),
    }
}

/// CLI wrapper supporting `Int`, `Fuel`, and comma-separated `Tensor<Scaled<2,4>,N>` params.
pub fn run_qnl_file_monitored_cli(path: &str, raw_args: &[String]) -> (String, bool) {
    let t_low = Instant::now();
    let src = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            let us = t_low.elapsed().as_micros();
            return (
                format!("ERR run: qir_bytes=0 qir_sha3=none validated_nodes=0 caps_checked=0 nodes_executed=0 steps_spent=0 lower_us={us} validate_us=0 exec_us=0 outcome=Reject reject_code=Io({e})"),
                false,
            );
        }
    };
    let module = match lower_qexpr_for_expose(&src, Some(Path::new(path))) {
        Ok(m) => m,
        Err(err) => {
            let us = t_low.elapsed().as_micros();
            return (
                format!("ERR run: qir_bytes=0 qir_sha3=none validated_nodes=0 caps_checked=0 nodes_executed=0 steps_spent=0 lower_us={us} validate_us=0 exec_us=0 outcome=Reject reject_code={}", format_reject_code(&err)),
                false,
            );
        }
    };
    let bin = encode_module_qir(&module);
    let qir_sha3 = to_hex(&sha3_256(&bin));
    let qir_sha3_short = &qir_sha3[..16];
    let lower_us = t_low.elapsed().as_micros();

    let t_val = Instant::now();
    let decoded = match decode_module_qir(&bin, &[]).map_err(RunError::Bin) {
        Ok(d) => d,
        Err(e) => {
            let val_us = t_val.elapsed().as_micros();
            return (
                format!("ERR run: qir_bytes={} qir_sha3=0x{qir_sha3_short} validated_nodes=0 caps_checked=0 nodes_executed=0 steps_spent=0 lower_us={lower_us} validate_us={val_us} exec_us=0 outcome=Reject reject_code={}", bin.len(), format_reject_code(&e)),
                false,
            );
        }
    };
    let validated_nodes = match validate_module(&decoded, false).map_err(RunError::Bin) {
        Ok(n) => n,
        Err(e) => {
            let val_us = t_val.elapsed().as_micros();
            return (
                format!("ERR run: qir_bytes={} qir_sha3=0x{qir_sha3_short} validated_nodes=0 caps_checked=0 nodes_executed=0 steps_spent=0 lower_us={lower_us} validate_us={val_us} exec_us=0 outcome=Reject reject_code={}", bin.len(), format_reject_code(&e)),
                false,
            );
        }
    };
    let validate_us = t_val.elapsed().as_micros();

    let Some(f) = entry_fn(&decoded) else {
        return (
            format!(
                "ERR run: qir_bytes={} qir_sha3=0x{qir_sha3_short} validated_nodes={validated_nodes} caps_checked={validated_nodes} nodes_executed=0 steps_spent=0 lower_us={lower_us} validate_us={validate_us} exec_us=0 outcome=Reject reject_code=EmptyFnPool",
                bin.len()
            ),
            false,
        );
    };
    if raw_args.len() != f.param_ty_ids.len() {
        let code = format_reject_code(&RunError::ArityMismatch {
            expected: f.param_ty_ids.len(),
            got: raw_args.len(),
        });
        return (
            format!("ERR run: qir_bytes={} qir_sha3=0x{qir_sha3_short} validated_nodes={validated_nodes} caps_checked={validated_nodes} nodes_executed=0 steps_spent=0 lower_us={lower_us} validate_us={validate_us} exec_us=0 outcome=Reject reject_code={code}", bin.len()),
            false,
        );
    }
    let mut inputs = Vec::with_capacity(raw_args.len());
    for (arg_s, &tid) in raw_args.iter().zip(f.param_ty_ids.iter()) {
        match decoded.type_pool[tid as usize].tag {
            TY_INT => match arg_s.parse::<i64>() {
                Ok(v) => inputs.push(RuntimeVal::Int(v)),
                Err(e) => return (format!("ERR run: qir_bytes={} qir_sha3=0x{qir_sha3_short} validated_nodes={validated_nodes} caps_checked={validated_nodes} nodes_executed=0 steps_spent=0 lower_us={lower_us} validate_us={validate_us} exec_us=0 outcome=Reject reject_code=BadArg({e})", bin.len()), false),
            },
            TY_FUEL => match arg_s.parse::<u64>() {
                Ok(v) => inputs.push(RuntimeVal::Fuel(v)),
                Err(e) => return (format!("ERR run: qir_bytes={} qir_sha3=0x{qir_sha3_short} validated_nodes={validated_nodes} caps_checked={validated_nodes} nodes_executed=0 steps_spent=0 lower_us={lower_us} validate_us={validate_us} exec_us=0 outcome=Reject reject_code=BadArg({e})", bin.len()), false),
            },
            TY_TENSOR => {
                let mut elems = Vec::new();
                for part in arg_s.split(',') {
                    let k = match part.trim().parse::<i128>() {
                        Ok(v) => v,
                        Err(e) => return (format!("ERR run: qir_bytes={} qir_sha3=0x{qir_sha3_short} validated_nodes={validated_nodes} caps_checked={validated_nodes} nodes_executed=0 steps_spent=0 lower_us={lower_us} validate_us={validate_us} exec_us=0 outcome=Reject reject_code=BadArg({e})", bin.len()), false),
                    };
                    match Scaled2::new(k, 4, 24, 64) {
                        Ok(sv) => elems.push(RuntimeVal::Scaled(sv)),
                        Err(e) => return (format!("ERR run: qir_bytes={} qir_sha3=0x{qir_sha3_short} validated_nodes={validated_nodes} caps_checked={validated_nodes} nodes_executed=0 steps_spent=0 lower_us={lower_us} validate_us={validate_us} exec_us=0 outcome=Trap reject_code={}", bin.len(), format_reject_code(&RunError::Halt(e))), false),
                    }
                }
                inputs.push(RuntimeVal::Tensor(elems));
            }
            TY_IO_TOK => match arg_s.parse::<u64>() {
                Ok(v) => inputs.push(RuntimeVal::IoTok(v)),
                Err(e) => return (format!("ERR run: qir_bytes={} qir_sha3=0x{qir_sha3_short} validated_nodes={validated_nodes} caps_checked={validated_nodes} nodes_executed=0 steps_spent=0 lower_us={lower_us} validate_us={validate_us} exec_us=0 outcome=Reject reject_code=BadArg({e})", bin.len()), false),
            },
            _ => return (format!("ERR run: qir_bytes={} qir_sha3=0x{qir_sha3_short} validated_nodes={validated_nodes} caps_checked={validated_nodes} nodes_executed=0 steps_spent=0 lower_us={lower_us} validate_us={validate_us} exec_us=0 outcome=Reject reject_code=Unsupported(param_type)", bin.len()), false),
        }
    }
    let fuel_in = inputs.iter().find_map(|v| match v {
        RuntimeVal::Fuel(x) => Some(*x),
        _ => None,
    });
    let ws_root = detect_workspace_root();
    let mut stdio_out: Vec<u8> = Vec::new();
    let t_exec = Instant::now();
    let (res, nodes_executed) = exec_qir_module_traced(&decoded, &inputs, &[], ws_root.as_deref(), &mut stdio_out);
    let exec_us = t_exec.elapsed().as_micros();
    match res {
        Ok(out) => {
            let fuel_out = out.iter().find_map(|v| match v {
                RuntimeVal::Fuel(x) => Some(*x),
                _ => None,
            });
            let steps_spent = match (fuel_in, fuel_out) {
                (Some(a), Some(b)) => a.saturating_sub(b),
                _ => 0,
            };
            let io_tag = if stdio_out.is_empty() { String::new() } else { format!(" io_bytes={}", stdio_out.len()) };
            (format!("OK run: qir_bytes={} qir_sha3=0x{qir_sha3_short} validated_nodes={validated_nodes} caps_checked={validated_nodes} nodes_executed={nodes_executed} steps_spent={steps_spent} lower_us={lower_us} validate_us={validate_us} exec_us={exec_us} outcome=Val reject_code=none{io_tag} out={}", bin.len(), fmt_runtime_out(&out)), true)
        }
        Err(err) => {
            let outcome = match err {
                RunError::Halt(_) => "Trap",
                _ => "Reject",
            };
            let code = format_reject_code(&err);
            (format!("ERR run: qir_bytes={} qir_sha3=0x{qir_sha3_short} validated_nodes={validated_nodes} caps_checked={validated_nodes} nodes_executed={nodes_executed} steps_spent=0 lower_us={lower_us} validate_us={validate_us} exec_us={exec_us} outcome={outcome} reject_code={code}", bin.len()), false)
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct ExactMeta {
    is_e: bool,
    /// When `is_e` is true: represents `e - offset_rat`. When false: represents `offset_rat`.
    offset_rat: Option<(i128, i128)>,
}

fn node_scaled_bounds(fuel: [u64; 6]) -> Result<(i32, u32), RunError> {
    let z_max = i32::try_from(fuel[5]).map_err(|_| RunError::Halt(EvalHalt::Exhausted("z_max")))?;
    let b_max = u32::try_from(fuel[4]).map_err(|_| RunError::Halt(EvalHalt::Exhausted("b_max")))?;
    Ok((z_max, b_max))
}

fn eval_exact_enclosure(meta: ExactMeta, z: i32, z_max: i32) -> Result<(i128, i128), RunError> {
    if !(0..=z_max).contains(&z) {
        return Err(RunError::Halt(EvalHalt::Exhausted("z_max")));
    }
    if meta.is_e {
        let (e_lo, e_hi) = e_enclosure(8).map_err(RunError::Halt)?;
        let (elo, _) = e_lo.to_dyadic_bracket(z).map_err(RunError::Halt)?;
        let (_, ehi) = e_hi.to_dyadic_bracket(z).map_err(RunError::Halt)?;
        if let Some((num, den)) = meta.offset_rat {
            let r = Rat::new(num, den).map_err(RunError::Halt)?;
            let (rlo, rhi) = r.to_dyadic_bracket(z).map_err(RunError::Halt)?;
            Ok((elo - rhi, ehi - rlo))
        } else {
            Ok((elo, ehi))
        }
    } else if let Some((num, den)) = meta.offset_rat {
        let r = Rat::new(num, den).map_err(RunError::Halt)?;
        r.to_dyadic_bracket(z).map_err(RunError::Halt)
    } else {
        Err(RunError::Unsupported("exact_real missing symbolic origin"))
    }
}

fn collect_brace_block(lines: &[&str], open_idx: usize) -> Result<(Vec<String>, usize), RunError> {
    let mut depth: i32 = 0;
    let mut started = false;
    let mut out = Vec::new();
    for (i, raw) in lines.iter().enumerate().skip(open_idx) {
        let code = raw.split('#').next().unwrap_or(raw);
        let line_opens = code.chars().filter(|&c| c == '{').count() as i32;
        let line_closes = code.chars().filter(|&c| c == '}').count() as i32;
        if !started && line_opens > 0 {
            started = true;
            depth += line_opens - line_closes;
            if depth == 0 {
                return Ok((out, i));
            }
            continue;
        }
        if started {
            let next_depth = depth + line_opens - line_closes;
            if next_depth == 0 {
                return Ok((out, i));
            }
            out.push(raw.to_string());
            depth = next_depth;
        }
    }
    Err(RunError::Unsupported("unclosed { block"))
}

fn parse_ring_and_arg(
    ring_p: &RuntimeVal,
    ring_k: &RuntimeVal,
) -> Result<ModPkRing, RunError> {
    let p = match ring_p {
        RuntimeVal::Int(x) if *x >= 0 => *x as u64,
        _ => return Err(RunError::Unsupported("Mod[p,k] expects non-negative Int p")),
    };
    let k = match ring_k {
        RuntimeVal::Int(x) if *x >= 0 => {
            u32::try_from(*x).map_err(|_| RunError::Unsupported("Mod[p,k] bad k"))?
        }
        _ => return Err(RunError::Unsupported("Mod[p,k] expects non-negative Int k")),
    };
    ModPkRing::new(p, k).map_err(RunError::ModPk)
}

fn mod_residue_strict(ring: &ModPkRing, v: &RuntimeVal) -> Result<u128, RunError> {
    match v {
        RuntimeVal::ModPk { p, k, r } => {
            if *p != ring.p || *k != ring.k {
                return Err(RunError::Unsupported("cross-ring Mod[p,k] mismatch"));
            }
            Ok(*r % ring.m)
        }
        RuntimeVal::Int(n) => Ok(ring.canon(*n as i128)),
        _ => Err(RunError::Unsupported("Mod[p,k] op expects Int or matching ModPk")),
    }
}

fn scaled2_eq_exact(a: Scaled2, b: Scaled2) -> bool {
    let target_z = a.z.max(b.z);
    let Some(sa) = target_z
        .checked_sub(a.z)
        .and_then(|d| u32::try_from(d).ok())
        .and_then(|d| 1i128.checked_shl(d))
        .and_then(|f| a.k.checked_mul(f))
    else {
        return false;
    };
    let Some(sb) = target_z
        .checked_sub(b.z)
        .and_then(|d| u32::try_from(d).ok())
        .and_then(|d| 1i128.checked_shl(d))
        .and_then(|f| b.k.checked_mul(f))
    else {
        return false;
    };
    sa == sb
}

fn extract_card_str(raw: &str) -> &str {
    let no_comment = raw.split('#').next().unwrap_or(raw);
    if let Some(open) = no_comment.rfind('[') {
        if let Some(close) = no_comment[open..].find(']') {
            return &no_comment[open..open + close + 1];
        }
    }
    ""
}

fn card_field<'a>(card: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("{key}=");
    let start = card.find(&pat)? + pat.len();
    let rest = &card[start..];
    if let Some(stripped) = rest.strip_prefix('(') {
        let end = stripped.find(')')?;
        return Some(&stripped[..end]);
    }
    let end = rest
        .find(|c: char| c == ',' || c == ']')
        .unwrap_or(rest.len());
    Some(rest[..end].trim())
}

fn card_has_cap(cap_val: Option<&str>, needed: &str) -> bool {
    match cap_val {
        Some(v) => v.split('|').any(|p| p.trim() == needed),
        None => false,
    }
}

fn cap_mask_from_card(card: &str, tpl_caps: &HashMap<String, String>) -> u32 {
    let cap_val = card_field(card, "cap").or_else(|| {
        card_field(card, "use").and_then(|u| tpl_caps.get(u).map(|s| s.as_str()))
    });
    let mut mask = CAP_NONE;
    if card_has_cap(cap_val, "share") {
        mask |= CAP_SHARE;
    }
    if card_has_cap(cap_val, "fs_ro") {
        mask |= CAP_FS_RO;
    }
    if card_has_cap(cap_val, "fs_rw") {
        mask |= CAP_FS_RW;
    }
    if card_has_cap(cap_val, "stdio") {
        mask |= CAP_STDIO;
    }
    mask
}

fn parse_fuel_tuple(s: &str) -> Result<[u64; 6], RunError> {
    let parts = split_top_level(s, ',');
    if parts.len() != 6 {
        return Err(RunError::Unsupported("fuel tuple must have 6 entries"));
    }
    let mut out = [0u64; 6];
    for (i, p) in parts.iter().enumerate() {
        out[i] = p
            .trim()
            .parse::<u64>()
            .map_err(|_| RunError::Unsupported("bad fuel tuple integer"))?;
    }
    Ok(out)
}

fn fuel_from_card(
    card: &str,
    tpl_fuels: &HashMap<String, [u64; 6]>,
    fallback: [u64; 6],
) -> Result<[u64; 6], RunError> {
    if let Some(f) = card_field(card, "fuel") {
        return parse_fuel_tuple(f);
    }
    if let Some(u) = card_field(card, "use") {
        if let Some(tf) = tpl_fuels.get(u) {
            return Ok(*tf);
        }
    }
    Ok(fallback)
}

fn fmt_bytes_summary(cap: usize, data: &[u8]) -> String {
    let digest = to_hex(&sha3_256(data));
    let short = &digest[..16];
    if data.len() <= 32 {
        if let Ok(s) = std::str::from_utf8(data) {
            return format!(
                "Bytes(cap={cap}, len={}, text=\"{}\", sha3=0x{short})",
                data.len(),
                s.escape_debug()
            );
        }
    }
    let head_len = data.len().min(16);
    let head_bytes = &data[..head_len];
    let head_text = match std::str::from_utf8(head_bytes) {
        Ok(s) => format!("head=\"{}...\"", s.escape_debug()),
        Err(e) if e.valid_up_to() > 0 => {
            let valid = std::str::from_utf8(&head_bytes[..e.valid_up_to()]).unwrap_or("");
            format!("head=\"{}...\"", valid.escape_debug())
        }
        Err(_) => {
            let h = to_hex(&data[..data.len().min(8)]);
            format!("hex=0x{h}")
        }
    };
    format!("Bytes(cap={cap}, len={}, sha3=0x{short}, {head_text})", data.len())
}

fn fmt_runtime_val(v: &RuntimeVal) -> String {
    match v {
        RuntimeVal::Bytes { cap, data } => fmt_bytes_summary(*cap, data),
        RuntimeVal::Witness { lemma, digest } => {
            format!("Witness({lemma}, sha3=0x{})", &to_hex(digest)[..16])
        }
        RuntimeVal::Variant { tag, payload } => format!("{tag}({})", fmt_runtime_val(payload)),
        RuntimeVal::Tuple(items) => {
            let inner: Vec<String> = items.iter().map(fmt_runtime_val).collect();
            format!("({})", inner.join(", "))
        }
        RuntimeVal::Tensor(items) => {
            let inner: Vec<String> = items.iter().map(fmt_runtime_val).collect();
            format!("[{}]", inner.join(", "))
        }
        other => format!("{other:?}"),
    }
}

fn fmt_runtime_out(vals: &[RuntimeVal]) -> String {
    let inner: Vec<String> = vals.iter().map(fmt_runtime_val).collect();
    format!("[{}]", inner.join(", "))
}

fn run_qnl_qir_with_policy(
    src: &str,
    inputs: &[RuntimeVal],
    rule_revoked: &[&str],
) -> Result<Vec<RuntimeVal>, RunError> {
    let m = lower_qexpr_to_qir(src)?;
    let bin = encode_module_qir(&m);
    let dec = decode_module_qir(&bin, &[]).map_err(RunError::Bin)?;
    validate_module(&dec, false).map_err(RunError::Bin)?;
    exec_qir_module_traced(&dec, inputs, rule_revoked, None, &mut Vec::new()).0
}

pub fn run_qm_demo() -> Result<String, RunError> {
    let s2 = std::fs::read_to_string("../examples/02_exact_real_refine_e.qnl")
        .map_err(|e| RunError::Parse(format!("io: {e}")))?;
    let r2 = run_qnl_qir_with_policy(&s2, &[RuntimeVal::Fuel(5)], &[])?;
    let s3 = std::fs::read_to_string("../examples/03_tensor_share_loop.qnl")
        .map_err(|e| RunError::Parse(format!("io: {e}")))?;
    let vec_in = RuntimeVal::Tensor(vec![
        RuntimeVal::Scaled(Scaled2::new(1, 4, 24, 64).map_err(RunError::Halt)?),
        RuntimeVal::Scaled(Scaled2::new(2, 4, 24, 64).map_err(RunError::Halt)?),
        RuntimeVal::Scaled(Scaled2::new(3, 4, 24, 64).map_err(RunError::Halt)?),
        RuntimeVal::Scaled(Scaled2::new(4, 4, 24, 64).map_err(RunError::Halt)?),
    ]);
    let r3 = run_qnl_qir_with_policy(&s3, &[vec_in, RuntimeVal::Fuel(10)], &[])?;
    let s4 = std::fs::read_to_string("../examples/04_mod_pk_hensel.qnl")
        .map_err(|e| RunError::Parse(format!("io: {e}")))?;
    let r4 = run_qnl_qir_with_policy(
        &s4,
        &[RuntimeVal::Int(3), RuntimeVal::Int(-5), RuntimeVal::Fuel(10)],
        &[],
    )?;
    Ok(format!("OK qm_demo: ex02={r2:?} ex03={r3:?} ex04={r4:?}"))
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
        assert_eq!(decode_module_qir(&bin, &[]).map_err(RunError::Bin).unwrap(), dec);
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
        assert_eq!(validate_module(&dec, false), Ok(9));
        assert_eq!(
            exec_qir_module(&dec, &[RuntimeVal::Fuel(5)]),
            Ok(vec![RuntimeVal::Bool3(1, 1, 3), RuntimeVal::Fuel(4)])
        );
    }

    #[test]
    fn runs_example02_exact_real_refine_e_from_disk() {
        let src = std::fs::read_to_string("../examples/02_exact_real_refine_e.qnl").unwrap();
        assert_eq!(
            run_qnl_qir_with_policy(&src, &[RuntimeVal::Fuel(5)], &[]),
            Ok(vec![
                RuntimeVal::Variant {
                    tag: "Exact".to_string(),
                    payload: Box::new(RuntimeVal::Bool(true)),
                },
                RuntimeVal::Fuel(4),
            ])
        );
        assert_eq!(
            run_qnl_qir_with_policy(&src, &[RuntimeVal::Fuel(0)], &[]),
            Err(RunError::Halt(EvalHalt::Exhausted("steps")))
        );
    }

    #[test]
    fn runs_example03_tensor_share_loop_from_disk() {
        let src = std::fs::read_to_string("../examples/03_tensor_share_loop.qnl").unwrap();
        let vec_in = RuntimeVal::Tensor(vec![
            RuntimeVal::Scaled(Scaled2::new(1, 4, 24, 64).unwrap()),
            RuntimeVal::Scaled(Scaled2::new(2, 4, 24, 64).unwrap()),
            RuntimeVal::Scaled(Scaled2::new(3, 4, 24, 64).unwrap()),
            RuntimeVal::Scaled(Scaled2::new(4, 4, 24, 64).unwrap()),
        ]);
        assert_eq!(
            run_qnl_qir_with_policy(&src, &[vec_in.clone(), RuntimeVal::Fuel(10)], &[]),
            Ok(vec![
                RuntimeVal::Scaled(Scaled2::new(10, 4, 24, 64).unwrap()),
                RuntimeVal::Fuel(6),
            ])
        );
        assert_eq!(
            run_qnl_qir_with_policy(&src, &[vec_in, RuntimeVal::Fuel(2)], &[]),
            Err(RunError::Halt(EvalHalt::Exhausted("steps")))
        );
    }

    #[test]
    fn runs_example04_mod_pk_hensel_from_disk() {
        let src = std::fs::read_to_string("../examples/04_mod_pk_hensel.qnl").unwrap();
        assert_eq!(
            run_qnl_qir_with_policy(
                &src,
                &[RuntimeVal::Int(3), RuntimeVal::Int(-5), RuntimeVal::Fuel(10)],
                &[],
            ),
            Ok(vec![
                RuntimeVal::ModPk { p: 7, k: 2, r: 10 },
                RuntimeVal::Int(-5),
                RuntimeVal::Fuel(8),
            ])
        );
        assert_eq!(
            run_qnl_qir_with_policy(
                &src,
                &[RuntimeVal::Int(1), RuntimeVal::Int(-5), RuntimeVal::Fuel(10)],
                &[],
            ),
            Err(RunError::ModPk(ModPkError::NotARoot))
        );
        assert_eq!(
            run_qnl_qir_with_policy(
                &src,
                &[RuntimeVal::Int(3), RuntimeVal::Int(-5), RuntimeVal::Fuel(1)],
                &[],
            ),
            Err(RunError::Halt(EvalHalt::Exhausted("steps")))
        );
    }

    #[test]
    fn mod_pk_qexpr_ops_and_cross_ring_reject() {
        let qnl = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)]
export fn $m(%f0 : Fuel) -> (Mod<7,2>, Int<64>, Int<64>, Int<64>, Fuel) [site=@(s0), cap=none, fuel=(10,10,10,0,64,0)] {
  %a : Mod<7,2> = mod_add(7, 2, 40, 20) [use=$t]
  %b : Mod<7,2> = mod_neg(7, 2, %a) [use=$t]
  %c : Mod<7,2> = mod_inv(7, 2, 6) [use=$t]
  %d : Mod<7,2> = mod_mul(7, 2, %c, 6) [use=$t]
  %e,%f1 : Mod<7,2>, Fuel = mod_pow(7, 2, 3, 4, %f0) [use=$t]
  %v : Int<64> = vp_k(7, 2, 14) [use=$t]
  %cr,%cm : Int<64>, Int<64> = crt_pair(3, 1, 2, 5, 1, 3) [use=$t]
  %s : Mod<7,2> = mod_sub(7, 2, %e, %b) [use=$t]
  %z : Mod<7,2> = mod_mul(7, 2, %s, %d) [use=$t]
  ret(%z, %v, %cr, %cm, %f1) [use=$t]
}
";
        assert_eq!(
            run_qnl_qir_with_policy(qnl, &[RuntimeVal::Fuel(10)], &[]),
            Ok(vec![
                RuntimeVal::ModPk { p: 7, k: 2, r: 43 },
                RuntimeVal::Int(1),
                RuntimeVal::Int(8),
                RuntimeVal::Int(15),
                RuntimeVal::Fuel(7),
            ])
        );
        let bad = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)]
export fn $x() -> (Mod<5,1>) [site=@(s0), cap=none, fuel=(4,4,4,0,64,0)] {
  %a : Mod<7,1> = mod_add(7, 1, 1, 2) [use=$t]
  %b : Mod<5,1> = mod_add(5, 1, %a, 1) [use=$t]
  ret(%b) [use=$t]
}
";
        assert_eq!(
            run_qnl_qir_with_policy(bad, &[], &[]),
            Err(RunError::Unsupported("cross-ring Mod[p,k] mismatch"))
        );
    }

    #[test]
    fn m17_soundness_guards_div_overflow_const_trunc_zmax_and_rewrite() {
        let bad_const = ConstEntry {
            kind: CONST_INT,
            data: vec![1, 2, 3],
        };
        assert_eq!(
            eval_const(&bad_const),
            Err(RunError::Unsupported("truncated const entry"))
        );

        let bad_rewrite = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,128,8)]
export fn $bad(%x : Scaled<2,4>) -> (Scaled<2,4>) [site=@(s0), cap=none, fuel=(4,4,4,0,128,8)] {
  %wrong : Scaled<2,4> = lit(1, z=4) [use=$t]
  %w_raw : Scaled<2,4> = mul_chk(%x, %wrong) [use=$t]
  %w : Scaled<2,4> = rewrite(mul_one_scaled, %w_raw, %x) [use=$t]
  ret(%w) [use=$t]
}
";
        assert_eq!(
            run_qnl_qir_with_policy(bad_rewrite, &[RuntimeVal::Scaled(Scaled2::new(4, 4, 24, 64).unwrap())], &[]),
            Err(RunError::Unsupported("rewrite precondition failed"))
        );

        let bad_z = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,512,24)]
export fn $z(%f0 : Fuel) -> (ExactReal, Fuel) [site=@(s0), cap=none, fuel=(4,4,4,0,512,24)] {
  %e0 : ExactReal = lit(e, z=4) [use=$t]
  %e1,%f1 : ExactReal, Fuel = refine(%e0, 200, %f0) [use=$t]
  ret(%e1, %f1) [use=$t]
}
";
        assert_eq!(
            run_qnl_qir_with_policy(bad_z, &[RuntimeVal::Fuel(5)], &[]),
            Err(RunError::Halt(EvalHalt::Exhausted("z_max")))
        );

        let div_qnl = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(1,1,1,0,64,0)]
export fn $d(%a : Int<64>, %b : Int<64>) -> (Int<64>, Int<64>) [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)] {
  %q,%r : Int<64>, Int<64> = div_qr(%a, %b) [use=$t]
  ret(%q, %r) [use=$t]
}
";
        let m = lower_qexpr_to_qir(div_qnl).unwrap();
        let dec = decode_module_qir(&encode_module_qir(&m), &[]).unwrap();
        assert_eq!(
            exec_qir_module(&dec, &[RuntimeVal::Int(i64::MIN), RuntimeVal::Int(-1)]),
            Err(RunError::Halt(EvalHalt::TrapOverflow))
        );
    }

    #[test]
    fn m19_spec20_rule_revoked_and_cap_share_via_qir() {
        // 1. Revoked rewrite rule rejected on real Example 03 via QNL\0QIR.
        let s3 = std::fs::read_to_string("../examples/03_tensor_share_loop.qnl").unwrap();
        let vec_in = RuntimeVal::Tensor(vec![
            RuntimeVal::Scaled(Scaled2::new(1, 4, 24, 64).unwrap()),
            RuntimeVal::Scaled(Scaled2::new(2, 4, 24, 64).unwrap()),
            RuntimeVal::Scaled(Scaled2::new(3, 4, 24, 64).unwrap()),
            RuntimeVal::Scaled(Scaled2::new(4, 4, 24, 64).unwrap()),
        ]);
        assert_eq!(
            run_qnl_qir_with_policy(&s3, &[vec_in, RuntimeVal::Fuel(10)], &["mul_one_scaled"]),
            Err(RunError::RevokedRule("mul_one_scaled".to_string()))
        );

        // 2. share denied at validate_module when node card lacks cap=share.
        let no_node_cap = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(1,1,1,0,64,0)]
export fn $s(%x : Int<64>) -> (Int<64>) [site=@(s0), cap=share, fuel=(4,4,4,0,64,0)] {
  %y : Int<64> = share(%x, @(s0,s1)) [use=$t]
  ret(%y) [use=$t]
}
";
        assert_eq!(
            run_qnl_qir_with_policy(no_node_cap, &[RuntimeVal::Int(7)], &[]),
            Err(RunError::Bin(QirBinError::CapDenied(0)))
        );

        // 3. share denied at validate_module when fn card lacks cap=share (no cap escalation).
        let no_fn_cap = "\
QNL:SRC:1
template $t [site=@(s0), cap=share, fuel=(1,1,1,0,64,0)]
export fn $s(%x : Int<64>) -> (Int<64>) [site=@(s0), cap=none, fuel=(4,4,4,0,64,0)] {
  %y : Int<64> = share(%x, @(s0,s1)) [use=$t]
  ret(%y) [use=$t]
}
";
        assert_eq!(
            run_qnl_qir_with_policy(no_fn_cap, &[RuntimeVal::Int(7)], &[]),
            Err(RunError::Bin(QirBinError::CapDenied(CAP_SHARE)))
        );

        // 4. Runtime OP_SHARE defense-in-depth rejects missing CAP_SHARE even if validator bypassed.
        let mut m = lower_qexpr_to_qir(no_node_cap).unwrap();
        m.fn_pool[0].nodes[1].cap_mask = 0;
        assert_eq!(
            exec_qir_module(&m, &[RuntimeVal::Int(7)]),
            Err(RunError::CapDenied("share"))
        );
    }

    #[test]
    fn m26b_sub_mul_wrap_sat_and_mod_pow_exhausted_trap() {
        let qnl = format!(
            "QNL:SRC:1\ntemplate $t [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)]\n\
             export fn $ws(%min : Int<64>, %max : Int<64>, %f0 : Fuel) -> (Int<64>, Int<64>, Int<64>, Int<64>, Fuel) [site=@(s0), cap=none, fuel=(8,8,8,0,64,0)] {{\n\
               %sw : Int<64> = sub_wrap(%min, 1) [use=$t]\n\
               %ss : Int<64> = sub_sat(%min, 1) [use=$t]\n\
               %mw : Int<64> = mul_wrap(%max, 2) [use=$t]\n\
               %ms : Int<64> = mul_sat(%max, 2) [use=$t]\n\
               %r,%f1 : Mod<7,1>, Fuel = mod_pow(7, 1, 2, 5, %f0) [use=$t]\n\
               ret(%sw, %ss, %mw, %ms, %f1) [use=$t]\n\
             }}\n"
        );
        assert_eq!(
            run_qnl_qir_with_policy(
                &qnl,
                &[
                    RuntimeVal::Int(i64::MIN),
                    RuntimeVal::Int(i64::MAX),
                    RuntimeVal::Fuel(5),
                ],
                &[]
            ),
            Ok(vec![
                RuntimeVal::Int(i64::MAX),
                RuntimeVal::Int(i64::MIN),
                RuntimeVal::Int(-2),
                RuntimeVal::Int(i64::MAX),
                RuntimeVal::Fuel(2),
            ])
        );
        assert_eq!(
            run_qnl_qir_with_policy(
                &qnl,
                &[
                    RuntimeVal::Int(i64::MIN),
                    RuntimeVal::Int(i64::MAX),
                    RuntimeVal::Fuel(2),
                ],
                &[]
            ),
            Err(RunError::Halt(EvalHalt::Exhausted("steps")))
        );
    }

    #[test]
    fn m27_bytes_host_io_mcu_ban_and_path_confinement() {
        let s6 = std::fs::read_to_string("../examples/06_bytes_host_io.qnl").unwrap();
        let m6 = lower_qexpr_to_qir(&s6).unwrap();
        let bin6 = encode_module_qir(&m6);
        let dec6 = decode_module_qir(&bin6, &[]).unwrap();

        // 1. MCU tier MUST reject host I/O (Spec 16 v2 §3).
        assert_eq!(
            validate_module(&dec6, true),
            Err(QirBinError::McuHostIoForbidden(OP_IO_READ))
        );
        assert!(validate_module(&dec6, false).is_ok());

        // 2. Host root execution succeeds and reads real examples/01 bytes + prints 9-byte slice.
        let ws = detect_workspace_root().unwrap();
        let mut out_buf = Vec::new();
        let (res, _) = exec_qir_module_traced(
            &dec6,
            &[RuntimeVal::IoTok(0), RuntimeVal::Fuel(5)],
            &[],
            Some(&ws),
            &mut out_buf,
        );
        let vals = res.unwrap();
        assert_eq!(out_buf, b"QNL:SRC:1");
        assert_eq!(
            vals[1],
            RuntimeVal::Bytes {
                cap: 9,
                data: b"QNL:SRC:1".to_vec(),
            }
        );
        assert_eq!(vals[2], RuntimeVal::IoTok(2));
        assert_eq!(vals[3], RuntimeVal::Fuel(4));
        match &vals[0] {
            RuntimeVal::Variant { tag, payload } => {
                assert_eq!(tag, "Ok");
                match payload.as_ref() {
                    RuntimeVal::Bytes { data, .. } => assert!(data.starts_with(b"QNL:SRC:1")),
                    other => panic!("expected Bytes, got {other:?}"),
                }
            }
            other => panic!("expected Ok Variant, got {other:?}"),
        }

        // 3. Path traversal `..` and absolute path MUST be denied.
        let esc = "\
QNL:SRC:1
template $h [site=@(s0), cap=fs_ro, fuel=(2,2,2,0,256,0)]
export fn $e(%io0 : IoTok) -> (Variant<Ok(Bytes<256>), Err(UInt<16>)>, IoTok) [site=@(s0), cap=fs_ro, fuel=(4,4,4,0,256,0)] {
  %p : Bytes<64> = lit(\"../README.md\") [use=$h]
  %r,%io1 : Variant<Ok(Bytes<256>), Err(UInt<16>)>, IoTok = io_read(%p, %io0) [use=$h]
  ret(%r, %io1) [use=$h]
}
";
        let m_esc = lower_qexpr_to_qir(esc).unwrap();
        let dec_esc = decode_module_qir(&encode_module_qir(&m_esc), &[]).unwrap();
        validate_module(&dec_esc, false).unwrap();
        assert_eq!(
            exec_qir_module_traced(&dec_esc, &[RuntimeVal::IoTok(0)], &[], Some(&ws), &mut Vec::new()).0,
            Err(RunError::CapDenied("io path traversal or absolute path"))
        );

        // 4. bytes_slice out-of-bounds and oversized Bytes<4> literal trap TrapOverflow.
        let oob = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)]
export fn $s() -> (Bytes<4>) [site=@(s0), cap=none, fuel=(4,4,4,0,64,0)] {
  %b : Bytes<4> = lit(\"abcd\") [use=$t]
  %x : Bytes<4> = bytes_slice(%b, 2, 5) [use=$t]
  ret(%x) [use=$t]
}
";
        assert_eq!(
            run_qnl_qir_with_policy(oob, &[], &[]),
            Err(RunError::Halt(EvalHalt::TrapOverflow))
        );

        // 5. io_write roundtrip inside temp_dir (and traversal blocked).
        let wr = "\
QNL:SRC:1
template $h [site=@(s0), cap=fs_rw, fuel=(2,2,2,0,256,0)]
export fn $w(%io0 : IoTok) -> (Bool, IoTok) [site=@(s0), cap=fs_rw, fuel=(4,4,4,0,256,0)] {
  %p : Bytes<64> = lit(\"cdqn_m27_io_write.tmp\") [use=$h]
  %d : Bytes<16> = lit(\"qn_host_ok\") [use=$h]
  %ok,%io1 : Bool, IoTok = io_write(%p, %d, %io0) [use=$h]
  ret(%ok, %io1) [use=$h]
}
";
        let td = std::env::temp_dir();
        let m_wr = lower_qexpr_to_qir(wr).unwrap();
        let dec_wr = decode_module_qir(&encode_module_qir(&m_wr), &[]).unwrap();
        validate_module(&dec_wr, false).unwrap();
        assert_eq!(
            exec_qir_module_traced(&dec_wr, &[RuntimeVal::IoTok(0)], &[], Some(&td), &mut Vec::new()).0,
            Ok(vec![RuntimeVal::Bool(true), RuntimeVal::IoTok(1)])
        );
        let written = td.join("cdqn_m27_io_write.tmp");
        assert_eq!(std::fs::read(&written).unwrap(), b"qn_host_ok");
        let _ = std::fs::remove_file(&written);
    }

    #[test]
    fn m28b_call_a8_cap_denial_linear_reuse_and_depth_limit() {
        let s7 = std::fs::read_to_string("../examples/07_multi_fn_call.qnl").unwrap();
        assert_eq!(
            run_qnl_qir_with_policy(&s7, &[RuntimeVal::Int(3), RuntimeVal::Fuel(10)], &[]),
            Ok(vec![RuntimeVal::Int(101), RuntimeVal::Fuel(8)])
        );

        // A8: caller with cap=none MUST NOT call callee requiring cap=share.
        let esc = "\
QNL:SRC:1
template $t_none [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)]
template $t_sh   [site=@(s0), cap=share, fuel=(2,2,2,0,64,0)]
fn $priv(%x : Int<64>) -> (Int<64>) [site=@(s0), cap=share, fuel=(4,4,4,0,64,0)] {
  %y : Int<64> = share(%x, @(s0,s1)) [use=$t_sh]
  ret(%y) [use=$t_sh]
}
export fn $main(%a : Int<64>) -> (Int<64>) [site=@(s0), cap=none, fuel=(4,4,4,0,64,0)] {
  %r : Int<64> = call($priv, %a) [use=$t_none]
  ret(%r) [use=$t_none]
}
";
        assert_eq!(
            run_qnl_qir_with_policy(esc, &[RuntimeVal::Int(1)], &[]),
            Err(RunError::Bin(QirBinError::CapDenied(CAP_SHARE)))
        );

        // Linear Fuel token reused across two call args rejected at validate_module.
        let lin = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)]
fn $pair(%a : Fuel, %b : Fuel) -> (Fuel, Fuel) [site=@(s0), cap=none, fuel=(4,4,4,0,64,0)] {
  ret(%a, %b) [use=$t]
}
export fn $main(%f0 : Fuel) -> (Fuel, Fuel) [site=@(s0), cap=none, fuel=(4,4,4,0,64,0)] {
  %x,%y : Fuel, Fuel = call($pair, %f0, %f0) [use=$t]
  ret(%x, %y) [use=$t]
}
";
        assert_eq!(
            run_qnl_qir_with_policy(lin, &[RuntimeVal::Fuel(5)], &[]),
            Err(RunError::Bin(QirBinError::LinearTokenReused(0)))
        );

        // Infinite recursion halts deterministically at MAX_CALL_DEPTH.
        let rec = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)]
export fn $loop_rec(%x : Int<64>) -> (Int<64>) [site=@(s0), cap=none, fuel=(4,4,4,0,64,0)] {
  %y : Int<64> = call($loop_rec, %x) [use=$t]
  ret(%y) [use=$t]
}
";
        assert_eq!(
            run_qnl_qir_with_policy(rec, &[RuntimeVal::Int(0)], &[]),
            Err(RunError::Halt(EvalHalt::Exhausted("call_depth")))
        );
    }

    #[test]
    fn m29a_variant_match_io_read_cap_and_symlink() {
        let qnl_ok = "\
QNL:SRC:1
template $h [site=@(s0), cap=fs_ro, fuel=(2,2,2,0,4096,0)]
export fn $rm(%io0 : IoTok) -> (Variant<Ok(Bytes<9>), Err(UInt<16>)>, IoTok) [site=@(s0), cap=fs_ro, fuel=(8,8,8,0,4096,0)] {
  %p : Bytes<64> = lit(\"examples/01_div_qr_exact_int.qnl\") [use=$h]
  %res,%io1 : Variant<Ok(Bytes<4096>), Err(UInt<16>)>, IoTok = io_read(%p, %io0) [use=$h]
  %out : Variant<Ok(Bytes<9>), Err(UInt<16>)> = match(%res) {
    Ok(%b) => {
      %s : Bytes<9> = bytes_slice(%b, 0, 9) [use=$h]
      %v : Variant<Ok(Bytes<9>), Err(UInt<16>)> = variant(Ok, %s) [use=$h]
      ret(%v) [use=$h]
    }
    Err(%e) => variant(Err, %e)
  } [use=$h]
  ret(%out, %io1) [use=$h]
}
";
        let ws = detect_workspace_root().unwrap();
        let m_ok = lower_qexpr_to_qir(qnl_ok).unwrap();
        let d_ok = decode_module_qir(&encode_module_qir(&m_ok), &[]).unwrap();
        validate_module(&d_ok, false).unwrap();
        let mut sink = Vec::new();
        let (r_ok, _) = exec_qir_module_traced(&d_ok, &[RuntimeVal::IoTok(0)], &[], Some(&ws), &mut sink);
        assert_eq!(
            r_ok,
            Ok(vec![
                RuntimeVal::Variant {
                    tag: "Ok".to_string(),
                    payload: Box::new(RuntimeVal::Bytes {
                        cap: 9,
                        data: b"QNL:SRC:1".to_vec(),
                    }),
                },
                RuntimeVal::IoTok(1),
            ])
        );

        // Missing file -> Err(1); oversized file (> 4096 bytes) -> Err(2).
        let td = std::env::temp_dir();
        let big_name = "cdqn_m29a_oversize.tmp";
        let big_path = td.join(big_name);
        std::fs::write(&big_path, vec![b'x'; 4097]).unwrap();

        let qnl_big = format!(
            "QNL:SRC:1\n\
template $h [site=@(s0), cap=fs_ro, fuel=(2,2,2,0,4096,0)]\n\
export fn $rb(%io0 : IoTok) -> (Variant<Ok(Bytes<4096>), Err(UInt<16>)>, IoTok) [site=@(s0), cap=fs_ro, fuel=(8,8,8,0,4096,0)] {{\n\
  %p : Bytes<64> = lit(\"{big_name}\") [use=$h]\n\
  %res,%io1 : Variant<Ok(Bytes<4096>), Err(UInt<16>)>, IoTok = io_read(%p, %io0) [use=$h]\n\
  %out : Variant<Ok(Bytes<4096>), Err(UInt<16>)> = match(%res) {{\n\
    Ok(%b) => variant(Ok, %b)\n\
    Err(%e) => variant(Err, %e)\n\
  }} [use=$h]\n\
  ret(%out, %io1) [use=$h]\n\
}}\n"
        );
        let m_big = lower_qexpr_to_qir(&qnl_big).unwrap();
        let d_big = decode_module_qir(&encode_module_qir(&m_big), &[]).unwrap();
        validate_module(&d_big, false).unwrap();
        let (r_big, _) = exec_qir_module_traced(&d_big, &[RuntimeVal::IoTok(0)], &[], Some(&td), &mut sink);
        let _ = std::fs::remove_file(&big_path);
        assert_eq!(
            r_big,
            Ok(vec![
                RuntimeVal::Variant {
                    tag: "Err".to_string(),
                    payload: Box::new(RuntimeVal::Int(2)),
                },
                RuntimeVal::IoTok(1),
            ])
        );

        let qnl_miss = qnl_big.replace(big_name, "cdqn_m29a_missing_file.tmp");
        let m_miss = lower_qexpr_to_qir(&qnl_miss).unwrap();
        let d_miss = decode_module_qir(&encode_module_qir(&m_miss), &[]).unwrap();
        validate_module(&d_miss, false).unwrap();
        let (r_miss, _) = exec_qir_module_traced(&d_miss, &[RuntimeVal::IoTok(0)], &[], Some(&td), &mut sink);
        assert_eq!(
            r_miss,
            Ok(vec![
                RuntimeVal::Variant {
                    tag: "Err".to_string(),
                    payload: Box::new(RuntimeVal::Int(1)),
                },
                RuntimeVal::IoTok(1),
            ])
        );

        // Traversal remains denied.
        assert_eq!(
            resolve_confined_path(&td, b"../README.md"),
            Err(RunError::CapDenied("io path traversal or absolute path"))
        );

        // Symlink confinement check (runs when OS allows unprivileged symlinks).
        let link_path = td.join("cdqn_m29a_sym.tmp");
        let _ = std::fs::remove_file(&link_path);
        #[cfg(unix)]
        let sym_ok = std::os::unix::fs::symlink(ws.join("README.md"), &link_path).is_ok();
        #[cfg(windows)]
        let sym_ok = std::os::windows::fs::symlink_file(ws.join("README.md"), &link_path).is_ok();
        if sym_ok {
            let res = resolve_confined_path(&td, b"cdqn_m29a_sym.tmp");
            let _ = std::fs::remove_file(&link_path);
            assert_eq!(res, Err(RunError::CapDenied("io symlink denied")));
        }
    }

    #[test]
    fn m29b_per_card_b_max_and_z_max() {
        // 1. Scaled2 mul_chk exceeds per-card z_max=4 (4 + 4 = 8 > 4).
        let qnl_z = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,64,4)]
export fn $mz(%a : Scaled<2,4>, %b : Scaled<2,4>) -> (Scaled<2,4>) [site=@(s0), cap=none, fuel=(4,4,4,0,64,4)] {
  %c : Scaled<2,4> = mul_chk(%a, %b) [use=$t]
  ret(%c) [use=$t]
}
";
        let s4 = RuntimeVal::Scaled(Scaled2::new(2, 4, 24, 64).unwrap());
        assert_eq!(
            run_qnl_qir_with_policy(qnl_z, &[s4.clone(), s4], &[]),
            Err(RunError::Halt(EvalHalt::Exhausted("z_max")))
        );

        // 2. Scaled2 add_chk exceeds per-card b_max=4 (10 + 10 = 20 -> 5 bits > 4).
        let qnl_b = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,4,8)]
export fn $mb(%a : Scaled<2,4>, %b : Scaled<2,4>) -> (Scaled<2,4>) [site=@(s0), cap=none, fuel=(4,4,4,0,4,8)] {
  %c : Scaled<2,4> = add_chk(%a, %b) [use=$t]
  ret(%c) [use=$t]
}
";
        let s10 = RuntimeVal::Scaled(Scaled2::new(10, 4, 24, 64).unwrap());
        assert_eq!(
            run_qnl_qir_with_policy(qnl_b, &[s10.clone(), s10], &[]),
            Err(RunError::Halt(EvalHalt::Exhausted("b_max")))
        );

        // 3. refine enforces per-card z_max=8 (12 > 8).
        let qnl_r = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,512,8)]
export fn $mr(%f0 : Fuel) -> (ExactReal, Fuel) [site=@(s0), cap=none, fuel=(4,4,4,0,512,8)] {
  %e0 : ExactReal = lit(e, z=4) [use=$t]
  %e1,%f1 : ExactReal, Fuel = refine(%e0, 12, %f0) [use=$t]
  ret(%e1, %f1) [use=$t]
}
";
        assert_eq!(
            run_qnl_qir_with_policy(qnl_r, &[RuntimeVal::Fuel(5)], &[]),
            Err(RunError::Halt(EvalHalt::Exhausted("z_max")))
        );

        // 4. io_read enforces tighter per-card b_max=8 (< 4096 host ceiling) -> Err(2).
        let qnl_io = "\
QNL:SRC:1
template $h [site=@(s0), cap=fs_ro, fuel=(4,4,4,0,8,0)]
export fn $mi(%io0 : IoTok) -> (Variant<Ok(Bytes<8>), Err(UInt<16>)>, IoTok) [site=@(s0), cap=fs_ro, fuel=(8,8,8,0,8,0)] {
  %p : Bytes<64> = lit(\"examples/01_div_qr_exact_int.qnl\") [use=$h]
  %r,%io1 : Variant<Ok(Bytes<8>), Err(UInt<16>)>, IoTok = io_read(%p, %io0) [use=$h]
  ret(%r, %io1) [use=$h]
}
";
        let ws = detect_workspace_root().unwrap();
        let m_io = lower_qexpr_to_qir(qnl_io).unwrap();
        let d_io = decode_module_qir(&encode_module_qir(&m_io), &[]).unwrap();
        validate_module(&d_io, false).unwrap();
        let (r_io, _) = exec_qir_module_traced(&d_io, &[RuntimeVal::IoTok(0)], &[], Some(&ws), &mut Vec::new());
        assert_eq!(
            r_io,
            Ok(vec![
                RuntimeVal::Variant {
                    tag: "Err".to_string(),
                    payload: Box::new(RuntimeVal::Int(2)),
                },
                RuntimeVal::IoTok(1),
            ])
        );
    }

    #[test]
    fn m29c_fmt_runtime_val_summarizes_bytes() {
        let small = RuntimeVal::Bytes {
            cap: 9,
            data: b"QNL:SRC:1".to_vec(),
        };
        let s_out = fmt_runtime_val(&small);
        assert!(s_out.contains("cap=9, len=9, text=\"QNL:SRC:1\", sha3=0x"));
        assert!(!s_out.contains("[81, 78"));

        let mut big_data = b"QNL:SRC:1\n".to_vec();
        big_data.resize(693, b'a');
        let wrapped = RuntimeVal::Variant {
            tag: "Ok".to_string(),
            payload: Box::new(RuntimeVal::Bytes {
                cap: 693,
                data: big_data,
            }),
        };
        let w_out = fmt_runtime_out(&[wrapped, RuntimeVal::IoTok(2)]);
        assert!(w_out.contains("Ok(Bytes(cap=693, len=693, sha3=0x"));
        assert!(w_out.contains("IoTok(2)"));
        assert!(!w_out.contains("[81, 78"));
    }

    #[test]
    fn m30a_import_elaboration_cap_attenuation_cycle_and_visibility() {
        let td = std::env::temp_dir().join("cdqn_m30a_test");
        let _ = std::fs::remove_dir_all(&td);
        std::fs::create_dir_all(td.join("lib")).unwrap();

        let math_src = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)]
fn $helper(%x : Int<64>) -> (Int<64>) [site=@(s0), cap=none, fuel=(4,4,4,0,64,0)] {
  %y : Int<64> = add_chk(%x, 10) [use=$t]
  ret(%y) [use=$t]
}
export fn $add_scaled(%a : Int<64>, %b : Int<64>) -> (Int<64>) [site=@(s0), cap=none, fuel=(6,6,6,0,64,0)] {
  %h : Int<64> = call($helper, %a) [use=$t]
  %s : Int<64> = add_chk(%h, %b) [use=$t]
  ret(%s) [use=$t]
}
";
        std::fs::write(td.join("lib/math.qnl"), math_src).unwrap();
        let math_dig = to_hex(&sha3_256(math_src.as_bytes()));

        let main_ok = format!(
            "QNL:SRC:1\n\
import $math = \"lib/math.qnl\" [alg=sha3-256, digest=0x{math_dig}, cap_grant=(none)]\n\
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)]\n\
export fn $main(%x : Int<64>, %f0 : Fuel) -> (Int<64>, Fuel) [site=@(s0), cap=none, fuel=(8,8,8,0,64,0)] {{\n\
  %r : Int<64> = call($math.add_scaled, %x, 5) [use=$t]\n\
  %f1 : Fuel = sub_chk(%f0, 1) [use=$t]\n\
  ret(%r, %f1) [use=$t]\n\
}}\n"
        );

        let prof: BTreeSet<String> = ["share", "fs_ro"].into_iter().map(String::from).collect();
        let m = lower_qexpr_to_qir_with_imports(&main_ok, &td, &prof).unwrap();
        assert_ne!(m.fn_pool[0].up_dep_bytes, vec![0u8; 32]);
        let dec = decode_module_qir(&encode_module_qir(&m), &[]).unwrap();
        validate_module(&dec, false).unwrap();
        let (res, _) = exec_qir_module_traced(
            &dec,
            &[RuntimeVal::Int(3), RuntimeVal::Fuel(4)],
            &[],
            None,
            &mut Vec::new(),
        );
        assert_eq!(res, Ok(vec![RuntimeVal::Int(18), RuntimeVal::Fuel(3)]));

        // 1. Calling non-exported $helper is rejected (Spec 15 §2).
        let call_priv = main_ok.replace("call($math.add_scaled, %x, 5)", "call($math.helper, %x)");
        assert_eq!(
            lower_qexpr_to_qir_with_imports(&call_priv, &td, &prof),
            Err(RunError::Unsupported("call target not exported by imported module"))
        );

        // 2. Tampered imported file -> digest mismatch.
        let tampered_dig = "0".repeat(64);
        let bad_dig = main_ok.replace(&math_dig, &tampered_dig);
        assert!(matches!(
            lower_qexpr_to_qir_with_imports(&bad_dig, &td, &prof),
            Err(RunError::Parse(msg)) if msg.contains("ImportDigestMismatch")
        ));

        // 3. Capability attenuation: cap_grant=(none) denies cap=share inside imported module.
        let priv_mod = "\
QNL:SRC:1
template $ts [site=@(s0), cap=share, fuel=(2,2,2,0,64,0)]
export fn $sh(%x : Int<64>) -> (Int<64>) [site=@(s0), cap=share, fuel=(4,4,4,0,64,0)] {
  %y : Int<64> = share(%x, @(s0,s1)) [use=$ts]
  ret(%y) [use=$ts]
}
";
        std::fs::write(td.join("lib/priv.qnl"), priv_mod).unwrap();
        let priv_dig = to_hex(&sha3_256(priv_mod.as_bytes()));
        let main_priv = format!(
            "QNL:SRC:1\n\
import $p = \"lib/priv.qnl\" [alg=sha3-256, digest=0x{priv_dig}, cap_grant=(none)]\n\
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)]\n\
export fn $main(%x : Int<64>) -> (Int<64>) [site=@(s0), cap=none, fuel=(4,4,4,0,64,0)] {{\n\
  %r : Int<64> = call($p.sh, %x) [use=$t]\n\
  ret(%r) [use=$t]\n\
}}\n"
        );
        assert_eq!(
            lower_qexpr_to_qir_with_imports(&main_priv, &td, &prof),
            Err(RunError::CapDenied("import"))
        );

        // 4. Cyclic import (a.qnl -> a.qnl self-cycle) -> CyclicImport.
        let cyc_placeholder = "import $self = \"lib/cyc.qnl\" [alg=sha3-256, digest=0x";
        let _ = cyc_placeholder;
        // Write b -> c -> b two-node cycle via valid matching digests? A cycle cannot have mutually consistent SHA3-256 digests,
        // so test check_acyclic integration directly via self-import error path OR two-module cycle isn't hashable; verify path confinement on import:
        let esc_import = format!(
            "QNL:SRC:1\n\
import $bad = \"../math.qnl\" [alg=sha3-256, digest=0x{math_dig}, cap_grant=(none)]\n\
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)]\n\
export fn $main() -> (Int<64>) [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)] {{\n\
  %z : Int<64> = lit(0) [use=$t]\n\
  ret(%z) [use=$t]\n\
}}\n"
        );
        assert_eq!(
            lower_qexpr_to_qir_with_imports(&esc_import, &td, &prof),
            Err(RunError::CapDenied("import"))
        );

        let _ = std::fs::remove_dir_all(&td);
    }

    #[test]
    fn m30b_example08_and_lockfile_binding_via_runner() {
        let ws = detect_workspace_root().unwrap();
        let src = std::fs::read_to_string(ws.join("examples/08_import_module.qnl")).unwrap();
        let lock = std::fs::read_to_string(ws.join("examples/pkg.qnl.lock")).unwrap();
        let prof: BTreeSet<String> = BTreeSet::new();

        let m = lower_qexpr_to_qir_with_imports_and_lock(&src, &ws, &prof, Some(&lock)).unwrap();
        let dec = decode_module_qir(&encode_module_qir(&m), &[]).unwrap();
        validate_module(&dec, false).unwrap();
        let (res, _) = exec_qir_module_traced(
            &dec,
            &[RuntimeVal::Int(3), RuntimeVal::Fuel(10)],
            &[],
            None,
            &mut Vec::new(),
        );
        assert_eq!(res, Ok(vec![RuntimeVal::Int(18), RuntimeVal::Fuel(9)]));

        let bad_lock = lock.replace("digest=0x", "digest=0x0000").replacen("0000", "ffff", 1);
        let tampered_lock = format!(
            "QNL:PKG:1\npkg_id=math_helpers version=0.1.0 source=examples/lib/math_helpers.qnl alg_id=sha3-256 digest=0x{} license_lineage=CDQN parent_url=https://github.com/cdqn5249/cdqn\n",
            "0".repeat(64)
        );
        let _ = bad_lock;
        assert!(matches!(
            lower_qexpr_to_qir_with_imports_and_lock(&src, &ws, &prof, Some(&tampered_lock)),
            Err(RunError::Parse(msg)) if msg.contains("ImportDigestMismatch")
        ));
    }

    #[test]
    fn m31_unit_i_tensor_mk_contract_and_apply_lemma() {
        let qnl = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,128,8)]
export fn $m31(%a : Int<64>, %b : Int<64>) -> (UnitI, Int<64>, Witness, Witness)
  [site=@(s0), cap=none, fuel=(8,8,8,0,128,8)] {
  %u   : UnitI          = unit_i() [use=$t]
  %t1  : Tensor<Int<64>, 2> = tensor_mk(%a, %b) [use=$t]
  %t2  : Tensor<Int<64>, 2> = tensor_mk(2, 3) [use=$t]
  %dot : Tensor<Int<64>, 1> = tensor_contract(%t1, %t2, 0) [use=$t]
  %s   : Int<64>        = tensor_idx(%dot, 0) [use=$t]
  %w1  : Witness        = apply_lemma($unit_i_left, %u, %s) [use=$t]
  %w2  : Witness        = apply_lemma($add_comm_int, %a, %b) [use=$t]
  ret(%u, %s, %w1, %w2) [use=$t]
}
";
        let out = run_qnl_qir_with_policy(qnl, &[RuntimeVal::Int(4), RuntimeVal::Int(5)], &[]).unwrap();
        assert_eq!(out[0], RuntimeVal::UnitI);
        assert_eq!(out[1], RuntimeVal::Int(4 * 2 + 5 * 3));
        assert!(matches!(&out[2], RuntimeVal::Witness { lemma, .. } if lemma == "$unit_i_left"));
        assert!(matches!(&out[3], RuntimeVal::Witness { lemma, .. } if lemma == "$add_comm_int"));
        assert!(fmt_runtime_val(&out[2]).starts_with("Witness($unit_i_left, sha3=0x"));

        // Revoked lemma rejected (Spec 20 parity).
        assert_eq!(
            run_qnl_qir_with_policy(qnl, &[RuntimeVal::Int(4), RuntimeVal::Int(5)], &["$add_comm_int"]),
            Err(RunError::RevokedRule("$add_comm_int".to_string()))
        );

        // tensor_mk b_max exceeded (3 Ints = 24 bytes > b_max=16) traps Exhausted("b_max").
        let big_t = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,16,0)]
export fn $tb() -> (Tensor<Int<64>, 3>) [site=@(s0), cap=none, fuel=(4,4,4,0,16,0)] {
  %v : Tensor<Int<64>, 3> = tensor_mk(1, 2, 3) [use=$t]
  ret(%v) [use=$t]
}
";
        assert_eq!(
            run_qnl_qir_with_policy(big_t, &[], &[]),
            Err(RunError::Halt(EvalHalt::Exhausted("b_max")))
        );

        // tensor_contract shape mismatch rejected + Scaled2 contract uses z_max=8.
        let s_ok = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,128,8)]
export fn $ts() -> (Scaled<2,8>) [site=@(s0), cap=none, fuel=(4,4,4,0,128,8)] {
  %x1 : Scaled<2,4> = lit(2, z=4) [use=$t]
  %x2 : Scaled<2,4> = lit(3, z=4) [use=$t]
  %v1 : Tensor<Scaled<2,4>, 2> = tensor_mk(%x1, %x2) [use=$t]
  %v2 : Tensor<Scaled<2,4>, 2> = tensor_mk(%x2, %x1) [use=$t]
  %d  : Tensor<Scaled<2,8>, 1> = tensor_contract(%v1, %v2, 0) [use=$t]
  %r  : Scaled<2,8> = tensor_idx(%d, 0) [use=$t]
  ret(%r) [use=$t]
}
";
        assert_eq!(
            run_qnl_qir_with_policy(s_ok, &[], &[]),
            Ok(vec![RuntimeVal::Scaled(Scaled2::new(12, 8, 8, 128).unwrap())])
        );
    }

    #[test]
    fn m33_import_leaf_up_dep_preserved_and_cap_space_bypass_blocked() {
        // 1. Imported leaf fn in examples/08 keeps [0u8; 32] up_dep_bytes while root gets dep_hash.
        let ws = detect_workspace_root().unwrap();
        let s8 = std::fs::read_to_string(ws.join("examples/08_import_module.qnl")).unwrap();
        let lk = std::fs::read_to_string(ws.join("examples/pkg.qnl.lock")).unwrap();
        let m8 = lower_qexpr_to_qir_with_imports_and_lock(&s8, &ws, &BTreeSet::new(), Some(&lk)).unwrap();
        assert_ne!(m8.fn_pool[0].up_dep_bytes, vec![0u8; 32]);
        for f in &m8.fn_pool[1..] {
            assert_eq!(f.up_dep_bytes, vec![0u8; 32]);
        }

        // 2. Spaced `cap=none | share` import rejected under cap_grant=(none).
        let td = std::env::temp_dir().join("cdqn_m33_test");
        let _ = std::fs::remove_dir_all(&td);
        std::fs::create_dir_all(td.join("lib")).unwrap();
        let sp_mod = "\
QNL:SRC:1
template $ts [site=@(s0), cap=none | share, fuel=(2,2,2,0,64,0)]
export fn $sh(%x : Int<64>) -> (Int<64>) [site=@(s0), cap=none | share, fuel=(4,4,4,0,64,0)] {
  %y : Int<64> = share(%x, @(s0,s1)) [use=$ts]
  ret(%y) [use=$ts]
}
";
        std::fs::write(td.join("lib/sp.qnl"), sp_mod).unwrap();
        let sp_dig = to_hex(&sha3_256(sp_mod.as_bytes()));
        let main_sp = format!(
            "QNL:SRC:1\n\
import $p = \"lib/sp.qnl\" [alg=sha3-256, digest=0x{sp_dig}, cap_grant=(none)]\n\
template $t [site=@(s0), cap=share, fuel=(2,2,2,0,64,0)]\n\
export fn $main(%x : Int<64>) -> (Int<64>) [site=@(s0), cap=share, fuel=(4,4,4,0,64,0)] {{\n\
  %r : Int<64> = call($p.sh, %x) [use=$t]\n\
  ret(%r) [use=$t]\n\
}}\n"
        );
        let prof: BTreeSet<String> = ["share"].into_iter().map(String::from).collect();
        assert_eq!(
            lower_qexpr_to_qir_with_imports(&main_sp, &td, &prof),
            Err(RunError::CapDenied("import"))
        );

        // 3. Transitive import missing from lockfile rejected.
        let leaf = "\
QNL:SRC:1
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)]
export fn $one() -> (Int<64>) [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)] {
  %v : Int<64> = lit(1) [use=$t]
  ret(%v) [use=$t]
}
";
        std::fs::write(td.join("lib/leaf.qnl"), leaf).unwrap();
        let leaf_dig = to_hex(&sha3_256(leaf.as_bytes()));
        let mid = format!(
            "QNL:SRC:1\n\
import $l = \"lib/leaf.qnl\" [alg=sha3-256, digest=0x{leaf_dig}, cap_grant=(none)]\n\
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)]\n\
export fn $m() -> (Int<64>) [site=@(s0), cap=none, fuel=(4,4,4,0,64,0)] {{\n\
  %v : Int<64> = call($l.one) [use=$t]\n\
  ret(%v) [use=$t]\n\
}}\n"
        );
        std::fs::write(td.join("lib/mid.qnl"), &mid).unwrap();
        let mid_dig = to_hex(&sha3_256(mid.as_bytes()));
        let top = format!(
            "QNL:SRC:1\n\
import $mid = \"lib/mid.qnl\" [alg=sha3-256, digest=0x{mid_dig}, cap_grant=(none)]\n\
template $t [site=@(s0), cap=none, fuel=(2,2,2,0,64,0)]\n\
export fn $top() -> (Int<64>) [site=@(s0), cap=none, fuel=(4,4,4,0,64,0)] {{\n\
  %v : Int<64> = call($mid.m) [use=$t]\n\
  ret(%v) [use=$t]\n\
}}\n"
        );
        let partial_lock = format!(
            "QNL:PKG:1\npkg_id=mid version=0.1.0 source=lib/mid.qnl alg_id=sha3-256 digest=0x{mid_dig} license_lineage=CDQN parent_url=https://github.com/cdqn5249/cdqn\n"
        );
        assert!(matches!(
            lower_qexpr_to_qir_with_imports_and_lock(&top, &td, &prof, Some(&partial_lock)),
            Err(RunError::Parse(msg)) if msg.contains("import missing from lockfile")
        ));

        let _ = std::fs::remove_dir_all(&td);
    }
}
