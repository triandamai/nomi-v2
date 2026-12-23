import { PICTURE_HEADERS, type Codec, type Platform } from './platform-types.ts';

const CODEC_FILES: Record<Codec, () => Promise<{ default: WebAssembly.Module }>> = {
	readWebp: () => import('@jsquash/webp/codec/dec/webp_dec.wasm?module'),
	resize: () => import('@jsquash/resize/lib/resize/pkg/squoosh_resize_bg.wasm?module'),
	writeJpeg: () => import('@jsquash/jpeg/codec/enc/mozjpeg_enc.wasm?module'),
};

const MIGRATIONS = import.meta.glob<string>('../../migrations/*.sql', { query: '?raw', import: 'default', eager: true });

export const platform: Platform = {
	codecFile: async (codec) => (await CODEC_FILES[codec]()).default,
	shrinkToWebp: async (picture, { width, height, quality }) => {
		const { env } = await import('cloudflare:workers');
		const shrunk = await env.IMAGES.input(new Blob([picture.slice()]).stream()).transform({ width, height, fit: 'scale-down' }).output({ format: 'image/webp', quality, anim: false });
		return new Uint8Array(await shrunk.response().arrayBuffer());
	},
	longestSide: 12_000,
	migrations: () => Object.entries(MIGRATIONS).map(([path, text]) => ({ name: path.slice(path.lastIndexOf('/') + 1), text })),
	openAddress: async (url, _, signal) => {
		const { status, headers, body } = await fetch(url, { redirect: 'manual', signal, headers: PICTURE_HEADERS });
		return { status, location: headers.get('location'), body: body ?? new ReadableStream({ start: (empty) => empty.close() }), close: () => void body?.cancel() };
	},
};
