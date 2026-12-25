//! Deterministic per-Qn card extractor & `exposer` renderer (Spec 10 v1).
//! Computes length-prefixed FIPS 202 SHA3-256 card hashes excluding `why=` and `#`.

use std::collections::HashMap;

use crate::qexpr::{check_qexpr, DEFAULT_MAX_SOURCE_BYTES};
use crate::receipt::{sha3_256, to_hex};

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
}
