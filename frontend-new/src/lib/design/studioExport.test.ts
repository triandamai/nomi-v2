import { describe, expect, it, vi } from 'vitest';
import { exportVersion, fileSize } from './studioExport';

const file = (bytes: number, name = 'pitch-deck-for-the-bank-v4.pdf') =>
	new Response(new Uint8Array(bytes), { headers: { 'content-type': 'application/pdf', 'content-disposition': `attachment; filename="${name}"` } });

describe('exporting a version', () => {
	it('asks the chat’s endpoint for the format and gives back the file with its name and size', async () => {
		const fetcher = vi.fn(async () => file(2048));
		const made = await exportVersion('s1', 4, 'pdf', fetcher as unknown as typeof fetch);
		expect(fetcher).toHaveBeenCalledWith('/chat/s1/api/design/versions/4/export?format=pdf');
		expect(made).toMatchObject({ ok: true, name: 'pitch-deck-for-the-bank-v4.pdf', size: 2048 });
		expect(made.ok && made.blob.type).toBe('application/pdf');
	});

	it('passes target and theme options for .pen PNG/PDF exports', async () => {
		const fetcher = vi.fn(
			async () =>
				new Response(new Uint8Array([137, 80, 78, 71]), {
					headers: { 'content-type': 'image/png', 'content-disposition': 'attachment; filename="checkout-v3.png"' },
				}),
		);
		const made = await exportVersion('s1', 3, 'png', fetcher as unknown as typeof fetch, { target: 'checkout', theme: 'dark' });
		expect(fetcher).toHaveBeenCalledWith('/chat/s1/api/design/versions/3/export?format=png&target=checkout&theme=dark');
		expect(made).toMatchObject({ ok: true, name: 'checkout-v3.png', size: 4 });
	});

	it('names the file after the version when the answer doesn’t', async () => {
		const fetcher = async () => new Response(new Uint8Array(3), { headers: { 'content-type': 'video/mp4' } });
		expect(await exportVersion('s1', 2, 'mp4', fetcher as typeof fetch)).toMatchObject({ ok: true, name: 'version-2.mp4' });
	});

	it('says it failed, with the backend’s words, when it couldn’t be made or reached', async () => {
		const refused = async () => Response.json({ error: 'chromium is not available' }, { status: 503 });
		expect(await exportVersion('s1', 4, 'pptx', refused as typeof fetch)).toEqual({ ok: false, reason: 'chromium is not available' });
		const offline = async () => {
			throw new TypeError('fetch failed');
		};
		expect(await exportVersion('s1', 4, 'pptx', offline as typeof fetch)).toEqual({ ok: false, reason: null });
	});
});

describe('a file’s size', () => {
	it('reads in bytes, kilobytes or megabytes, its number and unit kept on one line', () => {
		expect(fileSize(900)).toBe('900\u00a0B');
		expect(fileSize(2048)).toBe('2\u00a0KB');
		expect(fileSize(2.4 * 1024 * 1024)).toBe('2.4\u00a0MB');
	});
});

describe('exporting with the pen’s toasts', async () => {
	const { toasts } = await import('$lib/ds/overlays/toasts.svelte');
	const { exportWithToasts } = await import('./studioExport');

	it('says it’s making the file, then offers it to download with its name and size', async () => {
		toasts.clear();
		let finish: (response: Response) => void = () => {};
		const fetcher = () => new Promise<Response>((resolve) => (finish = resolve));
		const done = exportWithToasts('s1', 4, 'pdf', fetcher as typeof fetch);
		expect(toasts.items.map((toast) => [toast.kind, toast.title, toast.detail])).toEqual([['info', 'Making the PDF', 'version 4 · you can keep working']]);
		finish(file(2.4 * 1024 * 1024));
		await done;
		expect(toasts.items.map((toast) => [toast.kind, toast.title, toast.detail, toast.action?.label])).toEqual([['success', 'Your PDF is ready', 'pitch-deck-for-the-bank-v4.pdf · 2.4\u00a0MB', 'Download']]);
	});

	it('says plainly that it failed, with the reason, and offers to try again', async () => {
		toasts.clear();
		const refused = async () => Response.json({ error: 'render timed out' }, { status: 504 });
		await exportWithToasts('s1', 4, 'pptx', refused as typeof fetch);
		expect(toasts.items.map((toast) => [toast.kind, toast.title, toast.detail, toast.action?.label])).toEqual([['error', 'Couldn’t make the PowerPoint file', 'render timed out · Nothing was charged.', 'Try again']]);
		toasts.clear();
	});
});
