---
name: docket-author
description: Report coding-agent intent, checkpoints, and finding fixes back to Docket while working on a branch or pull request.
---

# Docket Author Skill

Use this skill when implementing changes on a branch tracked by **Docket** so humans and specialist review agents can follow your progress without reading raw scrollback.

## Identity & Auth

- Always attribute entries with `--as <your-agent-name>` (or `DOCKET_AGENT`) and `--json` when reading structured responses.
- Never embed raw credentials, `.env` contents, or private tokens in summaries or checkpoints.

## Core Workflow

1. **Check current Docket state:** Run `docket status --json` to inspect the active docket/PR number, open findings (`P0`/`P1`), CI status, and merge conflicts.
2. **Post intent early:** Record what the change accomplishes and any linked issue/bead before large edits.
3. **Address open findings:** Read unresolved findings (Greptile, Security, Performance, Human), fix them in code, and mark each finding fixed with the resolving commit SHA.
4. **Emit clean checkpoints:** After meaningful milestones, log a concise checkpoint summarizing files touched and verification checks run.
