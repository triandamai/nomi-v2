import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const navigating = vi.hoisted(() => ({ to: null as null | { url: URL } }));
const invalidate = vi.hoisted(() => vi.fn(async () => {}));
vi.mock('$app/state', () => ({ navigating }));
vi.mock('$app/navigation', () => ({ invalidate }));

const { refreshInBackground } = await import('./refresh');

describe('refreshInBackground', () => {
	beforeEach(() => {
		navigating.to = null;
		invalidate.mockClear();
	});

	it('loads the page data again when nothing else is loading', async () => {
		await refreshInBackground('app:projects');
		expect(invalidate).toHaveBeenCalledWith('app:projects');
	});

	it('leaves alone a page the person is already on their way to', async () => {
		navigating.to = { url: new URL('http://localhost/projects/p1?open=settings') };
		await refreshInBackground('app:projects');
		expect(invalidate).not.toHaveBeenCalled();
	});
});

function sourceFiles(dir: string): string[] {
	return readdirSync(dir).flatMap((name) => {
		const path = join(dir, name);
		if (statSync(path).isDirectory()) return sourceFiles(path);
		return /\.(svelte|ts)$/.test(name) && !/\.test\.ts$/.test(name) ? [path] : [];
	});
}

function intervalBodies(text: string): string[] {
	const bodies: string[] = [];
	for (let start = text.indexOf('setInterval('); start >= 0; start = text.indexOf('setInterval(', start + 1)) {
		let depth = 0;
		let end = start + 'setInterval'.length;
		do {
			if (text[end] === '(') depth += 1;
			if (text[end] === ')') depth -= 1;
			end += 1;
		} while (depth > 0 && end < text.length);
		bodies.push(text.slice(start, end));
	}
	return bodies;
}

describe('polling', () => {
	it('never reloads page data on a timer without letting a navigation finish first', () => {
		const offenders = sourceFiles('src').filter((file) =>
			intervalBodies(readFileSync(file, 'utf8')).some((body) => /\binvalidate(All)?\(/.test(body)),
		);
		expect(offenders).toEqual([]);
	});
});
