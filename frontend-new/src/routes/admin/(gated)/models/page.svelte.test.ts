import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import type { ComponentProps } from 'svelte';
import type { AdminModel } from '$lib/admin/api';
import ModelsPage from './+page.svelte';

vi.mock('$app/forms', () => ({ enhance: () => ({ destroy: () => undefined }) }));
vi.mock('$app/navigation', () => ({ goto: vi.fn(), invalidateAll: vi.fn() }));

type PageProps = ComponentProps<typeof ModelsPage>;

function model(id: string, label: string, over: Partial<AdminModel> = {}): AdminModel {
	return {
		id,
		label,
		provider: 'custom',
		model_id: `${id}-1`,
		base_url: null,
		is_default: false,
		api_key_masked: '',
		connection_id: 'nomi',
		connection_label: 'Nomi',
		input_usd_per_mtok: 0.3,
		output_usd_per_mtok: 2.5,
		cached_input_usd_per_mtok: null,
		is_files_model: false,
		is_coding_model: false,
		is_design_model: false,
		is_design_pictures_model: false,
		media_inputs: null,
		media_support: [],
		enabled: true,
		...over,
	};
}

const chat = model('deepseek', 'DeepSeek V4.1 Flash', { is_default: true });
const reader = model('hydrogen', 'Gemini 4 Hydrogen', { media_support: ['image'] });

function show(models: AdminModel[], form: PageProps['form'] = null, level = 'write') {
	const data = { theme: 'dark', access: { models: level }, models: { ok: true, data: models } } as PageProps['data'];
	render(ModelsPage, { data, form, params: {} } as PageProps);
}

describe('the models page', () => {
	it('says Sora can’t see pictures until a model that reads them is picked', async () => {
		show([chat, reader]);
		await expect.element(page.getByText('Sora can’t see pictures right now.', { exact: false })).toBeVisible();

		await page.getByLabelText('Reads pictures for Sora').selectOptions('hydrogen');

		await expect.element(page.getByText('Sora can’t see pictures right now.', { exact: false })).not.toBeInTheDocument();
		await expect.element(page.getByRole('button', { name: 'Test a picture with Gemini 4 Hydrogen' })).toBeVisible();
	});

	it('warns when the picked reader can’t open pictures', async () => {
		show([chat, reader]);
		await page.getByLabelText('Reads pictures for Sora').selectOptions('deepseek');
		await expect.element(page.getByText('DeepSeek V4.1 Flash can’t open pictures', { exact: false })).toBeVisible();
	});

	it('says what a picture test found', async () => {
		show([chat, { ...reader, is_files_model: true }], { action: 'testPicture', ok: true, data: { result: 'reads', said: 'green, black, yellow' } } as PageProps['form']);
		await expect.element(page.getByText('It saw the test picture.')).toBeVisible();
	});

	it('does not call a model blind when it answered nothing', async () => {
		show([chat, { ...reader, is_files_model: true }], { action: 'testPicture', ok: true, data: { result: 'no_answer', said: null } } as PageProps['form']);
		await expect.element(page.getByText('It didn’t say anything, so we can’t tell if it saw the picture. Try again, or pick another model.')).toBeVisible();
	});

	it('shows prices as money', async () => {
		await page.viewport(1280, 800);
		show([chat]);
		await expect.element(page.getByRole('cell', { name: '$0.30 / $2.50' })).toBeVisible();
	});

	it('deletes a model from the list after asking, the default too', async () => {
		await page.viewport(1280, 800);
		show([chat, reader], null, 'manage');
		await page.getByRole('button', { name: 'Delete DeepSeek V4.1 Flash' }).click();
		await expect.element(page.getByRole('heading', { name: 'Delete DeepSeek V4.1 Flash?' })).toBeVisible();
		await expect.element(page.getByText('The oldest model that’s on becomes the default.', { exact: false })).toBeVisible();
	});

	it('offers delete only to someone who can manage models', async () => {
		show([chat]);
		await expect.element(page.getByRole('button', { name: 'Delete DeepSeek V4.1 Flash' })).not.toBeInTheDocument();
	});
});
