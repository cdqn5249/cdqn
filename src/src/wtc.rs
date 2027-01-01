//! `QNL\0WTC` binary proof-term codec and linear-time deterministic verifier
//! (Spec 18 v2). Pure Rust std, zero external crates, zero unsafe code.

use crate::kernel::{encode_wtc_witness, verify_wtc_header};
use crate::receipt::{sha3_256, to_hex};

pub const ALG_SHA3_256: u8 = 0x02;
pub const FLAG_CLASSICAL: u8 = 0x01;
pub const FLAG_COUNTEREXAMPLE: u8 = 0x02;

// Constructive rules (0x01..=0x18, Spec 18 v2 §2)
pub const RULE_HYP_REF: u8 = 0x01;
pub const RULE_REFL: u8 = 0x02;
pub const RULE_REWRITE_QBYPASS: u8 = 0x11;
pub const RULE_APPLY_LEMMA: u8 = 0x12;
pub const RULE_MOD_RING_EQ: u8 = 0x15;
pub const RULE_HENSEL_LIFT: u8 = 0x16;
pub const RULE_CRT_RECON: u8 = 0x17;
pub const RULE_VP_ULTRAMETRIC: u8 = 0x18;

// Classical rules (0x80..=0x82, Spec 18 v2 §2)
pub const RULE_LEM: u8 = 0x80;
pub const RULE_BY_CONTRA: u8 = 0x81;
pub const RULE_CHOICE_DUALITY: u8 = 0x82;

// choice_duality schema IDs (Spec 18 v2 §3 rule 6)
pub const CHOICE_SCHEMA_HAHN_BANACH: u8 = 0x01;
pub const CHOICE_SCHEMA_COMPACTNESS: u8 = 0x02;
pub const CHOICE_SCHEMA_DUAL_CONE: u8 = 0x03;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WtcError {
    BadHeader(String),
    Eof,
    TrailingBytes,
    EmptyProof,
    UnknownRuleTag(u8),
    CyclicOrBadStepId(u32),
    ClassicalFlagMismatch,
    ClassicalNotExtractable,
    RevokedRule(String),
    ClaimDigestMismatch,
    UnsupportedClaimAlg(u8),
    InvalidAuxUtf8,
    InvalidChoiceDualitySchema(Option<u8>),
    ChoiceDualityMissingPremise,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaggedDigest {
    pub alg_id: u8,
    pub digest: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofStep {
    pub step_id: u32,
    pub rule_tag: u8,
    pub premises: Vec<u32>,
    pub goal_bytes: Vec<u8>,
    pub aux_bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WtcProof {
    pub flags: u8,
    pub kernel_version: u32,
    pub claim_digest: TaggedDigest,
    pub hyps: Vec<TaggedDigest>,
    pub steps: Vec<ProofStep>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedProofSummary {
    pub total_bytes: usize,
    pub steps: usize,
    pub has_classical: bool,
    pub is_counterexample: bool,
    pub hyp_count: usize,
    pub kernel_version: u32,
    pub claim_digest_hex: String,
}

fn is_valid_rule_tag(tag: u8) -> bool {
    (0x01..=0x18).contains(&tag) || (0x80..=0x82).contains(&tag)
}

fn is_classical_tag(tag: u8) -> bool {
    (0x80..=0x8F).contains(&tag)
}

fn put_u16(b: &mut Vec<u8>, v: u16) {
    b.extend_from_slice(&v.to_le_bytes());
}
fn put_u32(b: &mut Vec<u8>, v: u32) {
    b.extend_from_slice(&v.to_le_bytes());
}
fn put_digest(b: &mut Vec<u8>, d: &TaggedDigest) {
    b.push(d.alg_id);
    put_u16(b, d.digest.len() as u16);
    b.extend_from_slice(&d.digest);
}

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    fn checked_count(&self, count: usize, min_entry_bytes: usize) -> Result<usize, WtcError> {
        let rem = self.buf.len().saturating_sub(self.pos);
        let needed = count.checked_mul(min_entry_bytes).ok_or(WtcError::Eof)?;
        if needed > rem {
            return Err(WtcError::Eof);
        }
        Ok(count)
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], WtcError> {
        let end = self.pos.checked_add(n).ok_or(WtcError::Eof)?;
        if end > self.buf.len() {
            return Err(WtcError::Eof);
        }
        let s = &self.buf[self.pos..end];
        self.pos = end;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, WtcError> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, WtcError> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, WtcError> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn digest(&mut self) -> Result<TaggedDigest, WtcError> {
        let alg_id = self.u8()?;
        let len = self.u16()? as usize;
        let digest = self.take(len)?.to_vec();
        Ok(TaggedDigest { alg_id, digest })
    }
}

pub fn encode_wtc_proof(p: &WtcProof) -> Vec<u8> {
    let mut buf = Vec::new();
    buf.push(p.flags);
    put_u32(&mut buf, p.kernel_version);
    put_digest(&mut buf, &p.claim_digest);
    put_u16(&mut buf, p.hyps.len() as u16);
    for h in &p.hyps {
        put_digest(&mut buf, h);
    }
    put_u32(&mut buf, p.steps.len() as u32);
    for s in &p.steps {
        put_u32(&mut buf, s.step_id);
        buf.push(s.rule_tag);
        put_u16(&mut buf, s.premises.len() as u16);
        for &pr in &s.premises {
            put_u32(&mut buf, pr);
        }
        put_u32(&mut buf, s.goal_bytes.len() as u32);
        buf.extend_from_slice(&s.goal_bytes);
        put_u32(&mut buf, s.aux_bytes.len() as u32);
        buf.extend_from_slice(&s.aux_bytes);
    }
    encode_wtc_witness(&buf)
}

pub fn decode_wtc_proof(bytes: &[u8]) -> Result<WtcProof, WtcError> {
    let payload = verify_wtc_header(bytes).map_err(|e| WtcError::BadHeader(format!("{e:?}")))?;
    let mut r = Reader::new(payload);
    let flags = r.u8()?;
    let kernel_version = r.u32()?;
    let claim_digest = r.digest()?;
    let h_raw = r.u16()? as usize;
    let h_cnt = r.checked_count(h_raw, 3)?;
    let mut hyps = Vec::with_capacity(h_cnt);
    for _ in 0..h_cnt {
        hyps.push(r.digest()?);
    }
    let s_raw = r.u32()? as usize;
    let s_cnt = r.checked_count(s_raw, 15)?;
    let mut steps = Vec::with_capacity(s_cnt);
    for _ in 0..s_cnt {
        let step_id = r.u32()?;
        let rule_tag = r.u8()?;
        let p_raw = r.u16()? as usize;
        let p_cnt = r.checked_count(p_raw, 4)?;
        let mut premises = Vec::with_capacity(p_cnt);
        for _ in 0..p_cnt {
            premises.push(r.u32()?);
        }
        let g_len = r.u32()? as usize;
        let goal_bytes = r.take(g_len)?.to_vec();
        let a_len = r.u32()? as usize;
        let aux_bytes = r.take(a_len)?.to_vec();
        steps.push(ProofStep {
            step_id,
            rule_tag,
            premises,
            goal_bytes,
            aux_bytes,
        });
    }
    if r.pos != payload.len() {
        return Err(WtcError::TrailingBytes);
    }
    Ok(WtcProof {
        flags,
        kernel_version,
        claim_digest,
        hyps,
        steps,
    })
}

/// Deterministic O(size) verification of Spec 18 v2 proof terms.
pub fn verify_wtc_proof(
    bytes: &[u8],
    rule_revoked: &[&str],
    for_runtime_extract: bool,
) -> Result<VerifiedProofSummary, WtcError> {
    let proof = decode_wtc_proof(bytes)?;
    if proof.steps.is_empty() {
        return Err(WtcError::EmptyProof);
    }
    let mut saw_classical = false;
    for (idx, s) in proof.steps.iter().enumerate() {
        if !is_valid_rule_tag(s.rule_tag) {
            return Err(WtcError::UnknownRuleTag(s.rule_tag));
        }
        if s.step_id != idx as u32 {
            return Err(WtcError::CyclicOrBadStepId(s.step_id));
        }
        for &pr in &s.premises {
            if pr >= s.step_id {
                return Err(WtcError::CyclicOrBadStepId(pr));
            }
        }
        if is_classical_tag(s.rule_tag) {
            saw_classical = true;
        }
        if s.rule_tag == RULE_REWRITE_QBYPASS {
            let rule_id =
                std::str::from_utf8(&s.aux_bytes).map_err(|_| WtcError::InvalidAuxUtf8)?;
            if rule_revoked.contains(&rule_id) {
                return Err(WtcError::RevokedRule(rule_id.to_string()));
            }
        }
        if s.rule_tag == RULE_CHOICE_DUALITY {
            match s.aux_bytes.first().copied() {
                Some(
                    CHOICE_SCHEMA_HAHN_BANACH
                    | CHOICE_SCHEMA_COMPACTNESS
                    | CHOICE_SCHEMA_DUAL_CONE,
                ) => {}
                other => return Err(WtcError::InvalidChoiceDualitySchema(other)),
            }
            if s.premises.is_empty() {
                return Err(WtcError::ChoiceDualityMissingPremise);
            }
        }
    }
    let flag_classical = (proof.flags & FLAG_CLASSICAL) != 0;
    if flag_classical != saw_classical {
        return Err(WtcError::ClassicalFlagMismatch);
    }
    if for_runtime_extract && flag_classical {
        return Err(WtcError::ClassicalNotExtractable);
    }
    if proof.claim_digest.alg_id != ALG_SHA3_256 {
        return Err(WtcError::UnsupportedClaimAlg(proof.claim_digest.alg_id));
    }
    let final_goal = &proof.steps.last().unwrap().goal_bytes;
    let actual = sha3_256(final_goal);
    if proof.claim_digest.digest.as_slice() != actual {
        return Err(WtcError::ClaimDigestMismatch);
    }
    Ok(VerifiedProofSummary {
        total_bytes: bytes.len(),
        steps: proof.steps.len(),
        has_classical: flag_classical,
        is_counterexample: (proof.flags & FLAG_COUNTEREXAMPLE) != 0,
        hyp_count: proof.hyps.len(),
        kernel_version: proof.kernel_version,
        claim_digest_hex: to_hex(&actual),
    })
}

fn make_claim_digest(goal: &[u8]) -> TaggedDigest {
    TaggedDigest {
        alg_id: ALG_SHA3_256,
        digest: sha3_256(goal).to_vec(),
    }
}

pub fn run_wtc_demo() -> Result<String, WtcError> {
    let final_goal = b"mul_chk(x, 1) = x";
    let constructive = WtcProof {
        flags: 0,
        kernel_version: 1,
        claim_digest: make_claim_digest(final_goal),
        hyps: vec![make_claim_digest(b"pure(x) && trap_free(x)")],
        steps: vec![
            ProofStep {
                step_id: 0,
                rule_tag: RULE_HYP_REF,
                premises: vec![],
                goal_bytes: b"pure(x) && trap_free(x)".to_vec(),
                aux_bytes: 0u16.to_le_bytes().to_vec(),
            },
            ProofStep {
                step_id: 1,
                rule_tag: RULE_REWRITE_QBYPASS,
                premises: vec![0],
                goal_bytes: b"mul_chk(x, 1) == x".to_vec(),
                aux_bytes: b"mul_one_scaled".to_vec(),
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
    let bin = encode_wtc_proof(&constructive);
    let sum = verify_wtc_proof(&bin, &[], true)?;

    let class_goal = b"exists phi, spectral(phi)";
    let classical = WtcProof {
        flags: FLAG_CLASSICAL,
        kernel_version: 1,
        claim_digest: make_claim_digest(class_goal),
        hyps: vec![make_claim_digest(b"sublinear_bound(phi)")],
        steps: vec![
            ProofStep {
                step_id: 0,
                rule_tag: RULE_HYP_REF,
                premises: vec![],
                goal_bytes: b"sublinear_bound(phi)".to_vec(),
                aux_bytes: 0u16.to_le_bytes().to_vec(),
            },
            ProofStep {
                step_id: 1,
                rule_tag: RULE_CHOICE_DUALITY,
                premises: vec![0],
                goal_bytes: class_goal.to_vec(),
                aux_bytes: vec![CHOICE_SCHEMA_HAHN_BANACH],
            },
        ],
    };
    let cbin = encode_wtc_proof(&classical);
    let class_prop_ok = verify_wtc_proof(&cbin, &[], false).is_ok();
    let class_extract_blocked = matches!(
        verify_wtc_proof(&cbin, &[], true),
        Err(WtcError::ClassicalNotExtractable)
    );
    let _ = (
        RULE_APPLY_LEMMA,
        RULE_LEM,
        RULE_BY_CONTRA,
        RULE_MOD_RING_EQ,
        RULE_HENSEL_LIFT,
        RULE_CRT_RECON,
        RULE_VP_ULTRAMETRIC,
        CHOICE_SCHEMA_COMPACTNESS,
        CHOICE_SCHEMA_DUAL_CONE,
    );
    Ok(format!(
        "OK wtc_demo: bytes={} steps={} classical={} claim=0x{} class_prop_ok={} class_extract_blocked={}",
        sum.total_bytes,
        sum.steps,
        sum.has_classical,
        &sum.claim_digest_hex[..16],
        class_prop_ok,
        class_extract_blocked
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_cycle_and_bad_step_id() {
        let g = b"g";
        let p = WtcProof {
            flags: 0,
            kernel_version: 1,
            claim_digest: make_claim_digest(g),
            hyps: vec![],
            steps: vec![ProofStep {
                step_id: 0,
                rule_tag: RULE_APPLY_LEMMA,
                premises: vec![0], // self-loop cycle
                goal_bytes: g.to_vec(),
                aux_bytes: vec![],
            }],
        };
        assert_eq!(
            verify_wtc_proof(&encode_wtc_proof(&p), &[], false),
            Err(WtcError::CyclicOrBadStepId(0))
        );
    }

    #[test]
    fn rejects_hidden_classical_and_blocks_runtime_extract() {
        let g = b"p_or_not_p";
        let hidden = WtcProof {
            flags: 0, // lied: forgot FLAG_CLASSICAL
            kernel_version: 1,
            claim_digest: make_claim_digest(g),
            hyps: vec![],
            steps: vec![ProofStep {
                step_id: 0,
                rule_tag: RULE_LEM,
                premises: vec![],
                goal_bytes: g.to_vec(),
                aux_bytes: vec![],
            }],
        };
        assert_eq!(
            verify_wtc_proof(&encode_wtc_proof(&hidden), &[], false),
            Err(WtcError::ClassicalFlagMismatch)
        );
        let honest = WtcProof {
            flags: FLAG_CLASSICAL,
            ..hidden
        };
        assert!(verify_wtc_proof(&encode_wtc_proof(&honest), &[], false).is_ok());
        assert_eq!(
            verify_wtc_proof(&encode_wtc_proof(&honest), &[], true),
            Err(WtcError::ClassicalNotExtractable)
        );
        let _ = (RULE_BY_CONTRA, RULE_APPLY_LEMMA, RULE_LEM);
    }

    #[test]
    fn rejects_revoked_rule_and_claim_mismatch() {
        let g = b"0";
        let p = WtcProof {
            flags: 0,
            kernel_version: 1,
            claim_digest: make_claim_digest(g),
            hyps: vec![],
            steps: vec![ProofStep {
                step_id: 0,
                rule_tag: RULE_REWRITE_QBYPASS,
                premises: vec![],
                goal_bytes: g.to_vec(),
                aux_bytes: b"mul_zero_pure".to_vec(),
            }],
        };
        assert_eq!(
            verify_wtc_proof(&encode_wtc_proof(&p), &["mul_zero_pure"], true),
            Err(WtcError::RevokedRule("mul_zero_pure".into()))
        );
        let bad = WtcProof {
            claim_digest: make_claim_digest(b"different_goal"),
            ..p
        };
        assert_eq!(
            verify_wtc_proof(&encode_wtc_proof(&bad), &[], true),
            Err(WtcError::ClaimDigestMismatch)
        );
    }

    #[test]
    fn spec18_v2_qm_tags_and_choice_duality_schema() {
        for tag in [
            RULE_MOD_RING_EQ,
            RULE_HENSEL_LIFT,
            RULE_CRT_RECON,
            RULE_VP_ULTRAMETRIC,
        ] {
            let g = b"qm_step";
            let p = WtcProof {
                flags: 0,
                kernel_version: 1,
                claim_digest: make_claim_digest(g),
                hyps: vec![],
                steps: vec![ProofStep {
                    step_id: 0,
                    rule_tag: tag,
                    premises: vec![],
                    goal_bytes: g.to_vec(),
                    aux_bytes: vec![],
                }],
            };
            assert!(verify_wtc_proof(&encode_wtc_proof(&p), &[], true).is_ok());
        }

        let g = b"exists phi, spectral(phi)";
        let hyp = ProofStep {
            step_id: 0,
            rule_tag: RULE_HYP_REF,
            premises: vec![],
            goal_bytes: b"precond".to_vec(),
            aux_bytes: vec![],
        };
        let empty_aux = WtcProof {
            flags: FLAG_CLASSICAL,
            kernel_version: 1,
            claim_digest: make_claim_digest(g),
            hyps: vec![],
            steps: vec![
                hyp.clone(),
                ProofStep {
                    step_id: 1,
                    rule_tag: RULE_CHOICE_DUALITY,
                    premises: vec![0],
                    goal_bytes: g.to_vec(),
                    aux_bytes: vec![],
                },
            ],
        };
        assert_eq!(
            verify_wtc_proof(&encode_wtc_proof(&empty_aux), &[], false),
            Err(WtcError::InvalidChoiceDualitySchema(None))
        );
        let bad_schema = WtcProof {
            steps: vec![
                hyp.clone(),
                ProofStep {
                    step_id: 1,
                    rule_tag: RULE_CHOICE_DUALITY,
                    premises: vec![0],
                    goal_bytes: g.to_vec(),
                    aux_bytes: vec![0x09],
                },
            ],
            ..empty_aux.clone()
        };
        assert_eq!(
            verify_wtc_proof(&encode_wtc_proof(&bad_schema), &[], false),
            Err(WtcError::InvalidChoiceDualitySchema(Some(0x09)))
        );
        let no_prem = WtcProof {
            steps: vec![ProofStep {
                step_id: 0,
                rule_tag: RULE_CHOICE_DUALITY,
                premises: vec![],
                goal_bytes: g.to_vec(),
                aux_bytes: vec![CHOICE_SCHEMA_HAHN_BANACH],
            }],
            ..empty_aux.clone()
        };
        assert_eq!(
            verify_wtc_proof(&encode_wtc_proof(&no_prem), &[], false),
            Err(WtcError::ChoiceDualityMissingPremise)
        );
        let valid = WtcProof {
            steps: vec![
                hyp,
                ProofStep {
                    step_id: 1,
                    rule_tag: RULE_CHOICE_DUALITY,
                    premises: vec![0],
                    goal_bytes: g.to_vec(),
                    aux_bytes: vec![CHOICE_SCHEMA_HAHN_BANACH],
                },
            ],
            ..empty_aux
        };
        assert!(verify_wtc_proof(&encode_wtc_proof(&valid), &[], false).is_ok());
        assert_eq!(
            verify_wtc_proof(&encode_wtc_proof(&valid), &[], true),
            Err(WtcError::ClassicalNotExtractable)
        );
    }

    #[test]
    fn m34_decode_rejects_oom_count_bombs() {
        // Huge h_cnt (0xFFFF) with empty tail must return Err(Eof), never OOM/panic.
        let mut bad_h = vec![0u8]; // flags
        bad_h.extend_from_slice(&1u32.to_le_bytes()); // kernel_version
        bad_h.push(ALG_SHA3_256);
        bad_h.extend_from_slice(&0u16.to_le_bytes()); // claim len
        bad_h.extend_from_slice(&u16::MAX.to_le_bytes()); // h_cnt bomb
        assert_eq!(decode_wtc_proof(&encode_wtc_witness(&bad_h)), Err(WtcError::Eof));

        // Huge s_cnt (0xFFFF_FFFF) with empty tail must return Err(Eof), never OOM/panic.
        let mut bad_s = vec![0u8];
        bad_s.extend_from_slice(&1u32.to_le_bytes());
        bad_s.push(ALG_SHA3_256);
        bad_s.extend_from_slice(&0u16.to_le_bytes());
        bad_s.extend_from_slice(&0u16.to_le_bytes()); // h_cnt = 0
        bad_s.extend_from_slice(&u32::MAX.to_le_bytes()); // s_cnt bomb
        assert_eq!(decode_wtc_proof(&encode_wtc_witness(&bad_s)), Err(WtcError::Eof));
    }
}
