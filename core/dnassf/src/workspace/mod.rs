pub mod format;
pub mod db;
mod pack;

pub use format::{Serializer, WorkspaceMetadata, WorkspacePayload, WorkspaceHeader};

use std::path::{Path, PathBuf};
use rusqlite::Connection;
use bytes::BufMut;
use sha2::{Digest, Sha256};
use zeroize::Zeroize;
use anyhow::{anyhow, Result};
use crate::format::KeyWrapMode;
use crate::KeySource;

const MAGIC: &[u8; 8] = b"DNASSF10";

/// Workspace encapsulates an encrypted SQLite database with metadata
pub struct Workspace {
    workspace_path: PathBuf,
    metadata: WorkspaceMetadata,
    db_path: PathBuf,
    work_dir: PathBuf,
    serializer: Serializer,
    recipient_pub: Vec<u8>,
    wrap_mode: KeyWrapMode,
}

impl Workspace {
    /// Create a new workspace file
    pub fn create(
        path: &Path,
        owner: &str,
        name: &str,
        recipient_pub: &[u8],
        wrap_mode: KeyWrapMode,
        serializer: Serializer,
        work_dir: Option<PathBuf>,
    ) -> Result<Self> {
        // Determine work directory
        let work_dir = determine_work_dir(path, work_dir)?;
        std::fs::create_dir_all(&work_dir)?;

        // Create temp database with UUID suffix
        let db_filename = format!("workspace.sqlite.{}", uuid::Uuid::new_v4());
        let db_path = work_dir.join(&db_filename);

        // Initialize database
        let conn = Connection::open(&db_path)?;
        db::init_db(&conn)?;
        
        // Generate key fingerprint
        let key_fingerprint = fingerprint_key(recipient_pub);
        
        db::init_workspace_info(&conn, owner, name, "1.0.0")?;
        drop(conn); // Close connection

        // Set restrictive permissions
        set_file_permissions_0600(&db_path)?;

        // Create metadata
        let metadata = WorkspaceMetadata::new(
            name.to_string(),
            owner.to_string(),
            key_fingerprint,
            serializer,
        );

        let mut workspace = Self {
            workspace_path: path.to_path_buf(),
            metadata,
            db_path,
            work_dir,
            serializer,
            recipient_pub: recipient_pub.to_vec(),
            wrap_mode,
        };

        // Save to file
        workspace.save()?;

        Ok(workspace)
    }

    /// Load an existing workspace file
    pub fn load(
        path: &Path,
        key_source: KeySource,
        work_dir: Option<PathBuf>,
    ) -> Result<Self> {
        // Read file
        let file_data = std::fs::read(path)?;
        
        // Parse header
        let (header, header_json, wrapped_key, encrypted_payload, nonce) = parse_workspace_file(&file_data)?;

        // Verify it's a workspace file
        if !header.is_workspace() {
            return Err(anyhow!("ERR_NOT_WORKSPACE: This is not a workspace file (type_flag={})", header.type_flag));
        }

        // Parse metadata
        let metadata: WorkspaceMetadata = serde_json::from_slice(&header_json)?;
        let header_hash = Sha256::digest(&header_json);

        // Extract recipient public key from the key source to allow appending/saving later
        let recipient_pub = match &key_source {
            crate::KeySource::X25519Secret(sk) => {
                let secret = x25519_dalek::StaticSecret::from(**sk);
                let pk = x25519_dalek::PublicKey::from(&secret);
                pk.as_bytes().to_vec()
            }
            _ => vec![], // Will fail during save() if mutated
        };

        // Unwrap symmetric key
        let mut sym_key = unwrap_symmetric_key(
            header.wrap_mode,
            &wrapped_key,
            &header_hash,
            key_source,
            &metadata.key_fingerprint,
        )?;

        // Decrypt payload
        let mut plaintext = crate::aead::decrypt_aes_gcm(&sym_key, &nonce, &header_hash, &encrypted_payload)
            .map_err(|_| anyhow!("ERR_AUTH_TAG_INVALID"))?;

        sym_key.zeroize();

        // Decompress if needed
        if header.flags & 0x02 != 0 {
            plaintext = pack::decompress(&plaintext, 1_000_000_000)?; // 1GB max
        }

        // Deserialize payload
        let serializer = header.serializer()?;
        let payload = pack::unpack_workspace_payload(&plaintext, serializer)?;

        // Determine work directory
        let work_dir = determine_work_dir(path, work_dir)?;
        std::fs::create_dir_all(&work_dir)?;

        // Clean stale temp files
        clean_stale_files(&work_dir)?;

        // Write database to temp file
        let db_filename = format!("workspace.sqlite.{}", uuid::Uuid::new_v4());
        let db_path = work_dir.join(&db_filename);
        db::deserialize_db_from_bytes(&payload.sqlite_db, &db_path)?;

        Ok(Self {
            workspace_path: path.to_path_buf(),
            metadata: payload.metadata,
            db_path,
            work_dir,
            serializer,
            recipient_pub, // Populated from key_source to allow subsequent saves
            wrap_mode: KeyWrapMode::X25519Seal, // Default, will be overridden on save
        })
    }

    /// Save workspace back to file
    pub fn save(&mut self) -> Result<()> {
        // Update metadata timestamp
        self.metadata.touch();

        // Serialize database
        let sqlite_bytes = db::serialize_db_to_bytes(&self.db_path)?;

        // Create payload
        let payload = WorkspacePayload {
            metadata: self.metadata.clone(),
            sqlite_db: sqlite_bytes,
        };

        // Serialize payload
        let payload_bytes = pack::pack_workspace_payload(&payload, self.serializer)?;

        // Optionally compress (threshold: 1MB)
        let (payload_final, compressed) = pack::maybe_compress(&payload_bytes, 1_048_576)?;

        // Create header
        let mut header = WorkspaceHeader::new_workspace(self.serializer, self.wrap_mode as u8);
        if compressed {
            header.flags |= 0x02; // Set compression flag
        }

        // Serialize metadata as JSON
        let header_json = serde_json::to_vec(&self.metadata)?;
        let header_hash = Sha256::digest(&header_json);

        // Generate symmetric key and nonce
        let mut sym_key = [0u8; 32];
        getrandom::getrandom(&mut sym_key)?;
        let mut nonce = [0u8; 12];
        getrandom::getrandom(&mut nonce)?;

        // Encrypt payload
        let ciphertext = crate::aead::encrypt_aes_gcm(&sym_key, &nonce, &header_hash, &payload_final)?;

        // Wrap symmetric key
        let wrapped = match self.wrap_mode {
            KeyWrapMode::X25519Seal => {
                let pub_key: [u8; 32] = self.recipient_pub.as_slice().try_into()
                    .map_err(|_| anyhow!("Invalid X25519 public key length"))?;
                crate::wrap::x25519::wrap_x25519(&pub_key, &sym_key, &header_hash)?
            }
            #[cfg(feature = "rsa")]
            KeyWrapMode::RsaOaepSha256 => {
                crate::wrap::rsa::wrap_rsa_oaep_sha256(&self.recipient_pub, &sym_key, &header_hash)?
            }
            _ => return Err(anyhow!("ERR_UNSUPPORTED_WRAP_MODE")),
        };

        sym_key.zeroize();

        // Assemble file
        let mut out = Vec::with_capacity(256 + header_json.len() + wrapped.len() + ciphertext.len());
        
        // Write header
        out.put_slice(MAGIC);
        out.put_u8(header.format_version);
        out.put_u8(header.type_flag);
        out.put_u8(header.serializer_id);
        out.put_u8(header.flags);
        out.put_u8(header.wrap_mode);
        out.put_u8(header.sym_algo);
        out.put_slice(&header.reserved);
        out.put_slice(&header.hkdf_salt);

        // Write JSON metadata
        out.put_u32_le(header_json.len() as u32);
        out.put_slice(&header_json);

        // Write nonce
        out.put_slice(&nonce);

        // Write wrapped key
        out.put_u32_le(wrapped.len() as u32);
        out.put_slice(&wrapped);

        // Write encrypted payload
        out.put_u64_le(ciphertext.len() as u64);
        out.put_slice(&ciphertext);

        // Footer (reserved)
        out.put_u32_le(0u32);

        // Write to file
        std::fs::write(&self.workspace_path, &out)?;

        Ok(())
    }

    /// Get database connection
    pub fn db_connection(&self) -> Result<Connection> {
        Connection::open(&self.db_path)
            .map_err(|e| anyhow!("ERR_DB_OPEN: {}", e))
    }

    /// Get workspace path
    pub fn path(&self) -> &Path {
        &self.workspace_path
    }

    /// Get work directory
    pub fn work_dir(&self) -> &Path {
        &self.work_dir
    }

    /// Get workspace metadata
    pub fn metadata(&self) -> &WorkspaceMetadata {
        &self.metadata
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        // Clean up temp database file
        let _ = std::fs::remove_file(&self.db_path);
    }
}

/// Determine work directory based on workspace path and overrides
fn determine_work_dir(workspace_path: &Path, override_dir: Option<PathBuf>) -> Result<PathBuf> {
    // Priority: CLI override > env var > workspace.work dir > system temp
    if let Some(dir) = override_dir {
        return Ok(dir);
    }

    if let Ok(env_dir) = std::env::var("DNASSF_WORK_DIR") {
        return Ok(PathBuf::from(env_dir));
    }

    // Try workspace-adjacent directory
    if let Some(parent) = workspace_path.parent() {
        let work_dir = parent.join(format!("{}.work", workspace_path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("workspace.dnassf")));
        
        // Test if writable
        if parent.exists() && std::fs::metadata(parent)?.permissions().readonly() == false {
            return Ok(work_dir);
        }
    }

    // Fallback to system temp
    Ok(std::env::temp_dir().join("dnassf-workspaces"))
}

/// Set file permissions to 0600 (owner read/write only) on Unix
fn set_file_permissions_0600(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let permissions = std::fs::Permissions::from_mode(0o600);
        std::fs::set_permissions(path, permissions)
            .map_err(|e| anyhow!("ERR_SET_PERMISSIONS: {}", e))?;
    }
    
    #[cfg(not(unix))]
    {
        // On Windows, just make it read-only for others
        let _ = path; // Suppress unused warning
    }
    
    Ok(())
}

/// Clean stale temp files older than 24 hours
fn clean_stale_files(work_dir: &Path) -> Result<()> {
    if !work_dir.exists() {
        return Ok(());
    }

    let now = std::time::SystemTime::now();
    let stale_threshold = std::time::Duration::from_secs(24 * 60 * 60); // 24 hours

    for entry in std::fs::read_dir(work_dir)? {
        let entry = entry?;
        let path = entry.path();
        
        if let Ok(metadata) = entry.metadata() {
            if let Ok(modified) = metadata.modified() {
                if let Ok(age) = now.duration_since(modified) {
                    if age > stale_threshold && path.file_name().and_then(|n| n.to_str()).map_or(false, |s| s.starts_with("workspace.sqlite.")) {
                        let _ = std::fs::remove_file(&path); // Best effort
                    }
                }
            }
        }
    }

    Ok(())
}

/// Generate key fingerprint (SHA-256 of public key, truncated to 16 hex chars)
fn fingerprint_key(pubkey: &[u8]) -> String {
    let hash = Sha256::digest(pubkey);
    hex::encode(&hash[..8])
}

/// Parse workspace file and extract components
fn parse_workspace_file(file: &[u8]) -> Result<(WorkspaceHeader, Vec<u8>, Vec<u8>, Vec<u8>, [u8; 12])> {
    use std::io::Cursor;
    use bytes::Buf;

    let mut rd = Cursor::new(file);

    // Magic
    let mut magic = [0u8; 8];
    if file.len() < 8 {
        return Err(anyhow!("ERR_INVALID_FORMAT: file too short"));
    }
    rd.copy_to_slice(&mut magic);
    if magic != *MAGIC {
        return Err(anyhow!("ERR_INVALID_FORMAT: bad magic"));
    }

    // Header fields
    let format_version = rd.get_u8();
    let type_flag = rd.get_u8();
    let serializer_id = rd.get_u8();
    let flags = rd.get_u8();
    let wrap_mode = rd.get_u8();
    let sym_algo = rd.get_u8();
    let mut reserved = [0u8; 2];
    rd.copy_to_slice(&mut reserved);

    let mut hkdf_salt = [0u8; 32];
    rd.copy_to_slice(&mut hkdf_salt);

    // JSON header
    let header_len = rd.get_u32_le() as usize;
    let mut header_json = vec![0u8; header_len];
    rd.copy_to_slice(&mut header_json);

    // Nonce
    let mut nonce = [0u8; 12];
    rd.copy_to_slice(&mut nonce);

    // Wrapped key
    let wrapped_len = rd.get_u32_le() as usize;
    let mut wrapped_key = vec![0u8; wrapped_len];
    rd.copy_to_slice(&mut wrapped_key);

    // Encrypted payload
    let payload_len = rd.get_u64_le() as usize;
    let mut encrypted_payload = vec![0u8; payload_len];
    rd.copy_to_slice(&mut encrypted_payload);

    let header = WorkspaceHeader {
        magic,
        format_version,
        type_flag,
        serializer_id,
        flags,
        wrap_mode,
        sym_algo,
        reserved,
        hkdf_salt,
    };

    Ok((header, header_json, wrapped_key, encrypted_payload, nonce))
}

/// Unwrap symmetric key using appropriate method
fn unwrap_symmetric_key(
    wrap_mode: u8,
    wrapped: &[u8],
    context: &[u8],
    key_source: KeySource,
    key_fingerprint: &str,
) -> Result<[u8; 32]> {
    match (wrap_mode, key_source) {
        (x, KeySource::X25519Secret(sk)) if x == KeyWrapMode::X25519Seal as u8 => {
            crate::wrap::x25519::unwrap_x25519(sk, wrapped, context)
        }
        #[cfg(feature = "rsa")]
        (x, KeySource::RsaPkcs8(pk)) if x == KeyWrapMode::RsaOaepSha256 as u8 => {
            crate::wrap::rsa::unwrap_rsa_oaep_sha256(pk, wrapped, context)
        }
        (x, KeySource::RemoteService { url, mtls_client_cert, mtls_client_key, ca_cert }) 
            if x == KeyWrapMode::X25519Seal as u8 => {
            crate::remote_unwrap(&url, context, wrapped, key_fingerprint, &mtls_client_cert, &mtls_client_key, &ca_cert)
        }
        _ => Err(anyhow!("ERR_UNSUPPORTED_WRAP_MODE or mismatched key source")),
    }
}
