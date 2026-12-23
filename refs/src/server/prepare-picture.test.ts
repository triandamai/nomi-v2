import sharp from 'sharp';
import { describe, expect, it } from 'vitest';
import { measure, preparePicture } from './prepare-picture';

const flag = () => sharp({ create: { width: 900, height: 600, channels: 3, background: '#0000ff' } }).composite([{ input: { create: { width: 450, height: 600, channels: 3, background: '#ff0000' } }, left: 0, top: 0 }]);

describe('measure', () => {
	it.each(['png', 'jpeg', 'webp', 'gif'] as const)('knows the size of %s', async (format) => {
		expect(measure(await flag().toFormat(format).toBuffer())).toEqual({ width: 900, height: 600 });
	});

	it('measures a photo the way its camera was held', async () => {
		expect(measure(await flag().jpeg().withMetadata({ orientation: 6 }).toBuffer())).toEqual({ width: 600, height: 900 });
	});

	it('knows only pictures that can be saved', async () => {
		expect(measure(new TextEncoder().encode('not a picture'))).toBeNull();
		expect(measure(new TextEncoder().encode('<svg xmlns="http://www.w3.org/2000/svg" width="900" height="900"/>'))).toBeNull();
		expect(measure(await flag().avif().toBuffer())).toBeNull();
	});
});

describe('preparePicture', () => {
	it('makes a large and a small version, and finds the main colours', async () => {
		const { large, small, width, height, palette } = await preparePicture(await sharp(await flag().png().toBuffer()).resize(3200).png().toBuffer());
		expect([width, height]).toEqual([1600, 1067]);
		expect(await sharp(large).metadata()).toMatchObject({ format: 'webp', width: 1600, height: 1067 });
		expect(await sharp(small).metadata()).toMatchObject({ format: 'webp', width: 480, height: 320 });
		expect(palette).toHaveLength(2);
	});

	it('never makes a picture larger, and turns a photo upright', async () => {
		const { width, height, small } = await preparePicture(await sharp(await flag().png().toBuffer()).resize(300, 200).jpeg().withMetadata({ orientation: 6 }).toBuffer());
		expect([width, height]).toEqual([200, 300]);
		expect((await sharp(small).metadata()).width).toBe(200);
	});
});
