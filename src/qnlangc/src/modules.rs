//! Multi-file `Module` / `Library` linking for `Q(use)` content-addressed
//! imports. Strictly stdlib; no external crates. A `Q(use)` names a pure
//! `Library` `.qnl` file with an exact `@ sha-256:<hex64>` pin.

use crate::ast::*;
use crate::diag::{Diag, Span};
use crate::parser;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

fn diag_span(code: &str, span: Span, short: &str, expected: &str, actual: &str, remedy: &str) -> Diag {
    Diag::new(code, span, short, expected, actual, remedy)
}

fn full_sha256_hex(data: &[u8]) -> String {
    crate::sha256::hex(&crate::sha256::sha256(data))
}

/// Load a root module and recursively resolve `Q(use)` imports.
pub fn load_program(root: &Path) -> Result<Program, Diag> {
    let mut ctx = LoadCtx { stack: Vec::new(), loaded: HashMap::new() };
    load(root, &mut ctx, Span::default())
}

struct LoadCtx {
    stack: Vec<PathBuf>,
    /// (canonical path, sha-256 hex) -> (alias chosen at first load, resolved
    /// DCC profile). A diamond dependency is linked once; later importers are
    /// rewritten to that alias and attenuated by the cached profile.
    loaded: HashMap<(PathBuf, String), (String, crate::dcc::DccProfile)>,
}

fn remap_alias(n: &Node, from: &str, to: &str) -> Node {
    let mut n = n.clone();
    let prefix = format!("{}::", from);
    if let NodeKind::Ident(s) = &mut n.kind {
        if let Some(rest) = s.strip_prefix(&prefix) {
            *s = format!("{}::{}", to, rest);
        }
    }
    n
}

/// Tier-1 `I_Sec`: a `Q(use)` path is a normalized relative POSIX-style path.
/// Subdirectories are admitted (`sub/lib.qnl`); traversal, absolute paths,
/// Windows drive prefixes, backslashes and empty/`.` segments are not.
pub fn safe_rel_path(path: &str) -> bool {
    if path.is_empty() || path.starts_with('/') || path.contains('\\') {
        return false;
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        return false;
    }
    path.split('/')
        .all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

fn load(path: &Path, ctx: &mut LoadCtx, span: Span) -> Result<Program, Diag> {
    let raw = std::fs::read(path).map_err(|_| {
        diag_span("E_DIGEST_MISMATCH", span, "cannot read module", "readable .qnl file", &path.display().to_string(), "check the Q(use) path")
    })?;
    let text = String::from_utf8(raw.clone()).map_err(|_| {
        diag_span("E_DIGEST_MISMATCH", span, "module is not UTF-8", "UTF-8 source", &path.display().to_string(), "save the module as UTF-8")
    })?;
    let mut prog = parser::parse_source(&text)?;
    let canon = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    if ctx.stack.iter().any(|p| *p == canon) {
        return Err(diag_span("E_CYCLIC_IMPORT", span, "cyclic import detected", "acyclic module DAG", &path.display().to_string(), "remove the import cycle"));
    }
    ctx.stack.push(canon);

    let uses: Vec<(String, String, String, Span)> = prog
        .headers
        .iter()
        .filter_map(|h| match &h.kind {
            HeaderKind::Use { alias, path, digest } => Some((alias.clone(), path.clone(), digest.clone(), h.span)),
            _ => None,
        })
        .collect();
    let root_domains = domains_of(&prog);
    // T94: monotonic attenuation P_eff = P_inner ⊓ P_ctx over this module and
    // every transitive Q(use) import (may_emit stays the module root's).
    let own_ident = crate::dcc::dcc_ident(&prog).map(|s| s.to_string());
    let mut eff = crate::dcc::profile_of(&prog).unwrap_or_default();
    let mut imported: Vec<TopDecl> = Vec::new();
    let mut extra: Vec<Node> = Vec::new();
    let mut seen_aliases: HashSet<String> = HashSet::new();
    // T107: imported libraries already gate-checked under their own profile,
    // retained for the post-attenuation re-check under `P_eff = P_root ◁ P_lib`.
    let mut recheck: Vec<(Program, String, Span)> = Vec::new();
    for (alias, relpath, digest, span) in uses {
        if !seen_aliases.insert(alias.clone()) {
            return Err(diag_span(
                "E_NAMESPACE_COLLISION", span, "duplicate Q(use) alias",
                "a fresh alias per import", &alias,
                "give each import a distinct alias",
            ));
        }
        if !safe_rel_path(&relpath) {
            return Err(diag_span(
                "E_UNSAFE_IMPORT_PATH", span, "unsafe Q(use) path",
                "a normalized relative path with no traversal", &relpath,
                "use a relative path such as sub/lib.qnl",
            ));
        }
        let import_path = path.parent().unwrap_or_else(|| Path::new(".")).join(&relpath);
        // Static acyclicity over imports is checked before any digest check.
        let imp_canon = import_path.canonicalize().unwrap_or_else(|_| import_path.clone());
        if ctx.stack.iter().any(|p| *p == imp_canon) {
            return Err(diag_span(
                "E_CYCLIC_IMPORT", span, "cyclic import detected",
                "acyclic module DAG", &import_path.display().to_string(), "remove the import cycle",
            ));
        }
        let imp_raw = std::fs::read(&import_path).map_err(|_| {
            diag_span("E_DIGEST_MISMATCH", span, "cannot read imported module", "readable imported .qnl", &import_path.display().to_string(), "check the Q(use) path")
        })?;
        let actual = full_sha256_hex(&imp_raw);
        if actual.to_lowercase() != digest.to_lowercase() {
            return Err(diag_span(
                "E_DIGEST_MISMATCH", span, "imported module digest mismatch",
                &format!("sha-256:{}", digest.to_lowercase()),
                &format!("sha-256:{}", actual),
                "pin the exact imported file digest; no silent substitution is allowed",
            ));
        }
        let key = (imp_canon.clone(), actual.to_lowercase());
        if let Some((canonical_alias, cached_prof)) = ctx.loaded.get(&key).cloned() {
            // Diamond dependency: already linked under the first alias.
            // Rewrite this importer's references to that alias and skip the
            // second merge so tops and key-9 callees stay singular.
            eff = crate::dcc::attenuate(&eff, &cached_prof);
            if canonical_alias != alias {
                for node in prog.arena.iter_mut() {
                    *node = remap_alias(node, &alias, &canonical_alias);
                }
            }
            continue;
        }
        let lib = load(&import_path, ctx, span)?;
        let lib_prof = crate::dcc::profile_of(&lib).unwrap_or_default();
        eff = crate::dcc::attenuate(&eff, &lib_prof);
        if !is_pure_library(&lib) {
            return Err(diag_span(
                "E_IMPURE_LIBRARY_IMPORT", span, "imported module is not a pure Library",
                "no top-level statements / side effects; zero top-level emit",
                &import_path.display().to_string(),
                "import only pure Libraries; move top-level statements out",
            ));
        }
        if !domain_ok(&domains_of(&lib), &root_domains) {
            return Err(diag_span(
                "E_MODAL_OR_DOMAIN_LEAK", span, "imported module domain not a sub-domain",
                &format!("subset of {:?}", root_domains),
                &format!("{:?}", domains_of(&lib)),
                "match the importer's Q(domain) or import a compatible module",
            ));
        }
        // Run the Checker on every imported module before linking.
        let lib_src = String::from_utf8(imp_raw.clone()).unwrap_or_default();
        let gate_diags = crate::gates::check(&lib, &lib_src);
        if !gate_diags.is_empty() {
            return Err(gate_diags.into_iter().next().unwrap());
        }
        recheck.push((lib.clone(), lib_src.clone(), span));
        ctx.loaded.insert(key, (alias.clone(), lib_prof.clone()));
        // Merge the imported arena under a fresh node-id offset so child
        // references remain valid in the combined program.
        let base = prog.arena.len() + extra.len();
        // Names callable inside this library; intra-library references are
        // qualified under the import alias so `alias::name` resolution holds.
        let siblings: Vec<String> = lib.tops.iter().filter_map(top_callable_name).collect();
        for n in &lib.arena {
            let n = rename_node(n, &alias, &siblings);
            extra.push(shift_node(&n, base));
        }
        for t in &lib.tops {
            let mut t = rename_top(t, &alias);
            shift_top(&mut t, base);
            imported.push(t);
        }
    }
    ctx.stack.pop();
    prog.arena.extend(extra);
    prog.tops.extend(imported);
    // T94: surface the attenuated effective profile on the in-memory header so
    // the downstream gates/lowering see P_eff (source text is never rewritten).
    // The baseline stays `d`; only a strict/pure attenuation rewrites it.
    if let Some(own) = own_ident {
        let own_prof = crate::dcc::for_ident(&own).unwrap_or_default();
        let canon = if eff != own_prof {
            match crate::dcc::canonical_ident(&eff) {
                Some(canon) => {
                    crate::dcc::set_profile(&mut prog, canon);
                    Some(canon)
                }
                None => {
                    // Fail closed: an unclosed meet is a grounding violation,
                    // never an escalation to the baseline `d`.
                    let dcc_span = prog.headers.iter().find_map(|h| match &h.kind {
                        HeaderKind::Dcc(_) => Some(h.span),
                        _ => None,
                    }).unwrap_or_default();
                    return Err(diag_span(
                        "E_GROUNDING_VIOLATION", dcc_span,
                        "unclosed DCC profile meet",
                        "a registered profile",
                        &format!("{:?}", eff),
                        "extend the DCC registry in docs/dcc_profile.md",
                    ));
                }
            }
        } else {
            crate::dcc::canonical_ident(&eff)
        };
        // T107: the pre-link checks above ran under each library's own
        // `Q(dcc)` profile. After attenuation the merged program is governed
        // by `P_eff = P_root ◁ P_lib`, so every imported declaration must
        // satisfy `P_eff` as well -- `![may_emit(...)]`, `emit`, `Q(halt_with)`
        // (Gate 8/13) and the `S_max`/`C_max`/`F_max` ceilings (Gate 14).
        // Re-checking the library against a rewritten header reuses the exact
        // gate machinery the root is checked with; violations are static and
        // never deferred to the QnIR gateway. For `d ◁ d` (e.g. `cbor.qnl`)
        // this is the identity re-check and passes as before.
        if let Some(canon) = canon {
            for (mut lib, lib_src, _span) in recheck {
                crate::dcc::set_profile(&mut lib, canon);
                if let Some(d) = crate::gates::check(&lib, &lib_src).into_iter().next() {
                    return Err(d);
                }
            }
        }
    }
    Ok(prog)
}

fn domains_of(p: &Program) -> Vec<String> {
    let mut out = Vec::new();
    for h in &p.headers {
        if let HeaderKind::Domain(v) = &h.kind {
            out.extend(v.clone());
        }
    }
    out
}

fn domain_ok(imported: &[String], root: &[String]) -> bool {
    if root.is_empty() || imported.is_empty() {
        return true;
    }
    imported.iter().all(|d| root.iter().any(|r| r == d))
}

fn is_pure_library(p: &Program) -> bool {
    !p.tops.iter().any(|t| match &t.kind {
        TopKind::Conjecture { name, .. } if name.starts_with("$stmt") => true,
        _ => false,
    })
}

fn shift_top(t: &mut TopDecl, base: usize) {
    match &mut t.kind {
        TopKind::Pattern { body, .. } => *body += base,
        TopKind::Workflow { body, .. } => *body += base,
        TopKind::Falsify { body, .. } => *body += base,
        TopKind::Conjecture { body, .. } => *body += base,
        _ => {}
    }
}

fn shift_node(n: &Node, base: usize) -> Node {
    let mut n = n.clone();
    shift_kind(&mut n.kind, base);
    n
}

fn shift_kind(k: &mut NodeKind, base: usize) {
    match k {
        NodeKind::Tuple(xs) => { for x in xs { *x += base; } }
        NodeKind::Call { args, .. } => { for x in args { *x += base; } }
        NodeKind::Split { scrut, t, f } => { *scrut += base; *t += base; *f += base; }
        NodeKind::If { cond, t, f } => { *cond += base; *t += base; *f += base; }
        NodeKind::Break { value } => { if let Some(v) = value { *v += base; } }
        NodeKind::Match { scrut, arms } => { *scrut += base; for (_, a) in arms { *a += base; } }
        NodeKind::Fold { seq, over, init, body, .. } => { *seq += base; *over += base; *init += base; *body += base; }
        NodeKind::Loop { body, .. } => *body += base,
        NodeKind::Load { tbl, key, or_else, .. } => {
            *tbl += base; *key += base;
            if let Some(o) = or_else { *o += base; }
        }
        NodeKind::Binary { lhs, rhs, .. } => { *lhs += base; *rhs += base; }
        NodeKind::Range { lo, hi, .. } => { *lo += base; *hi += base; }
        NodeKind::Bind { value, .. } => *value += base,
        NodeKind::Postfix { base: b, .. } => *b += base,
        NodeKind::Block { stmts, tail } => { for s in stmts { *s += base; } if let Some(t) = tail { *t += base; } }
        _ => {}
    }
}

fn top_callable_name(t: &TopDecl) -> Option<String> {
    match &t.kind {
        TopKind::Pattern { name, .. } | TopKind::Workflow { name, .. } | TopKind::Falsify { name, .. } => Some(name.clone()),
        _ => None,
    }
}

fn rename_node(n: &Node, alias: &str, siblings: &[String]) -> Node {
    let mut n = n.clone();
    if let NodeKind::Ident(s) = &mut n.kind {
        // Transitive `alias::name` references are already resolved.
        if !s.contains("::") && siblings.iter().any(|x| x == s) {
            *s = format!("{}::{}", alias, s);
        }
    }
    n
}

fn rename_top(t: &TopDecl, alias: &str) -> TopDecl {
    let mut t = t.clone();
    // Transitive imports are already qualified (`s1::f`); re-qualifying them
    // at each parent would orphan their call sites.
    let qualify = |n: &str| if n.contains("::") { n.to_string() } else { format!("{}::{}", alias, n) };
    match &mut t.kind {
        TopKind::Pattern { name, .. } => *name = qualify(name),
        TopKind::Workflow { name, .. } => *name = qualify(name),
        TopKind::Falsify { name, .. } => *name = qualify(name),
        _ => {}
    }
    t
}
