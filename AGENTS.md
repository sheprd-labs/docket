# AGENTS.md

Engineering guidance for contributors and coding agents working in **Docket**.
Read this alongside `README.md`, `ARCHITECTURE.md`, and the code before making changes.

## Priorities

- Keep changes small, explicit, and focused on the root cause.
- Preserve user and other agents' changes. Never revert unrelated edits.
- Protect protocol compatibility (`docket-protocol`), tenant isolation, bounded resource use, and real-time responsiveness.
- Add regression tests for changed behavior and report what was actually verified.

## Architecture & Layering

- Keep dependency direction strictly downward:
  - `docket-protocol` must remain pure Rust with **no** async runtime (`tokio`), database, HTTP server, or UI dependencies. External clients (including Sheprd) depend on it directly.
  - Keep domain state transitions separate from transport, storage drivers, and mirror polling.
  - Define shared wire and domain types once in `docket-protocol` and re-export them. Never create mirror enums or convert between them through strings.
- **File size limit: 1,000 lines.** No Rust, Python, shell, TypeScript, or SQL file may exceed 1,000 lines, tests included; `just check-file-size` enforces it. Split modules by responsibility before crossing the limit rather than adding exceptions.
- Split modules by responsibility; the line limit is a ceiling, not a reason for arbitrary cuts.
- Keep APIs narrow. Use private items by default and `pub(super)` or `pub(crate)` only where needed.
- Do not add a crate, runtime, service container, or speculative abstraction without a concrete need. Keep dependency versions centralized in `[workspace.dependencies]`.

## Rust Conventions

- **No `unwrap()` or `expect()` in production code.** Workspace clippy lints deny `unwrap_used`, `expect_used`, and `panic`. Any test-only allowance must stay strictly scoped to `#[cfg(test)]`.
- **Prefer safe Rust.** `unsafe_code` is denied at the workspace level. Never introduce `unsafe` unless there is no practical safe alternative, and document safety invariants exhaustively.
- **Typed errors everywhere:**
  - Every crate exposes its own root `Error` and `Result<T, E = Error>` (`pub use error::{Error, Result}`) defined with `thiserror`.
  - Feature modules define their own `error.rs` `Error` enum (variants unprefixed by the feature name) and wrap it into the crate's root `Error` via `#[error(transparent)] Feature(#[from] feature::Error)`.
  - Never use `String` or `&str` as an error type internally. Propagate errors with `?` and preserve original causes with `#[from]` / `#[source]`.
  - Use `anyhow::Result` only at binary entrypoints (`main.rs`) and test harnesses.
- **Idiomatic APIs:**
  - Require only the capabilities an operation needs (`AsRef<Path>`, `AsRef<str>`, `IntoIterator`, slices, `&str`).
  - Prefer `impl Trait` or named generics for static dispatch; reserve `dyn Trait` for genuine runtime heterogeneity (such as pluggable `Store`, `BlobStore`, or `EventBus` backends).
  - Do not introduce custom traits merely to wrap a single struct.
  - Use enums for closed alternatives (actor kinds, entry kinds, severities, lanes, connection phases). Parse untrusted strings at boundaries into domain types (`TryFrom` / `FromStr`), then match on typed values.
  - Derive standard traits (`Debug`, `Clone`, `PartialEq`, `Eq`, `Hash`) where semantically valid. Redact secrets inside custom `Debug` implementations on wrapper types (never log raw tokens or credentials).
- **Parallel-PR hygiene:**
  - Never hard-code brittle counts (`assert_eq!(list.len(), 12)`) for lists that features grow.
  - Keep unordered enum variants, registries, and struct fields cleanly organized to minimize merge conflicts.
- Comments should explain invariants, security boundaries, or non-obvious decisions—never narrate obvious code.

## Security, Multi-Tenancy & Bounds

- **Tenant isolation is mandatory:** Every server query, cache key, blob path, and WebSocket subscription must be scoped to a `tenant_id`. PostgreSQL queries run inside a transaction with Row-Level Security (`app.tenant_id`) set.
- **No cross-tenant blob deduplication:** CAS keys are always tenant-prefixed (`<tenant_id>/blobs/...`).
- **Treat all external input as untrusted:** GitHub/GitLab webhooks, PR markdown, SARIF files, agent transcripts, CI logs, and WebSocket frames must enforce explicit byte limits, bounded queues, and idempotency keys.
- **Dual-identity delegated tokens:** Delegated agent tokens always carry both the agent identity and human delegator (`act`), and effective permissions are always the intersection `human_perms ∩ token_scopes`.
- **Redact before persistence:** Run secret redaction before writing transcripts, tool outputs, or logs to storage or Git refs.
- **Air-gap friendly:** Never add runtime dependencies on external CDNs, fonts, or telemetry endpoints.

## Command Line & Default Skills

- Every capability an agent or script can use should be exposed cleanly through `docket <command>` with `--json` output and documented exit codes.
- Keep `skills/docket-*/SKILL.md` in sync whenever CLI subcommands, flags, or workflows change.

## Verification

Before handing off changes, run fast checks and report what actually ran:
- `cargo test`
- `cargo clippy --all-targets`
- `just check-file-size`
- `git diff --check`

## Git & Handoff

- Commit, push, or open PRs only when explicitly requested.
- Never commit credentials, tokens, or real private transcripts.
- Use conventional commit subjects (`feat:`, `fix:`, `docs:`, `refactor:`, `chore:`) describing the user-visible change.
