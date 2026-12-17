import { describe, expect, it } from 'vitest';
import { CLIENT_CHUNK_GROUPS, clientChunkGroup, clientChunking } from '../../vite-plugins/client-chunking';

describe('clientChunkGroup', () => {
	it('keeps Svelte and Paraglide runtimes in dedicated runtime chunks', () => {
		expect(clientChunkGroup('/app/frontend-new/node_modules/svelte/src/internal/client/index.js')).toBe('svelte');
		expect(clientChunkGroup('/app/frontend-new/src/lib/paraglide/runtime.js')).toBe('i18n-runtime');
		expect(clientChunkGroup('/app/frontend-new/src/lib/paraglide/registry.js')).toBe('i18n-runtime');
	});

	it('isolates admin and project Paraglide message modules from general messages', () => {
		expect(clientChunkGroup('/app/frontend-new/src/lib/paraglide/messages/admin_title.js')).toBe('i18n-admin');
		expect(clientChunkGroup('/app/frontend-new/src/lib/paraglide/messages/admin_page_public_storage.js')).toBe('i18n-admin');
		expect(clientChunkGroup('C:\\app\\frontend-new\\src\\lib\\paraglide\\messages\\admin_nav.js')).toBe('i18n-admin');
		expect(clientChunkGroup('/app/frontend-new/src/lib/paraglide/messages/projects_url_copied.js')).toBe('i18n-projects');
		expect(clientChunkGroup('/app/frontend-new/src/lib/paraglide/messages/studio_zoom_out.js')).toBe('i18n-projects');
		expect(clientChunkGroup('/app/frontend-new/src/lib/paraglide/messages/app_name.js')).toBe('i18n');
	});

	it('excludes Paraglide _index.js barrel so non-admin routes never pull in admin strings', () => {
		expect(clientChunkGroup('/app/frontend-new/src/lib/paraglide/messages/_index.js')).toBeNull();
		expect(clientChunkGroup('/app/frontend-new/src/lib/paraglide/messages.js')).toBeNull();
	});

	it('groups @lucide/svelte icon modules into a shared icons chunk', () => {
		expect(clientChunkGroup('/app/frontend-new/node_modules/@lucide/svelte/dist/icons/hard-drive.svelte')).toBe('icons');
		expect(clientChunkGroup('/app/frontend-new/node_modules/@lucide/svelte/dist/Icon.svelte')).toBe('icons');
	});

	it('leaves server modules, routes, app code, and stylesheets to route-level splitting', () => {
		expect(clientChunkGroup('/app/frontend-new/src/lib/paraglide/server.js')).toBeNull();
		expect(clientChunkGroup('/app/frontend-new/src/routes/admin/+layout.svelte')).toBeNull();
		expect(clientChunkGroup('/app/frontend-new/src/lib/ds/admin/AdminNav.svelte')).toBeNull();
		expect(clientChunkGroup('/app/frontend-new/node_modules/@lucide/svelte/dist/style.css')).toBeNull();
	});
});

describe('clientChunking plugin', () => {
	it('configures Rolldown codeSplitting only for client production builds', () => {
		const plugin = clientChunking();
		const hook = typeof plugin.configEnvironment === 'function' ? plugin.configEnvironment : plugin.configEnvironment?.handler;
		expect(hook).toBeTypeOf('function');

		const clientBuild = hook!.call({} as never, 'client', {}, { command: 'build', mode: 'production' });
		expect(clientBuild).toEqual({
			build: {
				rolldownOptions: {
					output: {
						codeSplitting: {
							groups: CLIENT_CHUNK_GROUPS,
						},
					},
				},
			},
		});

		expect(hook!.call({} as never, 'ssr', {}, { command: 'build', mode: 'production' })).toBeUndefined();
		expect(hook!.call({} as never, 'client', {}, { command: 'serve', mode: 'development' })).toBeUndefined();
	});

	it('prioritizes shared runtimes above leaf groups and only splits cross-route shared leaves', () => {
		const byName = new Map(CLIENT_CHUNK_GROUPS.map((g) => [g.name, g]));
		expect(byName.get('svelte')!.priority).toBeGreaterThan(byName.get('icons')!.priority);
		expect(byName.get('i18n-runtime')!.priority).toBeGreaterThan(byName.get('i18n-admin')!.priority);
		expect(byName.get('i18n-admin')!.priority).toBeGreaterThan(byName.get('i18n')!.priority);
		for (const leaf of ['i18n-admin', 'i18n-projects', 'i18n', 'icons']) {
			expect(byName.get(leaf)!.minShareCount).toBe(2);
		}
		for (const group of CLIENT_CHUNK_GROUPS) {
			expect('includeDependenciesRecursively' in group).toBe(false);
		}
	});
});
