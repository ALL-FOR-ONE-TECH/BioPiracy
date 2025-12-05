use serde::{Deserialize, Serialize};
use anyhow::{anyhow, Result};

/// Polymorphic serializer for workspace payloads
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Serializer {
    Bincode,
    MessagePack,
    Protobuf,
}

impl Serializer {
    /// Convert serializer to ID byte for header
    pub fn to_id(&self) -> u8 {
        match self {
            Serializer::Bincode => 0,
            Serializer::MessagePack => 1,
            Serializer::Protobuf => 2,
        }
    }

    /// Create serializer from ID byte in header
    pub fn from_id(id: u8) -> Result<Self> {
        match id {
            0 => Ok(Serializer::Bincode),
            1 => Ok(Serializer::MessagePack),
            2 => Ok(Serializer::Protobuf),
            _ => Err(anyhow!("ERR_UNKNOWN_SERIALIZER: {}", id)),
        }
    }

    /// Get human-readable name
    pub fn name(&self) -> &'static str {
        match self {
            Serializer::Bincode => "bincode",
            Serializer::MessagePack => "msgpack",
            Serializer::Protobuf => "protobuf",
        }
    }
}

impl Default for Serializer {
    fn default() -> Self {
        Serializer::Bincode
    }
}

/// Extended header format with backward compatibility
#[derive(Debug, Clone)]
pub struct WorkspaceHeader {
    pub magic: [u8; 8],           // "DNASSF10" (unchanged)
    pub format_version: u8,        // 2 for workspace
    pub type_flag: u8,             // 1 for workspace
    pub serializer_id: u8,         // 0=bincode, 1=msgpack, 2=protobuf
    pub flags: u8,                 // bit 0=compressed, etc.
    pub wrap_mode: u8,             // 1=RSA, 2=X25519, 3=PKCS11
    pub sym_algo: u8,              // 1=AES-256-GCM
    pub reserved: [u8; 2],         // Reserved for future use
    pub hkdf_salt: [u8; 32],       // Salt for key derivation
}

impl WorkspaceHeader {
    pub const FORMAT_VERSION_SEQUENCE: u8 = 1;
    pub const FORMAT_VERSION_WORKSPACE: u8 = 2;
    
    pub const TYPE_FLAG_SEQUENCE: u8 = 0;
    pub const TYPE_FLAG_WORKSPACE: u8 = 1;

    pub fn new_workspace(serializer: Serializer, wrap_mode: u8) -> Self {
        let mut hkdf_salt = [0u8; 32];
        getrandom::getrandom(&mut hkdf_salt).expect("getrandom failed");

        Self {
            magic: *b"DNASSF10",
            format_version: Self::FORMAT_VERSION_WORKSPACE,
            type_flag: Self::TYPE_FLAG_WORKSPACE,
            serializer_id: serializer.to_id(),
            flags: 0,
            wrap_mode,
            sym_algo: 1, // AES-256-GCM
            reserved: [0, 0],
            hkdf_salt,
        }
    }

    pub fn is_workspace(&self) -> bool {
        self.type_flag == Self::TYPE_FLAG_WORKSPACE
    }

    pub fn serializer(&self) -> Result<Serializer> {
        Serializer::from_id(self.serializer_id)
    }
}

/// Workspace metadata stored in JSON header
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WorkspaceMetadata {
    pub workspace_id: String,       // UUID
    pub workspace_name: String,
    pub owner: String,
    pub created_at: String,         // ISO 8601
    pub updated_at: String,         // ISO 8601
    pub version: String,            // Semver (e.g., "1.0.0")
    pub key_fingerprint: String,    // For key rotation
    pub serializer: String,         // "bincode" | "msgpack" | "protobuf"
}

impl WorkspaceMetadata {
    pub fn new(workspace_name: String, owner: String, key_fingerprint: String, serializer: Serializer) -> Self {
        let now = time::OffsetDateTime::now_utc()
            .format(&time::format_description::well_known::Iso8601::DEFAULT)
            .unwrap_or_else(|_| String::from("unknown"));

        Self {
            workspace_id: uuid::Uuid::new_v4().to_string(),
            workspace_name,
            owner,
            created_at: now.clone(),
            updated_at: now,
            version: "1.0.0".to_string(),
            key_fingerprint,
            serializer: serializer.name().to_string(),
        }
    }

    pub fn touch(&mut self) {
        self.updated_at = time::OffsetDateTime::now_utc()
            .format(&time::format_description::well_known::Iso8601::DEFAULT)
            .unwrap_or_else(|_| String::from("unknown"));
    }
}

/// Workspace payload structure (encrypted in file)
#[derive(Serialize, Deserialize, Debug)]
pub struct WorkspacePayload {
    pub metadata: WorkspaceMetadata,
    pub sqlite_db: Vec<u8>,  // Raw SQLite database file bytes
}
