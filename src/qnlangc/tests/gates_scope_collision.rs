//! T129: cross-scope `Facts.types` collision regression tests.
//!
//! A bind named `acc : u64` inside an imported/sibling pattern must not
//! overwrite the array-typed fold accumulator `acc` of a caller (T125
//! false-reject), and an illegal array operation on a scalar must still be
//! rejected when a sibling pattern binds the same name with an array type
//! (false-accept direction). Both declaration orders are exercised.

use qnlangc::{gates, modules};

fn check_program(name: &str, src: &str) -> Vec<String> {
    // T147: process-local unique counter — two tests previously shared the
    // literal name "helper-first", so parallel threads raced on one temp
    // dir (remove/write interleaving panicked the T145 full gate).
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("qnlangc-gates-scope-{}-{}-{}", std::process::id(), name, n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let root = d.join("driver.qnl");
    std::fs::write(&root, src).unwrap();
    let p = modules::load_program(&root).unwrap();
    let ds = gates::check(&p, src);
    let out: Vec<String> = ds.iter().map(|x| x.channel_a()).collect();
    let _ = std::fs::remove_dir_all(&d);
    out
}

const HELPER_SCALAR_ACC: &str = "Q(pattern) helper(k : u64) -> u64 ![may_emit(receipt)] {\n  Q(1) -> acc : u64;\n  -> acc\n}\n";

fn fold_driver(helper_first: bool) -> String {
    let driver = "Q(arr_new)<u8, cap(4)> -> arr : Q(array)<u8, cap(4)>;\n\
Q(store)(arr, Q(65)) -> a1 : Q(array)<u8, cap(4)>;\n\
Q(store)(a1, Q(66)) -> a2 : Q(array)<u8, cap(4)>;\n\
Q(fold) a2 over [Q(1)..<Q(3)] init(Q(arr_set)(Q(arr_new)<u64, cap(16)>, Q(0), Q(0))) as (acc, i) {\n\
  Q(arr_len)(acc) -> len : u64;\n\
  Q(arr_get)(acc, len - Q(1)) -> last : u64;\n\
  Q(arr_get)(a2, i) -> cur : u8;\n\
  Q(arr_set)(acc, len, cur) -> next : Q(array)<u64, cap(16)>;\n\
  Q(drop)(next);\n\
  -> next\n\
} -> toks : Q(array)<u64, cap(16)>;\n\
Q(drop)(a2);\n\
Q(drop)(toks);\n";
    let head = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
    if helper_first {
        format!("{head}{HELPER_SCALAR_ACC}{driver}emit receipt;\n")
    } else {
        format!("{head}{driver}{HELPER_SCALAR_ACC}emit receipt;\n")
    }
}

#[test]
fn scalar_acc_in_sibling_pattern_does_not_break_fold_accumulator() {
    for (name, first) in [("helper-first", true), ("helper-last", false)] {
        let ds = check_program(name, &fold_driver(first));
        assert!(ds.is_empty(), "{name} gates must be clean, got: {ds:?}");
    }
}

const BAD_THING: &str = "Q(pattern) bad(k : u64) -> u64 ![may_emit(receipt)] {\n  Q(1) -> thing : u64;\n  Q(arr_len)(thing) -> n : u64;\n  -> n\n}\n";
const HELPER_ARRAY_THING: &str = "Q(pattern) helper(k : u64) -> u64 ![may_emit(receipt)] {\n  Q(arr_new)<u64, cap(4)> -> thing : Q(array)<u64, cap(4)>;\n  Q(arr_len)(thing) -> n : u64;\n  Q(drop)(thing);\n  -> n\n}\n";

fn illegal_arr_program(helper_first: bool) -> String {
    let head = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
    let tail = "Q(1) -> dummy : u64;\nemit receipt;\n";
    if helper_first {
        format!("{head}{HELPER_ARRAY_THING}{BAD_THING}{tail}")
    } else {
        format!("{head}{BAD_THING}{HELPER_ARRAY_THING}{tail}")
    }
}

#[test]
fn illegal_arr_on_scalar_rejected_regardless_of_sibling_array_bind() {
    for (name, first) in [("bad-first", false), ("helper-first-arr", true)] {
        let ds = check_program(name, &illegal_arr_program(first));
        assert!(
            ds.iter().any(|x| {
                x.contains("E_BOUND_OVERFLOW")
                    && x.contains("Q(array)<T, cap(N)>")
                    && x.contains("UInt")
            }),
            "{name} must reject arr_len on scalar thing, got: {ds:?}"
        );
    }
}

// T132: affine `consumed` isolation. Each pattern binds its own container
// named `c`; consumption in one top must never trigger or mask an affine
// diagnostic in the other.

const GOOD_C: &str = "Q(pattern) good(k : u64) -> u64 ![may_emit(receipt)] {\n  Q(arr_new)<u64, cap(4)> -> c : Q(array)<u64, cap(4)>;\n  Q(arr_len)(c) -> n : u64;\n  Q(drop)(c);\n  -> n\n}\n";
const BAD_NODROP_C: &str = "Q(pattern) bad(k : u64) -> u64 ![may_emit(receipt)] {\n  Q(arr_new)<u64, cap(4)> -> c : Q(array)<u64, cap(4)>;\n  Q(arr_len)(c) -> n : u64;\n  -> n\n}\n";
const BAD_DOUBLE_C: &str = "Q(pattern) bad2(k : u64) -> u64 ![may_emit(receipt)] {\n  Q(arr_new)<u64, cap(4)> -> c : Q(array)<u64, cap(4)>;\n  Q(drop)(c);\n  Q(drop)(c);\n  -> Q(0)\n}\n";

fn affine_program(first: &str, second: &str) -> String {
    let head = "Q(dcc) d;\nQ(kappa) dyadic;\nQ(domain) Qm;\nQ(mode) L0;\nQ(type) T : u64;\nQ(anchor) z : Q(0) : T;\nQ(metric) m : eta(1,1,1);\n";
    format!("{head}{first}{second}Q(1) -> dummy : u64;\nemit receipt;\n")
}

#[test]
fn sibling_patterns_each_consuming_own_c_are_clean() {
    // A second, distinctly-named good pattern with its own `c`.
    let good2 = GOOD_C.replace("good", "good2");
    for (name, first) in [("good-first", true), ("good2-first", false)] {
        let (a, b) = if first { (GOOD_C, good2.as_str()) } else { (good2.as_str(), GOOD_C) };
        let ds = check_program(name, &affine_program(a, b));
        assert!(ds.is_empty(), "{name} gates must be clean, got: {ds:?}");
    }
}

#[test]
fn missing_drop_not_masked_by_sibling_consume() {
    for (name, first) in [("affine-missing-bad-first", true), ("affine-missing-good-first", false)] {
        let (a, b) = if first { (BAD_NODROP_C, GOOD_C) } else { (GOOD_C, BAD_NODROP_C) };
        let ds = check_program(name, &affine_program(a, b));
        assert!(
            ds.iter().any(|x| x.contains("E_AFFINE_MISSING_DROP")),
            "{name} must report the undropped c, got: {ds:?}"
        );
        assert!(
            !ds.iter().any(|x| x.contains("E_AFFINE_DOUBLE_CONSUME") || x.contains("E_AFFINE_USE_AFTER_CONSUME")),
            "{name} must not cross-trigger on the sibling c, got: {ds:?}"
        );
    }
}

#[test]
fn double_consume_not_masked_by_sibling_consume() {
    for (name, first) in [("affine-double-bad2-first", true), ("affine-double-good-first", false)] {
        let (a, b) = if first { (BAD_DOUBLE_C, GOOD_C) } else { (GOOD_C, BAD_DOUBLE_C) };
        let ds = check_program(name, &affine_program(a, b));
        assert!(
            ds.iter().any(|x| x.contains("E_AFFINE_DOUBLE_CONSUME")),
            "{name} must report the double consume of c, got: {ds:?}"
        );
        assert!(
            !ds.iter().any(|x| x.contains("E_AFFINE_MISSING_DROP")),
            "{name} must not report a missing drop for either c, got: {ds:?}"
        );
    }
}
