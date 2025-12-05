use anyhow::{anyhow, Result};
use hkdf::Hkdf;
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};

use crate::aead;

// Wrapped format: eph_pub(32) || nonce(12) || ct(32) || tag(16)

pub fn wrap_x25519(recipient_pub: &[u8;32], key: &[u8;32], context: &[u8]) -> Result<Vec<u8>> {
    let eph_secret = StaticSecret::random_from_rng(rand::rngs::OsRng);
    let eph_pub = PublicKey::from(&eph_secret);
    let recip = PublicKey::from(*recipient_pub);
    let shared = eph_secret.diffie_hellman(&recip);

    // HKDF over (shared || context)
    let mut ikm = Vec::with_capacity(32 + context.len());
    ikm.extend_from_slice(shared.as_bytes());
    ikm.extend_from_slice(context);
    let hk = Hkdf::<Sha256>::new(None, &ikm);
    let mut kek = [0u8; 32];
    hk.expand(b"dnassf-wrap", &mut kek).map_err(|_| anyhow!("hkdf expand"))?;

    // Encrypt key under KEK
    let mut nonce = [0u8; 12];
    getrandom::getrandom(&mut nonce)?;
    let ct = aead::encrypt_aes_gcm(&kek, &nonce, context, key)?;

    let mut out = Vec::with_capacity(32 + 12 + ct.len());
    out.extend_from_slice(eph_pub.as_bytes());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    // Zeroize KEK
    use zeroize::Zeroize;
    kek.zeroize();
    Ok(out)
}

pub fn unwrap_x25519(recipient_secret: &[u8;32], wrapped: &[u8], context: &[u8]) -> Result<[u8;32]> {
    if wrapped.len() < 32 + 12 + 16 { return Err(anyhow!("wrapped too short")); }
    let eph_pub = PublicKey::from(*<&[u8;32]>::try_from(&wrapped[0..32]).map_err(|_| anyhow!("eph pub"))?);
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&wrapped[32..44]);
    let ct = &wrapped[44..];

    let recip_secret = StaticSecret::from(*recipient_secret);
    let shared = recip_secret.diffie_hellman(&eph_pub);

    let mut ikm = Vec::with_capacity(32 + context.len());
    ikm.extend_from_slice(shared.as_bytes());
    ikm.extend_from_slice(context);
    let hk = Hkdf::<Sha256>::new(None, &ikm);
    let mut kek = [0u8; 32];
    hk.expand(b"dnassf-wrap", &mut kek).map_err(|_| anyhow!("hkdf expand"))?;

    let pt = aead::decrypt_aes_gcm(&kek, &nonce, context, ct)?;
    use zeroize::Zeroize;
    kek.zeroize();
    let arr: [u8; 32] = pt.as_slice().try_into().map_err(|_| anyhow!("key size"))?;
    Ok(arr)
}


