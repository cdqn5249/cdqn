//! Minimal durable `QNL\0WAL` CoW checkpoint/replay module (Spec 05 v2 / 11 v2).
//! Uses keyed SHA3-256 (`alg_id=0x02`) as Stage-0 integrity tag (production: HMAC/KMAC/Ed25519).
//! Zero external crates, zero unsafe code.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::receipt::{sha3_256, to_hex};

const WAL_MAGIC: &[u8; 7] = b"QNL\0WAL";
const WAL_VERSION: u8 = 0x01;
const ALG_SHA3_256: u8 = 0x02;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WalError {
    SecretNotPersistable,
    RecoveryExhausted,
    NoValidRoot,
    BadMagic,
    BadVersion(u8),
    BadAlg(u8),
    BadIntegrity,
    Malformed(&'static str),
    Io(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalRecord {
    pub wf_id: String,
    pub epoch: u64,
    pub qir_hash: String,
    pub completed_id: String,
    pub loop_path: String,
    pub result_val: String,
    pub steps_spent: u64,
    pub recovery_spent: u64,
    pub f_total_steps: u64,
    pub f_total_recovery: u64,
    pub parent_hash: String,
    pub is_secret: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RootSlot {
    pub gen: u64,
    pub epoch: u64,
    pub recovery_spent: u64,
    pub f_total_recovery: u64,
    pub record_hash: String,
}

fn push_lp(buf: &mut Vec<u8>, bytes: &[u8]) {
    buf.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
    buf.extend_from_slice(bytes);
}

fn keyed_mac(key: &[u8], payload: &[u8]) -> [u8; 32] {
    let mut buf = Vec::with_capacity(16 + key.len() + payload.len());
    push_lp(&mut buf, key);
    push_lp(&mut buf, payload);
    sha3_256(&buf)
}

fn wrap_binary(key: &[u8], payload: &[u8]) -> Vec<u8> {
    let mac = keyed_mac(key, payload);
    let mut out = Vec::with_capacity(19 + mac.len() + payload.len());
    out.extend_from_slice(WAL_MAGIC);
    out.push(WAL_VERSION);
    out.push(ALG_SHA3_256);
    out.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    out.extend_from_slice(&(mac.len() as u16).to_le_bytes());
    out.extend_from_slice(&mac);
    out.extend_from_slice(payload);
    out
}

fn unwrap_binary<'a>(key: &[u8], bytes: &'a [u8]) -> Result<&'a [u8], WalError> {
    if bytes.len() < 19 {
        return Err(WalError::Malformed("header too short"));
    }
    if &bytes[0..7] != WAL_MAGIC {
        return Err(WalError::BadMagic);
    }
    if bytes[7] != WAL_VERSION {
        return Err(WalError::BadVersion(bytes[7]));
    }
    if bytes[8] != ALG_SHA3_256 {
        return Err(WalError::BadAlg(bytes[8]));
    }
    let plen = u64::from_le_bytes(bytes[9..17].try_into().unwrap());
    let slen = u16::from_le_bytes(bytes[17..19].try_into().unwrap()) as usize;
    if slen != 32 {
        return Err(WalError::Malformed("expected 32B MAC"));
    }
    let plen_u = usize::try_from(plen).map_err(|_| WalError::Malformed("payload len overflow"))?;
    let sig_end = 19usize.checked_add(slen).ok_or(WalError::Malformed("len overflow"))?;
    let total = sig_end.checked_add(plen_u).ok_or(WalError::Malformed("len overflow"))?;
    if bytes.len() != total {
        return Err(WalError::Malformed("truncated or trailing bytes"));
    }
    let sig = &bytes[19..sig_end];
    let payload = &bytes[sig_end..total];
    let expected = keyed_mac(key, payload);
    if sig != expected {
        return Err(WalError::BadIntegrity);
    }
    Ok(payload)
}

fn write_synced(path: &Path, data: &[u8]) -> Result<(), WalError> {
    let mut f = File::create(path).map_err(|e| WalError::Io(e.to_string()))?;
    f.write_all(data).map_err(|e| WalError::Io(e.to_string()))?;
    f.sync_all().map_err(|e| WalError::Io(e.to_string()))?;
    Ok(())
}

fn serialize_record(r: &WalRecord) -> String {
    format!(
        "wf_id={}\nepoch={}\nqir_hash={}\ncompleted_id={}\nloop_path={}\n\
         result_val={}\nsteps_spent={}\nrecovery_spent={}\nf_total_steps={}\n\
         f_total_recovery={}\nparent_hash={}\n",
        r.wf_id,
        r.epoch,
        r.qir_hash,
        r.completed_id,
        r.loop_path,
        r.result_val,
        r.steps_spent,
        r.recovery_spent,
        r.f_total_steps,
        r.f_total_recovery,
        r.parent_hash
    )
}

fn parse_record(text: &str) -> Result<WalRecord, WalError> {
    let get = |k: &str| -> Result<String, WalError> {
        let pref = format!("{k}=");
        text.lines()
            .find_map(|l| l.strip_prefix(&pref).map(|v| v.to_string()))
            .ok_or(WalError::Malformed("missing record field"))
    };
    let get_u64 = |k: &str| -> Result<u64, WalError> {
        get(k)?
            .parse::<u64>()
            .map_err(|_| WalError::Malformed("bad u64 field"))
    };
    Ok(WalRecord {
        wf_id: get("wf_id")?,
        epoch: get_u64("epoch")?,
        qir_hash: get("qir_hash")?,
        completed_id: get("completed_id")?,
        loop_path: get("loop_path")?,
        result_val: get("result_val")?,
        steps_spent: get_u64("steps_spent")?,
        recovery_spent: get_u64("recovery_spent")?,
        f_total_steps: get_u64("f_total_steps")?,
        f_total_recovery: get_u64("f_total_recovery")?,
        parent_hash: get("parent_hash")?,
        is_secret: false,
    })
}

fn serialize_root(r: &RootSlot) -> String {
    format!(
        "gen={}\nepoch={}\nrecovery_spent={}\nf_total_recovery={}\nrecord_hash={}\n",
        r.gen, r.epoch, r.recovery_spent, r.f_total_recovery, r.record_hash
    )
}

fn parse_root(text: &str) -> Result<RootSlot, WalError> {
    let get = |k: &str| -> Result<String, WalError> {
        let pref = format!("{k}=");
        text.lines()
            .find_map(|l| l.strip_prefix(&pref).map(|v| v.to_string()))
            .ok_or(WalError::Malformed("missing root field"))
    };
    let get_u64 = |k: &str| -> Result<u64, WalError> {
        get(k)?
            .parse::<u64>()
            .map_err(|_| WalError::Malformed("bad u64 root field"))
    };
    Ok(RootSlot {
        gen: get_u64("gen")?,
        epoch: get_u64("epoch")?,
        recovery_spent: get_u64("recovery_spent")?,
        f_total_recovery: get_u64("f_total_recovery")?,
        record_hash: get("record_hash")?,
    })
}

pub struct WalStore {
    dir: PathBuf,
    key: Vec<u8>,
}

impl WalStore {
    pub fn open(dir: impl AsRef<Path>, key: &[u8]) -> Result<Self, WalError> {
        let d = dir.as_ref().to_path_buf();
        fs::create_dir_all(&d).map_err(|e| WalError::Io(e.to_string()))?;
        Ok(Self {
            dir: d,
            key: key.to_vec(),
        })
    }

    fn root_path(&self, slot: u8) -> PathBuf {
        self.dir
            .join(if slot == 0 { "root_a.qnl.wal" } else { "root_b.qnl.wal" })
    }

    fn record_path(&self, hash_hex: &str) -> PathBuf {
        self.dir.join(format!("rec_{hash_hex}.qnl.wal"))
    }

    fn read_valid_root(&self, slot: u8) -> Option<RootSlot> {
        let bytes = fs::read(self.root_path(slot)).ok()?;
        let payload = unwrap_binary(&self.key, &bytes).ok()?;
        let text = std::str::from_utf8(payload).ok()?;
        parse_root(text).ok()
    }

    pub fn latest_valid_root(&self) -> Result<RootSlot, WalError> {
        match (self.read_valid_root(0), self.read_valid_root(1)) {
            (Some(a), Some(b)) => Ok(if b.gen > a.gen { b } else { a }),
            (Some(a), None) => Ok(a),
            (None, Some(b)) => Ok(b),
            (None, None) => Err(WalError::NoValidRoot),
        }
    }

    /// Persists record FIRST (fsync), THEN flips inactive CoW root slot (fsync).
    pub fn commit(&self, rec: &WalRecord) -> Result<(RootSlot, String), WalError> {
        if rec.is_secret {
            return Err(WalError::SecretNotPersistable);
        }
        let body = serialize_record(rec);
        let rec_hash = to_hex(&sha3_256(body.as_bytes()));
        let framed = wrap_binary(&self.key, body.as_bytes());
        // 1. Record written and synced BEFORE root pointer swap.
        write_synced(&self.record_path(&rec_hash), &framed)?;

        let prev = self.latest_valid_root().ok();
        let next_gen = prev.as_ref().map(|r| r.gen + 1).unwrap_or(1);
        let target_slot = (next_gen % 2) as u8;
        let root = RootSlot {
            gen: next_gen,
            epoch: rec.epoch,
            recovery_spent: rec.recovery_spent,
            f_total_recovery: rec.f_total_recovery,
            record_hash: rec_hash.clone(),
        };
        let root_framed = wrap_binary(&self.key, serialize_root(&root).as_bytes());
        // 2. Inactive CoW root slot written and synced.
        write_synced(&self.root_path(target_slot), &root_framed)?;
        Ok((root, rec_hash))
    }

    /// Debits recovery_max and advances monotonic epoch BEFORE resuming.
    pub fn recover_and_debit(&self) -> Result<(RootSlot, WalRecord), WalError> {
        let root = self.latest_valid_root()?;
        if root.recovery_spent >= root.f_total_recovery {
            return Err(WalError::RecoveryExhausted);
        }
        let rec_bytes = fs::read(self.record_path(&root.record_hash))
            .map_err(|e| WalError::Io(e.to_string()))?;
        let payload = unwrap_binary(&self.key, &rec_bytes)?;
        let text = std::str::from_utf8(payload).map_err(|_| WalError::Malformed("bad utf8"))?;
        let mut rec = parse_record(text)?;
        // Persist incremented recovery_spent + epoch before caller resumes work.
        let next_gen = root.gen + 1;
        let new_root = RootSlot {
            gen: next_gen,
            epoch: root.epoch + 1,
            recovery_spent: root.recovery_spent + 1,
            f_total_recovery: root.f_total_recovery,
            record_hash: root.record_hash.clone(),
        };
        let root_framed = wrap_binary(&self.key, serialize_root(&new_root).as_bytes());
        write_synced(&self.root_path((next_gen % 2) as u8), &root_framed)?;
        rec.epoch = new_root.epoch;
        rec.recovery_spent = new_root.recovery_spent;
        Ok((new_root, rec))
    }
}

pub fn run_wal_demo() -> Result<String, WalError> {
    let dir = std::env::temp_dir().join("cdqn_wal_demo_m6");
    let _ = fs::remove_dir_all(&dir);
    let store = WalStore::open(&dir, b"stage0-demo-key")?;
    let r0 = WalRecord {
        wf_id: "wf_ex3".into(),
        epoch: 1,
        qir_hash: "0xabc123".into(),
        completed_id: "%acc".into(),
        loop_path: "0,1,2,3".into(),
        result_val: "k=32,z=4".into(),
        steps_spent: 4,
        recovery_spent: 0,
        f_total_steps: 24,
        f_total_recovery: 2,
        parent_hash: "0".repeat(64),
        is_secret: false,
    };
    let (root1, hash1) = store.commit(&r0)?;
    // Simulate corrupting inactive slot after a second commit -> fallback to valid root.
    let (root2, _) = store.commit(&WalRecord {
        completed_id: "%shared".into(),
        epoch: 1,
        parent_hash: hash1.clone(),
        ..r0
    })?;
    let corrupt_path = store.root_path((root2.gen % 2) as u8);
    let mut bad = fs::read(&corrupt_path).map_err(|e| WalError::Io(e.to_string()))?;
    if let Some(last) = bad.last_mut() {
        *last ^= 0xFF;
    }
    write_synced(&corrupt_path, &bad)?;

    let (rec_root, rec) = store.recover_and_debit()?;
    let _ = fs::remove_dir_all(&dir);
    Ok(format!(
        "OK wal_demo: r1_gen={} r2_corrupted_gen={} fallback_recovered_gen={} epoch={} recovery={}/{} replay_val={} hash_prefix=0x{}",
        root1.gen,
        root2.gen,
        rec_root.gen,
        rec.epoch,
        rec.recovery_spent,
        rec.f_total_recovery,
        rec.result_val,
        &hash1[..16]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cdqn_wal_test_{name}"));
        let _ = fs::remove_dir_all(&d);
        d
    }

    fn sample_rec(is_secret: bool, f_total_recovery: u64) -> WalRecord {
        WalRecord {
            wf_id: "wf1".into(),
            epoch: 1,
            qir_hash: "0x01".into(),
            completed_id: "%x".into(),
            loop_path: "0".into(),
            result_val: "42".into(),
            steps_spent: 3,
            recovery_spent: 0,
            f_total_steps: 10,
            f_total_recovery,
            parent_hash: "0".repeat(64),
            is_secret,
        }
    }

    #[test]
    fn rejects_secret_records() {
        let d = temp_dir("secret");
        let st = WalStore::open(&d, b"k").unwrap();
        assert_eq!(
            st.commit(&sample_rec(true, 2)),
            Err(WalError::SecretNotPersistable)
        );
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn mac_detects_tamper_and_fallback_works() {
        let d = temp_dir("tamper");
        let st = WalStore::open(&d, b"k").unwrap();
        let (r1, h1) = st.commit(&sample_rec(false, 2)).unwrap();
        let (r2, _) = st
            .commit(&WalRecord {
                completed_id: "%y".into(),
                result_val: "99".into(),
                parent_hash: h1,
                ..sample_rec(false, 2)
            })
            .unwrap();
        let p = st.root_path((r2.gen % 2) as u8);
        let mut bytes = fs::read(&p).unwrap();
        bytes[25] ^= 0x01; // flip MAC byte
        write_synced(&p, &bytes).unwrap();
        assert_eq!(st.latest_valid_root().unwrap().gen, r1.gen);
        let (_, rec) = st.recover_and_debit().unwrap();
        assert_eq!(rec.result_val, "42");
        assert_eq!(rec.epoch, 2);
        assert_eq!(rec.recovery_spent, 1);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn recovery_exhaustion_halts_crash_loops() {
        let d = temp_dir("exhaust");
        let st = WalStore::open(&d, b"k").unwrap();
        st.commit(&sample_rec(false, 1)).unwrap();
        assert!(st.recover_and_debit().is_ok());
        assert_eq!(st.recover_and_debit(), Err(WalError::RecoveryExhausted));
        let _ = fs::remove_dir_all(&d);
    }
}
