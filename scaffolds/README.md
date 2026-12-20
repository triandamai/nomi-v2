# Nomi Project Scaffolds

Each subdirectory here is a standalone, runnable boilerplate project that Nomi embeds at build time and seeds into Postgres on startup (`nomi-scaffolds`). Admins can also edit and publish new versions in **Admin → Scaffolds** without redeploying.

## Structure

Each scaffold folder contains:
- `scaffold.json` — manifest (`slug`, `name`, `description`, `stack`, `backend`).
- The project files copied into a new project when Rena creates one matching `(stack, backend)`.

Files in `node_modules/`, `.svelte-kit/`, `build/`, `dist/`, `.env`, and `package-lock.json` are excluded when embedding.

## Built-in Scaffolds

- `sveltekit-relay` — SvelteKit 3 + Svelte 5 + Tailwind v4 + `shadcn-svelte` UI kit + Nomi Relay client (`src/lib/nomi.ts`, `nomi/backend.json`).
- `sveltekit-frontend` — SvelteKit 3 + Svelte 5 + Tailwind v4 + `shadcn-svelte` UI kit (frontend-only, no backend).
