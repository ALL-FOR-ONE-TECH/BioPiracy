use anyhow::{anyhow, Result};
use tokio_rustls::rustls::{self, Certificate, PrivateKey};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

pub fn load_server_config() -> Result<rustls::ServerConfig> {
    // Environment variables for paths
    let cert_path = std::env::var("DNASSF_TLS_CERT").unwrap_or_else(|_| "server.pem".into());
    let key_path = std::env::var("DNASSF_TLS_KEY").unwrap_or_else(|_| "server.key".into());
    let ca_path = std::env::var("DNASSF_CLIENT_CA").unwrap_or_else(|_| "client-ca.pem".into());

    let certs = load_certs(&cert_path)?;
    let key = load_key(&key_path)?;
    let client_ca_certs = load_certs(&ca_path)?;

    // Build client root store for mTLS
    let mut client_root = rustls::RootCertStore::empty();
    for cert in client_ca_certs {
        client_root.add(&cert).map_err(|e| anyhow!("Failed to add client CA: {:?}", e))?;
    }

    // Create client verifier for mTLS
    let client_verifier = rustls::server::AllowAnyAuthenticatedClient::new(client_root);

    // Build server config with mTLS
    let cfg = rustls::ServerConfig::builder()
        .with_safe_defaults()
        .with_client_cert_verifier(Arc::new(client_verifier))
        .with_single_cert(certs, key)
        .map_err(|e| anyhow!("Failed to build server config: {:?}", e))?;
    
    Ok(cfg)
}

fn load_certs(path: &str) -> Result<Vec<Certificate>> {
    let pem = fs::read(path)?;
    let mut cursor = std::io::Cursor::new(&pem);
    let certs: Vec<Certificate> = rustls_pemfile::certs(&mut cursor)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| anyhow!("bad certs"))?
        .into_iter()
        .map(|c| Certificate(c.to_vec()))
        .collect();
    Ok(certs)
}

fn load_key(path: &str) -> Result<PrivateKey> {
    let pem = fs::read(path)?;
    
    // Try PKCS8 first
    let mut cursor = std::io::Cursor::new(&pem);
    let keys: Vec<_> = rustls_pemfile::pkcs8_private_keys(&mut cursor)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| anyhow!("bad pkcs8 key"))?;
    if let Some(key) = keys.into_iter().next() {
        return Ok(PrivateKey(key.secret_pkcs8_der().to_vec()));
    }
    
    // Try RSA
    let mut cursor = std::io::Cursor::new(&pem);
    let keys: Vec<_> = rustls_pemfile::rsa_private_keys(&mut cursor)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| anyhow!("bad rsa key"))?;
    if let Some(key) = keys.into_iter().next() {
        return Ok(PrivateKey(key.secret_pkcs1_der().to_vec()));
    }
    
    Err(anyhow!("no private key found"))
}
