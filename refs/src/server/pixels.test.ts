import sharp from 'sharp';
import { describe, expect, it } from 'vitest';
import { canvas, crop, paste, readPixels, resize, toJpeg } from './pixels';

const at = ({ data, width }: ImageData, x: number, y: number) => [...data.slice((y * width + x) * 4, (y * width + x) * 4 + 4)];
const close = (found: number[], wanted: number[]) => found.forEach((part, i) => expect(Math.abs(part - wanted[i]), `${found} is not ${wanted}`).toBeLessThan(12));
const drawing = () => sharp({ create: { width: 60, height: 40, channels: 3, background: '#0000ff' } }).composite([{ input: { create: { width: 30, height: 40, channels: 3, background: '#ff0000' } }, left: 0, top: 0 }]).webp().toBuffer();

describe('drawing', () => {
	it('reads a stored picture, and still does after a broken one', async () => {
		await expect(readPixels(new TextEncoder().encode('not a picture'))).rejects.toThrow();
		const pixels = await readPixels(await drawing());
		expect([pixels.width, pixels.height]).toEqual([60, 40]);
		close(at(pixels, 10, 20), [255, 0, 0, 255]);
		close(at(pixels, 50, 20), [0, 0, 255, 255]);
	});

	it('puts a picture on a canvas, and cuts what falls outside', () => {
		const board = canvas(20, 10, '#ffffff');
		paste(board, canvas(10, 10, '#00ff00'), 15, 5);
		expect(at(board, 14, 6)).toEqual([255, 255, 255, 255]);
		expect(at(board, 19, 9)).toEqual([0, 255, 0, 255]);
	});

	it('lets the ground show through a clear picture', () => {
		const half = canvas(2, 2, '#000000');
		half.data.fill(128);
		const board = canvas(2, 2, '#ffffff');
		paste(board, half, 0, 0);
		close(at(board, 0, 0), [191, 191, 191, 255]);
	});

	it('cuts and resizes', async () => {
		const pixels = await readPixels(await drawing());
		close(at(crop(pixels, { left: 34, top: 0, width: 26, height: 40 }), 0, 0), [0, 0, 255, 255]);
		const large = await resize(pixels, 120, 80);
		expect([large.width, large.height]).toEqual([120, 80]);
		close(at(large, 20, 40), [255, 0, 0, 255]);
	});

	it('writes a JPEG that others can read', async () => {
		expect(await sharp(await toJpeg(await readPixels(await drawing()), 80)).metadata()).toMatchObject({ format: 'jpeg', width: 60, height: 40 });
	});
});
