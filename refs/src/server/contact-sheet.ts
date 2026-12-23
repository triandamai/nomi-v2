import sharp, { type Sharp } from 'sharp';

const COLUMNS = 6;
const CELL = { width: 250, height: 300 };
const GROUND = '#d9d9d9';
const WHOLE = { width: 1400, height: 2000 };
const PART = { width: 900, height: 1500 };
const MOST_PARTS = 3;

const DIGIT = { width: 12, height: 20, gap: 5, stroke: 3 };
const PADDING = 6;
const SEGMENTS = {
	top: [0, 0, DIGIT.width, DIGIT.stroke],
	middle: [0, (DIGIT.height - DIGIT.stroke) / 2, DIGIT.width, DIGIT.stroke],
	bottom: [0, DIGIT.height - DIGIT.stroke, DIGIT.width, DIGIT.stroke],
	topLeft: [0, 0, DIGIT.stroke, DIGIT.height / 2],
	topRight: [DIGIT.width - DIGIT.stroke, 0, DIGIT.stroke, DIGIT.height / 2],
	bottomLeft: [0, DIGIT.height / 2, DIGIT.stroke, DIGIT.height / 2],
	bottomRight: [DIGIT.width - DIGIT.stroke, DIGIT.height / 2, DIGIT.stroke, DIGIT.height / 2],
} as const;
type Segment = keyof typeof SEGMENTS;

const DIGITS: Record<string, Segment[]> = {
	0: ['top', 'bottom', 'topLeft', 'topRight', 'bottomLeft', 'bottomRight'],
	1: ['topRight', 'bottomRight'],
	2: ['top', 'middle', 'bottom', 'topRight', 'bottomLeft'],
	3: ['top', 'middle', 'bottom', 'topRight', 'bottomRight'],
	4: ['middle', 'topLeft', 'topRight', 'bottomRight'],
	5: ['top', 'middle', 'bottom', 'topLeft', 'bottomRight'],
	6: ['top', 'middle', 'bottom', 'topLeft', 'bottomLeft', 'bottomRight'],
	7: ['top', 'topRight', 'bottomRight'],
	8: ['top', 'middle', 'bottom', 'topLeft', 'topRight', 'bottomLeft', 'bottomRight'],
	9: ['top', 'middle', 'bottom', 'topLeft', 'topRight', 'bottomRight'],
};

export function badge(number: number): Buffer {
	const digits = [...String(number)];
	const width = digits.length * (DIGIT.width + DIGIT.gap) - DIGIT.gap + PADDING * 2;
	const height = DIGIT.height + PADDING * 2;
	const strokes = digits.flatMap((digit, place) =>
		DIGITS[digit].map((segment) => {
			const [x, y, w, h] = SEGMENTS[segment];
			return `<rect x="${PADDING + place * (DIGIT.width + DIGIT.gap) + x}" y="${PADDING + y}" width="${w}" height="${h}" fill="#fff"/>`;
		}),
	);
	return Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><rect width="${width}" height="${height}"/>${strokes.join('')}</svg>`);
}

const fitCell = (picture: Uint8Array) =>
	sharp(picture)
		.resize({ width: CELL.width })
		.toBuffer({ resolveWithObject: true })
		.then(({ data, info }) => sharp(data).extract({ left: 0, top: 0, width: CELL.width, height: Math.min(info.height, CELL.height) }).toBuffer());

export async function contactSheet(pictures: (Uint8Array | null)[]): Promise<Buffer> {
	const layers = await Promise.all(
		pictures.map(async (picture, at) => {
			const place = { left: (at % COLUMNS) * CELL.width, top: Math.floor(at / COLUMNS) * CELL.height };
			const number = { input: badge(at + 1), ...place };
			const fitted = picture && (await fitCell(picture).catch(() => null));
			return fitted ? [{ input: fitted, ...place }, number] : [number];
		}),
	);
	const size = { width: COLUMNS * CELL.width, height: Math.ceil(pictures.length / COLUMNS) * CELL.height };
	return sharp({ create: { ...size, channels: 3, background: GROUND } }).composite(layers.flat()).jpeg({ quality: 72 }).toBuffer();
}

const asJpeg = (picture: Sharp) => picture.flatten({ background: '#ffffff' }).jpeg({ quality: 80 }).toBuffer();

export async function largePictures(picture: Uint8Array): Promise<{ pictures: Buffer[]; isCut: boolean }> {
	const { width, height } = await sharp(picture).metadata();
	const shrink = Math.min(1, WHOLE.width / width, WHOLE.height / height);
	if (width * shrink >= Math.min(width, PART.width)) return { pictures: [await asJpeg(sharp(picture).resize({ ...WHOLE, fit: 'inside', withoutEnlargement: true }))], isCut: false };
	const { data, info } = await sharp(picture).resize({ width: PART.width, withoutEnlargement: true }).toBuffer({ resolveWithObject: true });
	const parts = Math.ceil(info.height / PART.height);
	const pictures = await Promise.all(
		Array.from({ length: Math.min(parts, MOST_PARTS) }, (_, at) => {
			const top = at * PART.height;
			return asJpeg(sharp(data).extract({ left: 0, top, width: info.width, height: Math.min(PART.height, info.height - top) }));
		}),
	);
	return { pictures, isCut: parts > MOST_PARTS };
}
