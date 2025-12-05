use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct KeyStore {
    keys: Arc<HashMap<String, [u8;32]>>,
    rl: Arc<Mutex<HashMap<String, TokenBucket>>>,
}

#[derive(Clone)]
struct TokenBucket {
    tokens: f64,
    last: Instant,
}

impl KeyStore {
    pub fn load_default() -> anyhow::Result<Self> {
        // Simple file-based store: env DNASSF_X25519_KEYS points to a directory of files named by fingerprint, content = 32-byte hex
        let dir = std::env::var("DNASSF_X25519_KEYS").unwrap_or_else(|_| "keys".into());
        let mut map = HashMap::new();
        if let Ok(entries) = fs::read_dir(&dir) {
            for e in entries.flatten() {
                let path = e.path();
                if path.is_file() {
                    if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                        if let Ok(txt) = fs::read_to_string(&path) {
                            if let Ok(bytes) = hex::decode(txt.trim()) {
                                if let Ok(arr) = <[u8;32]>::try_from(bytes.as_slice()) {
                                    map.insert(name.to_string(), arr);
                                }
                            }
                        }
                    }
                }
            }
        }
        Ok(KeyStore { keys: Arc::new(map), rl: Arc::new(Mutex::new(HashMap::new())) })
    }

    pub fn get_x25519_secret(&self, fp: &str) -> Option<[u8;32]> {
        self.keys.get(fp).copied()
    }

    // Allow 5 requests per minute per fingerprint; burst 5
    pub fn allow(&self, fp: &str) -> bool {
        let mut map = self.rl.lock().unwrap();
        let bucket = map.entry(fp.to_string()).or_insert(TokenBucket { tokens: 5.0, last: Instant::now() });
        let now = Instant::now();
        let elapsed = now.duration_since(bucket.last).as_secs_f64();
        bucket.last = now;
        // Refill at 5/min => 5/60 tokens per second
        bucket.tokens = (bucket.tokens + elapsed * (5.0/60.0)).min(5.0);
        if bucket.tokens >= 1.0 { bucket.tokens -= 1.0; true } else { false }
    }
}


