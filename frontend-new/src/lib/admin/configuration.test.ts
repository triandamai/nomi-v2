import { describe, expect, it } from 'vitest';
import type { ConfigField } from './api';
import {
	SANDBOX_PROVIDERS,
	BUILD_RUNNER_KINDS,
	CONFIG_GROUP_KEYS,
	DEFAULT_AUTH_ALLOWED_DOMAINS,
	HOSTING_PROVIDERS,
	isHostingProvider,
	SECTION_NAME,
	TESTABLE,
	sandboxTestNotice,
	authAccessToggleOn,
	buildRunnerEnabled,
	buildRunnerLabel,
	computeBuildRunnerOrder,
	fieldLabel,
	formatAllowedDomains,
	groupConfigSections,
	groupLabel,
	hostingProviderLabel,
	partitionHostingFields,
	partitionSandboxFields,
	parseAllowedDomains,
	sandboxFieldsMissing,
	sandboxProviderEnabled,
	sandboxProviderLabel,
	sectionHref,
	sectionLabel,
	sectionNameFromSlug,
	sectionSlug,
	summarizeSection,
} from './configuration';

const field = (name: string, overrides: Partial<ConfigField> = {}): ConfigField => ({
	name,
	env: null,
	kind: 'text',
	value: null,
	set: false,
	source: 'none',
	...overrides,
});

describe('configuration labels', () => {
	it('names each section and field in the person’s language', () => {
		expect(sectionLabel('smtp')).toEqual({ title: 'Email', description: 'The server Nomi sends codes, invites and notices through.' });
		expect(fieldLabel('sandbox', 'idle_stop_secs')).toBe('Stop when idle for (seconds)');
	});

	it('names the sandbox provider switch and each provider’s fields', () => {
		expect(fieldLabel('sandbox', 'provider')).toBe('Provider');
		expect(fieldLabel('sandbox', 'boat_enabled')).toBe('boat.dev enabled');
		expect(fieldLabel('sandbox', 'fly_enabled')).toBe('Fly.io Sprites enabled');
		expect(fieldLabel('sandbox', 'api_key')).toBe('boat.dev key');
		expect(fieldLabel('sandbox', 'fly_api_token')).toBe('Fly.io Sprites token');
		expect(sandboxProviderLabel('boat')).toBe('boat.dev');
		expect(sandboxProviderLabel('fly')).toBe('Fly.io');
		expect(SANDBOX_PROVIDERS).toEqual(['boat', 'fly']);
	});

	it('names the no-login demo’s switch, budget and clean-up', () => {
		expect(sectionLabel('playground').title).toBe('No-login demo');
		expect(fieldLabel('playground', 'enabled')).toBe('Let new visitors start');
		expect(fieldLabel('playground', 'token_budget')).toBe('Shared token budget');
		expect(fieldLabel('playground', 'sessions_per_address')).toBe('Demos per network per day');
		expect(fieldLabel('playground', 'keep_days')).toBe('Delete demo projects after (days)');
	});

	it('shows a section or field the backend adds later by its own name', () => {
		expect(sectionLabel('billing_v2')).toEqual({ title: 'Billing v2', description: undefined });
		expect(fieldLabel('smtp', 'retry_after_secs')).toBe('Retry after secs');
	});
});

describe('sandbox configuration helpers', () => {
	it('partitions sandbox fields into global controls, providers, and shared settings', () => {
		const fields = [
			field('enabled', { kind: 'choice', choices: ['off', 'on'] }),
			field('provider', { kind: 'choice', choices: ['boat', 'fly'] }),
			field('boat_enabled', { kind: 'choice', choices: ['off', 'on'] }),
			field('api_base', { env: 'BOAT_API_BASE' }),
			field('api_key', { kind: 'secret', env: 'BOAT_API_KEY' }),
			field('fly_enabled', { kind: 'choice', choices: ['off', 'on'] }),
			field('fly_api_base', { env: 'FLY_SPRITES_API_BASE' }),
			field('fly_api_token', { kind: 'secret', env: 'FLY_SPRITES_API_TOKEN' }),
			field('fly_image'),
			field('size', { kind: 'choice', choices: ['small', 'default', 'large'] }),
			field('idle_stop_secs', { kind: 'number' }),
		];
		const partitioned = partitionSandboxFields(fields);
		expect(partitioned.enabled?.name).toBe('enabled');
		expect(partitioned.provider?.name).toBe('provider');
		expect(partitioned.providers.map((p) => p.spec.id)).toEqual(['boat', 'fly']);
		expect(partitioned.providers[0].fields.map((f) => f.name)).toEqual(['api_base', 'api_key']);
		expect(partitioned.providers[1].fields.map((f) => f.name)).toEqual(['fly_api_base', 'fly_api_token', 'fly_image']);
		expect(partitioned.shared.map((f) => f.name)).toEqual(['size', 'idle_stop_secs']);
	});

	it('reads saved per-provider on/off state and falls back to whether credentials are set', () => {
		const map = new Map<string, ConfigField>([
			['boat_enabled', field('boat_enabled', { source: 'saved', value: 'off', set: true })],
			['api_key', field('api_key', { kind: 'secret', source: 'saved', set: true })],
			['fly_enabled', field('fly_enabled', { source: 'none', value: null, set: false })],
			['fly_api_token', field('fly_api_token', { kind: 'secret', source: 'saved', set: true })],
		]);
		expect(sandboxProviderEnabled(map, 'boat')).toBe(false);
		expect(sandboxProviderEnabled(map, 'fly')).toBe(true);

		map.set('fly_api_token', field('fly_api_token', { kind: 'secret', source: 'none', set: false }));
		expect(sandboxProviderEnabled(map, 'fly')).toBe(false);
		map.set('fly_api_token', field('fly_api_token', { kind: 'secret', source: 'saved', set: true }));
		map.set('fly_enabled', field('fly_enabled', { source: 'saved', value: 'off', set: true }));
		expect(sandboxProviderEnabled(map, 'fly')).toBe(false);
	});
});

describe('sandbox provider setup', () => {
	const mapOf = (...fields: ConfigField[]) => new Map(fields.map((item) => [item.name, item]));

	it('keeps the sites Sprites may reach with the other Fly.io fields', () => {
		const partitioned = partitionSandboxFields([field('fly_api_token', { kind: 'secret' }), field('fly_egress_domains'), field('size')]);
		expect(partitioned.providers.find((p) => p.spec.id === 'fly')!.fields.map((f) => f.name)).toEqual(['fly_api_token', 'fly_egress_domains']);
		expect(partitioned.shared.map((f) => f.name)).toEqual(['size']);
		expect(fieldLabel('sandbox', 'fly_egress_domains')).toBe('Sites Sprites can reach (required)');
	});

	it('names what a provider still needs before it can start a sandbox', () => {
		const token = field('fly_api_token', { kind: 'secret', source: 'saved', set: true });
		const empty = field('fly_egress_domains');
		expect(sandboxFieldsMissing(mapOf(field('fly_api_token', { kind: 'secret' }), empty), 'fly')).toEqual(['fly_api_token', 'fly_egress_domains']);
		expect(sandboxFieldsMissing(mapOf(token, empty), 'fly')).toEqual(['fly_egress_domains']);
		expect(sandboxFieldsMissing(mapOf(token, field('fly_egress_domains', { source: 'saved', value: 'registry.npmjs.org', set: true })), 'fly')).toEqual([]);
	});

	it('does not ask for a field this backend does not have', () => {
		expect(sandboxFieldsMissing(mapOf(field('fly_api_token', { kind: 'secret', set: true })), 'fly')).toEqual([]);
	});
});

describe('sandboxTestNotice', () => {
	const failed = { success: false, message: '', provider: 'fly' as const };

	it('names the empty fields when the provider is not set up', () => {
		const notice = sandboxTestNotice({ ...failed, reason: 'not_set_up', missing: ['fly_egress_domains'] });
		expect(notice.kind).toBe('error');
		expect(notice.detail).toContain('Sites Sprites can reach (required)');
	});

	it('has a cause to show for every reason and step', () => {
		for (const step of ['create', 'start', 'command', 'packages'] as const) {
			for (const reason of ['refused', 'billing', 'no_room', 'rate_limited', 'unreachable', 'too_slow', 'command_failed', 'other'] as const) {
				const notice = sandboxTestNotice({ ...failed, step, reason });
				expect(notice.text).toContain('test sandbox');
				expect(notice.detail).toBeTruthy();
			}
		}
	});

	it('falls back to a plain failure for an answer it does not know', () => {
		expect(sandboxTestNotice({ success: false, message: 'x' }).text).toBe('It doesn’t work');
	});

	it('warns when the sandbox worked but was left behind', () => {
		expect(sandboxTestNotice({ success: true, message: '', provider: 'fly', left_behind: 'nomi-x' }).kind).toBe('warning');
	});
});

describe('hosting and build runner configuration helpers', () => {
	it('marks hosting as testable and names hosting and build runner fields', () => {
		expect(TESTABLE).toContain('hosting');
		expect(sectionLabel('hosting').title).toBe('App hosting');
		expect(HOSTING_PROVIDERS).toEqual(['shipyard', 'cloudflare', 'fly', 'cloud_run']);
		expect(hostingProviderLabel('shipyard')).toBe('Shipyard');
		expect(hostingProviderLabel('cloudflare')).toBe('Cloudflare');
		expect(hostingProviderLabel('fly')).toBe('Fly.io');
		expect(hostingProviderLabel('cloud_run')).toBe('Google Cloud Run');
		expect(fieldLabel('hosting', 'gcp_image_repository')).toBe('Artifact Registry repository');
		expect(fieldLabel('hosting', 'cf_dispatch_namespace')).toBe('Workers for Platforms dispatch namespace');
		expect(fieldLabel('hosting', 'fly_org_slug')).toBe('Fly.io organization slug');
		expect(sectionLabel('build_runner').title).toBe('App build runner');
		expect(BUILD_RUNNER_KINDS).toEqual(['boat', 'fly', 'shipyard', 'cloud_build']);
		expect(buildRunnerLabel('cloud_build')).toBe('Google Cloud Build');
		expect(fieldLabel('build_runner', 'cloud_build_bucket')).toBe('Cloud Build bucket');
		expect(fieldLabel('hosting', 'gcp_sql_admin_url')).toBe('Cloud SQL administrator address');
		expect(buildRunnerLabel('fly')).toBe('Fly.io');
		expect(buildRunnerLabel('shipyard')).toBe('Shipyard');
		expect(fieldLabel('relay', 'shared_dev_url')).toBe('Shared dev Relay address');
		expect(fieldLabel('relay', 'shared_dev_control_key')).toBe('Shared dev Relay control key');
	});

	it('partitions hosting fields cleanly by provider', () => {
		const partitioned = partitionHostingFields([
			field('provider', { kind: 'choice', choices: ['shipyard', 'cloudflare', 'fly'] }),
			field('cf_account_id'),
			field('cf_api_token', { kind: 'secret' }),
			field('fly_api_token', { kind: 'secret' }),
			field('fly_org_slug'),
			field('fly_region'),
		]);
		expect(partitioned.provider?.name).toBe('provider');
		expect(partitioned.byProvider.cloudflare.map((f) => f.name)).toEqual(['cf_account_id', 'cf_api_token']);
		expect(partitioned.byProvider.fly.map((f) => f.name)).toEqual(['fly_api_token', 'fly_org_slug', 'fly_region']);
		expect(partitioned.byProvider.shipyard).toEqual([]);
	});

	it('gives Cloud Run its own fields, leaving none loose under the tabs', () => {
		const names = ['gcp_service_account_key', 'gcp_region', 'gcp_image_repository', 'gcp_memory_mb', 'gcp_max_instances', 'gcp_runtime_image', 'gcp_api_base', 'gcp_max_apps', 'gcp_publishes_per_day', 'gcp_sql_admin_url', 'gcp_sql_private_host', 'gcp_vpc_network'];
		const partitioned = partitionHostingFields([field('provider', { kind: 'choice' }), ...names.map((name) => field(name))]);
		expect(partitioned.byProvider.cloud_run.map((f) => f.name)).toEqual(names);
		expect(partitioned.extra).toEqual([]);
		expect(isHostingProvider('cloud_run')).toBe(true);
	});

	it('lists the Sumopod section with the runtime ones, under readable names', () => {
		expect(groupConfigSections([{ name: 'sumopod' }]).map((group) => group.key)).toEqual(['runtime']);
		expect(sectionLabel('sumopod')).toEqual({ title: 'App databases', description: expect.stringContaining('Sumopod') });
		expect(fieldLabel('sumopod', 'dev_transaction_pooler_url')).toBe('Shared database pooler address');
		expect(fieldLabel('sumopod', 'dev_direct_url')).toBe('Shared database direct address');
		expect(fieldLabel('sumopod', 'prod_transaction_pooler_url')).toBe('Production database pooler address');
		expect(fieldLabel('sumopod', 'prod_direct_url')).toBe('Production database direct address');
	});

	it('orders primary build runner followed by enabled fallbacks', () => {
		const map = new Map<string, ConfigField>([
			['boat_enabled', field('boat_enabled', { source: 'saved', value: 'off', set: true })],
			['fly_enabled', field('fly_enabled', { source: 'none', value: null, set: false })],
			['shipyard_enabled', field('shipyard_enabled', { source: 'saved', value: 'on', set: true })],
		]);
		expect(buildRunnerEnabled(map, 'boat')).toBe(false);
		expect(buildRunnerEnabled(map, 'fly')).toBe(true);
		expect(buildRunnerEnabled(map, 'shipyard')).toBe(true);
		expect(computeBuildRunnerOrder('shipyard', { boat: false, fly: true, shipyard: true })).toEqual(['shipyard', 'fly']);
	});

	it('leaves Google Cloud Build out until it is chosen or switched on', () => {
		const saved = (values: Record<string, string>) => new Map(Object.entries(values).map(([name, value]) => [name, field(name, { source: 'saved', value, set: true })]));
		expect(buildRunnerEnabled(saved({}), 'cloud_build')).toBe(false);
		expect(buildRunnerEnabled(saved({ primary: 'cloud_build' }), 'cloud_build')).toBe(true);
		expect(buildRunnerEnabled(saved({ cloud_build_enabled: 'on' }), 'cloud_build')).toBe(true);
		expect(buildRunnerEnabled(saved({ primary: 'cloud_build', cloud_build_enabled: 'off' }), 'cloud_build')).toBe(false);
		expect(computeBuildRunnerOrder('cloud_build', { boat: false, fly: false, shipyard: true, cloud_build: true })).toEqual(['cloud_build', 'shipyard']);
	});
});

describe('configuration routing, grouping, and summaries', () => {
	it('maps section names to canonical kebab-case slugs and URLs and back', () => {
		expect(SECTION_NAME.test('agent_loop')).toBe(true);
		expect(sectionSlug('agent_loop')).toBe('agent-loop');
		expect(sectionSlug('smtp')).toBe('smtp');
		expect(sectionHref('build_runner')).toBe('/admin/configuration/build-runner');

		expect(sectionNameFromSlug('agent-loop')).toBe('agent_loop');
		expect(sectionNameFromSlug('agent_loop')).toBe('agent_loop');
		expect(sectionNameFromSlug('build-runner')).toBe('build_runner');
		expect(sectionNameFromSlug('smtp')).toBe('smtp');

		expect(sectionNameFromSlug('')).toBeNull();
		expect(sectionNameFromSlug('../users')).toBeNull();
		expect(sectionNameFromSlug('Agent-loop')).toBeNull();
		expect(sectionNameFromSlug('-lead')).toBeNull();
		expect(sectionNameFromSlug('trail-')).toBeNull();
		expect(sectionNameFromSlug('double--dash')).toBeNull();
		expect(sectionNameFromSlug('a'.repeat(33))).toBeNull();
	});

	it('groups known sections in canonical order and places unknown ones under other', () => {
		expect(CONFIG_GROUP_KEYS).toEqual(['core', 'auth', 'runtime', 'features', 'payments', 'other']);
		expect(groupLabel('core')).toBe('Core & storage');
		expect(groupLabel('runtime')).toBe('Runtime & hosting');
		expect(groupLabel('other')).toBe('Other');

		const grouped = groupConfigSections([
			{ name: 'billing' },
			{ name: 'future_beta' },
			{ name: 'smtp' },
			{ name: 'storage' },
			{ name: 'relay' },
			{ name: 'future_alpha' },
		]);
		expect(grouped).toEqual([
			{ key: 'core', sections: [{ name: 'storage' }, { name: 'smtp' }] },
			{ key: 'runtime', sections: [{ name: 'relay' }] },
			{ key: 'payments', sections: [{ name: 'billing' }] },
			{ key: 'other', sections: [{ name: 'future_beta' }, { name: 'future_alpha' }] },
		]);
	});

	it('summarizes saved, environment, and configured counts per section', () => {
		expect(
			summarizeSection({
				name: 'storage',
				fields: [
					field('bucket', { source: 'saved', set: true, value: 'nomi' }),
					field('region', { source: 'environment', set: true, value: 'ap-southeast-1' }),
					field('secret_access_key', { kind: 'secret', source: 'saved', set: true }),
					field('endpoint_url', { source: 'none', set: false }),
				],
			}),
		).toEqual({ total: 4, saved: 2, env: 1, configured: 3 });
	});
});

describe('auth access configuration helpers', () => {
	it('slugs, routes, groups, and labels auth_access first under auth', () => {
		expect(sectionSlug('auth_access')).toBe('auth-access');
		expect(sectionHref('auth_access')).toBe('/admin/configuration/auth-access');
		expect(sectionNameFromSlug('auth-access')).toBe('auth_access');
		expect(groupConfigSections([{ name: 'github' }, { name: 'auth_access' }, { name: 'google' }])).toEqual([
			{ key: 'auth', sections: [{ name: 'auth_access' }, { name: 'google' }, { name: 'github' }] },
		]);
		expect(sectionLabel('auth_access').title).toBe('Sign-in & registration access');
		expect(fieldLabel('auth_access', 'disable_registration')).toBe('Disable new user registration');
		expect(fieldLabel('auth_access', 'disable_login')).toBe('Disable user sign-in');
		expect(fieldLabel('auth_access', 'allowed_domains')).toBe('Allowed email domains (exceptions)');
	});

	it('parses, formats, defaults allowed domains, and reads toggle values', () => {
		expect(DEFAULT_AUTH_ALLOWED_DOMAINS).toBe('nomi.build');
		expect(parseAllowedDomains(null)).toEqual(['nomi.build']);
		expect(parseAllowedDomains('')).toEqual(['nomi.build']);
		expect(parseAllowedDomains(' , ')).toEqual(['nomi.build']);
		expect(parseAllowedDomains(' @Nomi.Build., partner.id , nomi.build ')).toEqual(['nomi.build', 'partner.id']);
		expect(formatAllowedDomains(' @Nomi.Build., partner.id , nomi.build ')).toBe('nomi.build, partner.id');
		expect(formatAllowedDomains(' , ')).toBe('');

		const fields = new Map<string, ConfigField>([
			['disable_registration', field('disable_registration', { value: 'on' })],
			['disable_login', field('disable_login', { value: 'off' })],
		]);
		expect(authAccessToggleOn(fields, 'disable_registration')).toBe(true);
		expect(authAccessToggleOn(fields, 'disable_login')).toBe(false);
		expect(authAccessToggleOn(new Map(), 'disable_registration')).toBe(false);
	});
});
