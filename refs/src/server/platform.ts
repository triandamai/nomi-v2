import { lookup } from 'node:dns';
import { readdirSync, readFileSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { get as getPlain } from 'node:http';
import { get as getSecure } from 'node:https';
import { createRequire } from 'node:module';
import type { LookupFunction } from 'node:net';
import { join } from 'node:path';
import sharp from 'sharp';
import { notPublic } from './picture-problem.ts';
import { PICTURE_HEADERS, type Codec, type Platform } from './platform-types.ts';

const CODEC_FILES: Record<Codec, string> = {
	readWebp: '@jsquash/webp/codec/dec/webp_dec.wasm',
	resize: '@jsquash/resize/lib/resize/pkg/squoosh_resize_bg.wasm',
	writeJpeg: '@jsquash/jpeg/codec/enc/mozjpeg_enc.wasm',
};

const { resolve } = createRequire(import.meta.url);

const lookupAllowed =
	(isAllowed: (address: string) => boolean): LookupFunction =>
	(host, options, done) =>
		lookup(host, { ...options, all: true }, (problem, found) => {
			if (problem) return done(problem, '');
			if (!found.every(({ address }) => isAllowed(address))) return done(notPublic(), '');
			if (options.all) return done(null, found);
			done(null, found[0].address, found[0].family);
		});

export const platform: Platform = {
	codecFile: async (codec) => WebAssembly.compile(await readFile(resolve(CODEC_FILES[codec]))),
	shrinkToWebp: async (picture, { width, height, quality }) =>
		new Uint8Array(await sharp(picture).rotate().resize({ width, height, fit: 'inside', withoutEnlargement: true }).webp({ quality }).toBuffer()),
	longestSide: Infinity,
	migrations: () => {
		const folder = join(process.cwd(), 'migrations');
		return readdirSync(folder).map((name) => ({ name, text: readFileSync(join(folder, name), 'utf8') }));
	},
	openAddress: (url, isAllowed, signal) => {
		const get = url.protocol === 'https:' ? getSecure : getPlain;
		return new Promise((answered, failed) => {
			get(url, { lookup: lookupAllowed(isAllowed), signal, headers: PICTURE_HEADERS }, (response) =>
				answered({ status: response.statusCode ?? 0, location: response.headers.location ?? null, body: response, close: () => void response.destroy() }),
			).on('error', failed);
		});
	},
};
