import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import type { ConfigField, ConfigSection } from '$lib/admin/api';
import type { SandboxTestFeedback } from '$lib/admin/configuration';
import SandboxConfigSection from './SandboxConfigSection.svelte';

const field = (name: string, overrides: Partial<ConfigField> = {}): ConfigField => ({
	name,
	env: null,
	kind: 'text',
	value: null,
	set: false,
	source: 'none',
	...overrides,
});

function sandboxSection(overrides: Record<string, Partial<ConfigField>> = {}): ConfigSection {
	const defaults: ConfigField[] = [
		field('enabled', { kind: 'choice', choices: ['off', 'on'], value: 'on', set: true, source: 'saved' }),
		field('provider', { kind: 'choice', choices: ['boat', 'nirvana', 'fly'], value: 'boat', set: true, source: 'saved' }),
		field('boat_enabled', { kind: 'choice', choices: ['off', 'on'], value: 'on', set: true, source: 'saved' }),
		field('api_base', { env: 'BOAT_API_BASE', value: 'https://boat.dev/api/v1', set: true, source: 'saved' }),
		field('api_key', { kind: 'secret', env: 'BOAT_API_KEY', set: true, source: 'saved' }),
		field('nirvana_enabled', { kind: 'choice', choices: ['off', 'on'], value: 'off', set: true, source: 'saved' }),
		field('nirvana_api_base', { env: 'NIRVANA_API_BASE', value: null, set: false, source: 'none' }),
		field('nirvana_api_key', { kind: 'secret', env: 'NIRVANA_API_KEY', set: false, source: 'none' }),
		field('nirvana_vm_id', { value: null, set: false, source: 'none' }),
		field('nirvana_image', { value: null, set: false, source: 'none' }),
		field('fly_enabled', { kind: 'choice', choices: ['off', 'on'], value: 'off', set: true, source: 'saved' }),
		field('fly_api_base', { env: 'FLY_SPRITES_API_BASE', value: null, set: false, source: 'none' }),
		field('fly_api_token', { kind: 'secret', env: 'FLY_SPRITES_API_TOKEN', set: false, source: 'none' }),
		field('fly_egress_domains', { value: null, set: false, source: 'none' }),
		field('fly_image', { value: null, set: false, source: 'none' }),
		field('size', { kind: 'choice', choices: ['small', 'default', 'large'], value: 'small', set: true, source: 'saved' }),
	];
	return {
		name: 'sandbox',
		fields: defaults.map((item) => (overrides[item.name] ? { ...item, ...overrides[item.name] } : item)),
	};
}

describe('SandboxConfigSection', () => {
	it('lets an admin switch provider tabs, toggle each provider on/off, and switch the active provider', async () => {
		const { container } = await render(SandboxConfigSection, {
			section: sandboxSection(),
			canManage: true,
			feedback: null,
		});

		const providerInput = () => container.querySelector<HTMLInputElement>('input[name="value_provider"]');
		const boatEnabledInput = () => container.querySelector<HTMLInputElement>('input[name="value_boat_enabled"]');
		const nirvanaEnabledInput = () => container.querySelector<HTMLInputElement>('input[name="value_nirvana_enabled"]');
		const flyEnabledInput = () => container.querySelector<HTMLInputElement>('input[name="value_fly_enabled"]');

		expect(providerInput()?.value).toBe('boat');
		expect(boatEnabledInput()?.value).toBe('on');
		expect(nirvanaEnabledInput()?.value).toBe('off');
		expect(flyEnabledInput()?.value).toBe('off');

		const boatToggle = page.getByRole('switch', { name: 'Enable boat.dev' });
		await expect.element(boatToggle).toHaveAttribute('aria-checked', 'true');
		await boatToggle.click();
		expect(boatEnabledInput()?.value).toBe('off');
		await expect.element(page.getByText(/boat\.dev is currently switched off/)).toBeVisible();

		await page.getByRole('tab', { name: 'Nirvana' }).click();
		expect(providerInput()?.value).toBe('boat');

		const nirvanaToggle = page.getByRole('switch', { name: 'Enable Nirvana' });
		await expect.element(nirvanaToggle).toHaveAttribute('aria-checked', 'false');
		await nirvanaToggle.click();
		expect(nirvanaEnabledInput()?.value).toBe('on');

		await page.getByRole('tab', { name: 'Fly.io' }).click();
		const flyToggle = page.getByRole('switch', { name: 'Enable Fly.io' });
		await expect.element(flyToggle).toHaveAttribute('aria-checked', 'false');
		await flyToggle.click();
		expect(flyEnabledInput()?.value).toBe('on');

		await page.getByRole('radio', { name: 'Fly.io' }).click();
		expect(providerInput()?.value).toBe('fly');
	});

	it('renders read-only controls when the admin cannot manage configuration', async () => {
		await render(SandboxConfigSection, {
			section: sandboxSection(),
			canManage: false,
			feedback: null,
		});

		await expect.element(page.getByRole('switch', { name: 'Sandboxes' })).toBeDisabled();
		await expect.element(page.getByRole('switch', { name: 'Enable boat.dev' })).toBeDisabled();
		await expect.element(page.getByRole('button', { name: 'Save' })).not.toBeInTheDocument();
	});

	it('hides and omits hidden inputs for providers not present in the backend schema', async () => {
		const withoutFly: ConfigSection = {
			name: 'sandbox',
			fields: sandboxSection().fields.filter((item) => !item.name.startsWith('fly_')),
		};
		const { container } = await render(SandboxConfigSection, {
			section: withoutFly,
			canManage: true,
			feedback: null,
		});

		expect(container.querySelector('input[name="value_fly_enabled"]')).toBeNull();
		await expect.element(page.getByRole('tab', { name: 'Fly.io' })).not.toBeInTheDocument();
		await expect.element(page.getByRole('tab', { name: 'boat.dev' })).toBeVisible();
		await expect.element(page.getByRole('tab', { name: 'Nirvana' })).toBeVisible();
	});

	const flyOn = {
		provider: { value: 'fly' },
		fly_enabled: { value: 'on' },
		fly_api_token: { set: true, source: 'saved' },
	} satisfies Record<string, Partial<ConfigField>>;

	it('says what Fly.io still needs instead of calling it on', async () => {
		await render(SandboxConfigSection, { section: sandboxSection(flyOn), canManage: true, feedback: null });

		await expect.element(page.getByText('Not set up · Fly.io')).toBeVisible();
		await expect.element(page.getByText('On · Fly.io')).not.toBeInTheDocument();
		await expect.element(page.getByText(/Fly\.io can’t start sandboxes yet/)).toBeVisible();
		await expect.element(page.getByRole('status').getByText('Sites Sprites can reach (required)')).toBeVisible();
	});

	it('calls Fly.io on once everything it needs is saved', async () => {
		await render(SandboxConfigSection, {
			section: sandboxSection({ ...flyOn, fly_egress_domains: { value: 'registry.npmjs.org', set: true, source: 'saved' } }),
			canManage: true,
			feedback: null,
		});

		await expect.element(page.getByText('On · Fly.io')).toBeVisible();
		await expect.element(page.getByText(/can’t start sandboxes yet/)).not.toBeInTheDocument();
	});

	const flyReady = { ...flyOn, fly_egress_domains: { value: 'registry.npmjs.org', set: true, source: 'saved' } } satisfies Record<string, Partial<ConfigField>>;
	const showTest = (testFeedback: SandboxTestFeedback, canManage = true) =>
		render(SandboxConfigSection, { section: sandboxSection(flyReady), canManage, feedback: null, testFeedback });

	it('sends the form to the test action, not to save', async () => {
		const { container } = await showTest(null);
		const form = container.querySelector('form')!;
		const sent: { action: string | null | undefined; provider: FormDataEntryValue | null }[] = [];
		form.addEventListener(
			'submit',
			(event) => {
				event.preventDefault();
				event.stopImmediatePropagation();
				sent.push({ action: (event as SubmitEvent).submitter?.getAttribute('formaction'), provider: new FormData(form).get('value_provider') });
			},
			{ capture: true },
		);

		await expect.element(page.getByText(/makes a real sandbox, runs a command in it, then deletes it/)).toBeVisible();
		await page.getByRole('button', { name: 'Test sandbox' }).click();

		expect(sent).toEqual([{ action: '?/test', provider: 'fly' }]);
	});

	it('says the test sandbox worked and is gone', async () => {
		await showTest({ ok: true, result: { success: true, message: '', provider: 'fly' } });

		await expect.element(page.getByText('Fly.io works. The test sandbox started, ran a command and was deleted.')).toBeVisible();
	});

	it('says which step failed, why, and what the provider answered', async () => {
		await showTest({ ok: true, result: { success: false, message: '', provider: 'fly', step: 'create', reason: 'refused', said: 'invalid network rule' } });

		const alert = page.getByRole('alert');
		await expect.element(alert.getByText('Fly.io couldn’t create the test sandbox.')).toBeVisible();
		await expect.element(alert.getByText(/refused the request/)).toBeVisible();
		await expect.element(alert.getByText(/invalid network rule/)).toBeVisible();
	});

	it('names a test sandbox that could not be deleted, even when the rest worked', async () => {
		await showTest({ ok: true, result: { success: true, message: '', provider: 'fly', left_behind: 'nomi-sandbox-test-x' } });

		await expect.element(page.getByText(/nomi-sandbox-test-x/)).toBeVisible();
		await expect.element(page.getByText(/was deleted\./)).not.toBeInTheDocument();
	});

	it('does not offer the test to someone who can only look', async () => {
		await showTest(null, false);

		await expect.element(page.getByRole('button', { name: 'Test sandbox' })).not.toBeInTheDocument();
	});
});
