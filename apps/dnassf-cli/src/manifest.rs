// Manifest generation and verification for secure file transfers
// Provides integrity checking via SHA256 and metadata validation

use sha2::{Sha256, Digest};
use serde::{Serialize, Deserialize};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use time::OffsetDateTime;
use anyhow::{Result, Context, anyhow};

/// Transfer manifest for integrity verification
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Manifest {
    /// Original filename
    pub file: String,
    
    /// SHA256 hash of file contents
    pub sha256: String,
    
    /// File size in bytes
    pub size: u64,
    
    /// Transfer timestamp (RFC3339)
    pub timestamp: String,
    
    /// Sender's Age public key
    pub sender_pubkey: String,
    
    /// Manifest version
    pub version: String,
}

impl Manifest {
    /// Create manifest for a file
    pub fn create(
        file_path: &Path,
        sender_pubkey: &str,
    ) -> Result<Self> {
        // Compute SHA256
        let mut file = File::open(file_path)
            .context("Failed to open file for hashing")?;
        let mut hasher = Sha256::new();
        std::io::copy(&mut file, &mut hasher)
            .context("Failed to hash file")?;
        let hash = hasher.finalize();
        
        // Get file metadata
        let metadata = std::fs::metadata(file_path)
            .context("Failed to get file metadata")?;
        
        // Get timestamp
        let timestamp = OffsetDateTime::now_utc()
            .format(&time::format_description::well_known::Rfc3339)
            .context("Failed to format timestamp")?;
        
        Ok(Self {
            file: file_path.file_name()
                .ok_or_else(|| anyhow!("Invalid filename"))?
                .to_string_lossy()
                .to_string(),
            sha256: hex::encode(hash),
            size: metadata.len(),
            timestamp,
            sender_pubkey: sender_pubkey.to_string(),
            version: "1.0".to_string(),
        })
    }
    
    /// Verify file matches manifest
    pub fn verify(&self, file_path: &Path) -> Result<bool> {
        // Check file exists
        if !file_path.exists() {
            return Ok(false);
        }
        
        // Verify size
        let metadata = std::fs::metadata(file_path)
            .context("Failed to get file metadata")?;
        if metadata.len() != self.size {
            eprintln!("⚠️  Size mismatch: expected {}, got {}", self.size, metadata.len());
            return Ok(false);
        }
        
        // Verify SHA256
        let mut file = File::open(file_path)
            .context("Failed to open file for verification")?;
        let mut hasher = Sha256::new();
        std::io::copy(&mut file, &mut hasher)
            .context("Failed to hash file")?;
        let hash = hex::encode(hasher.finalize());
        
        if hash != self.sha256 {
            eprintln!("⚠️  SHA256 mismatch!");
            eprintln!("   Expected: {}", self.sha256);
            eprintln!("   Got:      {}", hash);
            return Ok(false);
        }
        
        Ok(true)
    }
    
    /// Save manifest to JSON file
    pub fn save(&self, path: &Path) -> Result<()> {
        let json = serde_json::to_string_pretty(self)
            .context("Failed to serialize manifest")?;
        std::fs::write(path, json)
            .context("Failed to write manifest file")?;
        Ok(())
    }
    
    /// Load manifest from JSON file
    pub fn load(path: &Path) -> Result<Self> {
        let json = std::fs::read_to_string(path)
            .context("Failed to read manifest file")?;
        let manifest: Self = serde_json::from_str(&json)
            .context("Failed to parse manifest")?;
        Ok(manifest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    
    #[test]
    fn test_manifest_create_and_verify() {
        // Create temp file
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("test_manifest.txt");
        let mut file = File::create(&test_file).unwrap();
        file.write_all(b"ACGTACGT").unwrap();
        drop(file);
        
        // Create manifest
        let manifest = Manifest::create(&test_file, "age1test123").unwrap();
        
        // Verify
        assert!(manifest.verify(&test_file).unwrap());
        assert_eq!(manifest.size, 8);
        assert_eq!(manifest.sender_pubkey, "age1test123");
        
        // Cleanup
        std::fs::remove_file(test_file).ok();
    }
    
    #[test]
    fn test_manifest_save_load() {
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("test_manifest2.txt");
        let manifest_file = temp_dir.join("test_manifest2.json");
        
        // Create test file
        std::fs::write(&test_file, b"ACGTACGT").unwrap();
        
        // Create and save manifest
        let manifest = Manifest::create(&test_file, "age1test123").unwrap();
        manifest.save(&manifest_file).unwrap();
        
        // Load and verify
        let loaded = Manifest::load(&manifest_file).unwrap();
        assert_eq!(loaded.sha256, manifest.sha256);
        assert!(loaded.verify(&test_file).unwrap());
        
        // Cleanup
        std::fs::remove_file(test_file).ok();
        std::fs::remove_file(manifest_file).ok();
    }
}
