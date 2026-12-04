import tailwindcss from '@tailwindcss/vite';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vitest/config';

export default defineConfig({
	plugins: [tailwindcss(), sveltekit()],
	// The design-system files live in ../frontend-new; they must share this app's single copy of
	// Svelte and the icon set, never the web app's.
	resolve: { dedupe: ['svelte', '@lucide/svelte'] },
	server: { fs: { allow: ['..'] } },
	test: { include: ['src/**/*.test.ts'], environment: 'node' },
});
