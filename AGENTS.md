# Nomi — agent rules

Rules for every coding agent working in this repo (Cursor, Codex, Claude Code
and others). `CLAUDE.md` holds the full project context, the UX-gated
pipeline and the working agreements; read it before starting work.

## Branching and releases

- `main` is the default and golden branch. It stays releasable at all times.
- Releases ship from two kinds of branch, one per version:
  - `staging/<version>` deploys to staging, e.g. `staging/1.4.0`.
  - `release/<version>` deploys to production, e.g. `release/1.4.0`.
  - `<version>` is semver (`MAJOR.MINOR.PATCH`), no `v` prefix.
- Work for a release goes through a PR into its `staging/<version>` or
  `release/<version>` branch. Never push to these branches directly.
- CI runs on every PR into `main`, `staging/**` and `release/**`, with the
  same jobs for each.
- Releases are created in the desk app (Release management), not by hand:
  pick the environment, accept or edit the suggested next version, review the
  generated release notes, then publish. Pipeline progress for every release
  is visible there.
- A production release needs at least 2 approvals from team members other
  than the person who created it. Staging releases need none.

## Git — no AI attribution, ever

Never add `Co-Authored-By`, `Generated with`, `Assisted-by`, robot emoji,
session links, or any line that credits an AI tool or model to commits, PR
titles or bodies, comments, tags or release notes. Write Conventional Commits
as the human author would: `feat(chat): retry a failed attachment upload`.
