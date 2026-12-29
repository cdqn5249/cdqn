//! Pure-Rust FIPS 202 SHA3-256 (`alg_id=0x02`) and append-only hash-chained
//! `QNL:RCP:1` native receipt emitter/verifier (zero external crates).

use std::time::Instant;

const RC: [u64; 24] = [
    0x0000_0000_0000_0001, 0x0000_0000_0000_8082, 0x8000_0000_0000_808a, 0x8000_0000_8000_8000,
    0x0000_0000_0000_808b, 0x0000_0000_8000_0001, 0x8000_0000_8000_8081, 0x8000_0000_0000_8009,
    0x0000_0000_0000_008a, 0x0000_0000_0000_0088, 0x0000_0000_8000_8009, 0x0000_0000_8000_000a,
    0x0000_0000_8000_808b, 0x8000_0000_0000_008b, 0x8000_0000_0000_8089, 0x8000_0000_0000_8003,
    0x8000_0000_0000_8002, 0x8000_0000_0000_0080, 0x0000_0000_0000_800a, 0x8000_0000_8000_000a,
    0x8000_0000_8000_8081, 0x8000_0000_0000_8080, 0x0000_0000_8000_0001, 0x8000_0000_8000_8008,
];

const ROTC: [u32; 24] = [
    1, 3, 6, 10, 15, 21, 28, 36, 45, 55, 2, 14, 27, 41, 56, 8, 25, 43, 62, 18, 39, 61, 20, 44,
];

const PILN: [usize; 24] = [
    10, 7, 11, 17, 18, 3, 5, 16, 8, 21, 24, 4, 15, 23, 19, 13, 12, 2, 20, 14, 22, 9, 6, 1,
];

fn keccak_f1600(st: &mut [u64; 25]) {
    let mut bc = [0u64; 5];
    for &rc in &RC {
        // Theta
        for i in 0..5 {
            bc[i] = st[i] ^ st[i + 5] ^ st[i + 10] ^ st[i + 15] ^ st[i + 20];
        }
        for i in 0..5 {
            let t = bc[(i + 4) % 5] ^ bc[(i + 1) % 5].rotate_left(1);
            for j in (0..25).step_by(5) {
                st[j + i] ^= t;
            }
        }
        // Rho + Pi
        let mut t = st[1];
        for i in 0..24 {
            let j = PILN[i];
            let tmp = st[j];
            st[j] = t.rotate_left(ROTC[i]);
            t = tmp;
        }
        // Chi
        for j in (0..25).step_by(5) {
            for i in 0..5 {
                bc[i] = st[j + i];
            }
            for i in 0..5 {
                st[j + i] ^= (!bc[(i + 1) % 5]) & bc[(i + 2) % 5];
            }
        }
        // Iota
        st[0] ^= rc;
    }
}

pub fn sha3_256(input: &[u8]) -> [u8; 32] {
    const RATE: usize = 136; // 1088 bits
    let mut st = [0u64; 25];
    let mut block = [0u8; RATE];
    let mut pos = 0usize;

    for &b in input {
        block[pos] = b;
        pos += 1;
        if pos == RATE {
            for i in 0..(RATE / 8) {
                st[i] ^= u64::from_le_bytes(block[i * 8..i * 8 + 8].try_into().unwrap());
            }
            keccak_f1600(&mut st);
            block = [0u8; RATE];
            pos = 0;
        }
    }
    // FIPS 202 SHA3 padding: 0x06 ... 0x80
    block[pos] ^= 0x06;
    block[RATE - 1] ^= 0x80;
    for i in 0..(RATE / 8) {
        st[i] ^= u64::from_le_bytes(block[i * 8..i * 8 + 8].try_into().unwrap());
    }
    keccak_f1600(&mut st);

    let mut out = [0u8; 32];
    for i in 0..4 {
        out[i * 8..i * 8 + 8].copy_from_slice(&st[i].to_le_bytes());
    }
    out
}

pub fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

#[derive(Debug, Clone)]
pub struct Stats {
    pub min_ms: f64,
    pub p50_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
    pub var: f64,
}

pub fn measure_n5<F: FnMut()>(mut f: F) -> Stats {
    f(); // 1 warmup discarded
    let mut times = Vec::with_capacity(5);
    for _ in 0..5 {
        let t0 = Instant::now();
        f();
        times.push(t0.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(|a, b| a.total_cmp(b));
    let mean = times.iter().sum::<f64>() / 5.0;
    let var = times.iter().map(|t| (t - mean) * (t - mean)).sum::<f64>() / 4.0;
    Stats {
        min_ms: times[0],
        p50_ms: times[2],
        p99_ms: times[4],
        max_ms: times[4],
        var,
    }
}

pub fn build_receipt_doc(records: &[(&str, &str, &Stats)]) -> (String, String) {
    let mut out = String::from("QNL:RCP:1\n");
    let mut prev = "0".repeat(64);
    for (idx, (name, outcome, st)) in records.iter().enumerate() {
        let payload = format!(
            "id={idx} name={name} dialect=local warmup=1 N=5 outcome={outcome} \
             min_ms={:.4} p50_ms={:.4} p99_ms={:.4} max_ms={:.4} var={:.6} \
             energy_J=NOT_AVAILABLE pmu_misses=NOT_AVAILABLE",
            st.min_ms, st.p50_ms, st.p99_ms, st.max_ms, st.var
        );
        let digest = to_hex(&sha3_256(format!("{prev}|{payload}").as_bytes()));
        out.push_str(&format!(
            "record alg=sha3-256 prev=0x{prev} digest=0x{digest} sig=local-unsigned {payload}\n"
        ));
        prev = digest;
    }
    (out, prev)
}

pub fn verify_receipt_chain(doc: &str) -> Result<usize, String> {
    let rest = doc
        .strip_prefix("QNL:RCP:1\r\n")
        .or_else(|| doc.strip_prefix("QNL:RCP:1\n"))
        .ok_or_else(|| "BadReceiptHeader".to_string())?;
    let mut expected_prev = "0".repeat(64);
    let mut count = 0usize;
    for line in rest.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let body = line
            .strip_prefix("record alg=sha3-256 prev=0x")
            .ok_or_else(|| format!("BadRecordPrefix at {count}"))?;
        let (prev, after_prev) = body
            .split_once(" digest=0x")
            .ok_or_else(|| format!("MissingDigest at {count}"))?;
        if prev != expected_prev {
            return Err(format!("ChainMismatch at {count}"));
        }
        let (digest, after_dig) = after_prev
            .split_once(" sig=local-unsigned ")
            .ok_or_else(|| format!("MissingSig at {count}"))?;
        let recomputed = to_hex(&sha3_256(format!("{prev}|{after_dig}").as_bytes()));
        if digest != recomputed {
            return Err(format!("DigestMismatch at {count}"));
        }
        expected_prev = digest.to_string();
        count += 1;
    }
    Ok(count)
}

/// Verifies any existing `QNL:RCP:1` chain at `path` (refusing to append to a
/// tampered file), then appends one hash-chained `sha3-256` record.
/// Returns `(record_id, digest_hex)`.
pub fn append_receipt_record(path: &str, payload: &str) -> Result<(usize, String), String> {
    let clean_payload = payload.replace(['\r', '\n'], " ");
    let (mut doc, count, prev) = match std::fs::read_to_string(path) {
        Ok(existing) => {
            let normalized = if existing.ends_with('\n') {
                existing
            } else {
                format!("{existing}\n")
            };
            let n = verify_receipt_chain(&normalized)?;
            let last_prev = normalized
                .lines()
                .rev()
                .find(|l| !l.trim().is_empty())
                .and_then(|l| l.strip_prefix("record alg=sha3-256 prev=0x"))
                .and_then(|s| s.split_once(" digest=0x"))
                .and_then(|(_, rest)| rest.split_once(" sig=local-unsigned "))
                .map(|(dig, _)| dig.to_string())
                .unwrap_or_else(|| "0".repeat(64));
            (normalized, n, last_prev)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            ("QNL:RCP:1\n".to_string(), 0usize, "0".repeat(64))
        }
        Err(e) => return Err(format!("io read {path}: {e}")),
    };

    let full_payload = format!("id={count} dialect=local {clean_payload}");
    let digest = to_hex(&sha3_256(format!("{prev}|{full_payload}").as_bytes()));
    doc.push_str(&format!(
        "record alg=sha3-256 prev=0x{prev} digest=0x{digest} sig=local-unsigned {full_payload}\n"
    ));

    if let Some(parent) = std::path::Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("io mkdir {}: {e}", parent.display()))?;
        }
    }
    std::fs::write(path, &doc).map_err(|e| format!("io write {path}: {e}"))?;
    Ok((count, digest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nist_fips202_sha3_256_vectors() {
        assert_eq!(
            to_hex(&sha3_256(b"")),
            "a7ffc6f8bf1ed76651c14756a061d662f580ff4de43b49fa82d80a4b80f8434a"
        );
        assert_eq!(
            to_hex(&sha3_256(b"abc")),
            "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532"
        );
    }

    #[test]
    fn receipt_chain_verifies_and_detects_tamper() {
        let st = Stats {
            min_ms: 1.0,
            p50_ms: 1.2,
            p99_ms: 1.5,
            max_ms: 1.5,
            var: 0.04,
        };
        let (doc, _) = build_receipt_doc(&[("r0", "Val", &st), ("r1", "Val", &st)]);
        assert_eq!(verify_receipt_chain(&doc), Ok(2));
        let tampered = doc.replace("p50_ms=1.2000", "p50_ms=1.1000");
        assert!(verify_receipt_chain(&tampered).is_err());
    }
}
