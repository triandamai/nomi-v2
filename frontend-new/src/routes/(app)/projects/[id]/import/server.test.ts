import { describe, expect, it, vi } from 'vitest';

const importProjectFiles = vi.fn();
const importProjectArchive = vi.fn();
const importProjectGithub = vi.fn();
const importProjectUrl = vi.fn();

vi.mock('$lib/server/workspace', () => ({
	importProjectFiles: (...args: unknown[]) => importProjectFiles(...args),
	importProjectArchive: (...args: unknown[]) => importProjectArchive(...args),
	importProjectGithub: (...args: unknown[]) => importProjectGithub(...args),
	importProjectUrl: (...args: unknown[]) => importProjectUrl(...args)
}));

const { POST } = await import('./+server');

describe('project code import route', () => {
	it('imports uploaded files batch', async () => {
		importProjectFiles.mockResolvedValue({ ok: true, imported: 2, skipped: 0, stack: 'sveltekit' });
		const request = new Request('http://localhost/projects/p1/import', {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ mode: 'files', files: [{ path: 'a.ts', content: 'export {};' }], finish: true })
		});
		const res = await POST({ request, params: { id: 'p1' } } as never);
		expect(res.status).toBe(200);
		expect(importProjectFiles).toHaveBeenCalled();
	});

	it('imports from a URL link', async () => {
		importProjectUrl.mockResolvedValue({ ok: true, imported: 1, skipped: 0, stack: 'static' });
		const request = new Request('http://localhost/projects/p1/import', {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ mode: 'url', url: 'https://example.com/app.ts', path: 'src/app.ts' })
		});
		const res = await POST({ request, params: { id: 'p1' } } as never);
		expect(res.status).toBe(200);
		expect(importProjectUrl).toHaveBeenCalledWith(expect.anything(), 'p1', 'https://example.com/app.ts', 'src/app.ts');
	});

	it('imports from a GitHub repo', async () => {
		importProjectGithub.mockResolvedValue({ ok: true, imported: 12, skipped: 1, stack: 'sveltekit' });
		const request = new Request('http://localhost/projects/p1/import', {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ mode: 'github', repo: 'acme/demo', ref: 'main' })
		});
		const res = await POST({ request, params: { id: 'p1' } } as never);
		expect(res.status).toBe(200);
		expect(importProjectGithub).toHaveBeenCalledWith(expect.anything(), 'p1', 'acme/demo', 'main');
	});

	it('imports a raw .zip archive', async () => {
		importProjectArchive.mockResolvedValue({ ok: true, imported: 4, skipped: 0, stack: 'static' });
		const request = new Request('http://localhost/projects/p1/import', {
			method: 'POST',
			headers: { 'content-type': 'application/zip' },
			body: new Uint8Array([80, 75, 3, 4])
		});
		const res = await POST({ request, params: { id: 'p1' } } as never);
		expect(res.status).toBe(200);
		expect(importProjectArchive).toHaveBeenCalled();
	});
});
