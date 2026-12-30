//! Deterministic per-Qn card extractor & `exposer` renderer (Spec 10 v1).
//! Computes length-prefixed FIPS 202 SHA3-256 card hashes excluding `why=` and `#`.

use std::collections::HashMap;
use std::path::Path;

use crate::qexpr::{check_qexpr, DEFAULT_MAX_SOURCE_BYTES};
use crate::receipt::{sha3_256, to_hex};
use crate::module::{extract_module_caps, parse_imports};
use crate::qir_bin::encode_module_qir;
use crate::runner::{compute_import_pcr_prev, lower_qexpr_for_expose};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TplCard {
    pub site: String,
    pub cap: String,
    pub fuel: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QnCard {
    pub id: String,
    pub line: usize,
    pub op: String,
    pub val_type: String,
    pub up_deps: Vec<String>,
    pub use_tpl: Option<String>,
    pub site: String,
    pub cap: String,
    pub fuel: String,
    pub card_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleExposure {
    pub fn_name: String,
    pub fn_why: Option<String>,
    pub fn_fuel: String,
    pub cards: Vec<QnCard>,
}

fn push_lp(buf: &mut Vec<u8>, s: &str) {
    buf.extend_from_slice(&(s.len() as u64).to_le_bytes());
    buf.extend_from_slice(s.as_bytes());
}

fn compute_card_hash(
    op: &str,
    val_type: &str,
    up_deps: &[String],
    site: &str,
    cap: &str,
    fuel: &str,
) -> String {
    let mut buf = Vec::new();
    push_lp(&mut buf, op);
    push_lp(&mut buf, val_type);
    buf.extend_from_slice(&(up_deps.len() as u64).to_le_bytes());
    for d in up_deps {
        push_lp(&mut buf, d);
    }
    push_lp(&mut buf, site);
    push_lp(&mut buf, cap);
    push_lp(&mut buf, fuel);
    to_hex(&sha3_256(&buf))
}

fn extract_ident(s: &str) -> &str {
    let end = s
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(s.len());
    &s[..end]
}

fn extract_card_field(card: &str, key: &str) -> Option<String> {
    let pat = format!("{key}=");
    let start = card.find(&pat)? + pat.len();
    let rest = &card[start..];
    if rest.starts_with('(') || rest.starts_with("@(") {
        let open_pos = rest.find('(')?;
        let mut depth = 0usize;
        for (i, ch) in rest[open_pos..].char_indices() {
            if ch == '(' {
                depth += 1;
            } else if ch == ')' {
                depth -= 1;
                if depth == 0 {
                    return Some(rest[..open_pos + i + 1].to_string());
                }
            }
        }
        return None;
    }
    let end = rest
        .find(|c: char| c == ',' || c == ']')
        .unwrap_or(rest.len());
    Some(rest[..end].trim().to_string())
}

fn extract_why_string(src: &str) -> Option<String> {
    let start = src.find("why=\"")? + "why=\"".len();
    let rest = &src[start..];
    let mut out = String::new();
    let mut escaped = false;
    for ch in rest.chars() {
        if escaped {
            out.push(ch);
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '"' {
            return Some(out);
        }
        out.push(ch);
    }
    None
}

fn extract_op_and_deps(rhs: &str) -> (String, Vec<String>) {
    let rhs_t = rhs.trim();
    let Some(paren_start) = rhs_t.find('(') else {
        let op = extract_ident(rhs_t).to_string();
        return (op, Vec::new());
    };
    let op = rhs_t[..paren_start].trim().to_string();
    let mut depth = 0usize;
    let mut paren_end = rhs_t.len();
    for (i, ch) in rhs_t[paren_start..].char_indices() {
        if ch == '(' {
            depth += 1;
        } else if ch == ')' {
            depth -= 1;
            if depth == 0 {
                paren_end = paren_start + i;
                break;
            }
        }
    }
    let args = &rhs_t[paren_start + 1..paren_end];
    let mut deps: Vec<String> = Vec::new();
    let mut i = 0usize;
    let b = args.as_bytes();
    while i < b.len() {
        if b[i] == b'%' {
            let ident = extract_ident(&args[i + 1..]);
            if !ident.is_empty() && ident != "_" {
                let full = format!("%{ident}");
                if !deps.contains(&full) {
                    deps.push(full);
                }
            }
            i += 1 + ident.len();
            continue;
        }
        i += 1;
    }
    deps.sort();
    (op, deps)
}

fn find_trailing_card(lines: &[&str], start_idx: usize) -> String {
    let cur = lines[start_idx];
    if let Some(pos) = cur.rfind('[') {
        if let Some(end) = cur[pos..].find(']') {
            return cur[pos..pos + end + 1].to_string();
        }
    }
    // For multi-line loop/match blocks, match braces to grab the closing `[...]` card.
    if cur.trim_end().ends_with('{') {
        let mut depth = 0i32;
        for line in &lines[start_idx..] {
            for ch in line.chars() {
                if ch == '{' {
                    depth += 1;
                } else if ch == '}' {
                    depth -= 1;
                }
            }
            if depth == 0 {
                if let Some(pos) = line.rfind('[') {
                    if let Some(end) = line[pos..].find(']') {
                        return line[pos..pos + end + 1].to_string();
                    }
                }
                break;
            }
        }
    }
    String::new()
}

pub fn extract_exposure(src: &str) -> Result<ModuleExposure, String> {
    check_qexpr(src, DEFAULT_MAX_SOURCE_BYTES)
        .map_err(|e| format!("{}:{}: {}", e.line, e.col, e.message))?;

    let lines: Vec<&str> = src.lines().collect();
    let mut tpls: HashMap<String, TplCard> = HashMap::new();
    let mut fn_name = String::from("<module>");
    let fn_why = extract_why_string(src);
    let mut fn_fuel = String::from("UNSET");
    let mut cards: Vec<QnCard> = Vec::new();
    let mut brace_depth = 0usize;

    for (idx, &raw) in lines.iter().enumerate() {
        let ln = idx + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("QNL:") {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("template $") {
            let name = format!("${}", extract_ident(rest));
            let card = find_trailing_card(&lines, idx);
            tpls.insert(
                name,
                TplCard {
                    site: extract_card_field(&card, "site").unwrap_or_else(|| "UNSET".into()),
                    cap: extract_card_field(&card, "cap").unwrap_or_else(|| "UNSET".into()),
                    fuel: extract_card_field(&card, "fuel").unwrap_or_else(|| "UNSET".into()),
                },
            );
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("export fn $")
            .or_else(|| trimmed.strip_prefix("fn $"))
        {
            fn_name = format!("${}", extract_ident(rest));
            let mut hdr = String::new();
            for hl in &lines[idx..] {
                hdr.push(' ');
                hdr.push_str(hl.trim());
                if hl.contains('{') {
                    break;
                }
            }
            if let Some(f) = extract_card_field(&hdr, "fuel") {
                fn_fuel = f;
            }
        }

        if brace_depth > 0 && trimmed.starts_with('%') && !trimmed.contains("=>") {
            if let Some((lhs_part, after_colon)) = trimmed.split_once(':') {
                if let Some((ty_part, rhs_part)) = after_colon.split_once('=') {
                    let id = lhs_part.trim().to_string();
                    let val_type = ty_part.trim().to_string();
                    let (op, up_deps) = extract_op_and_deps(rhs_part);
                    let card_str = find_trailing_card(&lines, idx);
                    let use_tpl = extract_card_field(&card_str, "use");
                    let tpl = use_tpl.as_deref().and_then(|t| tpls.get(t));
                    let site = extract_card_field(&card_str, "site")
                        .or_else(|| tpl.map(|t| t.site.clone()))
                        .unwrap_or_else(|| "UNSET".into());
                    let cap = extract_card_field(&card_str, "cap")
                        .or_else(|| tpl.map(|t| t.cap.clone()))
                        .unwrap_or_else(|| "UNSET".into());
                    let fuel = extract_card_field(&card_str, "fuel")
                        .or_else(|| tpl.map(|t| t.fuel.clone()))
                        .unwrap_or_else(|| "UNSET".into());
                    let card_hash = compute_card_hash(&op, &val_type, &up_deps, &site, &cap, &fuel);
                    cards.push(QnCard {
                        id,
                        line: ln,
                        op,
                        val_type,
                        up_deps,
                        use_tpl,
                        site,
                        cap,
                        fuel,
                        card_hash,
                    });
                }
            }
        }

        for ch in raw.chars() {
            if ch == '{' {
                brace_depth += 1;
            } else if ch == '}' {
                brace_depth = brace_depth.saturating_sub(1);
            }
        }
    }

    Ok(ModuleExposure {
        fn_name,
        fn_why,
        fn_fuel,
        cards,
    })
}

pub fn render_summary(exp: &ModuleExposure) -> String {
    let mut out = String::new();
    out.push_str(&format!("=== Qn Exposure (summary): {} ===\n", exp.fn_name));
    out.push_str("Ev: Unproved (source QNL:SRC:1 carries no kernel witness)\n");
    out.push_str(&format!("Nodes (per-Qn cards): {}\n", exp.cards.len()));
    match &exp.fn_why {
        Some(w) => out.push_str(&format!("Rationale [author note, non-verified]: {w}\n")),
        None => out.push_str(
            "Rationale: automated decision step — no rationale note attached\n",
        ),
    }
    out.push_str("Honest Boundaries:\n");
    out.push_str("- Static card view only; runtime silicon bounds require *.qnl.receipt.\n");
    out.push_str("- No proof witness attached; Ev stays Unproved.\n");
    out
}

#[cfg(test)]
pub fn render_audit(exp: &ModuleExposure) -> String {
    let mut out = render_summary(exp);
    out.push_str("--- Per-Qn Cards (audit) ---\n");
    for c in &exp.cards {
        let deps = if c.up_deps.is_empty() {
            "none".to_string()
        } else {
            c.up_deps.join(", ")
        };
        let tpl = c.use_tpl.as_deref().unwrap_or("inline");
        out.push_str(&format!(
            "L{} {} : {} = {} | up_deps=[{}] | use={} | site={} cap={} fuel={} | sha3-256=0x{}\n",
            c.line,
            c.id,
            c.val_type,
            c.op,
            deps,
            tpl,
            c.site,
            c.cap,
            c.fuel,
            &c.card_hash[..16]
        ));
    }
    out
}

pub fn render_module_manifest_at(
    src: &str,
    exp: &ModuleExposure,
    file_path: Option<&Path>,
) -> String {
    let src_sha16 = &to_hex(&sha3_256(src.as_bytes()))[..16];
    let qir_sha = match lower_qexpr_for_expose(src, file_path) {
        Ok(m) => {
            let dig = to_hex(&sha3_256(&encode_module_qir(&m)));
            format!("0x{}", &dig[..16])
        }
        Err(_) => "not_lowered".to_string(),
    };
    let parsed_imps = parse_imports(src);
    let imports_str = match &parsed_imps {
        Ok(imps) if imps.is_empty() => "none".to_string(),
        Ok(imps) => imps
            .iter()
            .map(|im| {
                let g = if im.cap_grant.is_empty() {
                    "none".to_string()
                } else {
                    im.cap_grant.iter().cloned().collect::<Vec<_>>().join("|")
                };
                format!(
                    "${}->{}({}:0x{},grant={})",
                    im.alias,
                    im.path,
                    im.alg,
                    &im.digest_hex[..12],
                    g
                )
            })
            .collect::<Vec<_>>()
            .join(", "),
        Err(e) => format!("parse_err({e:?})"),
    };
    let caps = extract_module_caps(src);
    let caps_str = if caps.is_empty() {
        "none".to_string()
    } else {
        caps.into_iter().collect::<Vec<_>>().join("|")
    };
    let (upstream_str, pcr_prev_str) = match &parsed_imps {
        Ok(imps) if !imps.is_empty() => {
            let ups = imps
                .iter()
                .map(|im| format!("0x{}", &im.digest_hex[..12]))
                .collect::<Vec<_>>()
                .join(", ");
            let pairs: Vec<(String, String)> = imps
                .iter()
                .map(|im| (im.alias.clone(), im.digest_hex.clone()))
                .collect();
            let pcr = format!("0x{}", &to_hex(&compute_import_pcr_prev(&pairs))[..16]);
            (ups, pcr)
        }
        _ => ("none".to_string(), "none".to_string()),
    };
    let mut out = String::new();
    out.push_str("--- Module Manifest (Dependencies / Capabilities / Constraints / Lineage / Limitations) ---\n");
    out.push_str(&format!(
        "Dependencies: src_sha3=0x{src_sha16} qir_sha3={qir_sha} imports=[{imports_str}]\n"
    ));
    out.push_str(&format!("Capabilities: declared_caps=[{caps_str}]\n"));
    out.push_str(&format!(
        "Constraints (enforced): fn_fuel={} max_source_bytes={DEFAULT_MAX_SOURCE_BYTES}\n",
        exp.fn_fuel
    ));
    out.push_str(&format!(
        "Lineage (Spec 15): upstream=[{upstream_str}] pcr_prev={pcr_prev_str}\n"
    ));
    out.push_str("Limitations (boundaries): static QNL:SRC:1 (no WTC/receipt); Goedel/Richardson & silicon receipt limits apply.\n");
    out
}

pub fn render_manifest_summary_at(
    src: &str,
    exp: &ModuleExposure,
    file_path: Option<&Path>,
) -> String {
    let mut out = render_summary(exp);
    out.push_str(&render_module_manifest_at(src, exp, file_path));
    out
}

pub fn render_manifest_audit_at(
    src: &str,
    exp: &ModuleExposure,
    file_path: Option<&Path>,
) -> String {
    let mut out = render_manifest_summary_at(src, exp, file_path);
    out.push_str("--- Per-Qn Cards (audit) ---\n");
    for c in &exp.cards {
        let deps = if c.up_deps.is_empty() {
            "none".to_string()
        } else {
            c.up_deps.join(", ")
        };
        let tpl = c.use_tpl.as_deref().unwrap_or("inline");
        out.push_str(&format!(
            "L{} {} : {} = {} | up_deps=[{}] | use={} | site={} cap={} fuel={} | sha3-256=0x{}\n",
            c.line, c.id, c.val_type, c.op, deps, tpl, c.site, c.cap, c.fuel, &c.card_hash[..16]
        ));
    }
    out
}

const OP_SIGS: &[(&str, &str, &str)] = &[
    // Core Qexpr (Spec 02 v4 / Spec 03 v2 / Spec 12 v1)
    ("lit", "lit(val[, z=N]) -> Int<64> | Rat | Scaled<2,z> | ExactReal", "qexpr"),
    ("add_chk", "add_chk(a, b) -> Int<64> | Scaled<2,z> (trap on overflow)", "qexpr"),
    ("add_wrap", "add_wrap(a, b) -> Int<64> (two's-complement wrap)", "qexpr"),
    ("add_sat", "add_sat(a, b) -> Int<64> (saturating)", "qexpr"),
    ("sub_chk", "sub_chk(a, b) -> Int<64> | Fuel | ExactReal (trap on overflow/exhaust)", "qexpr"),
    ("sub_wrap", "sub_wrap(a, b) -> Int<64> (two's-complement wrap)", "qexpr"),
    ("sub_sat", "sub_sat(a, b) -> Int<64> (saturating)", "qexpr"),
    ("mul_chk", "mul_chk(a, b) -> Int<64> | Scaled<2,z> (trap on overflow)", "qexpr"),
    ("mul_wrap", "mul_wrap(a, b) -> Int<64> (two's-complement wrap)", "qexpr"),
    ("mul_sat", "mul_sat(a, b) -> Int<64> (saturating)", "qexpr"),
    ("div_qr", "div_qr(num:Int<64>, den:Int<64>) -> (Int<64>, Int<64>) (TrapDivByZero if den=0)", "qexpr"),
    ("cmp_eq", "cmp_eq(a, b) -> Bool", "qexpr"),
    ("cmp_lt", "cmp_lt(a, b) -> Bool", "qexpr"),
    ("cmp_gt", "cmp_gt(a, b) -> Bool | Bool3 (ExactReal returns Bool3)", "qexpr"),
    ("to_rat", "to_rat(a:Int<64>|Rat) -> Rat", "qexpr"),
    ("to_real", "to_real(r:Rat, z=N) -> ExactReal (width <= 2*2^-z)", "qexpr"),
    ("refine", "refine(x:ExactReal, target_z:Int, f:Fuel) -> (ExactReal, Fuel)", "qexpr"),
    ("variant", "variant(Tag, val) -> Variant<...>", "qexpr"),
    ("match", "match(scr:Bool3) { True(%b)=>..., False(%b)=>..., Indeterminate(%_)=>... }", "qexpr"),
    ("loop", "loop(N, idx=%i, state=(%s=%init,...)) { ... ret(...) }", "qexpr"),
    ("unit_i", "unit_i() -> UnitI (empty identity entity; zero cost)", "qexpr"),
    ("tensor_mk", "tensor_mk(e0, ...) -> Tensor<T,N> (homogeneous, sizeof <= b_max)", "qexpr"),
    ("tensor_idx", "tensor_idx(vec:Tensor<T,N>, idx:Int) -> T (bounds checked)", "qexpr"),
    ("tensor_contract", "tensor_contract(t1, t2, axis=0) -> Tensor<T,1> (checked + b_max/z_max)", "qexpr"),
    ("apply_lemma", "apply_lemma($lemma_id, args...) -> Witness (pure Qreuse + revocation)", "qexpr"),
    ("rewrite", "rewrite(rule_id, %old, %new) -> T (Qbypass; mul_one_scaled in Stage-0)", "qexpr"),
    ("share", "share(val, @(s0,...)) -> T (requires cap=share; Spec 04 A4)", "qexpr"),
    ("ret", "ret(vals...)", "qexpr"),
    // Spec 19 Mod[p,k] (Z / p^k Z; no implicit cross-ring casts)
    ("mod_add", "mod_add(p, k, a, b) -> Mod<p,k>", "mod_pk"),
    ("mod_sub", "mod_sub(p, k, a, b) -> Mod<p,k>", "mod_pk"),
    ("mod_mul", "mod_mul(p, k, a, b) -> Mod<p,k>", "mod_pk"),
    ("mod_neg", "mod_neg(p, k, a) -> Mod<p,k>", "mod_pk"),
    ("mod_inv", "mod_inv(p, k, a) -> Mod<p,k> (NonInvertible(p) if gcd(a,p)!=1)", "mod_pk"),
    ("mod_pow", "mod_pow(p, k, a, exp, f:Fuel) -> (Mod<p,k>, Fuel)", "mod_pk"),
    ("bal", "bal(p, k, a) -> Int<64> (exact lift iff 2|n| < p^k)", "mod_pk"),
    ("vp_k", "vp_k(p, k, a) -> Int<64> (min(v_p(a), k); 0 -> k)", "mod_pk"),
    ("hensel_step", "hensel_step(p, k, r, f_r, df_r) -> Mod<p,k+1> (NotARoot / SingularLift)", "mod_pk"),
    ("crt_pair", "crt_pair(p1, k1, r1, p2, k2, r2) -> (Int<64>, Int<64>) (NotCoprime if p1=p2)", "mod_pk"),
    // Spec 18 v2 WTC rule_tag_u8 (0x01-0x18 constructive, 0x80-0x82 [classical])
    ("wtc:0x01-0x14", "hyp_ref,refl,cong_subst,imp_*,and_*,or_*,forall_*,exists_*,nat_ind,finite_exhaust,lin_arith_cert,rewrite_qbypass,apply_lemma,quot_eq,limit_modulus", "wtc"),
    ("wtc:0x15", "mod_ring_eq (constructive; Spec 19 Z/p^kZ equality)", "wtc"),
    ("wtc:0x16", "hensel_lift (constructive; Spec 19 simple-root lift)", "wtc"),
    ("wtc:0x17", "crt_recon (constructive; Spec 19 pairwise-coprime CRT)", "wtc"),
    ("wtc:0x18", "vp_ultrametric (constructive; Spec 19 v_p^k / |.|_p bound)", "wtc"),
    ("wtc:0x80-0x81", "lem, by_contra ([classical]; pure Prop only, no runtime extract)", "wtc"),
    ("wtc:0x82", "choice_duality ([classical]; aux[0]=0x01|0x02|0x03, prem_count>=1)", "wtc"),
];

/// Offline 1-screen plain-text language guide for AI agents and humans (Spec 02 v4 / 10 v2).
pub fn render_guide() -> String {
    let mut out = String::new();
    out.push_str("=== qnlangc-stage0 guide (offline, Spec 02 v4 / 03 v2 / 18 v2 / 19 v1) ===\n");
    out.push_str("Header: QNL:SRC:1 (max_source_bytes=1MiB). NEVER write ev= or ev: in source.\n");
    out.push_str("Zero synonyms: use lit(...) (never const(...) or const_rat(...)).\n");
    out.push_str("Sigils (1:1, no overloading):\n");
    out.push_str("  %v SSA val | $f fn/tpl/lemma | @s0 site | <T> type param | [k=v] card\n");
    out.push_str("  {..} body  | (..) args/tuple | : type   | = bind/kv    | -> ret | => arm | # comment\n");
    out.push_str("Cards: site=@(s0), cap=none|share, fuel=(steps,W,T,rec,b_max,z_max), use=$tpl, why=\"...\"\n");
    out.push_str("Halting: DivByZero, Exhausted, Indeterminate(Bool3), NonInvertible(p), SingularLift(p).\n");
    out.push_str("No implicit casts across Int / Scaled / Rat / ExactReal / Mod<p,k>.\n");
    out.push_str("CLI: check <p> | run <p> [args] | qm-demo | mod-pk-demo | wtc-demo\n");
    out.push_str("     expose <p> [summary|audit] [--receipt <r>] [--wtc <w>] | guide | op-sig [name]\n");
    out.push_str("Note: guide/op-sig cover language rules only; follow repo logs/PREAMBLE.md for workflow.\n");
    out
}

/// Offline signature lookup across core Qexpr, Spec 19 Mod[p,k], and Spec 18 v2 WTC rules.
pub fn render_op_sig(filter: Option<&str>) -> Result<String, String> {
    let mut out = String::new();
    let mut matched = 0usize;
    for &(name, sig, group) in OP_SIGS {
        let hit = match filter {
            None => true,
            Some(q) => name == q || group == q || name.contains(q),
        };
        if hit {
            out.push_str(&format!("[{group}] {name}: {sig}\n"));
            matched += 1;
        }
    }
    if matched == 0 {
        return Err(format!("unknown op or group: {}", filter.unwrap_or("")));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_all_three_examples() {
        for (path, expected_min) in [
            ("../examples/01_div_qr_exact_int.qnl", 4usize),
            ("../examples/02_exact_real_refine_e.qnl", 10usize),
            ("../examples/03_tensor_share_loop.qnl", 8usize),
        ] {
            let src = std::fs::read_to_string(path).unwrap();
            let exp = extract_exposure(&src).unwrap();
            assert!(exp.cards.len() >= expected_min, "{path}: {}", exp.cards.len());
            assert!(exp.fn_why.is_some(), "{path} missing why");
            assert!(render_audit(&exp).contains("sha3-256=0x"));
        }
    }

    #[test]
    fn why_and_comments_do_not_change_card_hashes() {
        let a = std::fs::read_to_string("../examples/01_div_qr_exact_int.qnl").unwrap();
        let b = a
            .replace(
                "Inside Q, p/q is an integer iff remainder r is 0; den of 0 halts Trap(DivByZero)",
                "Completely rewritten rationale note",
            )
            .replace("# Example 01", "# Different comment text");
        let ea = extract_exposure(&a).unwrap();
        let eb = extract_exposure(&b).unwrap();
        assert_eq!(ea.cards.len(), eb.cards.len());
        for (ca, cb) in ea.cards.iter().zip(eb.cards.iter()) {
            assert_eq!(ca.card_hash, cb.card_hash);
        }
    }

    #[test]
    fn changing_op_changes_card_hash() {
        let a = std::fs::read_to_string("../examples/01_div_qr_exact_int.qnl").unwrap();
        let b = a.replace("cmp_eq(%r, %z)", "cmp_gt(%r, %z)");
        let ea = extract_exposure(&a).unwrap();
        let eb = extract_exposure(&b).unwrap();
        assert_ne!(ea.cards[2].card_hash, eb.cards[2].card_hash);
    }

    #[test]
    fn guide_and_op_sig_cover_spec18_v2_and_spec19() {
        let g = render_guide();
        assert!(g.contains("QNL:SRC:1"));
        assert!(g.contains("NonInvertible(p)"));
        assert!(g.lines().count() <= 16);

        let all = render_op_sig(None).unwrap();
        assert!(all.contains("hensel_step"));
        assert!(all.contains("wtc:0x16"));
        assert!(all.contains("wtc:0x82"));

        let one = render_op_sig(Some("hensel_step")).unwrap();
        assert!(one.contains("[mod_pk] hensel_step:"));
        assert!(one.lines().count() == 1);

        let grp = render_op_sig(Some("mod_pk")).unwrap();
        assert!(grp.contains("crt_pair"));
        assert!(!grp.contains("div_qr"));

        assert!(render_op_sig(Some("no_such_op")).is_err());
    }

    #[test]
    fn manifest_surfaces_deps_caps_constraints_lineage_and_limitations() {
        let s6 = std::fs::read_to_string("../examples/06_bytes_host_io.qnl").unwrap();
        let exp = extract_exposure(&s6).unwrap();
        let man = render_manifest_audit_at(&s6, &exp, None);
        assert!(man.contains("qir_sha3=0xad8e4535448ac355"));
        assert!(man.contains("Capabilities: declared_caps=[fs_ro|stdio]"));
        assert!(man.contains("Constraints (enforced): fn_fuel=(8,8,8,0,4096,0)"));
        assert!(man.contains("Lineage (Spec 15): upstream=[none]"));
        assert!(man.contains("Limitations (boundaries):"));
        assert!(man.contains("sha3-256=0x"));
    }

    #[test]
    fn m32_manifest_computes_pcr_prev_and_qir_sha3_for_example08() {
        let p = Path::new("../examples/08_import_module.qnl");
        let s8 = std::fs::read_to_string(p).unwrap();
        let exp = extract_exposure(&s8).unwrap();
        let man = render_manifest_audit_at(&s8, &exp, Some(p));
        assert!(man.contains("qir_sha3=0x135421a7bc7532da"), "{man}");
        assert!(man.contains("Lineage (Spec 15): upstream=[0xbdd651492f3f] pcr_prev=0x"), "{man}");
        assert!(!man.contains("pcr_prev=none"), "{man}");
    }
}
