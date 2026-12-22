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

## Fill it

```bash
npm run import -- path/to/bundle.json
```

A bundle is a JSON list. Each entry has an id, title, maker, source link, categories, what to take, what to skip and the path of its picture (or `null`). The import checks every entry before it writes anything. It is safe to run again: it updates designs that nobody touched and leaves alone the ones the team has edited or removed.

## Where things are

| Path | What it holds |
|---|---|
| `src/lib/categories.ts` | Every type, topic, style, way to build, subject and character, with its rule |
| `src/server/search.ts` | The one search, `searchRefs`, used by the wall |
| `src/server/import-refs.ts` | The import |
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

`docker build -f refs/Dockerfile .` from the repository root makes the image. It needs `DATABASE_URL`, `ORIGIN`, `REFS_SETUP_TOKEN` and the `S3_*` settings from `.env.example`. Behind a proxy, also set `ADDRESS_HEADER` (for example `X-Forwarded-For`), so the limit on wrong passwords counts each visitor and not the proxy.
