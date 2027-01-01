//! Hash-pinned module `import` resolver, `cap_grant` attenuation, cycle detection,
//! and `QNL:PKG:1` lockfile validator (Spec 15 v1). Zero external crates, zero unsafe code.

use std::collections::{BTreeSet, HashMap};
use std::path::{Component, Path};

use crate::receipt::{sha3_256, to_hex};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleError {
    BadSyntax(&'static str),
    PathEscape(String),
    UnsupportedAlg(String),
    ImportDigestMismatch { path: String, expected: String, actual: String },
    CapabilityDenied { module: String, cap: String },
    CyclicImport(String),
    FloatingVersion(String),
    BadLockHeader,
    MissingLockField(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportDecl {
    pub alias: String,
    pub path: String,
    pub alg: String,
    pub digest_hex: String,
    pub cap_grant: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockEntry {
    pub pkg_id: String,
    pub exact_version: String,
    pub source: String,
    pub alg_id: String,
    pub digest_hex: String,
    pub license_lineage: String,
    pub parent_url: String,
}

fn validate_rel_path(path: &str) -> Result<(), ModuleError> {
    if path.is_empty() || path.contains(':') {
        return Err(ModuleError::PathEscape(path.to_string()));
    }
    let p = Path::new(path);
    if p.is_absolute() {
        return Err(ModuleError::PathEscape(path.to_string()));
    }
    for comp in p.components() {
        if matches!(comp, Component::ParentDir | Component::RootDir | Component::Prefix(_)) {
            return Err(ModuleError::PathEscape(path.to_string()));
        }
    }
    Ok(())
}

fn extract_attr<'a>(card: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("{key}=");
    let start = card.find(&pat)? + pat.len();
    let rest = &card[start..];
    if let Some(after) = rest.strip_prefix('(') {
        let end = after.find(')')?;
        return Some(&after[..end]);
    }
    let end = rest
        .find(|c: char| c == ',' || c == ']')
        .unwrap_or(rest.len());
    Some(rest[..end].trim())
}

pub fn parse_import_line(line: &str) -> Result<ImportDecl, ModuleError> {
    let rest = line
        .trim()
        .strip_prefix("import $")
        .ok_or(ModuleError::BadSyntax("expected import $alias"))?;
    let (alias, rhs) = rest
        .split_once('=')
        .ok_or(ModuleError::BadSyntax("expected '='"))?;
    let alias = alias.trim();
    if alias.is_empty() || !alias.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(ModuleError::BadSyntax("invalid alias"));
    }
    let rhs = rhs.trim();
    let after_q = rhs
        .strip_prefix('"')
        .ok_or(ModuleError::BadSyntax("expected quoted path"))?;
    let (path, tail) = after_q
        .split_once('"')
        .ok_or(ModuleError::BadSyntax("unterminated path"))?;
    validate_rel_path(path)?;

    let card = tail.trim();
    if !card.starts_with('[') || !card.ends_with(']') {
        return Err(ModuleError::BadSyntax("expected [...] import card"));
    }
    let alg = extract_attr(card, "alg")
        .ok_or(ModuleError::BadSyntax("missing alg="))?
        .to_string();
    if alg != "sha3-256" {
        return Err(ModuleError::UnsupportedAlg(alg));
    }
    let digest_raw = extract_attr(card, "digest")
        .ok_or(ModuleError::BadSyntax("missing digest="))?;
    let digest_hex = digest_raw
        .strip_prefix("0x")
        .unwrap_or(digest_raw)
        .to_ascii_lowercase();
    if digest_hex.len() != 64 || !digest_hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ModuleError::BadSyntax("sha3-256 digest must be 64 hex chars"));
    }
    let cap_raw = extract_attr(card, "cap_grant")
        .ok_or(ModuleError::BadSyntax("missing cap_grant="))?;
    let mut cap_grant = BTreeSet::new();
    for c in cap_raw.split(',') {
        let ct = c.trim();
        if !ct.is_empty() && ct != "none" {
            cap_grant.insert(ct.to_string());
        }
    }
    Ok(ImportDecl {
        alias: alias.to_string(),
        path: path.to_string(),
        alg,
        digest_hex,
        cap_grant,
    })
}

pub fn parse_imports(src: &str) -> Result<Vec<ImportDecl>, ModuleError> {
    let mut out = Vec::new();
    for line in src.lines() {
        let t = line.trim();
        if t.starts_with("import $") {
            out.push(parse_import_line(t)?);
        }
    }
    Ok(out)
}

pub fn extract_module_caps(src: &str) -> BTreeSet<String> {
    let mut caps = BTreeSet::new();
    for line in src.lines() {
        // Strip `#` comments outside string literals and blank out `"..."` string contents
        // so `why="cap=priv"` or `lit("a#b")` cannot spoof or hide declared `cap=` tokens.
        let mut scrubbed = String::with_capacity(line.len());
        let mut in_str = false;
        let mut escaped = false;
        for ch in line.chars() {
            if in_str {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    in_str = false;
                    scrubbed.push('"');
                }
            } else if ch == '#' {
                break;
            } else if ch == '"' {
                in_str = true;
                scrubbed.push('"');
            } else {
                scrubbed.push(ch);
            }
        }
        let mut rest = scrubbed.as_str();
        while let Some(pos) = rest.find("cap=") {
            let prev_ok = pos == 0
                || !matches!(
                    rest.as_bytes()[pos - 1],
                    b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_'
                );
            let after = &rest[pos + 4..];
            let end = after
                .find(|c: char| c == ',' || c == ']')
                .unwrap_or(after.len());
            if prev_ok {
                for c in after[..end]
                    .split('|')
                    .map(|x| x.trim())
                    .filter(|x| !x.is_empty() && *x != "none")
                {
                    caps.insert(c.to_string());
                }
            }
            rest = &after[end..];
        }
    }
    caps
}

pub fn verify_import_bytes(
    decl: &ImportDecl,
    module_src: &str,
    profile_caps: &BTreeSet<String>,
) -> Result<BTreeSet<String>, ModuleError> {
    let actual = to_hex(&sha3_256(module_src.as_bytes()));
    if actual != decl.digest_hex {
        return Err(ModuleError::ImportDigestMismatch {
            path: decl.path.clone(),
            expected: decl.digest_hex.clone(),
            actual,
        });
    }
    let eff_caps: BTreeSet<String> = decl
        .cap_grant
        .intersection(profile_caps)
        .cloned()
        .collect();

    // Verify no declared cap= (including `|`-separated sets, ignoring `#` comments) exceeds eff_caps.
    for cap_name in extract_module_caps(module_src) {
        if !eff_caps.contains(&cap_name) {
            return Err(ModuleError::CapabilityDenied {
                module: decl.path.clone(),
                cap: cap_name,
            });
        }
    }
    Ok(eff_caps)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VisitState {
    Visiting,
    Visited,
}

pub fn check_acyclic(
    root: &str,
    graph: &HashMap<String, Vec<String>>,
) -> Result<Vec<String>, ModuleError> {
    fn dfs(
        node: &str,
        graph: &HashMap<String, Vec<String>>,
        state: &mut HashMap<String, VisitState>,
        order: &mut Vec<String>,
    ) -> Result<(), ModuleError> {
        match state.get(node).copied() {
            Some(VisitState::Visited) => return Ok(()),
            Some(VisitState::Visiting) => return Err(ModuleError::CyclicImport(node.to_string())),
            None => {}
        }
        state.insert(node.to_string(), VisitState::Visiting);
        if let Some(deps) = graph.get(node) {
            for d in deps {
                dfs(d, graph, state, order)?;
            }
        }
        state.insert(node.to_string(), VisitState::Visited);
        order.push(node.to_string());
        Ok(())
    }

    let mut state = HashMap::new();
    let mut order = Vec::new();
    dfs(root, graph, &mut state, &mut order)?;
    Ok(order)
}

fn is_exact_semver(ver: &str) -> bool {
    let mut parts = ver.split('.');
    let Some(a) = parts.next() else { return false; };
    let Some(b) = parts.next() else { return false; };
    let Some(c) = parts.next() else { return false; };
    if parts.next().is_some() {
        return false;
    }
    [a, b, c]
        .iter()
        .all(|p| !p.is_empty() && p.bytes().all(|ch| ch.is_ascii_digit()))
}

pub fn parse_pkg_lock(text: &str) -> Result<Vec<LockEntry>, ModuleError> {
    let first_nl = text.find('\n').ok_or(ModuleError::BadLockHeader)?;
    let hdr = text[..first_nl].trim_end_matches('\r');
    if hdr != "QNL:PKG:1" && !hdr.starts_with("QNL:PKG:1 ") {
        return Err(ModuleError::BadLockHeader);
    }
    let body = &text[first_nl + 1..];
    let mut out = Vec::new();
    for line in body.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let get = |k: &str| -> Result<String, ModuleError> {
            let pat = format!("{k}=");
            let start = t
                .find(&pat)
                .ok_or(ModuleError::MissingLockField("missing lock field"))?
                + pat.len();
            let rest = &t[start..];
            let end = rest.find(' ').unwrap_or(rest.len());
            let val = &rest[..end];
            if val.is_empty() {
                return Err(ModuleError::MissingLockField("empty lock field"));
            }
            Ok(val.to_string())
        };
        let ver = get("version")?;
        if !is_exact_semver(&ver) {
            return Err(ModuleError::FloatingVersion(ver));
        }
        let alg_id = get("alg_id")?;
        if alg_id != "sha3-256" {
            return Err(ModuleError::UnsupportedAlg(alg_id));
        }
        let dig_raw = get("digest")?;
        let digest_hex = dig_raw
            .strip_prefix("0x")
            .unwrap_or(&dig_raw)
            .to_ascii_lowercase();
        if digest_hex.len() != 64 || !digest_hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ModuleError::BadSyntax("lock digest must be 64 hex chars"));
        }
        let source = get("source")?;
        validate_rel_path(&source)?;
        out.push(LockEntry {
            pkg_id: get("pkg_id")?,
            exact_version: ver,
            source,
            alg_id,
            digest_hex,
            license_lineage: get("license_lineage")?,
            parent_url: get("parent_url")?,
        });
    }
    Ok(out)
}

pub fn verify_imports_against_lock(
    imports: &[ImportDecl],
    lock_entries: &[LockEntry],
) -> Result<(), ModuleError> {
    for decl in imports {
        let Some(entry) = lock_entries.iter().find(|e| e.source == decl.path) else {
            return Err(ModuleError::MissingLockField("import missing from lockfile"));
        };
        if entry.alg_id != decl.alg {
            return Err(ModuleError::UnsupportedAlg(entry.alg_id.clone()));
        }
        if entry.digest_hex != decl.digest_hex {
            return Err(ModuleError::ImportDigestMismatch {
                path: decl.path.clone(),
                expected: entry.digest_hex.clone(),
                actual: decl.digest_hex.clone(),
            });
        }
    }
    Ok(())
}

pub fn run_module_demo() -> Result<String, ModuleError> {
    let reals_src = "QNL:SRC:1\nexport fn $zero() -> (Int<64>) [site=@(s0), cap=none, fuel=(1,1,1,0,64,0)] {\n%z : Int<64> = lit(0) [site=@(s0), cap=none, fuel=(1,1,1,0,64,0)]\nret(%z) [site=@(s0), cap=none, fuel=(1,1,1,0,64,0)]\n}\n";
    let dig = to_hex(&sha3_256(reals_src.as_bytes()));
    let line = format!(
        "import $reals = \"lib/reals.qnl\" [alg=sha3-256, digest=0x{dig}, cap_grant=(none)]"
    );
    let decl = parse_import_line(&line)?;
    let prof_caps: BTreeSet<String> = ["share".to_string()].into_iter().collect();
    let eff = verify_import_bytes(&decl, reals_src, &prof_caps)?;

    let mut g = HashMap::new();
    g.insert("main.qnl".to_string(), vec!["lib/reals.qnl".to_string()]);
    g.insert("lib/reals.qnl".to_string(), vec![]);
    let order = check_acyclic("main.qnl", &g)?;

    let lock = format!(
        "QNL:PKG:1\npkg_id=reals version=0.1.0 source=lib/reals.qnl alg_id=sha3-256 digest=0x{dig} license_lineage=CDQN-Scale-Draft parent_url=https://github.com/cdqn5249/cdqn\n"
    );
    let entries = parse_pkg_lock(&lock)?;
    Ok(format!(
        "OK module_demo: alias=${} eff_caps={} topo_order=[{}] lock_pkgs={} digest=0x{}",
        decl.alias,
        eff.len(),
        order.join(" -> "),
        entries.len(),
        &dig[..16]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal_and_digest_mismatch() {
        let bad_path = "import $x = \"../secret.qnl\" [alg=sha3-256, digest=0x00, cap_grant=(none)]";
        assert!(matches!(
            parse_import_line(bad_path),
            Err(ModuleError::PathEscape(_))
        ));

        let ok_line = format!(
            "import $m = \"lib/m.qnl\" [alg=sha3-256, digest=0x{}, cap_grant=(none)]",
            "0".repeat(64)
        );
        let decl = parse_import_line(&ok_line).unwrap();
        assert!(matches!(
            verify_import_bytes(&decl, "QNL:SRC:1\n", &BTreeSet::new()),
            Err(ModuleError::ImportDigestMismatch { .. })
        ));
    }

    #[test]
    fn cap_grant_attenuates_and_denies_priv() {
        let bad_mod = "QNL:SRC:1\nfn $p() -> (Int<64>) [cap=priv] {\n}\n";
        let dig = to_hex(&sha3_256(bad_mod.as_bytes()));
        let line = format!(
            "import $bad = \"lib/bad.qnl\" [alg=sha3-256, digest=0x{dig}, cap_grant=(none)]"
        );
        let decl = parse_import_line(&line).unwrap();
        let prof_caps: BTreeSet<String> = ["priv".to_string()].into_iter().collect();
        assert_eq!(
            verify_import_bytes(&decl, bad_mod, &prof_caps),
            Err(ModuleError::CapabilityDenied {
                module: "lib/bad.qnl".into(),
                cap: "priv".into()
            })
        );
    }

    #[test]
    fn detects_cyclic_imports_and_floating_lock_versions() {
        let mut g = HashMap::new();
        g.insert("a.qnl".into(), vec!["b.qnl".into()]);
        g.insert("b.qnl".into(), vec!["a.qnl".into()]);
        assert_eq!(
            check_acyclic("a.qnl", &g),
            Err(ModuleError::CyclicImport("a.qnl".into()))
        );

        let bad_lock = "QNL:PKG:1\npkg_id=x version=^1.0.0 source=x.qnl alg_id=sha3-256 digest=0x00 license_lineage=CDQN parent_url=https://github.com/cdqn5249/cdqn\n";
        assert_eq!(
            parse_pkg_lock(bad_lock),
            Err(ModuleError::FloatingVersion("^1.0.0".into()))
        );
    }

    #[test]
    fn handles_pipe_caps_inline_comments_and_rejects_short_digest() {
        let short = "import $a = \"lib/a.qnl\" [alg=sha3-256, digest=0xabcd, cap_grant=(none)]";
        assert_eq!(
            parse_import_line(short),
            Err(ModuleError::BadSyntax("sha3-256 digest must be 64 hex chars"))
        );

        let mod_src = "QNL:SRC:1 # cap=priv ignored\nfn $f() -> (Int<64>) [cap=fs_ro|stdio] {\n}\n";
        let dig = to_hex(&sha3_256(mod_src.as_bytes()));
        let line_ok = format!(
            "import $m = \"lib/m.qnl\" [alg=sha3-256, digest=0x{dig}, cap_grant=(fs_ro, stdio)]"
        );
        let decl = parse_import_line(&line_ok).unwrap();
        let prof_ok: BTreeSet<String> = ["fs_ro", "stdio"].into_iter().map(String::from).collect();
        assert_eq!(verify_import_bytes(&decl, mod_src, &prof_ok).unwrap(), prof_ok);

        let prof_missing: BTreeSet<String> = ["fs_ro"].into_iter().map(String::from).collect();
        assert_eq!(
            verify_import_bytes(&decl, mod_src, &prof_missing),
            Err(ModuleError::CapabilityDenied {
                module: "lib/m.qnl".into(),
                cap: "stdio".into()
            })
        );
    }

    #[test]
    fn m30b_lockfile_strict_semver_digest_and_import_binding() {
        let dig = "a".repeat(64);
        let good = format!(
            "QNL:PKG:1 alg=sha3-256 sig=00\npkg_id=m version=1.2.3 source=lib/m.qnl alg_id=sha3-256 digest=0x{dig} license_lineage=CDQN parent_url=https://github.com/cdqn5249/cdqn\n"
        );
        let entries = parse_pkg_lock(&good).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].digest_hex, dig);

        let decl_ok = parse_import_line(&format!(
            "import $m = \"lib/m.qnl\" [alg=sha3-256, digest=0x{dig}, cap_grant=(none)]"
        ))
        .unwrap();
        assert!(verify_imports_against_lock(&[decl_ok], &entries).is_ok());

        let bad_dig = "b".repeat(64);
        let decl_mismatch = parse_import_line(&format!(
            "import $m = \"lib/m.qnl\" [alg=sha3-256, digest=0x{bad_dig}, cap_grant=(none)]"
        ))
        .unwrap();
        assert!(matches!(
            verify_imports_against_lock(&[decl_mismatch], &entries),
            Err(ModuleError::ImportDigestMismatch { .. })
        ));

        let bad_ver = good.replace("version=1.2.3", "version=1.2.3-rc1");
        assert_eq!(
            parse_pkg_lock(&bad_ver),
            Err(ModuleError::FloatingVersion("1.2.3-rc1".into()))
        );

        let short_dig = good.replace(&dig, "abcd");
        assert_eq!(
            parse_pkg_lock(&short_dig),
            Err(ModuleError::BadSyntax("lock digest must be 64 hex chars"))
        );
    }

    #[test]
    fn m33_extract_module_caps_handles_spaces_strings_and_hashes() {
        let src = "\
QNL:SRC:1
template $t [site=@(s0), cap= fs_rw, why=\"cap=priv # ignored\"]
fn $f() -> (Int<64>) [site=@(s0), cap=none | share] { # cap=dma ignored
  %x : Bytes<16> = lit(\"a#b\") [use=$t, cap= fs_ro]
  ret(%x) [use=$t]
}
";
        let caps = extract_module_caps(src);
        let want: BTreeSet<String> = ["fs_rw", "share", "fs_ro"]
            .into_iter()
            .map(String::from)
            .collect();
        assert_eq!(caps, want);
    }
}
