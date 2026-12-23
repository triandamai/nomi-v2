import sharp from 'sharp';

const SMALL_WIDTH = 480;
const LARGE = { width: 1600, height: 8000 };
const MOST_COLOURS = 5;
const SMALLEST_SHARE = 0.03;
const TOO_SIMILAR = 48;

export type PreparedPicture = {
	small: Uint8Array<ArrayBuffer>;
	large: Uint8Array<ArrayBuffer>;
	width: number;
	height: number;
	palette: string[];
};

type Colour = { share: number; rgb: [number, number, number] };

const hex = ({ rgb }: Colour) => `#${rgb.map((part) => Math.round(part).toString(16).padStart(2, '0')).join('')}`;
const distance = (a: Colour, b: Colour) => Math.hypot(...a.rgb.map((part, i) => part - b.rgb[i]));

async function mainColours(source: string | Uint8Array): Promise<string[]> {
	const { data } = await sharp(source).resize(64, 64, { fit: 'fill', kernel: 'nearest' }).flatten({ background: '#ffffff' }).toColourspace('srgb').raw().toBuffer({ resolveWithObject: true });
	const groups = new Map<number, { count: number; sum: [number, number, number] }>();
	for (let i = 0; i < data.length; i += 3) {
		const [r, g, b] = [data[i], data[i + 1], data[i + 2]];
		const key = ((r >> 5) << 6) | ((g >> 5) << 3) | (b >> 5);
		const group = groups.get(key) ?? { count: 0, sum: [0, 0, 0] };
		group.count += 1;
		group.sum = [group.sum[0] + r, group.sum[1] + g, group.sum[2] + b];
		groups.set(key, group);
	}
	const pixels = data.length / 3;
	const colours = [...groups.values()]
		.map(({ count, sum }): Colour => ({ share: count / pixels, rgb: [sum[0] / count, sum[1] / count, sum[2] / count] }))
		.filter(({ share }) => share >= SMALLEST_SHARE)
		.sort((a, b) => b.share - a.share);
	const kept: Colour[] = [];
	for (const colour of colours) {
		if (kept.length < MOST_COLOURS && kept.every((other) => distance(colour, other) > TOO_SIMILAR)) kept.push(colour);
	}
	return kept.map(hex);
}

export async function preparePicture(source: string | Uint8Array): Promise<PreparedPicture> {
	const large = await sharp(source).rotate().resize({ ...LARGE, fit: 'inside', withoutEnlargement: true }).webp({ quality: 82 }).toBuffer({ resolveWithObject: true });
	const small = await sharp(large.data).resize({ width: SMALL_WIDTH, withoutEnlargement: true }).webp({ quality: 74 }).toBuffer();
	const palette = await mainColours(source);
	return { small: new Uint8Array(small), large: new Uint8Array(large.data), width: large.info.width, height: large.info.height, palette };
}
