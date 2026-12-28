import { describe, expect, it, vi } from 'vitest';

const projectFile = vi.fn();
const saveProjectFile = vi.fn();
const deleteProjectFile = vi.fn();
vi.mock('$lib/server/workspace', () => ({
	projectFile: (...args: unknown[]) => projectFile(...args),
	saveProjectFile: (...args: unknown[]) => saveProjectFile(...args),
	deleteProjectFile: (...args: unknown[]) => deleteProjectFile(...args)
}));

const { GET, PUT, DELETE } = await import('./+server');

const get = (path: string) => GET({ url: new URL(`http://localhost/projects/p1/file?path=${encodeURIComponent(path)}`), params: { id: 'p1' } } as never) as Promise<Response>;

describe('a project file for the code view', () => {
	it('comes with its lines highlighted for the code view', async () => {
		projectFile.mockResolvedValue({ path: 'src/lib/total.ts', content: 'const price = 249000;', binary: false });
		const body = await (await get('src/lib/total.ts')).json();
		expect(body.content).toBe('const price = 249000;');
		const tokens = body.lines[0] as { text: string; kind?: string }[];
		expect(tokens.map((token) => token.text).join('')).toBe('const price = 249000;');
		expect(tokens.find((token) => token.text === 'const')?.kind).toBe('keyword');
		expect(tokens.find((token) => token.text === '249000')?.kind).toBe('number');
	});

	it('leaves the colouring to a browser that asks for the text alone, on reading and on saving', async () => {
		projectFile.mockResolvedValue({ path: 'src/lib/total.ts', content: 'const price = 249000;', binary: false });
		const read = await GET({ url: new URL('http://localhost/projects/p1/file?path=src/lib/total.ts&plain=1'), params: { id: 'p1' } } as never);
		expect(await read.json()).toEqual({ path: 'src/lib/total.ts', content: 'const price = 249000;', binary: false });
		saveProjectFile.mockResolvedValue({ ok: true });
		const request = new Request('http://localhost/projects/p1/file', { method: 'PUT', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ path: 'src/app.ts', content: 'let a;', plain: true }) });
		expect(await (await PUT({ request, params: { id: 'p1' } } as never)).json()).toEqual({ ok: true, path: 'src/app.ts', content: 'let a;' });
	});

	it('sends a binary file without lines', async () => {
		projectFile.mockResolvedValue({ path: 'logo.png', binary: true });
		expect((await (await get('logo.png')).json()).lines).toBeUndefined();
	});

	it('refuses a path that leaves the project', async () => {
		expect((await get('../secrets')).status).toBe(400);
	});

	it('saves a file via PUT and returns highlighted lines', async () => {
		saveProjectFile.mockResolvedValue({ ok: true });
		const request = new Request('http://localhost/projects/p1/file', {
			method: 'PUT',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ path: 'src/app.ts', content: 'export const ok = true;' })
		});
		const response = await PUT({ request, params: { id: 'p1' } } as never);
		expect(response.status).toBe(200);
		const body = await response.json();
		expect(body.ok).toBe(true);
		expect(body.lines).toHaveLength(1);
		expect(saveProjectFile).toHaveBeenCalledWith(expect.anything(), 'p1', 'src/app.ts', 'export const ok = true;', undefined);
	});

	it('deletes a file via DELETE and rejects invalid paths', async () => {
		deleteProjectFile.mockResolvedValue({ ok: true });
		const okRes = await DELETE({ url: new URL('http://localhost/projects/p1/file?path=src/old.ts'), params: { id: 'p1' } } as never);
		expect(okRes.status).toBe(200);
		expect(deleteProjectFile).toHaveBeenCalledWith(expect.anything(), 'p1', 'src/old.ts');

		const badRes = await DELETE({ url: new URL('http://localhost/projects/p1/file?path=../bad'), params: { id: 'p1' } } as never);
		expect(badRes.status).toBe(400);
	});
});
