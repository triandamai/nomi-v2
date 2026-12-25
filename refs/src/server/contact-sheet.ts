import { imageSize } from 'image-size';
import { canvas, crop, paste, readPixels, resize, toJpeg } from './pixels';
import { platform } from './platform';

export type ShownPicture = { bytes: Uint8Array; mimeType: 'image/jpeg' | 'image/webp' };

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

export function badge(number: number): ImageData {
	const digits = [...String(number)];
	const sign = canvas(digits.length * (DIGIT.width + DIGIT.gap) - DIGIT.gap + PADDING * 2, DIGIT.height + PADDING * 2, '#000000');
	digits.forEach((digit, place) => {
		for (const segment of DIGITS[digit]) {
			const [x, y, width, height] = SEGMENTS[segment];
			paste(sign, canvas(width, height, '#ffffff'), PADDING + place * (DIGIT.width + DIGIT.gap) + x, PADDING + Math.floor(y));
		}
	});
	return sign;
}

async function fitCell(picture: Uint8Array): Promise<ImageData> {
	const pixels = await readPixels(picture);
	const shown = Math.min(pixels.height, Math.ceil((CELL.height * pixels.width) / CELL.width));
	const top = crop(pixels, { left: 0, top: 0, width: pixels.width, height: shown });
	return resize(top, CELL.width, Math.min(CELL.height, Math.round((shown * CELL.width) / pixels.width)));
}

export async function contactSheet(pictures: (Uint8Array | null)[]): Promise<Buffer> {
	const sheet = canvas(COLUMNS * CELL.width, Math.ceil(pictures.length / COLUMNS) * CELL.height, GROUND);
	for (const [at, picture] of pictures.entries()) {
		const [left, top] = [(at % COLUMNS) * CELL.width, Math.floor(at / COLUMNS) * CELL.height];
		const fitted = picture && (await fitCell(picture).catch(() => null));
		if (fitted) paste(sheet, fitted, left, top);
		paste(sheet, badge(at + 1), left, top);
	}
	return toJpeg(sheet, 72);
}

async function asJpeg(pixels: ImageData): Promise<ShownPicture> {
	const page = canvas(pixels.width, pixels.height, '#ffffff');
	paste(page, pixels, 0, 0);
	return { bytes: await toJpeg(page, 80), mimeType: 'image/jpeg' };
}

export async function largePictures(picture: Uint8Array): Promise<{ pictures: ShownPicture[]; isCut: boolean }> {
	const { width, height } = imageSize(picture);
	const shrink = Math.min(1, WHOLE.width / width, WHOLE.height / height);
	const isWhole = width * shrink >= Math.min(width, PART.width);
	const limits = isWhole ? WHOLE : { width: PART.width, height };
	const fits = width <= limits.width && height <= limits.height;
	const bytes = fits ? picture : await platform.shrinkToWebp(picture, { ...limits, quality: 90 });
	if (isWhole) return { pictures: [{ bytes, mimeType: 'image/webp' }], isCut: false };
	const page = await readPixels(bytes);
	const parts = Math.ceil(page.height / PART.height);
	const pictures: ShownPicture[] = [];
	for (let at = 0; at < Math.min(parts, MOST_PARTS); at += 1) {
		const top = at * PART.height;
		pictures.push(await asJpeg(crop(page, { left: 0, top, width: page.width, height: Math.min(PART.height, page.height - top) })));
	}
	return { pictures, isCut: parts > MOST_PARTS };
}
