import { describe, expect, it } from 'vitest';
import { fileBeingWritten } from './partialJson';

describe('fileBeingWritten', () => {
	it('gives the path and how many lines are written so far', () => {
		expect(fileBeingWritten('{"project_id":"p","path":"src/routes/menu/+page.svelte","content":"<h1>\\nMenu\\n')).toEqual({ path: 'src/routes/menu/+page.svelte', lines: 3 });
	});

	it('knows the path before any content', () => {
		expect(fileBeingWritten('{"path":"src/app.css"')).toEqual({ path: 'src/app.css', lines: 0 });
	});

	it('follows the last file of several', () => {
		const json = '{"files": [{"path": "a.ts", "content": "one\\ntwo"}, {"path": "b.ts", "content": "satu';
		expect(fileBeingWritten(json)).toEqual({ path: 'b.ts', lines: 1 });
	});

	it('waits while the path itself is half there', () => {
		expect(fileBeingWritten('{"path":"src/rou')).toBeNull();
		expect(fileBeingWritten('')).toBeNull();
	});

	it('isn’t fooled by the same words inside a file, or by a written backslash', () => {
		const json = '{"path":"data.json","content":"{\\"path\\": \\"lain.ts\\"}\\nC:\\\\nota';
		expect(fileBeingWritten(json)).toEqual({ path: 'data.json', lines: 2 });
	});

	it('takes the content whichever comes first', () => {
		expect(fileBeingWritten('{"content":"a\\nb","path":"x.ts"}')).toEqual({ path: 'x.ts', lines: 0 });
	});
});
