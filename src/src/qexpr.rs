use std::collections::HashSet;

pub const DEFAULT_MAX_SOURCE_BYTES: usize = 1_048_576; // 1 MiB

#[derive(Debug, PartialEq, Eq)]
pub struct CheckError {
    pub line: usize,
    pub col: usize,
    pub message: String,
}

impl CheckError {
    fn new(line: usize, col: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            col,
            message: message.into(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct QexprSummary {
    pub templates: usize,
    pub imports: usize,
    pub fns: usize,
    pub bindings: usize,
    pub why_notes: usize,
}

pub fn check_qexpr(src: &str, max_source_bytes: usize) -> Result<QexprSummary, CheckError> {
    if src.len() > max_source_bytes {
        return Err(CheckError::new(
            1,
            1,
            format!("SourceTooLarge: {} > {}", src.len(), max_source_bytes),
        ));
    }

    let body = if let Some(rest) = src.strip_prefix("QNL:SRC:1\r\n") {
        rest
    } else if let Some(rest) = src.strip_prefix("QNL:SRC:1\n") {
        rest
    } else {
        return Err(CheckError::new(1, 1, "BadHeader: expected QNL:SRC:1"));
    };

    // Strip # comments and record balanced delimiter check + code-only lines.
    let mut stack: Vec<(char, usize, usize)> = Vec::new();
    let mut line = 2usize;
    let mut col = 1usize;
    let mut in_comment = false;
    let mut in_string = false;
    let mut escaped = false;
    let mut why_notes = 0usize;
    let mut code = String::with_capacity(body.len());

    let chars: Vec<char> = body.chars().collect();
    let mut idx = 0usize;
    while idx < chars.len() {
        let ch = chars[idx];
        if in_comment {
            if ch == '\n' {
                in_comment = false;
                code.push('\n');
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            idx += 1;
            continue;
        }
        if in_string {
            if escaped {
                escaped = false;
                col += 1;
                idx += 1;
                continue;
            }
            if ch == '\\' {
                escaped = true;
                col += 1;
                idx += 1;
                continue;
            }
            if ch == '"' {
                in_string = false;
            } else if ch == '\n' {
                line += 1;
                col = 1;
                code.push('\n');
                idx += 1;
                continue;
            }
            col += 1;
            idx += 1;
            continue;
        }
        match ch {
            '#' => {
                in_comment = true;
                col += 1;
            }
            '"' => {
                if code.ends_with("why=") {
                    why_notes += 1;
                }
                in_string = true;
                code.push('"');
                code.push('"');
                col += 1;
            }
            '(' | '[' | '{' | '<' => {
                stack.push((ch, line, col));
                code.push(ch);
                col += 1;
            }
            ')' | ']' | '}' | '>' => {
                // Allow "->" and "=>" without treating '>' as closing '<'.
                if ch == '>' && (code.ends_with('-') || code.ends_with('=')) {
                    code.push(ch);
                    col += 1;
                    idx += 1;
                    continue;
                }
                let expected = match ch {
                    ')' => '(',
                    ']' => '[',
                    '}' => '{',
                    '>' => '<',
                    _ => unreachable!(),
                };
                match stack.pop() {
                    Some((open, _, _)) if open == expected => {}
                    Some((open, ol, oc)) => {
                        return Err(CheckError::new(
                            line,
                            col,
                            format!("MismatchedDelimiter: found '{ch}' for '{open}' at {ol}:{oc}"),
                        ));
                    }
                    None => {
                        return Err(CheckError::new(
                            line,
                            col,
                            format!("UnmatchedClosingDelimiter: '{ch}'"),
                        ));
                    }
                }
                code.push(ch);
                col += 1;
            }
            '\n' => {
                code.push('\n');
                line += 1;
                col = 1;
            }
            '\r' => {
                col += 1;
            }
            _ => {
                code.push(ch);
                col += 1;
            }
        }
        idx += 1;
    }

    if in_string {
        return Err(CheckError::new(line, col, "UnterminatedString"));
    }
    if let Some((open, ol, oc)) = stack.pop() {
        return Err(CheckError::new(
            ol,
            oc,
            format!("UnclosedDelimiter: '{open}'"),
        ));
    }

    // Structural & lexical rule checks on comment/string-stripped code.
    let mut templates: HashSet<String> = HashSet::new();
    let mut imports = 0usize;
    let mut fns = 0usize;
    let mut bindings = 0usize;
    let mut fn_bindings: HashSet<String> = HashSet::new();
    let mut brace_depth = 0usize;

    for (offset, raw_line) in code.lines().enumerate() {
        let ln = offset + 2;
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }

        // Forbid ev= / ev: anywhere outside comments and string literals.
        if let Some(c) = find_forbidden_key(raw_line, "ev") {
            return Err(CheckError::new(ln, c, "ForbiddenSourceEv"));
        }
        // Forbid legacy literal synonyms const( / const_rat( (must use lit()).
        if let Some(c) = find_synonym_call(raw_line, "const_rat")
            .or_else(|| find_synonym_call(raw_line, "const"))
        {
            return Err(CheckError::new(
                ln,
                c,
                "ForbiddenSynonym: use canonical lit(...)",
            ));
        }

        // Track brace depth for per-fn SSA binding uniqueness.
        if trimmed.starts_with("template $") {
            let rest = &trimmed["template $".len()..];
            let name = take_ident(rest);
            if name.is_empty() {
                return Err(CheckError::new(ln, 1, "InvalidTemplateName"));
            }
            if !templates.insert(name.to_string()) {
                return Err(CheckError::new(
                    ln,
                    1,
                    format!("DuplicateTemplate: ${name}"),
                ));
            }
        } else if trimmed.starts_with("import $") {
            if raw_line.contains("..") {
                return Err(CheckError::new(ln, 1, "ImportPathTraversal"));
            }
            imports += 1;
        } else if trimmed.starts_with("export fn $") || trimmed.starts_with("fn $") {
            fns += 1;
            fn_bindings.clear();
        }

        // Validate every use=$tpl reference against declared templates.
        let mut search = raw_line;
        let mut base_col = 1usize;
        while let Some(pos) = search.find("use=$") {
            let after = &search[pos + "use=$".len()..];
            let name = take_ident(after);
            if !templates.contains(name) {
                return Err(CheckError::new(
                    ln,
                    base_col + pos,
                    format!("UndefinedTemplate: ${name}"),
                ));
            }
            let advance = pos + "use=$".len() + name.len();
            base_col += advance;
            search = &search[advance..];
        }

        // Validate SSA LHS bindings (skip pattern arms containing =>).
        if brace_depth > 0 && trimmed.starts_with('%') && !trimmed.contains("=>") {
            if let Some(colon) = trimmed.find(':') {
                let lhs = trimmed[..colon].trim();
                for part in lhs.split(',') {
                    let var = part.trim();
                    if !var.starts_with('%') {
                        return Err(CheckError::new(
                            ln,
                            1,
                            format!("InvalidBinding: '{var}'"),
                        ));
                    }
                    if var != "%_" && !fn_bindings.insert(var.to_string()) {
                        return Err(CheckError::new(
                            ln,
                            1,
                            format!("DuplicateSsaBinding: {var}"),
                        ));
                    }
                    bindings += 1;
                }
            }
        }

        for ch in raw_line.chars() {
            if ch == '{' {
                brace_depth += 1;
            } else if ch == '}' {
                brace_depth = brace_depth.saturating_sub(1);
                if brace_depth == 0 {
                    fn_bindings.clear();
                }
            }
        }
    }

    Ok(QexprSummary {
        templates: templates.len(),
        imports,
        fns,
        bindings,
        why_notes,
    })
}

fn take_ident(s: &str) -> &str {
    let end = s
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(s.len());
    &s[..end]
}

fn find_forbidden_key(line: &str, key: &str) -> Option<usize> {
    let b = line.as_bytes();
    let k = key.as_bytes();
    let mut i = 0usize;
    while i + k.len() < b.len() {
        if &b[i..i + k.len()] == k {
            let prev_ok = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
            let sep = b[i + k.len()];
            if prev_ok && (sep == b'=' || sep == b':') {
                return Some(i + 1);
            }
        }
        i += 1;
    }
    None
}

fn find_synonym_call(line: &str, name: &str) -> Option<usize> {
    let b = line.as_bytes();
    let n = name.as_bytes();
    let mut i = 0usize;
    while i + n.len() < b.len() {
        if &b[i..i + n.len()] == n {
            let prev_ok = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
            let next = b[i + n.len()];
            if prev_ok && next == b'(' {
                return Some(i + 1);
            }
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_v4_pass() {
        for path in [
            "../examples/01_div_qr_exact_int.qnl",
            "../examples/02_exact_real_refine_e.qnl",
            "../examples/03_tensor_share_loop.qnl",
            "../examples/04_mod_pk_hensel.qnl",
            "../examples/05_crt_wrap_sat_audit.qnl",
            "../examples/06_bytes_host_io.qnl",
        ] {
            let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
            let res = check_qexpr(&text, DEFAULT_MAX_SOURCE_BYTES);
            assert!(res.is_ok(), "{path} failed: {:?}", res);
        }
    }

    #[test]
    fn rejects_ev_and_synonyms_and_bad_template() {
        let ev_bad = "QNL:SRC:1\n%0 : Int<32> = lit(1) [ev=Proved]\n";
        assert_eq!(
            check_qexpr(ev_bad, DEFAULT_MAX_SOURCE_BYTES)
                .unwrap_err()
                .message,
            "ForbiddenSourceEv"
        );
        let syn_bad = "QNL:SRC:1\n%0 : Int<32> = const(1)\n";
        assert!(check_qexpr(syn_bad, DEFAULT_MAX_SOURCE_BYTES)
            .unwrap_err()
            .message
            .starts_with("ForbiddenSynonym"));
        let tpl_bad = "QNL:SRC:1\n%0 : Int<32> = lit(1) [use=$missing]\n";
        assert!(check_qexpr(tpl_bad, DEFAULT_MAX_SOURCE_BYTES)
            .unwrap_err()
            .message
            .starts_with("UndefinedTemplate"));
    }

    #[test]
    fn rejects_duplicate_ssa_unbalanced_and_oversized() {
        let dup = "QNL:SRC:1\nfn $f() -> (Int<64>) {\n%x : Int<64> = lit(1)\n%x : Int<64> = lit(2)\nret(%x)\n}\n";
        assert!(check_qexpr(dup, DEFAULT_MAX_SOURCE_BYTES)
            .unwrap_err()
            .message
            .starts_with("DuplicateSsaBinding"));
        let unbal = "QNL:SRC:1\n%x : Int<64> = lit(1) [site=@(s0)\n";
        assert!(check_qexpr(unbal, DEFAULT_MAX_SOURCE_BYTES)
            .unwrap_err()
            .message
            .starts_with("UnclosedDelimiter"));
        assert!(check_qexpr("QNL:SRC:1\n", 4)
            .unwrap_err()
            .message
            .starts_with("SourceTooLarge"));
    }

    #[test]
    fn accepts_crlf_and_ignores_comments_and_strings() {
        let s = "QNL:SRC:1\r\n# ev=Proved const(1)\r\ntemplate $t [site=@(s0)]\r\nfn $f() -> (Int<64>) [why=\"ev=const(0)\"] {\r\n%x : Int<64> = lit(1) [use=$t]\r\nret(%x) [use=$t]\r\n}\r\n";
        let sum = check_qexpr(s, DEFAULT_MAX_SOURCE_BYTES).unwrap();
        assert_eq!(sum.templates, 1);
        assert_eq!(sum.fns, 1);
        assert_eq!(sum.bindings, 1);
        assert_eq!(sum.why_notes, 1);
    }
}
