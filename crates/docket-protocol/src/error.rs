use thiserror::Error;

/// Canonical result alias for `docket-protocol`.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Typed validation and protocol failures.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum Error {
    #[error("identifier `{field}` must not be empty")]
    EmptyIdentifier { field: &'static str },

    #[error("identifier `{field}` exceeds maximum length of {max} bytes (got {actual})")]
    IdentifierTooLong {
        field: &'static str,
        max: usize,
        actual: usize,
    },

    #[error("invalid repository slug `{value}`; expected `<owner>/<name>`")]
    InvalidRepoSlug { value: String },

    #[error(
        "invalid lane `{value}`; allowed characters are lowercase ASCII letters, digits, `-`, and `_`"
    )]
    InvalidLane { value: String },

    #[error("invalid line range: start {start} must be >= 1 and <= end {end}")]
    InvalidLineRange { start: u32, end: u32 },

    #[error("invalid severity `{value}`; expected one of p0, p1, p2, nit")]
    InvalidSeverity { value: String },

    #[error(
        "invalid check status `{value}`; expected one of queued, running, passed, failed, cancelled"
    )]
    InvalidCheckStatus { value: String },
}
