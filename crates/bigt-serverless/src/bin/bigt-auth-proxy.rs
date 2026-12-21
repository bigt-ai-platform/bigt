//! Standalone deployable Auth Proxy binary (`bigt-auth-proxy`).
//!
//! Environment variables:
//! - `BIGT_PROXY_BIND`: listen address (default `127.0.0.1:8787`)
//! - `BIGT_PROXY_UPSTREAM`: upstream provider socket address (e.g. `127.0.0.1:8788`)
//! - `BIGT_PROXY_SIGNING_KEY`: shared secret used to verify `X-Bigt-Tenant-Grant`
//! - `BIGT_PROXY_VAULT_FILE`: durable mode-0600 full vault snapshot, also accepts
//!   legacy JSON `tenant_id -> { provider -> secret }` seeds and upgrades them.
//!   Use a private persistent directory, and never share a file between proxies.

use anyhow::{Context, Result};
use bigt_serverless::SecretString;
use bigt_serverless::auth_proxy::{AuthProxyServer, TenantGrantSigner, TenantSecretVault};
use std::net::SocketAddr;

#[tokio::main]
async fn main() -> Result<()> {
    let bind_addr: SocketAddr = bigt_env::var("BIGT_PROXY_BIND")
        .unwrap_or_else(|_| "127.0.0.1:8787".to_string())
        .parse()
        .context("invalid BIGT_PROXY_BIND")?;
    let upstream_addr: SocketAddr = bigt_env::var("BIGT_PROXY_UPSTREAM")
        .context("BIGT_PROXY_UPSTREAM is required")?
        .parse()
        .context("invalid BIGT_PROXY_UPSTREAM")?;
    let signing_key = SecretString::new(
        bigt_env::var("BIGT_PROXY_SIGNING_KEY").context("BIGT_PROXY_SIGNING_KEY is required")?,
    );

    let vault = match bigt_env::var("BIGT_PROXY_VAULT_FILE") {
        Ok(path) => {
            TenantSecretVault::open(path).context("failed to open durable auth proxy vault")?
        }
        Err(_) => TenantSecretVault::new(),
    };

    let server = AuthProxyServer::start(
        bind_addr,
        upstream_addr,
        TenantGrantSigner::new(signing_key),
        vault,
    )
    .await?;
    eprintln!("bigt-auth-proxy listening on {}", server.addr());
    tokio::signal::ctrl_c().await?;
    Ok(())
}
