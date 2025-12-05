use serde::Serialize;
use std::fs::{OpenOptions};
use std::io::Write;
use std::path::Path;

#[derive(Serialize)]
pub struct AuditRecord<'a> {
    pub file_hash: &'a str,
    pub file_id: &'a str,
    pub action: &'a str,
    pub user: &'a str,
    pub key_fp: &'a str,
    pub host: &'a str,
    pub ts: &'a str,
    pub result: &'a str,
    pub reason: Option<&'a str>,
    pub mfa: Option<&'a str>,
}

pub fn append_jsonl<P: AsRef<Path>>(path: P, record: &AuditRecord) -> std::io::Result<()> {
    let mut f = OpenOptions::new().create(true).append(true).open(path)?;
    let line = serde_json::to_string(record).unwrap_or_default();
    f.write_all(line.as_bytes())?;
    f.write_all(b"\n")
}


