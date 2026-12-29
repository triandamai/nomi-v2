# SvelteKit 3 + Svelte 5 (Nomi's first-class stack)

Use this for any app with pages and a server: forms, auth, a database, API routes. It's one
project: pages, server code and the database layer live together.

SvelteKit 3 is NOT SvelteKit 2. Things you may remember that are now wrong:

| SvelteKit 2 (don't)                          | SvelteKit 3 (do)                                              |
|----------------------------------------------|---------------------------------------------------------------|
| `svelte.config.js`                           | No such file. Kit options go in `sveltekit({...})` in `vite.config.ts` |
| `$lib/...`                                   | `#lib/...` WITH the file extension: `#lib/server/db/index.ts`, `#lib/Button.svelte` |
| `$env/static/private`, `$env/dynamic/private`| Declare in `src/env.ts`, import from `$app/env/private` (or `$app/env/public`) |
| `$app/environment`                           | `$app/env` (`browser`, `dev`, `building`)                     |
| `import type { ServerInit } from '@sveltejs/kit'` | Hook types come from `@sveltejs/kit/hooks`              |
| tsconfig extends `./.svelte-kit/tsconfig.json` | `"extends": "$app/tsconfig"`                                |
| `export let data`                            | `let { data }: PageProps = $props();`                         |

## Files to start with

`package.json`:
```json
{
	"name": "app",
	"private": true,
	"version": "0.0.1",
	"type": "module",
	"scripts": {
		"dev": "vite dev",
		"build": "vite build",
		"preview": "vite preview",
		"prepare": "echo ''",
		"check": "echo ok",
		"db:generate": "drizzle-kit generate"
	},
	"devDependencies": {
		"@sveltejs/adapter-cloudflare": "^8.0.4",
		"@sveltejs/adapter-node": "^6.0.0",
		"@sveltejs/kit": "^3.0.1",
		"@sveltejs/vite-plugin-svelte": "^7.3.0",
		"@tailwindcss/vite": "^4.3.0",
		"@types/node": "^22",
		"svelte": "^5.57.0",
		"svelte-check": "^4.7.0",
		"tailwindcss": "^4.3.0",
		"typescript": "^6.0.3",
		"vite": "^8.3.0",
		"wrangler": "^4.118.0",
		"@rolldown/binding-wasm32-wasi": "~1.2.14"
	},
	"overrides": {
		"@napi-rs/wasm-runtime": "1.2.5"
	},
	"imports": {
		"#lib": "./src/lib/index.js",
		"#lib/*": "./src/lib/*"
	}
}
```
Add the database packages from the database guide when the app needs one. Don't add `.npmrc`.

`vite.config.ts`:
```ts
import tailwindcss from '@tailwindcss/vite';
import cloudflareAdapter from '@sveltejs/adapter-cloudflare';
import nodeAdapter from '@sveltejs/adapter-node';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

const isCloudflare = process.env.DEPLOY_TARGET === 'cloudflare';

export default defineConfig({
	// The server-side preview is served from a *.on.boat.dev address; Vite refuses other hosts unless they are listed.
	server: { allowedHosts: ['.on.boat.dev'] },
	plugins: [
		tailwindcss(),
		sveltekit({
			compilerOptions: {
				runes: ({ filename }) => (filename.split(/[/\\]/).includes('node_modules') ? undefined : true)
			},
			adapter: isCloudflare ? cloudflareAdapter() : nodeAdapter()
		})
	]
});
```

`tsconfig.json`:
```json
{
	"extends": "$app/tsconfig",
	"compilerOptions": { "strict": true, "types": ["$app/types", "node"] },
	"include": ["src", "vite.config.ts", "drizzle.config.ts"]
}
```

`src/app.html`:
```html
<!doctype html>
<html lang="en">
	<head>
		<meta charset="utf-8" />
		<meta name="viewport" content="width=device-width, initial-scale=1" />
		<title>App Title</title>
		<meta name="description" content="Short description of the app." />
		<meta property="og:type" content="website" />
		<meta property="og:title" content="App Title" />
		<meta property="og:description" content="Short description of the app." />
		<meta name="twitter:card" content="summary_large_image" />
		<meta name="twitter:title" content="App Title" />
		<meta name="twitter:description" content="Short description of the app." />
		%sveltekit.head%
	</head>
	<body data-sveltekit-preload-data="hover">
		<div style="display: contents">%sveltekit.body%</div>
	</body>
</html>
```
Replace the placeholder title and description with the project's SEO metadata from your brief (or a clear title and description matching the app). If the brief includes an `og:image` banner URL, add `<meta property="og:image" content="..." />` and `<meta name="twitter:image" content="..." />`. Users can also edit SEO tags and upload a banner in the project's SEO menu; Nomi syncs them on publish.

`src/app.d.ts`:
```ts
declare global {
	namespace App {
		// interface Locals {}
	}
	interface Window {
		__nomiAnalytics?: { track: (name: string, path?: string) => void };
	}
}
export {};
```

`src/lib/analytics.ts`:
```ts
export function trackEvent(name: string, path?: string): void {
	if (typeof window !== 'undefined') {
		window.__nomiAnalytics?.track(name, path);
	}
}
```
Nomi automatically injects live analytics and observability (page views, SPA route changes, referrers, form sends, page load timing, uptime, and uncaught JS errors) when the app is published — shown in the project's Monitor sheet. Call `trackEvent('signup')` for key user actions when useful.

`src/routes/layout.css`: `@import 'tailwindcss';` (plus `@theme { ... }` for brand colours/fonts). A font loads with one
`<link>` to `https://fonts.googleapis.com/css2?...&display=swap` in `src/app.html`, with only the weights you use.

`src/routes/+layout.svelte`:
```svelte
<script lang="ts">
	import './layout.css';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

{@render children()}
```

`src/lib/index.ts`: can be empty (`export {};`). `.gitignore`: `node_modules`, `/.svelte-kit`,
`/build`, `.env`, `.data`, `*.db`.

## Environment variables

Every variable the app reads is declared in `src/env.ts`. A variable that may be missing needs a
`schema` that returns `undefined` (without one, it's required):
```ts
import { defineEnvVars } from '@sveltejs/kit/env';

export const variables = defineEnvVars({
	DATABASE_URL: { description: 'Database connection string.', schema: (v) => v },
	NOMI_PREVIEW: { description: 'Set by the Nomi preview.', schema: (v) => v }
});
```
Read them with `import { DATABASE_URL } from '$app/env/private';` (server-only files). Use
`public: true` and `$app/env/public` only for values safe to show in the browser.

## Pages, loading and forms

- `src/routes/+page.svelte` (UI), `+page.server.ts` (`load` + `actions`, runs on the server),
  `+page.ts` (universal load, rarely needed), `+layout.svelte`, `+server.ts` (API endpoints:
  `export const GET: RequestHandler = ...`), `+error.svelte`.
- Types come from `./$types`: `PageServerLoad`, `Actions`, `PageProps`, `LayoutProps`,
  `RequestHandler`.
- Server-only code goes in `src/lib/server/...` (importing it from the browser is a build error).

`src/routes/+page.server.ts`:
```ts
import { fail } from '@sveltejs/kit';
import { db } from '#lib/server/db/index.ts';
import { task } from '#lib/server/db/schema.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async () => ({ tasks: await db.select().from(task).orderBy(task.id) });

export const actions: Actions = {
	add: async ({ request }) => {
		const title = String((await request.formData()).get('title') ?? '').trim();
		if (!title) return fail(400, { error: 'Give the task a title.' });
		await db.insert(task).values({ title });
	}
};
```

`src/routes/+page.svelte`:
```svelte
<script lang="ts">
	import { enhance } from '$app/forms';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();
</script>

<form method="POST" action="?/add" use:enhance class="flex gap-2">
	<input name="title" class="flex-1 rounded-lg border px-3 py-2" />
	<button class="rounded-lg bg-zinc-900 px-4 py-2 text-white">Add</button>
</form>
{#if form?.error}<p class="text-red-600">{form.error}</p>{/if}
<ul>
	{#each data.tasks as t (t.id)}<li>{t.title}</li>{/each}
</ul>
```

Hooks (`src/hooks.server.ts`): `init` runs once before the first request, `handle` wraps each:
```ts
import type { Handle, ServerInit } from '@sveltejs/kit/hooks';
import { migrateDb } from '#lib/server/db/index.ts';

export const init: ServerInit = async () => {
	await migrateDb();
};

export const handle: Handle = ({ event, resolve }) => resolve(event);
```
Other imports: `redirect`, `error`, `fail` from `@sveltejs/kit`; `goto`, `invalidateAll` from
`$app/navigation`; `page` from `$app/state` (`page.url`, `page.params`; not a store, no `$`).

The form above is the bare shape. The starter's components are in `src/lib/components/ui/` (`Button`,
`Input`, `Card`…) and take their colours from the variables in `src/routes/layout.css`.

## Svelte 5 (runes only)

- State: `let count = $state(0);` (objects and arrays are deeply reactive). Derived:
  `const doubled = $derived(count * 2);` or `$derived.by(() => ...)`. Effects: `$effect(() => ...)`
  only for syncing with the outside world (not for derived values).
- Props: `let { title, onsave, children }: { title: string; onsave?: () => void; children?: Snippet } = $props();`
  Two-way: `let { value = $bindable('') } = $props();`
- Events are attributes: `onclick={...}`, `oninput={...}`, `onsubmit={...}` (never `on:click`).
- Children and slots are snippets: `{@render children?.()}`; named ones via `{#snippet header()}...{/snippet}`
  passed as props. No `<slot>`, no `createEventDispatcher`, no `$:`, no `export let`.
- Shared state lives in `.svelte.ts` files: `export const cart = $state({ items: [] as Item[] });`
- Lists: always key them: `{#each items as item (item.id)}`.

## Database

Read the `database` guide. In short: schema in `src/lib/server/db/schema.ts`, connection in
`src/lib/server/db/index.ts` that uses the in-browser database when there is no server for it,
migrations generated with `npm run db:generate` and applied by `migrateDb()` in the `init` hook.

## Node environment & Docker

SvelteKit 3 postbuild prerendering uses `Promise.withResolvers()`, which requires **Node.js 22 or newer**.
- Custom Dockerfiles or CI/CD build environments must run on `node:22-alpine` (or `node:22+`).
- If running in an older environment (< Node 22) where upgrading Node is not possible, polyfill `Promise.withResolvers` before building (`node --require polyfill.js` or in `vite.config.ts`).
- Never use Node 20 or earlier, as building modern Vite/SvelteKit projects will fail with: `TypeError: Promise.withResolvers is not a function`.

## How we work in Nomi

- The preview environment runs Vite's live dev server (`npm run dev`). Every file edit you make is hot-reloaded immediately into the user's preview via Vite HMR.
- Nomi starts and manages `npm run dev` automatically; do not start it yourself with `run_command`.
- Do NOT run `npm run build` during development. The user interacts with the live dev server (`npm run dev`), not the build output. Running `build` in WebContainer wastes browser resources and can stall the container.
- Do NOT run `svelte-check` or heavy typecheckers in WebContainer: keep `"check": "echo ok"` in `package.json`.
- Run `npm install` with `run_command` ONLY when you add or update packages in `package.json`.
- Run `npm run db:generate` when you create or update schemas in `src/lib/server/db/schema.ts`.

## Before you finish

Make sure all routes, components, and schema files are in place and correctly written. You do not need to run `npm run build` in WebContainer during development—the live dev server (`npm run dev`) has already hot-reloaded your changes. Complete your task cleanly.
