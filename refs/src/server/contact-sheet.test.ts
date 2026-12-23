import sharp from 'sharp';
import { describe, expect, it } from 'vitest';
import { contactSheet, largePictures } from './contact-sheet';

const picture = async (width: number, height: number, background: string) => new Uint8Array(await sharp({ create: { width, height, channels: 3, background } }).webp().toBuffer());
const colourAt = async (jpeg: Buffer, left: number, top: number) => [...(await sharp(jpeg).extract({ left, top, width: 1, height: 1 }).raw().toBuffer())];

describe('contactSheet', () => {
	it('puts the pictures in rows of six, each with its number', async () => {
		const red = await picture(480, 640, '#ff0000');
		const sheet = await contactSheet(Array.from({ length: 7 }, () => red));
		expect(await sharp(sheet).metadata()).toMatchObject({ format: 'jpeg', width: 1500, height: 600 });
		const [r, g] = await colourAt(sheet, 125, 200);
		expect(r).toBeGreaterThan(200);
		expect(g).toBeLessThan(60);
		const [badge] = await colourAt(sheet, 10, 10);
		expect(badge).toBeLessThan(60);
	});

	it('shows the top of a very long page', async () => {
		const top = await picture(480, 640, '#0000ff');
		const long = new Uint8Array(await sharp({ create: { width: 480, height: 6000, channels: 3, background: '#ffffff' } }).composite([{ input: Buffer.from(top), left: 0, top: 0 }]).webp().toBuffer());
		const [, , b] = await colourAt(await contactSheet([long]), 125, 250);
		expect(b).toBeGreaterThan(200);
	});

	it('keeps the place of a missing or broken picture', async () => {
		const sheet = await contactSheet([new TextEncoder().encode('not a picture'), await picture(480, 640, '#ff0000')]);
		expect((await sharp(sheet).metadata()).height).toBe(300);
		expect((await colourAt(sheet, 375, 200))[0]).toBeGreaterThan(200);
	});

	it('stays under four megabytes for a full page of noisy pictures', async () => {
		const noisy = new Uint8Array(await sharp({ create: { width: 480, height: 640, channels: 3, background: '#888888', noise: { type: 'gaussian', mean: 128, sigma: 60 } } }).webp({ quality: 90 }).toBuffer());
		expect((await contactSheet(Array.from({ length: 24 }, () => noisy))).toString('base64').length).toBeLessThan(4_000_000);
	});
});

describe('largePictures', () => {
	const sizes = async (width: number, height: number) => {
		const { pictures, isCut } = await largePictures(await picture(width, height, '#ff0000'));
		return { sizes: await Promise.all(pictures.map(async ({ bytes, mimeType }) => {
			const found = await sharp(bytes).metadata();
			expect(mimeType).toBe(`image/${found.format}`);
			return `${found.format} ${found.width}x${found.height}`;
		})), isCut };
	};

	it('gives an ordinary picture whole', async () => {
		expect(await sizes(1600, 1200)).toEqual({ sizes: ['webp 1400x1050'], isCut: false });
		expect(await sizes(736, 981)).toEqual({ sizes: ['webp 736x981'], isCut: false });
	});

	it('gives a picture that already fits as it is stored', async () => {
		const stored = await picture(736, 981, '#ff0000');
		expect((await largePictures(stored)).pictures[0].bytes).toBe(stored);
	});

	it('gives a long page in parts that stay wide enough to read', async () => {
		expect(await sizes(1600, 8000)).toEqual({ sizes: ['jpeg 900x1500', 'jpeg 900x1500', 'jpeg 900x1500'], isCut: false });
		expect(await sizes(1600, 4000)).toEqual({ sizes: ['jpeg 900x1500', 'jpeg 900x750'], isCut: false });
	});

	it('says when the end of a very long page is left out', async () => {
		expect((await sizes(800, 8000)).isCut).toBe(true);
	});
});
