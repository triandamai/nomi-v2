import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown, type BackendCall } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

const sampleConfig = {
	can_manage: true,
	sections: [
		{ name: 'smtp', fields: [{ name: 'host', env: 'SMTP_HOST', kind: 'text', value: null, set: false, source: 'none' }] },
		{ name: 'storage', fields: [{ name: 'bucket', env: 'S3_BUCKET', kind: 'text', value: null, set: false, source: 'none' }] },
		{ name: 'hosting', fields: [] },
		{ name: 'xendit', fields: [] },
		{ name: 'doku', fields: [] },
		{ name: 'relay', fields: [{ name: 'cli_version', env: 'RELAY_CLI_VERSION', kind: 'text', value: null, set: false, source: 'none' }] },
		{ name: 'build_runner', fields: [] },
	],
};

function eventFor(
	sectionParam: string,
	options: {
		url?: string;
		form?: Record<string, string>;
		reply?: (call: BackendCall) => Response;
	} = {},
) {
	const api = fakeBackend(options.reply ?? (() => json(sampleConfig)));
	return {
		api,
		event: fakeEvent({
			url: options.url ?? `http://localhost/admin/configuration/${sectionParam}`,
			params: { section: sectionParam },
			form: options.form,
			fetch: api.fetch,
			locals: { accessToken: 't' },
		}) as never,
	};
}

describe('configuration section page', () => {
	it('loads a standard section without fetching relay or build runner status', async () => {
		const { api, event } = eventFor('smtp');
		const loaded = await load(event);
		expect(loaded).toEqual({
			title: 'Email',
			sectionName: 'smtp',
			configuration: { ok: true, data: sampleConfig },
			section: sampleConfig.sections[0],
			sections: ['smtp', 'storage', 'hosting', 'xendit', 'doku', 'relay', 'build_runner'],
			canManage: true,
			sharedDevRelay: null,
			shipyardBuilder: null,
		});
		expect(api.calls.map((c) => c.url)).toEqual(['http://api.test/api/admin/configuration']);
	});

	it('loads shared dev Relay status only for the relay section', async () => {
		const devRelay = {
			shipyard_configured: true,
			images_configured: true,
			can_provision: true,
			state: 'not_provisioned',
			url: null,
			version: null,
			shipyard_org: 'nomi-platform',
			shipyard_app: 'nomi-dev-relay',
			step: null,
			error: null,
			updated_at: null,
		};
		const { api, event } = eventFor('relay', {
			reply: (call) => (call.url.endsWith('/relay/dev') ? json(devRelay) : json(sampleConfig)),
		});
		const loaded = await load(event);
		expect(loaded).toMatchObject({
			title: 'Relay',
			sectionName: 'relay',
			sharedDevRelay: devRelay,
			shipyardBuilder: null,
		});
		expect(api.calls.map((c) => c.url)).toEqual([
			'http://api.test/api/admin/configuration',
			'http://api.test/api/admin/configuration/relay/dev',
		]);
	});

	it('loads Shipyard builder status only for the build-runner section', async () => {
		const shipyardBuilder = {
			configured: true,
			shipyard_available: true,
			url: 'https://nomi-build-runner.shipyard.test',
		};
		const { api, event } = eventFor('build-runner', {
			reply: (call) => (call.url.endsWith('/build_runner/shipyard') ? json(shipyardBuilder) : json(sampleConfig)),
		});
		const loaded = await load(event);
		expect(loaded).toMatchObject({
			title: 'App build runner',
			sectionName: 'build_runner',
			sharedDevRelay: null,
			shipyardBuilder,
		});
		expect(api.calls.map((c) => c.url)).toEqual([
			'http://api.test/api/admin/configuration',
			'http://api.test/api/admin/configuration/build_runner/shipyard',
		]);
	});

	it('redirects underscore slugs to canonical kebab-case before calling backend', async () => {
		const { api, event } = eventFor('build_runner', {
			url: 'http://localhost/admin/configuration/build_runner?tab=1',
		});
		expect(await thrown(() => load(event))).toMatchObject({
			status: 307,
			location: '/admin/configuration/build-runner?tab=1',
		});
		expect(api.calls).toEqual([]);
	});

	it('returns 404 on invalid slugs or unknown sections', async () => {
		const bad = eventFor('../users');
		expect(await thrown(() => load(bad.event))).toMatchObject({ status: 404 });
		expect(bad.api.calls).toEqual([]);

		const upper = eventFor('SMTP');
		expect(await thrown(() => load(upper.event))).toMatchObject({ status: 404 });
		expect(upper.api.calls).toEqual([]);

		const missing = eventFor('nonexistent');
		expect(await thrown(() => load(missing.event))).toMatchObject({ status: 404 });
	});

	it('throws 403 when forbidden and returns degraded state on backend failure', async () => {
		const forbidden = eventFor('smtp', { reply: () => json({ error: 'forbidden' }, 403) });
		expect(await thrown(() => load(forbidden.event))).toMatchObject({ status: 403 });

		const broken = eventFor('smtp', { reply: () => json({ error: 'unavailable' }, 503) });
		expect(await load(broken.event)).toEqual({
			title: 'Email',
			sectionName: 'smtp',
			configuration: { ok: false, problem: { status: 503, message: 'unavailable', code: 'unavailable' } },
			section: null,
			sections: [],
			canManage: false,
			sharedDevRelay: null,
			shipyardBuilder: null,
		});
	});

	it('saves one section’s values, an empty one going back to the environment', async () => {
		const { api, event: saving } = eventFor('smtp', {
			form: { section: 'smtp', value_host: ' mail.kopikita.id ', value_port: '587', value_password: '', value_security: 'starttls' },
			reply: () => json({ name: 'smtp', fields: [] }),
		});
		expect(await actions.save(saving)).toMatchObject({ action: 'save', ok: true, data: { section: 'smtp' } });
		expect(api.calls[0]).toMatchObject({
			method: 'PUT',
			url: 'http://api.test/api/admin/configuration/smtp',
			body: { values: { host: 'mail.kopikita.id', port: '587', password: '', security: 'starttls' } },
		});
	});

	it('defaults section from route param and refuses invalid or mismatched sections', async () => {
		const omitted = eventFor('build-runner', {
			form: { value_timeout_secs: '300' },
			reply: () => json({ name: 'build_runner', fields: [] }),
		});
		expect(await actions.save(omitted.event)).toMatchObject({ action: 'save', ok: true, data: { section: 'build_runner' } });
		expect(omitted.api.calls[0]).toMatchObject({
			method: 'PUT',
			url: 'http://api.test/api/admin/configuration/build_runner',
			body: { values: { timeout_secs: '300' } },
		});

		const mismatched = eventFor('smtp', { form: { section: 'relay', value_x: '1' } });
		expect(await actions.save(mismatched.event)).toMatchObject({ status: 400 });
		expect(mismatched.api.calls).toEqual([]);

		const invalid = eventFor('../users', { form: { section: '../users', value_x: '1' } });
		expect(await actions.save(invalid.event)).toMatchObject({ status: 400 });
		expect(invalid.api.calls).toEqual([]);
	});

	it('tests storage and hosting with what’s typed, and Xendit/DOKU with what’s saved', async () => {
		const storage = eventFor('storage', {
			form: { section: 'storage', value_bucket: 'nomi-files', value_secret_access_key: '' },
			reply: () => json({ success: false, message: 'bucket not found' }),
		});
		expect(await actions.test(storage.event)).toMatchObject({ action: 'test', ok: true, data: { section: 'storage', success: false, message: 'bucket not found' } });
		expect(storage.api.calls[0]).toMatchObject({
			method: 'POST',
			url: 'http://api.test/api/admin/configuration/storage/test',
			body: { values: { bucket: 'nomi-files', secret_access_key: '' } },
		});

		const hosting = eventFor('hosting', {
			form: { section: 'hosting', value_cf_account_id: 'cf-acc-1', value_cf_api_token: '' },
			reply: () => json({ success: true, message: 'Connected to nomi-apps-prod' }),
		});
		expect(await actions.test(hosting.event)).toMatchObject({
			action: 'test',
			ok: true,
			data: { section: 'hosting', success: true, message: 'Connected to nomi-apps-prod' },
		});
		expect(hosting.api.calls[0]).toMatchObject({
			method: 'POST',
			url: 'http://api.test/api/admin/configuration/hosting/test',
			body: { values: { cf_account_id: 'cf-acc-1', cf_api_token: '' } },
		});

		const sandbox = eventFor('sandbox', {
			form: { section: 'sandbox', value_provider: 'fly', value_fly_api_token: '' },
			reply: () => json({ success: false, message: 'refused', provider: 'fly', step: 'create', reason: 'refused' }),
		});
		expect(await actions.test(sandbox.event)).toMatchObject({ action: 'test', ok: true, data: { section: 'sandbox', success: false, step: 'create', reason: 'refused' } });
		expect(sandbox.api.calls[0]).toMatchObject({
			method: 'POST',
			url: 'http://api.test/api/admin/configuration/sandbox/test',
			body: { values: { provider: 'fly', fly_api_token: '' } },
		});

		const xendit = eventFor('xendit', { form: { section: 'xendit' }, reply: () => json({ success: true, message: 'ok' }) });
		expect(await actions.test(xendit.event)).toMatchObject({ data: { section: 'xendit', success: true } });
		expect(xendit.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/payment/xendit/test' });

		const doku = eventFor('doku', { form: { section: 'doku' }, reply: () => json({ success: false, message: 'Invalid client id' }) });
		expect(await actions.test(doku.event)).toMatchObject({ data: { section: 'doku', success: false } });
		expect(doku.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/payment/doku/test' });

		const other = eventFor('smtp', { form: { section: 'smtp' } });
		expect(await actions.test(other.event)).toMatchObject({ status: 400 });
	});

	it('provisions the shared dev Relay only on the relay route', async () => {
		const status = {
			shipyard_configured: true,
			images_configured: true,
			can_provision: true,
			state: 'creating',
			url: null,
			version: '0.1.5',
			shipyard_org: 'nomi-platform',
			shipyard_app: 'nomi-dev-relay',
			step: 'preparing the backend app',
			error: null,
			updated_at: null,
		};
		const { api, event: provisioning } = eventFor('relay', { reply: () => json(status, 202) });
		expect(await actions.provisionRelayDev(provisioning)).toMatchObject({
			action: 'provisionRelayDev',
			ok: true,
			data: { section: 'relay', status },
		});
		expect(api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/configuration/relay/dev/provision' });

		const wrongRoute = eventFor('smtp');
		expect(await actions.provisionRelayDev(wrongRoute.event)).toMatchObject({ status: 400 });
		expect(wrongRoute.api.calls).toEqual([]);
	});

	it('provisions the managed Shipyard build runner only on the build-runner route', async () => {
		const status = {
			configured: true,
			shipyard_available: true,
			url: 'https://nomi-build-runner.shipyard.test',
		};
		const { api, event: provisioning } = eventFor('build-runner', { reply: () => json(status, 200) });
		expect(await actions.provisionShipyardBuilder(provisioning)).toMatchObject({
			action: 'provisionShipyardBuilder',
			ok: true,
			data: { section: 'build_runner', status },
		});
		expect(api.calls[0]).toMatchObject({
			method: 'POST',
			url: 'http://api.test/api/admin/configuration/build_runner/shipyard/provision',
		});

		const wrongRoute = eventFor('relay');
		expect(await actions.provisionShipyardBuilder(wrongRoute.event)).toMatchObject({ status: 400 });
		expect(wrongRoute.api.calls).toEqual([]);
	});

	it('loads and saves the auth-access section', async () => {
		const authAccessConfig = {
			can_manage: true,
			sections: [
				{
					name: 'auth_access',
					fields: [
						{ name: 'disable_registration', env: 'AUTH_DISABLE_REGISTRATION', kind: 'choice', choices: ['off', 'on'], value: 'off', set: false, source: 'none' },
						{ name: 'disable_login', env: 'AUTH_DISABLE_LOGIN', kind: 'choice', choices: ['off', 'on'], value: 'off', set: false, source: 'none' },
						{ name: 'allowed_domains', env: 'AUTH_ALLOWED_DOMAINS', kind: 'text', value: 'nomi.build', set: true, source: 'saved' },
					],
				},
			],
		};
		const loading = eventFor('auth-access', { reply: () => json(authAccessConfig) });
		expect(await load(loading.event)).toMatchObject({
			title: 'Sign-in & registration access',
			sectionName: 'auth_access',
			section: authAccessConfig.sections[0],
			canManage: true,
		});

		const saving = eventFor('auth-access', {
			form: {
				section: 'auth_access',
				value_disable_registration: 'on',
				value_disable_login: 'on',
				value_allowed_domains: 'nomi.build',
			},
			reply: () => json(authAccessConfig.sections[0]),
		});
		expect(await actions.save(saving.event)).toMatchObject({ action: 'save', ok: true, data: { section: 'auth_access' } });
		expect(saving.api.calls[0]).toMatchObject({
			method: 'PUT',
			url: 'http://api.test/api/admin/configuration/auth_access',
			body: {
				values: {
					disable_registration: 'on',
					disable_login: 'on',
					allowed_domains: 'nomi.build',
				},
			},
		});
	});

	describe('app databases', () => {
		const sumopod = { can_manage: true, sections: [{ name: 'sumopod', fields: [] }] };
		const project = '6d3c5a52-9f0c-4b52-8f0e-0f7f6f1c2a11';
		const database = {
			project_id: project,
			project_name: 'Warung',
			environment: 'production',
			resource: 'warung-prod',
			created_at: '2026-12-01T00:00:00Z',
			checked_at: '2026-12-02T00:00:00Z',
		};
		const reply = (call: BackendCall) =>
			call.url.endsWith('/api/admin/databases')
				? json({ databases: [database] })
				: call.url.endsWith('/api/admin/projects')
					? json({ projects: [{ id: project, name: 'Warung', owner_email: 'a@b.test' }] })
					: json(sumopod);

		it('loads the registered databases and the projects to pick from, only on the Sumopod section', async () => {
			const { event } = eventFor('sumopod', { reply });
			expect(await load(event)).toMatchObject({
				sectionName: 'sumopod',
				appDatabases: { ok: true, data: [database] },
				databaseProjects: [{ id: project, name: 'Warung', owner: 'a@b.test' }],
			});
		});

		it('still loads for someone who can not see the projects area', async () => {
			const { event } = eventFor('sumopod', {
				reply: (call) => (call.url.endsWith('/api/admin/projects') ? json({ error: 'no' }, 403) : reply(call)),
			});
			expect(await load(event)).toMatchObject({ appDatabases: { ok: true }, databaseProjects: null });
		});

		it('registers a database for one app and never sends the addresses back to the page', async () => {
			const pooler = 'postgres://app:hidden@db.test:6543/warung';
			const direct = 'postgres://app:hidden@db.test:5432/warung';
			const { api, event } = eventFor('sumopod', {
				form: { project_id: project, environment: 'production', resource: ' warung-prod ', pooler_url: pooler, direct_url: direct },
				reply: () => json(database),
			});
			const done = await actions.registerDatabase(event);
			expect(done).toEqual({ action: 'registerDatabase', ok: true, data: { section: 'sumopod', project: 'Warung' } });
			expect(api.calls[0]).toMatchObject({
				method: 'PUT',
				url: `http://api.test/api/admin/projects/${project}/databases/production`,
				body: { resource: 'warung-prod', pooler_url: pooler, direct_url: direct },
			});
			expect(JSON.stringify(done)).not.toContain('hidden');
		});

		it('asks for what is missing before calling the backend', async () => {
			const { api, event } = eventFor('sumopod', { form: { project_id: project, environment: 'production', resource: '', pooler_url: '', direct_url: '' } });
			expect(await actions.registerDatabase(event)).toMatchObject({ status: 400, data: { action: 'registerDatabase', section: 'sumopod' } });
			const badProject = eventFor('sumopod', { form: { project_id: '../users', environment: 'production', resource: 'a', pooler_url: 'b', direct_url: 'c' } });
			expect(await actions.registerDatabase(badProject.event)).toMatchObject({ status: 400 });
			expect([...api.calls, ...badProject.api.calls]).toEqual([]);
		});

		it('forgets a database, and only on the Sumopod section', async () => {
			const { api, event } = eventFor('sumopod', { form: { project_id: project, environment: 'production' }, reply: () => new Response(null, { status: 204 }) });
			expect(await actions.forgetDatabase(event)).toMatchObject({ action: 'forgetDatabase', ok: true, data: { section: 'sumopod' } });
			expect(api.calls[0]).toMatchObject({ method: 'DELETE', url: `http://api.test/api/admin/projects/${project}/databases/production` });

			const wrong = eventFor('relay', { form: { project_id: project, environment: 'production' } });
			expect(await actions.forgetDatabase(wrong.event)).toMatchObject({ status: 400 });
			expect(wrong.api.calls).toEqual([]);
		});
	});

	describe('app operations', () => {
		const hosting = { can_manage: true, sections: [{ name: 'hosting', fields: [] }] };
		const operations = {
			limits: { max_apps: 90, publishes_per_day: 50 },
			cloud_run_apps: 3,
			publishes: { running: 1, succeeded_today: 4, failed_today: 1, minutes_this_month: 77 },
			workspace_minutes_this_month: 1200,
			cleanups: [],
			databases_to_delete: [],
		};
		const project = '6d3c5a52-9f0c-4b52-8f0e-0f7f6f1c2a11';

		it('loads how publishing is doing, only on the hosting section', async () => {
			const { event } = eventFor('hosting', { reply: (call) => (call.url.endsWith('/app-operations') ? json(operations) : json(hosting)) });
			expect(await load(event)).toMatchObject({ sectionName: 'hosting', appOperations: { ok: true, data: operations } });
		});

		it('records that a deleted project’s databases are gone, only on the hosting section', async () => {
			const { api, event } = eventFor('hosting', { form: { project_id: project }, reply: () => new Response(null, { status: 204 }) });
			expect(await actions.databasesDeleted(event)).toMatchObject({ action: 'databasesDeleted', ok: true, data: { section: 'hosting' } });
			expect(api.calls[0]).toMatchObject({ method: 'DELETE', url: `http://api.test/api/admin/app-operations/databases/${project}` });

			for (const wrong of [eventFor('relay', { form: { project_id: project } }), eventFor('hosting', { form: { project_id: '../x' } })]) {
				expect(await actions.databasesDeleted(wrong.event)).toMatchObject({ status: 400 });
				expect(wrong.api.calls).toEqual([]);
			}
		});
	});
});
