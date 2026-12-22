import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'svelte/server';

vi.mock('$app/navigation', () => ({ invalidateAll: vi.fn(), goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('https://app.nomi.build/chat/chat-1/design'), params: { id: 'chat-1' } } }));

function blockRuntimeWasmLikeCloudflareWorkers() {
	const blocked = new WebAssembly.CompileError('Wasm code generation disallowed by embedder');
	vi.spyOn(WebAssembly, 'instantiate').mockRejectedValue(blocked);
	vi.spyOn(WebAssembly, 'compile').mockRejectedValue(blocked);
}

afterEach(() => vi.restoreAllMocks());

describe('the Design Studio page on the server', () => {
	it('renders where WebAssembly can’t be compiled at runtime', async () => {
		blockRuntimeWasmLikeCloudflareWorkers();
		const { default: StudioPage } = await import('./+page.svelte');

		const { body } = render(StudioPage, {
			props: {
				data: { sessionId: 'chat-1', theme: 'dark', directions: null, previews: [], feedback: [], approval: null, wanted: null, phone: false } as never,
			},
		});

		expect(body).toContain('aria-busy="true"');
	}, 30_000);
});
