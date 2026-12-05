# Nomi — agent rules

Rules for every coding agent working in this repo (Cursor, Codex, Claude Code
and others). `CLAUDE.md` holds the full project context, the UX-gated
pipeline and the working agreements; read it before starting work.

## Branching and releases

- `main` is the default and golden branch. It stays releasable at all times.
- Each release version has two branches, cut in desk (Branches):
  - `staging/<version>`, cut from `main` by default, e.g. `staging/1.4.0`.
  - `release/<version>`, cut from `staging/<version>` by default, e.g. `release/1.4.0`.
  - `<version>` is semver (`MAJOR.MINOR.PATCH`), no `v` prefix.
  - Cutting a branch deploys nothing.
- Work for a release goes through a PR into its `staging/<version>` or
  `release/<version>` branch. Never push to these branches directly.
- CI runs on PRs and pushes to `main`, `staging/**` and `release/**`, with the
  same jobs for each.
- Deploys come from tags created in desk (Releases), not by hand:
  - a `staging/*` branch gets `vX.Y.Z-stagingN` and deploys staging (`staging.yml`);
  - a `release/*` branch gets `vX.Y.Z` and deploys production (`release.yml`).
  - a native release (Platform | Native app toggle) tags `native-vX.Y.Z-stagingN`
    (staging) or `native-vX.Y.Z` (production) and runs `native-release.yml`.
  Pick the branch, review the generated release notes, then publish. Pipeline
  progress for every release is visible there.
- A production release needs at least 2 approvals from team members other
  than the person who created it, on the exact commit. Moving the release to a
  newer commit clears its approvals. Staging releases need none.

## Git — no AI attribution, ever

Never add `Co-Authored-By`, `Generated with`, `Assisted-by`, robot emoji,
session links, or any line that credits an AI tool or model to commits, PR
titles or bodies, comments, tags or release notes. Write Conventional Commits
as the human author would: `feat(chat): retry a failed attachment upload`.
