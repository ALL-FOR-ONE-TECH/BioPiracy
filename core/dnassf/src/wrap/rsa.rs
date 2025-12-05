use anyhow::{anyhow, Result};
use rsa::{Pkcs1v15Encrypt, RsaPrivateKey, RsaPublicKey, Oaep, pkcs1::DecodeRsaPrivateKey, pkcs8::DecodePublicKey};
use sha2::Sha256;

// Recipient public key is expected in SPKI (PKCS#8 SubjectPublicKeyInfo) DER bytes.
pub fn wrap_rsa_oaep_sha256(recipient_pub_spki: &[u8], key: &[u8;32], label: &[u8]) -> Result<Vec<u8>> {
    let pubkey = RsaPublicKey::from_public_key_der(recipient_pub_spki)
        .map_err(|_| anyhow!("invalid RSA public key (DER)"))?;
    if pubkey.size() * 8 < 3072 { return Err(anyhow!("RSA key too small")); }
    let padding = Oaep::new_with_mgf_hash::<Sha256, Sha256>();
    let mut rng = rand::rngs::OsRng;
    let wrapped = pubkey.encrypt_with_oaep(&mut rng, padding, Some(label), key)
        .map_err(|_| anyhow!("rsa oaep encrypt failed"))?;
    Ok(wrapped)
}

// Private key must be provided in PKCS#1 or PKCS#8 DER. We accept PKCS#1 RSA private key DER bytes here.
pub fn unwrap_rsa_oaep_sha256(priv_der: &[u8], wrapped: &[u8], label: &[u8]) -> Result<[u8;32]> {
    let privkey = RsaPrivateKey::from_pkcs1_der(priv_der)
        .or_else(|_| RsaPrivateKey::from_pkcs8_der(priv_der))
        .map_err(|_| anyhow!("invalid RSA private key (DER)"))?;
    if privkey.n().bits() < 3072 { return Err(anyhow!("RSA key too small")); }
    let padding = Oaep::new_with_mgf_hash::<Sha256, Sha256>();
    let pt = privkey.decrypt_oaep(padding, Some(label), wrapped)
        .map_err(|_| anyhow!("rsa oaep decrypt failed"))?;
    let arr: [u8;32] = pt.as_slice().try_into().map_err(|_| anyhow!("bad key size"))?;
    Ok(arr)
}


