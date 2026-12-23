import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { boardSaver, type BoardDraft, type SaveStatus } from './board-saver';

const draft = (title: string): BoardDraft => ({ title, template: 'six', tiles: [] });

describe('boardSaver', () => {
	let sent: (BoardDraft & { version: number })[];
	let seen: SaveStatus[];
	let answer: () => Promise<object>;
	const start = () => boardSaver(1, async (body) => (sent.push(body), (await answer()) as never), (status) => seen.push(status));

	beforeEach(() => {
		vi.useFakeTimers();
		[sent, seen] = [[], []];
		answer = async () => ({ version: sent.length + 1 });
	});
	afterEach(() => void vi.useRealTimers());

	it('sends the last of several quick changes, with the version it knows', async () => {
		const saver = start();
		saver.change(draft('a'));
		saver.change(draft('ab'));
		await vi.runAllTimersAsync();
		saver.change(draft('abc'));
		await vi.runAllTimersAsync();
		expect(sent.map(({ title, version }) => [title, version])).toEqual([['ab', 1], ['abc', 2]]);
		expect(seen.at(-1)).toEqual({ name: 'saved' });
	});

	it('never sends two at once, and sends what changed meanwhile', async () => {
		let finish = () => {};
		answer = () => new Promise((done) => (finish = () => done({ version: sent.length + 1 })));
		const saver = start();
		saver.change(draft('a'));
		await vi.runAllTimersAsync();
		saver.change(draft('b'));
		await vi.runAllTimersAsync();
		expect(sent).toHaveLength(1);
		finish();
		await vi.runAllTimersAsync();
		expect(sent.map(({ title, version }) => [title, version])).toEqual([['a', 1], ['b', 2]]);
	});

	it('keeps a change that could not be saved, and tries it again', async () => {
		const saver = start();
		answer = () => Promise.reject(new Error('offline'));
		saver.change(draft('a'));
		await vi.runAllTimersAsync();
		expect(seen.at(-1)).toEqual({ name: 'failed', problem: 'Couldn’t save. Check your connection.' });
		answer = async () => ({ version: 2 });
		await saver.flush();
		expect(sent.at(-1)).toMatchObject({ title: 'a', version: 1 });
		expect(seen.at(-1)).toEqual({ name: 'saved' });
	});

	it('says why the site refused a change, and stops when someone else changed the board', async () => {
		const saver = start();
		answer = async () => ({ problem: 'Give the moodboard a title.' });
		saver.change(draft(''));
		await vi.runAllTimersAsync();
		expect(seen.at(-1)).toEqual({ name: 'failed', problem: 'Give the moodboard a title.' });
		answer = async () => ({ isStale: true });
		saver.change(draft('a'));
		await vi.runAllTimersAsync();
		saver.change(draft('b'));
		await vi.runAllTimersAsync();
		expect(seen.at(-1)).toEqual({ name: 'stale' });
		expect(sent.map(({ title }) => title)).toEqual(['', 'a']);
	});

	it('knows when a change has not reached the site yet', async () => {
		let finish = () => {};
		answer = () => new Promise((done) => (finish = () => done({ version: 2 })));
		const saver = start();
		expect(saver.hasUnsaved()).toBe(false);
		saver.change(draft('a'));
		expect(saver.hasUnsaved()).toBe(true);
		await vi.runAllTimersAsync();
		expect(saver.hasUnsaved()).toBe(true);
		finish();
		await vi.runAllTimersAsync();
		expect(saver.hasUnsaved()).toBe(false);
	});

	it('has nothing left to save once someone else changed the board', async () => {
		const saver = start();
		answer = async () => ({ isStale: true });
		saver.change(draft('a'));
		await vi.runAllTimersAsync();
		expect(saver.hasUnsaved()).toBe(false);
	});
});
