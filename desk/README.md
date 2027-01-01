# Nomi Desk

The team's internal workspace for content and go-to-market: a posting calendar for @nomibuild and
the founders' own accounts, each person's weekly schedule, a log of every post with its Google Drive
file and live link, post stats, an ideas board, and the launch plan and budget from the
1 Dec 2026 GTM meeting.

Built with SvelteKit and Postgres, using Nomi's own design system straight from
`../frontend-new/src/lib/ds`, so it looks and behaves like the product.

## What it does

- **Home**: what needs attention (missed posts, slots without a topic, posts waiting for stats,
  founders behind on their schedule, blocked or overdue plan items), the next 7 days, the founders
  board, performance and the team's activity feed.
- **Calendar**: every account in one month view; click a day to schedule. Posts open in a side peek.
- **My week**: your own posts and slots, your weekly targets (3 reels + 3 X posts), and your DM
  count for the day (target 10).
- **@nomibuild rotation**: Tue and Thu 17–20, Sat 09–12, Sun 11–14. Each slot goes to the next person
  (Mario → Trian → Brama → Herry → Alfi → Azdi), filled five weeks ahead on its own. A deleted slot
  stays deleted. Admins change the order on Channels, and future slots still without a topic follow it.
- **Posts, Stats, Ideas, Plan, Channels, Budget, Team, Wiki, Source brain.**
- **Team Wiki (`/wiki`)**: GitBook-style handbook for both non-technical and technical teammates, pre-seeded with 11 verified chapters across 4 spaces (*Company & Product*, *GTM & Operations*, *Design & UX*, *Engineering & Architecture*). All `@nomi.build` teammates can read; founders and admins start with edit access and can grant or revoke editing per member. Includes browser Markdown editing with live preview, revision history + restore, and `/api/wiki/export.md`.
- **Learn (`/learn`)**: Notion-style pages for lessons, prompts, playbooks and guides. Pages nest, edit in place block by block, and save on their own. Everyone on the team can read; the people who can edit the Wiki can edit Learn. Agents open pages with `nomi_read_context` and source `learn`. Page content lives only in the database, never in this repo.
- **Source brain (`/brain`)**: Nomi's internal quick-reference knowledge base and AI-agent fast-boot hub — synced with live Team, Launch Plan, and Team Wiki chapters via `/api/brain/llms.txt`, `/api/brain/llms-full.txt`, and `/api/brain/context.json` (optionally accessible via `Authorization: Bearer <DESK_BRAIN_TOKEN>`).

Everyone sees each other's changes: pages refresh every 30 seconds and when you come back to the tab.

## Nomi, the agent

Press **⌘K** (or **Ask Nomi** in the sidebar, or the bar on Home) and ask in plain words: "plan next
week and give every @nomibuild slot a topic", "write a Reel script for my next slot", "draft my 3
reels and 3 X posts". Nomi does the work in the desk and shows each step as it goes, with a link to
everything it changed. The team sees every request and its token use under the history button,
and Nomi's changes appear in the activity feed as "Nomi (for <name>)".

- **Runs on the model configured in Nomi Admin.** The desk holds no provider key: it calls the
  backend's LLM gateway (`POST /api/support/v1/llm/turn`) with a support key from Nomi Admin →
  Support. The backend resolves the key owner's chat model (else the admin default), runs one turn
  with Nomi's tools and meters it in `llm_usage` like any other call. The desk runs the agent loop
  itself (`src/lib/server/agent/loop.ts`).
- Its tools are the desk's own actions, validated like the UI: read the desk, list and read posts,
  create and update posts (never posted ones), add ideas and plan items, move plan items, read stats.
- Nomi can't delete anything, mark a post as posted, change stats, or touch accounts or the budget.
  Nothing it does posts to Instagram.
- Uses the [instagram-agent-skill](https://github.com/Jakeschincariol/instagram-agent-skill) pack
  (MIT, vendored in `src/lib/server/agent/skill/`). Skills are loaded on demand, like Claude
  skills. `humanize.py` and `caption.py` are ported to TypeScript (`text.ts`); the hook scorer is
  not, and Nomi says when a hook score is its own judgement.
- Writes in the **team voice**, which admins edit on Channels.
- Configure with `NOMI_API_URL` (the backend) and `NOMI_SUPPORT_KEY` (`nsk_…`). To change the model,
  change it in Nomi Admin. 20 requests per person per hour.

## Branches and releases

**Branches** cuts `staging/X.Y.Z` (from `main` by default) or `release/X.Y.Z` (from `staging/X.Y.Z` by
default), and suggests the next version. Cutting a branch deploys nothing. Work reaches these
branches by pull request, and CI runs on them.

**Releases** lets you choose the app (`Nomi`, `Desk`, `Native app`, `Refs`, or `Gallery`), pick `Staging` or `Release`,
then pick the branch. Desk drafts the notes since the previous tag of the same app and environment,
you edit them, then publish creates the tag and the GitHub release:

- **Nomi:** a `staging/*` branch gets the next `vX.Y.Z-stagingN` and deploys staging (`staging.yml`).
  A `release/*` branch gets `vX.Y.Z` (or `vX.Y.Z.patchN` / `vX.Y.Z.hotfixN` when choosing Patch or
  Hotfix after a production release already exists) and deploys production (`release.yml`). Initial
  production releases automatically cut the next `staging/X.Y.(Z+1)` release candidate branch (for
  example `0.1.37` creates `staging/0.1.38`).
- **Desk:** production only. A `release/*` branch gets
  `desk-vX.Y.Z` (or `desk-vX.Y.Z.patchN` / `desk-vX.Y.Z.hotfixN` when choosing Patch or Hotfix after
  a production Desk release already exists). Those tags trigger `desk-release.yml`, deploying Desk
  on its own without rebuilding the rest of the stack.
- **Refs:** the Sora references library (`refs/`). A `release/*` branch gets `refs-vX.Y.Z` (or
  `.patchN` / `.hotfixN`), which runs `refs-release.yml`. It has no staging site, so staging branches
  can't be picked. A Nomi production release deploys it too.
- **Gallery:** the design-system gallery. Tags follow Desk's with a `gallery-v` prefix and run
  `gallery-release.yml`. Production only; a Nomi production release deploys it too.
- **Native app:** picks a `staging/*` or `release/*` branch, a build type (`Release` or `Debug`), and
  a version (`X.Y.Z`, minor and patch up to 99). Publishing tags `native-vX.Y.Z-stagingN[-debug]`
  (staging) or `native-vX.Y.Z[-debug]` (production) and runs `native-release.yml`, which builds
  every native app; the finished builds are attached to the GitHub release and listed under Files on
  the release page. Each environment has its own native secrets in the repo's GitHub environments.
  Builds on your machine read the backend from `nomi.apiUrl=https://…` in `~/.gradle/gradle.properties`.

Production needs 2 approvals from people other than its creator, on the exact commit. When anyone but
the founder created the release, one approval must come from the founder or a CTO and the other from
a co-founder (anyone marked Founder on the Team page; the founder and the CTOs count). The founder's own
releases take any 2 other people. The founder or any CTO can also publish any production release
without approvals. Set `DESK_FOUNDER_EMAIL` and `DESK_CTO_EMAIL` to their desk account emails, with
commas between several CTOs; until both are set, nothing can be published to production. If the branch moves, publishing is blocked until
someone uses "Use latest commit" to point the release at the new head; that clears the approvals, so
the new commit needs 2 approvals again. Each release shows its pipeline job by job, refreshed every
10 s while it runs and every 30 s otherwise.

Configure with `DESK_GITHUB_TOKEN` and `DESK_GITHUB_REPO`. The token is a fine-grained token for the
repo with Contents read and write, Actions read, and Checks read (Metadata read is added
automatically). The repo-wide rules are in `CLAUDE.md` and `AGENTS.md` under "Branching and releases".

## Accounts

Only `@nomi.build` addresses (`DESK_EMAIL_DOMAIN`) can have an account.

**With a default password** (`DESK_DEFAULT_PASSWORD`, 8+ characters, shared with the team privately):
anyone with an `@nomi.build` address signs in with it once, is linked to their name on the roster,
and must choose their own password before they can use the desk. The first account is the admin.
Admins can reset anyone back to the default password on **Team**. Once the whole team has signed
in, you can remove the variable: new accounts then need an invite.

**Without one:**

1. The first person opens `/setup` with `DESK_SETUP_TOKEN` and becomes the admin.
2. The admin invites teammates on **Team**. Each gets a one-time link, valid 7 days, to set a
   password. Admins can turn accounts off.

Passwords are hashed with scrypt; sessions and invite tokens are stored only as SHA-256 hashes.
Sign-in is limited to 5 tries per address and per network address in 15 minutes.

**Signing in to the Sora references site** (`refs/`): with `DESK_SIGN_IN_KEY` set, that site asks
`POST /api/sign-in/check` whether an email and password are right. The answer holds the person's email,
name and role, and nothing that opens Portal. An account that is turned off or still on the default
password is refused. Five wrong tries lock that email for 15 minutes, here and there.

## Run it locally

```bash
docker run -d --name desk-pg -p 5433:5432 -e POSTGRES_USER=desk -e POSTGRES_PASSWORD=desk -e POSTGRES_DB=desk postgres:16-alpine
cp .env.example .env   # set DESK_SETUP_TOKEN to 12+ characters
npm ci
npm run dev            # http://localhost:5180
```

Migrations (`migrations/*.sql`) run on the first request, and an empty database is seeded with the
meeting's plan.

## Checks

```bash
npm run check
npm test                                   # unit tests
DESK_TEST_DATABASE_URL=postgres://desk:desk@localhost:5433/desk_test npm test   # plus the database tests
```

## Deploy (Shipyard)

`.github/workflows/desk.yml` runs `npm run check`, unit + Postgres database tests, `npm run build`, and Docker image build verification (`desk/Dockerfile`) on PRs and pushes that touch `desk/` or the shared design system. Publishing a `desk-v*` tag in Desk runs `.github/workflows/desk-release.yml`, which builds and pushes the `desk` Docker image to the Shipyard registry (`desk:latest`) and triggers the Shipyard deploy webhook (`SHIPYARD_DESK_DEPLOY_HOOK`). Desk has no staging site.

Health check: `GET /health`.
