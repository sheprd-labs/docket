use std::net::SocketAddr;

use crate::{Error, Result};

/// Default bind address for local self-hosted development.
pub const DEFAULT_BIND_ADDR: &str = "127.0.0.1:4040";

/// Runtime configuration for `docketd`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub bind_addr: SocketAddr,
}

impl Config {
    /// Parses configuration from explicit string inputs.
    pub fn from_bind_str(bind: &str) -> Result<Self> {
        let bind_addr = bind.parse().map_err(|source| Error::InvalidBindAddr {
            value: bind.to_owned(),
            source,
        })?;
        Ok(Self { bind_addr })
    }

    /// Loads configuration from environment variables with safe local defaults.
    pub fn from_env() -> Result<Self> {
        let bind = std::env::var("DOCKET_BIND").unwrap_or_else(|_| DEFAULT_BIND_ADDR.to_owned());
        Self::from_bind_str(&bind)
    }
}
