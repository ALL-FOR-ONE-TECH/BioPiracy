use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum KeyWrapMode {
    RsaOaepSha256 = 1,
    X25519Seal = 2,
    Pkcs11Ref = 3,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SymAlgoID {
    Aes256Gcm = 1,
}

#[derive(Copy, Clone, Debug, Default)]
pub struct Flags {
    pub dna_2bit: bool,
    pub compressed: bool,
    pub ecc_manifest: bool,
}

impl Flags {
    pub fn to_byte(&self) -> u8 {
        (self.dna_2bit as u8)
            | ((self.compressed as u8) << 1)
            | ((self.ecc_manifest as u8) << 2)
    }
    pub fn from_byte(b: u8) -> Self {
        Self {
            dna_2bit: (b & 0x01) != 0,
            compressed: (b & 0x02) != 0,
            ecc_manifest: (b & 0x04) != 0,
        }
    }
    pub fn dna_2bit(&self) -> bool { self.dna_2bit }
    pub fn compressed(&self) -> bool { self.compressed }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Constraints {
    pub gc_min: Option<u8>,
    pub gc_max: Option<u8>,
    pub max_homopolymer: Option<u8>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Policy {
    pub unwrap_requires: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HeaderV1 {
    pub file_id: String,
    pub created_at: String,
    pub uploader: String,
    pub key_fingerprint: String,
    pub sym_algo: String,
    pub kdf: String,
    pub dna_encoding: String,
    pub dna_length: u64,
    pub constraints: Constraints,
    pub policy: Policy,
    pub notes: Option<String>,
}


