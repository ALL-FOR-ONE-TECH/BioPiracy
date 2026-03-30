// Key wrapping module for secure DNASSF key management
// Uses Age encryption for device-bound encryption

use anyhow::{anyhow, Context, Result};
use std::fs;
use std::path::Path;
use std::io::{Read, Write};
use age::secrecy::ExposeSecret;

/// Wrap a DNASSF secret key using an Age public key
/// 
/// This encrypts the 32-byte DNASSF key with Age.
/// The wrapped key can be safely transmitted over insecure channels.
/// 
/// # Arguments
/// * `dnassf_secret` - The 32-byte DNASSF encryption key to wrap
/// * `age_pub_key` - The Age public key (bech32 format)
/// 
/// # Returns
/// The encrypted key data that can be saved to a .key.age file
pub fn wrap_key_with_age_pub(
    dnassf_secret: &[u8; 32],
    age_pub_key: &str,
) -> Result<Vec<u8>> {
    // Parse Age public key
    let recipient: age::x25519::Recipient = age_pub_key.parse()
        .map_err(|e| anyhow!("Failed to parse Age public key: {}", e))?;
    
    // Encrypt the DNASSF secret with Age
    let encryptor = age::Encryptor::with_recipients(vec![Box::new(recipient)])
        .context("Failed to create Age encryptor")?;
    
    let mut encrypted = vec![];
    let mut writer = encryptor.wrap_output(&mut encrypted)
        .context("Failed to wrap Age output")?;
    
    writer.write_all(dnassf_secret)
        .context("Failed to write secret to encryptor")?;
    writer.finish()
        .context("Failed to finish encryption")?;
    
    Ok(encrypted)
}

/// Unwrap a DNASSF secret key using an Age private key
/// 
/// This decrypts a wrapped key that was encrypted with the corresponding Age public key.
/// Only the device with the matching Age private key can unwrap the key.
/// 
/// # Arguments
/// * `wrapped_key` - The encrypted key data (from .key.age file)
/// * `age_priv_key` - The Age private key (bech32 format)
/// 
/// # Returns
/// The original 32-byte DNASSF encryption key
pub fn unwrap_key_with_age_priv(
    wrapped_key: &[u8],
    age_priv_key: &str,
) -> Result<[u8; 32]> {
    // Parse Age private key
    let identity: age::x25519::Identity = age_priv_key.parse()
        .map_err(|e| anyhow!("Failed to parse Age private key: {}", e))?;
    
    // Decrypt
    let decryptor = match age::Decryptor::new(wrapped_key)
        .context("Failed to create Age decryptor")? {
        age::Decryptor::Recipients(d) => d,
        _ => return Err(anyhow!("Unexpected decryptor type")),
    };
    
    let mut decrypted = vec![];
    let mut reader = decryptor.decrypt(std::iter::once(&identity as &dyn age::Identity))
        .context("Failed to decrypt wrapped key")?;
    
    reader.read_to_end(&mut decrypted)
        .context("Failed to read decrypted key")?;
    
    // Verify we got exactly 32 bytes
    if decrypted.len() != 32 {
        return Err(anyhow!("Decrypted key has invalid length: {} bytes (expected 32)", decrypted.len()));
    }
    
    let mut key = [0u8; 32];
    key.copy_from_slice(&decrypted);
    Ok(key)
}

/// Generate an Age keypair
/// 
/// Returns (private_key, public_key) both in bech32 format
pub fn generate_age_keypair() -> Result<(String, String)> {
    let key = age::x25519::Identity::generate();
    let private_key = key.to_string().expose_secret().to_string();
    let public_key = key.to_public().to_string();
    Ok((private_key, public_key))
}

/// Wrap a DNASSF secret key using multiple Age public keys (multi-recipient)
///
/// This encrypts the 32-byte DNASSF key with Age for multiple recipients.
/// Any one of the recipients can unwrap the key using their own Age private key.
/// This is implemented as a single Age payload with multiple recipient stanzas.
///
/// # Arguments
/// * `dnassf_secret` - The 32-byte DNASSF encryption key to wrap
/// * `age_pub_keys` - Slice of Age public keys (bech32 format), one per recipient
pub fn wrap_key_with_multiple_age_pubs(
    dnassf_secret: &[u8; 32],
    age_pub_keys: &[&str],
) -> Result<Vec<u8>> {
    if age_pub_keys.is_empty() {
        return Err(anyhow!("At least one Age public key is required"));
    }

    // Parse all Age public keys and box them as trait objects
    let mut recipients: Vec<Box<dyn age::Recipient + Send>> =
        Vec::with_capacity(age_pub_keys.len());
    for (i, key) in age_pub_keys.iter().enumerate() {
        let r: age::x25519::Recipient = key
            .parse()
            .map_err(|e| anyhow!("Failed to parse Age public key #{}: {}", i + 1, e))?;
        recipients.push(Box::new(r) as Box<dyn age::Recipient + Send>);
    }

    // Encrypt for all recipients in a single Age payload
    let encryptor = age::Encryptor::with_recipients(recipients)
        .context("Failed to create Age encryptor")?;

    let mut encrypted = vec![];
    let mut writer = encryptor
        .wrap_output(&mut encrypted)
        .context("Failed to wrap Age output")?;

    writer
        .write_all(dnassf_secret)
        .context("Failed to write secret to encryptor")?;
    writer.finish().context("Failed to finish encryption")?;

    Ok(encrypted)
}

/// Save Age keys to files
pub fn save_age_keys(
    private_key: &str,
    public_key: &str,
    private_key_path: &Path,
    public_key_path: &Path,
) -> Result<()> {
    fs::write(private_key_path, private_key)
        .context("Failed to write private key")?;
    fs::write(public_key_path, public_key)
        .context("Failed to write public key")?;
    
    // Set private key permissions (Unix only)
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(private_key_path, fs::Permissions::from_mode(0o600))?;
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_wrap_unwrap_roundtrip() {
        // Generate test keypair
        let (priv_key, pub_key) = generate_age_keypair().unwrap();
        
        // Test key to wrap
        let original_key = [42u8; 32];
        
        // Wrap
        let wrapped = wrap_key_with_age_pub(&original_key, &pub_key).unwrap();
        
        // Unwrap
        let unwrapped = unwrap_key_with_age_priv(&wrapped, &priv_key).unwrap();
        
        // Verify
        assert_eq!(original_key, unwrapped);
    }
}
