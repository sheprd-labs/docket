# Docket

**Self-hostable, agent-first Change Journal & PR Control Tower — built in Rust.**

Docket replaces noisy, human-only pull-request comment threads with a real-time, structured journal built for coding agents, specialist review bots (Greptile, Security, Performance, Docs), CI runners, and the humans supervising them.

## Why Docket?

- **Agent-native timeline, not markdown blobs:** Every branch or pull request is a typed timeline of *intent*, *agent checkpoints & transcripts*, *structured findings* (`P0`–`Nit`, file/line, suggested patch, resolution status), *specialist lanes*, *CI check runs*, *live merge conflicts*, and *human decisions*.
- **First-class agent identity without OAuth app sprawl:** Log in once, then run named local or specialist agents (`--as sec-reviewer --lane security`) or mint short-lived, branch-scoped delegated tokens (`sub = agent`, `act = human`).
- **Adopted in minutes via GitHub Mirror Mode:** Point `docketd` at an existing GitHub repository to get a fast local/self-hosted PR cache, parsed Greptile findings, and real-time WebSocket updates while teammates and outside contributors keep using GitHub.
- **Built for Sheprd from Day 1:** `docket-protocol` is a zero-runtime, pure-Rust crate designed for native desktop integration in [Sheprd](https://github.com/sheprd-labs/sheprd) (showing live docket status, PR number, checks, findings, and conflict state).
- **One binary, solo to enterprise multi-cloud:** Same `docketd` binary runs locally with Docker Compose or scales across Azure (Entra ID, Flexible Postgres, Azure Blob), Google Cloud (Cloud Identity, Cloud SQL, GCS), AWS (RDS, S3), and air-gapped Kubernetes via standard OIDC, PostgreSQL RLS, `object_store`, and OpenTelemetry.
- **Default agent skills included:** Ships `skills/` (`docket-author`, `docket-reviewer`, `docket-ci`) so Claude Code, Codex, Gemini CLI, Cursor, and Sheprd agents can report progress, read findings, and mark fixes out of the box.

## Workspace Layout

| Path | Responsibility |
| --- | --- |
| `crates/docket-protocol` | Pure wire/domain types (`Docket`, `DocketSummary`, `Actor`, `Entry`, `Finding`, `CheckRun`, `WsFrame`), validation, and parsers; no async runtime, database, or UI dependencies. Shared directly with Sheprd. |
| `crates/docket-server` | `docketd` single-binary HTTP, WebSocket, MCP, `/compat/github/*` shim, mirror workers, and retention janitor. |
| `crates/docket-cli` | `docket` command-line tool for humans, CI scripts, and coding agents (`login`, `status`, `token`, `finding`, `check`, `skill`). |
| `skills/` | Built-in `SKILL.md` agent skills (`docket-author`, `docket-reviewer`, `docket-ci`). |
| `ARCHITECTURE.md` | Full system architecture, storage model, auth model, CI runner integration, and phased MVP plan. |
| `AGENTS.md` | Engineering, Rust, security, and verification standards for contributors and coding agents. |

## Quick Start (Workspace Check)

```sh
cargo test
cargo clippy --all-targets
just check-file-size
```

## License

Copyright (c) 2026 Sheprd Labs. **All Rights Reserved** — see [`LICENSE`](LICENSE).
