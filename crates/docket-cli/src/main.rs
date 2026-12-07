use clap::Parser;
use docket_cli::Error;
use docket_cli::cli::{CheckCommand, Cli, Command, FindingCommand, SkillCommand, TokenCommand};

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let command = match cli.command {
        Command::Status => "status",
        Command::Login => "login",
        Command::Token {
            action: TokenCommand::Mint { .. },
        } => "token mint",
        Command::Finding {
            action: FindingCommand::Add { .. },
        } => "finding add",
        Command::Check {
            action: CheckCommand::Set { .. },
        } => "check set",
        Command::Skill {
            action: SkillCommand::Install,
        } => "skill install",
    };

    Err(Error::NotImplemented { command }.into())
}
