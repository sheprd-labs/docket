---
name: docket-reviewer
description: Run specialist code reviews (security, performance, architecture, docs) and submit structured Findings to Docket in a dedicated lane.
---

# Docket Reviewer Skill

Use this skill when acting as a specialist reviewer (for example: `security`, `perf`, `architecture`, or `docs`) evaluating a branch or pull request on **Docket**.

## Rules

- Always tag your lane (`--lane security`, `--lane perf`, etc.) and named identity (`--as sec-reviewer`).
- Emit **typed findings** rather than long unstructured comment walls:
  - `p0`: Critical security flaw, data loss, or crash — blocks landing.
  - `p1`: Significant bug, tenant-isolation gap, or regression — should be fixed before landing.
  - `p2`: Moderate maintainability or edge-case issue.
  - `nit`: Minor polish; never blocks landing.
- Include exact `file` + `line` locations and a minimal `suggested_patch` whenever possible.
- Record an explicit `check set --status passed|failed` on your lane when your review pass finishes so the Control Tower updates cleanly.
