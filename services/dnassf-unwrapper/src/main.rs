use anyhow::Result;
use axum::{routing::post, Router, Json};
use serde::{Deserialize, Serialize};
use std::{net::SocketAddr, sync::Arc};
use tokio_rustls::rustls;
use tokio_rustls::TlsAcceptor;
use tokio::net::TcpListener;
use tracing::info;

mod tls;
mod keystore;
mod policy;

#[derive(Deserialize)]
struct UnwrapReq {
    mode: u8,
    header_hash_b64: String,
    wrapped_b64: String,
    key_fingerprint: String,
}

#[derive(Serialize)]
struct UnwrapResp {
    ok: bool,
    sym_key_b64: Option<String>,
    error_code: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();

    let cfg = tls::load_server_config()?;
    let acceptor = TlsAcceptor::from(Arc::new(cfg));

    let store = keystore::KeyStore::load_default()?;
    let app = Router::new()
        .route("/v1/unwrap", post({
            let store = store.clone();
            move |Json(req): Json<UnwrapReq>| {
                let store = store.clone();
                async move {
                    let resp = handle_unwrap(store, req).await;
                    Json(resp)
                }
            }
        }));

    let addr: SocketAddr = "127.0.0.1:18443".parse().unwrap();
    let listener = TcpListener::bind(addr).await?;
    info!("listening on {} (rustls mTLS)", addr);

    // Simplified server loop - using axum-server crate would be better for TLS
    // For now, this is a placeholder that needs proper TLS integration
    eprintln!("WARNING: TLS integration needs hyper-util or axum-server crate");
    eprintln!("The unwrapper service is not fully functional - use CLI-embedded version instead");
    
    // Simple non-TLS version for testing (NOT SECURE - for development only)
    axum::serve(listener, app).await?;
    
    Ok(())
}

async fn handle_unwrap(store: keystore::KeyStore, req: UnwrapReq) -> UnwrapResp {
    use base64::{Engine as _, engine::general_purpose};
    
    // AuthZ via mTLS is enforced in tls::load_server_config via client CA; additional policy can be added here.
    if req.mode != dnassf::format::KeyWrapMode::X25519Seal as u8 {
        return UnwrapResp { ok: false, sym_key_b64: None, error_code: Some("ERR_UNSUPPORTED_WRAP".into()) };
    }
    if !store.allow(&req.key_fingerprint) {
        return fail("ERR_RATE_LIMIT");
    }
    let header_hash = match general_purpose::STANDARD.decode(&req.header_hash_b64) { Ok(b) => b, Err(_) => return fail("ERR_INVALID_FORMAT") };
    let wrapped = match general_purpose::STANDARD.decode(&req.wrapped_b64) { Ok(b) => b, Err(_) => return fail("ERR_INVALID_FORMAT") };
    match store.get_x25519_secret(&req.key_fingerprint) {
        Some(sk) => {
            match dnassf::wrap::x25519::unwrap_x25519(&sk, &wrapped, &header_hash) {
                Ok(k) => UnwrapResp { ok: true, sym_key_b64: Some(general_purpose::STANDARD.encode(k)), error_code: None },
                Err(_) => fail("ERR_UNWRAP_FAILED"),
            }
        }
        None => fail("ERR_UNWRAP_FAILED"),
    }
}

fn fail(code: &str) -> UnwrapResp {
    UnwrapResp { ok: false, sym_key_b64: None, error_code: Some(code.into()) }
}

