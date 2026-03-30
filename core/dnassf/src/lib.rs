mod format;
mod aead;
mod dna;
mod compress;
mod audit;
mod policy;
pub mod workspace;
pub mod wrap {
    pub mod x25519;
    #[cfg(feature = "rsa")]
    pub mod rsa;
}

use anyhow::{anyhow, Result};
use bytes::BufMut;
use sha2::{Digest, Sha256};
use zeroize::Zeroize;

pub use crate::format::{Flags, HeaderV1, KeyWrapMode, SymAlgoID, Constraints, Policy};

const MAGIC: &[u8; 8] = b"DNASSF10";

pub fn create_dnassf(
    input: &[u8],
    recipient_pub: &[u8],
    mode: KeyWrapMode,
    mut flags: Flags,
    mut header: HeaderV1,
) -> Result<Vec<u8>> {
    // Optional DNA 2-bit pack (MUST happen before compression - works on DNA bases)
    let payload_dna = if flags.dna_2bit() {
        let (packed, dna_len) = dna::encode_2bit_and_pack(input);
        header.dna_length = dna_len as u64;
        packed
    } else {
        input.to_vec()
    };

    // Optional compress (happens after 2-bit packing)
    let payload = if flags.compressed() { compress::compress_zlib(&payload_dna)? } else { payload_dna };

    // Header JSON and hash
    let header_json = serde_json::to_vec(&header)?;
    let header_hash = Sha256::digest(&header_json);

    // Generate symmetric key and IV
    let mut sym_key = [0u8; 32];
    getrandom::getrandom(&mut sym_key)?;
    let mut iv = [0u8; 12];
    getrandom::getrandom(&mut iv)?;

    // AEAD encrypt
    let ciphertext = aead::encrypt_aes_gcm(&sym_key, &iv, &header_hash, &payload)?;

    // Wrap symmetric key
    let context = header_hash.as_slice();
    let wrapped = match mode {
        KeyWrapMode::RsaOaepSha256 => {
            #[cfg(feature = "rsa")]
            {
                crate::wrap::rsa::wrap_rsa_oaep_sha256(recipient_pub, &sym_key, context)?
            }
            #[cfg(not(feature = "rsa"))]
            {
                return Err(anyhow!("RSA feature not enabled"));
            }
        }
        KeyWrapMode::X25519Seal => {
            let recipient_pub: [u8; 32] = recipient_pub.try_into().map_err(|_| anyhow!("bad x25519 pub len"))?;
            crate::wrap::x25519::wrap_x25519(&recipient_pub, &sym_key, context)?
        }
        KeyWrapMode::Pkcs11Ref => return Err(anyhow!("PKCS11_REF not implemented")),
    };

    // Assemble file
    let mut out = Vec::with_capacity(64 + header_json.len() + wrapped.len() + ciphertext.len());
    out.put_slice(MAGIC);
    out.put_u8(flags.to_byte());
    out.put_u8(mode as u8);
    out.put_u8(SymAlgoID::Aes256Gcm as u8);
    out.put_u8(0); // reserved

    out.put_u32_le(header_json.len() as u32);
    out.put_slice(&header_json);

    out.put_slice(&iv);

    out.put_u32_le(wrapped.len() as u32);
    out.put_slice(&wrapped);

    out.put_u64_le(ciphertext.len() as u64);
    out.put_slice(&ciphertext);

    // No footer for now
    out.put_u32_le(0u32);

    // Zeroize
    sym_key.zeroize();

    Ok(out)
}

pub enum KeySource<'a> {
    X25519Secret(&'a [u8; 32]),
    #[cfg(feature = "rsa")]
    RsaPkcs8(&'a [u8]),
    RemoteService { url: String, mtls_client_cert: Vec<u8>, mtls_client_key: Vec<u8>, ca_cert: Vec<u8> },
}

pub fn open_dnassf(file: &[u8], key_source: KeySource) -> Result<Vec<u8>> {
    use std::io::Cursor;
    use bytes::Buf;

    let mut rd = Cursor::new(file);

    // Magic
    let mut magic = [0u8; 8];
    rd.copy_to_slice(&mut magic);
    if magic != *MAGIC {
        return Err(anyhow!("ERR_INVALID_FORMAT: bad magic"));
    }

    let flags_b = rd.get_u8();
    let flags = Flags::from_byte(flags_b);
    let wrap_mode = rd.get_u8();
    let _sym = rd.get_u8();
    let _reserved = rd.get_u8();

    let hl = rd.get_u32_le() as usize;
    if file.len() < 16 + hl { return Err(anyhow!("ERR_INVALID_FORMAT: short header")); }
    let mut header_json = vec![0u8; hl];
    rd.copy_to_slice(&mut header_json);
    let header: HeaderV1 = serde_json::from_slice(&header_json)?;
    let header_hash = Sha256::digest(&header_json);

    let mut iv = [0u8; 12];
    rd.copy_to_slice(&mut iv);

    let wk_len = rd.get_u32_le() as usize;
    let mut wrapped = vec![0u8; wk_len];
    rd.copy_to_slice(&mut wrapped);

    let cl = rd.get_u64_le() as usize;
    let mut ciphertext = vec![0u8; cl];
    rd.copy_to_slice(&mut ciphertext);

    // footer length
    let _fl = if (rd.position() as usize) + 4 <= file.len() { rd.get_u32_le() } else { 0 };

    // Unwrap key
    let mut sym_key = match (wrap_mode, key_source) {
        (mode, KeySource::X25519Secret(sk)) if mode == KeyWrapMode::X25519Seal as u8 => {
            wrap::x25519::unwrap_x25519(sk, &wrapped, &header_hash)?
        }
        #[cfg(feature = "rsa")]
        (mode, KeySource::RsaPkcs8(pk)) if mode == KeyWrapMode::RsaOaepSha256 as u8 => {
            wrap::rsa::unwrap_rsa_oaep_sha256(pk, &wrapped, &header_hash)?
        }
        (mode, KeySource::RemoteService { url, mtls_client_cert, mtls_client_key, ca_cert }) if mode == KeyWrapMode::X25519Seal as u8 => {
            // Only X25519 supported via service in this build
            let sym = remote_unwrap(&url, &header_hash, &wrapped, &header.key_fingerprint, &mtls_client_cert, &mtls_client_key, &ca_cert)?;
            sym
        }
        _ => return Err(anyhow!("ERR_UNSUPPORTED_WRAP or key source not suitable")),
    };

    // Decrypt
    let mut plaintext = aead::decrypt_aes_gcm(&sym_key, &iv, &header_hash, &ciphertext)
        .map_err(|_| anyhow!("ERR_AUTH_TAG_INVALID"))?;

    // Zeroize key
    sym_key.zeroize();

    // Unpack - reverse order of encryption: decompress first, then 2-bit unpack
    if flags.compressed() {
        plaintext = compress::decompress_zlib(&plaintext)?;
    }
    if flags.dna_2bit() {
        plaintext = dna::unpack_and_decode_2bit(&plaintext, Some(header.dna_length as usize))?;
    }

    Ok(plaintext)
}

#[allow(unused)]
pub fn remote_unwrap(url: &str, header_hash: &[u8], wrapped: &[u8], key_fingerprint: &str, client_cert_pem: &[u8], client_key_pem: &[u8], ca_pem: &[u8]) -> Result<[u8;32]> {
    use base64::{Engine as _, engine::general_purpose};
    
    // Build rustls client config with mTLS
    let mut root = rustls::RootCertStore::empty();
    let mut ca_cursor = std::io::Cursor::new(ca_pem);
    let cas = rustls_pemfile::certs(&mut ca_cursor).collect::<Result<Vec<_>, _>>().map_err(|_| anyhow!("bad ca"))?;
    for c in cas { 
        let cert = rustls::Certificate(c.to_vec());
        root.add(&cert).map_err(|_| anyhow!("add ca"))?; 
    }

    let mut cert_cursor = std::io::Cursor::new(client_cert_pem);
    let certs = rustls_pemfile::certs(&mut cert_cursor).collect::<Result<Vec<_>, _>>().map_err(|_| anyhow!("bad cert"))?;
    let mut key_cursor = std::io::Cursor::new(client_key_pem);
    let key = if let Some(Ok(k)) = rustls_pemfile::pkcs8_private_keys(&mut key_cursor).next() { k } else { anyhow::bail!("no client key") };

    // Note: reqwest is optional dependency, this code path requires it
    #[cfg(feature = "reqwest")]
    {
        let tls = reqwest::ClientBuilder::new()
            .use_rustls_tls()
            .tls_built_in_root_certs(false)
            .add_root_certificate(reqwest::Certificate::from_der(&cert_der_concat(&root)?)?)
            .identity(reqwest::Identity::from_pem(&[client_cert_pem, client_key_pem].concat())?)
            .build()?;

        let body = serde_json::json!({
            "mode": KeyWrapMode::X25519Seal as u8,
            "header_hash_b64": general_purpose::STANDARD.encode(header_hash),
            "wrapped_b64": general_purpose::STANDARD.encode(wrapped),
            "key_fingerprint": key_fingerprint,
        });
        let resp = tls.post(format!("{}/v1/unwrap", url)).json(&body).send()?;
        let v: serde_json::Value = resp.error_for_status()?.json()?;
        if v.get("ok").and_then(|b| b.as_bool()) == Some(true) {
            let b64 = v.get("sym_key_b64").and_then(|s| s.as_str()).ok_or_else(|| anyhow!("missing key"))?;
            let key_vec = general_purpose::STANDARD.decode(b64)?;
            let arr: [u8;32] = key_vec.as_slice().try_into().map_err(|_| anyhow!("bad key size"))?;
            return Ok(arr);
        } else {
            anyhow::bail!(v.get("error_code").and_then(|s| s.as_str()).unwrap_or("ERR_UNWRAP_FAILED"))
        }
    }
    #[cfg(not(feature = "reqwest"))]
    anyhow::bail!("Remote unwrap requires reqwest feature")
}

fn cert_der_concat(store: &rustls::RootCertStore) -> Result<Vec<u8>> {
    // Not ideal: reqwest::Certificate accepts DER single cert; we pick first root if any
    if let Some(first) = store.roots.first() {
        // OwnedTrustAnchor doesn't have direct field access in rustls 0.21
        // We need to serialize it back to DER format
        // For now, return an error - this is only used for remote unwrap which is optional
        anyhow::bail!("Certificate conversion not supported in this build. Use local key unwrapping instead.")
    } else {
        anyhow::bail!("no CA provided")
    }
}


