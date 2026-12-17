import tailwindcss from '@tailwindcss/vite';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vitest/config';

export default defineConfig({
	build: {
		rolldownOptions: {
			checks: { pluginTimings: false },
		},
	},
	plugins: [
		{
			name: 'strip-bare-devalue-import',
			generateBundle(_options, bundle) {
				for (const item of Object.values(bundle)) {
					if (item.type === 'chunk' && item.code.includes('devalue')) {
						item.code = item.code.replace(/^[ \t]*import\s+["']devalue["'];?\r?\n?/gm, '');
					}
				}
			},
		},
		tailwindcss(),
		sveltekit(),
	],
	// The design-system files live in ../frontend-new; they must share this app's single copy of
	// Svelte and the icon set, never the web app's.
	resolve: { dedupe: ['svelte', '@lucide/svelte'] },
	server: { fs: { allow: ['..'] } },
	test: { include: ['src/**/*.test.ts'], environment: 'node' },
});
