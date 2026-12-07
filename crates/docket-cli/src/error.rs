use thiserror::Error;

/// Canonical result alias for `docket-cli`.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Typed CLI failures.
#[derive(Debug, Error)]
pub enum Error {
    #[error("command `{command}` is not implemented yet (planned for Phase 1 MVP)")]
    NotImplemented { command: &'static str },

    #[error(transparent)]
    Protocol(#[from] docket_protocol::Error),
}
