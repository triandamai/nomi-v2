import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import { JOURNEY_PROMPTS, MOMENTS, checkJourneys, formatJourneys, pagesOf, runJourney } from './journey.mjs';

const seconds = { first_word: 4, opened: 6, preview_running: 90, first_page: 200, first_version: 600, first_link: null };
const journey = (changes = {}) => ({ id: 'kasir', prompt: 'Bikin web kasir', seconds, stops: 2, costUsd: 0.4, pages: [{ path: '/', opens: true }], error: null, ...changes });
const report = (changes) => ({ journeys: [journey(changes)] });

describe('the journey from prompt to first version', () => {
	it('runs the five prompts', () => {
		assert.equal(JOURNEY_PROMPTS.length, 5);
		assert.equal(JOURNEY_PROMPTS[0].prompt, 'Bikin web kasir buat warung kopi aku, ada menu, keranjang, sama laporan harian');
	});

	it('a_slower_run_fails_against_the_baseline', () => {
		for (const moment of MOMENTS.filter((name) => seconds[name] !== null)) {
			const slower = { ...seconds, [moment]: seconds[moment] * 1.21 };
			assert.equal(checkJourneys(report({ seconds: slower }), report()).regressions.length, 1, moment);
			const almost = { ...seconds, [moment]: seconds[moment] * 1.19 };
			assert.deepEqual(checkJourneys(report({ seconds: almost }), report()).regressions, [], moment);
		}
	});

	it('a_moment_that_is_no_longer_reached_fails_against_the_baseline', () => {
		const { regressions } = checkJourneys(report({ seconds: { ...seconds, first_page: null } }), report());
		assert.equal(regressions.length, 1);
		assert.match(regressions[0], /first_page/);
	});

	it('a_prompt_missing_from_the_run_fails_against_the_baseline', () => {
		assert.equal(checkJourneys({ journeys: [] }, report()).regressions.length, 1);
	});

	it('a_page_that_does_not_open_fails_the_run', () => {
		assert.deepEqual(checkJourneys(report()).failures, []);
		const { failures } = checkJourneys(report({ pages: [{ path: '/', opens: true }, { path: '/laporan', opens: false }] }));
		assert.equal(failures.length, 1);
		assert.match(failures[0], /\/laporan/);
		assert.equal(checkJourneys(report({ pages: [] })).failures.length, 1);
	});

	it('a_run_without_a_first_version_fails', () => {
		const { failures } = checkJourneys(report({ seconds: { ...seconds, first_version: null } }));
		assert.equal(failures.length, 1);
	});

	it('finds the pages a person can open', () => {
		const pages = pagesOf(['src/routes/+page.svelte', 'src/routes/(shop)/laporan/+page.svelte', 'src/routes/menu/[id]/+page.svelte', 'src/lib/Cart.svelte', 'package.json']);
		assert.deepEqual(pages, ['/', '/laporan']);
		assert.deepEqual(pagesOf(['index.html', 'harga/index.html', 'style.css']), ['/', '/harga/index.html']);
		assert.deepEqual(pagesOf(['src/pages/index.astro', 'src/pages/kontak.astro']), ['/', '/kontak']);
		assert.deepEqual(pagesOf(['src/App.tsx']), ['/']);
	});

	it('answers what the crew asks and reads the times when the first version is there', async () => {
		const said = [];
		let asked = 0;
		const client = {
			createProject: async () => ({ sessionId: 's', projectId: 'p' }),
			sendMessage: async (_, text) => said.push(text),
			approvePending: async () => 0,
			isWorking: async () => false,
			getProject: async () => ({ status: (asked += 1) > 2 ? 'ready' : 'building', files: [{ path: 'index.html' }] }),
			getJourney: async () => ({ stops: 1, cost_per_first_version_usd: 0.3, moments: [{ moment: 'first_version', seconds: 12 }] }),
		};
		const done = await runJourney(client, JOURNEY_PROMPTS[0], { openPages: async (_, paths) => paths.map((path) => ({ path, opens: true })), pollMs: 1, idlePolls: 1, limitMs: 1000 });
		assert.equal(said[0], JOURNEY_PROMPTS[0].prompt);
		assert.equal(said.length, 2);
		assert.equal(done.seconds.first_version, 12);
		assert.equal(done.stops, 1);
		assert.deepEqual(done.pages, [{ path: '/', opens: true }]);
		assert.match(formatJourneys({ journeys: [done] }), /kasir/);
	});

	it('stops asking when the crew never gets to building', async () => {
		let said = 0;
		const client = {
			createProject: async () => ({ sessionId: 's', projectId: 'p' }),
			sendMessage: async () => (said += 1),
			approvePending: async () => 0,
			isWorking: async () => false,
			getProject: async () => ({ status: 'planning', files: [] }),
			getJourney: async () => ({ stops: said, cost_per_first_version_usd: null, moments: [] }),
		};
		const done = await runJourney(client, JOURNEY_PROMPTS[0], { openPages: async () => [], pollMs: 1, idlePolls: 1, limitMs: 2000 });
		assert.equal(said, 11);
		assert.match(done.error, /10 answers/);
	});
});
