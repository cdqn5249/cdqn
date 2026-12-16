//! T247: shared integration-test helpers (runbook §6.1 consolidation).
//!
//! Every function is `#[allow(dead_code)]` because each test binary links
//! this module but uses only a subset. Bodies are moved verbatim from the
//! per-binary copies they replace; helpers that still have genuinely
//! different per-file semantics (`key_lines`, `parse_bhat`, `last_scalar`,
//! `ground`, `setup`, and the release→debug-only `qnir_cmd` form) remain
//! local to their binaries by design.

use std::path::PathBuf;
use std::process::Command;

#[allow(dead_code)]
pub fn repo_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

#[allow(dead_code)]
pub fn repo(rel: &str) -> PathBuf {
    repo_path(rel)
}

#[allow(dead_code)]
pub fn qnir_cmd() -> PathBuf {
    let rel = repo_path("src/qnir/target/release/qnir.exe");
    if rel.exists() {
        return rel;
    }
    let dbg = repo_path("src/qnir/target/debug/qnir.exe");
    if dbg.exists() {
        return dbg;
    }
    repo_path("src/qnir/target/release/qnir")
}

#[allow(dead_code)]
pub fn python_cmd() -> Option<Command> {
    for exe in ["python", "python3"] {
        let mut c = Command::new(exe);
        c.arg("--version");
        if c.output().map(|o| o.status.success()).unwrap_or(false) {
            return Some(Command::new(exe));
        }
    }
    None
}

/// `python_cmd()` with the `qnir_ref.py` script already bound.
#[allow(dead_code)]
pub fn python_ref() -> Option<Command> {
    for exe in ["python", "python3"] {
        let mut c = Command::new(exe);
        c.arg("--version");
        if c.output().map(|o| o.status.success()).unwrap_or(false) {
            let mut c = Command::new(exe);
            c.arg(repo("src/qnir-py/qnir_ref.py"));
            return Some(c);
        }
    }
    None
}

#[allow(dead_code)]
pub fn trace_lines(out: &str) -> Vec<String> {
    out.lines()
        .filter(|l| l.starts_with("trace["))
        // T203: exact parity, no normalization — T197/T199 made Rust
        // and Python trace rendering identical (tuple/zoom results
        // render `none` in both; sid-0 defining insns render their
        // integer in both), so the T193 out=X rewrite is gone.
        .map(|l| l.trim().to_string())
        .collect()
}

#[allow(dead_code)]
pub fn normalized(bytes: &[u8]) -> Vec<u8> {
    let mut buf = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' && i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
            i += 1;
        }
        buf.push(bytes[i]);
        i += 1;
    }
    buf
}

#[allow(dead_code)]
pub fn lf_hex(bytes: &[u8]) -> String {
    qnlangc::sha256::hex(&qnlangc::sha256::sha256(&normalized(bytes)))
}

#[allow(dead_code)]
pub fn raw_hex(bytes: &[u8]) -> String {
    qnlangc::sha256::hex(&qnlangc::sha256::sha256(bytes))
}

#[allow(dead_code)]
pub fn last_scalar_i128(out: &str) -> Option<i128> {
    let mut last = None;
    for line in out.lines() {
        if !line.starts_with("trace[") {
            continue;
        }
        if let Some(pos) = line.find(" out=") {
            let val = line[pos + 5..].split_whitespace().next().unwrap_or("");
            if let Ok(n) = val.parse::<i128>() {
                last = Some(n);
            }
        }
    }
    last
}

#[allow(dead_code)]
pub fn qnir_out(cbor: &PathBuf, budget: u32) -> String {
    let o = Command::new(qnir_cmd())
        .arg("--eval-cbor")
        .arg(cbor)
        .arg("--budget")
        .arg(budget.to_string())
        .output()
        .expect("run qnir");
    String::from_utf8_lossy(&o.stdout).to_string()
}

#[allow(dead_code)]
pub fn python_out(cbor: &PathBuf, budget: u32) -> Option<String> {
    let script = repo_path("src/qnir-py/qnir_ref.py");
    let (Some(mut cmd), true) = (python_cmd(), script.exists()) else {
        return None;
    };
    let o = cmd
        .arg(&script)
        .arg("--eval-cbor")
        .arg(cbor)
        .arg("--budget")
        .arg(budget.to_string())
        .output()
        .expect("run qnir_ref.py");
    Some(String::from_utf8_lossy(&o.stdout).to_string())
}
