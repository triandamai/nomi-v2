import { describe, expect, it, vi } from 'vitest';
import { uploadProjectFile } from './mediaUpload';

const MB = 1024 * 1024;

type Sent = { url: string; method: string; headers: Headers; body: unknown; size: number };

function backend(answer: (url: string, sent: Sent) => Response | undefined = () => undefined) {
	const sent: Sent[] = [];
	const fetcher = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
		const url = String(input);
		const body = init?.body;
		const one: Sent = {
			url,
			method: init?.method ?? 'GET',
			headers: new Headers(init?.headers),
			body: typeof body === 'string' ? JSON.parse(body) : body,
			size: body instanceof Blob ? body.size : 0,
		};
		sent.push(one);
		const custom = answer(url, one);
		if (custom) return custom;
		if (url.endsWith('/media/upload/init')) return Response.json({ upload_id: 'up-1', media_id: 'm-1', part_size: 20 * MB });
		if (url.endsWith('/media/upload/part')) return Response.json({ part_number: Number(one.headers.get('x-part-number')), etag: `e${one.headers.get('x-part-number')}` });
		if (url.endsWith('/media/upload/complete')) return Response.json({ id: 'm-1' }, { status: 201 });
		return new Response(null, { status: 201 });
	}) as unknown as typeof fetch;
	return { sent, fetcher };
}

const big = (size: number, name = 'promo video.mp4') => new File([new Uint8Array(size)], name, { type: 'video/mp4' });

describe('uploading a file to a project', () => {
	it('sends a small file in parts too', async () => {
		const { sent, fetcher } = backend();
		const file = new File([new Uint8Array([1, 2, 3])], 'hero banner.png', { type: 'image/png' });
		expect(await uploadProjectFile('p1', file, 'photos', 500 * MB, fetcher)).toBe('ok');
		expect(sent.map((one) => one.url)).toEqual(['/projects/p1/media/upload/init', '/projects/p1/media/upload/part', '/projects/p1/media/upload/complete']);
		expect(sent[0].body).toMatchObject({ name: 'hero banner.png', folder: 'photos', content_type: 'image/png', size_bytes: 3 });
		expect(sent[1].size).toBe(3);
	});

	it('sends a 55 MB file in parts and then joins them', async () => {
		const { sent, fetcher } = backend();
		const file = big(55 * MB);
		expect(await uploadProjectFile('p1', file, 'videos', 500 * MB, fetcher)).toBe('ok');
		expect(sent.some((one) => one.url === '/projects/p1/media/upload')).toBe(false);
		expect(sent[0]).toMatchObject({ url: '/projects/p1/media/upload/init', method: 'POST', body: { name: 'promo video.mp4', folder: 'videos', content_type: 'video/mp4', size_bytes: 55 * MB } });
		const parts = sent.filter((one) => one.url === '/projects/p1/media/upload/part');
		expect(parts.map((one) => one.headers.get('x-part-number'))).toEqual(['1', '2', '3']);
		expect(parts.map((one) => one.size)).toEqual([20 * MB, 20 * MB, 15 * MB]);
		for (const part of parts) {
			expect(part.headers.get('x-upload-id')).toBe('up-1');
			expect(part.headers.get('x-media-id')).toBe('m-1');
			expect(part.headers.get('x-file-name')).toBe('promo%20video.mp4');
		}
		expect(sent.at(-1)).toMatchObject({
			url: '/projects/p1/media/upload/complete',
			body: { upload_id: 'up-1', media_id: 'm-1', name: 'promo video.mp4', folder: 'videos', content_type: 'video/mp4', parts: [{ part_number: 1, etag: 'e1' }, { part_number: 2, etag: 'e2' }, { part_number: 3, etag: 'e3' }] },
		});
	});

	it('says a file over the size an admin set is too large without sending it', async () => {
		const { sent, fetcher } = backend();
		expect(await uploadProjectFile('p1', big(55 * MB), null, 50 * MB, fetcher)).toBe('too_large');
		expect(sent).toHaveLength(0);
	});

	it('says the file is too large when the server refuses its size', async () => {
		const { fetcher } = backend((url) => (url.endsWith('/init') ? new Response('files can be at most 500 MB', { status: 413 }) : undefined));
		expect(await uploadProjectFile('p1', big(55 * MB), null, 500 * MB, fetcher)).toBe('too_large');
	});

	it('drops the parts already sent when one part fails', async () => {
		const { sent, fetcher } = backend((url, one) => (url.endsWith('/part') && one.headers.get('x-part-number') === '2' ? new Response(null, { status: 502 }) : undefined));
		expect(await uploadProjectFile('p1', big(55 * MB), null, 500 * MB, fetcher)).toBe('failed');
		expect(sent.some((one) => one.url.endsWith('/complete'))).toBe(false);
		expect(sent.at(-1)).toMatchObject({ url: '/projects/p1/media/upload/abort', body: { upload_id: 'up-1', media_id: 'm-1', name: 'promo video.mp4' } });
	});

	it('renews an expired session and sends the same part again', async () => {
		let refused = false;
		const { sent, fetcher } = backend((url) => {
			if (url.endsWith('/part') && !refused) {
				refused = true;
				return new Response(null, { status: 401 });
			}
			if (url === '/attachments/session') return new Response(null, { status: 204 });
			return undefined;
		});
		expect(await uploadProjectFile('p1', big(55 * MB), null, 500 * MB, fetcher)).toBe('ok');
		const firstParts = sent.filter((one) => one.url.endsWith('/part') && one.headers.get('x-part-number') === '1');
		expect(firstParts).toHaveLength(2);
		expect(sent.some((one) => one.url === '/attachments/session')).toBe(true);
	});

	it.each([
		[401, 'expired'],
		[403, 'no_permission'],
		[413, 'too_large'],
		[500, 'failed'],
	] as const)('turns a %i when starting into %s', async (status, outcome) => {
		const { fetcher } = backend((url) => (url.endsWith('/init') || url === '/attachments/session' ? new Response(null, { status }) : undefined));
		expect(await uploadProjectFile('p1', new File([new Uint8Array([1])], 'a.png'), null, 500 * MB, fetcher)).toBe(outcome);
	});

	it('sends a part again when the connection drops or the server stumbles', async () => {
		const waits: number[] = [];
		let tries = 0;
		const { sent, fetcher } = backend((url, one) => {
			if (!url.endsWith('/part') || one.headers.get('x-part-number') !== '2') return undefined;
			tries += 1;
			if (tries === 1) throw new TypeError('Load failed');
			return tries === 2 ? new Response(null, { status: 502 }) : undefined;
		});
		expect(await uploadProjectFile('p1', big(55 * MB), null, 500 * MB, fetcher, async (ms) => void waits.push(ms))).toBe('ok');
		expect(sent.filter((one) => one.url.endsWith('/part')).map((one) => one.headers.get('x-part-number'))).toEqual(['1', '2', '2', '2', '3']);
		expect(sent.some((one) => one.url.endsWith('/abort'))).toBe(false);
		expect(waits).toHaveLength(2);
	});

	it('does not send a refused part again', async () => {
		const { sent, fetcher } = backend((url) => (url.endsWith('/part') ? new Response(null, { status: 403 }) : undefined));
		expect(await uploadProjectFile('p1', big(1 * MB), null, 500 * MB, fetcher, async () => undefined)).toBe('no_permission');
		expect(sent.filter((one) => one.url.endsWith('/part'))).toHaveLength(1);
	});

	it.each(['/init', '/part', '/complete'])('says the connection dropped when %s never gets an answer', async (step) => {
		const { fetcher } = backend((url) => {
			if (url.endsWith(step)) throw new TypeError('Load failed');
			return undefined;
		});
		expect(await uploadProjectFile('p1', big(1 * MB), null, 500 * MB, fetcher, async () => undefined)).toBe('offline');
	});

	it('says an empty file is empty without sending it', async () => {
		const { sent, fetcher } = backend();
		expect(await uploadProjectFile('p1', new File([], 'empty.png'), null, 500 * MB, fetcher)).toBe('empty');
		expect(sent).toHaveLength(0);
	});
});
