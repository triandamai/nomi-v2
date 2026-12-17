import { describe, expect, it } from 'vitest';
import type { ConfigField } from './api';
import {
	BUILD_RUNNER_KINDS,
	TESTABLE,
	buildRunnerEnabled,
	buildRunnerLabel,
	computeBuildRunnerOrder,
	fieldLabel,
	partitionSandboxFields,
	sandboxProviderEnabled,
	sandboxProviderLabel,
	sectionLabel,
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
		expect(fieldLabel('sandbox', 'nirvana_enabled')).toBe('Nirvana enabled');
		expect(fieldLabel('sandbox', 'api_key')).toBe('boat.dev key');
		expect(fieldLabel('sandbox', 'nirvana_api_key')).toBe('Nirvana key');
		expect(fieldLabel('sandbox', 'nirvana_vm_id')).toBe('Nirvana Sandbox VM id');
		expect(sandboxProviderLabel('boat')).toBe('boat.dev');
		expect(sandboxProviderLabel('nirvana')).toBe('Nirvana');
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
			field('provider', { kind: 'choice', choices: ['boat', 'nirvana'] }),
			field('boat_enabled', { kind: 'choice', choices: ['off', 'on'] }),
			field('api_base', { env: 'BOAT_API_BASE' }),
			field('api_key', { kind: 'secret', env: 'BOAT_API_KEY' }),
			field('nirvana_enabled', { kind: 'choice', choices: ['off', 'on'] }),
			field('nirvana_api_base', { env: 'NIRVANA_API_BASE' }),
			field('nirvana_api_key', { kind: 'secret', env: 'NIRVANA_API_KEY' }),
			field('nirvana_vm_id'),
			field('nirvana_image'),
			field('size', { kind: 'choice', choices: ['small', 'default', 'large'] }),
			field('idle_stop_secs', { kind: 'number' }),
		];
		const partitioned = partitionSandboxFields(fields);
		expect(partitioned.enabled?.name).toBe('enabled');
		expect(partitioned.provider?.name).toBe('provider');
		expect(partitioned.providers.map((p) => p.spec.id)).toEqual(['boat', 'nirvana']);
		expect(partitioned.providers[0].fields.map((f) => f.name)).toEqual(['api_base', 'api_key']);
		expect(partitioned.providers[1].fields.map((f) => f.name)).toEqual(['nirvana_api_base', 'nirvana_api_key', 'nirvana_vm_id', 'nirvana_image']);
		expect(partitioned.shared.map((f) => f.name)).toEqual(['size', 'idle_stop_secs']);
	});

	it('reads saved per-provider on/off state and falls back to whether credentials are set', () => {
		const map = new Map<string, ConfigField>([
			['boat_enabled', field('boat_enabled', { source: 'saved', value: 'off', set: true })],
			['api_key', field('api_key', { kind: 'secret', source: 'saved', set: true })],
			['nirvana_enabled', field('nirvana_enabled', { source: 'none', value: null, set: false })],
			['nirvana_api_key', field('nirvana_api_key', { kind: 'secret', source: 'saved', set: true })],
		]);
		expect(sandboxProviderEnabled(map, 'boat')).toBe(false);
		expect(sandboxProviderEnabled(map, 'nirvana')).toBe(true);

		map.set('nirvana_api_key', field('nirvana_api_key', { kind: 'secret', source: 'none', set: false }));
		expect(sandboxProviderEnabled(map, 'nirvana')).toBe(false);
	});
});

describe('hosting and build runner configuration helpers', () => {
	it('marks hosting as testable and names hosting and build runner fields', () => {
		expect(TESTABLE).toContain('hosting');
		expect(sectionLabel('hosting').title).toBe('App hosting');
		expect(fieldLabel('hosting', 'cf_dispatch_namespace')).toBe('Workers for Platforms dispatch namespace');
		expect(sectionLabel('build_runner').title).toBe('App build runner');
		expect(BUILD_RUNNER_KINDS).toEqual(['boat', 'nirvana', 'shipyard']);
		expect(buildRunnerLabel('shipyard')).toBe('Shipyard');
		expect(fieldLabel('relay', 'shared_dev_url')).toBe('Shared dev Relay address');
		expect(fieldLabel('relay', 'shared_dev_control_key')).toBe('Shared dev Relay control key');
	});

	it('orders primary build runner followed by enabled fallbacks', () => {
		const map = new Map<string, ConfigField>([
			['boat_enabled', field('boat_enabled', { source: 'saved', value: 'off', set: true })],
			['nirvana_enabled', field('nirvana_enabled', { source: 'none', value: null, set: false })],
			['shipyard_enabled', field('shipyard_enabled', { source: 'saved', value: 'on', set: true })],
		]);
		expect(buildRunnerEnabled(map, 'boat')).toBe(false);
		expect(buildRunnerEnabled(map, 'nirvana')).toBe(true);
		expect(buildRunnerEnabled(map, 'shipyard')).toBe(true);
		expect(computeBuildRunnerOrder('shipyard', { boat: false, nirvana: true, shipyard: true })).toEqual(['shipyard', 'nirvana']);
	});
});
