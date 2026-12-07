use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{Actor, DocketId, Error, Lane, Result};

/// Structured severity for code review and scanner findings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    P0,
    P1,
    P2,
    Nit,
}

impl FromStr for Severity {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_ascii_lowercase().as_str() {
            "p0" => Ok(Self::P0),
            "p1" => Ok(Self::P1),
            "p2" => Ok(Self::P2),
            "nit" => Ok(Self::Nit),
            _ => Err(Error::InvalidSeverity {
                value: s.to_owned(),
            }),
        }
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::P0 => "p0",
            Self::P1 => "p1",
            Self::P2 => "p2",
            Self::Nit => "nit",
        };
        f.write_str(label)
    }
}

/// Lifecycle state of an individual review finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingStatus {
    Dismissed,
    Fixed,
    Open,
}

/// Execution state of a CI or specialist verification check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckStatus {
    Cancelled,
    Failed,
    Passed,
    Queued,
    Running,
}

impl FromStr for CheckStatus {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_ascii_lowercase().as_str() {
            "cancelled" => Ok(Self::Cancelled),
            "failed" => Ok(Self::Failed),
            "passed" => Ok(Self::Passed),
            "queued" => Ok(Self::Queued),
            "running" => Ok(Self::Running),
            _ => Err(Error::InvalidCheckStatus {
                value: s.to_owned(),
            }),
        }
    }
}

impl fmt::Display for CheckStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Cancelled => "cancelled",
            Self::Failed => "failed",
            Self::Passed => "passed",
            Self::Queued => "queued",
            Self::Running => "running",
        };
        f.write_str(label)
    }
}

/// Human or policy decision recorded on a Docket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionKind {
    Approved,
    ChangesRequested,
    Comment,
    Steer,
}

/// File path and optional 1-based inclusive line span.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodeLocation {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_line: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_line: Option<u32>,
}

impl CodeLocation {
    pub fn lines(path: impl Into<String>, start_line: u32, end_line: u32) -> Result<Self> {
        if start_line == 0 || end_line < start_line {
            return Err(Error::InvalidLineRange {
                start: start_line,
                end: end_line,
            });
        }
        Ok(Self {
            path: path.into(),
            start_line: Some(start_line),
            end_line: Some(end_line),
        })
    }
}

/// What the branch or pull request aims to accomplish.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Intent {
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue_ref: Option<String>,
}

/// Pointer to an agent work checkpoint and optional Entire-compatible transcript blob.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit_sha: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entire_checkpoint_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transcript_blob_sha256: Option<String>,
    pub files_touched: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_tokens: Option<u64>,
}

/// Structured review or scanner finding (Greptile, Security, Perf, SARIF, or human).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub finding_id: Uuid,
    pub severity: Severity,
    /// Optional 0..=100 confidence score reported by an AI reviewer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence_pct: Option<u8>,
    pub title: String,
    pub body: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<CodeLocation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_patch: Option<String>,
    pub status: FindingStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addressed_by_sha: Option<String>,
}

/// CI check or specialist lane verification status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckRun {
    pub name: String,
    pub status: CheckStatus,
    pub head_sha: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log_blob_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details_url: Option<String>,
}

/// Merge conflict snapshot computed against the target branch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConflictStatus {
    pub base_sha: String,
    pub head_sha: String,
    pub conflicting_files: Vec<String>,
}

/// Human sign-off, redirect, or comment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    pub kind: DecisionKind,
    pub body: String,
}

/// Typed payload carried by a journal entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EntryKind {
    CheckRun(CheckRun),
    Checkpoint(Checkpoint),
    ConflictStatus(ConflictStatus),
    Decision(Decision),
    Finding(Finding),
    Intent(Intent),
}

/// Monotonically ordered, append-only entry on a Docket timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub docket_id: DocketId,
    pub seq: u64,
    pub actor: Actor,
    pub lane: Lane,
    pub created_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// True when the backing heavy artifact blob was purged by a retention policy.
    #[serde(default)]
    pub payload_expired: bool,
    pub body: EntryKind,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_location_rejects_inverted_or_zero_lines() {
        assert!(CodeLocation::lines("src/lib.rs", 10, 20).is_ok());
        assert_eq!(
            CodeLocation::lines("src/lib.rs", 0, 5),
            Err(Error::InvalidLineRange { start: 0, end: 5 })
        );
        assert_eq!(
            CodeLocation::lines("src/lib.rs", 12, 8),
            Err(Error::InvalidLineRange { start: 12, end: 8 })
        );
    }

    #[test]
    fn entry_json_round_trip() -> std::result::Result<(), Box<dyn std::error::Error>> {
        let lane = Lane::parse("security")?;
        let actor = Actor::delegated_agent("sec-reviewer", "penso")?;
        let entry = Entry {
            docket_id: DocketId::new(),
            seq: 1,
            actor,
            lane,
            created_at: Utc::now(),
            idempotency_key: Some("sec-run-1".to_owned()),
            payload_expired: false,
            body: EntryKind::Finding(Finding {
                finding_id: Uuid::now_v7(),
                severity: Severity::P1,
                confidence_pct: Some(92),
                title: "Missing tenant scope".to_owned(),
                body: "Filter by tenant_id inside the query.".to_owned(),
                location: None,
                suggested_patch: None,
                status: FindingStatus::Open,
                addressed_by_sha: None,
            }),
        };

        let encoded = serde_json::to_string(&entry)?;
        let decoded: Entry = serde_json::from_str(&encoded)?;
        assert_eq!(decoded, entry);
        Ok(())
    }
}
