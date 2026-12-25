//! Admin-editable app scaffolding templates per stack (`sveltekit`, `react`, `vue`, `astro`).
//!
//! New web projects are pre-seeded from the active scaffold on creation so Koda never spends turns
//! rewriting boilerplate (`package.json`, adapters, Tailwind v4, SEO meta tags, analytics helper)
//! from scratch and can focus directly on UI, pages, and features.

use chrono::{DateTime, Utc};
use nomi_storage::ProjectStore;
use serde::{Deserialize, Serialize};
use sqlx::{Connection, PgConnection};
use uuid::Uuid;

use crate::files::{save_bytes, validate_path};

pub const ADMIN_DASHBOARD_MODULE: &str = "admin-dashboard";
pub const SVELTEKIT_RELAY_STACK: &str = "sveltekit-relay";
pub const STATIC_STACK: &str = "static";
pub const SCAFFOLD_STACKS: [&str; 6] = [
    "sveltekit",
    SVELTEKIT_RELAY_STACK,
    "react",
    "vue",
    "astro",
    ADMIN_DASHBOARD_MODULE,
];
pub const MAX_SCAFFOLD_FILES: usize = 128;
pub const MAX_SCAFFOLD_FILE_BYTES: usize = 256 * 1024;
const DEFAULT_RELAY_SDK: &str = "nomi-relay";
const DEFAULT_RELAY_SDK_VERSION: &str = "^0.1.0";

include!(concat!(env!("OUT_DIR"), "/embedded_scaffolds.rs"));

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScaffoldFile {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScaffoldTemplate {
    pub stack: String,
    pub name: String,
    pub description: String,
    pub files: Vec<ScaffoldFile>,
    pub is_custom: bool,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScaffoldSummary {
    pub stack: String,
    pub name: String,
    pub description: String,
    pub file_count: usize,
    pub is_custom: bool,
    pub updated_at: Option<DateTime<Utc>>,
}

fn file(path: &str, content: &str) -> ScaffoldFile {
    ScaffoldFile {
        path: path.to_string(),
        content: content.to_string(),
    }
}

fn embedded_scaffold(slug: &str) -> Option<ScaffoldTemplate> {
    let found = EMBEDDED_SCAFFOLDS.iter().find(|s| s.slug == slug)?;
    Some(ScaffoldTemplate {
        stack: found.slug.to_string(),
        name: found.name.to_string(),
        description: found.description.to_string(),
        files: found.files.iter().map(|f| file(f.path, f.content)).collect(),
        is_custom: false,
        updated_at: None,
    })
}

pub fn default_scaffold(stack: &str) -> Option<ScaffoldTemplate> {
    match stack {
        "sveltekit" => Some(sveltekit_default()),
        SVELTEKIT_RELAY_STACK => embedded_scaffold(SVELTEKIT_RELAY_STACK),
        "react" => Some(react_default()),
        "vue" => Some(vue_default()),
        "astro" => Some(astro_default()),
        STATIC_STACK => Some(static_default()),
        ADMIN_DASHBOARD_MODULE => Some(admin_dashboard_default()),
        _ => None,
    }
}

pub fn default_scaffolds() -> Vec<ScaffoldTemplate> {
    SCAFFOLD_STACKS
        .iter()
        .filter_map(|stack| default_scaffold(stack))
        .collect()
}

fn sveltekit_default() -> ScaffoldTemplate {
    ScaffoldTemplate {
        stack: "sveltekit".to_string(),
        name: "SvelteKit 3 + Svelte 5".to_string(),
        description: "Nomi's default full-stack starter with Tailwind CSS v4, Cloudflare/Node dual adapter, SEO/OpenGraph meta tags, and built-in analytics.".to_string(),
        is_custom: false,
        updated_at: None,
        files: vec![
            file(
                "package.json",
                r##"{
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
	"dependencies": {
		"clsx": "^2.1.1",
		"lucide-svelte": "^0.511.0",
		"tailwind-merge": "^3.3.0"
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
"##,
            ),
            file(
                "vite.config.ts",
                r#"import tailwindcss from '@tailwindcss/vite';
import cloudflareAdapter from '@sveltejs/adapter-cloudflare';
import nodeAdapter from '@sveltejs/adapter-node';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

const isCloudflare = process.env.DEPLOY_TARGET === 'cloudflare';

export default defineConfig({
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
"#,
            ),
            file(
                "tsconfig.json",
                r#"{
	"extends": "$app/tsconfig",
	"compilerOptions": { "strict": true, "types": ["$app/types", "node"] },
	"include": ["src", "vite.config.ts", "drizzle.config.ts"]
}
"#,
            ),
            file(
                "src/app.html",
                r#"<!doctype html>
<html lang="en">
	<head>
		<meta charset="utf-8" />
		<meta name="viewport" content="width=device-width, initial-scale=1" />
		<!-- nomi:seo:start -->
		<title>App</title>
		<meta name="description" content="Built with Nomi." />
		<meta property="og:type" content="website" />
		<meta property="og:title" content="App" />
		<meta property="og:description" content="Built with Nomi." />
		<meta name="twitter:card" content="summary_large_image" />
		<meta name="twitter:title" content="App" />
		<meta name="twitter:description" content="Built with Nomi." />
		<!-- nomi:seo:end -->
		%sveltekit.head%
	</head>
	<body data-sveltekit-preload-data="hover">
		<div style="display: contents">%sveltekit.body%</div>
	</body>
</html>
"#,
            ),
            file(
                "src/app.d.ts",
                r#"declare global {
	namespace App {
		// interface Locals {}
	}
	interface Window {
		__nomiAnalytics?: { track: (name: string, path?: string) => void };
	}
}
export {};
"#,
            ),
            file(
                "src/env.ts",
                r#"import { defineEnvVars } from '@sveltejs/kit/env';

export const variables = defineEnvVars({
	DATABASE_URL: { description: 'Database connection string.', schema: (v) => v },
	NOMI_PREVIEW: { description: 'Set by the Nomi preview.', schema: (v) => v },
	ADMIN_PIN: { description: 'Optional PIN protecting /admin routes when enabled.', schema: (v) => v }
});
"#,
            ),
            file(
                "src/lib/index.ts",
                "export { trackEvent } from './analytics.ts';\nexport { cn } from './utils.ts';\n",
            ),
            file(
                "src/lib/utils.ts",
                r#"import { clsx, type ClassValue } from 'clsx';
import { twMerge } from 'tailwind-merge';

export function cn(...inputs: ClassValue[]): string {
	return twMerge(clsx(inputs));
}
"#,
            ),
            file(
                "src/lib/analytics.ts",
                r#"export function trackEvent(name: string, path?: string): void {
	if (typeof window !== 'undefined') {
		window.__nomiAnalytics?.track(name, path);
	}
}
"#,
            ),
            file("src/routes/layout.css", "@import 'tailwindcss';\n"),
            file(
                "src/routes/+layout.svelte",
                r#"<script lang="ts">
	import './layout.css';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

{@render children()}
"#,
            ),
            file(
                "src/routes/+page.svelte",
                r#"<main class="flex min-h-screen items-center justify-center p-8">
	<p class="text-sm text-neutral-500">Ready to build.</p>
</main>
"#,
            ),
            file(
                "src/routes/+error.svelte",
                r#"<script lang="ts">
	import { page } from '$app/state';
</script>

<main class="flex min-h-screen flex-col items-center justify-center gap-3 p-8 text-center">
	<h1 class="text-xl font-semibold text-neutral-900">
		{page.status === 404 ? 'Page not found' : 'Something went wrong'}
	</h1>
	<p class="max-w-md text-sm text-neutral-600">
		{page.status === 404
			? 'The page you are looking for does not exist or may have moved.'
			: 'Please refresh the page or head back home.'}
	</p>
	<a
		href="/"
		class="mt-2 inline-flex items-center rounded-md bg-neutral-900 px-4 py-2 text-sm font-medium text-white hover:bg-neutral-800"
	>
		Back to home
	</a>
</main>
"#,
            ),
            file(
                "src/routes/robots.txt/+server.ts",
                r#"import type { RequestHandler } from './$types';

export const GET: RequestHandler = ({ url }) => {
	const body = `User-agent: *\nAllow: /\nDisallow: /admin\nSitemap: ${url.origin}/sitemap.xml\n`;
	return new Response(body, { headers: { 'content-type': 'text/plain; charset=utf-8' } });
};
"#,
            ),
            file(
                "src/routes/sitemap.xml/+server.ts",
                r#"import type { RequestHandler } from './$types';

export const GET: RequestHandler = ({ url }) => {
	const xml = `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n  <url><loc>${url.origin}/</loc></url>\n</urlset>\n`;
	return new Response(xml, { headers: { 'content-type': 'application/xml; charset=utf-8' } });
};
"#,
            ),
            file(
                ".gitignore",
                "node_modules\n/.svelte-kit\n/build\n.env\n.data\n*.db\n",
            ),
        ],
    }
}

fn react_default() -> ScaffoldTemplate {
    ScaffoldTemplate {
        stack: "react".to_string(),
        name: "React 19 + Vite".to_string(),
        description: "Browser SPA starter with React 19, Vite, Tailwind CSS v4, SEO/OpenGraph meta tags, and analytics helper.".to_string(),
        is_custom: false,
        updated_at: None,
        files: vec![
            file(
                "package.json",
                r#"{
  "name": "app",
  "private": true,
  "version": "0.0.0",
  "type": "module",
  "scripts": { "dev": "vite", "build": "tsc -b && vite build", "check": "tsc -b", "preview": "vite preview" },
  "dependencies": { "react": "^19.2.8", "react-dom": "^19.2.8" },
  "devDependencies": {
    "@tailwindcss/vite": "^4.3.0",
    "@types/node": "^24.13.3",
    "@types/react": "^19.2.18",
    "@types/react-dom": "^19.2.7",
    "@vitejs/plugin-react": "^6.1.1",
    "tailwindcss": "^4.3.0",
    "typescript": "~6.0.2",
    "vite": "^8.3.0",
    "@rolldown/binding-wasm32-wasi": "~1.2.14"
  },
  "overrides": { "@napi-rs/wasm-runtime": "1.2.5" }
}
"#,
            ),
            file(
                "vite.config.ts",
                r#"import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

export default defineConfig({
	server: { allowedHosts: ['.on.boat.dev'] },
	plugins: [react(), tailwindcss()]
});
"#,
            ),
            file(
                "tsconfig.json",
                r#"{ "files": [], "references": [{ "path": "./tsconfig.app.json" }, { "path": "./tsconfig.node.json" }] }
"#,
            ),
            file(
                "tsconfig.app.json",
                r#"{
  "compilerOptions": {
    "tsBuildInfoFile": "./node_modules/.tmp/tsconfig.app.tsbuildinfo",
    "target": "es2023", "lib": ["ES2023", "DOM"], "module": "esnext", "types": ["vite/client"],
    "skipLibCheck": true, "moduleResolution": "bundler", "allowImportingTsExtensions": true,
    "verbatimModuleSyntax": true, "moduleDetection": "force", "noEmit": true, "jsx": "react-jsx",
    "strict": true, "noUnusedLocals": true, "noUnusedParameters": true, "noFallthroughCasesInSwitch": true
  },
  "include": ["src"]
}
"#,
            ),
            file(
                "tsconfig.node.json",
                r#"{
  "compilerOptions": {
    "tsBuildInfoFile": "./node_modules/.tmp/tsconfig.node.tsbuildinfo",
    "target": "es2023", "lib": ["ES2023"], "types": ["node"], "skipLibCheck": true,
    "module": "nodenext", "allowImportingTsExtensions": true, "verbatimModuleSyntax": true,
    "moduleDetection": "force", "noEmit": true, "strict": true
  },
  "include": ["vite.config.ts"]
}
"#,
            ),
            file(
                "index.html",
                r#"<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <!-- nomi:seo:start -->
    <title>App</title>
    <meta name="description" content="Built with Nomi." />
    <meta property="og:type" content="website" />
    <meta property="og:title" content="App" />
    <meta property="og:description" content="Built with Nomi." />
    <meta name="twitter:card" content="summary_large_image" />
    <meta name="twitter:title" content="App" />
    <meta name="twitter:description" content="Built with Nomi." />
    <!-- nomi:seo:end -->
  </head>
  <body>
    <div id="root"></div>
    <script type="module" src="/src/main.tsx"></script>
  </body>
</html>
"#,
            ),
            file(
                "src/lib/analytics.ts",
                r#"declare global {
  interface Window {
    __nomiAnalytics?: { track: (name: string, path?: string) => void };
  }
}

export function trackEvent(name: string, path?: string): void {
  window.__nomiAnalytics?.track(name, path);
}
"#,
            ),
            file(
                "src/main.tsx",
                r#"import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import './index.css';
import App from './App.tsx';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App />
  </StrictMode>
);
"#,
            ),
            file(
                "src/App.tsx",
                r#"export default function App() {
  return (
    <main className="flex min-h-screen items-center justify-center p-8">
      <p className="text-sm text-neutral-500">Ready to build.</p>
    </main>
  );
}
"#,
            ),
            file("src/index.css", "@import 'tailwindcss';\n"),
            file(".gitignore", "node_modules\ndist\n.env\n"),
        ],
    }
}

fn vue_default() -> ScaffoldTemplate {
    ScaffoldTemplate {
        stack: "vue".to_string(),
        name: "Vue 3 + Vite".to_string(),
        description: "Browser SPA starter with Vue 3 Composition API, Tailwind CSS v4, SEO/OpenGraph meta tags, and analytics helper.".to_string(),
        is_custom: false,
        updated_at: None,
        files: vec![
            file(
                "package.json",
                r#"{
  "name": "app",
  "private": true,
  "version": "0.0.0",
  "type": "module",
  "scripts": { "dev": "vite", "build": "vue-tsc -b && vite build", "check": "vue-tsc -b", "preview": "vite preview" },
  "dependencies": { "vue": "^3.5.42" },
  "devDependencies": {
    "@tailwindcss/vite": "^4.3.0",
    "@types/node": "^24.13.3",
    "@vitejs/plugin-vue": "^6.0.8",
    "@vue/tsconfig": "^0.9.1",
    "tailwindcss": "^4.3.0",
    "typescript": "~6.0.2",
    "vite": "^8.3.0",
    "vue-tsc": "^3.3.11",
    "@rolldown/binding-wasm32-wasi": "~1.2.14"
  },
  "overrides": { "@napi-rs/wasm-runtime": "1.2.5" }
}
"#,
            ),
            file(
                "vite.config.ts",
                r#"import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vite';

export default defineConfig({
  server: { allowedHosts: ['.on.boat.dev'] },
  plugins: [vue(), tailwindcss()]
});
"#,
            ),
            file(
                "tsconfig.json",
                r#"{ "files": [], "references": [{ "path": "./tsconfig.app.json" }, { "path": "./tsconfig.node.json" }] }
"#,
            ),
            file(
                "tsconfig.app.json",
                r#"{
  "extends": "@vue/tsconfig/tsconfig.dom.json",
  "compilerOptions": {
    "tsBuildInfoFile": "./node_modules/.tmp/tsconfig.app.tsbuildinfo",
    "types": ["vite/client"], "noUnusedLocals": true, "noUnusedParameters": true, "noFallthroughCasesInSwitch": true
  },
  "include": ["src/**/*.ts", "src/**/*.tsx", "src/**/*.vue"]
}
"#,
            ),
            file(
                "tsconfig.node.json",
                r#"{
  "compilerOptions": {
    "tsBuildInfoFile": "./node_modules/.tmp/tsconfig.node.tsbuildinfo",
    "target": "es2023", "lib": ["ES2023"], "types": ["node"], "skipLibCheck": true,
    "module": "nodenext", "allowImportingTsExtensions": true, "verbatimModuleSyntax": true,
    "moduleDetection": "force", "noEmit": true, "strict": true
  },
  "include": ["vite.config.ts"]
}
"#,
            ),
            file(
                "index.html",
                r#"<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <!-- nomi:seo:start -->
    <title>App</title>
    <meta name="description" content="Built with Nomi." />
    <meta property="og:type" content="website" />
    <meta property="og:title" content="App" />
    <meta property="og:description" content="Built with Nomi." />
    <meta name="twitter:card" content="summary_large_image" />
    <meta name="twitter:title" content="App" />
    <meta name="twitter:description" content="Built with Nomi." />
    <!-- nomi:seo:end -->
  </head>
  <body>
    <div id="app"></div>
    <script type="module" src="/src/main.ts"></script>
  </body>
</html>
"#,
            ),
            file(
                "src/lib/analytics.ts",
                r#"declare global {
  interface Window {
    __nomiAnalytics?: { track: (name: string, path?: string) => void };
  }
}

export function trackEvent(name: string, path?: string): void {
  window.__nomiAnalytics?.track(name, path);
}
"#,
            ),
            file(
                "src/main.ts",
                r#"import { createApp } from 'vue';
import './style.css';
import App from './App.vue';

createApp(App).mount('#app');
"#,
            ),
            file(
                "src/App.vue",
                r#"<script setup lang="ts"></script>

<template>
  <main class="flex min-h-screen items-center justify-center p-8">
    <p class="text-sm text-neutral-500">Ready to build.</p>
  </main>
</template>
"#,
            ),
            file("src/style.css", "@import 'tailwindcss';\n"),
            file(".gitignore", "node_modules\ndist\n.env\n"),
        ],
    }
}

fn astro_default() -> ScaffoldTemplate {
    ScaffoldTemplate {
        stack: "astro".to_string(),
        name: "Astro 7 + Svelte Islands".to_string(),
        description: "Content-first Astro starter with Svelte 5 islands, Tailwind CSS v4, SEO/OpenGraph meta tags, and analytics helper.".to_string(),
        is_custom: false,
        updated_at: None,
        files: vec![
            file(
                "package.json",
                r#"{
  "name": "app",
  "type": "module",
  "private": true,
  "scripts": { "dev": "astro dev", "build": "astro check && astro build", "check": "astro check", "preview": "astro preview" },
  "dependencies": {
    "astro": "^7.3.8",
    "@astrojs/node": "^11.1.7",
    "@astrojs/svelte": "^9.0.1",
    "svelte": "^5.57.0",
    "tailwindcss": "^4.3.0",
    "@tailwindcss/vite": "^4.3.0"
  },
  "devDependencies": {
    "@astrojs/check": "^0.9.10",
    "typescript": "^6.0.3",
    "@rolldown/binding-wasm32-wasi": "~1.2.14"
  },
  "overrides": { "@napi-rs/wasm-runtime": "1.2.5" }
}
"#,
            ),
            file(
                "astro.config.mjs",
                r#"// @ts-check
import { defineConfig } from 'astro/config';
import node from '@astrojs/node';
import svelte from '@astrojs/svelte';
import tailwindcss from '@tailwindcss/vite';

export default defineConfig({
  output: 'server',
  adapter: node({ mode: 'standalone' }),
  integrations: [svelte()],
  vite: { plugins: [tailwindcss()] },
});
"#,
            ),
            file(
                "tsconfig.json",
                r#"{ "extends": "astro/tsconfigs/strict", "include": [".astro/types.d.ts", "**/*"], "exclude": ["dist"] }
"#,
            ),
            file("src/styles/global.css", "@import 'tailwindcss';\n"),
            file(
                "src/lib/analytics.ts",
                r#"declare global {
  interface Window {
    __nomiAnalytics?: { track: (name: string, path?: string) => void };
  }
}

export function trackEvent(name: string, path?: string): void {
  if (typeof window !== 'undefined') {
    window.__nomiAnalytics?.track(name, path);
  }
}
"#,
            ),
            file(
                "src/layouts/Layout.astro",
                r#"---
import '../styles/global.css';
interface Props {
  title?: string;
  description?: string;
}
const { title = 'App', description = 'Built with Nomi.' } = Astro.props;
---
<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <!-- nomi:seo:start -->
    <title>{title}</title>
    <meta name="description" content={description} />
    <meta property="og:type" content="website" />
    <meta property="og:title" content={title} />
    <meta property="og:description" content={description} />
    <meta name="twitter:card" content="summary_large_image" />
    <meta name="twitter:title" content={title} />
    <meta name="twitter:description" content={description} />
    <!-- nomi:seo:end -->
  </head>
  <body>
    <slot />
  </body>
</html>
"#,
            ),
            file(
                "src/pages/index.astro",
                r#"---
import Layout from '../layouts/Layout.astro';
---
<Layout>
  <main class="flex min-h-screen items-center justify-center p-8">
    <p class="text-sm text-neutral-500">Ready to build.</p>
  </main>
</Layout>
"#,
            ),
            file(".gitignore", "node_modules\ndist\n.astro\n.env\n"),
        ],
    }
}

fn static_default() -> ScaffoldTemplate {
    ScaffoldTemplate {
        stack: STATIC_STACK.to_string(),
        name: "Plain site".to_string(),
        description: "HTML, CSS and JavaScript files that run as they are, with SEO/OpenGraph meta tags.".to_string(),
        is_custom: false,
        updated_at: None,
        files: vec![
            file(
                "index.html",
                r##"<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <!-- nomi:seo:start -->
    <title>App</title>
    <meta name="description" content="Built with Nomi." />
    <meta property="og:type" content="website" />
    <meta property="og:title" content="App" />
    <meta property="og:description" content="Built with Nomi." />
    <meta name="twitter:card" content="summary_large_image" />
    <meta name="twitter:title" content="App" />
    <meta name="twitter:description" content="Built with Nomi." />
    <!-- nomi:seo:end -->
    <link rel="stylesheet" href="styles.css" />
  </head>
  <body>
    <main></main>
    <script type="module" src="app.js"></script>
  </body>
</html>
"##,
            ),
            file(
                "styles.css",
                r##":root {
  --ground: #ffffff;
  --ink: #171717;
  --muted: #525252;
  --line: #e5e5e5;
  --accent: #171717;
  --radius: 8px;
}

*,
*::before,
*::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  background: var(--ground);
  color: var(--ink);
  font-family: system-ui, sans-serif;
  line-height: 1.5;
}

img {
  display: block;
  max-width: 100%;
}
"##,
            ),
            file("app.js", "export {};\n"),
        ],
    }
}

pub fn validate_scaffold_files(files: &[ScaffoldFile]) -> Result<(), String> {
    if files.is_empty() {
        return Err("scaffold must contain at least one file".to_string());
    }
    if files.len() > MAX_SCAFFOLD_FILES {
        return Err(format!("scaffold can have at most {MAX_SCAFFOLD_FILES} files"));
    }
    let mut seen = std::collections::HashSet::new();
    for file in files {
        validate_path(&file.path)?;
        if !seen.insert(file.path.as_str()) {
            return Err(format!("duplicate scaffold file path: {}", file.path));
        }
        if file.content.len() > MAX_SCAFFOLD_FILE_BYTES {
            return Err(format!("{} exceeds maximum scaffold file size", file.path));
        }
    }
    Ok(())
}

pub async fn load_scaffold(conn: &mut PgConnection, stack: &str) -> Result<Option<ScaffoldTemplate>, sqlx::Error> {
    let default = default_scaffold(stack);
    let row: Option<(String, String, serde_json::Value, DateTime<Utc>)> = sqlx::query_as(
        "SELECT name, description, files, updated_at FROM app_scaffolds WHERE stack = $1",
    )
    .bind(stack)
    .fetch_optional(&mut *conn)
    .await?;

    if let Some((name, description, raw_files, updated_at)) = row {
        if let Ok(files) = serde_json::from_value::<Vec<ScaffoldFile>>(raw_files) {
            return Ok(Some(ScaffoldTemplate {
                stack: stack.to_string(),
                name,
                description,
                files,
                is_custom: true,
                updated_at: Some(updated_at),
            }));
        }
    }
    Ok(default)
}

pub async fn list_scaffolds(conn: &mut PgConnection) -> Result<Vec<ScaffoldSummary>, sqlx::Error> {
    let mut out = Vec::with_capacity(SCAFFOLD_STACKS.len());
    for stack in SCAFFOLD_STACKS {
        if let Some(tpl) = load_scaffold(conn, stack).await? {
            out.push(ScaffoldSummary {
                stack: tpl.stack,
                name: tpl.name,
                description: tpl.description,
                file_count: tpl.files.len(),
                is_custom: tpl.is_custom,
                updated_at: tpl.updated_at,
            });
        }
    }
    Ok(out)
}

pub async fn save_scaffold(
    conn: &mut PgConnection,
    stack: &str,
    name: &str,
    description: &str,
    files: &[ScaffoldFile],
    updated_by: Uuid,
) -> Result<ScaffoldTemplate, String> {
    if !SCAFFOLD_STACKS.contains(&stack) {
        return Err(format!("unknown scaffold stack: {stack}"));
    }
    let name = name.trim();
    if name.is_empty() {
        return Err("scaffold name is required".to_string());
    }
    validate_scaffold_files(files)?;
    let files_json = serde_json::to_value(files).map_err(|e| e.to_string())?;
    let updated_at: DateTime<Utc> = sqlx::query_scalar(
        "INSERT INTO app_scaffolds (stack, name, description, files, updated_by, updated_at) \
         VALUES ($1, $2, $3, $4, $5, now()) \
         ON CONFLICT (stack) DO UPDATE \
         SET name = EXCLUDED.name, description = EXCLUDED.description, files = EXCLUDED.files, \
             updated_by = EXCLUDED.updated_by, updated_at = now() \
         RETURNING updated_at",
    )
    .bind(stack)
    .bind(name)
    .bind(description.trim())
    .bind(files_json)
    .bind(updated_by)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| e.to_string())?;

    Ok(ScaffoldTemplate {
        stack: stack.to_string(),
        name: name.to_string(),
        description: description.trim().to_string(),
        files: files.to_vec(),
        is_custom: true,
        updated_at: Some(updated_at),
    })
}

pub async fn reset_scaffold(conn: &mut PgConnection, stack: &str) -> Result<Option<ScaffoldTemplate>, sqlx::Error> {
    sqlx::query("DELETE FROM app_scaffolds WHERE stack = $1")
        .bind(stack)
        .execute(&mut *conn)
        .await?;
    Ok(default_scaffold(stack))
}

fn admin_dashboard_default() -> ScaffoldTemplate {
    ScaffoldTemplate {
        stack: ADMIN_DASHBOARD_MODULE.to_string(),
        name: "Opt-in Admin Dashboard (SvelteKit)".to_string(),
        description: "Composable /admin module layered onto SvelteKit projects when users opt in: responsive sidebar layout, PIN auth guard, login screen, StatCard, and DataTable primitives.".to_string(),
        is_custom: false,
        updated_at: None,
        files: vec![
            file(
                "src/routes/admin/+layout.server.ts",
                r#"import { redirect } from '@sveltejs/kit';
import { ADMIN_PIN, NOMI_PREVIEW } from '$app/env/private';
import type { LayoutServerLoad } from './$types';

export const ADMIN_COOKIE = 'nomi_admin_session';

export const load: LayoutServerLoad = ({ cookies, url }) => {
	const isLogin = url.pathname === '/admin/login';
	const pin = ADMIN_PIN?.trim() ?? '';
	const protectedMode = Boolean(pin) && !NOMI_PREVIEW;
	const authed = !protectedMode || cookies.get(ADMIN_COOKIE) === pin;
	if (!authed && !isLogin) {
		redirect(303, '/admin/login');
	}
	if (authed && isLogin && protectedMode) {
		redirect(303, '/admin');
	}
	return { protectedMode, isLogin };
};
"#,
            ),
            file(
                "src/routes/admin/+layout.svelte",
                r#"<script lang="ts">
	import { page } from '$app/state';
	import { ArrowLeft, LayoutDashboard, Menu, X } from 'lucide-svelte';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();
	let navOpen = $state(false);

	const navItems = [
		{ href: '/admin', label: 'Overview', icon: LayoutDashboard }
	];
</script>

{#if data.isLogin}
	{@render children()}
{:else}
	<div class="flex min-h-screen bg-neutral-50 text-neutral-900">
		<aside
			class={[
				'fixed inset-y-0 left-0 z-30 flex w-60 flex-col border-r border-neutral-200 bg-white transition-transform md:static md:translate-x-0',
				navOpen ? 'translate-x-0' : '-translate-x-full'
			]}
		>
			<div class="flex h-14 items-center justify-between border-b border-neutral-200 px-4">
				<span class="text-sm font-semibold tracking-tight">Admin</span>
				<button
					type="button"
					class="rounded-md p-1.5 text-neutral-500 hover:bg-neutral-100 md:hidden"
					aria-label="Close navigation"
					onclick={() => (navOpen = false)}
				>
					<X class="h-4 w-4" />
				</button>
			</div>
			<nav aria-label="Admin navigation" class="flex flex-1 flex-col gap-1 p-3">
				{#each navItems as item (item.href)}
					{@const active = page.url.pathname === item.href}
					<a
						href={item.href}
						onclick={() => (navOpen = false)}
						class={[
							'flex items-center gap-2.5 rounded-md px-3 py-2 text-sm font-medium',
							active ? 'bg-neutral-900 text-white' : 'text-neutral-600 hover:bg-neutral-100 hover:text-neutral-900'
						]}
					>
						<item.icon class="h-4 w-4 shrink-0" />
						<span>{item.label}</span>
					</a>
				{/each}
			</nav>
			<div class="border-t border-neutral-200 p-3">
				<a
					href="/"
					class="flex items-center gap-2 rounded-md px-3 py-2 text-sm text-neutral-600 hover:bg-neutral-100 hover:text-neutral-900"
				>
					<ArrowLeft class="h-4 w-4" />
					<span>Back to app</span>
				</a>
			</div>
		</aside>

		<div class="flex min-w-0 flex-1 flex-col">
			<header class="flex h-14 items-center gap-3 border-b border-neutral-200 bg-white px-4 md:px-6">
				<button
					type="button"
					class="rounded-md p-1.5 text-neutral-600 hover:bg-neutral-100 md:hidden"
					aria-label="Open navigation"
					onclick={() => (navOpen = true)}
				>
					<Menu class="h-5 w-5" />
				</button>
				<h1 class="text-sm font-medium text-neutral-700">Dashboard</h1>
			</header>
			<main class="flex-1 p-4 md:p-6">
				{@render children()}
			</main>
		</div>
	</div>
{/if}
"#,
            ),
            file(
                "src/routes/admin/login/+page.server.ts",
                r#"import { fail, redirect } from '@sveltejs/kit';
import { ADMIN_PIN } from '$app/env/private';
import { ADMIN_COOKIE } from '../+layout.server.ts';
import type { Actions } from './$types';

export const actions: Actions = {
	default: async ({ request, cookies }) => {
		const form = await request.formData();
		const pin = String(form.get('pin') ?? '').trim();
		const expected = ADMIN_PIN?.trim() ?? '';
		if (!expected || pin !== expected) {
			return fail(401, { error: 'Incorrect PIN. Try again.' });
		}
		cookies.set(ADMIN_COOKIE, expected, {
			path: '/admin',
			httpOnly: true,
			sameSite: 'lax',
			maxAge: 60 * 60 * 24 * 7
		});
		redirect(303, '/admin');
	}
};
"#,
            ),
            file(
                "src/routes/admin/login/+page.svelte",
                r#"<script lang="ts">
	import type { PageProps } from './$types';

	let { form }: PageProps = $props();
</script>

<main class="flex min-h-screen items-center justify-center bg-neutral-50 p-6">
	<form
		method="POST"
		class="flex w-full max-w-sm flex-col gap-4 rounded-xl border border-neutral-200 bg-white p-6 shadow-xs"
	>
		<div class="flex flex-col gap-1">
			<h1 class="text-lg font-semibold text-neutral-900">Admin sign in</h1>
			<p class="text-sm text-neutral-500">Enter your admin PIN to continue.</p>
		</div>
		{#if form?.error}
			<p role="alert" class="rounded-md bg-red-50 px-3 py-2 text-sm text-red-700">{form.error}</p>
		{/if}
		<label class="flex flex-col gap-1.5">
			<span class="text-sm font-medium text-neutral-700">PIN</span>
			<input
				type="password"
				name="pin"
				required
				autocomplete="current-password"
				class="h-10 rounded-md border border-neutral-300 px-3 text-sm outline-none focus:border-neutral-900"
			/>
		</label>
		<button
			type="submit"
			class="h-10 rounded-md bg-neutral-900 text-sm font-medium text-white hover:bg-neutral-800"
		>
			Sign in
		</button>
	</form>
</main>
"#,
            ),
            file(
                "src/routes/admin/+page.svelte",
                r#"<script lang="ts">
	import StatCard from '#lib/components/admin/StatCard.svelte';
	import DataTable from '#lib/components/admin/DataTable.svelte';

	const columns = [
		{ key: 'name', label: 'Item' },
		{ key: 'status', label: 'Status' },
		{ key: 'updated', label: 'Updated' }
	];
	const rows: Record<string, string>[] = [];
</script>

<div class="flex flex-col gap-6">
	<section class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
		<StatCard label="Total records" value="0" note="Ready for live data" />
		<StatCard label="Active" value="0" note="Last 7 days" />
		<StatCard label="Pending" value="0" note="Needs review" />
		<StatCard label="Completed" value="0" note="All time" />
	</section>

	<section class="flex flex-col gap-3">
		<h2 class="text-sm font-semibold text-neutral-900">Recent activity</h2>
		<DataTable {columns} {rows} emptyMessage="No records yet." />
	</section>
</div>
"#,
            ),
            file(
                "src/lib/components/admin/StatCard.svelte",
                r#"<script lang="ts">
	type Props = {
		label: string;
		value: string | number;
		note?: string;
	};
	let { label, value, note }: Props = $props();
</script>

<div class="flex flex-col gap-1 rounded-lg border border-neutral-200 bg-white p-4">
	<span class="text-xs font-medium text-neutral-500">{label}</span>
	<span class="text-2xl font-semibold tracking-tight text-neutral-900 tabular-nums">{value}</span>
	{#if note}
		<span class="text-xs text-neutral-500">{note}</span>
	{/if}
</div>
"#,
            ),
            file(
                "src/lib/components/admin/DataTable.svelte",
                r#"<script lang="ts">
	type Column = { key: string; label: string };
	type Props = {
		columns: Column[];
		rows: Record<string, string | number | null | undefined>[];
		emptyMessage?: string;
	};
	let { columns, rows, emptyMessage = 'No records yet.' }: Props = $props();
</script>

<div class="overflow-x-auto rounded-lg border border-neutral-200 bg-white">
	<table class="w-full border-collapse text-left text-sm">
		<thead class="border-b border-neutral-200 bg-neutral-50 text-xs font-medium text-neutral-500">
			<tr>
				{#each columns as col (col.key)}
					<th class="px-4 py-2.5">{col.label}</th>
				{/each}
			</tr>
		</thead>
		<tbody class="divide-y divide-neutral-200">
			{#if rows.length === 0}
				<tr>
					<td colspan={columns.length} class="px-4 py-8 text-center text-sm text-neutral-500">
						{emptyMessage}
					</td>
				</tr>
			{:else}
				{#each rows as row, index (index)}
					<tr class="hover:bg-neutral-50">
						{#each columns as col (col.key)}
							<td class="px-4 py-2.5 text-neutral-800">{row[col.key] ?? '—'}</td>
						{/each}
					</tr>
				{/each}
			{/if}
		</tbody>
	</table>
</div>
"#,
            ),
        ],
    }
}

/// Seeds a newly created (or untouched) web project with the active scaffold for `stack`.
/// Leaves `projects.version = 0` so planning can still switch backend/stack before Koda builds.
pub async fn seed_project(
    conn: &mut PgConnection,
    storage: &ProjectStore,
    project_id: Uuid,
    stack: &str,
) -> Result<usize, String> {
    seed_project_with_options(conn, storage, project_id, stack, false).await
}

/// Seeds a web project with `stack` and, when `include_admin` is true on SvelteKit, overlays the
/// opt-in `admin-dashboard` module files.
pub async fn seed_project_with_options(
    conn: &mut PgConnection,
    storage: &ProjectStore,
    project_id: Uuid,
    stack: &str,
    include_admin: bool,
) -> Result<usize, String> {
    let Some(tpl) = load_scaffold(conn, stack).await.map_err(|e| e.to_string())? else {
        return Ok(0);
    };
    let mut written = 0;
    for file in &tpl.files {
        save_bytes(conn, storage, project_id, &file.path, file.content.as_bytes()).await?;
        written += 1;
    }
    if include_admin && stack == "sveltekit" {
        if let Some(admin_tpl) = load_scaffold(conn, ADMIN_DASHBOARD_MODULE)
            .await
            .map_err(|e| e.to_string())?
        {
            for file in &admin_tpl.files {
                save_bytes(conn, storage, project_id, &file.path, file.content.as_bytes()).await?;
                written += 1;
            }
        }
    }
    sqlx::query(
        "UPDATE projects SET stack = $2, template = $2, include_admin = $3, updated_at = now() WHERE id = $1",
    )
    .bind(project_id)
    .bind(stack)
    .bind(include_admin)
    .execute(&mut *conn)
    .await
    .map_err(|e| e.to_string())?;
    Ok(written)
}

pub async fn ensure_seeded(conn: &mut PgConnection, storage: &ProjectStore, project_id: Uuid) -> Result<bool, String> {
    ensure_seeded_with_relay(conn, storage, project_id, None).await
}

pub async fn ensure_seeded_with_relay(
    conn: &mut PgConnection,
    storage: &ProjectStore,
    project_id: Uuid,
    relay_sdk: Option<(&str, &str)>,
) -> Result<bool, String> {
    let mut tx = conn.begin().await.map_err(|e| e.to_string())?;
    let untouched: Option<(String, String, String, bool)> = sqlx::query_as(
        "SELECT name, stack, backend, include_admin FROM projects p \
         WHERE id = $1 AND kind = 'web' AND version = 0 AND template IS NULL \
           AND NOT EXISTS (SELECT 1 FROM project_files f WHERE f.project_id = p.id) FOR UPDATE",
    )
    .bind(project_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;
    let Some((name, stack, backend, include_admin)) = untouched else { return Ok(false) };
    let template = desired_template(&stack, &backend);
    if template == ADMIN_DASHBOARD_MODULE || !save_starter(&mut tx, storage, project_id, &name, &template, include_admin, relay_sdk).await? {
        return Ok(false);
    }
    sqlx::query("UPDATE projects SET template = $2, files_version = files_version + 1, updated_at = now() WHERE id = $1")
        .bind(project_id)
        .bind(&template)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    tx.commit().await.map_err(|e| e.to_string())?;
    Ok(true)
}

async fn save_starter(
    conn: &mut PgConnection,
    storage: &ProjectStore,
    project_id: Uuid,
    name: &str,
    template: &str,
    include_admin: bool,
    relay_sdk: Option<(&str, &str)>,
) -> Result<bool, String> {
    let Some(starter) = load_scaffold(conn, template).await.map_err(|e| e.to_string())? else { return Ok(false) };
    let sdk = relay_sdk.filter(|_| template == SVELTEKIT_RELAY_STACK);
    for file in &starter.files {
        let rendered = render_file_content(&file.path, &file.content, name, sdk);
        save_bytes(conn, storage, project_id, &file.path, rendered.as_bytes()).await?;
    }
    if include_admin && ["sveltekit", SVELTEKIT_RELAY_STACK].contains(&template) {
        if let Some(admin) = load_scaffold(conn, ADMIN_DASHBOARD_MODULE).await.map_err(|e| e.to_string())? {
            for file in &admin.files {
                save_bytes(conn, storage, project_id, &file.path, file.content.as_bytes()).await?;
            }
        }
    }
    Ok(true)
}

fn project_slug(name: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "app".to_string()
    } else {
        trimmed
    }
}

pub fn render_file_content(
    path: &str,
    content: &str,
    project_name: &str,
    relay_sdk: Option<(&str, &str)>,
) -> String {
    let slug = project_slug(project_name);
    let trimmed = project_name.trim();
    let display = if trimmed.is_empty() { "App" } else { trimmed };
    let mut out = content
        .replace("{{PROJECT_NAME}}", display)
        .replace("{{PROJECT_SLUG}}", &slug);
    if let Some((sdk, sdk_version)) = relay_sdk {
        if path == "package.json" {
            let spaced = format!("\"{DEFAULT_RELAY_SDK}\": \"{DEFAULT_RELAY_SDK_VERSION}\"");
            let compact = format!("\"{DEFAULT_RELAY_SDK}\":\"{DEFAULT_RELAY_SDK_VERSION}\"");
            out = out
                .replace(&spaced, &format!("\"{sdk}\": \"{sdk_version}\""))
                .replace(&compact, &format!("\"{sdk}\":\"{sdk_version}\""));
        } else if sdk != DEFAULT_RELAY_SDK && path.ends_with(".ts") {
            out = out
                .replace(&format!("from '{DEFAULT_RELAY_SDK}'"), &format!("from '{sdk}'"))
                .replace(&format!("from \"{DEFAULT_RELAY_SDK}\""), &format!("from \"{sdk}\""));
        }
    }
    out
}

pub fn desired_template(stack: &str, backend: &str) -> String {
    if stack == "sveltekit" && backend == "relay" {
        SVELTEKIT_RELAY_STACK.to_string()
    } else {
        stack.to_string()
    }
}

/// If planning switched `projects.stack` or enabled `backend = 'relay'` before Koda wrote any build
/// (`version == 0`), replaces the untouched starter files with the requested scaffold so Koda
/// starts from the right boilerplate (including Relay client + UI components).
pub async fn reseed_if_stack_changed(
    conn: &mut PgConnection,
    storage: &ProjectStore,
    project_id: Uuid,
) -> Result<bool, String> {
    reseed_if_stack_changed_with_relay(conn, storage, project_id, None).await
}

pub async fn reseed_if_stack_changed_with_relay(
    conn: &mut PgConnection,
    storage: &ProjectStore,
    project_id: Uuid,
    relay_sdk: Option<(&str, &str)>,
) -> Result<bool, String> {
    let row: Option<(String, String, String, Option<String>, i64, bool)> = sqlx::query_as(
        "SELECT name, stack, backend, template, version, include_admin FROM projects WHERE id = $1",
    )
    .bind(project_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|e| e.to_string())?;
    let Some((name, stack, backend, template, version, include_admin)) = row else {
        return Ok(false);
    };
    let Some(current_template) = template.as_deref() else {
        return Ok(false);
    };
    let target = desired_template(&stack, &backend);
    if version > 0 || current_template == target.as_str() {
        return Ok(false);
    }
    if default_scaffold(&target).is_none() || target == ADMIN_DASHBOARD_MODULE {
        return Ok(false);
    }
    let existing: Vec<String> =
        sqlx::query_scalar("SELECT path FROM project_files WHERE project_id = $1")
            .bind(project_id)
            .fetch_all(&mut *conn)
            .await
            .map_err(|e| e.to_string())?;
    for path in existing {
        let _ = crate::files::remove_file(conn, storage, project_id, &path).await;
    }
    if !save_starter(conn, storage, project_id, &name, &target, include_admin, relay_sdk).await? {
        return Ok(false);
    }
    sqlx::query("UPDATE projects SET template = $2, include_admin = $3, updated_at = now() WHERE id = $1")
        .bind(project_id)
        .bind(&target)
        .bind(include_admin)
        .execute(&mut *conn)
        .await
        .map_err(|e| e.to_string())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sveltekit_relay_scaffold_embeds_from_disk_with_relay_client_and_ui_kit() {
        let tpl = default_scaffold(SVELTEKIT_RELAY_STACK).expect("sveltekit-relay scaffold must exist");
        validate_scaffold_files(&tpl.files).expect("sveltekit-relay scaffold must be valid");
        assert!(tpl.files.iter().any(|f| f.path == "package.json" && f.content.contains("nomi-relay")));
        assert!(tpl.files.iter().any(|f| f.path == "src/lib/nomi.ts"));
        assert!(tpl.files.iter().any(|f| f.path == "src/lib/nomi.types.ts"));
        assert!(tpl.files.iter().any(|f| f.path == "nomi/backend.json"));
        assert!(tpl.files.iter().any(|f| f.path == "src/lib/components/ui/button/index.ts"));
        assert!(tpl.files.iter().any(|f| f.path == "src/lib/components/ui/dialog/index.ts"));
        assert_eq!(desired_template("sveltekit", "relay"), "sveltekit-relay");
        assert_eq!(desired_template("sveltekit", "drizzle"), "sveltekit");
        assert_eq!(desired_template("react", "relay"), "react");

        let pkg = render_file_content(
            "package.json",
            r#"{"name":"{{PROJECT_SLUG}}","dependencies":{"nomi-relay": "^0.1.0"}}"#,
            "Acme CRM",
            Some(("@acme/relay", "^2.0.0")),
        );
        assert_eq!(pkg, r#"{"name":"acme-crm","dependencies":{"@acme/relay": "^2.0.0"}}"#);
    }

    #[test]
    fn all_default_scaffolds_include_seo_and_analytics() {
        for stack in ["sveltekit", "react", "vue", "astro"] {
            let tpl = default_scaffold(stack).expect("stack scaffold must exist");
            validate_scaffold_files(&tpl.files).expect("default scaffold must be valid");
            assert!(
                tpl.files.iter().any(|f| f.path == "package.json"),
                "{} missing package.json",
                tpl.stack
            );
            assert!(
                tpl.files
                    .iter()
                    .any(|f| f.path == "src/lib/analytics.ts" && f.content.contains("__nomiAnalytics")),
                "{} missing analytics.ts",
                tpl.stack
            );
            let has_seo = tpl.files.iter().any(|f| {
                f.content.contains("og:title")
                    && f.content.contains("og:description")
                    && f.content.contains("twitter:card")
            });
            assert!(has_seo, "{} missing SEO/OpenGraph meta tags", tpl.stack);
        }
    }

    #[test]
    fn sveltekit_base_includes_ui_utils_error_page_and_seo_routes() {
        let tpl = default_scaffold("sveltekit").unwrap();
        let pkg = tpl.files.iter().find(|f| f.path == "package.json").unwrap();
        assert!(pkg.content.contains("lucide-svelte"));
        assert!(pkg.content.contains("tailwind-merge"));
        assert!(tpl.files.iter().any(|f| f.path == "src/lib/utils.ts"));
        assert!(tpl.files.iter().any(|f| f.path == "src/routes/+error.svelte"));
        assert!(tpl.files.iter().any(|f| f.path == "src/routes/robots.txt/+server.ts"));
        assert!(tpl.files.iter().any(|f| f.path == "src/routes/sitemap.xml/+server.ts"));
    }

    #[test]
    fn admin_dashboard_module_includes_layout_guard_login_and_primitives() {
        let tpl = default_scaffold(ADMIN_DASHBOARD_MODULE).unwrap();
        validate_scaffold_files(&tpl.files).expect("admin-dashboard scaffold must be valid");
        for expected in [
            "src/routes/admin/+layout.server.ts",
            "src/routes/admin/+layout.svelte",
            "src/routes/admin/login/+page.server.ts",
            "src/routes/admin/login/+page.svelte",
            "src/routes/admin/+page.svelte",
            "src/lib/components/admin/StatCard.svelte",
            "src/lib/components/admin/DataTable.svelte",
        ] {
            assert!(
                tpl.files.iter().any(|f| f.path == expected),
                "admin-dashboard module missing {expected}"
            );
        }
    }

    #[test]
    fn rejects_invalid_or_duplicate_scaffold_paths() {
        assert!(validate_scaffold_files(&[]).is_err());
        assert!(validate_scaffold_files(&[file("../evil.txt", "x")]).is_err());
        assert!(validate_scaffold_files(&[
            file("package.json", "{}"),
            file("package.json", "{}")
        ])
        .is_err());
    }
}
