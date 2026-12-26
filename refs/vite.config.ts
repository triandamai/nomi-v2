import { fileURLToPath } from 'node:url';
import tailwindcss from '@tailwindcss/vite';
import { sveltekit } from '@sveltejs/kit/vite';
import type { Plugin } from 'vite';
import { defineConfig } from 'vitest/config';

const forWorker: Plugin = {
	name: 'refs-worker',
	config: () => ({
		resolve: { alias: [{ find: /^\.\/platform(\.ts)?$/, replacement: fileURLToPath(new URL('src/server/platform.worker.ts', import.meta.url)) }] },
		build: { rolldownOptions: { external: [/\.wasm\?module$/, 'cloudflare:workers'] } },
	}),
};

export default defineConfig({
	plugins: [tailwindcss(), sveltekit(), process.env.DEPLOY_TARGET === 'cloudflare' && forWorker],
	resolve: { dedupe: ['svelte', '@lucide/svelte', 'open-bot-avatar'] },
	server: { fs: { allow: ['..'] } },
	test: { include: ['src/**/*.test.ts', 'scripts/**/*.test.ts'], environment: 'node' },
});
