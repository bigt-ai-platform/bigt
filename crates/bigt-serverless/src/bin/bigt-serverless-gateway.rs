//! Standalone deployable Serverless Gateway binary (`bigt-serverless-gateway`).
//!
//! Environment variables:
//! - `BIGT_GATEWAY_BIND`: listen address (default `0.0.0.0:8080`)
//! - `BIGT_GATEWAY_STORAGE_ROOT`: directory for per-tenant isolated stores (default `/var/lib/bigt-serverless`)
//! - `BIGT_AUTH_PROXY_URL`: URL of the out-of-process `bigt-auth-proxy` (default `http://127.0.0.1:8787`)
//! - `BIGT_PROXY_SIGNING_KEY`: shared secret used to verify `X-Bigt-Tenant-Grant`

use anyhow::{Context, Result};
use bigt_serverless::SecretString;
use bigt_serverless::auth_proxy::TenantGrantSigner;
use bigt_serverless::gateway::ServerlessGateway;
use std::net::SocketAddr;
use std::path::PathBuf;

#[tokio::main]
async fn main() -> Result<()> {
    let bind_addr: SocketAddr = bigt_env::var("BIGT_GATEWAY_BIND")
        .unwrap_or_else(|_| "0.0.0.0:8080".to_string())
        .parse()
        .context("invalid BIGT_GATEWAY_BIND")?;
    let storage_root = PathBuf::from(
        bigt_env::var("BIGT_GATEWAY_STORAGE_ROOT")
            .unwrap_or_else(|_| "/var/lib/bigt-serverless".to_string()),
    );
    let proxy_endpoint = bigt_env::var("BIGT_AUTH_PROXY_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8787".to_string());
    let signing_key = SecretString::new(
        bigt_env::var("BIGT_PROXY_SIGNING_KEY").context("BIGT_PROXY_SIGNING_KEY is required")?,
    );

    let gw = ServerlessGateway::start(
        bind_addr,
        storage_root,
        proxy_endpoint,
        TenantGrantSigner::new(signing_key),
    )
    .await?;
    eprintln!("bigt-serverless-gateway listening on {}", gw.addr());
    tokio::signal::ctrl_c().await?;
    Ok(())
}
