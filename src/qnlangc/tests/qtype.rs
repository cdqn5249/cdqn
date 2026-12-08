//! T97: structural `QType` equivalence against the legacy string-based
//! resolution. The legacy formulas are reproduced here as the oracle; the
//! new implementation must agree on every qtype form used by fixtures/specs,
//! nested tuples/arrays, alias chains/cycles, `Contract` suffixes, negative
//! `Qd` bounds and `Unknown` fallbacks.

use qnlangc::qtype::QType;
use qnlangc::{gates, parser};
use std::collections::HashMap;

fn env_q(pairs: &[(&str, &str)]) -> HashMap<String, QType> {
    pairs.iter().map(|(k, v)| (k.to_string(), QType::parse(v))).collect()
}
fn env_s(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

// ------------------------------- legacy oracle (pre-T97 formulas) -------------
fn legacy_resolve(types: &HashMap<String, String>, ty: &str) -> String {
    let mut cur = ty.trim().to_string();
    for _ in 0..32 {
        match types.get(&cur) {
            Some(next) if next.trim() != cur => cur = next.trim().to_string(),
            _ => break,
        }
    }
    cur
}
fn legacy_tuple_fields(types: &HashMap<String, String>, ty: &str) -> Option<Vec<String>> {
    let rt = legacy_resolve(types, ty);
    let rest = rt.trim().strip_prefix("Q(tuple)<")?;
    let mut depth = 0i32;
    let mut end = None;
    let mut fields = Vec::new();
    let mut start = 0usize;
    for (i, c) in rest.char_indices() {
        match c {
            '<' | '(' => depth += 1,
            '>' | ')' => {
                if depth == 0 { end = Some(i); break; }
                depth -= 1;
            }
            ',' if depth == 0 => { fields.push(rest[start..i].trim().to_string()); start = i + 1; }
            _ => {}
        }
    }
    let end = end?;
    if rest[start..end].trim().is_empty() { return None; }
    fields.push(rest[start..end].trim().to_string());
    Some(fields)
}
fn legacy_is_known_scalar(types: &HashMap<String, String>, ty: &str) -> bool {
    let rt = legacy_resolve(types, ty);
    let t = rt.trim();
    matches!(t, "u8" | "u16" | "u32" | "u64" | "bool")
        || t.starts_with("Qm[") || t.starts_with("Qd[") || t.starts_with("rat[")
        || t.starts_with("Qleaf<") || t.starts_with("Qphy<") || t.starts_with("sim<")
        || t.starts_with("Q(blade)<")
}
fn legacy_range(types: &HashMap<String, String>, ty: &str) -> Option<(i128, i128)> {
    let rt = legacy_resolve(types, ty);
    let t = rt.trim();
    if let Some(rest) = t.strip_prefix("Qm[") {
        if let Some(inner) = rest.strip_suffix(']') {
            let mut it = inner.split("..");
            if let (Some(lo), Some(hi)) = (it.next().and_then(|x| x.trim().parse::<i64>().ok()), it.next().and_then(|x| x.trim().parse::<i64>().ok())) {
                return Some((0, hi.max(0) as i128));
            }
        }
    }
    match rt.as_str() {
        "u8" => Some((0, 255)),
        "u16" => Some((0, 65535)),
        "u32" => Some((0, u32::MAX as i128)),
        "u64" => Some((0, u64::MAX as i128)),
        "bool" => Some((0, 1)),
        _ => None,
    }
}
fn legacy_bound_hi(ty: &str) -> Option<u64> {
    let t = ty.trim();
    let inner = if let Some(x) = t.strip_prefix("Qm[") {
        x.strip_suffix(']')?
    } else if t.starts_with("Qd[") {
        t.trim_start_matches("Qd[").trim_end_matches(']').split(',').next()?.trim_start_matches('-')
    } else if let Some(x) = t.strip_prefix("rat[") {
        x.strip_suffix(']')?.split(',').next()?
    } else {
        return match t {
            "bool" => Some(1),
            "u8" => Some(255),
            "u16" => Some(65535),
            "u32" => Some(u32::MAX as u64),
            "u64" => Some(u64::MAX),
            _ => None,
        };
    };
    inner.split("..").last()?.trim().parse::<u64>().ok()
}

/// T112: explicit post-delegation expectations for the contract-suffixed
/// corpus forms. The legacy oracles above intentionally still encode the
/// pre-T97 erasure; contract forms now have to match these values instead.
fn contract_expectation(form: &str) -> Option<(Option<u64>, Option<(i128, i128)>, bool)> {
    match form {
        "T![budget(20 U)]" | "u64![may_emit(receipt)]" => Some((Some(u64::MAX), Some((0, u64::MAX as i128)), true)),
        "bool![budget(20 U)]" => Some((Some(1), Some((0, 1)), true)),
        "Qm[-255..255]![budget(20 U)]" => Some((Some(255), Some((0, 255)), true)),
        "Qd[0..255,8]![budget(20 U)]" => Some((Some(255), None, true)),
        "rat[3,4]![budget(20 U)]" => Some((Some(3), None, true)),
        "Q(tuple)<u64,u64>![budget(20 U)]" | "Q(array)<u64, cap(2)>![budget(20 U)]" => Some((None, None, false)),
        _ => None,
    }
}

// ------------------------------------ corpus ---------------------------------
const FORMS: &[&str] = &[
    "u8", "u16", "u32", "u64", "bool",
    "Qm[-255..255]", "Qm[0..255]", "Qm[-10..-1]",
    "Qd[-255..255,8]", "Qd[0..255,16]", "Qd[0..-1,4]",
    "rat[-3,4]", "rat[3,4]",
    "Q(tuple)<u64,u64>", "Q(tuple)<Qm[-255..255],Q(tuple)<u64,bool>>",
    "Q(array)<u64, cap(4)>", "Q(array)<Q(tuple)<u64,u64>, cap(2)>",
    "Q(table)<u64,bool, cap(2)>", "Q(blade)<axes(3), u64>",
    "Qphy<unit(J), u64>", "sim<a,b>",
    "Qleaf<kappa(dyadic),z[0..4],q[-1..1],axis(x)>",
    "T", "T![budget(20 U)]", "u64![may_emit(receipt)]", "bool![budget(20 U)]",
    "Qm[-255..255]![budget(20 U)]", "Qd[0..255,8]![budget(20 U)]",
    "rat[3,4]![budget(20 U)]", "Q(tuple)<u64,u64>![budget(20 U)]",
    "Q(array)<u64, cap(2)>![budget(20 U)]",
    "Unknown(weird type)", "",
];

#[test]
fn matches_legacy_on_every_form() {
    let aliases = [("T", "u64"), ("Pair", "Q(tuple)<u64,u64>")];
    let q_env = env_q(&aliases);
    let s_env = env_s(&aliases);
    for form in FORMS {
        let qt = QType::parse(form).resolve(&q_env);
        if let Some((hi, range, scalar)) = contract_expectation(form) {
            assert_eq!(qt.bound_hi(), hi, "bound_hi {form}");
            assert_eq!(qt.range(), range, "range {form}");
            assert_eq!(qt.is_known_scalar(), scalar, "is_known_scalar {form}");
        } else {
            assert_eq!(qt.bound_hi(), legacy_bound_hi(&legacy_resolve(&s_env, form)), "bound_hi {form}");
            assert_eq!(qt.range(), legacy_range(&s_env, form), "range {form}");
            assert_eq!(qt.is_known_scalar(), legacy_is_known_scalar(&s_env, form), "is_known_scalar {form}");
        }
        assert_eq!(
            qt.tuple_fields().map(|v| v.len()),
            legacy_tuple_fields(&s_env, form).map(|v| v.len()),
            "tuple_fields {form}"
        );
        // array_parts agrees with the legacy array shape.
        let legacy_array = legacy_resolve(&s_env, form).starts_with("Q(array)<");
        assert_eq!(qt.array_parts().is_some(), legacy_array, "array_parts {form}");
    }
}

#[test]
fn alias_chain_resolves_to_fixpoint() {
    let env = env_q(&[("T", "u64"), ("U", "T"), ("V", "U")]);
    assert_eq!(QType::parse("V").resolve(&env), QType::UInt { bits: 64 });
    assert_eq!(QType::parse("V").resolve(&env).bound_hi(), Some(u64::MAX));
}

#[test]
fn alias_cycle_terminates_and_fails_closed() {
    let env = env_q(&[("A", "B"), ("B", "A")]);
    let r = QType::parse("A").resolve(&env);
    assert!(matches!(r, QType::Alias(_)), "cycle must fail closed to an alias: {:?}", r);
    assert_eq!(r.bound_hi(), None);
    assert_eq!(r.range(), None);
    assert_eq!(r.tuple_fields(), None);
    assert!(!r.is_known_scalar());
}

#[test]
fn contract_suffix_delegates_bound_range_and_scalar_shape() {
    // T112: the pre-T97 string-scan quirks are superseded. A contract suffix
    // keeps its declared base's bound, range and scalar shape; only tuple and
    // array projections were already delegating and stay compared to the
    // legacy shape oracle.
    let empty = env_s(&[]);
    for (base, hi, range, scalar) in [
        ("u64", Some(u64::MAX), Some((0, u64::MAX as i128)), true),
        ("bool", Some(1), Some((0, 1)), true),
        ("Qm[-255..255]", Some(255), Some((0, 255)), true),
        ("Qd[0..255,8]", Some(255), None, true),
        ("rat[3,4]", Some(3), None, true),
        ("Q(tuple)<u64,u64>", None, None, false),
        ("Q(array)<u64, cap(2)>", None, None, false),
    ] {
        let text = format!("{}![budget(20 U)]", base);
        let qt = QType::parse(&text);
        assert!(matches!(qt, QType::Contract { .. }), "{text} must parse as Contract");
        assert_eq!(qt.bound_hi(), hi, "bound_hi {text}");
        assert_eq!(qt.range(), range, "range {text}");
        assert_eq!(qt.is_known_scalar(), scalar, "is_known_scalar {text}");
        assert_eq!(
            qt.tuple_fields().map(|v| v.len()),
            legacy_tuple_fields(&empty, &text).map(|v| v.len()),
            "tuple_fields {text}"
        );
        assert_eq!(qt.array_parts().is_some(), legacy_array_parts(&text).is_some(), "array_parts {text}");
    }
}

#[test]
fn contract_base_alias_resolves_and_cycle_fails_closed() {
    let env = env_q(&[("T", "u64"), ("A", "B"), ("B", "A")]);
    let resolved = QType::parse("T![budget(20 U)]").resolve(&env);
    assert_eq!(resolved.bound_hi(), Some(u64::MAX), "alias inside contract must resolve");
    assert_eq!(resolved.range(), Some((0, u64::MAX as i128)));
    assert!(resolved.is_known_scalar());
    let cyclic = QType::parse("A![budget(20 U)]").resolve(&env);
    assert!(matches!(cyclic, QType::Contract { .. }), "{cyclic:?}");
    assert_eq!(cyclic.bound_hi(), None, "a contract alias cycle must fail closed");
    assert!(!cyclic.is_known_scalar());
}

#[test]
fn gate2_rejects_out_of_bounds_literal_into_contract_typed_qm() {
    let ground = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(anchor) z : Q(0) : Qm[0..10];\nQ(metric) m : eta(1,1,1);\n";
    for (decl, ty) in [
        ("", "Qm[0..10]![budget(20 U)]"),
        ("Q(type) T : Qm[0..10];\n", "T![budget(20 U)]"),
    ] {
        let bad = format!("{ground}{decl}Q(12) -> a : {ty};\n");
        let p = parser::parse_source(&bad).expect("parse");
        let ds = gates::check(&p, &bad);
        assert!(ds.iter().any(|d| d.code == "E_BOUND_OVERFLOW"), "{ty} bad: {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());

        let good = format!("{ground}{decl}Q(5) -> a : {ty};\n");
        let p = parser::parse_source(&good).expect("parse");
        let ds = gates::check(&p, &good);
        assert!(!ds.iter().any(|d| d.code == "E_BOUND_OVERFLOW"), "{ty} good: {:?}", ds.iter().map(|d| &d.code).collect::<Vec<_>>());
    }
}

/// Legacy `array_parts` shape: a `Q(array)<T, cap(N)>` prefix.
fn legacy_array_parts(ty: &str) -> Option<(String, u64)> {
    let rest = ty.trim().strip_prefix("Q(array)<")?;
    let mut depth = 0i32;
    let mut last_comma = None;
    let mut end = None;
    for (i, c) in rest.char_indices() {
        match c {
            '<' => depth += 1,
            '>' => {
                if depth == 0 { end = Some(i); break; }
                depth -= 1;
            }
            ',' if depth == 0 => last_comma = Some(i),
            _ => {}
        }
    }
    let end = end?;
    let comma = last_comma?;
    if comma >= end { return None; }
    let elem = rest[..comma].trim().to_string();
    let cap = rest[comma + 1..end].trim().strip_prefix("cap(")?.strip_suffix(')')?.trim().parse().ok()?;
    Some((elem, cap))
}

#[test]
fn qd_negative_bounds_match_legacy() {
    assert_eq!(QType::parse("Qd[-255..255,8]").bound_hi(), Some(255));
    assert_eq!(QType::parse("Qd[0..-1,4]").bound_hi(), None);
    assert_eq!(QType::parse("Qm[-10..-1]").bound_hi(), None);
    assert_eq!(QType::parse("Qm[-10..-1]").range(), Some((0, 0)));
}

#[test]
fn unknown_fallbacks_are_total() {
    for text in ["", "Q(1)", "Qm[bad..]", "Q(array)<u64>", "not a type"] {
        let qt = QType::parse(text);
        assert_eq!(qt.bound_hi(), None, "bound_hi {text:?}");
        assert_eq!(qt.range(), None, "range {text:?}");
        assert_eq!(qt.tuple_fields(), None, "tuple_fields {text:?}");
        assert!(!qt.is_known_scalar(), "is_known_scalar {text:?}");
        assert_eq!(qt.array_parts(), None, "array_parts {text:?}");
    }
}
