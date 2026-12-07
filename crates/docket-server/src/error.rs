use std::net::SocketAddr;

use thiserror::Error;

/// Canonical result alias for `docket-server`.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Typed server errors.
#[derive(Debug, Error)]
pub enum Error {
    #[error("invalid bind address `{value}`")]
    InvalidBindAddr {
        value: String,
        #[source]
        source: std::net::AddrParseError,
    },

    #[error("failed to bind TCP listener on {addr}")]
    Bind {
        addr: SocketAddr,
        #[source]
        source: std::io::Error,
    },

    #[error("HTTP server exited with an I/O error")]
    Serve {
        #[source]
        source: std::io::Error,
    },

    #[error(transparent)]
    Protocol(#[from] docket_protocol::Error),
}
