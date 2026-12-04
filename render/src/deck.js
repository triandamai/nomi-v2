// A deck to a PDF (Chromium prints it: the runtime's print styles make each slide one page) or to a
// PowerPoint (a picture of each slide at 1920 x 1080 in its preview mode, with its speaker notes).
// Chromium is started here as the job user and driven over its DevTools port, because a browser
// Playwright launches itself would run as the service. Only the deck's own files load: anything
// from the network is refused (the service has none anyway).
import { spawn } from 'node:child_process';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { chromium } from 'playwright-core';
import PptxGenJS from 'pptxgenjs';
import { RenderError, jobEnv, jobUser } from './run.js';

const WIDTH = 1920;
const HEIGHT = 1080;
const NOTES = '.notes, aside.notes, .speaker-notes';
const START_TIMEOUT = 20_000;
export const DECK_TIMEOUT = 120_000;

/** Starts Chromium as the job user and resolves with its DevTools address and the process. */
function startChromium(dir) {
	const executable = process.env.CHROMIUM_PATH || chromium.executablePath();
	const args = [
		'--headless=new',
		'--remote-debugging-port=0',
		`--user-data-dir=${join(dir, '.chromium')}`,
		'--no-first-run',
		'--no-default-browser-check',
		'--disable-gpu',
		'--hide-scrollbars',
		'--font-render-hinting=none',
		'--disable-background-networking',
		'--disable-component-update',
		'--disable-sync',
		// The deck reaches nothing outside its folder, even before the routes below are in place.
		'--proxy-server=127.0.0.1:9',
		'--proxy-bypass-list=<-loopback>',
	];
	// In the image the job user has no namespaces for Chromium's own sandbox; the job user, its empty
	// environment and the service's lack of network stand in for it.
	if (process.env.CHROMIUM_NO_SANDBOX === '1') args.push('--no-sandbox');
	args.push('about:blank');
	const child = spawn(executable, args, { env: jobEnv(dir), stdio: ['ignore', 'ignore', 'pipe'], detached: true, ...(jobUser() ?? {}) });
	return new Promise((resolve, reject) => {
		let seen = '';
		const timer = setTimeout(() => reject(new RenderError('the browser didn’t start', seen)), START_TIMEOUT);
		child.on('error', (error) => {
			clearTimeout(timer);
			reject(new RenderError('the browser couldn’t start', String(error)));
		});
		child.stderr.on('data', (chunk) => {
			seen += chunk;
			const found = /DevTools listening on (ws:\/\/\S+)/.exec(seen);
			if (found) {
				clearTimeout(timer);
				resolve({ endpoint: found[1], child });
			}
		});
	});
}

async function withDeck(dir, use) {
	const { endpoint, child } = await startChromium(dir);
	const browser = await chromium.connectOverCDP(endpoint);
	try {
		const context = await browser.newContext({ viewport: { width: WIDTH, height: HEIGHT }, reducedMotion: 'reduce' });
		const page = await context.newPage();
		await page.route('**/*', (route) => (route.request().url().startsWith('file:') ? route.continue() : route.abort()));
		return await use(page, pathToFileURL(join(dir, 'index.html')).href);
	} finally {
		await browser.close().catch(() => {});
		try {
			process.kill(-child.pid, 'SIGKILL');
		} catch {
			// Already gone.
		}
	}
}

// What the print styles leave off a page is left off a slide's picture too: the progress bar, the
// deck's header and footer, the notes overlay.
const CHROME = '.deck-header,.deck-footer,.progress-bar,.notes-overlay,.overview{display:none!important}';
const SETTLE_MS = 5_000;

/** Opens the deck at `url` and waits for its fonts and for every entrance and transition to end. */
async function open(page, url) {
	await page.goto(url, { waitUntil: 'load', timeout: 30_000 });
	await page.addStyleTag({ content: CHROME });
	await page.evaluate(async (limit) => {
		await document.fonts.ready;
		// The runtime shows a slide a frame or two after load; its animations start then.
		await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
		const ending = document.getAnimations().filter((animation) => Number.isFinite(animation.effect?.getComputedTiming().endTime));
		await Promise.race([Promise.all(ending.map((animation) => animation.finished.catch(() => {}))), new Promise((done) => setTimeout(done, limit))]);
	}, SETTLE_MS);
}

async function slidesOf(page) {
	const slides = await page.$$eval('.deck > section.slide', (sections, selector) => sections.map((section) => [...section.querySelectorAll(selector)].map((note) => note.textContent.trim()).join('\n\n')), NOTES);
	if (!slides.length) throw new RenderError('the deck has no slides (.deck > section.slide)');
	return slides;
}

export async function deckPdf(dir) {
	return withDeck(dir, async (page, url) => {
		await open(page, url);
		await slidesOf(page);
		await page.emulateMedia({ media: 'print' });
		const pdf = await page.pdf({ width: `${WIDTH}px`, height: `${HEIGHT}px`, printBackground: true, margin: { top: '0', right: '0', bottom: '0', left: '0' } });
		return { bytes: Buffer.from(pdf), contentType: 'application/pdf', extension: 'pdf' };
	});
}

export async function deckPptx(dir, title) {
	return withDeck(dir, async (page, url) => {
		await open(page, url);
		const notes = await slidesOf(page);
		const pptx = new PptxGenJS();
		pptx.layout = 'LAYOUT_WIDE';
		if (title) pptx.title = title;
		for (let index = 0; index < notes.length; index += 1) {
			await open(page, `${url}?preview=${index}`);
			const picture = await page.screenshot({ type: 'png', clip: { x: 0, y: 0, width: WIDTH, height: HEIGHT } });
			const slide = pptx.addSlide();
			slide.addImage({ data: `image/png;base64,${picture.toString('base64')}`, x: 0, y: 0, w: '100%', h: '100%' });
			if (notes[index]) slide.addNotes(notes[index]);
		}
		const bytes = await pptx.write({ outputType: 'nodebuffer' });
		return { bytes: Buffer.from(bytes), contentType: 'application/vnd.openxmlformats-officedocument.presentationml.presentation', extension: 'pptx' };
	});
}
