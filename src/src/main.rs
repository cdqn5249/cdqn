#![forbid(unsafe_code)]

mod qexpr;
mod eval;
mod receipt;
mod exposer;
mod wal;
mod cache;
mod kernel;
mod module;
mod qir_bin;
mod runner;
mod wtc;
mod expose_full;
mod mod_pk;

use std::hint::black_box;
use std::time::Instant;

const QIR_MAGIC: &[u8; 7] = b"QNL\0QIR";
const QIR_VERSION_V1: u8 = 0x01;
const SRC_HEADER: &str = "QNL:SRC:1\n";
pub const DEFAULT_ALG_ALLOWLIST: &[u8] = &[0x02, 0x03, 0x04, 0x05, 0x10];

#[derive(Debug, PartialEq, Eq)]
pub enum Trap {
    DivByZero,
    Overflow,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Bool3 {
    True,
    False,
    Indeterminate(i128, i128),
}

#[derive(Debug, PartialEq, Eq)]
pub enum LoadError {
    TooShort,
    BadMagic,
    UnsupportedVersion(u8),
    DisallowedAlg(u8),
    LengthOverflow,
    TruncatedPayload,
    RevokedOpcode(u8),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    BadHeader,
    ForbiddenSourceEv,
}

#[derive(Debug, PartialEq, Eq)]
pub struct QirHeader<'a> {
    pub version: u8,
    pub alg_id: u8,
    pub sig: &'a [u8],
    pub payload: &'a [u8],
}

pub fn encode_qir_header(alg_id: u8, sig: &[u8], payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(19 + sig.len() + payload.len());
    out.extend_from_slice(QIR_MAGIC);
    out.push(QIR_VERSION_V1);
    out.push(alg_id);
    out.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    out.extend_from_slice(&(sig.len() as u16).to_le_bytes());
    out.extend_from_slice(sig);
    out.extend_from_slice(payload);
    out
}

pub fn parse_and_check_qir<'a>(
    bytes: &'a [u8],
    alg_allowlist: &[u8],
    revoked_opcodes: &[u8],
) -> Result<QirHeader<'a>, LoadError> {
    if bytes.len() < 19 {
        return Err(LoadError::TooShort);
    }
    if &bytes[0..7] != QIR_MAGIC {
        return Err(LoadError::BadMagic);
    }
    let version = bytes[7];
    if version != QIR_VERSION_V1 {
        return Err(LoadError::UnsupportedVersion(version));
    }
    let alg_id = bytes[8];
    if !alg_allowlist.contains(&alg_id) {
        return Err(LoadError::DisallowedAlg(alg_id));
    }
    let payload_len = u64::from_le_bytes(bytes[9..17].try_into().unwrap());
    let sig_len = u16::from_le_bytes(bytes[17..19].try_into().unwrap()) as usize;
    let payload_len_usize = usize::try_from(payload_len).map_err(|_| LoadError::LengthOverflow)?;
    let sig_end = 19usize.checked_add(sig_len).ok_or(LoadError::LengthOverflow)?;
    let total = sig_end
        .checked_add(payload_len_usize)
        .ok_or(LoadError::LengthOverflow)?;
    if bytes.len() < total {
        return Err(LoadError::TruncatedPayload);
    }
    let sig = &bytes[19..sig_end];
    let payload = &bytes[sig_end..total];
    for &op in payload {
        if revoked_opcodes.contains(&op) {
            return Err(LoadError::RevokedOpcode(op));
        }
    }
    Ok(QirHeader {
        version,
        alg_id,
        sig,
        payload,
    })
}

pub fn div_qr(num: i64, den: i64) -> Result<(i64, i64), Trap> {
    if den == 0 {
        return Err(Trap::DivByZero);
    }
    let q = num.checked_div(den).ok_or(Trap::Overflow)?;
    let r = num.checked_rem(den).ok_or(Trap::Overflow)?;
    Ok((q, r))
}

pub fn bracket_width2(a: i128, b: i128, m: i128) -> (i128, i128) {
    assert!(m > 0 && a <= b && b - a <= m);
    let k_lo = a.div_euclid(m);
    let k_hi = (b + m - 1).div_euclid(m);
    assert!(k_hi - k_lo <= 2);
    (k_lo, k_hi)
}

pub fn cmp_exact_real_zero(lo: i128, hi: i128) -> Bool3 {
    if lo > 0 {
        Bool3::True
    } else if hi < 0 {
        Bool3::False
    } else {
        Bool3::Indeterminate(lo, hi)
    }
}

pub fn check_src_no_ev(src: &str) -> Result<(), ParseError> {
    if !src.starts_with(SRC_HEADER) {
        return Err(ParseError::BadHeader);
    }
    let body = &src[SRC_HEADER.len()..];
    let bytes = body.as_bytes();
    let mut i = 0;
    let mut in_comment = false;
    let mut in_string = false;
    while i < bytes.len() {
        let b = bytes[i];
        if in_comment {
            if b == b'\n' {
                in_comment = false;
            }
            i += 1;
            continue;
        }
        if in_string {
            if b == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == b'"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        if b == b'#' {
            in_comment = true;
            i += 1;
            continue;
        }
        if b == b'"' {
            in_string = true;
            i += 1;
            continue;
        }
        if b == b'e' && i + 2 < bytes.len() && bytes[i + 1] == b'v' {
            let prev_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
            let sep = bytes[i + 2];
            if prev_ok && (sep == b'=' || sep == b':') {
                return Err(ParseError::ForbiddenSourceEv);
            }
        }
        i += 1;
    }
    Ok(())
}

fn run_cpu_int_ops(n: u64) -> u64 {
    let mut acc: u64 = 0x1234_5678_9abc_def0;
    for i in 0..n {
        acc = acc
            .wrapping_add(i)
            .wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ (acc >> 13);
    }
    black_box(acc)
}

fn bench_cpu_int() {
    let ops = 10_000_000u64;
    let _ = run_cpu_int_ops(ops); // 1 warmup discarded
    let mut times_ms = Vec::with_capacity(5);
    let mut last = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        last ^= run_cpu_int_ops(ops);
        times_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
    }
    black_box(last);
    times_ms.sort_by(|a, b| a.total_cmp(b));
    let mean = times_ms.iter().sum::<f64>() / times_ms.len() as f64;
    let var = times_ms.iter().map(|t| (t - mean) * (t - mean)).sum::<f64>() / 4.0;
    println!(
        "cpu_int_10m_native: warmup=1 N=5 outcome=Val min_ms={:.3} p50_ms={:.3} p99_ms={:.3} max_ms={:.3} var={:.6}",
        times_ms[0], times_ms[2], times_ms[4], times_ms[4], var
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("bench") => bench_cpu_int(),
        Some("eval-examples") => match eval::run_examples_report() {
            Ok(report) => println!("{report}"),
            Err(err) => {
                eprintln!("ERR {err:?}");
                std::process::exit(1);
            }
        },
        Some("receipt") => {
            let st_cpu = receipt::measure_n5(|| {
                black_box(run_cpu_int_ops(10_000_000));
            });
            let st_eval = receipt::measure_n5(|| {
                black_box(eval::run_examples_report().expect("eval examples must succeed"));
            });
            let (doc, tip) = receipt::build_receipt_doc(&[
                ("cpu_int_10m_native", "Val", &st_cpu),
                ("eval_examples_exact", "Val", &st_eval),
            ]);
            if let Err(err) = receipt::verify_receipt_chain(&doc) {
                eprintln!("ERR receipt verify: {err}");
                std::process::exit(1);
            }
            let dir = r"..\receipts";
            let path = r"..\receipts\stage0_native.qnl.receipt";
            if let Err(e) = std::fs::create_dir_all(dir) {
                eprintln!("ERR io: {dir}: {e}");
                std::process::exit(1);
            }
            if let Err(e) = std::fs::write(path, &doc) {
                eprintln!("ERR io: {path}: {e}");
                std::process::exit(1);
            }
            println!("OK receipt={path} records=2 tip=0x{tip}");
            println!(
                "cpu_int_10m_native: warmup=1 N=5 outcome=Val [{:.3}, {:.3}, {:.3}] min_p50_max_ms",
                st_cpu.min_ms, st_cpu.p50_ms, st_cpu.max_ms
            );
            println!(
                "eval_examples_exact: warmup=1 N=5 outcome=Val [{:.3}, {:.3}, {:.3}] min_p50_max_ms",
                st_eval.min_ms, st_eval.p50_ms, st_eval.max_ms
            );
        }
        Some("wal-demo") => match wal::run_wal_demo() {
            Ok(line) => println!("{line}"),
            Err(err) => {
                eprintln!("ERR {err:?}");
                std::process::exit(1);
            }
        },
        Some("cache-demo") => match cache::run_cache_demo() {
            Ok(line) => println!("{line}"),
            Err(err) => {
                eprintln!("ERR {err}");
                std::process::exit(1);
            }
        },
        Some("kernel-demo") => match kernel::run_kernel_demo() {
            Ok(line) => println!("{line}"),
            Err(err) => {
                eprintln!("ERR {err:?}");
                std::process::exit(1);
            }
        },
        Some("module-demo") => match module::run_module_demo() {
            Ok(line) => println!("{line}"),
            Err(err) => {
                eprintln!("ERR {err:?}");
                std::process::exit(1);
            }
        },
        Some("qir-demo") => match qir_bin::run_qir_bin_demo() {
            Ok(line) => println!("{line}"),
            Err(err) => {
                eprintln!("ERR {err:?}");
                std::process::exit(1);
            }
        },
        Some("wtc-demo") => match wtc::run_wtc_demo() {
            Ok(line) => println!("{line}"),
            Err(err) => {
                eprintln!("ERR {err:?}");
                std::process::exit(1);
            }
        },
        Some("expose-full-demo") => {
            let receipt_path = if args.get(2).map(|s| s.as_str()) == Some("--receipt") {
                let Some(p) = args.get(3) else {
                    eprintln!("usage: qnlangc-stage0 expose-full-demo [--receipt <path>]");
                    std::process::exit(2);
                };
                Some(p.as_str())
            } else if args.len() > 2 {
                eprintln!("usage: qnlangc-stage0 expose-full-demo [--receipt <path>]");
                std::process::exit(2);
            } else {
                None
            };
            let res = match receipt_path {
                None => expose_full::run_expose_full_demo(),
                Some(_) => expose_full::run_expose_full_with_receipt(receipt_path),
            };
            match res {
                Ok(sheet) => print!("{sheet}"),
                Err(err) => {
                    eprintln!("ERR {err}");
                    std::process::exit(1);
                }
            }
        }
        Some("qm-demo") => match runner::run_qm_demo() {
            Ok(line) => println!("{line}"),
            Err(err) => {
                eprintln!("ERR {err:?}");
                std::process::exit(1);
            }
        },
        Some("mod-pk-demo") => match mod_pk::run_mod_pk_demo() {
            Ok(line) => println!("{line}"),
            Err(err) => {
                eprintln!("ERR {err:?}");
                std::process::exit(1);
            }
        },
        Some("guide") => print!("{}", exposer::render_guide()),
        Some("op-sig") => match exposer::render_op_sig(args.get(2).map(|s| s.as_str())) {
            Ok(out) => print!("{out}"),
            Err(err) => {
                eprintln!("ERR {err}");
                std::process::exit(1);
            }
        },
        Some("run") => {
            let Some(path) = args.get(2) else {
                eprintln!("usage: qnlangc-stage0 run <path.qnl> [--write-receipt <path>] [int_args...]");
                std::process::exit(2);
            };
            let (receipt_path, arg_start) = if args.get(3).map(|s| s.as_str()) == Some("--write-receipt") {
                let Some(rp) = args.get(4) else {
                    eprintln!("usage: qnlangc-stage0 run <path.qnl> [--write-receipt <path>] [int_args...]");
                    std::process::exit(2);
                };
                (Some(rp.as_str()), 5usize)
            } else {
                (None, 3usize)
            };
            let (line, ok) = runner::run_qnl_file_monitored_cli(path, &args[arg_start..]);
            let out_line = match receipt_path {
                Some(rp) => {
                    let payload = format!("file={path} {}", line.trim());
                    match receipt::append_receipt_record(rp, &payload) {
                        Ok((id, tip)) => format!("{line} receipt_id={id} receipt_tip=0x{}", &tip[..16]),
                        Err(e) => {
                            eprintln!("{line}");
                            eprintln!("ERR receipt_append: {e}");
                            std::process::exit(1);
                        }
                    }
                }
                None => line,
            };
            if ok {
                println!("{out_line}");
            } else {
                eprintln!("{out_line}");
                std::process::exit(1);
            }
        }
        Some("expose") => {
            let Some(path) = args.get(2) else {
                eprintln!("usage: qnlangc-stage0 expose <path.qnl> [summary|audit] [--receipt <path>] [--wtc <path>]");
                std::process::exit(2);
            };
            let mut audit = false;
            let mut receipt_path: Option<&str> = None;
            let mut wtc_path: Option<&str> = None;
            let mut idx = 3usize;
            while idx < args.len() {
                match args[idx].as_str() {
                    "summary" => {
                        audit = false;
                        idx += 1;
                    }
                    "audit" => {
                        audit = true;
                        idx += 1;
                    }
                    "--receipt" => {
                        let Some(rp) = args.get(idx + 1) else {
                            eprintln!("usage: qnlangc-stage0 expose <path.qnl> [summary|audit] [--receipt <path>] [--wtc <path>]");
                            std::process::exit(2);
                        };
                        receipt_path = Some(rp.as_str());
                        idx += 2;
                    }
                    "--wtc" => {
                        let Some(wp) = args.get(idx + 1) else {
                            eprintln!("usage: qnlangc-stage0 expose <path.qnl> [summary|audit] [--receipt <path>] [--wtc <path>]");
                            std::process::exit(2);
                        };
                        wtc_path = Some(wp.as_str());
                        idx += 2;
                    }
                    _ => {
                        eprintln!("usage: qnlangc-stage0 expose <path.qnl> [summary|audit] [--receipt <path>] [--wtc <path>]");
                        std::process::exit(2);
                    }
                }
            }
            let src = match std::fs::read_to_string(path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("ERR io: {path}: {e}");
                    std::process::exit(1);
                }
            };
            let rcp_doc = match receipt_path {
                Some(rp) => match std::fs::read_to_string(rp) {
                    Ok(s) => Some(s),
                    Err(e) => {
                        eprintln!("ERR io: {rp}: {e}");
                        std::process::exit(1);
                    }
                },
                None => None,
            };
            let wtc_bytes = match wtc_path {
                Some(wp) => match std::fs::read(wp) {
                    Ok(b) => Some(b),
                    Err(e) => {
                        eprintln!("ERR io: {wp}: {e}");
                        std::process::exit(1);
                    }
                },
                None => None,
            };
            match expose_full::render_expose_with_attachments(
                &src,
                Some(std::path::Path::new(path)),
                audit,
                rcp_doc.as_deref(),
                wtc_bytes.as_deref(),
            ) {
                Ok(out) => print!("{out}"),
                Err(err) => {
                    eprintln!("ERR {path}:\n{err}");
                    std::process::exit(1);
                }
            }
        }
        Some("check") => {
            let Some(path) = args.get(2) else {
                eprintln!("usage: qnlangc-stage0 check <path.qnl>");
                std::process::exit(2);
            };
            let src = match std::fs::read_to_string(path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("ERR io: {path}: {e}");
                    std::process::exit(1);
                }
            };
            match qexpr::check_qexpr(&src, qexpr::DEFAULT_MAX_SOURCE_BYTES) {
                Ok(sum) => println!(
                    "OK file={path} templates={} imports={} fns={} bindings={} why_notes={}",
                    sum.templates, sum.imports, sum.fns, sum.bindings, sum.why_notes
                ),
                Err(err) => {
                    eprintln!("ERR {path}:{}:{}: {}", err.line, err.col, err.message);
                    std::process::exit(1);
                }
            }
        }
        _ => {
            println!(
                "qnlangc-stage0 0.1.0 (use `cargo test`, `bench`, `check <path.qnl>`, `run <path.qnl> [--write-receipt <path>] [args...]`, `eval-examples`, `receipt`, `expose <path.qnl> [summary|audit]`, `wal-demo`, `cache-demo`, `kernel-demo`, `module-demo`, `qir-demo`, `wtc-demo`, `expose-full-demo [--receipt <path>]`, `qm-demo`, `mod-pk-demo`, `guide`, or `op-sig [name]`)"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Spec 11 v2 Vector 1
    #[test]
    fn vector1_binary_qir_header() {
        let enc = encode_qir_header(0x02, &[], &[]);
        let expected: [u8; 19] = [
            0x51, 0x4E, 0x4C, 0x00, 0x51, 0x49, 0x52, 0x01, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00,
        ];
        assert_eq!(enc.as_slice(), &expected);
        let parsed = parse_and_check_qir(&enc, DEFAULT_ALG_ALLOWLIST, &[]).unwrap();
        assert_eq!(parsed.version, 0x01);
        assert_eq!(parsed.alg_id, 0x02);
        assert!(parsed.payload.is_empty());
    }

    // Spec 11 v2 Vector 2
    #[test]
    fn vector2_div_qr_exact_int_and_zero_trap() {
        assert_eq!(div_qr(6, 2), Ok((3, 0)));
        assert_eq!(div_qr(7, 2), Ok((3, 1)));
        assert_eq!(div_qr(7, 0), Err(Trap::DivByZero));
        assert_eq!(div_qr(i64::MIN, -1), Err(Trap::Overflow));
    }

    // Spec 11 v2 Vector 3
    #[test]
    fn vector3_exact_real_width2_and_bool3() {
        assert_eq!(bracket_width2(9, 19, 10), (0, 2));
        assert_eq!(cmp_exact_real_zero(-1, 1), Bool3::Indeterminate(-1, 1));
        assert_eq!(cmp_exact_real_zero(1, 2), Bool3::True);
        assert_eq!(cmp_exact_real_zero(-3, -1), Bool3::False);
    }

    // Spec 11 v2 Vector 4
    #[test]
    fn vector4_reject_source_ev() {
        let bad = "QNL:SRC:1\n%0 : Int<32> = lit(1) [site=@(s0), cap=none, fuel=(1,0,0,0,32,0), ev=Proved]\n";
        assert_eq!(check_src_no_ev(bad), Err(ParseError::ForbiddenSourceEv));
        let good = "QNL:SRC:1\n# ev=Proved in comment is ignored\n%0 : Int<32> = lit(1) [why=\"never write ev= in source\"]\n";
        assert_eq!(check_src_no_ev(good), Ok(()));
    }

    // Spec 11 v2 Vector 5
    #[test]
    fn vector5_reject_revoked_opcode() {
        let enc = encode_qir_header(0x02, &[], &[0x01, 0xF2, 0x10]);
        assert_eq!(
            parse_and_check_qir(&enc, DEFAULT_ALG_ALLOWLIST, &[0xF2]),
            Err(LoadError::RevokedOpcode(0xF2))
        );
    }
}
