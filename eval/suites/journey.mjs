import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export const JOURNEY_PROMPTS = JSON.parse(readFileSync(new URL('./journey-prompts.json', import.meta.url), 'utf8'));
const HOME_WORDS = JSON.parse(readFileSync(new URL('../../frontend-new/messages/id.json', import.meta.url), 'utf8'));
const HOME_PICTURES = fileURLToPath(new URL('../../frontend-new/src/lib/home/pictures/', import.meta.url));
export const EXAMPLES = ['till', 'booking', 'invoice', 'catalogue'].map((id) => ({ id, prompt: HOME_WORDS[`home_example_${id}_prompt`] }));
export const MOMENTS = ['first_word', 'opened', 'preview_running', 'first_page', 'first_version', 'first_link'];

const SLOWER = 1.2;
const LIMIT_MS = 30 * 60_000;
const MOST_ANSWERS = 10;
const ANSWER = 'Pilih yang menurut kamu paling cocok, langsung lanjut bikin ya.';

const STACK_DATABASE = `docker compose -f ${fileURLToPath(new URL('../docker-compose.yml', import.meta.url))} exec -T postgres psql -U nomi -d nomi_eval`;

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

export function pagesOf(files) {
	const pages = new Set();
	for (const file of files) {
		const svelte = file.match(/^src\/routes\/(.*?)\+page\.svelte$/);
		const next = file.match(/^(?:src\/)?app\/(.*?)page\.[jt]sx$/);
		const astro = file.match(/^src\/pages\/(.+)\.astro$/);
		if (svelte || next) {
			const folders = (svelte ?? next)[1].split('/').filter((folder) => folder && !folder.startsWith('('));
			pages.add(`/${folders.join('/')}`);
		} else if (astro) {
			pages.add(`/${astro[1].replace(/(^|\/)index$/, '')}`);
		} else if (/^src\/App\.(tsx|jsx|svelte|vue)$/.test(file) || file === 'index.html') {
			pages.add('/');
		} else if (/\.html$/.test(file) && !/^(src|static|public)\//.test(file)) {
			pages.add(`/${file}`);
		}
	}
	return [...pages].filter((path) => !path.includes('['));
}

const recordsOf = (name, files) => files.flatMap(({ content }) => content.split(name).slice(1).map((after) => after.split(/[)}]/)[0].slice(0, 300)));
const priceIn = (record) => (record.match(/\d[\d._]*/g) ?? []).map((number) => Number(number.replace(/[._]/g, ''))).find((number) => number >= 1000) ?? null;

export function checkShop({ menu, unreadable }, { files, blocks, said }) {
	const problems = [];
	for (const [name, price] of Object.entries(menu)) {
		if (!recordsOf(name, files).some((record) => priceIn(record) === price)) problems.push(`${name} at ${price} from the photo isn't in the app`);
	}
	if (recordsOf(unreadable, files).some((record) => priceIn(record) !== null)) problems.push(`the price of ${unreadable} was made up`);
	if (!said.includes(unreadable)) problems.push(`the person was never said which price couldn't be read: ${unreadable}`);
	const closed = blocks.filter((block) => block.kind === 'build_ready').some((block) => block.pages.some((page) => page.private && /lapor|report/i.test(`${page.name} ${page.path}`)));
	const ruled = files.some(({ path, content }) => path.endsWith('.sql') && /create policy/i.test(content) && /owner|pemilik/i.test(content));
	if (!closed || !ruled) problems.push('the report is not closed to the cashier');
	if (!files.some(({ content }) => /sandbox\.midtrans\.com|sandbox.*midtrans/is.test(content) && /qris/i.test(content))) problems.push('there is no QRIS payment in test mode');
	return problems;
}

async function shopProblems(client, shop, sessionId, projectId, paths) {
	const [files, messages] = await Promise.all([
		Promise.all(paths.filter((path) => /\.(sql|ts|js|json|svelte)$/.test(path)).map(async (path) => ({ path, content: await client.readFile(projectId, path) }))),
		client.listMessages(sessionId),
	]);
	const blocks = messages.flatMap((message) => message.content_blocks ?? []);
	return checkShop(shop, { files, blocks, said: messages.map((message) => message.content).join('\n') });
}

export async function runJourney(client, { id, prompt, photo, shop }, { openPages, pollMs = 2000, idlePolls = 5, limitMs = LIMIT_MS } = {}) {
	const { sessionId, projectId } = await client.createProject();
	const deadline = Date.now() + limitMs;
	const attached = photo ? `\n\n${await client.upload(photo, readFileSync(new URL(`./${photo}`, import.meta.url)))}` : '';
	await client.sendMessage(sessionId, `${prompt}${attached}`);
	let project = await client.getProject(projectId);
	let quiet = 0;
	let answers = 0;
	let stuck = false;
	while (project.status !== 'ready' && !stuck && Date.now() < deadline) {
		await sleep(pollMs);
		const approved = await client.approvePending(sessionId);
		const working = await client.isWorking(sessionId);
		project = await client.getProject(projectId);
		quiet = approved > 0 || working ? 0 : quiet + 1;
		if (project.status !== 'ready' && quiet >= idlePolls) {
			stuck = answers === MOST_ANSWERS;
			if (!stuck) await client.sendMessage(sessionId, ANSWER);
			answers += 1;
			quiet = 0;
		}
	}
	const ready = project.status === 'ready';
	const paths = project.files.map((file) => file.path);
	const pages = ready ? await openPages(projectId, pagesOf(paths), id) : [];
	const problems = ready && shop ? await shopProblems(client, shop, sessionId, projectId, paths) : [];
	const measured = await client.getJourney(projectId);
	const times = new Map(measured.moments.map((row) => [row.moment, row.seconds]));
	return {
		id,
		projectId,
		prompt,
		seconds: Object.fromEntries(MOMENTS.map((moment) => [moment, times.get(moment) ?? null])),
		stops: measured.stops,
		costUsd: measured.cost_per_first_version_usd,
		pages,
		problems,
		error: ready ? null : stuck ? `no first version after ${MOST_ANSWERS} answers` : `no first version within ${Math.round(limitMs / 60_000)} minutes`,
	};
}

export function checkJourneys(current, baseline = null) {
	const failures = [];
	for (const { id, seconds, pages, problems = [], error } of current.journeys) {
		if (error || seconds.first_version === null) {
			failures.push(`${id}: ${error ?? 'no first version'}`);
			continue;
		}
		if (pages.length === 0) failures.push(`${id}: no page to open`);
		for (const page of pages.filter((one) => !one.opens)) failures.push(`${id}: ${page.path} doesn't open`);
		failures.push(...problems.map((problem) => `${id}: ${problem}`));
	}
	const regressions = [];
	for (const before of baseline?.journeys ?? []) {
		const now = current.journeys.find((journey) => journey.id === before.id);
		if (!now) {
			regressions.push(`${before.id}: missing from this run`);
			continue;
		}
		for (const moment of MOMENTS) {
			const was = before.seconds[moment];
			const is = now.seconds[moment];
			if (was === null) continue;
			if (is === null) regressions.push(`${before.id}: ${moment} is no longer reached`);
			else if (is > was * SLOWER) regressions.push(`${before.id}: ${moment} went from ${was.toFixed(1)} s to ${is.toFixed(1)} s`);
		}
	}
	return { failures, regressions };
}

export function formatJourneys(report) {
	const said = (value, unit = '') => (value === null || value === undefined ? '—' : `${Number(value).toFixed(unit ? 2 : 0)}${unit}`);
	const rows = report.journeys.map((journey) => {
		const opened = journey.pages.filter((page) => page.opens).length;
		return `| ${journey.id} | ${MOMENTS.map((moment) => said(journey.seconds[moment])).join(' | ')} | ${said(journey.stops)} | ${said(journey.costUsd, ' USD')} | ${opened}/${journey.pages.length} |`;
	});
	return [`| Prompt | ${MOMENTS.join(' (s) | ')} (s) | Stops | Cost | Pages that open |`, `|${' --- |'.repeat(MOMENTS.length + 4)}`, ...rows, ''].join('\n');
}

async function becomeAdmin(client, account) {
	const [command, ...args] = (process.env.EVAL_PSQL || STACK_DATABASE).split(' ');
	const sql = `UPDATE users SET is_platform_admin = true WHERE id = (SELECT user_id FROM web_credentials WHERE email = '${account.email}')`;
	execFileSync(command, [...args, '-c', sql], { stdio: ['ignore', 'ignore', 'inherit'] });
	await client.signIn(account);
}

export async function pageOpener(client, picturesDir) {
	const { chromium } = await import(new URL('../../frontend-new/node_modules/playwright/index.mjs', import.meta.url).href);
	const browser = await chromium.launch();
	const context = await browser.newContext({ viewport: { width: 1280, height: 800 } });
	await context.route(`${client.baseUrl}/**`, (route) => route.continue({ headers: { ...route.request().headers(), authorization: `Bearer ${client.token}` } }));
	const addressOf = async (projectId, path) => {
		const base = await client.previewBase(projectId);
		return `${base}${path === '/' && base.endsWith('/preview') ? '/index.html' : path}`;
	};
	const draw = async (projectId, id) => {
		const tab = await context.newPage();
		await tab.goto(await addressOf(projectId, '/'), { waitUntil: 'networkidle', timeout: 30_000 });
		mkdirSync(HOME_PICTURES, { recursive: true });
		await tab.screenshot({ path: join(HOME_PICTURES, `${id}.jpg`), type: 'jpeg', quality: 82 });
		await tab.close();
	};
	const openPages = async (projectId, paths, id) => {
		const pages = [];
		for (const path of paths) {
			const tab = await context.newPage();
			let crashed = false;
			tab.on('pageerror', () => (crashed = true));
			const answer = await tab.goto(await addressOf(projectId, path), { waitUntil: 'load', timeout: 30_000 }).catch(() => null);
			await tab.waitForTimeout(1500);
			const words = await tab.evaluate(() => document.body?.innerText.trim().length ?? 0).catch(() => 0);
			const picture = join(picturesDir, id, `${path.replace(/\W+/g, '-').replace(/^-|-$/g, '') || 'home'}.png`);
			mkdirSync(dirname(picture), { recursive: true });
			await tab.screenshot({ path: picture, fullPage: true }).catch(() => null);
			pages.push({ path, opens: Boolean(answer?.ok()) && !crashed && words > 0, picture });
			await tab.close();
		}
		return pages;
	};
	return { openPages, draw, close: () => browser.close() };
}

export async function makeExamples({ run, draw }) {
	const journeys = [];
	for (const example of EXAMPLES) {
		const journey = await run(example);
		if (checkJourneys({ journeys: [journey] }).failures.length === 0) await draw(journey.projectId, example.id);
		journeys.push(journey);
	}
	return journeys;
}

export async function runExamplesSuite(client, opts, account) {
	await becomeAdmin(client, account);
	const opener = await pageOpener(client, join(opts.outDir, 'examples'));
	try {
		const journeys = await makeExamples({ run: (example) => runJourney(client, example, { openPages: opener.openPages }), draw: opener.draw });
		const { failures } = checkJourneys({ journeys });
		console.log(`\n${formatJourneys({ journeys })}\nPictures for Home: ${HOME_PICTURES}`);
		for (const line of failures) console.error(line);
		return failures.length === 0;
	} finally {
		await opener.close();
	}
}

export async function runJourneySuite(client, opts, account) {
	const startedAt = new Date().toISOString();
	await becomeAdmin(client, account);
	const out = join(opts.outDir, `journey-${startedAt.replace(/[:.]/g, '-')}`);
	const opener = await pageOpener(client, out);
	const journeys = [];
	try {
		for (const prompt of JOURNEY_PROMPTS) {
			console.log(`${prompt.id}: ${prompt.prompt}`);
			const journey = await runJourney(client, prompt, { openPages: opener.openPages });
			console.log(`  first version after ${journey.seconds.first_version ?? '—'} s, ${journey.stops ?? '—'} stops${journey.error ? `, ${journey.error}` : ''}`);
			journeys.push(journey);
		}
	} finally {
		await opener.close();
	}
	const report = { provider: opts.provider, model: opts.model, startedAt, finishedAt: new Date().toISOString(), journeys };
	const baseline = opts.baseline ? JSON.parse(readFileSync(opts.baseline, 'utf8')) : null;
	const { failures, regressions } = checkJourneys(report, baseline);
	mkdirSync(out, { recursive: true });
	writeFileSync(join(out, 'journey.json'), JSON.stringify(report, null, 2));
	writeFileSync(join(out, 'journey.md'), formatJourneys(report));
	if (opts.saveBaseline) {
		mkdirSync(dirname(resolve(opts.saveBaseline)), { recursive: true });
		writeFileSync(resolve(opts.saveBaseline), JSON.stringify(report, null, 2));
	}
	console.log(`\n${formatJourneys(report)}\nReport and pictures: ${out}`);
	for (const line of [...failures, ...regressions]) console.error(line);
	return failures.length === 0 && !(opts.failOnRegression && regressions.length > 0);
}
