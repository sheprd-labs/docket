---
name: docket-ci
description: Inspect failing CI check runs on Docket, reproduce failures locally, and publish structured check results.
---

# Docket CI Skill

Use this skill when diagnosing failing checks or publishing local/self-hosted verification runs back to **Docket**.

## Workflow

1. Inspect failing lanes and check runs via `docket status --json`.
2. Reproduce the failing check locally (preferring the exact command from `.github/workflows/*.yml` or `justfile`).
3. Report concise status updates (`queued`, `running`, `passed`, `failed`) with failing test names and tailed error snippets—never dump unbounded raw logs into summaries.
