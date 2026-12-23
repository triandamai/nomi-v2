import encodeJpeg, { init as startWritingJpeg } from '@jsquash/jpeg/encode.js';
import resizePixels, { initResize } from '@jsquash/resize';
import decodeWebp, { init as startReadingWebp } from '@jsquash/webp/decode.js';
import { platform } from './platform.ts';
import type { Codec } from './platform-types.ts';

type Area = { left: number; top: number; width: number; height: number };

class PlainImageData {
	readonly colorSpace = 'srgb';
	readonly data: Uint8ClampedArray;
	readonly width: number;
	readonly height: number;
	constructor(data: Uint8ClampedArray, width: number, height: number) {
		this.data = data;
		this.width = width;
		this.height = height;
	}
}
globalThis.ImageData ??= PlainImageData as unknown as typeof ImageData;

const started = new Set<Codec>();

async function start(codec: Codec, begin: (file: WebAssembly.Module) => Promise<unknown>): Promise<void> {
	if (started.has(codec)) return;
	await begin(await platform.codecFile(codec));
	started.add(codec);
}

export async function readPixels(webp: Uint8Array): Promise<ImageData> {
	await start('readWebp', startReadingWebp);
	return decodeWebp(webp.slice().buffer);
}

export async function resize(pixels: ImageData, width: number, height: number): Promise<ImageData> {
	if (pixels.width === width && pixels.height === height) return pixels;
	await start('resize', initResize);
	return resizePixels(pixels, { width, height, method: 'lanczos3', linearRGB: false, premultiply: false });
}

export function crop({ data, width }: ImageData, area: Area): ImageData {
	const cut = new ImageData(new Uint8ClampedArray(area.width * area.height * 4), area.width, area.height);
	for (let row = 0; row < area.height; row += 1) {
		const from = ((area.top + row) * width + area.left) * 4;
		cut.data.set(data.subarray(from, from + area.width * 4), row * area.width * 4);
	}
	return cut;
}

export function canvas(width: number, height: number, colour: string): ImageData {
	const pixels = new Uint32Array(width * height);
	const [red, green, blue] = [1, 3, 5].map((at) => parseInt(colour.slice(at, at + 2), 16));
	pixels.fill(((255 << 24) | (blue << 16) | (green << 8) | red) >>> 0);
	return new ImageData(new Uint8ClampedArray(pixels.buffer), width, height);
}

export function paste(ground: ImageData, picture: ImageData, left: number, top: number): void {
	const width = Math.min(picture.width, ground.width - left);
	const height = Math.min(picture.height, ground.height - top);
	for (let y = 0; y < height; y += 1) {
		let from = y * picture.width * 4;
		let to = ((top + y) * ground.width + left) * 4;
		for (let x = 0; x < width; x += 1, from += 4, to += 4) {
			const cover = picture.data[from + 3] / 255;
			for (let part = 0; part < 3; part += 1) ground.data[to + part] = picture.data[from + part] * cover + ground.data[to + part] * (1 - cover);
		}
	}
}

export async function toJpeg(pixels: ImageData, quality: number): Promise<Buffer> {
	await start('writeJpeg', startWritingJpeg);
	return Buffer.from(await encodeJpeg(pixels, { quality }));
}
