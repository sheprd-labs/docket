//! Pure domain and wire types for Docket.
//!
//! This crate intentionally has no async runtime, database, HTTP server, or UI
//! dependencies so clients such as Sheprd, CLI tools, and agent workers can
//! share one canonical protocol definition.

pub mod actor;
pub mod docket;
pub mod entry;
pub mod error;
pub mod ws;

pub use actor::{Actor, ActorKind, Lane};
pub use docket::{
    CiState, Docket, DocketId, DocketState, DocketSummary, ExternalHost, ExternalRef, MergeState,
    RepoSlug, TenantId,
};
pub use entry::{
    CheckRun, CheckStatus, Checkpoint, CodeLocation, ConflictStatus, Decision, DecisionKind, Entry,
    EntryKind, Finding, FindingStatus, Intent, Severity,
};
pub use error::{Error, Result};
pub use ws::{ClientFrame, ServerFrame};

/// Protocol version advertised during handshakes and health checks.
pub const PROTOCOL_VERSION: u32 = 1;

/// Maximum UTF-8 byte length of a short identifier (agent name, lane, branch).
pub const MAX_IDENT_BYTES: usize = 128;

/// Maximum UTF-8 byte length of a single inline summary or finding body.
pub const MAX_SUMMARY_BYTES: usize = 16 * 1024;
