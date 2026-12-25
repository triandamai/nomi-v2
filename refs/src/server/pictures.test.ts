import { createServer, type Server } from 'node:http';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { pictureKey, pictureStore, type PictureStore } from './pictures';

const bytes = new TextEncoder().encode('a small picture');
const readAll = async (stream: ReadableStream<Uint8Array>) => new Response(stream).text();

function behavesLikeAStore(open: () => PictureStore) {
	it('gives back what was saved', async () => {
		await open().save('0276/small.webp', bytes);
		const picture = await open().read('0276/small.webp');
		expect(await readAll(picture!)).toBe('a small picture');
	});

	it('says when a picture is not there', async () => {
		expect(await open().read('9999/small.webp')).toBeNull();
	});
}

describe('pictureKey', () => {
	it('names each size', () => expect(pictureKey('r055', 'large')).toBe('r055/large.webp'));

	it('refuses an id that could leave the folder', () => {
		for (const id of ['../secret', 'a/b', '', '.', 'a b']) expect(() => pictureKey(id, 'small')).toThrow('not a reference id');
	});
});

describe('a folder', () => {
	let folder: string;
	beforeAll(async () => void (folder = await mkdtemp(join(tmpdir(), 'refs-pictures-'))));
	afterAll(() => rm(folder, { recursive: true }));
	behavesLikeAStore(() => pictureStore({ REFS_PICTURES_DIR: folder }));
});

describe('a bucket', () => {
	const objects = new Map<string, Buffer>();
	const seen: { signed: boolean }[] = [];
	let server: Server;
	let address: string;

	beforeAll(async () => {
		server = createServer((request, response) => {
			seen.push({ signed: /^AWS4-HMAC-SHA256 Credential=test-key\//.test(request.headers.authorization ?? '') });
			const chunks: Buffer[] = [];
			request.on('data', (chunk) => chunks.push(chunk));
			request.on('end', () => {
				const path = request.url!;
				if (path.startsWith('/refs/nomi-internal/refs/broken')) return response.writeHead(500).end();
				if (request.method === 'PUT') objects.set(path, Buffer.concat(chunks));
				const found = objects.get(path);
				response.writeHead(found ? 200 : 404).end(request.method === 'GET' ? found : undefined);
			});
		});
		await new Promise<void>((listening) => server.listen(0, '127.0.0.1', listening));
		const bound = server.address();
		address = `http://127.0.0.1:${typeof bound === 'object' ? bound?.port : ''}`;
	});
	afterAll(() => void server.close());

	const open = () => pictureStore({ S3_ENDPOINT: address, S3_BUCKET: 'refs', S3_REGION: 'auto', S3_ACCESS_KEY_ID: 'test-key', S3_SECRET_ACCESS_KEY: 'test-secret' });
	behavesLikeAStore(open);

	it('keeps every picture under nomi-internal/refs/', async () => {
		await open().save('0277/large.webp', bytes);
		expect(objects.has('/refs/nomi-internal/refs/0277/large.webp')).toBe(true);
		expect([...objects.keys()].every((path) => path.startsWith('/refs/nomi-internal/refs/'))).toBe(true);
	});

	it('signs every request', () => expect(seen.every(({ signed }) => signed)).toBe(true));

	it('fails loudly when the bucket is broken', async () => {
		await expect(open().read('broken/small.webp')).rejects.toThrow('500');
	});
});

it('explains what is missing when no storage is set', () => {
	expect(() => pictureStore({})).toThrow('REFS_PICTURES_DIR');
});
