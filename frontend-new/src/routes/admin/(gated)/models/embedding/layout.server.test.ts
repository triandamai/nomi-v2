import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load } = await import('./+layout.server');

const connection = (id: string, kind: string, label: string) => ({ id, kind, label, provider_id: kind, auth_type: 'api_key', base_url: null, header_names: [], api_key_masked: '...abcd', created_at: '', models_in_use: [] });

describe('embedding’s connected providers', () => {
	it('offers the connected providers that make embeddings', async () => {
		const api = fakeBackend(() => json({ connections: [connection('c1', 'openai', 'OpenAI'), connection('c2', 'deepseek', 'DeepSeek'), connection('c3', 'gemini', 'Gemini')] }));
		const loaded = await load(fakeEvent({ fetch: api.fetch, locals: { accessToken: 't' } }) as never);
		expect(loaded).toEqual({ connections: [{ id: 'c1', label: 'OpenAI' }, { id: 'c3', label: 'Gemini' }] });
		expect(api.calls[0].url).toBe('http://api.test/api/admin/settings/llm/connections');
	});

	it('offers none when they can’t be read, so the key can still be typed', async () => {
		const api = fakeBackend(() => new Response('nope', { status: 500 }));
		expect(await load(fakeEvent({ fetch: api.fetch, locals: { accessToken: 't' } }) as never)).toEqual({ connections: [] });
	});
});
