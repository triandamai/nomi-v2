# Sora references

The private library of designs Sora looks at before she designs. Planned address: `refs.nomi.build`.

People on the team sign in, browse the wall, fix a design's categories and remove what doesn't fit. Every design is equal: there is no ranking and no favourites.

**The pictures belong to other people.** They are shown only after sign-in, they are never committed to this repository, and they are never made public.

## Run it

You need Node 22.18 or newer and a Postgres database.

```bash
cp .env.example .env
npm install
npm run dev
```

Open <http://localhost:5190>. The first visit asks for the `REFS_SETUP_TOKEN` from `.env` (12 characters or more) and makes the first account an admin. Admins invite everyone else from the People page.

### Sign in with Portal accounts

Set `REFS_PORTAL_URL` to Portal's address and `REFS_PORTAL_KEY` to the same key as Portal's `DESK_SIGN_IN_KEY`. The team then signs in here with their Portal email and password. Setup and invites are not needed: the first sign-in makes the account, and its role comes from Portal every time. The site sends the password to Portal to be checked and never keeps it.

A sign-in lasts 7 days. Turning a person off in Portal, or changing their role there, counts from their next sign-in here. To end it at once and stop their agent keys, turn them off on the People page too.

Without these two settings, people sign in with an account made here. With only one of them, nobody can sign in.

## Fill it

```bash
npm run import -- path/to/bundle.json
```

A bundle is a JSON list. Each entry has an id, title, maker, source link, categories, what to take, what to skip and the path of its picture (or `null`). The import checks every entry before it writes anything. It is safe to run again: it updates designs that nobody touched and leaves alone the ones the team has edited or removed.

### Fill the site that is online

No database address or storage key is needed for this. An admin makes a key on the People page with **Can fill the library** ticked and puts the line it shows in `.env`. Then one command sends the designs, and if you like the notes and the levels too:

```bash
npm run fill -- path/to/bundle.json notes.jsonl levels.jsonl
```

To only set the style of designs that are already there, leave the bundle out: `npm run fill -- --folders folders.jsonl`, with one `{"id", "folder"}` a line. A design that a person moved to another style on its edit page stays there.

The pictures are made smaller on your computer first. It can be stopped and started again, and it follows the same rules as the import. It sends to `https://refs.nomi.build`, or to the address in `REFS_SITE`. Only an admin's key can fill the library, and it stops doing so when that person is no longer an admin. Turn the key off when you are done.

## Notes for Koda

Koda builds apps and cannot look through 2,000 pictures. So every design has a note in words: how the screen is laid out, its type, colour and space, and what is worth learning from it. Each note also says what people do on the screen (take orders, keep a list, book a time) and whether the screen can be read well.

```bash
npm run write-notes -- notes.jsonl --kind app,dashboard
npm run import-notes -- notes.jsonl
```

`write-notes` shows each picture to the model in the `NOTES_LLM_*` settings and adds one line for each design to the file. It skips designs that are already in the file, so it can be stopped and started again. Without `--kind` it does apps, dashboards and websites. `import-notes` puts the file in the library. A note that a person corrected on the design's page is never replaced.

Nomi asks `GET /api/notes` for all notes, with an agent key, and keeps its own copy. The answer has an `ETag`, so asking again costs nothing while no design has changed.

Both commands use the database in `DATABASE_URL`. A value that is already set in your terminal wins from the one in `.env`.

## Connect an agent

Any agent that speaks MCP over HTTP can search the library. Connect it on the People page, which shows the exact settings for Claude Code, Codex, Cursor and others. A key is shown once, only its hash is stored, and turning it off works at once. Turning off a person also stops the keys they made.

| Tool | What it does |
|---|---|
| `list_categories` | Every category with its rule and number of designs |
| `search_refs` | 24 designs a page that fit every category given, with notes and one picture where each design has its number |
| `open_ref` | One design with a large picture |
| `make_moodboard` | Puts designs on a moodboard, in one of the templates people use |
| `change_moodboard` | Changes its title, template or designs, or swaps two places |
| `open_moodboard` | One moodboard as a picture, with the design at each number |
| `save_ref` | Adds a design. Only for keys that can add |

A saved design waits until a person has looked at its categories and added it; nobody finds it before that. Its picture comes from a public address, or from an upload address that takes one picture within an hour. A picture the library already has is refused, and so is one that a person removed.

There is no limit on calls. Agents that can only sign in with OAuth, such as connectors on claude.ai, cannot connect yet.

## Where things are

| Path | What it holds |
|---|---|
| `src/lib/categories.ts` | Every type, style, topic, detail, way to build, subject and character, with its rule |
| `src/server/search.ts` | The one search, `searchRefs`, used by the wall and by agents |
| `src/server/mcp.ts` | What an agent is told; `mcp-tools.ts` has its tools |
| `src/server/save-ref.ts` | Designs that agents add |
| `src/server/agent-keys.ts` | The keys agents use |
| `src/server/import-refs.ts` | The import |
| `src/server/fill-library.ts` | `POST /api/library/designs`, `notes`, `levels` and `folders`: the same import, over the site |
| `src/server/notes.ts` | Notes for Koda; `picture-note.ts` has the question and checks the answer |
| `src/server/levels.ts` | How strong each design looks, 1 to 3, and why. Koda learns the look of an app from the strongest. `npm run import-levels -- <levels.jsonl>` writes them |
| `src/server/folders.ts` | The eleven styles on the Styles page. Each design has one, or none |
| `src/server/pictures.ts` | Pictures in a folder, or in an S3-compatible bucket |
| `src/hooks.server.ts` | The sign-in wall in front of every page and picture |
| `migrations/` | The database, applied on the first request |

The screens use the v4 design system from `frontend-new/src/lib/ui`.

## Check it

```bash
npm run check
REFS_TEST_DATABASE_URL=postgres://refs:refs@localhost:5432/refs_test npm test
npm run build
```

The database tests wipe their database, so its name must end in `_test`. Without `REFS_TEST_DATABASE_URL` they are skipped.

## Put it online

The site runs on a Cloudflare Worker, with Postgres on our own servers and the pictures in an S3-compatible bucket. `wrangler.jsonc` names the Worker, its address and the settings that are no secret.

1. Make the database, as described under [The database](#the-database).
2. Put Hyperdrive in front of it, so that many visitors share a few database connections: `npx wrangler hyperdrive create nomi-refs-production --caching-disabled --connection-string=<address>`. Caching must be off: with it, people would see old boards, and a person who signed out would stay signed in for a minute. Add the id it prints to `wrangler.jsonc` as `"hyperdrive": [{ "binding": "HYPERDRIVE", "id": "<id>" }]`. Without it, every picture on a page opens its own database connection.
3. Make a private bucket and a key that can read and write it. Pictures are saved under `nomi-internal/refs/`, so the bucket can be shared and the key can be limited to that folder.
4. Put the bucket's `S3_ENDPOINT`, `S3_BUCKET` and `S3_REGION` in `wrangler.jsonc`. Set each secret with `npx wrangler secret put <name>`: `S3_ACCESS_KEY_ID`, `S3_SECRET_ACCESS_KEY` and `REFS_PORTAL_KEY`. `npm run check:worker` says what is still missing.
5. Give Portal the same key as `DESK_SIGN_IN_KEY`.
6. Release it from Portal → Releases: pick **Refs**, or make a Nomi production release, which deploys it too. The release stops before deploying if a setting from step 4 is missing. Without Hyperdrive, set `DATABASE_URL` as a secret too. GitHub's `CLOUDFLARE_API_TOKEN` needs Workers Scripts and Workers Routes edit rights, and DNS edit rights on `nomi.build` for the address. To deploy from a computer instead, run `npm run deploy`.
7. Fill the library, as described under [Fill the site that is online](#fill-the-site-that-is-online).

The Worker needs the paid Workers plan, because drawing a search sheet takes about a third of a second of computing. New pictures are made smaller by Cloudflare Images: two changes for each design an agent adds, and one a month for each larger design an agent opens. Searches and moodboards use none.

To try the Worker on your computer, run `npm run build:worker`, then `npm run worker -- --env-file <file>` with the settings above and `DATABASE_URL` in that file.

`src/server/platform.ts` has what only works on a computer, and `platform.worker.ts` the same for the Worker. The Worker build swaps one for the other.

## The database

Everything except the picture files is in Postgres: designs, people, sign-ins, agent keys and moodboards.

| Table | What it holds |
|---|---|
| `refs` | Every design: title, maker, source, categories, what to take and skip, its note, colours, picture size and state (live, waiting or removed) |
| `boards` | Moodboards |
| `people` | Who can sign in, with their role. Comes from Portal at each sign-in |
| `sessions` | Open sign-ins. Only hashes |
| `agent_keys` | Keys for agents. Only hashes, with how often each was used |
| `invites` | Not used when people sign in with Portal |
| `schema_migrations` | Which files in `migrations/` have run |

Postgres 16 is what the tests use. No extensions are needed. The library takes about 10 MB, so the smallest disk is enough. Make an empty database with its own user:

```sql
CREATE ROLE refs LOGIN PASSWORD '<a long random password>';
CREATE DATABASE refs OWNER refs;
REVOKE CONNECT ON DATABASE refs FROM PUBLIC;
```

- Do not make the tables by hand. The site makes them on the first visit, and adds new ones after an update.
- The user has to own the database, because it makes the tables. It needs no other rights on the server.
- Hyperdrive connects over TLS and checks the certificate, so a self-signed one is refused unless its CA is uploaded to Cloudflare. If the database cannot have a public address, use a Cloudflare Tunnel.
- With a firewall, let in [Cloudflare's addresses](https://www.cloudflare.com/ips/) and the computer that runs the import.
- Leave room for at least 30 connections.
- Make a daily backup. Moodboards, removed designs and designs added by agents are nowhere else.
