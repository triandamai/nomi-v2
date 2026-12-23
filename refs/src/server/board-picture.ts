import sharp from 'sharp';
import { BOARD, coverCrop, slotsIn, type Layout } from '$refs/moodboard';
import { badge } from './contact-sheet';

const WIDTH = 1440;
const SCALE = WIDTH / BOARD.width;

export async function boardPicture({ template, tiles }: Layout, pictureOf: (ref: string) => Promise<Uint8Array | null>): Promise<Buffer> {
	const layers = await Promise.all(
		slotsIn(template).map(async (slot, at) => {
			const tile = tiles[at];
			if (!tile) return [];
			const place = { left: Math.round(slot.x * SCALE), top: Math.round(slot.y * SCALE) };
			const size = { width: Math.round(slot.width * SCALE), height: Math.round(slot.height * SCALE) };
			const number = { input: badge(at + 1), ...place };
			if ('colour' in tile) return [{ input: { create: { ...size, channels: 3 as const, background: tile.colour } }, ...place }, number];
			const picture = await pictureOf(tile.ref);
			if (!picture) return [number];
			const { width, height } = await sharp(picture).metadata();
			const input = await sharp(picture).extract(coverCrop({ width, height }, slot, tile)).resize({ ...size, fit: 'fill' }).toBuffer();
			return [{ input, ...place }, number];
		}),
	);
	return sharp({ create: { width: WIDTH, height: BOARD.height * SCALE, channels: 3, background: '#ffffff' } }).composite(layers.flat()).jpeg({ quality: 80 }).toBuffer();
}
