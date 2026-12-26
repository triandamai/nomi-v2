import { afterEach, expect, it, vi } from 'vitest';
import { askPortal } from './portal';

const PORTAL = { address: 'https://portal.example/api/sign-in/check', key: 'portal-key-for-tests' };
const BUDI = { email: 'budi@nomi.build', name: 'Budi Santoso', role: 'admin' };

function answerLikeCloudflare(answer: () => Response) {
	vi.stubGlobal('fetch', async (_: string, { redirect }: RequestInit) => {
		if (redirect !== 'manual') throw new TypeError(`Unexpected redirect value: ${redirect}`);
		return answer();
	});
}

afterEach(() => vi.unstubAllGlobals());

it('asks Portal in a way Cloudflare Workers accept', async () => {
	answerLikeCloudflare(() => Response.json({ person: BUDI }));
	expect(await askPortal(PORTAL, BUDI.email, 'sepuluh-huruf-lebih')).toEqual({ person: BUDI });
});

it('never takes a redirect for an answer', async () => {
	answerLikeCloudflare(() => new Response(JSON.stringify({ person: BUDI }), { status: 302, headers: { location: 'https://elsewhere.example' } }));
	expect(await askPortal(PORTAL, BUDI.email, 'sepuluh-huruf-lebih')).toMatchObject({ isWrongPassword: false, problem: expect.stringContaining('Portal') });
});
