import { spawn, type ChildProcess } from 'node:child_process';
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';

const APP = `
const http = require('node:http');
const zlib = require('node:zlib');
const PAGE = '<!doctype html><html><head><title>Kopi Teduh</title></head><body><h1>Kopi Teduh é</h1></body></html>';
http.createServer((request, response) => {
	if (request.url === '/style.css') { response.setHeader('content-type', 'text/css'); return response.end('h1{color:brown}'); }
	if (request.url === '/data') { response.writeHead(200, { 'content-type': 'application/json', 'content-length': 13 }); return response.end('{"menu":"é"}'); }
	if (request.url === '/pieces') { response.writeHead(200, { 'content-type': 'text/html' }); const bytes = Buffer.from(PAGE); response.write(bytes.subarray(0, 20)); setTimeout(() => { response.write(bytes.subarray(20, 60)); response.end(bytes.subarray(60)); }, 20); return; }
	if (request.url === '/zipped' && /gzip/.test(request.headers['accept-encoding'] || '')) { response.writeHead(200, { 'content-type': 'text/html', 'content-encoding': 'gzip' }); return response.end(zlib.gzipSync(PAGE)); }
	if (request.url === '/moved') { response.writeHead(302, { location: '/' }); return response.end(); }
	if (request.headers['if-none-match'] === 'v1') { response.writeHead(304); return response.end(); }
	response.setHeader('set-cookie', ['a=1', 'b=2']);
	response.writeHead(200, { 'content-type': 'text/html; charset=utf-8', 'content-length': Buffer.byteLength(PAGE), etag: 'v1' });
	response.end(PAGE);
}).listen(0, function () { console.log('port ' + this.address().port); });
`;

const here = join(process.cwd(), 'src/lib/canvas/app');
let folder: string;
let app: ChildProcess;
let origin: string;

beforeAll(async () => {
	folder = mkdtempSync(join(tmpdir(), 'nomi-canvas-'));
	copyFileSync(join(here, 'preload.cjs'), join(folder, 'preload.cjs'));
	writeFileSync(join(folder, 'inside.js'), 'window.clicksWork = "é";');
	writeFileSync(join(folder, 'app.cjs'), APP);
	app = spawn(process.execPath, [join(folder, 'app.cjs')], { env: { ...process.env, NODE_OPTIONS: `--require=${join(folder, 'preload.cjs')}` } });
	const port = await new Promise<string>((resolve, reject) => {
		app.stdout!.on('data', (chunk) => resolve(String(chunk).trim().split(' ')[1]));
		app.stderr!.on('data', (chunk) => reject(new Error(String(chunk))));
	});
	origin = `http://127.0.0.1:${port}`;
});

afterAll(() => {
	app.kill();
	rmSync(folder, { recursive: true });
});

const open = (path: string, headers: Record<string, string> = {}) => fetch(`${origin}${path}`, { redirect: 'manual', headers: { accept: 'text/html,*/*;q=0.8', ...headers } });

describe('showing an app with the click script', () => {
	it('puts the script first in the page and changes nothing else', async () => {
		const response = await open('/');
		const html = await response.text();
		expect(html).toBe('<!doctype html><html><head><script>window.clicksWork = "é";</script><title>Kopi Teduh</title></head><body><h1>Kopi Teduh é</h1></body></html>');
		expect(response.headers.getSetCookie()).toEqual(['a=1', 'b=2']);
	});

	it('works when the page arrives in pieces', async () => {
		const html = await (await open('/pieces')).text();
		expect(html.match(/clicksWork/g)).toHaveLength(1);
		expect(html).toContain('<h1>Kopi Teduh é</h1>');
	});

	it('leaves styles, data and moved pages alone', async () => {
		expect(await (await open('/style.css')).text()).toBe('h1{color:brown}');
		const data = await open('/data');
		expect(await data.text()).toBe('{"menu":"é"}');
		const moved = await open('/moved');
		expect([moved.status, moved.headers.get('location')]).toEqual([302, '/']);
	});

	it('never adds anything for a request that is not someone opening a page', async () => {
		expect(await (await fetch(`${origin}/`, { headers: { accept: '*/*' } })).text()).not.toContain('clicksWork');
	});

	it('still works for an app that packs its pages or remembers old ones', async () => {
		expect(await (await open('/zipped', { 'accept-encoding': 'gzip' })).text()).toContain('clicksWork');
		const again = await open('/', { 'if-none-match': 'v1' });
		expect(again.status).toBe(200);
		expect(await again.text()).toContain('clicksWork');
	});
});

describe('the two copies', () => {
	it.each(['inside.js', 'preload.cjs'])('%s is the same for the server and the browser', (name) => {
		const ours = readFileSync(join(here, name), 'utf8');
		const theirs = readFileSync(join(process.cwd(), '../backend/crates/nomi-server/src/assets/canvas', name), 'utf8');
		expect(theirs).toBe(ours);
	});

	it('can sit inside a page', () => {
		expect(readFileSync(join(here, 'inside.js'), 'utf8')).not.toMatch(/<\/script|<!--/i);
	});
});
