//! Full deterministic `exposer` sheet combining per-Qn cards (`exposer.rs`),
//! verified `QNL\0WTC` proof step trees (`wtc.rs`), and `QNL:RCP:1` empirical
//! receipt statistics (`receipt.rs`) per Spec 10 v2.
//! Zero external crates, zero unsafe code, zero AI-generated prose.

use std::collections::HashMap;
use std::path::Path;

use crate::exposer::{extract_exposure, render_manifest_audit_at, render_manifest_summary_at, ModuleExposure};
use crate::qir_bin::encode_module_qir;
use crate::receipt::{build_receipt_doc, sha3_256, to_hex, verify_receipt_chain, Stats};
use crate::runner::{lower_qexpr_for_expose, lower_qexpr_to_qir};
use crate::wtc::{
    decode_wtc_proof, encode_wtc_proof, verify_wtc_proof, ProofStep, TaggedDigest,
    VerifiedProofSummary, WtcProof, ALG_SHA3_256, RULE_HYP_REF, RULE_REFL, RULE_REWRITE_QBYPASS,
};

const NO_RATIONALE_FALLBACK: &str = "automated decision step — no rationale note attached";

#[derive(Debug, Clone)]
pub struct FullExposureInput<'a> {
    pub module: &'a ModuleExposure,
    pub wtc_bytes: &'a [u8],
    pub step_why: &'a HashMap<u32, String>,
    pub receipt_doc: Option<&'a str>,
    pub counterexample_note: Option<&'a str>,
    pub expected_qir_sha3: Option<&'a str>,
}

fn rule_name(tag: u8) -> &'static str {
    match tag {
        0x01 => "hyp_ref",
        0x02 => "refl",
        0x03 => "cong_subst",
        0x04 => "imp_intro",
        0x05 => "imp_elim",
        0x06 => "and_intro",
        0x07 => "and_elim",
        0x08 => "or_intro",
        0x09 => "or_elim",
        0x0A => "forall_intro",
        0x0B => "forall_elim",
        0x0C => "exists_intro",
        0x0D => "exists_elim",
        0x0E => "nat_ind",
        0x0F => "finite_exhaust",
        0x10 => "lin_arith_cert",
        0x11 => "rewrite_qbypass",
        0x12 => "apply_lemma",
        0x13 => "quot_eq",
        0x14 => "limit_modulus",
        0x15 => "mod_ring_eq",
        0x16 => "hensel_lift",
        0x17 => "crt_recon",
        0x18 => "vp_ultrametric",
        0x80 => "lem [classical]",
        0x81 => "by_contra [classical]",
        0x82 => "choice_duality [classical]",
        _ => "unknown",
    }
}

fn check_receipt_status(doc: Option<&str>) -> (&'static str, usize) {
    match doc {
        None => ("none", 0),
        Some(text) => match verify_receipt_chain(text) {
            Ok(n) => ("verified", n),
            Err(_) => ("INVALID_CHAIN", 0),
        },
    }
}

fn check_receipt_module_link(doc: Option<&str>, expected_sha16: Option<&str>) -> (String, bool) {
    let (Some(text), Some(exp)) = (doc, expected_sha16) else {
        return ("not_checked".to_string(), false);
    };
    let mut saw_pin = false;
    for line in text.lines().skip(1) {
        if let Some(pos) = line.find("qir_sha3=0x") {
            saw_pin = true;
            let rest = &line[pos + "qir_sha3=".len()..];
            let got = rest.split_whitespace().next().unwrap_or("");
            if got != exp {
                return (format!("MISMATCH (expected={exp}, saw={got})"), true);
            }
        }
    }
    if saw_pin {
        (format!("matched (qir_sha3={exp})"), false)
    } else {
        ("unpinned (legacy receipt without qir_sha3)".to_string(), false)
    }
}

fn render_sheet(
    input: &FullExposureInput<'_>,
    audit: bool,
    rule_revoked: &[&str],
) -> Result<(String, VerifiedProofSummary), String> {
    let sum = verify_wtc_proof(input.wtc_bytes, rule_revoked, false)
        .map_err(|e| format!("wtc verify: {e:?}"))?;
    let proof = decode_wtc_proof(input.wtc_bytes).map_err(|e| format!("wtc decode: {e:?}"))?;
    let (rcp_status, rcp_count) = check_receipt_status(input.receipt_doc);
    let (link_msg, link_mismatch) = if rcp_status == "verified" {
        check_receipt_module_link(input.receipt_doc, input.expected_qir_sha3)
    } else {
        ("unchecked".to_string(), false)
    };

    let mode = if audit { "audit" } else { "summary" };
    let mut out = String::new();
    out.push_str(&format!(
        "=== Qn Full Exposure ({mode}): {} ===\n",
        input.module.fn_name
    ));

    let ev_label = if rcp_status == "verified" && !sum.has_classical {
        "Proved + ReceiptAttached (reconcile per bound)"
    } else if sum.has_classical {
        "Proved [classical] (pure Prop only)"
    } else {
        "Proved (witness verified; no receipt)"
    };
    out.push_str(&format!(
        "Ev: {ev_label} | wtc_bytes={} steps={} hyps={} classical={} counterexample={}\n",
        sum.total_bytes, sum.steps, sum.hyp_count, sum.has_classical, sum.is_counterexample
    ));
    out.push_str(&format!(
        "Cards: {} | Receipt chain: {} (records={})\n",
        input.module.cards.len(),
        rcp_status,
        rcp_count
    ));
    if rcp_status == "verified" && input.expected_qir_sha3.is_some() {
        out.push_str(&format!("Receipt module link: {link_msg}\n"));
    }

    match &input.module.fn_why {
        Some(w) => out.push_str(&format!("Rationale [author note, non-verified]: {w}\n")),
        None => out.push_str(&format!("Rationale: {NO_RATIONALE_FALLBACK}\n")),
    }
    if let Some(cx) = input.counterexample_note {
        out.push_str(&format!("Linked counterexample: {cx}\n"));
    }

    if audit {
        out.push_str("--- Per-Qn Cards (audit) ---\n");
        for c in &input.module.cards {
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

        out.push_str("--- QNL\\0WTC Proof Steps (audit) ---\n");
        out.push_str(&format!("claim_digest=0x{}\n", &sum.claim_digest_hex[..16]));
        for s in &proof.steps {
            let goal = String::from_utf8_lossy(&s.goal_bytes);
            let prems = if s.premises.is_empty() {
                "none".to_string()
            } else {
                s.premises
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            };
            let note = input
                .step_why
                .get(&s.step_id)
                .map(|w| format!("[author note, non-verified] {w}"))
                .unwrap_or_else(|| NO_RATIONALE_FALLBACK.to_string());
            out.push_str(&format!(
                "S{} rule={} prems=[{}] goal=\"{}\" | why={note}\n",
                s.step_id,
                rule_name(s.rule_tag),
                prems,
                goal
            ));
        }
        if let Some(doc) = input.receipt_doc {
            out.push_str("--- Receipt Chain (audit) ---\n");
            for line in doc.lines().skip(1) {
                if !line.trim().is_empty() {
                    out.push_str(line);
                    out.push('\n');
                }
            }
        }
    }

    out.push_str("Honest Boundaries:\n");
    if sum.has_classical {
        out.push_str("- [classical] step present: pure Prop only, NOT extractable to runtime.\n");
    }
    if rcp_status != "verified" {
        out.push_str("- No verified empirical receipt attached for silicon bounds.\n");
    }
    if link_mismatch {
        out.push_str("- WARNING: attached receipt record(s) belong to a different QIR digest.\n");
    }
    out.push_str("- Author why= notes are non-hashed and non-verified prose.\n");
    out.push_str("- Deductive proof holds within model assumptions; Goedel/Richardson limits apply.\n");
    Ok((out, sum))
}

pub fn render_full_summary(
    input: &FullExposureInput<'_>,
    rule_revoked: &[&str],
) -> Result<String, String> {
    render_sheet(input, false, rule_revoked).map(|(s, _)| s)
}

pub fn render_full_audit(
    input: &FullExposureInput<'_>,
    rule_revoked: &[&str],
) -> Result<String, String> {
    render_sheet(input, true, rule_revoked).map(|(s, _)| s)
}

fn demo_wtc() -> Vec<u8> {
    let final_goal = b"div_qr(6, 2).rem = 0";
    let proof = WtcProof {
        flags: 0,
        kernel_version: 1,
        claim_digest: TaggedDigest {
            alg_id: ALG_SHA3_256,
            digest: sha3_256(final_goal).to_vec(),
        },
        hyps: vec![TaggedDigest {
            alg_id: ALG_SHA3_256,
            digest: sha3_256(b"den != 0").to_vec(),
        }],
        steps: vec![
            ProofStep {
                step_id: 0,
                rule_tag: RULE_HYP_REF,
                premises: vec![],
                goal_bytes: b"den != 0".to_vec(),
                aux_bytes: 0u16.to_le_bytes().to_vec(),
            },
            ProofStep {
                step_id: 1,
                rule_tag: RULE_REWRITE_QBYPASS,
                premises: vec![0],
                goal_bytes: b"6 = 3 * 2 + 0".to_vec(),
                aux_bytes: b"div_one_exact".to_vec(),
            },
            ProofStep {
                step_id: 2,
                rule_tag: RULE_REFL,
                premises: vec![1],
                goal_bytes: final_goal.to_vec(),
                aux_bytes: vec![],
            },
        ],
    };
    encode_wtc_proof(&proof)
}

pub fn run_expose_full_with_receipt(receipt_path: Option<&str>) -> Result<String, String> {
    let src = std::fs::read_to_string("../examples/01_div_qr_exact_int.qnl")
        .map_err(|e| format!("io: {e}"))?;
    let module = extract_exposure(&src)?;
    let expected_sha16 = lower_qexpr_to_qir(&src)
        .ok()
        .map(|m| {
            let dig = to_hex(&sha3_256(&encode_module_qir(&m)));
            format!("0x{}", &dig[..16])
        });
    let wtc = demo_wtc();
    let rcp_doc = match receipt_path {
        Some(p) => std::fs::read_to_string(p).map_err(|e| format!("io {p}: {e}"))?,
        None => {
            let st = Stats {
                min_ms: 0.002,
                p50_ms: 0.002,
                p99_ms: 0.002,
                max_ms: 0.002,
                var: 0.0,
            };
            let (doc, _tip) = build_receipt_doc(&[("eval_examples_exact", "Val", &st)]);
            doc
        }
    };
    let mut step_why = HashMap::new();
    step_why.insert(0u32, "Precondition prevents Trap(DivByZero)".to_string());
    // Intentionally leave step 1 and 2 without why= to test exact fallback.
    let input = FullExposureInput {
        module: &module,
        wtc_bytes: &wtc,
        step_why: &step_why,
        receipt_doc: Some(&rcp_doc),
        counterexample_note: Some("den=0 triggers Halted(Trap(DivByZero))"),
        expected_qir_sha3: expected_sha16.as_deref(),
    };
    let _ = render_full_summary(&input, &[])?;
    render_full_audit(&input, &[])
}

pub fn render_expose_with_attachments(
    src: &str,
    file_path: Option<&Path>,
    audit: bool,
    receipt_doc: Option<&str>,
    wtc_bytes: Option<&[u8]>,
) -> Result<String, String> {
    let module = extract_exposure(src)?;
    let expected_sha16 = lower_qexpr_for_expose(src, file_path)
        .ok()
        .map(|m| format!("0x{}", &to_hex(&sha3_256(&encode_module_qir(&m)))[..16]));
    let mut out = if audit {
        render_manifest_audit_at(src, &module, file_path)
    } else {
        render_manifest_summary_at(src, &module, file_path)
    };
    if let Some(doc) = receipt_doc {
        let (rcp_status, rcp_count) = check_receipt_status(Some(doc));
        let (link_msg, link_mismatch) = if rcp_status == "verified" {
            check_receipt_module_link(Some(doc), expected_sha16.as_deref())
        } else {
            ("unchecked".to_string(), false)
        };
        out.push_str(&format!(
            "Receipt check: status={rcp_status} records={rcp_count} link={link_msg}\n"
        ));
        if rcp_status != "verified" || link_mismatch {
            return Err(out);
        }
    }
    if let Some(wtc) = wtc_bytes {
        let step_why = HashMap::new();
        let input = FullExposureInput {
            module: &module,
            wtc_bytes: wtc,
            step_why: &step_why,
            receipt_doc,
            counterexample_note: None,
            expected_qir_sha3: expected_sha16.as_deref(),
        };
        let sheet = if audit {
            render_full_audit(&input, &[])?
        } else {
            render_full_summary(&input, &[])?
        };
        out.push_str(&sheet);
    }
    Ok(out)
}

pub fn run_expose_full_demo() -> Result<String, String> {
    run_expose_full_with_receipt(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wtc::{FLAG_CLASSICAL, RULE_CHOICE_DUALITY};

    #[test]
    fn summary_hides_hashes_and_audit_includes_all_sections() {
        let src = std::fs::read_to_string("../examples/01_div_qr_exact_int.qnl").unwrap();
        let module = extract_exposure(&src).unwrap();
        let wtc = demo_wtc();
        let st = Stats {
            min_ms: 0.002,
            p50_ms: 0.002,
            p99_ms: 0.002,
            max_ms: 0.002,
            var: 0.0,
        };
        let (rcp_doc, _) = build_receipt_doc(&[("ex", "Val", &st)]);
        let step_why = HashMap::new();
        let input = FullExposureInput {
            module: &module,
            wtc_bytes: &wtc,
            step_why: &step_why,
            receipt_doc: Some(&rcp_doc),
            counterexample_note: None,
            expected_qir_sha3: None,
        };
        let sum = render_full_summary(&input, &[]).unwrap();
        assert!(!sum.contains("sha3-256=0x"));
        assert!(sum.contains("Honest Boundaries:"));

        let aud = render_full_audit(&input, &[]).unwrap();
        assert!(aud.contains("sha3-256=0x"));
        assert!(aud.contains("QNL\\0WTC Proof Steps"));
        assert!(aud.contains("Receipt Chain (audit)"));
        assert!(aud.contains(NO_RATIONALE_FALLBACK));
    }

    #[test]
    fn classical_flag_surfaces_in_honest_boundaries() {
        let src = std::fs::read_to_string("../examples/01_div_qr_exact_int.qnl").unwrap();
        let module = extract_exposure(&src).unwrap();
        let goal = b"exists phi, spectral(phi)";
        let cproof = WtcProof {
            flags: FLAG_CLASSICAL,
            kernel_version: 1,
            claim_digest: TaggedDigest {
                alg_id: ALG_SHA3_256,
                digest: sha3_256(goal).to_vec(),
            },
            hyps: vec![],
            steps: vec![
                ProofStep {
                    step_id: 0,
                    rule_tag: RULE_HYP_REF,
                    premises: vec![],
                    goal_bytes: b"precond".to_vec(),
                    aux_bytes: vec![],
                },
                ProofStep {
                    step_id: 1,
                    rule_tag: RULE_CHOICE_DUALITY,
                    premises: vec![0],
                    goal_bytes: goal.to_vec(),
                    aux_bytes: vec![0x01],
                },
            ],
        };
        let cbin = encode_wtc_proof(&cproof);
        let step_why = HashMap::new();
        let input = FullExposureInput {
            module: &module,
            wtc_bytes: &cbin,
            step_why: &step_why,
            receipt_doc: None,
            counterexample_note: None,
            expected_qir_sha3: None,
        };
        let sum = render_full_summary(&input, &[]).unwrap();
        assert!(sum.contains("NOT extractable to runtime"));
        assert!(sum.contains("No verified empirical receipt attached"));
    }

    #[test]
    fn loads_disk_receipt_and_flags_tampered_chain() {
        let st = Stats {
            min_ms: 0.010,
            p50_ms: 0.012,
            p99_ms: 0.015,
            max_ms: 0.015,
            var: 0.000001,
        };
        let (rcp_doc, _) = build_receipt_doc(&[("disk_test_op", "Val", &st)]);
        let dir = std::env::temp_dir();
        let good_path = dir.join("cdqn_m13b_good.qnl.receipt");
        let bad_path = dir.join("cdqn_m13b_bad.qnl.receipt");
        std::fs::write(&good_path, &rcp_doc).unwrap();
        let tampered = rcp_doc.replace("disk_test_op", "tampered_op");
        std::fs::write(&bad_path, &tampered).unwrap();

        assert_eq!(
            run_expose_full_demo().unwrap(),
            run_expose_full_with_receipt(None).unwrap()
        );
        let good_out = run_expose_full_with_receipt(good_path.to_str()).unwrap();
        assert!(good_out.contains("Receipt chain: verified (records=1)"));
        assert!(good_out.contains("name=disk_test_op"));

        let bad_out = run_expose_full_with_receipt(bad_path.to_str()).unwrap();
        assert!(bad_out.contains("Receipt chain: INVALID_CHAIN (records=0)"));
        assert!(bad_out.contains("No verified empirical receipt attached"));

        let _ = std::fs::remove_file(&good_path);
        let _ = std::fs::remove_file(&bad_path);
    }

    #[test]
    fn receipt_module_link_detects_match_mismatch_and_unpinned() {
        let src = std::fs::read_to_string("../examples/01_div_qr_exact_int.qnl").unwrap();
        let module = extract_exposure(&src).unwrap();
        let wtc = demo_wtc();
        let step_why = HashMap::new();
        let expected_dig = to_hex(&sha3_256(&encode_module_qir(&lower_qexpr_to_qir(&src).unwrap())));
        let expected_tag = format!("0x{}", &expected_dig[..16]);

        let dir = std::env::temp_dir();
        let p_match = dir.join("cdqn_m26b_match.qnl.receipt");
        let p_mis = dir.join("cdqn_m26b_mis.qnl.receipt");
        let _ = std::fs::remove_file(&p_match);
        let _ = std::fs::remove_file(&p_mis);

        crate::receipt::append_receipt_record(
            p_match.to_str().unwrap(),
            &format!("qir_sha3={expected_tag} outcome=Val"),
        )
        .unwrap();
        let doc_match = std::fs::read_to_string(&p_match).unwrap();
        let out_match = render_full_summary(
            &FullExposureInput {
                module: &module,
                wtc_bytes: &wtc,
                step_why: &step_why,
                receipt_doc: Some(&doc_match),
                counterexample_note: None,
                expected_qir_sha3: Some(&expected_tag),
            },
            &[],
        )
        .unwrap();
        assert!(out_match.contains(&format!("Receipt module link: matched (qir_sha3={expected_tag})")));
        assert!(!out_match.contains("WARNING: attached receipt record(s)"));

        crate::receipt::append_receipt_record(
            p_mis.to_str().unwrap(),
            "qir_sha3=0xdeadbeefcafebabe outcome=Val",
        )
        .unwrap();
        let doc_mis = std::fs::read_to_string(&p_mis).unwrap();
        let out_mis = render_full_summary(
            &FullExposureInput {
                module: &module,
                wtc_bytes: &wtc,
                step_why: &step_why,
                receipt_doc: Some(&doc_mis),
                counterexample_note: None,
                expected_qir_sha3: Some(&expected_tag),
            },
            &[],
        )
        .unwrap();
        assert!(out_mis.contains("Receipt module link: MISMATCH"));
        assert!(out_mis.contains("WARNING: attached receipt record(s) belong to a different QIR digest."));

        let _ = std::fs::remove_file(&p_match);
        let _ = std::fs::remove_file(&p_mis);
    }

    #[test]
    fn m32_expose_with_attachments_checks_receipt_wtc_and_mismatch() {
        let p = Path::new("../examples/08_import_module.qnl");
        let src = std::fs::read_to_string(p).unwrap();
        let wtc = demo_wtc();
        let rcp_path = std::env::temp_dir().join("cdqn_m32_ex08.qnl.receipt");
        let _ = std::fs::remove_file(&rcp_path);
        crate::receipt::append_receipt_record(
            rcp_path.to_str().unwrap(),
            "file=examples/08_import_module.qnl qir_sha3=0x135421a7bc7532da outcome=Val",
        )
        .unwrap();
        let rcp_ok = std::fs::read_to_string(&rcp_path).unwrap();

        let out = render_expose_with_attachments(&src, Some(p), true, Some(&rcp_ok), Some(&wtc)).unwrap();
        assert!(out.contains("qir_sha3=0x135421a7bc7532da"), "{out}");
        assert!(out.contains("pcr_prev=0x"), "{out}");
        assert!(out.contains("Receipt check: status=verified records=1 link=matched (qir_sha3=0x135421a7bc7532da)"), "{out}");
        assert!(out.contains("QNL\\0WTC Proof Steps"), "{out}");

        // Receipt-only (no WTC) passes when matched, fails on tampered chain or wrong qir_sha3.
        let rcp_only = render_expose_with_attachments(&src, Some(p), false, Some(&rcp_ok), None).unwrap();
        assert!(rcp_only.contains("link=matched (qir_sha3=0x135421a7bc7532da)"));

        let tampered_rcp = rcp_ok.replace("outcome=Val", "outcome=Trap");
        assert!(render_expose_with_attachments(&src, Some(p), false, Some(&tampered_rcp), None).is_err());

        let wrong_rcp_path = std::env::temp_dir().join("cdqn_m32_ex08_bad.qnl.receipt");
        let _ = std::fs::remove_file(&wrong_rcp_path);
        crate::receipt::append_receipt_record(
            wrong_rcp_path.to_str().unwrap(),
            "file=examples/08_import_module.qnl qir_sha3=0xdeadbeefcafebabe outcome=Val",
        )
        .unwrap();
        let wrong_rcp = std::fs::read_to_string(&wrong_rcp_path).unwrap();
        assert!(render_expose_with_attachments(&src, Some(p), false, Some(&wrong_rcp), None).is_err());

        let _ = std::fs::remove_file(&rcp_path);
        let _ = std::fs::remove_file(&wrong_rcp_path);
    }
}
