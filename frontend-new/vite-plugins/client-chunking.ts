import type { Plugin } from 'vite';

// Paraglide compiles each message into its own ~150B module in production and @lucide/svelte ships
// one ~300B module per icon. Without grouping, Rolldown emits hundreds of tiny shared chunks
// (over 100 for the admin layout alone), creating large Link preload headers and concurrent module
// fetch bursts where a single dropped request rejects the route's dynamic import.
//
// Excluding Paraglide's barrel (`_index.js`) keeps unused messages tree-shaken and prevents
// non-admin routes from pulling in admin strings. Setting `minShareCount: 2` on leaf groups keeps
// route-private messages and icons inlined in their own route while collapsing cross-route shared
// leaves into a handful of cacheable chunks.

export type ClientChunkGroup = {
	name: string;
	priority: number;
	minShareCount?: number;
	test: (id: string) => boolean;
};

const PROJECT_MESSAGE_PREFIX = /^(?:projects|studio|phone|workspace|database|files|gen|code|domain|pb)_/;

function normalizeId(id: string): string {
	return id.split('?')[0].replaceAll('\\', '/');
}

export function clientChunkGroup(id: string): string | null {
	const file = normalizeId(id);
	if (file.endsWith('.css')) return null;
	if (file.includes('/node_modules/svelte/')) return 'svelte';
	if (/\/src\/lib\/paraglide\/(?:runtime|registry)\.js$/.test(file)) return 'i18n-runtime';

	const msgMatch = file.match(/\/src\/lib\/paraglide\/messages\/([^/]+)\.js$/);
	if (msgMatch) {
		const name = msgMatch[1];
		if (name === '_index') return null;
		if (name.startsWith('admin_')) return 'i18n-admin';
		if (PROJECT_MESSAGE_PREFIX.test(name)) return 'i18n-projects';
		return 'i18n';
	}

	if (file.includes('/node_modules/@lucide/svelte/')) return 'icons';
	return null;
}

export const CLIENT_CHUNK_GROUPS: ClientChunkGroup[] = [
	{ name: 'svelte', priority: 30, test: (id) => clientChunkGroup(id) === 'svelte' },
	{ name: 'i18n-runtime', priority: 30, test: (id) => clientChunkGroup(id) === 'i18n-runtime' },
	{ name: 'i18n-admin', priority: 20, minShareCount: 2, test: (id) => clientChunkGroup(id) === 'i18n-admin' },
	{ name: 'i18n-projects', priority: 15, minShareCount: 2, test: (id) => clientChunkGroup(id) === 'i18n-projects' },
	{ name: 'i18n', priority: 10, minShareCount: 2, test: (id) => clientChunkGroup(id) === 'i18n' },
	{ name: 'icons', priority: 10, minShareCount: 2, test: (id) => clientChunkGroup(id) === 'icons' },
];

export function clientChunking(): Plugin {
	return {
		name: 'client-chunking',
		configEnvironment(name, _config, env) {
			if (name !== 'client' || env.command !== 'build') return;
			return {
				build: {
					rolldownOptions: {
						output: {
							codeSplitting: {
								groups: CLIENT_CHUNK_GROUPS,
							},
						},
					},
				},
			};
		},
	};
}
