# Desk: branches and releases

Date: 4 Dec 2026 · Branch: `feat/desk-releases` (from `main`)

## Intent

The team wants a branching strategy and a release process that live in desk, not on someone's laptop.

- `main` stays the golden default branch.
- Work for a release goes to `staging/<version>` and `release/<version>` branches, which receive PRs
  and run CI.
- Deploys stay exactly as they are today: a tag starts `staging.yml` or `release.yml`.

Desk adds two features on top:

- **Branches:** create a `staging/X.Y.Z` or `release/X.Y.Z` branch.
- **Releases:** tag a branch so its pipeline deploys staging or production, with reviewed notes,
  approvals for production, and live pipeline progress.

## Goals

- **CI:** every check that runs on PRs to `main` also runs on PRs to `staging/**` and `release/**`,
  and on pushes to those branches.
- **Branches page.** It creates a staging or release branch from a source branch, with suggested
  next versions, and lists the existing staging/release branches with their head commit and CI
  state.
- **Releases page.**
  - Pick an existing branch. Desk proposes the tag (`staging/*` → `vX.Y.Z-stagingN`,
    `release/*` → `vX.Y.Z`).
  - Review and edit the generated notes, then publish (tag + GitHub release).
- **Production approvals:** a production release needs 2 approvals from members other than its
  creator.
- **Pipeline:** each release shows the Actions run its tag started, job by job, refreshed every 10s
  while it runs and every 30s otherwise.

## Non-goals

- Changing what triggers a deploy or what `staging.yml` / `release.yml` do.
- Merging release-branch fixes back into `main` (done by PR, as today).
- Deleting branches or tags, rollbacks, re-running workflows (link to GitHub).

## Anti-goals

- A production tag published without 2 valid approvals.
- A staging tag on a `release/*` branch, or a production tag on a `staging/*` branch.

## Constraints and what exists

- Deploys are driven by tags. `vX.Y.Z-stagingN` starts `staging.yml`, every other `vX.Y.Z` starts
  `release.yml`, and existing tags go up to `v0.1.9` / `v0.1.9-staging1`.
- `.github/scripts/release-notes.sh` keeps a GitHub release's notes when they're already filled in.
  Otherwise it generates them against the previous tag of the same environment.
- Every workflow's `pull_request` trigger has no branch filter. PRs to any branch already run, so
  only the `push` triggers (`branches: [main]`) need `staging/**` and `release/**` added. This covers
  backend, desk, frontend, frontend-new, native, relay and relay-service.
- Desk has no GitHub connection today. Users are admin|member. Desk uses `frontend-new/src/lib/ds`,
  and the UX gate hook doesn't cover it.

## Approaches (decided)

- **Branching (your direction):** branch creation and tagging are separate features. Cutting a
  branch never deploys anything; only a release (a tag) does. Defaults:
  - a staging branch from `main`
  - a release branch from `staging/X.Y.Z` when it exists, else `main`
  - any other source branch can be picked
- *Rejected:* one flow that cuts the branch and tags together. It ties branching to deploying.
- **GitHub access:** a fine-grained personal token, `DESK_GITHUB_TOKEN`, with contents read/write
  and actions read. The repo is `DESK_GITHUB_REPO`, default `triandamai/nomi-v2`.
- **Approvals:** in desk's Postgres.
- **Pipeline:** polled from the Actions API: every 10s while running, every 30s otherwise.

## Design

### Data (`migrations/004_releases.sql`)

- **`branch_events`** (an audit of branches desk created): `id`, `branch`, `source`, `commit_sha`,
  `created_by`, `created_at`.
- **`releases`:**
  - `id`, `environment` (`staging` | `production`), `branch`, `version`
  - `tag` (UNIQUE), `commit_sha`, `previous_tag`, `notes`
  - `status`: `draft` | `published` | `failed`; `failure` holds the error text when it failed
  - `created_by`, `created_at`, `published_by`, `published_at`, `run_id`
- **`release_approvals`:** `(release_id, user_id)` PK, `commit_sha`, `created_at`.

### Versions (`src/lib/domain/semver.ts`, pure, unit tested)

- Parse, sort and compare `vX.Y.Z` and `vX.Y.Z-stagingN`, and parse `staging/X.Y.Z` and
  `release/X.Y.Z`.
- **Suggestions for a new staging branch:** the next patch, minor and major after the highest
  version among production tags and existing branches (`0.1.10`, `0.2.0`, `1.0.0`).
- **Suggestions for a new release branch:** versions that have a `staging/X.Y.Z` branch and no
  `release/X.Y.Z` yet.
- **Validation:** a version must be valid `X.Y.Z`, and the branch must not exist yet.
- **Tag for a branch:**
  - `staging/X.Y.Z` → `vX.Y.Z-staging(N+1)`, where N is the highest existing staging tag of X.Y.Z
  - `release/X.Y.Z` → `vX.Y.Z`, unavailable once that tag exists (shown as "Already released")

### GitHub client (`src/lib/server/github.ts`)

`fetch` against the REST API. The base URL and `fetch` are injectable for tests. Calls:

- List tags and matching branch refs.
- Get a branch head, and its combined check-runs state (for the Branches list).
- Create a ref (branch, or lightweight tag).
- `POST releases/generate-notes` against the previous tag of the same environment (the same rule as
  `release-notes.sh`).
- Create or update the GitHub release: `prerelease` and not latest for staging; latest for
  production.
- List the Actions runs for a sha, and that run's jobs.

Without a token, desk works, and both pages say "GitHub isn't connected" with the env var to set.

### Branches flow (`/branches`)

1. **New branch** opens a panel with:
   - a type toggle (Staging | Release)
   - a version field with suggestions
   - the source branch (defaulted as above), and the commit it will start from
2. **Create** makes the ref on GitHub, logs a `branch_events` row and an activity entry, and shows a
   link to open a PR into it.
3. **The list** shows every `staging/*` and `release/*` branch, newest version first, with:
   - the head commit and its message
   - CI state for the head commit
   - the latest tag on the branch
   - a "Release this branch" button

### Releases flow (`/releases`)

1. **New release:** pick a branch (or arrive from "Release this branch"). The panel shows the
   environment it implies, the tag, the head commit and the previous tag.
2. **Continue** generates the notes and saves a `draft`. Nothing is created on GitHub yet.
3. **The draft page** (`/releases/[id]`) shows:
   - the notes, editable and saved on blur
   - for production, the approvals
4. **Approvals:**
   - Any active user except the creator can approve. An approval records the commit sha.
   - If the branch head moves past the draft's sha, the page says so and offers "Use latest commit".
     That updates the sha, regenerates the notes and clears the approvals.
5. **Publish:**
   - The server rechecks everything in a transaction with a row lock: the tag is still free, the
     branch head is still the draft's sha, and production has 2 approvals on that sha.
   - It creates the tag, then the GitHub release with the reviewed notes. If the workflow made the
     release first, desk overwrites its body.
   - A failure saves `failed` with GitHub's message. Retrying skips a tag that already points at the
     sha.
6. **Pipeline:**
   - `GET /api/releases/[id]/pipeline` finds the Staging/Release run for the tag, and returns the run
     and its jobs (status, conclusion, duration, URL).
   - The client polls it every 10s while the run is queued or in progress, every 30s otherwise,
     paused while the tab is hidden.

### Navigation and states

Nav items **Branches** (GitBranch icon) and **Releases** (Rocket icon), after Plan. Each surface
ships five states:

- **Empty:**
  - Branches: "No release branches yet. Cut staging/0.1.10 from main."
  - Releases: "Nothing released from desk yet."
- **Loading:** skeleton rows. The pipeline says "Looking for the Staging run for v0.2.0-staging1…"
  until the run appears.
- **Error:**
  - GitHub's message verbatim, with Retry: "GitHub said: Reference already exists".
  - Not connected: "Set DESK_GITHUB_TOKEN".
- **Populated:** as described above. Example: "Trian cut staging/0.2.0 from main · 4 Des 2026
  14.05", "Approved by Brama, Herry".
- **Mobile:** single column, panels become full-screen sheets, job lists wrap.

### Testing

- Unit tests: semver suggestions, branch → tag mapping, approval rules.
- DB tests against a fake GitHub `fetch`:
  - create a branch
  - create a draft
  - approval rules: not the creator, a moved sha clears approvals, 2 needed
  - publish order and retry
- End to end against real GitHub: see open question.

## Calls the builder made (check these)

- **Branch names drop the `v`:** `staging/0.2.0`. Tags keep it.
- **Any signed-in member** can create branches and publish. The 2-approval rule on production tags is
  the only gate, and admins can delete a draft.
- **Publish order is tag, then GitHub release,** overwriting the body if `release-notes.sh` wins the
  race.
- **Branches and tags made outside desk** count for suggestions and appear in the Branches list.
  Only releases published through desk appear on Releases.
