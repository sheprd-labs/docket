use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{Error, Lane, MAX_IDENT_BYTES, Result};

/// Unique identifier for a tenant (hard isolation boundary).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TenantId(Uuid);

impl TenantId {
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    #[must_use]
    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    #[must_use]
    pub fn as_uuid(&self) -> Uuid {
        self.0
    }
}

impl Default for TenantId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for TenantId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Unique identifier for a Docket (one active branch or pull request journal).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DocketId(Uuid);

impl DocketId {
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    #[must_use]
    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    #[must_use]
    pub fn as_uuid(&self) -> Uuid {
        self.0
    }
}

impl Default for DocketId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for DocketId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Normalized `<owner>/<name>` repository identifier.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct RepoSlug(String);

impl RepoSlug {
    pub fn parse(value: impl Into<String>) -> Result<Self> {
        let value = value.into();
        if value.len() > MAX_IDENT_BYTES {
            return Err(Error::IdentifierTooLong {
                field: "repo",
                max: MAX_IDENT_BYTES,
                actual: value.len(),
            });
        }
        let mut parts = value.split('/');
        let valid = match (parts.next(), parts.next(), parts.next()) {
            (Some(owner), Some(name), None) => {
                !owner.is_empty()
                    && !name.is_empty()
                    && !owner.contains(char::is_whitespace)
                    && !name.contains(char::is_whitespace)
            }
            _ => false,
        };
        if !valid {
            return Err(Error::InvalidRepoSlug { value });
        }
        Ok(Self(value))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for RepoSlug {
    type Error = Error;

    fn try_from(value: String) -> Result<Self> {
        Self::parse(value)
    }
}

impl From<RepoSlug> for String {
    fn from(value: RepoSlug) -> Self {
        value.0
    }
}

impl FromStr for RepoSlug {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        Self::parse(s)
    }
}

impl fmt::Display for RepoSlug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Upstream forge when a Docket is mirrored from an external host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExternalHost {
    AzureDevOps,
    GitHub,
    GitLab,
}

/// Link to a mirrored PR or merge request on an external Git host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalRef {
    pub host: ExternalHost,
    pub number: u64,
    pub url: String,
}

/// Lifecycle state of a Docket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DocketState {
    Closed,
    Draft,
    Merged,
    Open,
}

/// Aggregate CI status across all checks on the head commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CiState {
    Failing,
    None,
    Passing,
    Running,
}

/// Live mergeability state against the target branch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MergeState {
    Behind,
    Clean,
    Conflicted,
    Unknown,
}

/// Compact, real-time projection consumed by Control Tower lists and Sheprd's
/// worktree sidebar (PR/docket number, status, CI, mergeability, findings).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocketSummary {
    pub id: DocketId,
    pub tenant_id: TenantId,
    pub repo: RepoSlug,
    /// Monotonic per-repository docket number (distinct from any external PR number).
    pub number: u64,
    pub title: String,
    pub branch: String,
    pub base_branch: String,
    pub head_sha: String,
    pub state: DocketState,
    pub ci_state: CiState,
    pub merge_state: MergeState,
    pub open_p0_findings: u32,
    pub open_p1_findings: u32,
    pub open_other_findings: u32,
    pub active_lanes: Vec<Lane>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external: Option<ExternalRef>,
    pub latest_seq: u64,
    pub updated_at: DateTime<Utc>,
}

/// Full Docket header record (entries stream separately via seq-ordered queries / WS).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Docket {
    pub summary: DocketSummary,
    pub description: String,
    pub author: String,
    pub created_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repo_slug_validation() {
        assert!(RepoSlug::parse("sheprd-labs/docket").is_ok());
        assert!(RepoSlug::parse("invalid").is_err());
        assert!(RepoSlug::parse("a/b/c").is_err());
        assert!(RepoSlug::parse("sheprd labs/docket").is_err());
    }
}
