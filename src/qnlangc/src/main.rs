//! Stage 0 `qnlangc` — strict §4 parser, CAE-AST, 14 gates, R12' diagnostics
//! and deterministic three-step qir-enc-4 lowering.
//!
//! The Stage 0 pipeline is the explicit three-part interlock
//! `Checker` -> `Exposer` -> `Compiler`:
//!   * `Checker`  — parse + G1–G14 + `E_NAMESPACE_COLLISION`;
//!   * `Exposer`  — `qir-verbalizer-1` full-program read-back (Obj 15);
//!   * `Compiler` — R11' lowering, committed only after certification.
//!
//! Usage: qnlangc --check <file> [--target qir-enc-4|qir-enc-5] [--name-map] [--gate-list] [--verbose]
//!        qnlangc --expose <file> [--verbose]
//!        qnlangc --emit-qir <file> [-o <out.cbor>] [--certify-readback <sha256>] [--target qir-enc-4|qir-enc-5] [--verbose]

use qnlangc::diag::{self, json_str, Diag, Span};
use qnlangc::{exposer, gates, lower, modules, parser};
use std::path::Path;
use std::process::ExitCode;

fn target_arg(args: &[String]) -> Result<&str, ()> {
    match args.iter().position(|a| a == "--target") {
        Some(j) => match args.get(j + 1).map(|s| s.as_str()) {
            Some(t @ ("qir-enc-4" | "qir-enc-5")) => Ok(t),
            _ => Err(()),
        },
        None => Ok("qir-enc-4"),
    }
}

/// T210: deterministic telemetry JSON object (exact integers only; lowering
/// fields are `null` when analysis did not run). Budgets carry exact
/// `(b_hat, declared)` integer pairs — no floats anywhere.
fn telemetry_json(gm: &gates::GateMetrics, r: Option<&lower::LowerResult>) -> String {
    let (b_hat, u_op, budgets, fmax) = match r {
        Some(r) => (
            r.b_hat.map(|v| v.to_string()).unwrap_or_else(|| "null".into()),
            r.u_op_crit.map(|v| v.to_string()).unwrap_or_else(|| "null".into()),
            format!(
                "[{}]",
                r.budget_checks
                    .iter()
                    .map(|(n, declared, b)| format!(
                        "{{\"name\":{},\"declared\":{},\"b_hat\":{},\"util_num\":{},\"util_den\":{}}}",
                        json_str(n), declared, b, b, declared
                    ))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            format!(
                "[{}]",
                r.f_max_metrics
                    .iter()
                    .map(|(cid, peak, arity, metric, cap)| format!(
                        "{{\"callee\":{},\"peak\":{},\"arity\":{},\"metric\":{},\"cap\":{}}}",
                        cid, peak, arity, metric, cap
                    ))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        ),
        None => ("null".into(), "null".into(), "null".into(), "null".into()),
    };
    format!(
        "{{\"profile\":{},\"s_count\":{},\"s_cap\":{},\"c_depth\":{},\"c_cap\":{},\"argc_max\":{},\"f_max_cap\":{},\"b_hat\":{},\"u_op_crit\":{},\"budgets\":{},\"f_max_metrics\":{}}}",
        json_str(&gm.profile_ident), gm.s_count, gm.s_cap, gm.c_depth, gm.c_cap, gm.max_argc,
        gm.f_max_cap, b_hat, u_op, budgets, fmax
    )
}

/// Human-readable form of the same deterministic telemetry (numeric fields
/// and declared names only — never diagnostic code strings).
fn telemetry_line(gm: &gates::GateMetrics, r: Option<&lower::LowerResult>) -> String {
    let (b_hat, u_op, budgets, fmax) = match r {
        Some(r) => (
            r.b_hat.map(|v| v.to_string()).unwrap_or_else(|| "null".into()),
            r.u_op_crit.map(|v| v.to_string()).unwrap_or_else(|| "null".into()),
            format!("{:?}", r.budget_checks),
            format!("{:?}", r.f_max_metrics),
        ),
        None => ("null".into(), "null".into(), "null".into(), "null".into()),
    };
    format!(
        "TELEMETRY b_hat={} u_op_crit={} s_count={} s_cap={} c_depth={} c_cap={} argc_max={} f_max_cap={} profile={} budgets={} f_max_metrics={}",
        b_hat, u_op, gm.s_count, gm.s_cap, gm.c_depth, gm.c_cap, gm.max_argc, gm.f_max_cap,
        gm.profile_ident, budgets, fmax
    )
}

/// T210: observation-only phase walls (integer ms). Host pass durations are
/// strictly outside governed `U` accounting: never fed into gates, CBOR,
/// the Exposer readback body, budgets, or any admission decision; printed
/// only under `--verbose` and kept in a separate `"observation"` object.
fn observation_json(load_ms: u128, gates_ms: u128, analyze_ms: u128, expose_ms: Option<u128>, commit_ms: Option<u128>, write_ms: Option<u128>, total_ms: u128) -> String {
    let mut s = format!(
        "{{\"load_ms\":{},\"gates_ms\":{},\"analyze_ms\":{}",
        load_ms, gates_ms, analyze_ms
    );
    if let Some(v) = expose_ms {
        s.push_str(&format!(",\"expose_ms\":{}", v));
    }
    if let Some(v) = commit_ms {
        s.push_str(&format!(",\"commit_ms\":{}", v));
    }
    if let Some(v) = write_ms {
        s.push_str(&format!(",\"write_ms\":{}", v));
    }
    s.push_str(&format!(",\"total_ms\":{}}}", total_ms));
    s
}

fn wall_line(load_ms: u128, gates_ms: u128, analyze_ms: u128, expose_ms: Option<u128>, commit_ms: Option<u128>, write_ms: Option<u128>, total_ms: u128) -> String {
    let mut s = format!(
        "TELEMETRY_WALL load_ms={} gates_ms={} analyze_ms={}",
        load_ms, gates_ms, analyze_ms
    );
    if let Some(v) = expose_ms {
        s.push_str(&format!(" expose_ms={}", v));
    }
    if let Some(v) = commit_ms {
        s.push_str(&format!(" commit_ms={}", v));
    }
    if let Some(v) = write_ms {
        s.push_str(&format!(" write_ms={}", v));
    }
    s.push_str(&format!(" total_ms={}", total_ms));
    s
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 1 && args[0] == "--gate-list" {
        for (n, g) in gates::gate_list() {
            println!("G{}  {}", n, g);
        }
        return ExitCode::SUCCESS;
    }
    if let Some(i) = args.iter().position(|a| a == "--expose") {
        let file = match args.get(i + 1) {
            Some(f) => f.clone(),
            None => {
                eprintln!("usage: qnlangc --expose <file>");
                return ExitCode::from(2);
            }
        };
        let target = match target_arg(&args) {
            Ok(t) => t,
            Err(_) => {
                eprintln!("--target requires qir-enc-4 or qir-enc-5 (no silent guessing)");
                return ExitCode::from(2);
            }
        };
        return expose_program(&file, target, args.iter().any(|a| a == "--verbose"));
    }
    if let Some(i) = args.iter().position(|a| a == "--emit-qir") {
        let file = match args.get(i + 1) {
            Some(f) => f.clone(),
            None => {
                eprintln!("usage: qnlangc --emit-qir <file> [-o <out.cbor>] [--certify-readback <sha256>] [--target qir-enc-4|qir-enc-5]");
                return ExitCode::from(2);
            }
        };
        let out = args
            .iter()
            .position(|a| a == "-o")
            .and_then(|j| args.get(j + 1))
            .cloned();
        let certify = match args.iter().position(|a| a == "--certify-readback") {
            Some(j) => match args.get(j + 1) {
                Some(h) => Some(h.clone()),
                None => {
                    eprintln!("--certify-readback requires a sha-256 digest");
                    return ExitCode::from(2);
                }
            },
            None => None,
        };
        let target = match args.iter().position(|a| a == "--target") {
            Some(j) => match args.get(j + 1).map(|s| s.as_str()) {
                Some(t @ ("qir-enc-4" | "qir-enc-5")) => t,
                _ => {
                    eprintln!("--target requires qir-enc-4 or qir-enc-5 (no silent guessing)");
                    return ExitCode::from(2);
                }
            },
            None => "qir-enc-4",
        };
        return emit_qir(&file, out.as_deref(), certify.as_deref(), target, args.iter().any(|a| a == "--verbose"));
    }
    let file = match args.iter().position(|a| a == "--check").and_then(|i| args.get(i + 1)) {
        Some(f) => f.clone(),
        None => {
            eprintln!("usage: qnlangc --check <file> [--name-map] [--gate-list]");
            return ExitCode::from(2);
        }
    };
    let verbose = args.iter().any(|a| a == "--verbose");
    let t_start = std::time::Instant::now();
    let src = match std::fs::read_to_string(&file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cannot read {}: {}", file, e);
            return ExitCode::from(2);
        }
    };
    let prog = match modules::load_program(Path::new(file.as_str())) {
        Ok(p) => p,
        Err(e) => {
            emit(&file, &[e], false, args.iter().any(|a| a == "--name-map"), None, None);
            return ExitCode::from(1);
        }
    };
    let load_ms = t_start.elapsed().as_millis();
    let target = match target_arg(&args) {
        Ok(t) => t,
        Err(_) => {
            eprintln!("--target requires qir-enc-4 or qir-enc-5 (no silent guessing)");
            return ExitCode::from(2);
        }
    };
    let t_gates = std::time::Instant::now();
    let (mut diags, gate_metrics) = gates::check_with_target_and_metrics(&prog, &src, target);
    let gates_ms = t_gates.elapsed().as_millis();
    // T203: gate-clean programs also run the non-committing lowering
    // analysis (exact F_max peak-liveness, declared budgets, lowering
    // admissibility), mirroring --expose. Gate-dirty programs
    // short-circuit without lowering, matching --emit-qir/--expose.
    let mut analysis: Option<lower::LowerResult> = None;
    let mut analyze_ms = 0u128;
    if diags.is_empty() {
        let t_an = std::time::Instant::now();
        let mut a = lower::analyze_with_target(&prog, &src, target);
        analyze_ms = t_an.elapsed().as_millis();
        diags.extend(std::mem::take(&mut a.diagnostics));
        analysis = Some(a);
    }
    let name_map = if args.iter().any(|a| a == "--name-map") {
        Some(&prog.name_map)
    } else {
        None
    };
    let ok = diags.is_empty();
    let telemetry = verbose.then(|| {
        let total_ms = t_start.elapsed().as_millis();
        (
            telemetry_json(&gate_metrics, analysis.as_ref()),
            observation_json(load_ms, gates_ms, analyze_ms, None, None, None, total_ms),
            telemetry_line(&gate_metrics, analysis.as_ref()),
            wall_line(load_ms, gates_ms, analyze_ms, None, None, None, total_ms),
        )
    });
    emit(&file, &diags, ok, args.iter().any(|a| a == "--name-map"), name_map, telemetry);
    if ok { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

fn emit(file: &str, diags: &[diag::Diag], ok: bool, with_map: bool, map: Option<&std::collections::HashMap<String, Vec<String>>>, telemetry: Option<(String, String, String, String)>) {
    let mut json = format!(
        "{{\"file\":{},\"ok\":{},\"diagnostics\":[",
        json_str(file),
        if ok { "true" } else { "false" }
    );
    json.push_str(
        &diags
            .iter()
            .map(|d| d.as_json(file))
            .collect::<Vec<_>>()
            .join(","),
    );
    json.push_str("]");
    if with_map {
        json.push_str(",\"name_map\":{");
        if let Some(m) = map {
            let mut pairs: Vec<_> = m.iter().collect();
            pairs.sort_by_key(|(k, _)| (*k).clone());
            json.push_str(
                &pairs
                    .iter()
                    .map(|(k, v)| format!("{}:{}", json_str(k), json_str(&v.join("|"))))
                    .collect::<Vec<_>>()
                    .join(","),
            );
        }
        json.push('}');
    }
    if let Some((tj, oj, _, _)) = &telemetry {
        json.push_str(&format!(",\"telemetry\":{},\"observation\":{}", tj, oj));
    }
    json.push('}');
    println!("{}", json);
    for d in diags {
        println!("CHANNEL_A {}", d.channel_a());
        println!("CHANNEL_B {}", d.channel_b(file));
    }
    if ok {
        println!("PASS: {} — admissible under G1–G14, E_NAMESPACE_COLLISION, and lowering analysis", file);
    }
    if let Some((_, _, tl, wl)) = &telemetry {
        println!("{}", tl);
        println!("{}", wl);
    }
}

fn expose_program(file: &str, target: &str, verbose: bool) -> ExitCode {
    let t_start = std::time::Instant::now();
    let src = match std::fs::read_to_string(file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cannot read {}: {}", file, e);
            return ExitCode::from(2);
        }
    };
    let prog = match modules::load_program(Path::new(file)) {
        Ok(p) => p,
        Err(e) => {
            println!("CHANNEL_A {}", e.channel_a());
            println!("CHANNEL_B {}", e.channel_b(file));
            return ExitCode::from(1);
        }
    };
    // Checker: the Exposer only runs on a gate-clean AST.
    let load_ms = t_start.elapsed().as_millis();
    let t_gates = std::time::Instant::now();
    let (gate_diags, gate_metrics) = gates::check_with_target_and_metrics(&prog, &src, target);
    let gates_ms = t_gates.elapsed().as_millis();
    if !gate_diags.is_empty() {
        for d in &gate_diags {
            println!("CHANNEL_A {}", d.channel_a());
            println!("CHANNEL_B {}", d.channel_b(file));
        }
        return ExitCode::from(1);
    }
    // Exposer: Compiler analysis supplies the declared-budget evidence only.
    let t_an = std::time::Instant::now();
    let analysis = lower::analyze_with_target(&prog, &src, target);
    let analyze_ms = t_an.elapsed().as_millis();
    let t_ex = std::time::Instant::now();
    let exp = exposer::expose(&prog, &analysis, file);
    let expose_ms = t_ex.elapsed().as_millis();
    print!("{}", exp.body);
    println!("readback_lines: {}", exp.lines);
    println!("readback_bytes: {}", exp.bytes);
    println!("readback_sha256: {}", exp.sha256_tagged);
    println!("EPISTEMIC MODAL_HYPOTHESIS (uncertified; co-signature pending)");
    if verbose {
        println!("{}", telemetry_line(&gate_metrics, Some(&analysis)));
        println!("{}", wall_line(load_ms, gates_ms, analyze_ms, Some(expose_ms), None, None, t_start.elapsed().as_millis()));
    }
    if analysis.diagnostics.is_empty() {
        ExitCode::SUCCESS
    } else {
        for d in &analysis.diagnostics {
            println!("CHANNEL_A {}", d.channel_a());
            println!("CHANNEL_B {}", d.channel_b(file));
        }
        ExitCode::from(1)
    }
}

fn emit_qir(file: &str, out: Option<&str>, certify: Option<&str>, target: &str, verbose: bool) -> ExitCode {
    let t_start = std::time::Instant::now();
    let src = match std::fs::read_to_string(file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cannot read {}: {}", file, e);
            return ExitCode::from(2);
        }
    };
    // ---- 1. Checker ----------------------------------------------------
    let prog = match modules::load_program(Path::new(file)) {
        Ok(p) => p,
        Err(e) => {
            println!("CHANNEL_A {}", e.channel_a());
            println!("CHANNEL_B {}", e.channel_b(file));
            return ExitCode::from(1);
        }
    };
    let load_ms = t_start.elapsed().as_millis();
    let t_gates = std::time::Instant::now();
    let (gate_diags, gate_metrics) = gates::check_with_target_and_metrics(&prog, &src, target);
    let gates_ms = t_gates.elapsed().as_millis();
    if !gate_diags.is_empty() {
        for d in &gate_diags {
            println!("CHANNEL_A {}", d.channel_a());
            println!("CHANNEL_B {}", d.channel_b(file));
        }
        return ExitCode::from(1);
    }
    // ---- 2. Exposer (before the Compiler commits any byte) -------------
    let t_an = std::time::Instant::now();
    let analysis = lower::analyze_with_target(&prog, &src, target);
    let analyze_ms = t_an.elapsed().as_millis();
    let t_ex = std::time::Instant::now();
    let exp = exposer::expose(&prog, &analysis, file);
    let expose_ms = t_ex.elapsed().as_millis();
    println!(
        "EXPOSE lines={} bytes={} sha256={}",
        exp.lines, exp.bytes, exp.sha256_tagged
    );
    // ---- 3. Obj 15 read-back certification interlock -------------------
    let mut certified = false;
    if let Some(expected) = certify {
        if !exp.matches(expected) {
            let d = Diag::new(
                "E_CERTIFICATION_MISMATCH",
                Span::default(),
                "read-back certification does not match the Exposer digest",
                &exp.sha256_tagged,
                expected,
                "re-run --expose and certify the exact readback_sha256; no CBOR is written",
            );
            println!("CHANNEL_A {}", d.channel_a());
            println!("CHANNEL_B {}", d.channel_b(file));
            println!("EPISTEMIC MODAL_HYPOTHESIS (uncertified; emission refused)");
            return ExitCode::from(1);
        }
        certified = true;
    }
    // ---- 4. Compiler commit --------------------------------------------
    let t_commit = std::time::Instant::now();
    let r = lower::lower_with_target(&prog, &src, target);
    let commit_ms = t_commit.elapsed().as_millis();
    debug_assert_eq!(r.b_hat, analysis.b_hat, "analysis/commit B_hat drift");
    println!(
        "LOWER {} ok={} bytes={} sha256={} words={} opcodes={} blocks={} callees={} ext={} b_hat={:?} budgets={:?}",
        file, r.ok, r.bytes, r.sha256, r.words, r.opcodes, r.blocks, r.callees, r.ext_records,
        r.b_hat, r.budgets
    );
    if verbose {
        println!("{}", telemetry_line(&gate_metrics, Some(&r)));
        println!("{}", wall_line(load_ms, gates_ms, analyze_ms, Some(expose_ms), Some(commit_ms), None, t_start.elapsed().as_millis()));
    }
    for d in &r.diagnostics {
        println!("CHANNEL_A {}", d.channel_a());
        println!("CHANNEL_B {}", d.channel_b(file));
    }
    if !r.ok {
        return ExitCode::from(1);
    }
    println!(
        "EPISTEMIC {}",
        if certified {
            "READBACK_CERTIFIED"
        } else {
            "MODAL_HYPOTHESIS (uncertified dev emit)"
        }
    );
    if let Some(path) = out {
        if let Some(bytes) = &r.cbor {
            if let Err(e) = std::fs::write(path, bytes) {
                eprintln!("cannot write {}: {}", path, e);
                return ExitCode::from(2);
            }
            println!("WROTE {} ({} bytes)", path, bytes.len());
        }
    }
    ExitCode::SUCCESS
}
