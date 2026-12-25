import inside from './inside.js?raw';
import preload from './preload.cjs?raw';

const FOLDER = 'node_modules/.nomi';

export interface CanvasDisk {
	workdir: string;
	fs: { mkdir(path: string, options: { recursive: true }): Promise<unknown>; writeFile(path: string, content: string): Promise<unknown> };
}

export async function placeCanvas({ workdir, fs }: CanvasDisk): Promise<Record<string, string>> {
	try {
		await fs.mkdir(FOLDER, { recursive: true });
		await fs.writeFile(`${FOLDER}/inside.js`, inside);
		await fs.writeFile(`${FOLDER}/preload.cjs`, preload);
		return { NODE_OPTIONS: `--require=${workdir}/${FOLDER}/preload.cjs` };
	} catch {
		return {};
	}
}
