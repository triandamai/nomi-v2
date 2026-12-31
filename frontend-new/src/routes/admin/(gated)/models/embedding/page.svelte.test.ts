import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import type { ComponentProps } from 'svelte';
import EmbeddingPage from './+page.svelte';

vi.mock('$app/forms', () => ({ enhance: () => ({ destroy: () => undefined }) }));

type PageProps = ComponentProps<typeof EmbeddingPage>;

function show(embedding: Record<string, unknown> | null, connections: { id: string; label: string }[]) {
	const data = { theme: 'dark', access: { models: 'write' }, connections, embedding: { ok: true, data: embedding } } as PageProps['data'];
	render(EmbeddingPage, { data, form: null, params: {} } as PageProps);
}

describe('the embedding page', () => {
	it('starts a new one on a connected provider, with no key to type', async () => {
		show(null, [{ id: 'c1', label: 'OpenAI' }]);
		await expect.element(page.getByLabelText('Provider', { exact: true })).toHaveValue('c1');
		await expect.element(page.getByText('API key')).not.toBeInTheDocument();
	});

	it('keeps the own-key fields for one typed by hand', async () => {
		show({ provider: 'cohere', model_id: 'embed-v4', base_url: null, api_key_masked: '...abcd', connection_id: null }, [{ id: 'c1', label: 'OpenAI' }]);
		await expect.element(page.getByLabelText('Provider', { exact: true })).toHaveValue('cohere');
		await page.getByRole('radio', { name: 'A connected provider' }).click();
		await expect.element(page.getByLabelText('Provider', { exact: true })).toHaveValue('c1');
	});

	it('says how to connect one when none can make embeddings', async () => {
		show(null, []);
		await page.getByRole('radio', { name: 'A connected provider' }).click();
		await expect.element(page.getByText('No OpenAI or Gemini provider is connected.', { exact: false })).toBeVisible();
	});
});
