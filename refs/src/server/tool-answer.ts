import type { Agent } from './agent-keys';
import { pictureKey, pictureStore, type PictureSize } from './pictures';

type Part = { type: 'text'; text: string } | { type: 'image'; data: string; mimeType: 'image/jpeg' };
export type Caller = Agent & { origin: string };
export type ToolAnswer = { content: Part[]; isError?: true };

export const text = (words: string): Part => ({ type: 'text', text: words });
export const image = (jpeg: Buffer): Part => ({ type: 'image', data: jpeg.toString('base64'), mimeType: 'image/jpeg' });
export const refused = (words: string): ToolAnswer => ({ content: [text(words)], isError: true });

export async function pictureOf(id: string, size: PictureSize): Promise<Uint8Array | null> {
	try {
		const stream = await pictureStore(process.env).read(pictureKey(id, size));
		return stream && new Uint8Array(await new Response(stream).arrayBuffer());
	} catch (problem) {
		console.error(`The ${size} picture of ${id} could not be read.`, problem);
		return null;
	}
}
