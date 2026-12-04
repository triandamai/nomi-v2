import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import JSZip from 'jszip';
import { parseJob } from '../src/job.js';
import { renderJob } from '../src/render.js';

// The deck runtime every deck Sora makes runs on, as the backend sends it.
const runtime = process.env.DECK_RUNTIME_DIR || fileURLToPath(new URL('../../backend/crates/nomi-agent-core/assets/deck-runtime/html-ppt/', import.meta.url));
const page = `<!doctype html><html><head><meta charset="utf-8">
<link rel="stylesheet" href="_runtime/html-ppt/base.css"></head><body>
<div class="deck">
<section class="slide"><h1>Warung Bu Sri</h1><aside class="notes">Say hello to the bank.</aside></section>
<section class="slide"><h2>The menu</h2><aside class="notes">Three dishes sell most.</aside></section>
<section class="slide"><h2>Thank you</h2></section>
</div><script src="_runtime/html-ppt/runtime.js"></script></body></html>`;

let files;
before(async () => {
	files = [
		{ path: 'index.html', content: page },
		{ path: '_runtime/html-ppt/base.css', content: await readFile(runtime + 'base.css', 'utf8') },
		{ path: '_runtime/html-ppt/runtime.js', content: await readFile(runtime + 'runtime.js', 'utf8') },
	];
});
after(() => {});

test('a deck prints to a PDF with one 16:9 page a slide', { timeout: 60_000 }, async () => {
	const out = await renderJob(parseJob({ kind: 'deck-pdf', title: 'Pitch', files }));
	assert.equal(out.contentType, 'application/pdf');
	const text = out.bytes.toString('latin1');
	assert.ok(text.startsWith('%PDF-'));
	assert.equal(text.match(/\/Type\s*\/Page[^s]/g)?.length, 3);
	// 1920 x 1080 CSS pixels are 1440 x 810 points.
	assert.match(text, /\/MediaBox\s*\[\s*0\s+0\s+1440\s+810\s*\]/);
});

test('a deck becomes a PowerPoint: a picture of each slide, with its speaker notes', { timeout: 60_000 }, async () => {
	const out = await renderJob(parseJob({ kind: 'deck-pptx', title: 'Pitch', files }));
	assert.equal(out.contentType, 'application/vnd.openxmlformats-officedocument.presentationml.presentation');
	const zip = await JSZip.loadAsync(out.bytes);
	const slides = Object.keys(zip.files).filter((name) => /^ppt\/slides\/slide\d+\.xml$/.test(name));
	assert.equal(slides.length, 3);
	const notes = await Promise.all(Object.keys(zip.files).filter((name) => /^ppt\/notesSlides\/notesSlide\d+\.xml$/.test(name)).sort().map((name) => zip.file(name).async('string')));
	assert.ok(notes.some((xml) => xml.includes('Say hello to the bank.')));
	assert.ok(notes.some((xml) => xml.includes('Three dishes sell most.')));
	const pictures = Object.keys(zip.files).filter((name) => /^ppt\/media\/.+\.png$/.test(name));
	assert.equal(pictures.length, 3);
});

test('a slide’s picture is taken once its entrance has finished, without the progress bar', { timeout: 60_000 }, async () => {
	const { PNG } = await import('pngjs');
	const fading = `<!doctype html><html><head><meta charset="utf-8"><link rel="stylesheet" href="_runtime/html-ppt/base.css">
<style>body{background:#000}.slide{background:#000}h1{color:#fff;font-size:200px;animation:rise 800ms ease-out both}@keyframes rise{from{opacity:0}to{opacity:1}}</style></head><body>
<div class="deck"><section class="slide"><h1>BRIGHT</h1></section></div><script src="_runtime/html-ppt/runtime.js"></script></body></html>`;
	const out = await renderJob(parseJob({ kind: 'deck-pptx', files: [{ path: 'index.html', content: fading }, ...files.slice(1)] }));
	const zip = await JSZip.loadAsync(out.bytes);
	const name = Object.keys(zip.files).find((file) => /^ppt\/media\/.+\.png$/.test(file));
	const png = PNG.sync.read(await zip.file(name).async('nodebuffer'));
	let brightest = 0;
	for (let i = 0; i < png.data.length; i += 4) brightest = Math.max(brightest, png.data[i]);
	assert.ok(brightest > 240, `the title is drawn at full strength (brightest ${brightest})`);
	// The runtime's progress bar runs along the foot; it isn't part of the slide.
	const foot = (png.height - 2) * png.width * 4;
	assert.ok(png.data[foot] < 40 && png.data[foot + 1] < 40, 'no progress bar along the foot');
});
