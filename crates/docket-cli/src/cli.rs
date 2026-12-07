use clap::{Parser, Subcommand};
use docket_protocol::{CheckStatus, Lane, Severity};

/// Command-line client for Docket (used by humans, CI scripts, and coding agents).
#[derive(Debug, Parser)]
#[command(name = "docket", version, about)]
pub struct Cli {
    /// Base URL of the Docket server.
    #[arg(long, env = "DOCKET_URL", default_value = "http://127.0.0.1:4040")]
    pub server: String,

    /// Emit machine-readable JSON output.
    #[arg(long, global = true)]
    pub json: bool,

    /// Named agent identity to attribute entries to (for delegated local runs).
    #[arg(long = "as", env = "DOCKET_AGENT", global = true)]
    pub as_agent: Option<String>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Show server health and active docket status for the current branch.
    Status,
    /// Authenticate this machine against a Docket server (OAuth 2.1 / Device Flow).
    Login,
    /// Manage short-lived, branch-scoped delegated agent tokens.
    Token {
        #[command(subcommand)]
        action: TokenCommand,
    },
    /// Create or update structured review findings.
    Finding {
        #[command(subcommand)]
        action: FindingCommand,
    },
    /// Report CI or specialist verification checks.
    Check {
        #[command(subcommand)]
        action: CheckCommand,
    },
    /// Install bundled agent skills (`SKILL.md`) for Claude Code, Codex, Gemini CLI, and Sheprd.
    Skill {
        #[command(subcommand)]
        action: SkillCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum TokenCommand {
    /// Mint a branch-scoped delegated token for a named coding or review agent.
    Mint {
        #[arg(long)]
        lane: Lane,
        #[arg(long)]
        repo: String,
        #[arg(long)]
        branch: String,
        #[arg(long, default_value = "2h")]
        ttl: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum FindingCommand {
    /// Post a structured review finding onto the current or named docket.
    Add {
        #[arg(long)]
        lane: Lane,
        #[arg(long)]
        severity: Severity,
        #[arg(long)]
        file: Option<String>,
        #[arg(long)]
        line: Option<u32>,
        title: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum CheckCommand {
    /// Set or update a check run status on a specialist or CI lane.
    Set {
        #[arg(long)]
        lane: Lane,
        #[arg(long)]
        name: String,
        #[arg(long)]
        status: CheckStatus,
        #[arg(long)]
        summary: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum SkillCommand {
    /// Install default Docket skills into the user's agent skills directory.
    Install,
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;

    #[test]
    fn parses_delegated_finding_command() -> Result<(), Box<dyn std::error::Error>> {
        let cli = Cli::try_parse_from([
            "docket",
            "--as",
            "sec-reviewer",
            "--json",
            "finding",
            "add",
            "--lane",
            "security",
            "--severity",
            "p1",
            "--file",
            "src/auth.rs",
            "--line",
            "42",
            "Missing tenant scope",
        ])?;

        assert!(cli.json);
        assert_eq!(cli.as_agent.as_deref(), Some("sec-reviewer"));
        Ok(())
    }
}
