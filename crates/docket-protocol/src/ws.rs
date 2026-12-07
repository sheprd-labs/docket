use serde::{Deserialize, Serialize};

use crate::{DocketId, DocketSummary, Entry, Lane, RepoSlug};

/// Frames sent by clients (Sheprd, Web UI, or outbound specialist workers) over WebSockets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientFrame {
    /// Subscribe to live summary updates across one repository.
    SubscribeRepo { repo: RepoSlug },
    /// Subscribe to a single Docket timeline starting strictly after `resume_after`.
    SubscribeDocket {
        docket_id: DocketId,
        resume_after: u64,
    },
    /// Register an outbound specialist worker for push triggers on specific lanes.
    RegisterWorker {
        worker_name: String,
        lanes: Vec<Lane>,
    },
    /// Keepalive ping.
    Ping { nonce: u64 },
}

/// Frames pushed by `docketd` over WebSockets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerFrame {
    /// Handshake acknowledgement advertising protocol version.
    Hello { protocol_version: u32 },
    /// Live projection update for Control Tower and Sheprd sidebar badges.
    SummaryUpdated { summary: Box<DocketSummary> },
    /// Ordered append-only entry on a subscribed Docket.
    EntryAppended { entry: Box<Entry> },
    /// Action trigger dispatched to a subscribed outbound specialist worker.
    WorkerTrigger {
        docket_id: DocketId,
        repo: RepoSlug,
        branch: String,
        head_sha: String,
        lane: Lane,
        triggered_by: String,
    },
    /// Keepalive pong.
    Pong { nonce: u64 },
    /// Protocol or authorization failure scoped to the connection.
    Error { code: String, message: String },
}
