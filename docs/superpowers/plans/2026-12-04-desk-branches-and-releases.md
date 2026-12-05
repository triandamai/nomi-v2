# Desk Branches and Releases Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Desk can cut `staging/X.Y.Z` and `release/X.Y.Z` branches, and tag them as releases
(drafted notes, 2 approvals for production, live pipeline). CI also runs on pushes to those branches.

**Architecture:**
- Pure domain: `semver.ts` and `release-rules.ts`.
- A thin GitHub REST client with an injectable `fetch`.
- A server service (`releases.ts`) that combines Postgres rows with GitHub calls.
- JSON API routes, two SvelteKit pages, and a detail page that polls the pipeline.

**Tech Stack:** SvelteKit 2 / Svelte 5 runes, `postgres` 3.4, zod 4, vitest 4, desk's design
system `$ds` (from `frontend-new/src/lib/ds`), GitHub REST API 2022-11-28.

**Spec:** `docs/superpowers/specs/2026-12-04-desk-release-management-design.md`

## Global Constraints

- **Deploy triggers unchanged.** `staging.yml` / `release.yml` and their `on:` blocks are not
  edited.
- **Branch and tag names:**
  - branches: `staging/X.Y.Z`, `release/X.Y.Z` (no `v`)
  - staging tags: `vX.Y.Z-stagingN`, N starting at 1
  - production tags: `vX.Y.Z`
- **Tags must match their branch:** a staging tag only on `staging/*`, a production tag only on
  `release/*`.
- **Production approvals:** 2 approvals by active users other than the creator, on the draft's
  current `commit_sha`.
- **Pipeline polling:** every 10s while the run is `queued` / `in_progress` / `waiting`, every 30s
  otherwise, never while `document.hidden`.
- **Env:**
  - `DESK_GITHUB_TOKEN` (fine-grained: contents read/write, actions read, metadata read)
  - `DESK_GITHUB_REPO` (default `triandamai/nomi-v2`)
  - Without the token: "GitHub isn't connected. Set DESK_GITHUB_TOKEN."
- **Code and copy rules:**
  - No code comments (the `no-comments` skill runs before commit).
  - Desk copy style: plain, sentence case, curly quotes.
  - Dates in `id-ID` style, e.g. "4 Des 2026 14.05".
  - No AI attribution anywhere.
- **Activity log:** branch creation and publishing go to the activity log through
  `log(memberId, summary, href)`.

## Review Focus

1. **Two people publish the same tag at once:** exactly one wins. The other sees "v0.2.0-staging2
   was just released by Brama", and no duplicate GitHub release is made. → Task 4 test
   `publish twice concurrently`.
2. **The branch head moves between drafting and publishing:** publish is refused with "staging/0.2.0
   moved to abc1234. Use latest commit first." → Task 4 test `refuses a moved head`.
3. **GitHub errors (422 "Reference already exists", 401 bad token, network):** shown verbatim. A
   retry after a partial publish (tag made, release not) finishes without a second tag. → Task 3
   test `surfaces GitHub message`, Task 4 test `retry after tag created`.
4. **Hand-pushed tags like `v0.1.7-staging6`, or odd ones (`v1.0`, `nightly`):** these are ignored
   by parsing, never crash suggestions, and still count for "next N". → Task 1 test
   `ignores non-semver refs`.
5. **The creator tries to approve their own production draft, or someone approves twice:** refused,
   and the count stays correct. → Task 2 test `creator cannot approve`.

---

### Task 1: Version domain

**Files:**
- Create: `desk/src/lib/domain/semver.ts`
- Test: `desk/src/lib/domain/semver.test.ts`

**Interfaces:**
- **Produces:**
  - `type Version = { major: number; minor: number; patch: number }`
  - `parseVersion(s: string): Version | null`: accepts `X.Y.Z` only
  - `formatVersion(v: Version): string`
  - `compareVersions(a: Version, b: Version): number`
  - `type ParsedTag = { version: Version; staging: number | null }`
  - `parseTag(name: string): ParsedTag | null`: `v0.1.7-staging6` → `{0.1.7, staging: 6}`;
    `v0.1.7` → `{0.1.7, staging: null}`; a bare `v0.1.7-staging` → `staging: 0`
  - `type BranchKind = 'staging' | 'release'`
  - `parseBranch(name: string): { kind: BranchKind; version: Version } | null`
  - `branchName(kind: BranchKind, v: Version): string`
  - `tagFor(kind: BranchKind, v: Version, tags: string[]): { tag: string; available: boolean }`
  - `previousTag(tag: string, tags: string[]): string | null`: the highest tag of the same
    environment below `tag`
  - `branchSuggestions(kind: BranchKind, tags: string[], branches: string[]): string[]`

- [ ] **Step 1: Write failing tests**

```ts
const tags = ['v0.1.9', 'v0.1.9-staging1', 'v0.1.7-staging6', 'v0.1.10-staging1', 'nightly', 'v1.0'];
const branches = ['staging/0.1.10', 'main', 'release/0.1.9'];
it('parses tags', () => expect(parseTag('v0.1.7-staging6')).toEqual({ version: { major: 0, minor: 1, patch: 7 }, staging: 6 }));
it('ignores non-semver refs', () => { expect(parseTag('nightly')).toBeNull(); expect(parseTag('v1.0')).toBeNull(); });
it('next staging tag', () => expect(tagFor('staging', parseVersion('0.1.10')!, tags)).toEqual({ tag: 'v0.1.10-staging2', available: true }));
it('first staging tag', () => expect(tagFor('staging', parseVersion('0.2.0')!, tags).tag).toBe('v0.2.0-staging1'));
it('released version unavailable', () => expect(tagFor('release', parseVersion('0.1.9')!, tags)).toEqual({ tag: 'v0.1.9', available: false }));
it('staging suggestions start after highest known version', () => expect(branchSuggestions('staging', tags, branches)).toEqual(['0.1.11', '0.2.0', '1.0.0']));
it('release suggestions are staged versions without a release branch', () => expect(branchSuggestions('release', tags, branches)).toEqual(['0.1.10']));
it('previous tag stays in its environment', () => { expect(previousTag('v0.1.10-staging2', tags)).toBe('v0.1.10-staging1'); expect(previousTag('v0.1.10', tags)).toBe('v0.1.9'); });
it('branch names', () => { expect(parseBranch('staging/0.2.0')).toEqual({ kind: 'staging', version: { major: 0, minor: 2, patch: 0 } }); expect(parseBranch('staging/v0.2.0')).toBeNull(); });
```

- [ ] **Step 2: Run, expect FAIL:** `cd desk && npx vitest run src/lib/domain/semver.test.ts`
- [ ] **Step 3: Implement** with the highest version taken over parsed tags and branches.
  `previousTag` sorts by (version, staging N).
- [ ] **Step 4: Run, expect PASS**
- [ ] **Step 5: Commit** `feat(desk): add release version rules`

### Task 2: Schema, types and approval rules

**Files:**
- Create: `desk/migrations/004_releases.sql`, `desk/src/lib/domain/release-rules.ts`,
  `desk/src/lib/domain/release-rules.test.ts`
- Modify: `desk/src/lib/domain/types.ts` (append types)

**Interfaces:**
- **Produces** (types.ts):
  - `type ReleaseStatus = 'draft' | 'published' | 'failed'`
  - `type Approval = { userId: number; name: string; commitSha: string; at: string }`
  - `type Release`, with fields:
    - `id: number; environment: 'staging' | 'production'; branch: string; version: string`
    - `tag: string; commitSha: string; previousTag: string | null; notes: string`
    - `status: ReleaseStatus; failure: string | null`
    - `createdBy: number; createdByName: string; createdAt: string`
    - `publishedBy: number | null; publishedByName: string | null; publishedAt: string | null`
    - `runId: number | null; approvals: Approval[]`
  - `type PipelineJob = { name: string; status: string; conclusion: string | null; startedAt: string | null; completedAt: string | null; url: string }`
  - `type Pipeline = { found: false } | { found: true; runId: number; status: string; conclusion: string | null; url: string; jobs: PipelineJob[] }`
  - `type BranchInfo = { name: string; kind: 'staging' | 'release'; version: string; sha: string; message: string; ci: 'success' | 'failure' | 'pending' | 'none'; latestTag: string | null; nextTag: { tag: string; available: boolean } }`
- **Produces** (release-rules.ts):
  - `REQUIRED_APPROVALS = 2`
  - `validApprovals(r: Pick<Release, 'createdBy' | 'commitSha' | 'approvals'>): Approval[]`
  - `canApprove(r, userId: number): string | null`: returns the refusal copy, or null
  - `canPublish(r: Pick<Release, 'environment' | 'branch' | 'createdBy' | 'commitSha' | 'approvals'>, headSha: string): string | null`

- **Migration:**
  - `branch_events`: `id SERIAL`, `branch TEXT`, `source TEXT`, `commit_sha TEXT`,
    `created_by INT REFERENCES users`, `created_at`.
  - `releases`: columns as in the spec. `tag UNIQUE`. CHECKs on `environment` and `status`.
    `notes TEXT NOT NULL DEFAULT ''`.
  - `release_approvals`: `(release_id REFERENCES releases ON DELETE CASCADE, user_id REFERENCES users)`
    PK, `commit_sha`, `created_at`.

- [ ] **Step 1: Failing tests**

```ts
const base = { environment: 'production' as const, branch: 'release/0.2.0', createdBy: 1, commitSha: 'abc', approvals: [] as Approval[] };
const a = (userId: number, commitSha = 'abc') => ({ userId, name: 'Brama', commitSha, at: '2026-12-04T07:05:00Z' });
it('creator cannot approve', () => expect(canApprove(base, 1)).toBe('You created this release, so two other people approve it.'));
it('no double approval', () => expect(canApprove({ ...base, approvals: [a(2)] }, 2)).toBe('You already approved this commit.'));
it('stale approvals do not count', () => expect(validApprovals({ ...base, approvals: [a(2, 'old'), a(3)] })).toHaveLength(1));
it('needs two', () => expect(canPublish({ ...base, approvals: [a(2)] }, 'abc')).toBe('Needs 2 approvals from other people. 1 so far.'));
it('refuses a moved head', () => expect(canPublish({ ...base, approvals: [a(2), a(3)] }, 'def1234ff')).toBe('release/0.2.0 moved to def1234. Use latest commit first.'));
it('publishable', () => expect(canPublish({ ...base, approvals: [a(2), a(3)] }, 'abc')).toBeNull());
```

  Staging drafts skip approval checks: `canPublish` takes `environment` too, and staging only checks
  the head.
- [ ] **Step 2–4:** run, implement, pass.
  `npx vitest run src/lib/domain/release-rules.test.ts`
- [ ] **Step 5: Commit** `feat(desk): add release schema and approval rules`

### Task 3: GitHub client

**Files:**
- Create: `desk/src/lib/server/github.ts`, `desk/src/lib/server/github.test.ts`

**Interfaces:**
- **Produces:**
  - `class GitHubError extends Error { status: number }`: the message is GitHub's `message` plus the
    first `errors[].message`
  - `type GitHub = ReturnType<typeof createGitHub>`
  - `createGitHub(opts: { token: string; repo: string; fetch?: typeof fetch; api?: string })`,
    with methods:
    - `listTags(): Promise<string[]>`: paginated `git/matching-refs/tags/v`
    - `listBranches(): Promise<{ name: string; sha: string }[]>`: `git/matching-refs/heads/staging/`
      plus `heads/release/`
    - `branchHead(name): Promise<{ sha: string; message: string } | null>`
    - `ciState(sha): Promise<BranchInfo['ci']>`: `commits/{sha}/check-runs`
    - `createRef(ref: string, sha: string): Promise<void>`: `ref` is fully qualified
    - `refSha(ref: string): Promise<string | null>`
    - `generateNotes(tag, sha, previous: string | null): Promise<string>`
    - `upsertRelease(tag, notes, environment): Promise<{ url: string }>`: create; on 422
      already_exists, get by tag and PATCH the body. Staging: `prerelease: true`,
      `make_latest: 'false'`.
    - `findRun(tag, sha): Promise<Pipeline>`: `actions/runs?head_sha=sha&event=push`, filter
      `head_branch === tag`, then `runs/{id}/jobs`
  - `github(): GitHub | null`: reads env, null without a token
  - `repoUrl(path?: string): string`

- [ ] **Step 1: Failing tests** with a fake `fetch` recording requests:
  - `createRef` sends `POST /repos/o/r/git/refs` `{ ref: 'refs/tags/v0.2.0-staging1', sha }` with
    `Authorization: Bearer t`
  - `surfaces GitHub message`: a 422 `{ message: 'Reference already exists' }` → `GitHubError` with
    that message and `status 422`
  - `upsertRelease` falls back to PATCH on 422 `already_exists`
  - `findRun` returns `{ found: false }` when no run's `head_branch` matches
- [ ] **Step 2–4:** run, implement, pass.
- [ ] **Step 5: Commit** `feat(desk): add GitHub client for refs, notes and runs`

### Task 4: Branch and release service

**Files:**
- Create: `desk/src/lib/server/releases.ts`, `desk/src/lib/server/releases.db.test.ts` (uses
  `DESK_TEST_DATABASE_URL`, like `repo.db.test.ts`)

**Interfaces:**
- **Consumes:** Tasks 1–3, plus `sql()` and `log()`.
- **Produces** (every function takes `gh: GitHub` first):
  - `listBranchInfo(gh): Promise<BranchInfo[]>`
  - `branchOptions(gh, kind): Promise<{ suggestions: string[]; sources: string[]; defaultSource: string }>`
  - `createBranch(gh, kind, version: string, source: string, user: User): Promise<BranchInfo>`
  - `createDraft(gh, branch: string, user: User): Promise<Release>`
  - `listReleases(): Promise<Release[]>`, `getRelease(id): Promise<Release | null>`
  - `updateNotes(id, notes: string): Promise<Release>`: drafts only
  - `approve(id, user: User): Promise<Release>`
  - `useLatest(gh, id): Promise<Release>`
  - `publish(gh, id, user: User): Promise<Release>`
  - `pipeline(gh, id): Promise<Pipeline>`
  - `deleteDraft(id, user: User): Promise<void>`: admin or creator
  - `class ReleaseRefused extends Error {}`: the copy is shown to the user, and maps to 409

- **Behaviour the spec pins:**
  - Defaults: a staging branch comes from `main`; a release branch from `staging/X.Y.Z` when it
    exists, else `main`.
  - `createDraft` refuses a branch that isn't staging/release, and an unavailable tag. It sets
    `previousTag` via `previousTag()` and the notes via `generateNotes`.
  - `publish` runs in `sql().begin` with `SELECT … FOR UPDATE`, then:
    - Re-read the head, then run `canPublish`.
    - If the tag ref exists at the same sha, skip it. At another sha, refuse.
    - Otherwise `createRef`, then `upsertRelease`, then `status='published'`, then `log`.
    - On GitHubError, set `status='failed'` and `failure=message`, then rethrow.
    - A retry is allowed from `failed`.
  - `pipeline` stores `run_id` once found.

- [ ] **Step 1: Failing db tests** with an in-memory fake `GitHub` object:
  - creates a staging branch and logs "Trian cut staging/0.2.0 from main"
  - draft tag is `v0.2.0-staging1`, previous tag `v0.1.9-staging1`
  - `refuses a moved head`
  - `retry after tag created`: the fake already has the tag at the sha → publish only calls
    `upsertRelease`
  - `publish twice concurrently`: `Promise.allSettled` of two publishes → one fulfilled, one
    `ReleaseRefused` "v0.2.0-staging1 was just released by Trian.", and `createRef` was called once
  - production needs 2 approvals from others, and `useLatest` clears approvals
- [ ] **Step 2–4:** run, implement, pass.
  `DESK_TEST_DATABASE_URL=postgres://desk:desk@localhost:5433/desk_test npx vitest run src/lib/server/releases.db.test.ts`
- [ ] **Step 5: Commit** `feat(desk): add branch and release service`

### Task 5: API routes

**Files** (each `+server.ts`; all return 503 "GitHub isn't connected. Set DESK_GITHUB_TOKEN." when
`github()` is null):
- `desk/src/routes/api/branches/+server.ts`: GET list, POST `{ kind, version, source }`
- `desk/src/routes/api/branches/options/+server.ts`: GET `?kind=`
- `desk/src/routes/api/releases/+server.ts`: POST `{ branch }`
- `desk/src/routes/api/releases/[id]/+server.ts`: PATCH `{ notes }`, DELETE
- `desk/src/routes/api/releases/[id]/approve/+server.ts`: POST
- `desk/src/routes/api/releases/[id]/latest/+server.ts`: POST
- `desk/src/routes/api/releases/[id]/publish/+server.ts`: POST
- `desk/src/routes/api/releases/[id]/pipeline/+server.ts`: GET

**Interfaces:**
- **Consumes:** Task 4.
- Error mapping: `ReleaseRefused` → 409, `GitHubError` → 502, both `{ message }`. Validation via zod
  → `invalid(errors)` 422.

- [ ] Implement, then `npm run check` passes. Commit `feat(desk): add branch and release API`

### Task 6: Branches page

**Files:**
- Create: `desk/src/routes/(app)/branches/+page.server.ts`, `+page.svelte`,
  `desk/src/lib/ui/BranchPanel.svelte`
- Modify: `desk/src/routes/(app)/+layout.svelte` (NavItems Branches `GitBranch` and Releases
  `Rocket` after Plan)

- **Load:** `{ connected: boolean, branches: BranchInfo[] | null, error: string | null, repo: string }`.
  The GitHub fetch is streamed (return a promise) so the page shows skeletons.
- **States:**
  - Empty: "No release branches yet. Cut staging/0.1.10 from main.", with the first suggestion
    filled in.
  - Loading: skeletons.
  - Error: the message, plus Retry (`invalidate`).
  - Not connected: the copy above.
  - Populated: rows with branch, short sha + message, CI pill, latest tag, "Release this branch"
    (→ `/releases?branch=…`), and "Open a PR into it" (→ `{repoUrl}/compare/{branch}...main`).
  - Mobile: stacked rows.
- **Panel:**
  - Staging | Release toggle.
  - Version input with suggestions from `/api/branches/options` (shown as chips under the field;
    the first one is preselected).
  - Source select, and "Create staging/0.2.0".

- [ ] Implement, verify in the browser preview (all five states; mobile at 375px). Commit
  `feat(desk): add branches page`

### Task 7: Releases pages

**Files:**
- Create: `desk/src/routes/(app)/releases/+page.server.ts`, `+page.svelte`,
  `desk/src/routes/(app)/releases/[id]/+page.server.ts`, `+page.svelte`,
  `desk/src/lib/ui/Pipeline.svelte`, `desk/src/lib/ui/pipeline.svelte.ts`

**Interfaces:**
- **`pollPipeline(id: number): { readonly value: Pipeline | null; readonly error: string | null; stop(): void }`**
  - Timing: 10s while the run status is in `['queued','in_progress','waiting','requested','pending']`
    or the run isn't found yet; 30s otherwise.
  - Paused when `document.hidden`, resumed on `visibilitychange`.

- **List page:**
  - The New release panel picks a branch (prefilled from `?branch=`). It shows the environment, tag,
    head and previous tag, then a "Draft notes" button → POST → go to `/releases/{id}`.
  - Releases are grouped by version, newest first, with status and pipeline pills.
- **Detail page:**
  - Header: tag, branch, environment, a sha link, and "Trian · 4 Des 2026 14.05".
  - Notes textarea, saved on blur (drafts only).
  - The approvals card (production): approvers' names, "Approve" for others, the count "1 of 2".
  - The moved-head banner with "Use latest commit".
  - The Publish button, disabled with the `canPublish` reason.
  - Failed: the failure text, and "Try again".
  - After publishing: the Pipeline component, with jobs, status, duration and a link to the run.
- **Five states** apply to both pages, as in Task 6. Pipeline loading copy: "Looking for the Staging
  run for v0.2.0-staging1…".

- [ ] Implement, verify in the preview with the sandbox repo. Commit `feat(desk): add releases pages`

### Task 8: CI triggers, docs and end to end

**Files:**
- Modify the `push.branches` in `.github/workflows/{backend,desk,frontend,frontend-new,native,relay,relay-service}.yml`
  from `[main]` to `[main, 'staging/**', 'release/**']`. `pull_request` stays as it is (already
  unfiltered).
- Modify: `desk/.env.example` (two vars), `desk/README.md` (a Branches and releases section:
  branching strategy, token scopes)

- [ ] Run `npm test && npm run check` in `desk`. Expect them to pass.
- [ ] End to end against the sandbox repo:
  - cut `staging/0.1.0`
  - release `v0.1.0-staging1` and watch the run
  - cut `release/0.1.0`
  - draft `v0.1.0`; approve as 2 other seeded users; publish; watch the run
- [ ] Run the `no-comments` skill on the branch diff, and fix the findings.
- [ ] Commit `ci: run checks on pushes to staging and release branches` and
  `docs(desk): document branches and releases`, push, and open one PR to `main`. No AI attribution.
