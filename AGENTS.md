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
- Every PR targets the newest `staging/<version>` branch, not `main` and **never another feature branch**. A new
  staging branch is cut for each release candidate, so look it up every time
  instead of reusing one you remember: `.github/scripts/pr-base.sh` prints it.
  - **Prefer a single PR:** Whenever possible, keep related work in **one single PR** directly into `staging/<version>` rather than splitting into stacked feature-branch PRs.
  - Start work from it: `git fetch origin` then
    `git switch -c <your-branch> "origin/$(.github/scripts/pr-base.sh)"`.
  - Open the PR into it: `gh pr create --base "$(.github/scripts/pr-base.sh)"`.
  - When asked to push, commit, push the branch, **and** immediately open (or update) the PR in one flow.
  - Target a `release/<version>` branch or `main` only when the user names it.
  - Never push to `staging/**` or `release/**` directly.
- CI runs on PRs and pushes to `main`, `staging/**` and `release/**`, with the
  same jobs for each. **Every failing/red CI check on a PR must be fixed:**
  inspect the failing logs, fix the root cause, push, and watch CI until all
  checks pass.
- Deploys come from tags created in desk (Releases), not by hand:
  - Nomi (backend, frontend, frontend-new): a `staging/*` branch gets
    `vX.Y.Z-stagingN` and deploys staging (`staging.yml`); a `release/*` branch
    gets `vX.Y.Z` (or `vX.Y.Z.patchN` / `vX.Y.Z.hotfixN` when choosing Patch or
    Hotfix after a production release already exists) and deploys production
    (`release.yml`). Initial production releases automatically cut the next
    `staging/X.Y.(Z+1)` release candidate branch from that commit (e.g. `0.1.37`
    creates `staging/0.1.38`).
  - Desk: tags `desk-vX.Y.Z-stagingN` (staging) or `desk-vX.Y.Z` /
    `desk-vX.Y.Z.patchN` / `desk-vX.Y.Z.hotfixN` (production, choosing Patch or
    Hotfix when that version already has a production release) and deploys
    independently via `desk-release.yml`.
  - Native app: tags `native-vX.Y.Z-stagingN[-debug]` (staging) or
    `native-vX.Y.Z[-debug]` (production) and runs `native-release.yml`.
  Pick the app, branch type and branch, review the generated release notes, then
  publish. Pipeline progress for every release is visible there.
- A production release needs at least 2 approvals from team members other
  than the person who created it, on the exact commit. Moving the release to a
  newer commit clears its approvals. Staging releases need none.
- When anyone but the founder created a production release, one of the two
  approvals comes from the founder or the CTO and the other from a co-founder
  (desk reads them from `DESK_FOUNDER_EMAIL` and `DESK_CTO_EMAIL`).
- The founder or the CTO can publish any production release without
  approvals.

## Git — no AI attribution, ever

Never add `Co-Authored-By`, `Generated with`, `Assisted-by`, robot emoji,
session links, or any line that credits an AI tool or model to commits, PR
titles or bodies, comments, tags or release notes. Write Conventional Commits
as the human author would: `feat(chat): retry a failed attachment upload`.
