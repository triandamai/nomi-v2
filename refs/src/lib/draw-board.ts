import { BOARD, CORNER, coverCrop, isDesign, slotsIn, TITLE, wrapWords, type Layout } from './moodboard';

const SHARPNESS = 2;
const LINE_HEIGHT = 1.08;

async function loadPicture(ref: string): Promise<HTMLImageElement> {
	const picture = new Image();
	picture.src = `/picture/${ref}/large`;
	await picture.decode();
	return picture;
}

function drawTitle(context: CanvasRenderingContext2D, title: string, font: string) {
	context.fillStyle = '#111';
	context.font = `600 ${TITLE.size}px ${font}`;
	context.letterSpacing = `${TITLE.size * -0.03}px`;
	context.textBaseline = 'middle';
	const lines = wrapWords(title, (line) => context.measureText(line).width <= TITLE.width);
	for (const [i, line] of lines.entries()) context.fillText(line, TITLE.left, TITLE.top + (i + 0.5) * TITLE.size * LINE_HEIGHT);
}

export async function drawBoard(title: string, { template, tiles }: Layout, font: string): Promise<Blob> {
	const canvas = document.createElement('canvas');
	canvas.width = BOARD.width * SHARPNESS;
	canvas.height = BOARD.height * SHARPNESS;
	const context = canvas.getContext('2d')!;
	context.scale(SHARPNESS, SHARPNESS);
	context.imageSmoothingQuality = 'high';
	context.fillStyle = '#fff';
	context.fillRect(0, 0, BOARD.width, BOARD.height);
	drawTitle(context, title, font);

	const pictures = await Promise.all(tiles.map((tile) => (isDesign(tile) ? loadPicture(tile.ref) : null)));
	for (const [at, slot] of slotsIn(template).entries()) {
		const [tile, picture] = [tiles[at], pictures[at]];
		if (!tile) continue;
		context.save();
		context.beginPath();
		context.roundRect(slot.x, slot.y, slot.width, slot.height, CORNER);
		context.clip();
		if (isDesign(tile) && picture) {
			const cut = coverCrop({ width: picture.naturalWidth, height: picture.naturalHeight }, slot, tile);
			context.drawImage(picture, cut.left, cut.top, cut.width, cut.height, slot.x, slot.y, slot.width, slot.height);
		} else if (!isDesign(tile)) {
			context.fillStyle = tile.colour;
			context.fillRect(slot.x, slot.y, slot.width, slot.height);
		}
		context.restore();
	}
	return new Promise((done, fail) => canvas.toBlob((blob) => (blob ? done(blob) : fail(new Error('The picture is empty.'))), 'image/png'));
}
