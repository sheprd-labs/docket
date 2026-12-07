use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::{Error, MAX_IDENT_BYTES, Result};

/// Distinguishes humans, delegated coding/review agents, org bots, and CI systems.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActorKind {
    Agent,
    Bot,
    Ci,
    Human,
}

/// Logical verification or work lane (for example: `impl`, `security`, `perf`, `greptile`, `ci`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Lane(String);

impl Lane {
    /// Parses and validates a lane identifier.
    pub fn parse(value: impl Into<String>) -> Result<Self> {
        let value = value.into();
        if value.is_empty() {
            return Err(Error::EmptyIdentifier { field: "lane" });
        }
        if value.len() > MAX_IDENT_BYTES {
            return Err(Error::IdentifierTooLong {
                field: "lane",
                max: MAX_IDENT_BYTES,
                actual: value.len(),
            });
        }
        let valid = value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_');
        if !valid {
            return Err(Error::InvalidLane { value });
        }
        Ok(Self(value))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Lane {
    type Error = Error;

    fn try_from(value: String) -> Result<Self> {
        Self::parse(value)
    }
}

impl From<Lane> for String {
    fn from(value: Lane) -> Self {
        value.0
    }
}

impl FromStr for Lane {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        Self::parse(s)
    }
}

impl fmt::Display for Lane {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// First-class attribution attached to every journal entry.
///
/// Delegated coding and review agents carry both their own name/provider/model
/// and the human principal (`delegated_by`) who authorized them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Actor {
    pub kind: ActorKind,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delegated_by: Option<String>,
}

impl Actor {
    pub fn human(name: impl Into<String>) -> Result<Self> {
        let name = validate_ident("actor.name", name.into())?;
        Ok(Self {
            kind: ActorKind::Human,
            name,
            provider: None,
            model: None,
            session_id: None,
            delegated_by: None,
        })
    }

    pub fn delegated_agent(
        name: impl Into<String>,
        delegated_by: impl Into<String>,
    ) -> Result<Self> {
        let name = validate_ident("actor.name", name.into())?;
        let delegated_by = validate_ident("actor.delegated_by", delegated_by.into())?;
        Ok(Self {
            kind: ActorKind::Agent,
            name,
            provider: None,
            model: None,
            session_id: None,
            delegated_by: Some(delegated_by),
        })
    }

    pub fn bot(name: impl Into<String>, provider: impl Into<String>) -> Result<Self> {
        let name = validate_ident("actor.name", name.into())?;
        let provider = validate_ident("actor.provider", provider.into())?;
        Ok(Self {
            kind: ActorKind::Bot,
            name,
            provider: Some(provider),
            model: None,
            session_id: None,
            delegated_by: None,
        })
    }
}

pub(crate) fn validate_ident(field: &'static str, value: String) -> Result<String> {
    if value.trim().is_empty() {
        return Err(Error::EmptyIdentifier { field });
    }
    if value.len() > MAX_IDENT_BYTES {
        return Err(Error::IdentifierTooLong {
            field,
            max: MAX_IDENT_BYTES,
            actual: value.len(),
        });
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lane_validation_accepts_lowercase_and_rejects_spaces() {
        let lane = Lane::parse("sec_review-1");
        assert!(lane.is_ok());
        assert_eq!(
            Lane::parse("Bad Lane"),
            Err(Error::InvalidLane {
                value: "Bad Lane".to_owned(),
            })
        );
    }

    #[test]
    fn delegated_agent_requires_both_identities() {
        let actor = Actor::delegated_agent("sec-reviewer", "penso");
        assert!(actor.is_ok());
        assert_eq!(
            Actor::delegated_agent("sec-reviewer", "   "),
            Err(Error::EmptyIdentifier {
                field: "actor.delegated_by",
            })
        );
    }
}
