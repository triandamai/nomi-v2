import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import type { ConfigField, ConfigSection } from '$lib/admin/api';
import BuildRunnerConfigSection from './BuildRunnerConfigSection.svelte';

const field = (name: string, overrides: Partial<ConfigField> = {}): ConfigField => ({
	name,
	env: null,
	kind: 'text',
	value: null,
	set: false,
	source: 'none',
	...overrides,
});

function buildRunnerSection(includeFly = true): ConfigSection {
	const fields: ConfigField[] = [
		field('primary', {
			kind: 'choice',
			choices: includeFly ? ['boat', 'nirvana', 'fly', 'shipyard'] : ['boat', 'nirvana', 'shipyard'],
			value: 'shipyard',
			set: true,
			source: 'saved',
		}),
		field('boat_enabled', { kind: 'choice', choices: ['off', 'on'], value: 'on', set: true, source: 'saved' }),
		field('nirvana_enabled', { kind: 'choice', choices: ['off', 'on'], value: 'on', set: true, source: 'saved' }),
		...(includeFly ? [field('fly_enabled', { kind: 'choice', choices: ['off', 'on'], value: 'off', set: true, source: 'saved' })] : []),
		field('shipyard_enabled', { kind: 'choice', choices: ['off', 'on'], value: 'on', set: true, source: 'saved' }),
		field('timeout_secs', { kind: 'number', value: '300', set: true, source: 'saved' }),
	];
	return { name: 'build_runner', fields };
}

describe('BuildRunnerConfigSection', () => {
	it('omits hidden input and toggle for fly_enabled when backend schema does not include it', async () => {
		const { container } = await render(BuildRunnerConfigSection, {
			section: buildRunnerSection(false),
			canManage: true,
			shipyardBuilder: null,
			feedback: null,
			provisionFeedback: null,
		});

		expect(container.querySelector('input[name="value_fly_enabled"]')).toBeNull();
		expect(container.querySelector<HTMLInputElement>('input[name="value_boat_enabled"]')?.value).toBe('on');
		expect(container.querySelector<HTMLInputElement>('input[name="value_nirvana_enabled"]')?.value).toBe('on');
		expect(container.querySelector<HTMLInputElement>('input[name="value_shipyard_enabled"]')?.value).toBe('on');
		await expect.element(page.getByRole('radio', { name: 'Fly.io' })).not.toBeInTheDocument();
	});

	it('includes fly_enabled hidden input and toggle when backend schema includes it', async () => {
		const { container } = await render(BuildRunnerConfigSection, {
			section: buildRunnerSection(true),
			canManage: true,
			shipyardBuilder: null,
			feedback: null,
			provisionFeedback: null,
		});

		expect(container.querySelector<HTMLInputElement>('input[name="value_fly_enabled"]')?.value).toBe('off');
		await expect.element(page.getByRole('radio', { name: 'Fly.io' })).toBeVisible();
	});
});
