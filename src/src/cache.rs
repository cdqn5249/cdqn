//! Content-addressed opaque `Up_dep` cache over `QNL\0QIR` 19-byte framing
//! (Spec 06 v2 / Spec 10 v2 / Spec 11 v2). Zero external crates, zero unsafe code.

use std::fs;
use std::path::{Path, PathBuf};

use crate::exposer::extract_exposure;
use crate::receipt::{sha3_256, to_hex};
use crate::{encode_qir_header, parse_and_check_qir, LoadError, DEFAULT_ALG_ALLOWLIST};

const ALG_SHA3_256: u8 = 0x02;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheKeyInput {
    pub decl_qir_digest: String,
    pub up_dep_hashes: Vec<String>,
    pub unfolding_flags: String,
    pub dialect: String,
    pub kernel_version: String,
    pub profile_digest: String,
    pub evidence_or_receipt_tag: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CacheError {
    Load(LoadError),
    Io(String),
}

fn push_lp(buf: &mut Vec<u8>, s: &str) {
    buf.extend_from_slice(&(s.len() as u64).to_le_bytes());
    buf.extend_from_slice(s.as_bytes());
}

/// Length-prefixed canonical cache key (Spec 06 v2 §2).
/// Sorts `up_dep_hashes` canonically before hashing.
pub fn compute_cache_key(input: &CacheKeyInput) -> String {
    let mut deps = input.up_dep_hashes.clone();
    deps.sort();
    let mut buf = Vec::new();
    push_lp(&mut buf, &input.decl_qir_digest);
    buf.extend_from_slice(&(deps.len() as u64).to_le_bytes());
    for d in &deps {
        push_lp(&mut buf, d);
    }
    push_lp(&mut buf, &input.unfolding_flags);
    push_lp(&mut buf, &input.dialect);
    push_lp(&mut buf, &input.kernel_version);
    push_lp(&mut buf, &input.profile_digest);
    push_lp(&mut buf, &input.evidence_or_receipt_tag);
    to_hex(&sha3_256(&buf))
}

/// Computes canonical semantic declaration digest from `QNL:SRC:1` source
/// using per-Qn `card_hash`es (excludes `why=` and `#` comments).
pub fn decl_digest_from_src(src: &str) -> Result<String, String> {
    let exp = extract_exposure(src)?;
    let mut buf = Vec::new();
    push_lp(&mut buf, &exp.fn_name);
    buf.extend_from_slice(&(exp.cards.len() as u64).to_le_bytes());
    for c in &exp.cards {
        push_lp(&mut buf, &c.card_hash);
    }
    Ok(to_hex(&sha3_256(&buf)))
}

pub struct QirCache {
    dir: PathBuf,
}

impl QirCache {
    pub fn open(dir: impl AsRef<Path>) -> Result<Self, CacheError> {
        let d = dir.as_ref().to_path_buf();
        fs::create_dir_all(&d).map_err(|e| CacheError::Io(e.to_string()))?;
        Ok(Self { dir: d })
    }

    fn entry_path(&self, key_hex: &str) -> PathBuf {
        self.dir.join(format!("{key_hex}.qnl.ir"))
    }

    pub fn store(&self, key_hex: &str, opcode_payload: &[u8]) -> Result<(), CacheError> {
        let framed = encode_qir_header(ALG_SHA3_256, &[], opcode_payload);
        fs::write(self.entry_path(key_hex), framed).map_err(|e| CacheError::Io(e.to_string()))
    }

    pub fn load(
        &self,
        key_hex: &str,
        revoked_opcodes: &[u8],
    ) -> Result<Option<Vec<u8>>, CacheError> {
        let path = self.entry_path(key_hex);
        if !path.exists() {
            return Ok(None);
        }
        let bytes = fs::read(&path).map_err(|e| CacheError::Io(e.to_string()))?;
        let hdr = parse_and_check_qir(&bytes, DEFAULT_ALG_ALLOWLIST, revoked_opcodes)
            .map_err(CacheError::Load)?;
        Ok(Some(hdr.payload.to_vec()))
    }
}

pub fn run_cache_demo() -> Result<String, String> {
    let src = std::fs::read_to_string("../examples/01_div_qr_exact_int.qnl")
        .map_err(|e| format!("io: {e}"))?;
    let d1 = decl_digest_from_src(&src)?;
    let src_reworded = src
        .replace(
            "Inside Q, p/q is an integer iff remainder r is 0; den of 0 halts Trap(DivByZero)",
            "Different rationale note",
        )
        .replace("# Example 01", "# Updated comment");
    let d2 = decl_digest_from_src(&src_reworded)?;
    let src_edited_op = src.replace("cmp_eq(%r, %z)", "cmp_gt(%r, %z)");
    let d3 = decl_digest_from_src(&src_edited_op)?;

    let make_key = |decl: String| {
        compute_cache_key(&CacheKeyInput {
            decl_qir_digest: decl,
            up_dep_hashes: vec!["0xup0".into()],
            unfolding_flags: "opaque".into(),
            dialect: "local".into(),
            kernel_version: "qir-v1".into(),
            profile_digest: "0xprof0".into(),
            evidence_or_receipt_tag: "Unproved".into(),
        })
    };
    let k1 = make_key(d1);
    let k2 = make_key(d2);
    let k3 = make_key(d3);

    let dir = std::env::temp_dir().join("cdqn_cache_demo_m7");
    let _ = fs::remove_dir_all(&dir);
    let cache = QirCache::open(&dir).map_err(|e| format!("{e:?}"))?;
    // Store minimal opcode sequence: const (0x01), div_qr (0x09), cmp (0x0A), sub (0x07), ret (0x10)
    cache
        .store(&k1, &[0x01, 0x09, 0x0A, 0x07, 0x10])
        .map_err(|e| format!("{e:?}"))?;
    let hit_reword = cache.load(&k2, &[]).map_err(|e| format!("{e:?}"))?.is_some();
    let miss_op_edit = cache.load(&k3, &[]).map_err(|e| format!("{e:?}"))?.is_none();
    let revoked_err = cache.load(&k1, &[0x09]).is_err();
    let _ = fs::remove_dir_all(&dir);

    Ok(format!(
        "OK cache_demo: key=0x{} hit_on_why_edit={} miss_on_op_edit={} revoked_rejected={}",
        &k1[..16],
        hit_reword,
        miss_op_edit,
        revoked_err
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_input() -> CacheKeyInput {
        CacheKeyInput {
            decl_qir_digest: "decl1".into(),
            up_dep_hashes: vec!["u1".into(), "u2".into()],
            unfolding_flags: "opaque".into(),
            dialect: "local".into(),
            kernel_version: "1".into(),
            profile_digest: "p1".into(),
            evidence_or_receipt_tag: "Unproved".into(),
        }
    }

    #[test]
    fn length_prefix_prevents_concat_collision() {
        let mut a = base_input();
        a.dialect = "ab".into();
        a.kernel_version = "c".into();
        let mut b = base_input();
        b.dialect = "a".into();
        b.kernel_version = "bc".into();
        assert_ne!(compute_cache_key(&a), compute_cache_key(&b));
    }

    #[test]
    fn up_dep_dialect_kernel_and_profile_invalidate() {
        let k_base = compute_cache_key(&base_input());

        let mut k_reordered = base_input();
        k_reordered.up_dep_hashes = vec!["u2".into(), "u1".into()];
        assert_eq!(k_base, compute_cache_key(&k_reordered));

        let mut k_up = base_input();
        k_up.up_dep_hashes = vec!["u1".into(), "u2_changed".into()];
        assert_ne!(k_base, compute_cache_key(&k_up));

        let mut k_dial = base_input();
        k_dial.dialect = "contract".into();
        assert_ne!(k_base, compute_cache_key(&k_dial));

        let mut k_kern = base_input();
        k_kern.kernel_version = "2".into();
        assert_ne!(k_base, compute_cache_key(&k_kern));

        let mut k_prof = base_input();
        k_prof.profile_digest = "p2".into();
        assert_ne!(k_base, compute_cache_key(&k_prof));
    }

    #[test]
    fn store_load_and_opcode_revocation() {
        let dir = std::env::temp_dir().join("cdqn_cache_test_m7");
        let _ = fs::remove_dir_all(&dir);
        let cache = QirCache::open(&dir).unwrap();
        let key = compute_cache_key(&base_input());
        cache.store(&key, &[0x01, 0xF2, 0x10]).unwrap();
        assert_eq!(cache.load(&key, &[]).unwrap(), Some(vec![0x01, 0xF2, 0x10]));
        assert_eq!(
            cache.load(&key, &[0xF2]),
            Err(CacheError::Load(LoadError::RevokedOpcode(0xF2)))
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
