# Docket Architecture

This document defines the system architecture for **Docket** (`docket`, `docketd`, `docket-protocol`): a self-hostable, multi-tenant, agent-first Change Journal and PR Control Tower built in Rust.

---

## 1. Design Principles

1. **Journal first, diff on demand.** Humans supervising parallel coding agents need intent, unresolved findings by severity, CI health, mergeability, and expandable agent transcripts before reading raw diffs.
2. **Same binary from 1 developer to multi-tenant enterprise.** One static Rust binary (`docketd`) deploys via Docker Compose for a solo dev or small team and scales horizontally across Azure, GCP, AWS, and on-prem Kubernetes by swapping configuration—not code.
3. **Cloud-neutral compliance by default.** Standard OIDC, ambient Workload Identity (Entra Managed Identity, GKE Workload Identity, EKS Pod Identity), PostgreSQL Row-Level Security (RLS), Apache Arrow `object_store`, OpenTelemetry (OTLP), structured OCSF audit logs, embedded web assets, and zero external phone-home.
4. **Protocol-first for Sheprd and agents.** `docket-protocol` has zero runtime, DB, or UI dependencies so [Sheprd](https://github.com/sheprd-labs/sheprd) embeds native Docket status, PR numbers, findings, checks, and live WebSocket updates from Day 1.
5. **Heroku-simple adoption via Git and Mirror Mode.** Teams adopt Docket in minutes without migrating Git hosting or breaking external OSS contributors.

---

## 2. High-Level System Topology

```mermaid
flowchart TB
    subgraph Clients["Clients & Specialist Agents"]
        Sheprd["Sheprd Desktop / iOS<br/>(uses docket-protocol)"]
        Web["Embedded Web UI<br/>(Control Tower + Journal)"]
        CLI["docket CLI + Default Skills<br/>(Claude Code · Codex · Gemini · Cursor)"]
        Workers["Specialist Agent Workers<br/>(Security · Perf · Docs · CI Runners)"]
        Chat["Connectors<br/>(Microsoft Teams · Slack · Discord)"]
    end

    subgraph Server["docketd (Single Stateless Rust Binary)"]
        API["Axum HTTP + WebSockets<br/>(seq-ordered push & resume)"]
        MCP["Native MCP Server (/mcp)"]
        Compat["/compat/github/* Shim + SARIF Ingest"]
        Mirror["Mirror Engine<br/>(GitHub · GitLab · Azure DevOps)"]
        Auth["Auth & Policy<br/>(OIDC · Delegated Agent JWTs · CI OIDC · RLS)"]
        Redact["Redactor & Retention Janitor"]
    end

    subgraph Infra["Pluggable Storage & Bus"]
        PG["PostgreSQL (RLS)<br/>Metadata · Event Envelopes · FTS on Summaries"]
        Bus["EventBus Trait<br/>(In-Mem · PG NOTIFY · NATS · Service Bus / Pub/Sub)"]
        Blob["object_store CAS<br/>(Local FS · Azure Blob · GCS · S3)"]
        Git["Optional Async Git Export<br/>(Entire-compatible refs/entire/checkpoints/*)"]
    end

    Sheprd <--> API
    Web <--> API
    CLI --> API
    CLI --> MCP
    Workers <-->|"Outbound WS (firewall-friendly)"| API
    Chat <--> API

    API --> Auth
    API --> Redact
    Mirror --> Redact
    Compat --> Redact

    Redact --> PG
    Redact --> Blob
    API <--> Bus
    Blob -.-> Git
```

---

## 3. Crate & Layer Boundaries

Dependency direction is strictly downward:

```text
docket-cli ─────┐
                ├──▶ docket-protocol (pure domain & wire types; zero async/DB/UI)
docket-server ──┤
                └──▶ (future) docket-store / docket-mirror / docket-connectors
sheprd (ext) ───┘
```

- **`crates/docket-protocol`:** Single source of truth for `Docket`, `DocketSummary`, `Actor`, `Entry`, `Finding`, `CheckRun`, `ConflictStatus`, `Lane`, `WsFrame`, and wire validation. Reused directly by Sheprd, `docket-cli`, `docket-server`, and external Rust agent workers.
- **`crates/docket-server` (`docketd`):** Axum HTTP/WebSocket server, authentication, PostgreSQL store, `object_store` CAS blob store, pluggable `EventBus`, GitHub/ADO Mirror Engine, `/compat/github/*` shim, MCP endpoint, chat connectors, and retention janitor.
- **`crates/docket-cli` (`docket`):** CLI for humans, CI scripts, and coding agents, plus `docket skill install` to install bundled agent skills.
- **`skills/`:** Built-in `SKILL.md` skills (`docket-author`, `docket-reviewer`, `docket-ci`).

---

## 4. Storage Architecture (Artifacts & High-Volume Events)

Docket separates data into **three distinct storage tiers** so heavy artifacts never bloat relational tables or Git clones:

### 4.1 Hot Metadata & Event Envelopes (PostgreSQL)
- **Mutable state:** Tenants, users, teams, repositories, dockets (branches/PRs), finding resolution state (`open | fixed | dismissed`), check run summaries, bot principals, and mirror cursors.
- **Claim-Check event log (`docket_events`):** Stores only compact envelopes (~300 bytes):
  `(tenant_id, docket_id, seq, kind, actor_json, lane, created_at, summary_json, payload_blob_sha256, payload_bytes, idempotency_key)`.
  - Partitionable by `(tenant_id, month)` at high scale.
  - Strict idempotency via `(docket_id, idempotency_key)` so agent and CI retries never duplicate entries.
- **Search:** PostgreSQL `tsvector` indexes only titles, prompts, summaries, finding bodies, file paths, and failing test names—never multi-megabyte raw logs or tool dumps.

### 4.2 Heavy Immutable Artifacts (Content-Addressed Object Storage)
- Powered by Apache Arrow’s **`object_store`** crate: one trait supporting **Local FS**, **Azure Blob Storage (`az://`)**, **Google Cloud Storage (`gs://`)**, and **Amazon S3 / MinIO (`s3://`)** with ambient cloud Workload Identity.
- **Tenant-prefixed CAS keys:** `<tenant_id>/blobs/<sha256[0..2]>/<sha256>.zst`
  - Deduplicates safely *within* a tenant without cross-tenant existence side-channels.
  - Makes tenant offboarding, storage quotas, and per-tenant KMS encryption straightforward.
- **Streaming to sealed blobs:** Live agent turns and CI logs buffer in an ephemeral stream segment while fanning out over WebSockets, then seal into zstd-compressed blobs (using seekable zstd frames + turn index for large transcripts so the UI fetches any turn via HTTP Range requests).

### 4.3 Optional Git Provenance Export (Entire-Compatible)
- Git is **not** used as the live event bus.
- Optionally per repository, Docket asynchronously exports compact, redacted checkpoint bundles to `refs/entire/checkpoints/*` (or a sidecar archive remote) linked by `Entire-Checkpoint:` trailers for portable Git provenance.

### 4.4 Redaction, Visibility Split & Retention Cleanup
- **Redaction:** Secret scrubbing runs client-side (CLI/Sheprd) and server-side on ingest before persisting blobs or envelopes.
- **Visibility split:** On public/OSS repositories, summaries, findings, and CI checks can be public while **raw agent transcripts default to team-private** (opt-in public per checkpoint).
- **Host & repo retention janitor:** Because envelopes are separate from blobs, hosts configure tiered cleanup policies (e.g., expire raw CI logs 30d after merge, archive/delete raw transcript blobs after 90d, prune or cold-archive closed dockets after 180d). Expired blobs set `payload_expired = true` on the envelope without breaking timeline history.

---

## 5. Multi-Tenant Auth & First-Class Agent Identity

### 5.1 Tenancy & Isolation
- Hierarchy: `Tenant -> Users / Teams / Repositories / Principals`.
- Self-hosted single-team deployments auto-bootstrap a default tenant.
- Every tenant-scoped table carries `tenant_id NOT NULL` and enforces **PostgreSQL Row-Level Security (RLS)** (`SET LOCAL app.tenant_id = $1` per transaction) as defense in depth.

### 5.2 Human Auth (Zero-Friction JIT)
- Standard **OIDC** covers Microsoft Entra ID, Google Workspace / Cloud Identity, GitHub, GitLab, Okta, Keycloak, and Authentik.
- First login provisions the user and syncs team memberships from OIDC group claims or org membership (JIT provisioning).
- Web UI uses HttpOnly cookies; Sheprd Desktop and `docket` CLI use **OAuth 2.1 + PKCE** and **Device Flow** (for SSH/headless machines).

### 5.3 Agent, Specialist Reviewer & CI Auth (No OAuth App per Agent)
Auth separates **who is authorized** from **which named agent spoke**:

1. **Named Local / Delegated Coding & Review Agents:**
   - Developer logs in once (`docket login`).
   - Interactive local runs pass `--as <agent-name> --lane <lane>` (recorded as `Actor::Agent { name, lane, delegated_by }`).
   - Autonomous/sandboxed runs mint a short-lived, branch-scoped delegated token (`docket token mint --as sec-reviewer --lane security --repo org/repo --branch feat/x --ttl 2h`) encoding standard JWT `sub` (agent/session) + `act` (human delegator).
   - **Effective permissions = `human_permissions ∩ token_scopes`.** A prompt-injected agent cannot escalate beyond its assigned branch or repo, and revoking the human immediately invalidates all delegated tokens.
2. **CI Runners (Passwordless OIDC Federation):**
   - Verifies native OIDC JWTs from GitHub Actions, Azure Pipelines, Google Cloud Build, GitLab CI, and Buildkite and exchanges them for short-lived `docket:write:checks` tokens—zero static CI secrets.
3. **Org-Wide Shared Bots & `/compat/github/*` Shim:**
   - Registered as Named Bot Principals (`dkt_bot_...` hashed tokens or OAuth 2.1 Client Credentials) with explicit repo allowlists and scopes.

---

## 6. Specialist Agents, Connectors & Protocol Surfaces

1. **Outbound WebSocket Workers (`wss://.../v1/workers/connect`):**
   - Specialist agents (Security, Performance, Architecture, Docs) and self-hosted CI runners connect *outbound*—no public webhook URL or firewall holes required.
   - Receive subscribed events (`docket.pushed`, `docket.triggered:<lane>`, `@mention`) and stream live status, `Finding`, and `CheckRun` cards back.
2. **Native MCP Server (`/mcp`):**
   - Exposes structured tools (`docket_get`, `docket_diff`, `docket_post_finding`, `docket_mark_fixed`, `docket_post_checkpoint`, `docket_post_check`) for Claude Code, Codex, Gemini CLI, Cursor, and Sheprd.
3. **SARIF Ingestion:**
   - First-class import of SARIF payloads from CodeQL, Semgrep, Trivy, Clippy, and internal scanners directly into typed `Finding` cards.
4. **`/compat/github/*` Shim:**
   - Implements the minimal GitHub REST subset (~12 endpoints: `pulls`, `reviews`, `issues/comments`, `check-runs`, `statuses`, `contents`) plus HMAC-signed `X-GitHub-Event` webhooks, normalizing incoming bot payloads (including Greptile confidence scores and `P0`–`P2` tags) into native `Finding` and `CheckRun` cards.
5. **Bidirectional Connectors (Microsoft Teams, Slack, Discord):**
   - Outbound Adaptive Cards / Block Kit / Discord Components routed by severity, lane, conflict, or mention.
   - Inbound actions (*Fix with Agent*, *Re-run Perf*, *Approve*) map the chat user ID to their linked OIDC/Docket identity and enforce real RBAC before dispatching audited triggers onto the `EventBus`.

---

## 7. Mirror Mode & CI Runner Integration

### 7.1 GitHub / Azure DevOps / GitLab Mirror Mode
- **Fast local PR cache (Day 1):** Backfills open PRs, descriptions, commits, Greptile/bot reviews (parsed into `Finding` cards), human comments, CI checks, and mergeability into PostgreSQL.
- **Sync modes:** Conditional polling (`ETag` / `If-None-Match`, avoiding rate-limit burn on `304`) for local self-hosting; real-time webhooks when hosted.
- **Configurable write-back:** `read_only`, `summary_check` (posts one clean rolling status + summary card back to GitHub), or `bidirectional`.
- Allows teams and outside OSS contributors to keep using GitHub (and free OSS Greptile) while your team enriches mirrored PRs privately with specialist agents and transcripts.

### 7.2 Self-Hosted CI & `.github/workflows/*.yml`
- **Do not reimplement the Actions runtime from scratch.** Reuse `forgejo-runner` / `act_runner` (`nektos/act`), which executes `.github/workflows/*.yml` in both Docker (Linux) and native `:host` mode (macOS/Ubuntu Tart VMs with Xcode/Rust).
- **Phase A (WebSocket Runner):** A thin `docket-runner` daemon on existing self-hosted Tart/Linux fleets connects outbound over the worker WebSocket, evaluates member-only trust policies (never executing untrusted fork code on self-hosted VMs without maintainer approval), executes matching workflow jobs, and streams logs live into `CheckRun` cards.
- **Phase B (Native Runner RPC):** Expose the `forgejo-runner` registration/polling RPC directly from `docketd` so standard `forgejo-runner` binaries register with zero wrapper.

---

## 8. Sheprd Day-1 Integration

Sheprd consumes `docket-protocol` directly to power a tight native **Branch Journal** and sidebar status without coupling to `docket-server`:
- **Sidebar / worktree badges:** Live `DocketSummary` over WebSocket (docket/PR number, mergeability/conflict state, CI aggregate status, open `P0`/`P1` finding count, active specialist lanes).
- **Unified Branch Journal view:** Combines `Docket` entries from `docketd` (or local GitHub/Git adapters) with local `sheprd-traces` sessions and one-click **"Dispatch agent to fix finding"**.

---

## 9. Real-Time Scaling Path

- Every docket event has a strictly increasing `seq` (`u64`). Clients send `resume_after: seq` on WebSocket reconnect for lossless catch-up.
- **Scale tiers (same binary):**
  - *Single node:* In-process `tokio::sync::broadcast` (`--bus=memory`).
  - *Multi-replica standard:* PostgreSQL `LISTEN/NOTIFY` (`--bus=postgres`).
  - *Massive / SaaS:* NATS JetStream, Azure Service Bus + Web PubSub, or GCP Pub/Sub (`--bus=nats|azure|gcp`), with monthly partitioned `docket_events` and infinite object storage.

---

## 10. Phased Delivery Plan

1. **Phase 0 (This Scaffold):** Repo, `ARCHITECTURE.md`, `AGENTS.md`, clean Cargo workspace (`docket-protocol`, `docket-server`, `docket-cli`), and default `skills/`.
2. **Phase 1 (Day-1 Self-Hosted MVP):**
   - Local/Docker `docketd` with embedded Postgres or SQLite dev store + local CAS blob store.
   - GitHub PR Replicator/Cache (`ETag` polling + Greptile review parser -> `Finding` cards + CI check runs + merge conflict status).
   - Real-time WebSocket stream (`WsFrame` with `seq` resume) + minimal embedded Web UI (Control Tower + Docket detail view).
   - `docket` CLI (`login`, `token mint`, `finding add`, `check set`, `status`) + working `skills/` so local agents can post findings onto mirrored PRs immediately.
   - First Sheprd client integration reading `DocketSummary` (PR number, status, findings, CI) from `docketd`.
3. **Phase 2 (Multi-Tenant & Cloud-Ready):** PostgreSQL RLS, OIDC (Entra ID / Google / GitHub), `object_store` (Azure Blob / GCS / S3), OTLP + OCSF audit logs, retention janitor, `/compat/github/*` shim, SARIF ingest, MCP server.
4. **Phase 3 (Runners & Chat Connectors):** `.github/workflows/*.yml` dispatch to self-hosted Tart/Linux runners + Microsoft Teams / Slack / Discord bidirectional connectors.
