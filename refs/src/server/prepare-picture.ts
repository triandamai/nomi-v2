import { imageSize } from 'image-size';
import { hashOf } from './pictures.ts';
import { readPixels } from './pixels.ts';
import { platform } from './platform.ts';

const SMALL = { width: 480, height: 8000, quality: 74 };
const LARGE = { width: 1600, height: 8000, quality: 82 };
const FORMATS = ['png', 'jpg', 'webp', 'gif'];
const SIDEWAYS = 5;
const SAMPLES = 64;
const MOST_COLOURS = 5;
const SMALLEST_SHARE = 0.03;
const TOO_SIMILAR = 48;

export type PreparedPicture = {
	small: Uint8Array<ArrayBuffer>;
	large: Uint8Array<ArrayBuffer>;
	width: number;
	height: number;
	palette: string[];
	tag: string;
};

type Colour = { share: number; rgb: [number, number, number] };

const hex = ({ rgb }: Colour) => `#${rgb.map((part) => Math.round(part).toString(16).padStart(2, '0')).join('')}`;
const distance = (a: Colour, b: Colour) => Math.hypot(...a.rgb.map((part, i) => part - b.rgb[i]));

function samplesOf({ data, width, height }: ImageData): [number, number, number][] {
	return Array.from({ length: SAMPLES * SAMPLES }, (_, sample) => {
		const x = Math.floor((((sample % SAMPLES) + 0.5) * width) / SAMPLES);
		const y = Math.floor(((Math.floor(sample / SAMPLES) + 0.5) * height) / SAMPLES);
		const at = (y * width + x) * 4;
		const cover = data[at + 3] / 255;
		const onWhite = (part: number) => Math.round(part * cover + 255 * (1 - cover));
		return [onWhite(data[at]), onWhite(data[at + 1]), onWhite(data[at + 2])];
	});
}

function mainColours(pixels: ImageData): string[] {
	const samples = samplesOf(pixels);
	const groups = new Map<number, { count: number; sum: [number, number, number] }>();
	for (const [r, g, b] of samples) {
		const key = ((r >> 5) << 6) | ((g >> 5) << 3) | (b >> 5);
		const group = groups.get(key) ?? { count: 0, sum: [0, 0, 0] };
		group.count += 1;
		group.sum = [group.sum[0] + r, group.sum[1] + g, group.sum[2] + b];
		groups.set(key, group);
	}
	const colours = [...groups.values()]
		.map(({ count, sum }): Colour => ({ share: count / samples.length, rgb: [sum[0] / count, sum[1] / count, sum[2] / count] }))
		.filter(({ share }) => share >= SMALLEST_SHARE)
		.sort((a, b) => b.share - a.share);
	const kept: Colour[] = [];
	for (const colour of colours) {
		if (kept.length < MOST_COLOURS && kept.every((other) => distance(colour, other) > TOO_SIMILAR)) kept.push(colour);
	}
	return kept.map(hex);
}

export function measure(bytes: Uint8Array): { width: number; height: number } | null {
	try {
		const { type = '', width, height, orientation = 1 } = imageSize(bytes);
		if (!FORMATS.includes(type)) return null;
		return orientation >= SIDEWAYS ? { width: height, height: width } : { width, height };
	} catch {
		return null;
	}
}

export async function preparePicture(source: Uint8Array): Promise<PreparedPicture> {
	const large = await platform.shrinkToWebp(source, LARGE);
	const small = await platform.shrinkToWebp(large, SMALL);
	const { width, height } = imageSize(large);
	return { small, large, width, height, palette: mainColours(await readPixels(small)), tag: hashOf(source) };
}
