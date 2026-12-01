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
- **Posts, Stats, Ideas, Plan, Channels, Budget, Team.**

Everyone sees each other's changes: pages refresh every 30 seconds and when you come back to the tab.

## Accounts

Only `@nomi.build` addresses (`DESK_EMAIL_DOMAIN`) can have an account.

1. The first person opens `/setup` with `DESK_SETUP_TOKEN` and becomes the admin.
2. The admin invites teammates on **Team**. Each gets a one-time link, valid 7 days, to set a
   password. Admins can turn accounts off.

Passwords are hashed with scrypt; sessions and invite tokens are stored only as SHA-256 hashes.
Sign-in is limited to 5 tries per address and per network address in 15 minutes.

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

`.github/workflows/desk.yml` runs the checks on every PR that touches the desk or the design system.
On merge to `main` it pushes `desk:main` and `desk:<sha>` to the Shipyard registry and calls the
deploy hook. One-time setup on Shipyard:

1. Create an app from the `desk` image and attach a Postgres database (`DATABASE_URL`).
2. Set `ORIGIN` (the public address) and `DESK_SETUP_TOKEN`, and optionally `DESK_MEETING_URL` (the private meeting recording, so plan items link to the moment they were agreed).
3. Add the repository secret `SHIPYARD_DESK_DEPLOY_HOOK`. The registry secrets are the ones the
   release already uses.

Health check: `GET /health`.
