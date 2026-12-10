//! T97: structural representation of the declared qtype surface
//! (`docs/qnlang.md` §4 `qtype`, §5.1). `QType` replaces the raw
//! `HashMap<String, String>` type maps while preserving the legacy semantics
//! exactly: parsing is total (`Unknown` on unrecognized syntax), resolution
//! chases `Q(type)` aliases with a visited-set cycle guard (including aliases
//! inside a `Contract` base), and `Contract` (`T![...]`) delegates its bound,
//! range, scalar, tuple, and array shape to the base qtype (T112).

use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QType {
    UInt { bits: u8 },
    Bool,
    Qm { lo: i64, hi: i64 },
    Qd { lo: i64, hi: i64, scale: i64 },
    Rat { num: i64, den: i64 },
    QLeaf { kappa: String, z: (i64, i64), q: (i64, i64), axis: String },
    Tuple(Vec<QType>),
    Array { elem: Box<QType>, cap: u64 },
    Table { key: Box<QType>, val: Box<QType>, cap: u64 },
    Blade { axes: u64, elem: Box<QType> },
    Qphy { unit: String, elem: Box<QType> },
    Sim { a: String, b: String },
    Alias(String),
    Contract { base: Box<QType>, items: Vec<String> },
    Unknown(String),
}

/// Split `s` on top-level `sep`, balancing `<>`, `()`, `[]`.
fn split_top(s: &str, sep: char) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    for (i, c) in s.char_indices() {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth -= 1,
            _ if c == sep && depth == 0 => {
                out.push(&s[start..i]);
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

/// The byte offset of a top-level `![` contract suffix, if any.
fn contract_pos(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let mut depth = 0i32;
    let mut i = 0usize;
    while i + 1 < b.len() {
        match b[i] {
            b'<' | b'(' | b'[' => depth += 1,
            b'>' | b')' | b']' => depth -= 1,
            b'!' if b[i + 1] == b'[' && depth == 0 => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

fn parse_pair(s: &str) -> Option<(i64, i64)> {
    let mut it = s.trim().split("..");
    let lo = it.next()?.trim().parse::<i64>().ok()?;
    let hi = it.next()?.trim().parse::<i64>().ok()?;
    Some((lo, hi))
}

fn bracket_body<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    s.strip_prefix(prefix)?.strip_suffix(']')
}

fn paren_arg(s: &str, prefix: &str) -> Option<String> {
    let rest = s.trim().strip_prefix(prefix)?.strip_suffix(')')?;
    Some(rest.trim().to_string())
}

impl QType {
    /// Total parse of one declared qtype surface. Unrecognized syntax is
    /// preserved verbatim as `Unknown`.
    pub fn parse(src: &str) -> QType {
        let t = src.trim();
        if t.is_empty() {
            return QType::Unknown(String::new());
        }
        if let Some(pos) = contract_pos(t) {
            let base = QType::parse(&t[..pos]);
            let inner = t[pos + 2..].strip_suffix(']').unwrap_or(&t[pos + 2..]);
            let items = split_top(inner, ',')
                .into_iter()
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect();
            return QType::Contract { base: Box::new(base), items };
        }
        if let Some(rest) = t.strip_prefix("Q(tuple)<").and_then(|x| x.strip_suffix('>')) {
            return QType::Tuple(split_top(rest, ',').into_iter().map(QType::parse).collect());
        }
        if let Some(rest) = t.strip_prefix("Q(array)<").and_then(|x| x.strip_suffix('>')) {
            let parts = split_top(rest, ',');
            if parts.len() == 2 {
                if let Some(cap) = paren_arg(parts[1], "cap(").and_then(|x| x.parse::<u64>().ok()) {
                    return QType::Array { elem: Box::new(QType::parse(parts[0])), cap };
                }
            }
            return QType::Unknown(t.to_string());
        }
        if let Some(rest) = t.strip_prefix("Q(table)<").and_then(|x| x.strip_suffix('>')) {
            let parts = split_top(rest, ',');
            if parts.len() == 3 {
                if let Some(cap) = paren_arg(parts[2], "cap(").and_then(|x| x.parse::<u64>().ok()) {
                    return QType::Table {
                        key: Box::new(QType::parse(parts[0])),
                        val: Box::new(QType::parse(parts[1])),
                        cap,
                    };
                }
            }
            return QType::Unknown(t.to_string());
        }
        if let Some(rest) = t.strip_prefix("Q(blade)<").and_then(|x| x.strip_suffix('>')) {
            let parts = split_top(rest, ',');
            if parts.len() == 2 {
                if let Some(axes) = paren_arg(parts[0], "axes(").and_then(|x| x.parse::<u64>().ok()) {
                    return QType::Blade { axes, elem: Box::new(QType::parse(parts[1])) };
                }
            }
            return QType::Unknown(t.to_string());
        }
        if let Some(rest) = t.strip_prefix("Qphy<").and_then(|x| x.strip_suffix('>')) {
            let parts = split_top(rest, ',');
            if parts.len() == 2 {
                return QType::Qphy {
                    unit: parts[0].trim().to_string(),
                    elem: Box::new(QType::parse(parts[1])),
                };
            }
            return QType::Unknown(t.to_string());
        }
        if let Some(rest) = t.strip_prefix("sim<").and_then(|x| x.strip_suffix('>')) {
            let parts = split_top(rest, ',');
            if parts.len() == 2 {
                return QType::Sim { a: parts[0].trim().to_string(), b: parts[1].trim().to_string() };
            }
            return QType::Unknown(t.to_string());
        }
        if let Some(rest) = t.strip_prefix("Qleaf<").and_then(|x| x.strip_suffix('>')) {
            let parts = split_top(rest, ',');
            if parts.len() == 4 {
                let kappa = paren_arg(parts[0], "kappa(");
                let z = bracket_body(parts[1].trim(), "z[").and_then(parse_pair);
                let q = bracket_body(parts[2].trim(), "q[").and_then(parse_pair);
                let axis = paren_arg(parts[3], "axis(");
                if let (Some(kappa), Some(z), Some(q), Some(axis)) = (kappa, z, q, axis) {
                    return QType::QLeaf { kappa, z, q, axis };
                }
            }
            return QType::Unknown(t.to_string());
        }
        if let Some(rest) = bracket_body(t, "Qm[") {
            if let Some((lo, hi)) = parse_pair(rest) {
                return QType::Qm { lo, hi };
            }
            return QType::Unknown(t.to_string());
        }
        if let Some(rest) = bracket_body(t, "Qd[") {
            let parts = split_top(rest, ',');
            if parts.len() == 2 {
                if let (Some((lo, hi)), Ok(scale)) = (parse_pair(parts[0]), parts[1].trim().parse::<i64>()) {
                    return QType::Qd { lo, hi, scale };
                }
            }
            return QType::Unknown(t.to_string());
        }
        if let Some(rest) = bracket_body(t, "rat[") {
            let parts = split_top(rest, ',');
            if parts.len() == 2 {
                if let (Ok(num), Ok(den)) = (parts[0].trim().parse::<i64>(), parts[1].trim().parse::<i64>()) {
                    return QType::Rat { num, den };
                }
            }
            return QType::Unknown(t.to_string());
        }
        match t {
            "u8" => return QType::UInt { bits: 8 },
            "u16" => return QType::UInt { bits: 16 },
            "u32" => return QType::UInt { bits: 32 },
            "u64" => return QType::UInt { bits: 64 },
            "bool" => return QType::Bool,
            _ => {}
        }
        if t.chars().all(|c| c.is_alphanumeric() || c == '_' || c == ':') {
            QType::Alias(t.to_string())
        } else {
            QType::Unknown(t.to_string())
        }
    }

    /// Chase `Q(type)` aliases through `env`. Deterministic and total: a
    /// visited set breaks cycles and an unresolved alias is returned as-is.
    pub fn resolve(&self, env: &HashMap<String, QType>) -> QType {
        let mut seen: HashSet<String> = HashSet::new();
        self.resolve_with_seen(env, &mut seen)
    }

    /// T112: one visited set is threaded through the whole resolution, so a
    /// cycle in an alias nested inside a contract suffix terminates exactly as
    /// a top-level cycle does.
    fn resolve_with_seen(&self, env: &HashMap<String, QType>, seen: &mut HashSet<String>) -> QType {
        match self {
            QType::Alias(name) => {
                if !seen.insert(name.clone()) {
                    return self.clone();
                }
                match env.get(name) {
                    Some(next) if next != self => next.resolve_with_seen(env, seen),
                    _ => self.clone(),
                }
            }
            QType::Contract { base, items } => QType::Contract {
                base: Box::new(base.resolve_with_seen(env, seen)),
                items: items.clone(),
            },
            _ => self.clone(),
        }
    }

    /// Declared INT_POS upper bound (`None` where no declared bound exists;
    /// a `Contract` suffix delegates to its base qtype under T112).
    pub fn bound_hi(&self) -> Option<u64> {
        match self {
            QType::UInt { bits: 8 } => Some(255),
            QType::UInt { bits: 16 } => Some(65535),
            QType::UInt { bits: 32 } => Some(u32::MAX as u64),
            QType::UInt { bits: 64 } => Some(u64::MAX),
            QType::Bool => Some(1),
            QType::Qm { hi, .. } => (*hi >= 0).then_some(*hi as u64),
            QType::Qd { hi, .. } => (*hi >= 0).then_some(*hi as u64),
            QType::Rat { num, .. } => (*num >= 0).then_some(*num as u64),
            // T112: a contract suffix no longer erases the base's declared
            // bound; it delegates exactly as `tuple_fields`/`array_parts` do.
            QType::Contract { base, .. } => base.bound_hi(),
            _ => None,
        }
    }

    /// Declared numeric range for a container element qtype (always
    /// non-negative lower bound, matching the legacy gate).
    pub fn range(&self) -> Option<(i128, i128)> {
        match self {
            QType::Qm { hi, .. } => Some((0, (*hi).max(0) as i128)),
            QType::UInt { bits: 8 } => Some((0, 255)),
            QType::UInt { bits: 16 } => Some((0, 65535)),
            QType::UInt { bits: 32 } => Some((0, u32::MAX as i128)),
            QType::UInt { bits: 64 } => Some((0, u64::MAX as i128)),
            QType::Bool => Some((0, 1)),
            QType::Contract { base, .. } => base.range(),
            _ => None,
        }
    }

    /// Declared field qtypes of a `Q(tuple)<...>` (after alias resolution by
    /// the caller); nested tuples count as one field.
    pub fn tuple_fields(&self) -> Option<Vec<QType>> {
        match self {
            QType::Tuple(fs) => Some(fs.clone()),
            // Legacy: `strip_prefix("Q(tuple)<")` ignores a trailing contract.
            QType::Contract { base, .. } => base.tuple_fields(),
            _ => None,
        }
    }

    /// Declared `(elem, cap(N))` of a `Q(array)<...>`.
    pub fn array_parts(&self) -> Option<(QType, u64)> {
        match self {
            QType::Array { elem, cap } => Some(((*elem.clone()), *cap)),
            // Legacy: `strip_prefix("Q(array)<")` ignores a trailing contract.
            QType::Contract { base, .. } => base.array_parts(),
            _ => None,
        }
    }

    /// Declared `(key, val, cap(N))` of a `Q(table)<...>`.
    pub fn table_parts(&self) -> Option<(QType, QType, u64)> {
        match self {
            QType::Table { key, val, cap } => Some(((*key.clone()), (*val.clone()), *cap)),
            QType::Contract { base, .. } => base.table_parts(),
            _ => None,
        }
    }

    /// Statically known scalar qtype (arrays/tables/tuples excluded).
    pub fn is_known_scalar(&self) -> bool {
        match self {
            QType::Contract { base, .. } => base.is_known_scalar(),
            _ => matches!(
                self,
                QType::UInt { .. }
                    | QType::Bool
                    | QType::Qm { .. }
                    | QType::Qd { .. }
                    | QType::Rat { .. }
                    | QType::QLeaf { .. }
                    | QType::Qphy { .. }
                    | QType::Sim { .. }
                    | QType::Blade { .. }
            ),
        }
    }
}
