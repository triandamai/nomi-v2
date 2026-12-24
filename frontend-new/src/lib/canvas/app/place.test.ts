import { describe, expect, it } from 'vitest';
import { placeCanvas } from './place';

const disk = (fails = false) => {
	const files = new Map<string, string>();
	return {
		files,
		workdir: '/home/project',
		fs: {
			mkdir: async () => {
				if (fails) throw new Error('no room');
			},
			writeFile: async (path: string, content: string) => void files.set(path, content),
		},
	};
};

describe('the click script on this device', () => {
	it('sits among the installed packages, which are never saved', async () => {
		const container = disk();
		expect(await placeCanvas(container)).toEqual({ NODE_OPTIONS: '--require=/home/project/node_modules/.nomi/preload.cjs' });
		expect([...container.files.keys()]).toEqual(['node_modules/.nomi/inside.js', 'node_modules/.nomi/preload.cjs']);
		expect(container.files.get('node_modules/.nomi/inside.js')).toContain('nomi:canvas-ready');
	});

	it('lets the app start without it', async () => {
		expect(await placeCanvas(disk(true))).toEqual({});
	});
});
