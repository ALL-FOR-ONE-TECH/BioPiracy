use aes_gcm::{AeadInPlace, Aes256Gcm, Key, KeyInit, Nonce};
use aes_gcm::aead::generic_array::typenum::Unsigned;
use anyhow::Result;

pub fn encrypt_aes_gcm(key: &[u8;32], iv: &[u8;12], aad: &[u8], plaintext: &[u8]) -> Result<Vec<u8>> {
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    let nonce = Nonce::from_slice(iv);
    let mut buf = plaintext.to_vec();
    let tag = cipher.encrypt_in_place_detached(nonce, aad, &mut buf)
        .map_err(|e| anyhow::anyhow!("Encryption failed: {:?}", e))?;
    buf.extend_from_slice(&tag);
    Ok(buf)
}

pub fn decrypt_aes_gcm(key: &[u8;32], iv: &[u8;12], aad: &[u8], ciphertext_and_tag: &[u8]) -> Result<Vec<u8>> {
    use aes_gcm::aead::AeadCore;
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    let nonce = Nonce::from_slice(iv);
    let tag_len = <Aes256Gcm as AeadCore>::TagSize::to_usize();
    if ciphertext_and_tag.len() < tag_len { anyhow::bail!("short ciphertext"); }
    let (ct, tag) = ciphertext_and_tag.split_at(ciphertext_and_tag.len() - tag_len);
    let mut buf = ct.to_vec();
    cipher.decrypt_in_place_detached(nonce, aad, &mut buf, tag.into())
        .map_err(|e| anyhow::anyhow!("Decryption failed: {:?}", e))?;
    Ok(buf)
}
