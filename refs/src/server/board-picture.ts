import { BOARD, coverCrop, slotsIn, type Layout } from '$refs/moodboard';
import { badge } from './contact-sheet';
import { canvas, crop, paste, readPixels, resize, toJpeg } from './pixels';

const WIDTH = 1440;
const SCALE = WIDTH / BOARD.width;

export async function boardPicture({ template, tiles }: Layout, pictureOf: (ref: string) => Promise<Uint8Array | null>): Promise<Buffer> {
	const board = canvas(WIDTH, BOARD.height * SCALE, '#ffffff');
	await Promise.all(
		slotsIn(template).map(async (slot, at) => {
			const tile = tiles[at];
			if (!tile) return;
			const [left, top, width, height] = [slot.x, slot.y, slot.width, slot.height].map((length) => Math.round(length * SCALE));
			if ('colour' in tile) {
				paste(board, canvas(width, height, tile.colour), left, top);
			} else {
				const picture = await pictureOf(tile.ref);
				const pixels = picture && (await readPixels(picture));
				if (pixels) paste(board, await resize(crop(pixels, coverCrop(pixels, slot, tile)), width, height), left, top);
			}
			paste(board, badge(at + 1), left, top);
		}),
	);
	return toJpeg(board, 80);
}
