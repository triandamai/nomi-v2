import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, type BackendCall } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

function event(form?: Record<string, string>, reply: (call: BackendCall) => Response = () => json({ sections: [], can_manage: true })) {
	const api = fakeBackend(reply);
	return { api, event: fakeEvent({ form, fetch: api.fetch, locals: { accessToken: 't' } }) as never };
}

describe('configuration', () => {
	it('reads every section and shared dev Relay status', async () => {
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
		const shipyardBuilder = {
			configured: true,
			shipyard_available: true,
			url: 'https://nomi-build-runner.shipyard.test',
		};
		const { api, event: loading } = event(undefined, (call) => {
			if (call.url.endsWith('/relay/dev')) return json(devRelay);
			if (call.url.endsWith('/build_runner/shipyard')) return json(shipyardBuilder);
			return json({ sections: [], can_manage: true });
		});
		expect(await load(loading)).toEqual({
			configuration: { ok: true, data: { sections: [], can_manage: true } },
			sharedDevRelay: devRelay,
			shipyardBuilder,
		});
		expect(api.calls.map((c) => c.url)).toEqual([
			'http://api.test/api/admin/configuration',
			'http://api.test/api/admin/configuration/relay/dev',
			'http://api.test/api/admin/configuration/build_runner/shipyard',
		]);
	});

	it('saves one section’s values, an empty one going back to the environment', async () => {
		const { api, event: saving } = event({ section: 'smtp', value_host: ' mail.kopikita.id ', value_port: '587', value_password: '', value_security: 'starttls' }, () => json({ name: 'smtp', fields: [] }));
		expect(await actions.save(saving)).toMatchObject({ action: 'save', ok: true, data: { section: 'smtp' } });
		expect(api.calls[0]).toMatchObject({ method: 'PUT', url: 'http://api.test/api/admin/configuration/smtp', body: { values: { host: 'mail.kopikita.id', port: '587', password: '', security: 'starttls' } } });
	});

	it('refuses a section it doesn’t know', async () => {
		const { api, event: saving } = event({ section: '../users', value_x: '1' });
		expect(await actions.save(saving)).toMatchObject({ status: 400 });
		expect(api.calls).toEqual([]);
	});

	it('tests storage with what’s typed, and Xendit with what’s saved', async () => {
		const storage = event({ section: 'storage', value_bucket: 'nomi-files', value_secret_access_key: '' }, () => json({ success: false, message: 'bucket not found' }));
		expect(await actions.test(storage.event)).toMatchObject({ action: 'test', ok: true, data: { section: 'storage', success: false, message: 'bucket not found' } });
		expect(storage.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/configuration/storage/test', body: { values: { bucket: 'nomi-files', secret_access_key: '' } } });

		const hosting = event({ section: 'hosting', value_cf_account_id: 'cf-acc-1', value_cf_api_token: '' }, () =>
			json({ success: true, message: 'Connected to nomi-apps-prod' }),
		);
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

		const xendit = event({ section: 'xendit' }, () => json({ success: true, message: 'ok' }));
		expect(await actions.test(xendit.event)).toMatchObject({ data: { section: 'xendit', success: true } });
		expect(xendit.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/payment/xendit/test' });
		const doku = event({ section: 'doku' }, () => json({ success: false, message: 'Invalid client id' }));
		expect(await actions.test(doku.event)).toMatchObject({ data: { section: 'doku', success: false } });
		expect(doku.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/payment/doku/test' });

		const other = event({ section: 'smtp' });
		expect(await actions.test(other.event)).toMatchObject({ status: 400 });
	});

	it('provisions the shared dev Relay on Shipyard', async () => {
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
		const { api, event: provisioning } = event(undefined, () => json(status, 202));
		expect(await actions.provisionRelayDev(provisioning)).toMatchObject({
			action: 'provisionRelayDev',
			ok: true,
			data: { section: 'relay', status },
		});
		expect(api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/configuration/relay/dev/provision' });
	});

	it('provisions the managed Shipyard build runner container', async () => {
		const status = {
			configured: true,
			shipyard_available: true,
			url: 'https://nomi-build-runner.shipyard.test',
		};
		const { api, event: provisioning } = event(undefined, () => json(status, 200));
		expect(await actions.provisionShipyardBuilder(provisioning)).toMatchObject({
			action: 'provisionShipyardBuilder',
			ok: true,
			data: { section: 'build_runner', status },
		});
		expect(api.calls[0]).toMatchObject({
			method: 'POST',
			url: 'http://api.test/api/admin/configuration/build_runner/shipyard/provision',
		});
	});
});
